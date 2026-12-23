//! The pages of a PDF, one under the other. Each is painted when it comes into view, at the size it is seen in, and
//! forgotten again when it is far away: a book of a thousand pages opens as fast as a letter.

use gpui::{
    AnyElement, Context, IntoElement, Pixels, Render, RenderImage, ScrollStrategy, SharedString,
    Size, Window, canvas, div, img, prelude::*, px, size,
};
use gpui_component::{
    Disableable, Sizable, VirtualListScrollHandle, scroll::ScrollableElement, v_virtual_list,
};
use hayro::{
    PixmapSettings, RenderCache, RenderSettings, hayro_interpret::InterpreterSettings,
    hayro_syntax::Pdf, vello_cpu::color::palette::css::WHITE,
};
use image::{Frame, RgbaImage};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{column, icon_button, quiet, row},
};
use std::{
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
    sync::Arc,
};

/// The space around a page, and between two.
const GAP: f32 = 16.;
/// How many pages beyond those in view stay painted.
const NEAR: usize = 4;
const ZOOMS: [f32; 9] = [0.25, 0.5, 0.75, 1., 1.25, 1.5, 2., 3., 4.];
/// The longest side of a painted page, whatever the zoom: about 200 MB of memory at most for one.
const LONGEST: f32 = 7000.;

pub struct Pages {
    pdf: Arc<Pdf>,
    /// In points, 72 to an inch, as the file has them.
    sizes: Vec<(f32, f32)>,
    /// The zoom a person chose, or none while a page is as wide as there is room.
    zoom: Option<f32>,
    width: Pixels,
    heights: Rc<Vec<Size<Pixels>>>,
    painted: HashMap<usize, Painted>,
    scroll: VirtualListScrollHandle,
    /// The page to begin with, until it was scrolled to.
    first: Option<usize>,
}
/// A page as it was painted for a zoom; empty while it is being painted, and where it cannot be.
struct Painted {
    zoom: f32,
    picture: Option<Arc<RenderImage>>,
}

/// Opens a file as a PDF, or tells that it is none that can be read.
pub fn open(bytes: Vec<u8>) -> Option<Arc<Pdf>> {
    // A damaged file must not take the client with it.
    let pdf = catch_unwind(AssertUnwindSafe(|| Pdf::new(bytes)))
        .ok()?
        .ok()?;
    (!pdf.pages().is_empty()).then(|| Arc::new(pdf))
}

fn paint(pdf: &Pdf, page: usize, scale: f32) -> Option<Arc<RenderImage>> {
    let pixmap = catch_unwind(AssertUnwindSafe(|| {
        let page = &pdf.pages()[page];
        let (width, height) = page.render_dimensions();
        let scale = scale.min(LONGEST / width.max(height).max(1.));
        hayro::render(
            page,
            &RenderCache::new(),
            &InterpreterSettings::default(),
            &RenderSettings::default(),
            &PixmapSettings {
                x_scale: scale,
                y_scale: scale,
                bg_color: WHITE,
            },
        )
    }))
    .ok()?;
    let (width, height) = (pixmap.width().into(), pixmap.height().into());
    let mut bytes = pixmap.data_as_u8_slice().to_vec();
    // The window takes blue first.
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let picture = RgbaImage::from_raw(width, height, bytes)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(picture)])))
}

impl Pages {
    pub fn new(pdf: Arc<Pdf>, first: Option<usize>) -> Self {
        let sizes = pdf
            .pages()
            .iter()
            .map(|page| page.render_dimensions())
            .collect();
        Self {
            pdf,
            sizes,
            zoom: None,
            width: px(0.),
            heights: Rc::default(),
            painted: HashMap::new(),
            scroll: VirtualListScrollHandle::new(),
            first,
        }
    }

    fn zoom(&self) -> f32 {
        self.zoom.unwrap_or_else(|| {
            let widest = self.sizes.iter().map(|size| size.0).fold(1., f32::max);
            let room = f32::from(self.width) - 2. * GAP;
            (room / widest).clamp(0.1, 1.6)
        })
    }
    fn lay_out(&mut self) {
        let zoom = self.zoom();
        self.heights = Rc::new(
            self.sizes
                .iter()
                .map(|(width, height)| size(px(width * zoom), px(height * zoom + GAP)))
                .collect(),
        );
    }
    fn set_zoom(&mut self, zoom: Option<f32>, cx: &mut Context<Self>) {
        let page = self.page();
        self.zoom = zoom;
        self.lay_out();
        self.scroll.scroll_to_item(page, ScrollStrategy::Top);
        cx.notify();
    }
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let now = self.zoom();
        let next = if by > 0 {
            ZOOMS.iter().find(|zoom| **zoom > now + 0.01)
        } else {
            ZOOMS.iter().rev().find(|zoom| **zoom < now - 0.01)
        };
        if let Some(next) = next {
            self.set_zoom(Some(*next), cx);
        }
    }

    /// The page at the top of what is seen.
    fn page(&self) -> usize {
        let top = -f32::from(self.scroll.offset().y);
        let mut over = 0.;
        for (at, page) in self.heights.iter().enumerate() {
            over += f32::from(page.height);
            // The one that fills most of the upper part.
            if over > top + 0.3 * f32::from(page.height) {
                return at;
            }
        }
        self.heights.len().saturating_sub(1)
    }
    fn turn(&mut self, by: isize, cx: &mut Context<Self>) {
        let last = self.sizes.len().saturating_sub(1);
        let page = self.page().saturating_add_signed(by).min(last);
        self.scroll.scroll_to_item(page, ScrollStrategy::Top);
        cx.notify();
    }

    fn draw_page(&mut self, at: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let zoom = self.zoom();
        let scale = zoom * window.scale_factor();
        if self
            .painted
            .get(&at)
            .is_none_or(|painted| painted.zoom != scale)
        {
            // The old picture stays, stretched, until the new one is there.
            let picture = self.painted.remove(&at).and_then(|painted| painted.picture);
            self.painted.insert(
                at,
                Painted {
                    zoom: scale,
                    picture,
                },
            );
            let pdf = self.pdf.clone();
            cx.work(
                move |_| paint(&pdf, at, scale),
                move |this, picture, cx| {
                    if let Some(painted) = this.painted.get_mut(&at)
                        && painted.zoom == scale
                    {
                        painted.picture = picture.or(painted.picture.take());
                        cx.notify();
                    }
                },
            );
        }
        let (width, height) = self.sizes[at];
        let picture = self
            .painted
            .get(&at)
            .and_then(|painted| painted.picture.clone());
        // Another name than the empty paper's, for whoever has to know whether it can be read already.
        let name = if picture.is_some() { "painted" } else { "page" };
        let outline = cx.paint().outline_variant;
        row()
            .w_full()
            .justify_center()
            .pb(px(GAP))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(px(width * zoom))
                    .h(px(height * zoom))
                    .border_1()
                    .border_color(outline)
                    // Paper is white, in the dark as well.
                    .bg(gpui::white())
                    .shadow_sm()
                    .children(picture.map(|picture| img(picture).size_full()))
                    .named(format!("{name} {}", at + 1)),
            )
            .into_any_element()
    }
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(first) = self.first.filter(|_| !self.heights.is_empty()) {
            self.first = None;
            let last = self.sizes.len() - 1;
            self.scroll
                .scroll_to_item(first.min(last), ScrollStrategy::Top);
        }
        let paint = cx.paint();
        let view = cx.entity();
        let measured = canvas(
            {
                let view = view.clone();
                move |bounds, _, cx| {
                    view.update(cx, |this, cx| {
                        if (this.width - bounds.size.width).abs() > px(1.) {
                            this.width = bounds.size.width;
                            this.lay_out();
                            cx.notify();
                        }
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let (page, count) = (self.page() + 1, self.sizes.len());
        let percent = SharedString::from(format!("{:.0}%", self.zoom() * 100.));
        let button = |id: &'static str, icon: &str, text: &str, cx: &gpui::App| {
            icon_button(id, icon, cx.text(text)).small()
        };
        let bar = row()
            .absolute()
            .bottom(px(16.))
            .w_full()
            .justify_center()
            .child(
                row()
                    .gap(px(4.))
                    .px(px(8.))
                    .h(px(36.))
                    .rounded_full()
                    .occlude()
                    .bg(paint.surface)
                    .border_1()
                    .border_color(paint.outline_variant)
                    .shadow_md()
                    .child(
                        button("page-before", "keyboard_arrow_up", "drive.pages.before", cx)
                            .disabled(page == 1)
                            .on_click(cx.listener(|this, _, _, cx| this.turn(-1, cx)))
                            .named("page-before"),
                    )
                    .child(
                        div()
                            .relative()
                            .child(format!("{page} / {count}"))
                            .named("page"),
                    )
                    .child(
                        button("page-after", "keyboard_arrow_down", "drive.pages.after", cx)
                            .disabled(page == count)
                            .on_click(cx.listener(|this, _, _, cx| this.turn(1, cx)))
                            .named("page-after"),
                    )
                    .child(
                        button("smaller", "zoom_out", "drive.pages.smaller", cx)
                            .on_click(cx.listener(|this, _, _, cx| this.step(-1, cx)))
                            .named("smaller"),
                    )
                    .child(quiet(percent, cx))
                    .child(
                        button("larger", "zoom_in", "drive.pages.larger", cx)
                            .on_click(cx.listener(|this, _, _, cx| this.step(1, cx)))
                            .named("larger"),
                    )
                    .child(
                        button("fit", "fit_width", "drive.pages.fit", cx)
                            .on_click(cx.listener(|this, _, _, cx| this.set_zoom(None, cx)))
                            .named("fit"),
                    ),
            );
        column()
            .size_full()
            .relative()
            .bg(paint.surface_container)
            .child(measured)
            .child(
                v_virtual_list(
                    view,
                    "pages",
                    self.heights.clone(),
                    |this, range, window, cx| {
                        let near = range.start.saturating_sub(NEAR)..range.end + NEAR;
                        this.painted.retain(|at, _| near.contains(at));
                        range
                            .map(|at| this.draw_page(at, window, cx))
                            .collect::<Vec<_>>()
                    },
                )
                .track_scroll(&self.scroll)
                .pt(px(GAP)),
            )
            .vertical_scrollbar(&self.scroll)
            .child(bar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of 200 by 100 points with a red square in its lower left corner.
    pub const LETTER: &str = "%PDF-1.4
1 0 obj <</Type/Catalog/Pages 2 0 R>> endobj
2 0 obj <</Type/Pages/Kids[3 0 R]/Count 1>> endobj
3 0 obj <</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R>> endobj
4 0 obj <</Length 23>> stream
1 0 0 rg 0 0 50 50 re f
endstream endobj
trailer <</Root 1 0 R>>
%%EOF";

    #[test]
    fn a_page_is_painted_with_its_colors_the_right_way_up() {
        let pdf = open(LETTER.into()).expect("the letter is a PDF");
        let picture = paint(&pdf, 0, 1.).expect("it has a page");
        let size = picture.size(0);
        assert_eq!((size.width.0, size.height.0), (200, 100));
        let bytes = picture.as_bytes(0).unwrap();
        let pixel = |x: usize, y: usize| &bytes[(y * 200 + x) * 4..][..3];
        assert_eq!(pixel(10, 90), [0, 0, 255], "red, with blue first");
        assert_eq!(pixel(150, 10), [255, 255, 255]);
    }

    #[test]
    fn what_is_no_pdf_is_none() {
        assert!(open(b"not a PDF at all".to_vec()).is_none());
        assert!(open(vec![]).is_none());
    }
}

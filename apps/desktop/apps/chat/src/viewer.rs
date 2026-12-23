//! A picture or a text file as large as the window allows, with what can be done with it.

use crate::card::route_of;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, KeyDownEvent,
    ObjectFit, ParentElement, Pixels, Render, ScrollHandle, SharedString, Size, Styled, Window,
    div, point, prelude::*, px, uniform_list,
};
use gpui_component::{ActiveTheme, Disableable, WindowExt};
use ows_client::{Api, transfer};
use ows_ui::{
    Answer, CallError, Calls, Loaded, Named, Words, open,
    parts::{empty, failed, icon_button, quiet, row, waiting},
    picture::picture,
};
use std::io::Read;

const STEP: f32 = 0.5;
const MOST: f32 = 4.;
/// How much of a text file is shown.
const TEXT: u64 = 2 * 1024 * 1024;
/// What a line shows at the most. Nobody reads further, and drawing it would take long.
const LETTERS: usize = 2000;

/// Whether a file can be shown here.
pub fn shows(name: &str, media_type: Option<&str>) -> bool {
    let kind = media_type.or_else(|| transfer::media_type(name));
    kind.is_some_and(|kind| kind.starts_with("image/") || is_text(kind))
}
fn is_text(kind: &str) -> bool {
    kind.starts_with("text/") || matches!(kind, "application/json" | "application/xml")
}

/// Shows an uploaded file of the workspace over everything else.
pub fn show(
    id: &str,
    name: SharedString,
    media_type: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) {
    let kind = media_type.or_else(|| transfer::media_type(&name));
    let text = kind.is_some_and(is_text);
    let view = cx.new(|cx| Viewer::new(id.to_owned(), name, text, window, cx));
    let size = window.viewport_size();
    let focus = view.read(cx).focus.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        let head = view.update(cx, Viewer::head);
        dialog.w(size.width * 0.86).title(head).child(view.clone())
    });
    window.focus(&focus, cx);
}

struct Lines {
    all: Vec<SharedString>,
    /// The file goes on behind them.
    cut: bool,
}

struct Viewer {
    id: String,
    name: SharedString,
    /// The lines of a text file. A picture has none.
    lines: Option<Loaded<Lines>>,
    zoom: f32,
    stage: Size<Pixels>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}
impl Viewer {
    fn new(
        id: String,
        name: SharedString,
        text: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let whole = window.viewport_size();
        let mut this = Self {
            id,
            name,
            lines: text.then_some(Loaded::Waiting),
            zoom: 1.,
            stage: Size {
                width: whole.width * 0.86 - px(48.),
                height: whole.height * 0.68,
            },
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
        };
        if text {
            this.read(cx);
        }
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let path = transfer::content_of(&self.id);
        cx.work(
            move |api| text_of(&api, &path),
            |this, answer, cx| {
                this.lines = Some(match answer {
                    Ok(lines) => Loaded::Ready(lines),
                    Err(error) => Loaded::Failed(error),
                });
                cx.notify();
            },
        );
    }
    fn zoom(&mut self, to: f32, cx: &mut Context<Self>) {
        let to = to.clamp(1., MOST);
        // What is in the middle stays there.
        let middle = point(self.stage.width * 0.5, self.stage.height * 0.5);
        let from = self.scroll.offset() - middle;
        let ratio = to / self.zoom;
        self.scroll
            .set_offset(point(from.x * ratio, from.y * ratio) + middle);
        self.zoom = to;
        cx.notify();
    }

    fn head(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let button = |name: &'static str,
                      icon: &str,
                      label: &str,
                      off: bool,
                      to: f32,
                      cx: &mut Context<Self>| {
            icon_button(name, icon, cx.text(label))
                .disabled(off)
                .on_click(cx.listener(move |this, _, _, cx| this.zoom(to, cx)))
                .named(name)
        };
        let now = self.zoom;
        let zoom = self.lines.is_none().then(|| {
            let percent = SharedString::from(format!("{}%", (now * 100.).round()));
            row()
                .child(button(
                    "zoom-out",
                    "zoom_out",
                    "chat.media.zoomOut",
                    now <= 1.,
                    now - STEP,
                    cx,
                ))
                .child(
                    quiet(percent.clone(), cx)
                        .relative()
                        .named(format!("zoom {percent}")),
                )
                .child(button(
                    "zoom-in",
                    "zoom_in",
                    "chat.media.zoomIn",
                    now >= MOST,
                    now + STEP,
                    cx,
                ))
                .child(button(
                    "zoom-reset",
                    "fit_screen",
                    "chat.media.reset",
                    now == 1.,
                    1.,
                    cx,
                ))
        });
        let (id, name) = (self.id.clone(), self.name.clone());
        let save = icon_button("save-picture", "download", cx.text("chat.media.download"));
        let save = save.on_click(move |_, window, cx| crate::card::save(&id, &name, window, cx));
        let route = route_of(&self.id, "upload");
        let there = icon_button(
            "picture-in-drive",
            "open_in_new",
            cx.text("chat.media.openInDrive"),
        );
        let there = there.on_click(move |_, window, cx| {
            window.close_dialog(cx);
            open(route.clone(), window, cx);
        });
        row()
            .gap(px(4.))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .mr(px(8.))
                    .child(self.name.clone()),
            )
            .children(zoom)
            .child(save.named("save-picture"))
            .child(there.named("picture-in-drive"))
            .into_any_element()
    }
    fn picture(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let path = transfer::content_of(&self.id);
        let Some(shown) = picture(&path, window, cx) else {
            return waiting(cx).into_any_element();
        };
        let size = self.stage;
        let shown = shown.w(size.width * self.zoom).h(size.height * self.zoom);
        div()
            .id("picture-stage")
            .size_full()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .child(shown.object_fit(ObjectFit::Contain))
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    this.zoom(if this.zoom > 1. { 1. } else { 2. }, cx);
                }
            }))
            .into_any_element()
    }
    fn text(&self, lines: &Loaded<Lines>, cx: &mut Context<Self>) -> AnyElement {
        match lines {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.lines = Some(Loaded::Waiting);
                    this.read(cx);
                    cx.notify();
                });
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(lines) if lines.all.is_empty() => {
                empty("description", cx.text("chat.media.empty"), None, cx).into_any_element()
            }
            Loaded::Ready(lines) => {
                let view: Entity<Self> = cx.entity();
                let count = lines.all.len();
                let list = uniform_list("text-lines", count, move |range, _, cx| {
                    let Some(Loaded::Ready(lines)) = &view.read(cx).lines else {
                        return vec![];
                    };
                    let shown = lines.all[range].iter();
                    let shown = shown.map(|line| div().whitespace_nowrap().child(line.clone()));
                    shown.collect()
                });
                let cut = lines
                    .cut
                    .then(|| quiet(cx.text("chat.media.truncated"), cx));
                ows_ui::parts::column()
                    .size_full()
                    .gap(px(8.))
                    .child(
                        list.flex_1()
                            .font_family(cx.theme().mono_font_family.clone())
                            .text_size(px(13.)),
                    )
                    .children(cut)
                    .into_any_element()
            }
        }
    }
}
impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = match &self.lines {
            None => self.picture(window, cx),
            Some(lines) => self.text(lines, cx),
        };
        let zooms = self.lines.is_none();
        div()
            .relative()
            .track_focus(&self.focus)
            .w_full()
            .h(self.stage.height)
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                let to = match event.keystroke.key.as_str() {
                    "+" | "=" => this.zoom + STEP,
                    "-" => this.zoom - STEP,
                    "0" => 1.,
                    _ => return,
                };
                if zooms {
                    cx.stop_propagation();
                    this.zoom(to, cx);
                }
            }))
            .child(shown)
            .named("picture-viewer")
    }
}

/// The beginning of a text file, by its lines.
fn text_of(api: &Api, path: &str) -> Answer<Lines> {
    let (_, content) = api.open(path)?;
    let mut bytes = vec![];
    let read = content.take(TEXT + 1).read_to_end(&mut bytes);
    read.map_err(|_| CallError::Unreadable(path.to_owned()))?;
    let cut = bytes.len() as u64 > TEXT;
    bytes.truncate(TEXT as usize);
    let text = String::from_utf8_lossy(&bytes);
    let line = |line: &str| {
        let shown: String = line.chars().take(LETTERS).collect();
        shown.replace('\t', "    ").into()
    };
    Ok(Lines {
        all: text.lines().map(line).collect(),
        cut,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn pictures_and_texts_are_shown_and_nothing_else() {
        assert!(super::shows("van.png", None));
        assert!(super::shows("list.txt", None));
        assert!(super::shows("anything", Some("text/csv")));
        assert!(!super::shows("plan.pdf", None));
        assert!(!super::shows("van.png", Some("application/zip")));
    }
}

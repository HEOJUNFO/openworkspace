//! Draws the text of a message: paragraphs, lists, quotes and code. It can be selected across messages, and what it
//! links to can be clicked.

use crate::{
    profile::open_person,
    stickers,
    text::{Block, Color, EVERYONE, Inline, Mark},
};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, CursorStyle, DispatchPhase, Div, Element, ElementId,
    FontStyle, FontWeight, GlobalElementId, HighlightStyle, Hitbox, HitboxBehavior, Hsla,
    InspectorElementId, IntoElement, LayoutId, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, SharedString, StrikethroughStyle, Styled, StyledText,
    Subscription, UnderlineStyle, Window, div, fill, px,
};
use gpui_base::{TextSelectionHandle, TextSelectionRegistration, TextSelectionRun};
use gpui_component::ActiveTheme;
use ows_ui::{
    Paints, Workspace,
    look::hsla,
    open_link,
    parts::{column, row},
};
use std::{cell::Cell, ops::Range, rc::Rc};

/// The author chose these: they are the same in every look, as the packs' `rich-text` colors are. Black is the
/// look's own text color, which can be read in the dark too.
pub fn shade(color: Color, cx: &App) -> Hsla {
    match color {
        Color::Black => cx.paint().on_surface,
        Color::Red => hsla(0xf443_36ff),
        Color::Blue => hsla(0x2196_f3ff),
        Color::Green => hsla(0x4caf_50ff),
        Color::Yellow => hsla(0xffc1_07ff),
        Color::Grey => hsla(0x9e9e_9eff),
    }
}

/// Where a part of a text leads.
#[derive(Clone)]
enum Leads {
    Link(SharedString),
    Person { id: String, name: String },
}
impl Leads {
    fn follow(&self, window: &mut Window, cx: &mut App) {
        match self {
            Self::Link(address) => open_link(address, window, cx),
            Self::Person { id, name } => open_person(id, name, window, cx),
        }
    }
}

/// A run of text laid out in one piece: what it says, how each part looks, and where it leads.
#[derive(Default)]
struct Laid {
    text: String,
    styles: Vec<(Range<usize>, HighlightStyle)>,
    code: Vec<Range<usize>>,
    links: Vec<(Range<usize>, Leads)>,
    /// Where an emoji that is a picture stands, and where the picture is.
    pictures: Vec<(usize, String)>,
}
/// The room in a line that a picture is drawn over: as wide as a letter is high, and a little more.
const ROOM: &str = "\u{2003}\u{2009}";

impl Laid {
    fn push(&mut self, words: &str, style: HighlightStyle) -> Range<usize> {
        let start = self.text.len();
        self.text.push_str(words);
        let place = start..self.text.len();
        if !words.is_empty() {
            self.styles.push((place.clone(), style));
        }
        place
    }

    fn add(&mut self, nodes: &[Inline], style: HighlightStyle, me: &str, cx: &App) {
        let paint = cx.paint();
        let named = |mine: bool| HighlightStyle {
            color: Some(paint.primary),
            font_weight: Some(FontWeight::MEDIUM),
            background_color: mine.then_some(paint.primary_container),
            ..style
        };
        for node in nodes {
            match node {
                Inline::Text(words) => {
                    let mut from = 0;
                    for (place, path) in stickers::within(words) {
                        self.push(&words[from..place.start], style);
                        let room = self.push(ROOM, style);
                        self.pictures.push((room.start, path));
                        from = place.end;
                    }
                    self.push(&words[from..], style);
                }
                Inline::Code(words) => {
                    let ground = Some(paint.surface_container);
                    let style = HighlightStyle {
                        background_color: ground,
                        ..style
                    };
                    let place = self.push(words, style);
                    self.code.push(place);
                }
                Inline::Link { href, text } => {
                    let style = HighlightStyle {
                        color: Some(paint.primary),
                        underline: Some(UnderlineStyle {
                            thickness: px(1.),
                            ..Default::default()
                        }),
                        ..style
                    };
                    let place = self.push(text, style);
                    self.links.push((place, Leads::Link(href.clone().into())));
                }
                Inline::Mention { kind, id, text } => {
                    let person = kind == "person";
                    let place = self.push(text, named(person && id == me));
                    if person {
                        let (id, name) = (id.clone(), text.trim_start_matches('@').to_owned());
                        self.links.push((place, Leads::Person { id, name }));
                    }
                }
                Inline::Everyone => _ = self.push(EVERYONE, named(true)),
                Inline::Marked(mark, children) => {
                    let mut style = style;
                    match mark {
                        Mark::Bold => style.font_weight = Some(FontWeight::BOLD),
                        Mark::Italic => style.font_style = Some(FontStyle::Italic),
                        Mark::Strike => {
                            style.strikethrough = Some(StrikethroughStyle {
                                thickness: px(1.),
                                ..Default::default()
                            });
                        }
                        Mark::Underline => {
                            style.underline = Some(UnderlineStyle {
                                thickness: px(1.),
                                ..Default::default()
                            });
                        }
                        Mark::Color(color) => style.color = Some(shade(*color, cx)),
                        Mark::Code => {}
                    }
                    self.add(children, style, me, cx);
                }
            }
        }
    }

    fn words(self, id: ElementId, cx: &App) -> Words {
        let text = SharedString::from(self.text);
        let family = cx.theme().mono_font_family.clone();
        let code = self.code.into_iter().map(|place| (place, family.clone()));
        Words {
            id,
            styled: StyledText::new(text.clone())
                .with_highlights(self.styles)
                .with_font_family_overrides(code.collect::<Vec<_>>()),
            text,
            links: self.links.into(),
            pictures: self.pictures,
            drawn: vec![],
        }
    }
}

/// The blocks of a message, one under the other. `id` tells one message's text from another's.
pub fn blocks(id: &str, blocks: &[Block], cx: &App) -> Div {
    let paint = cx.paint();
    let me = &Workspace::of(cx).me.user.id;
    let line = |at: String, nodes: &[Inline]| {
        let mut laid = Laid::default();
        laid.add(nodes, HighlightStyle::default(), me, cx);
        laid.words(ElementId::Name(format!("{id} {at}").into()), cx)
    };
    let whole = column().gap(px(4.)).min_w_0().line_height(px(21.));
    whole.children(blocks.iter().enumerate().map(|(at, block)| {
        match block {
            Block::Paragraph(nodes) => div().min_w_0().child(line(at.to_string(), nodes)),
            Block::Quote(nodes) => div()
                .min_w_0()
                .pl(px(10.))
                .border_l_3()
                .border_color(paint.outline)
                .child(line(at.to_string(), nodes)),
            Block::Code(code) => {
                let mut laid = Laid::default();
                let place = laid.push(code, HighlightStyle::default());
                laid.code.push(place);
                div()
                    .min_w_0()
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(paint.surface_container)
                    .text_size(px(13.))
                    .child(laid.words(ElementId::Name(format!("{id} {at}").into()), cx))
            }
            Block::List { ordered, items } => {
                let items = items.iter().enumerate().map(|(number, nodes)| {
                    let sign = if *ordered {
                        format!("{}.", number + 1)
                    } else {
                        "\u{2022}".to_owned()
                    };
                    row()
                        .items_start()
                        .gap(px(8.))
                        .child(div().w(px(18.)).flex_none().text_right().child(sign))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(line(format!("{at}.{number}"), nodes)),
                        )
                });
                column().children(items.collect::<Vec<_>>())
            }
        }
    }))
}

/// Text that is selected with what stands around it, and whose links open.
pub struct Words {
    id: ElementId,
    text: SharedString,
    styled: StyledText,
    links: Rc<[(Range<usize>, Leads)]>,
    pictures: Vec<(usize, String)>,
    drawn: Vec<AnyElement>,
}

/// What stays between two frames.
#[derive(Clone)]
pub struct Kept {
    selection: TextSelectionHandle,
    /// The link the mouse went down on, and whether it is over one.
    pressed: Rc<Cell<Option<usize>>>,
    over: Rc<Cell<bool>>,
    _refresh: Rc<Subscription>,
}

impl Element for Words {
    type RequestLayoutState = Kept;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Kept) {
        let global = global.expect("an element with an id has a global one");
        let kept = window.with_element_state(global, |kept: Option<Kept>, window| {
            let kept = kept.unwrap_or_else(|| {
                let selection = TextSelectionHandle::new(self.text.clone(), cx);
                let refresh = selection.refresh_window_on_change(window, cx);
                Kept {
                    selection,
                    pressed: Rc::default(),
                    over: Rc::default(),
                    _refresh: Rc::new(refresh),
                }
            });
            (kept.clone(), kept)
        });
        let (layout, ()) = self.styled.request_layout(None, inspector, window, cx);
        (layout, kept)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Kept,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        self.styled
            .prepaint(None, inspector, bounds, &mut (), window, cx);
        let layout = self.styled.layout().clone();
        let style = window.text_style();
        let size = f32::from(style.font_size.to_pixels(window.rem_size())) * 1.2;
        for (at, path) in &self.pictures {
            let place = layout.position_for_index(*at);
            let picture = stickers::drawn(path, size, window, cx);
            if let (Some(mut place), Some(picture)) = (place, picture) {
                place.y += (layout.line_height() - px(size)) / 2.;
                let mut picture = picture.into_any_element();
                picture.prepaint_as_root(place, AvailableSpace::min_size(), window, cx);
                self.drawn.push(picture);
            }
        }
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        kept: &mut Kept,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let registration = TextSelectionRegistration::new(hitbox.clone(), bounds)
            .with_text_bounds(vec![bounds])
            .with_rendered_element(&kept.selection, window, cx)
            .in_paint_order();
        kept.selection.register(registration, window, cx);
        let layout = self.styled.layout().clone();
        let run = TextSelectionRun::new(self.text.clone(), layout.clone(), bounds);
        let selected = kept.selection.update_runs(&[run], cx);
        let color = cx.paint().primary.opacity(0.22);
        for place in selected.ranges().iter().flatten() {
            let ends = (
                layout.position_for_index(place.start),
                layout.position_for_index(place.end),
            );
            if let (Some(start), Some(end)) = ends {
                for lit in lines(start, end, bounds, layout.line_height()) {
                    window.paint_quad(fill(lit, color));
                }
            }
        }
        self.styled
            .paint(None, inspector, bounds, &mut (), &mut (), window, cx);
        for picture in &mut self.drawn {
            picture.paint(window, cx);
        }
        if self.links.is_empty() {
            return;
        }

        let (links, area) = (self.links.clone(), hitbox.clone());
        let link_at = Rc::new(move |position: Point<Pixels>, window: &Window| {
            let at = layout.index_for_position(position).ok()?;
            let found = links.iter().position(|(place, _)| place.contains(&at));
            found.filter(|_| area.is_hovered(window))
        });
        if link_at(window.mouse_position(), window).is_some() {
            window.set_cursor_style(CursorStyle::PointingHand, hitbox);
        }
        window.on_mouse_event({
            let (link_at, over) = (link_at.clone(), kept.over.clone());
            move |event: &MouseMoveEvent, phase, window, _| {
                let now = link_at(event.position, window).is_some();
                if phase == DispatchPhase::Bubble && over.replace(now) != now {
                    window.refresh();
                }
            }
        });
        window.on_mouse_event({
            let (link_at, pressed) = (link_at.clone(), kept.pressed.clone());
            move |event: &MouseDownEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble {
                    pressed.set(link_at(event.position, window));
                }
            }
        });
        window.on_mouse_event({
            let (links, pressed) = (self.links.clone(), kept.pressed.clone());
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                // Let go somewhere else, it was a selection.
                let link = pressed
                    .take()
                    .filter(|at| link_at(event.position, window) == Some(*at));
                if let Some(at) = link {
                    links[at].1.follow(window, cx);
                }
            }
        });
    }
}

/// The ground of a selection from one place to another, line by line.
fn lines(
    start: Point<Pixels>,
    end: Point<Pixels>,
    bounds: Bounds<Pixels>,
    line: Pixels,
) -> Vec<Bounds<Pixels>> {
    let corner = |x, y| Point::new(x, y);
    if start.y == end.y {
        return vec![Bounds::from_corners(start, corner(end.x, end.y + line))];
    }
    let mut out = vec![Bounds::from_corners(
        start,
        corner(bounds.right(), start.y + line),
    )];
    if end.y > start.y + line {
        out.push(Bounds::from_corners(
            corner(bounds.left(), start.y + line),
            corner(bounds.right(), end.y),
        ));
    }
    out.push(Bounds::from_corners(
        corner(bounds.left(), end.y),
        corner(end.x, end.y + line),
    ));
    out
}

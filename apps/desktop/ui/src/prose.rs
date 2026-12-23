//! Text others wrote, such as a message's: each part of it may look different, it can be selected across the pieces it
//! is drawn in, and what it links to can be clicked.

use crate::Paints;
use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, Element, ElementId, GlobalElementId, HighlightStyle,
    Hitbox, HitboxBehavior, InspectorElementId, LayoutId, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, SharedString, StyledText, Subscription, TextLayout, Window, fill,
};
use gpui_base::{TextSelectionHandle, TextSelectionRegistration, TextSelectionRun};
use std::{cell::Cell, ops::Range, rc::Rc};

type Links = Rc<[(Range<usize>, SharedString)]>;
type Open = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Over = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;

/// One run of text, laid out in one piece.
pub struct Prose {
    id: ElementId,
    text: SharedString,
    styled: StyledText,
    links: Links,
    open: Open,
    over: Option<Over>,
}

impl Prose {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self {
            id: id.into(),
            styled: StyledText::new(text.clone()),
            text,
            links: Rc::new([]),
            open: Rc::new(|link, window, cx| crate::open_link(link, window, cx)),
            over: None,
        }
    }
    /// How its parts look, in their order.
    pub fn styles(mut self, styles: Vec<(Range<usize>, HighlightStyle)>) -> Self {
        self.styled = self.styled.with_highlights(styles);
        self
    }
    /// Parts in another font than the rest, such as code.
    pub fn fonts(mut self, fonts: Vec<(Range<usize>, SharedString)>) -> Self {
        self.styled = self.styled.with_font_family_overrides(fonts);
        self
    }
    /// Where its parts lead. They look as `styles` says.
    pub fn links(mut self, links: Vec<(Range<usize>, SharedString)>) -> Self {
        self.links = links.into();
        self
    }
    /// What a click on a link does. Without it, the link opens as every link of the client does.
    pub fn on_open(
        mut self,
        open: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = Rc::new(open);
        self
    }
    /// Told of the link the mouse is over, and of none when it leaves, so that a reader sees where a link leads.
    pub fn on_over(
        mut self,
        over: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.over = Some(Rc::new(over));
        self
    }
}

/// What stays between two frames.
#[derive(Clone)]
pub struct Kept {
    selection: TextSelectionHandle,
    /// The link the mouse went down on, and the one it is over.
    pressed: Rc<Cell<Option<usize>>>,
    over: Rc<Cell<Option<usize>>>,
    _refresh: Rc<Subscription>,
}

impl Element for Prose {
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
            for lit in lines(place, &layout, bounds) {
                window.paint_quad(fill(lit, color));
            }
        }
        self.styled
            .paint(None, inspector, bounds, &mut (), &mut (), window, cx);
        #[cfg(feature = "testing")]
        for (place, _) in self.links.iter() {
            if let Some(first) = lines(place, &layout, bounds).into_iter().next() {
                crate::tour::stands(format!("link {}", &self.text[place.clone()]), first, window);
            }
        }
        if !self.links.is_empty() {
            self.listen(layout, kept, hitbox, window);
        }
    }
}

impl Prose {
    fn listen(&self, layout: TextLayout, kept: &Kept, hitbox: &Hitbox, window: &mut Window) {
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
            let (link_at, kept, links) = (link_at.clone(), kept.over.clone(), self.links.clone());
            let over = self.over.clone();
            move |event: &MouseMoveEvent, phase, window, cx| {
                let now = link_at(event.position, window);
                if phase == DispatchPhase::Bubble && kept.replace(now) != now {
                    if let Some(over) = &over {
                        over(now.map(|at| &links[at].1), window, cx);
                    }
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
            let open = self.open.clone();
            move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                // Let go somewhere else, it was a selection.
                let link = pressed
                    .take()
                    .filter(|at| link_at(event.position, window) == Some(*at));
                if let Some(at) = link {
                    open(&links[at].1, window, cx);
                }
            }
        });
    }
}

/// Where a part of the text stands, line by line.
fn lines(place: &Range<usize>, layout: &TextLayout, bounds: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let ends = (
        layout.position_for_index(place.start),
        layout.position_for_index(place.end),
    );
    let (Some(start), Some(end)) = ends else {
        return vec![];
    };
    let (line, corner) = (layout.line_height(), |x, y| Point::new(x, y));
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

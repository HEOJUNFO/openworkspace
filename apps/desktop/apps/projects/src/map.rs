//! The drawing of the connections: the project in the middle, what belongs to it around, each kind in a sector of its
//! own; two projects that are compared stand left and right, with what they share between them.

use std::collections::HashMap;

use gpui::{
    AnyElement, Bounds, Context, CursorStyle, EventEmitter, FontWeight, Hsla, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, Render,
    ScrollEvent, SharedString, Window, canvas, div, hsla, point, prelude::*, px,
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, icon_button, row, symbol},
    people::person,
};

use crate::relations::{CATEGORIES, Group};

/// How high the map is beside the rest of a project.
const HEIGHT: f32 = 600.;
const NODE: f32 = 30.;
/// With more things than this, only those that matter now carry their name.
const NAMED: usize = 26;

/// The color of a kind of thing, the same in light and dark.
pub fn color(category: &str) -> Hsla {
    let hue = CATEGORIES
        .iter()
        .find(|one| one.0 == category)
        .map_or(0.6, |one| one.2);
    hsla(hue, 0.55, 0.42, 1.)
}
pub fn icon(category: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|one| one.0 == category)
        .map_or("link", |one| one.1)
}

/// Spreads some things over a sector in as many rings as they need.
fn fan(
    count: usize,
    (from, to): (f32, f32),
    (radius, gap, step): (f32, f32, f32),
) -> Vec<(f32, f32)> {
    let mut places = vec![];
    let mut radius = radius;
    while places.len() < count {
        let room = (((to - from) * radius / gap).floor() as usize).max(1);
        let some = room.min(count - places.len());
        for at in 0..some {
            let angle = from + (to - from) * (at as f32 + 0.5) / some as f32;
            places.push((radius * angle.cos(), radius * angle.sin()));
        }
        radius += step;
    }
    places
}
/// Where each thing stands, in the order they came, by its kind and by whether the first, the second or both of the
/// projects have it.
pub fn places(all: &[(&'static str, bool, bool)], comparing: bool) -> Vec<(f32, f32)> {
    use std::f32::consts::{PI, TAU};
    let size = if all.len() <= NAMED {
        (190., 122., 112.)
    } else {
        (170., 46., 48.)
    };
    let mut places = vec![(0., 0.); all.len()];
    if comparing {
        let of = |first: bool, second: bool| {
            let some = all
                .iter()
                .enumerate()
                .filter(move |(_, one)| (one.1, one.2) == (first, second));
            some.map(|(at, _)| at).collect::<Vec<_>>()
        };
        let both = of(true, true);
        let columns = both.len().div_ceil(8).max(1);
        for (at, id) in both.iter().enumerate() {
            let (x, y) = ((at % columns) as f32, (at / columns) as f32);
            let rows = both.len().div_ceil(columns) as f32;
            places[*id] = (
                (x - (columns as f32 - 1.) / 2.) * 120.,
                (y - (rows - 1.) / 2.) * 64.,
            );
        }
        let side = 240. + columns as f32 * 60.;
        for (own, middle, angles) in [
            (of(true, false), -side, (PI * 0.6, PI * 1.4)),
            (of(false, true), side, (-PI * 0.4, PI * 0.4)),
        ] {
            for (id, (x, y)) in own.iter().zip(fan(own.len(), angles, size)) {
                places[*id] = (x + middle, y);
            }
        }
        return places;
    }
    let kinds = CATEGORIES.iter().filter_map(|(kind, _, _)| {
        let some = all.iter().enumerate().filter(|(_, one)| one.0 == *kind);
        let some = some.map(|(at, _)| at).collect::<Vec<_>>();
        (!some.is_empty()).then_some(some)
    });
    let kinds = kinds.collect::<Vec<_>>();
    // A large kind has more room, but a small one is still seen.
    let wide = |some: &Vec<usize>| (some.len() as f32).sqrt();
    let all = kinds.iter().map(wide).sum::<f32>();
    let mut from = -PI / 2.;
    for some in &kinds {
        let to = from + TAU * wide(some) / all;
        let edge = 0.05_f32.min((to - from) / 6.);
        for (id, place) in some
            .iter()
            .zip(fan(some.len(), (from + edge, to - edge), size))
        {
            places[*id] = place;
        }
        from = to;
    }
    places
}

/// One line between two things, by their places in the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub from: usize,
    pub to: usize,
    pub guessed: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    /// The projects by id and title.
    pub projects: Vec<(String, String)>,
    pub groups: Vec<Group>,
    pub lines: Vec<Line>,
    pub chosen: Option<String>,
    /// Only what touches the chosen one is drawn strongly.
    pub focused: bool,
}
pub enum Said {
    Choose(String),
}

/// A line as it is painted: from where to where, in which color, how wide, and whether it is a guess.
type Stroke = ((f32, f32), (f32, f32), Hsla, f32, bool);

pub struct Map {
    drawn: Drawn,
    places: Vec<(f32, f32)>,
    zoom: f32,
    pan: Point<Pixels>,
    hold: Option<Point<Pixels>>,
    shown: Bounds<Pixels>,
    /// It has the window to itself, and as much of its height as the tools leave.
    pub wide: bool,
    high: f32,
    over: Option<usize>,
}
impl EventEmitter<Said> for Map {}
impl Map {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            drawn: Drawn::default(),
            places: vec![],
            zoom: 1.,
            pan: Point::default(),
            hold: None,
            shown: Bounds::default(),
            wide: false,
            high: HEIGHT,
            over: None,
        }
    }
    pub fn show(&mut self, drawn: Drawn, cx: &mut Context<Self>) {
        let same = |a: &Group, b: &Group| a.item().key == b.item().key;
        let before = &self.drawn.groups;
        let known = before.len() == drawn.groups.len()
            && before.iter().zip(&drawn.groups).all(|(a, b)| same(a, b))
            && self.drawn.projects == drawn.projects;
        if !known {
            let comparing = drawn.projects.len() > 1;
            let of = |group: &Group, at: usize| {
                drawn
                    .projects
                    .get(at)
                    .is_some_and(|project| group.of(&project.0))
            };
            let all = drawn
                .groups
                .iter()
                .map(|group| (group.item().category, of(group, 0), of(group, 1)))
                .collect::<Vec<_>>();
            self.places = places(&all, comparing);
            self.over = None;
            self.drawn = drawn;
            self.fit();
        } else {
            self.drawn = drawn;
        }
        cx.notify();
    }
    /// Shows all of it.
    fn fit(&mut self) {
        self.pan = Point::default();
        let wide = f32::from(self.shown.size.width).max(560.);
        let (mut x, mut y) = (220_f32, 160_f32);
        for place in self.places.iter().chain(&self.roots()) {
            (x, y) = (x.max(place.0.abs() + 110.), y.max(place.1.abs() + 50.));
        }
        self.zoom = (wide / 2. / x).min(self.high / 2. / y).clamp(0.12, 1.3);
    }
    fn zoom(&mut self, by: f32, cx: &mut Context<Self>) {
        let zoom = (self.zoom * by).clamp(0.1, 3.);
        // What is in the middle stays there.
        self.pan *= zoom / self.zoom;
        self.zoom = zoom;
        cx.notify();
    }
    fn at(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let middle = (f32::from(self.shown.size.width) / 2., self.high / 2.);
        (
            middle.0 + x * self.zoom + f32::from(self.pan.x),
            middle.1 + y * self.zoom + f32::from(self.pan.y),
        )
    }
    fn roots(&self) -> Vec<(f32, f32)> {
        if self.drawn.projects.len() < 2 {
            return vec![(0., 0.)];
        }
        let shared = self
            .drawn
            .groups
            .iter()
            .filter(|group| group.shared)
            .count();
        let side = 300. + shared.div_ceil(8).max(1) as f32 * 40.;
        vec![(-side, 0.), (side, 0.)]
    }

    fn draw_lines(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let (faint, plain, strong) = (paint.outline_variant, paint.outline, paint.primary);
        let guess = paint.warning;
        let chosen = self.chosen();
        let mut lines: Vec<Stroke> = vec![];
        for (root, project) in self.roots().into_iter().zip(&self.drawn.projects) {
            for (group, place) in self.drawn.groups.iter().zip(&self.places) {
                if group.of(&project.0) {
                    lines.push((self.at(root), self.at(*place), faint, 1., false));
                }
            }
        }
        for line in &self.drawn.lines {
            let touches = chosen == Some(line.from) || chosen == Some(line.to);
            if self.drawn.focused && !touches {
                continue;
            }
            let (from, to) = (
                self.at(self.places[line.from]),
                self.at(self.places[line.to]),
            );
            let color = match (touches, line.guessed) {
                (_, true) => guess,
                (true, _) => strong,
                _ => plain.opacity(0.6),
            };
            lines.push((from, to, color, if touches { 2. } else { 1. }, line.guessed));
        }
        let view = cx.entity().downgrade();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                let _ = view.update(cx, |this, cx| {
                    let first = this.shown.size.width == px(0.);
                    this.shown = bounds;
                    if first {
                        this.fit();
                        cx.notify();
                    }
                });
                for (from, to, color, wide, dashed) in &lines {
                    let mut path = PathBuilder::stroke(px(*wide));
                    if *dashed {
                        path = path.dash_array(&[px(5.), px(4.)]);
                    }
                    path.move_to(bounds.origin + point(px(from.0), px(from.1)));
                    path.line_to(bounds.origin + point(px(to.0), px(to.1)));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, *color);
                    }
                }
            },
        )
        .absolute()
        .size_full()
    }
    fn chosen(&self) -> Option<usize> {
        let chosen = self.drawn.chosen.as_ref()?;
        self.drawn
            .groups
            .iter()
            .position(|group| group.item().key == *chosen)
    }
    fn draw_node(
        &self,
        at: usize,
        near: &HashMap<usize, bool>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let paint = cx.paint();
        let item = self.drawn.groups[at].item();
        let (x, y) = self.at(self.places[at]);
        let wide = f32::from(self.shown.size.width);
        if x < -80. || y < -40. || x > wide + 80. || y > self.high + 40. {
            return None;
        }
        let size = (NODE * self.zoom).clamp(8., 38.);
        let chosen = self.chosen() == Some(at);
        let touched = chosen || near.contains_key(&at);
        let few = self.drawn.groups.len() <= NAMED && self.zoom > 0.55;
        let named = few || chosen || self.over == Some(at) || touched && near.len() <= 14;
        let faded = self.drawn.focused && !touched;
        let ground = color(item.category);
        let face = match &item.person {
            Some(id) => person(id, item.title.clone(), None, size, cx).into_any_element(),
            None => row()
                .size(px(size))
                .justify_center()
                .rounded_full()
                .bg(ground)
                .text_color(gpui::white())
                .when(size > 18., |node| {
                    node.child(symbol(icon(item.category)).size(px(size * 0.55)))
                })
                .into_any_element(),
        };
        let key = item.key.clone();
        let title = named.then(|| {
            div()
                .absolute()
                .top(px(size + 4.))
                .left(px(size / 2. - 60.))
                .w(px(120.))
                .flex()
                .justify_center()
                .child(
                    div()
                        .max_w(px(120.))
                        .px(px(5.))
                        .rounded(px(5.))
                        .bg(paint.surface)
                        .text_size(px(11.))
                        .truncate()
                        .when(chosen, |title| title.font_weight(FontWeight::BOLD))
                        .child(item.title.clone()),
                )
        });
        let node = div()
            .id(("node", at))
            .absolute()
            .left(px(x - size / 2.))
            .top(px(y - size / 2.))
            .size(px(size))
            .rounded_full()
            .cursor_pointer()
            .when(faded, |node| node.opacity(0.35))
            .when(chosen, |node| {
                node.border_2().border_color(paint.focus_ring)
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.over = over.then_some(at);
                cx.notify();
            }))
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(Said::Choose(key.clone()))))
            .child(face)
            .children(title);
        Some(
            node.named(format!("node {}", item.title))
                .into_any_element(),
        )
    }
}
impl Render for Map {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let room = f32::from(window.viewport_size().height) - 240.;
        self.high = if self.wide { room.max(HEIGHT) } else { HEIGHT };
        let chosen = self.chosen();
        let mut near = HashMap::new();
        for line in &self.drawn.lines {
            if chosen == Some(line.from) {
                near.insert(line.to, line.guessed);
            } else if chosen == Some(line.to) {
                near.insert(line.from, line.guessed);
            }
        }
        // What matters now is drawn last, so that nothing lies above it.
        let mut order = (0..self.drawn.groups.len()).collect::<Vec<_>>();
        order.sort_by_key(|at| {
            (
                chosen == Some(*at) || self.over == Some(*at),
                near.contains_key(at),
            )
        });
        let nodes = order
            .into_iter()
            .filter_map(|at| self.draw_node(at, &near, cx))
            .collect::<Vec<_>>();
        let roots = self
            .roots()
            .into_iter()
            .zip(&self.drawn.projects)
            .map(|(place, project)| {
                let (x, y) = self.at(place);
                div()
                    .absolute()
                    .left(px(x - 90.))
                    .top(px(y - 20.))
                    .w(px(180.))
                    .flex()
                    .justify_center()
                    .child(
                        row()
                            .max_w(px(180.))
                            .h(px(40.))
                            .gap(px(8.))
                            .px(px(12.))
                            .rounded(px(10.))
                            .bg(paint.primary)
                            .text_color(paint.on_primary)
                            .child(symbol("folder_open").size(px(18.)))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(project.1.clone()),
                            ),
                    )
            });
        let roots = roots.collect::<Vec<_>>();
        let zooms = [
            ("map-in", "zoom_in", "projects.graph.zoomIn", 1.25_f32),
            ("map-out", "zoom_out", "projects.graph.zoomOut", 0.8),
            ("map-fit", "fit_width", "projects.graph.reset", 0.),
        ];
        let zooms = zooms.map(|(id, icon, label, by)| {
            icon_button(id, icon, cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if by > 0. {
                        this.zoom(by, cx);
                    } else {
                        this.fit();
                        cx.notify();
                    }
                }))
                .named(id)
        });
        let grabbed = self.hold.is_some();
        div()
            .id("connections")
            .relative()
            .h(px(self.high))
            .w_full()
            .rounded(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .overflow_hidden()
            .cursor(if grabbed {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.hold = Some(event.position);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if let Some(from) = this.hold {
                    if event.pressed_button.is_none() {
                        this.hold = None;
                    } else {
                        this.pan += event.position - from;
                        this.hold = Some(event.position);
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.hold = None;
                    cx.notify();
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                // The wheel alone goes on scrolling the page.
                if event.modifiers.secondary(cx) {
                    let by = f32::from(event.delta.pixel_delta(px(20.)).y);
                    this.zoom((by / 300.).exp(), cx);
                    cx.stop_propagation();
                }
            }))
            .child(self.draw_lines(cx))
            .children(roots)
            .children(nodes)
            .child(
                column()
                    .absolute()
                    .right(px(10.))
                    .bottom(px(10.))
                    .rounded(px(8.))
                    .bg(paint.surface)
                    .border_1()
                    .border_color(paint.outline_variant)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .children(zooms),
            )
            .named(SharedString::from("map"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(places: &[(f32, f32)], least: f32) -> bool {
        places.iter().enumerate().all(|(at, one)| {
            places[at + 1..]
                .iter()
                .all(|other| (one.0 - other.0).hypot(one.1 - other.1) >= least)
        })
    }

    #[test]
    fn nothing_lies_on_something_else() {
        for count in [1, 6, 26, 27, 200, 900] {
            let all = (0..count)
                .map(|at| (CATEGORIES[at * 7 % CATEGORIES.len()].0, true, false))
                .collect::<Vec<_>>();
            assert!(apart(&places(&all, false), NODE), "{count} things");
            let two = (0..count)
                .map(|at| ("task", at % 3 != 0, at % 3 != 1))
                .collect::<Vec<_>>();
            assert!(
                apart(&places(&two, true), NODE),
                "{count} things of two projects"
            );
        }
    }

    #[test]
    fn what_both_have_stands_between_them() {
        let all = [
            ("task", true, false),
            ("file", true, true),
            ("task", false, true),
        ];
        let places = places(&all, true);
        assert!(places[0].0 < places[1].0 && places[1].0 < places[2].0);
    }
}

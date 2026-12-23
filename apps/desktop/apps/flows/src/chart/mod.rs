//! The flowchart of a definition, drawn with GPUI: cards for steps, places between them where one is put in, paths side
//! by side and loops in frames. The editor and a run's page show the same picture; only the editor changes it.

mod layout;

use crate::{
    model::tree::{self, Kind, Node, STARTER, Slot, walk},
    words,
};
use gpui::{
    AnyElement, App, Bounds, Context, EventEmitter, FocusHandle, Focusable, Hsla, IntoElement,
    KeyDownEvent, PathBuilder, Pixels, Point, Render, Role, ScrollEvent, ScrollHandle,
    SharedString, Window, canvas, div, point, prelude::*, px, size,
};
use gpui_component::menu::{ContextMenuExt, DropdownMenu, PopupMenu};
use layout::{CARD, Card, Label, Layout, Place};
use ows_ui::{
    Named, Paints, Words,
    palette::Paint,
    parts::{column, icon_button, menu_item, row, symbol},
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// What the person did on the chart.
#[derive(Clone, Debug)]
pub enum Act {
    Select(String),
    /// To put a step in at a place.
    Insert(Slot),
    Move(String, Slot),
    Copy(String),
    Remove(String),
}

/// How a step went in a run, or what is wrong with it.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub label: SharedString,
    pub kind: String,
}
#[derive(Clone, Debug, Default)]
pub struct Face {
    pub line: SharedString,
    pub state: Option<State>,
    /// An error keeps the flow from being turned on; the rest are advice.
    pub problem: Option<(bool, SharedString)>,
}

pub struct Chart {
    nodes: Vec<Node>,
    starter: (&'static str, SharedString),
    faces: HashMap<String, Face>,
    folded: HashSet<String>,
    layout: Layout,
    selected: Option<String>,
    inserting: Option<Slot>,
    /// Whether steps are put in, moved and taken out here.
    pub editable: bool,
    zoom: f32,
    /// The chart is brought into the window once its size is known.
    fit: bool,
    scroll: ScrollHandle,
    focus: FocusHandle,
}
impl EventEmitter<Act> for Chart {}
impl Focusable for Chart {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// A card on its way to another place.
#[derive(Clone)]
struct Carried {
    pointer: String,
    icon: &'static str,
    title: SharedString,
}
impl Render for Carried {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        row()
            .gap(px(8.))
            .px(px(12.))
            .h(px(40.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.primary)
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .shadow_md()
            .child(symbol(self.icon).size(px(18.)))
            .child(self.title.clone())
    }
}

const LEAST: f32 = 0.3;
const MOST: f32 = 1.5;
/// Around the chart, so that its edge can be scrolled away from the window's.
const MARGIN: f32 = 40.;

impl Chart {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            nodes: vec![],
            starter: ("play_arrow", SharedString::default()),
            faces: HashMap::new(),
            folded: HashSet::new(),
            layout: Layout::default(),
            selected: None,
            inserting: None,
            editable: false,
            zoom: 1.,
            fit: true,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
        }
    }

    pub fn show(
        &mut self,
        definition: &Value,
        faces: HashMap<String, Face>,
        cx: &mut Context<Self>,
    ) {
        self.nodes = tree::read(definition);
        self.starter = (
            words::starter_icon(definition),
            cx.text("flows.chart.starter"),
        );
        self.faces = faces;
        self.lay();
        cx.notify();
    }
    fn lay(&mut self) {
        self.layout = Layout::new(&self.nodes, &self.folded);
    }

    /// Marks a step and brings it into view, out of any choice that is folded over it.
    pub fn select(&mut self, pointer: Option<String>, cx: &mut Context<Self>) {
        if self.selected == pointer {
            return;
        }
        if let Some(pointer) = &pointer {
            self.folded
                .retain(|folded| !pointer.starts_with(&format!("{folded}/")));
            self.lay();
            self.bring(pointer);
        }
        self.selected = pointer;
        cx.notify();
    }
    pub fn insert_at(&mut self, slot: Option<Slot>, cx: &mut Context<Self>) {
        self.inserting = slot;
        cx.notify();
    }

    fn bring(&self, pointer: &str) {
        let (Some(card), seen) = (self.layout.card_at(pointer), self.scroll.bounds()) else {
            return;
        };
        if seen.size.width <= px(0.) {
            return;
        }
        let top = px((card.y + MARGIN) * self.zoom);
        let left = px((card.x + MARGIN) * self.zoom) + self.indent(seen.size.width);
        let mut offset = self.scroll.offset();
        let within = |offset: &mut Pixels, start: Pixels, length: f32, room: Pixels| {
            let length = px(length * self.zoom);
            if start + *offset < px(16.) {
                *offset = px(16.) - start;
            } else if start + length + *offset > room - px(16.) {
                *offset = room - px(16.) - start - length;
            }
            *offset = (*offset).min(px(0.));
        };
        within(&mut offset.y, top, CARD.1, seen.size.height);
        within(&mut offset.x, left, CARD.0, seen.size.width);
        self.scroll.set_offset(offset);
    }
    /// How far a chart that is narrower than the window stands from its edge.
    fn indent(&self, room: Pixels) -> Pixels {
        ((room - px((self.layout.width + 2. * MARGIN) * self.zoom)) / 2.).max(px(0.))
    }

    pub fn zoom(&self) -> i64 {
        (self.zoom * 100.).round() as i64
    }
    pub fn zoom_by(&mut self, steps: i32, cx: &mut Context<Self>) {
        let tens = (self.zoom * 10.).round() + steps as f32;
        self.zoom_to(tens / 10., cx);
    }
    fn zoom_to(&mut self, zoom: f32, cx: &mut Context<Self>) {
        let zoom = zoom.clamp(LEAST, MOST);
        let seen = self.scroll.bounds().size;
        let offset = self.scroll.offset();
        // What is in the middle of the window stays there.
        let ratio = zoom / self.zoom;
        let kept =
            |offset: Pixels, room: Pixels| (offset * ratio - room / 2. * (ratio - 1.)).min(px(0.));
        self.scroll.set_offset(point(
            kept(offset.x, seen.width),
            kept(offset.y, seen.height),
        ));
        self.zoom = zoom;
        cx.notify();
    }
    /// Shows the whole chart, as large as it can be.
    pub fn fit(&mut self, cx: &mut Context<Self>) {
        let seen = self.scroll.bounds().size;
        if seen.width <= px(0.) {
            return;
        }
        let across = seen.width / px(self.layout.width + 2. * MARGIN);
        let down = seen.height / px(self.layout.height + 2. * MARGIN);
        self.zoom = across.min(down).clamp(LEAST, 1.);
        self.scroll.set_offset(Point::default());
        cx.notify();
    }

    pub fn fold(&mut self, pointer: &str, cx: &mut Context<Self>) {
        if !self.folded.remove(pointer) {
            self.folded.insert(pointer.to_owned());
        }
        self.lay();
        cx.notify();
    }

    fn node(&self, pointer: &str) -> Option<&Node> {
        walk(&self.nodes)
            .into_iter()
            .find(|node| node.pointer == pointer)
    }
    /// How many steps stand in the sequence of a step.
    fn beside(&self, slot: &Slot) -> usize {
        self.layout
            .places
            .iter()
            .filter(|place| place.slot.sequence == slot.sequence)
            .count()
            .saturating_sub(1)
    }

    fn pressed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let secondary = modifiers.secondary(cx);
        let from = self.selected.clone();
        let steps = from.as_ref().filter(|from| *from != STARTER).cloned();
        let direction = match key {
            "up" => (0., -1.),
            "down" => (0., 1.),
            "left" => (-1., 0.),
            "right" => (1., 0.),
            _ => (0., 0.),
        };
        if direction != (0., 0.) && !secondary {
            if modifiers.alt {
                let (true, Some(pointer)) = (self.editable && direction.1 != 0., steps) else {
                    return;
                };
                let slot = tree::slot(&pointer);
                let index = if direction.1 < 0. {
                    slot.index.checked_sub(1)
                } else {
                    (slot.index + 1 < self.beside(&slot)).then_some(slot.index + 2)
                };
                if let Some(index) = index {
                    cx.emit(Act::Move(pointer, Slot { index, ..slot }));
                }
            } else {
                let next = match &from {
                    Some(from) => self
                        .layout
                        .towards(from, direction)
                        .map(|card| card.pointer.clone()),
                    None => Some(STARTER.to_owned()),
                };
                if let Some(next) = next {
                    cx.emit(Act::Select(next));
                }
            }
        } else if secondary && matches!(key, "=" | "+") {
            self.zoom_by(1, cx);
        } else if secondary && key == "-" {
            self.zoom_by(-1, cx);
        } else if secondary && key == "0" {
            self.fit(cx);
        } else if self.editable && matches!(key, "delete" | "backspace") {
            if let Some(pointer) = steps {
                cx.emit(Act::Remove(pointer));
            }
        } else if self.editable && secondary && key == "d" {
            if let Some(pointer) = steps {
                cx.emit(Act::Copy(pointer));
            }
        } else if self.editable && matches!(key, "a" | "insert") && !secondary {
            // After the marked step, and at the start of the flow after what starts it.
            let slot = match steps {
                Some(pointer) => {
                    let slot = tree::slot(&pointer);
                    Slot {
                        index: slot.index + 1,
                        ..slot
                    }
                }
                None => tree::slot(""),
            };
            cx.emit(Act::Insert(slot));
        } else {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    fn scrolled(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !event.modifiers.secondary(cx) {
            return;
        }
        let turned = event.delta.pixel_delta(window.line_height()).y / px(1.);
        self.zoom_to(self.zoom * (1. + turned / 400.), cx);
        cx.stop_propagation();
    }

    fn menu(
        &self,
        pointer: &str,
        cx: &Context<Self>,
    ) -> impl Fn(PopupMenu, &App) -> PopupMenu + use<> {
        let chart = cx.entity();
        let pointer = pointer.to_owned();
        let slot = tree::slot(&pointer);
        let last = slot.index + 1 >= self.beside(&slot);
        move |menu, cx| {
            let item = |name: &'static str, icon, label: &str, act: Act| {
                let chart = chart.clone();
                menu_item(name, icon, cx.text(label)).on_click(move |_, _, cx| {
                    chart.update(cx, |_, cx| cx.emit(act.clone()));
                })
            };
            let to = |index| {
                Act::Move(
                    pointer.clone(),
                    Slot {
                        sequence: slot.sequence.clone(),
                        index,
                    },
                )
            };
            menu.item(
                item(
                    "step-up",
                    "arrow_upward",
                    "flows.panel.moveUp",
                    to(slot.index.saturating_sub(1)),
                )
                .disabled(slot.index == 0),
            )
            .item(
                item(
                    "step-down",
                    "arrow_downward",
                    "flows.panel.moveDown",
                    to(slot.index + 2),
                )
                .disabled(last),
            )
            .item(item(
                "step-copy",
                "content_copy",
                "flows.more.copyStep",
                Act::Copy(pointer.clone()),
            ))
            .separator()
            .item(item(
                "step-remove",
                "delete",
                "flows.panel.remove",
                Act::Remove(pointer.clone()),
            ))
        }
    }

    fn card(&self, card: &Card, seen: &Seen, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let zoom = self.zoom;
        let at = |length: f32| px(length * zoom);
        let pointer = card.pointer.clone();
        let node = self.node(&pointer);
        let (icon, title) = node.map_or_else(
            || self.starter.clone(),
            |node| (words::node_icon(node), words::node_title(node, cx)),
        );
        let face = self.faces.get(&pointer).cloned().unwrap_or_default();
        let selected = self.selected.as_ref() == Some(&pointer) && self.inserting.is_none();
        let state = face.state.as_ref().map(|state| {
            let (ground, ink) = state_colors(&state.kind, &paint);
            div()
                .flex_none()
                .px(at(7.))
                .rounded(at(9.))
                .text_size(at(11.))
                .bg(ground)
                .text_color(ink)
                .child(state.label.clone())
        });
        let edge = match (&face.problem, selected) {
            (_, true) => paint.primary,
            (Some((true, _)), _) => paint.error,
            _ => paint.outline_variant,
        };
        let name = node.map_or("starter", |node| &node.name).to_owned();
        let folds = node.filter(|node| !node.inside().is_empty()).map(|node| {
            let folded = self.folded.contains(&node.pointer);
            let inside: Vec<_> = node.inside();
            let count: usize = inside.iter().map(|(_, steps)| walk(steps).len()).sum();
            (folded, count)
        });
        let carried = Carried {
            pointer: pointer.clone(),
            icon,
            title: title.clone(),
        };
        let line = match (&face.problem, folds) {
            (Some((_, problem)), _) => problem.clone(),
            (None, Some((true, count))) => {
                cx.text_with("flows.chart.folded", &[("count", count.into())])
            }
            _ => face.line.clone(),
        };
        let line_ink = match &face.problem {
            Some((true, _)) => paint.error,
            _ => paint.on_surface_variant,
        };
        let said = format!("{title}. {line}");
        let whole = row()
            .id(SharedString::from(format!("card {pointer}")))
            .role(Role::Button)
            .aria_label(said)
            .aria_selected(selected)
            .absolute()
            .left(at(card.x + MARGIN) + seen.indent)
            .top(at(card.y + MARGIN))
            .w(at(CARD.0))
            .h(at(CARD.1))
            .gap(at(12.))
            .px(at(12.))
            .rounded(at(12.))
            .border_1()
            .border_color(edge)
            .bg(paint.surface)
            .when(selected, |card| card.shadow_md())
            .hover(|card| card.border_color(paint.primary))
            .cursor_pointer()
            .on_click(cx.listener({
                let pointer = pointer.clone();
                move |this, _, window, cx| {
                    window.focus(&this.focus, cx);
                    cx.emit(Act::Select(pointer.clone()));
                }
            }))
            .child(
                row()
                    .flex_none()
                    .justify_center()
                    .size(at(36.))
                    .rounded(at(10.))
                    .bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
                    .child(symbol(icon).size(at(20.))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row().gap(at(6.)).child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(at(14.))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(title),
                        ),
                    )
                    .when(!line.is_empty(), |text| {
                        text.child(
                            div()
                                .truncate()
                                .text_size(at(12.))
                                .text_color(line_ink)
                                .child(line),
                        )
                    }),
            )
            .children(state)
            .when(matches!(face.problem, Some((false, _))), |card| {
                card.child(
                    symbol("info")
                        .size(at(16.))
                        .text_color(paint.on_surface_variant),
                )
            });
        let small = zoom < 0.55;
        let whole = whole.when_some(folds.filter(|_| !small), |card, (folded, _)| {
            let label = cx.text(if folded {
                "flows.chart.unfold"
            } else {
                "flows.chart.fold"
            });
            let icon = if folded {
                "keyboard_arrow_down"
            } else {
                "keyboard_arrow_up"
            };
            card.child(
                icon_button(SharedString::from(format!("fold {pointer}")), icon, label)
                    .on_click(cx.listener({
                        let pointer = pointer.clone();
                        move |this, _, _, cx| this.fold(&pointer, cx)
                    }))
                    .named(format!("fold {name}")),
            )
        });
        if !self.editable || node.is_none() {
            return whole.named(format!("step {name}")).into_any_element();
        }
        let (menu, right) = (self.menu(&pointer, cx), self.menu(&pointer, cx));
        let group = SharedString::from(format!("over {pointer}"));
        whole
            .group(group.clone())
            .on_drag(carried, |carried, _, _, cx| cx.new(|_| carried.clone()))
            .when(!small, |card| {
                card.child(
                    div()
                        .when(!selected, |more| {
                            more.invisible().group_hover(group, |more| more.visible())
                        })
                        .child(
                            icon_button(
                                SharedString::from(format!("manage {pointer}")),
                                "more_vert",
                                cx.text("flows.chart.manage"),
                            )
                            .named(format!("manage {name}"))
                            .dropdown_menu(move |popup, _, cx| menu(popup, cx)),
                        ),
                )
            })
            .named(format!("step {name}"))
            .context_menu(move |popup, _, cx| right(popup, cx))
            .into_any_element()
    }

    fn place(&self, place: &Place, seen: &Seen, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let zoom = self.zoom;
        let at = |length: f32| px(length * zoom);
        let slot = place.slot.clone();
        let open = self.inserting.as_ref() == Some(&slot);
        let label = cx.text(if place.last {
            "flows.add.title"
        } else {
            "flows.chart.add"
        });
        let width = if place.last { 150. } else { 26. };
        let name = format!("place {}#{}", slot.sequence, slot.index);
        let round = row()
            .id(SharedString::from(name.clone()))
            .role(Role::Button)
            .aria_label(label.clone())
            .justify_center()
            .gap(at(4.))
            .w(at(width))
            .h(at(26.))
            .rounded_full()
            .border_1()
            .border_color(if open {
                paint.primary
            } else {
                paint.outline_variant
            })
            .bg(if open { paint.primary } else { paint.surface })
            .text_color(if open {
                paint.on_primary
            } else {
                paint.on_surface_variant
            })
            .hover(|place| {
                place.border_color(paint.primary).text_color(if open {
                    paint.on_primary
                } else {
                    paint.primary
                })
            })
            .cursor_pointer()
            .on_click(cx.listener({
                let slot = slot.clone();
                move |_, _, _, cx| cx.emit(Act::Insert(slot.clone()))
            }))
            .drag_over::<Carried>(move |place, _, _, _| {
                place.bg(paint.primary).text_color(paint.on_primary)
            })
            .on_drop(cx.listener(move |_, carried: &Carried, _, cx| {
                cx.emit(Act::Move(carried.pointer.clone(), slot.clone()));
            }))
            .child(symbol("add").size(at(16.)))
            .when(place.last, |button| {
                button.child(div().text_size(at(12.)).child(label))
            })
            .named(name);
        div()
            .absolute()
            .left(at(place.x + MARGIN - width / 2.) + seen.indent)
            .top(at(place.y + MARGIN - 13.))
            .child(round)
            .into_any_element()
    }

    fn label(&self, label: &Label, seen: &Seen, cx: &mut Context<Self>) -> Option<AnyElement> {
        let paint = cx.paint();
        let at = |length: f32| px(length * self.zoom);
        let node = self.node(&label.pointer)?;
        let (words, more) = match &node.kind {
            Kind::Branch(_, paths) => {
                let path = paths.get(label.part)?;
                let when = path.when.as_ref().map_or_else(
                    || cx.text("flows.condition.fallback").to_string(),
                    |when| words::condition(when, cx),
                );
                (SharedString::from(path.label.clone()), when)
            }
            Kind::Try(..) => {
                let id = ["flows.chart.tryBody", "flows.chart.catchBody"][label.part.min(1)];
                (cx.text(id), String::new())
            }
            _ => return None,
        };
        let (pointer, name) = (label.pointer.clone(), format!("path {words}"));
        Some(
            row()
                .absolute()
                .left(at(label.x + MARGIN - label.width / 2.) + seen.indent)
                .top(at(label.y + MARGIN - 14.))
                .w(at(label.width))
                .h(at(28.))
                .justify_center()
                .child(
                    row()
                        .id(SharedString::from(format!("{pointer} {}", label.part)))
                        .max_w_full()
                        .gap(at(6.))
                        .h(at(26.))
                        .px(at(10.))
                        .rounded_full()
                        .bg(paint.surface_container_high)
                        .text_size(at(12.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(Act::Select(pointer.clone()));
                        }))
                        .child(
                            div()
                                .flex_none()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(words),
                        )
                        .when(!more.is_empty(), |label| {
                            label.child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(paint.on_surface_variant)
                                    .child(more),
                            )
                        })
                        .named(name),
                )
                .into_any_element(),
        )
    }
}

/// The part of the chart that is in the window, in its own measures.
struct Seen {
    top: f32,
    bottom: f32,
    left: f32,
    right: f32,
    indent: Pixels,
}
impl Seen {
    fn has(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        y + height >= self.top && y <= self.bottom && x + width >= self.left && x <= self.right
    }
}

pub fn state_colors(kind: &str, paint: &Paint) -> (Hsla, Hsla) {
    match kind {
        "done" => (paint.success_container, paint.on_success_container),
        "failed" => (paint.error_container, paint.on_error_container),
        "waiting" | "confirm" | "retrying" => (paint.warning_container, paint.on_warning_container),
        "running" => (paint.primary_container, paint.on_primary_container),
        _ => (paint.surface_container_high, paint.on_surface_variant),
    }
}

/// A line with rounded corners.
fn trace(corners: &[Point<Pixels>], width: Pixels, round: f32, color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(width);
    path.move_to(corners[0]);
    let towards = |from: Point<Pixels>, to: Point<Pixels>| {
        let (x, y) = ((to.x - from.x) / px(1.), (to.y - from.y) / px(1.));
        let length = x.abs().max(y.abs());
        let part = if length > 0. {
            (round / length).min(0.5)
        } else {
            0.
        };
        point(from.x + px(x * part), from.y + px(y * part))
    };
    for corner in corners.windows(3) {
        path.line_to(towards(corner[1], corner[0]));
        path.curve_to(towards(corner[1], corner[2]), corner[1]);
    }
    path.line_to(corners[corners.len() - 1]);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

impl Render for Chart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let bounds = self.scroll.bounds();
        if self.fit && bounds.size.width > px(0.) {
            self.fit = false;
            // A long flow is read from its start; one that is too wide is made to fit.
            let across = bounds.size.width / px(self.layout.width + 2. * MARGIN);
            self.zoom = across.clamp(0.6, 1.);
        }
        if bounds.size.width <= px(0.) {
            cx.notify();
        }
        let zoom = self.zoom;
        let (width, height) = (
            self.layout.width + 2. * MARGIN,
            self.layout.height + 2. * MARGIN,
        );
        let offset = self.scroll.offset();
        let indent = self.indent(bounds.size.width);
        let known = bounds.size.width > px(0.);
        let units = |pixels: Pixels| pixels / px(zoom) - MARGIN;
        let seen = Seen {
            top: units(-offset.y) - 80.,
            bottom: if known {
                units(bounds.size.height - offset.y) + 80.
            } else {
                f32::MAX
            },
            left: units(-offset.x - indent) - 80.,
            right: if known {
                units(bounds.size.width - offset.x - indent) + 80.
            } else {
                f32::MAX
            },
            indent,
        };
        let frames = self.layout.frames.clone();
        let lines: Vec<_> = self
            .layout
            .lines
            .iter()
            .filter(|line| {
                let of = |pick: fn(&(f32, f32)) -> f32| {
                    let all = line.iter().map(pick);
                    all.fold((f32::MAX, f32::MIN), |(low, high), one| {
                        (low.min(one), high.max(one))
                    })
                };
                let ((left, right), (top, bottom)) = (of(|at| at.0), of(|at| at.1));
                seen.has(left, top, right - left, bottom - top)
            })
            .cloned()
            .collect();
        let drawn = canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, (), window, _| {
                let place = |x: f32, y: f32| {
                    let moved = point(px((x + MARGIN) * zoom) + indent, px((y + MARGIN) * zoom));
                    bounds.origin + moved
                };
                for frame in &frames {
                    let area = Bounds::new(
                        place(frame.x, frame.y),
                        size(px(frame.width * zoom), px(frame.height * zoom)),
                    );
                    window.paint_quad(
                        gpui::fill(area, paint.surface_container.opacity(0.55))
                            .corner_radii(px(16. * zoom)),
                    );
                }
                for line in &lines {
                    let corners: Vec<_> = line.iter().map(|(x, y)| place(*x, *y)).collect();
                    trace(&corners, px(1.5), 10. * zoom, paint.outline, window);
                }
            },
        )
        .absolute()
        .size_full();
        let cards: Vec<_> = self
            .layout
            .cards
            .iter()
            .filter(|card| seen.has(card.x, card.y, CARD.0, CARD.1))
            .map(|card| self.card(card, &seen, cx))
            .collect();
        let labels: Vec<_> = self
            .layout
            .labels
            .iter()
            .filter(|label| seen.has(label.x - label.width / 2., label.y, label.width, 28.))
            .filter_map(|label| self.label(label, &seen, cx))
            .collect();
        let places: Vec<_> = self
            .layout
            .places
            .iter()
            .filter(|place| self.editable && seen.has(place.x - 80., place.y, 160., 26.))
            .map(|place| self.place(place, &seen, cx))
            .collect();
        div()
            .id("chart")
            .key_context("Chart")
            .track_focus(&self.focus)
            .tab_index(0)
            .relative()
            .size_full()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .bg(paint.page)
            .on_key_down(cx.listener(Self::pressed))
            .on_scroll(cx.listener(Self::scrolled))
            .on_pinch(cx.listener(|this, event: &gpui::PinchEvent, _, cx| {
                this.zoom_to(this.zoom * (1. + event.delta), cx);
            }))
            .child(
                div()
                    .relative()
                    .min_w_full()
                    .min_h_full()
                    .w(px(width * zoom))
                    .h(px(height * zoom))
                    .child(drawn)
                    .children(labels)
                    .children(places)
                    .children(cards),
            )
            .named("chart")
    }
}

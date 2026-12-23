//! The timeline: every task as a bar over the days, with what waits for what, milestones, the deadline, and the events
//! above. Bars are moved by whole days with the mouse; exact times are in the task itself.

mod draw;
mod head;

use crate::{
    axis::{Axis, Moved, Part, WIDTHS, between, days_of, shift},
    extras::Place,
    goal::{Goal, Record},
    plan::turns_back,
    sources::{Item, Kind},
    task,
};
use gpui::{
    App, Bounds, Context, Entity, EventEmitter, IntoElement, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Render, ScrollHandle, Window, canvas, div, point, prelude::*, px,
};
use jiff::civil::Date;
use ows_api::projects::project_get::{Plan, Project};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, empty, quiet, row, toast},
};
use serde_json::json;

pub use head::{list_day, show};

const ROW: f32 = 46.;
const NAMES: f32 = 240.;
const DAYS: f32 = 44.;
const EVENTS: f32 = 32.;

/// Something is dragged: a bar, a line from a bar to the task that waits for it, or a stretch of days.
#[derive(Clone, Debug)]
enum Hold {
    Bar {
        id: String,
        part: Part,
        /// The planned days below the bar, not the bar.
        plan: bool,
        from: Pixels,
        days: i32,
    },
    Line {
        id: String,
        at: Point<Pixels>,
    },
    Days {
        first: i32,
        last: i32,
    },
}

/// One line of the timeline.
#[derive(Clone, Debug)]
struct Line {
    item: Item,
    span: Option<(i32, i32)>,
    plan: Option<(i32, i32)>,
}
impl Line {
    fn place(&self) -> (i32, i32) {
        self.span.or(self.plan).unwrap_or_default()
    }
}

pub struct Gantt {
    goal: Entity<Goal>,
    items: Vec<Item>,
    lines: Vec<Line>,
    axis: Option<Axis>,
    zoom: usize,
    events: bool,
    compare: bool,
    hold: Option<Hold>,
    /// Where the drawn days and lines are, to know what lies below the mouse.
    shown: Bounds<Pixels>,
    scroll: ScrollHandle,
    placed: bool,
}
/// The days that are not planned yet were asked for.
pub struct Unscheduled;
impl EventEmitter<Unscheduled> for Gantt {}

impl Gantt {
    pub fn new(goal: Entity<Goal>, _: &mut Context<Self>) -> Self {
        Self {
            goal,
            items: vec![],
            lines: vec![],
            axis: None,
            zoom: 1,
            events: true,
            compare: true,
            hold: None,
            shown: Bounds::default(),
            scroll: ScrollHandle::new(),
            placed: false,
        }
    }
    fn width(&self) -> f32 {
        WIDTHS[self.zoom]
    }
    /// Takes what is to be drawn: what the filter above left over.
    pub fn show(&mut self, items: Vec<Item>, all: &[Item], cx: &mut Context<Self>) {
        let Some(goal) = self.goal.read(cx).ready() else {
            return;
        };
        let clock = cx.clock();
        let axis = Axis::of(&goal, all, clock.now().date(), &clock.zone);
        // An earlier task makes the axis begin earlier. What was looked at stays where it was.
        if let Some(old) = &self.axis {
            let more = between(axis.origin, old.origin);
            let at = self.scroll.offset();
            self.scroll
                .set_offset(point(at.x - px(more as f32 * self.width()), at.y));
        }
        let plan = goal.plan();
        let featured = plan.featured_events.clone().unwrap_or_default();
        let planned = |id: &str| {
            let one = plan
                .baselines
                .iter()
                .flatten()
                .find(|one| one.task_id == id)?;
            Some((
                axis.index(one.start.parse().ok()?),
                axis.index(one.end.parse().ok()?),
            ))
        };
        let line = |item: &Item| {
            let event = item.kind == Kind::Event;
            if event && !featured.contains(&item.id) {
                return None;
            }
            let span = days_of(item, &clock.zone).map(|(a, b)| (axis.index(a), axis.index(b)));
            let plan = planned(&item.id).filter(|_| self.compare && !event);
            (span.is_some() || plan.is_some()).then(|| Line {
                item: item.clone(),
                span,
                plan,
            })
        };
        self.lines = items.iter().filter_map(line).collect();
        self.items = items;
        self.axis = Some(axis);
        cx.notify();
    }
    fn look_at(&mut self, day: f32, cx: &mut Context<Self>) {
        let wide = self.scroll.bounds().size.width;
        let x = px((day + 0.5) * self.width()) - wide / 2.;
        let y = self.scroll.offset().y;
        self.scroll.set_offset(point(-x.max(px(0.)), y));
        cx.notify();
    }
    fn set_zoom(&mut self, zoom: usize, cx: &mut Context<Self>) {
        let wide = self.scroll.bounds().size.width;
        let middle = f32::from(-self.scroll.offset().x + wide / 2.) / self.width() - 0.5;
        self.zoom = zoom.min(WIDTHS.len() - 1);
        self.look_at(middle, cx);
    }
    /// Shows all of the project at once, as far as the days can be made that narrow.
    fn fit(&mut self, cx: &mut Context<Self>) {
        let Some(axis) = self.axis.clone() else {
            return;
        };
        let wide = f32::from(self.scroll.bounds().size.width);
        let days = (axis.last - axis.first + 3) as f32;
        let fits = WIDTHS.iter().filter(|width| **width * days <= wide).count();
        self.zoom = fits.saturating_sub(1);
        self.look_at((axis.first + axis.last) as f32 / 2., cx);
    }
    fn day_at(&self, x: Pixels) -> i32 {
        (f32::from(x - self.shown.left()) / self.width()).floor() as i32
    }
    /// The task below the mouse.
    fn line_at(&self, at: Point<Pixels>) -> Option<&Line> {
        let line = f32::from(at.y - self.shown.top()) / ROW;
        (line >= 0.)
            .then(|| self.lines.get(line as usize))
            .flatten()
    }

    fn drag(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.hold.is_some() && event.pressed_button != Some(MouseButton::Left) {
            self.hold = None;
            return cx.notify();
        }
        let day = self.day_at(event.position.x);
        let width = self.width();
        match &mut self.hold {
            Some(Hold::Bar { from, days, .. }) => {
                *days = (f32::from(event.position.x - *from) / width).round() as i32;
            }
            Some(Hold::Line { at, .. }) => *at = event.position,
            Some(Hold::Days { last, .. }) => *last = day,
            None => return,
        }
        cx.notify();
    }
    fn drop(&mut self, event: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(hold) = self.hold.take() else { return };
        cx.notify();
        match hold {
            Hold::Bar {
                id,
                part,
                plan,
                days,
                ..
            } => {
                let Some(item) = self.items.iter().find(|item| item.id == id).cloned() else {
                    return;
                };
                if days == 0 {
                    // It was only clicked.
                    self.open(&item, window, cx);
                } else if plan {
                    self.move_plan(&item, days, part, window, cx);
                } else {
                    self.move_task(&item, days, part, window, cx);
                }
            }
            Hold::Line { id, .. } => {
                let to = self.line_at(event.position).map(|line| &line.item);
                let to = to.filter(|item| item.kind == Kind::Task && item.id != id);
                if let Some(to) = to.map(|item| item.id.clone()) {
                    self.connect(id, to, window, cx);
                }
            }
            Hold::Days { first, last } => {
                let Some(axis) = &self.axis else { return };
                let days = Some((axis.at(first.min(last)), axis.at(first.max(last))));
                let draft = task::Draft {
                    days,
                    ..task::Draft::default()
                };
                task::create(&self.goal, draft, window, cx);
            }
        }
    }
    fn move_task(
        &mut self,
        item: &Item,
        days: i32,
        part: Part,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(moved) = shift(item, days, part, &cx.clock().zone) else {
            return ows_ui::parts::toast(cx.text("projects.plan.rangeError"), window, cx);
        };
        let mut input = json!({ "item": item.id, "expectedVersion": item.version });
        let block = matches!(moved, Moved::Block { .. });
        match moved {
            Moved::Block { start, end, zone } => {
                input["start"] = start.strftime("%Y-%m-%dT%H:%M").to_string().into();
                input["end"] = end.strftime("%Y-%m-%dT%H:%M").to_string().into();
                input["timeZone"] = zone.into();
            }
            Moved::Due { due, zone } => {
                input["due"] = due.into();
                if let Some(zone) = zone {
                    input["dueTimeZone"] = zone.into();
                }
            }
        }
        self.goal.update(cx, |goal, cx| {
            let done = |_: &mut Goal, _, window: &mut Window, cx: &mut Context<Goal>| {
                toast(cx.text("projects.plan.saved"), window, cx);
            };
            if block {
                goal.change::<crate::goal::Schedule>(input, window, cx, done);
            } else {
                goal.change::<crate::goal::TaskUpdate>(input, window, cx, done);
            }
        });
    }
    fn move_plan(
        &mut self,
        item: &Item,
        days: i32,
        part: Part,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(goal) = self.goal.read(cx).ready() else {
            return;
        };
        let mut place = Place::of(&goal.plan(), &item.id);
        let moved = |day: &str| {
            use jiff::ToSpan;
            let day = day
                .parse::<Date>()
                .ok()?
                .checked_add(i64::from(days).days());
            day.ok().map(|day| day.to_string())
        };
        if part != Part::End {
            place.start = moved(&place.start).unwrap_or_default();
        }
        if part != Part::Start {
            place.end = moved(&place.end).unwrap_or_default();
        }
        if place.is_wrong() {
            return toast(cx.text("projects.plan.rangeError"), window, cx);
        }
        let id = item.id.clone();
        self.save_plan(move |plan| place.put(plan, &id), window, cx);
    }
    fn connect(
        &mut self,
        before: String,
        after: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(goal) = self.goal.read(cx).ready() else {
            return;
        };
        let links = goal.plan().dependencies;
        if links
            .iter()
            .any(|link| link.before == before && link.after == after)
        {
            return;
        }
        if turns_back(&links, &before, &after) {
            return toast(cx.text("projects.plan.cycle"), window, cx);
        }
        let link = ows_api::projects::project_get::Dependency { before, after };
        self.save_plan(move |plan| plan.dependencies.push(link), window, cx);
    }
    fn save_plan(
        &mut self,
        change: impl FnOnce(&mut Plan),
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.goal.update(cx, |goal, cx| {
            goal.save_plan(change, window, cx, |_, window, cx| {
                toast(cx.text("projects.plan.saved"), window, cx);
            });
        });
    }
    fn open(&mut self, item: &Item, window: &mut Window, cx: &mut Context<Self>) {
        show(&self.goal, item, window, cx);
    }

    fn may_move(&self, goal: &Project, item: &Item, cx: &App) -> bool {
        let task = item.kind == Kind::Task && item.status == "open" && item.editable;
        task && goal.editable() && !self.goal.read(cx).busy
    }
}

impl Render for Gantt {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (Some(goal), Some(axis)) = (self.goal.read(cx).ready(), self.axis.clone()) else {
            return column();
        };
        // The first time it begins where something is, or today.
        if !self.placed && self.scroll.bounds().size.width > px(0.) {
            self.placed = true;
            let day = if self.lines.is_empty() {
                axis.today
            } else {
                axis.today.clamp(axis.first, axis.last)
            };
            self.look_at(day as f32, cx);
        }
        let paint = cx.paint();
        let high = DAYS + if self.events { EVENTS } else { 0. };
        let rows = self.lines.len().max(1);
        let offset = self.scroll.offset();
        let room = (f32::from(window.viewport_size().height) - 330.).max(280.);
        let tall = (rows as f32 * ROW + high + 14.).clamp(240., room);
        let first = (-f32::from(offset.y) / ROW).floor().max(0.) as usize;
        let last = (first + (tall / ROW) as usize + 3).min(self.lines.len());
        let first = first.saturating_sub(1);
        let seen = self.lines.get(first..last).unwrap_or_default().to_vec();
        let links = goal.plan().dependencies;
        let bars = seen.iter().enumerate();
        let bars = bars
            .map(|(at, line)| self.draw_line(&goal, first + at, line, cx))
            .collect::<Vec<_>>();
        let names = seen.iter().enumerate();
        let names = names
            .map(|(at, line)| self.draw_name(first + at, line, offset.y, &links, cx))
            .collect::<Vec<_>>();
        let ground = self.draw_ground(&goal, (first, last), cx);
        let head = self.draw_head(&goal, cx);
        let view = cx.entity().downgrade();
        // What lies where is only known once it is laid out.
        let measure = canvas(
            |_, _, _| {},
            move |bounds, (), _, cx| {
                let _ = view.update(cx, |this, _| this.shown = bounds);
            },
        )
        .absolute()
        .size_full();
        let scroll = self.scroll.clone();
        let chart = div()
            .relative()
            .h(px(tall))
            .w_full()
            .overflow_hidden()
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .on_mouse_move(cx.listener(Self::drag))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::drop))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.hold.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .id("timeline")
                    .absolute()
                    .left(px(NAMES))
                    .right_0()
                    .top(px(high))
                    .bottom_0()
                    .overflow_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .relative()
                            .w(px(axis.length as f32 * self.width()))
                            .h(px(rows as f32 * ROW))
                            .child(measure)
                            .child(ground)
                            .children(bars),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .left(px(NAMES))
                    .right_0()
                    .top_0()
                    .h(px(high))
                    .overflow_hidden()
                    .bg(paint.page)
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(div().absolute().h_full().left(offset.x).child(head)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(high))
                    .bottom_0()
                    .w(px(NAMES))
                    .overflow_hidden()
                    .bg(paint.page)
                    .border_r_1()
                    .border_color(paint.outline_variant)
                    // The names go along with the lines beside them.
                    .on_scroll(
                        cx.listener(move |_, event: &gpui::ScrollEvent, window, cx| {
                            let by = event.delta.pixel_delta(window.line_height()).y;
                            let at = scroll.offset();
                            let most = scroll.max_offset().y;
                            scroll.set_offset(point(at.x, (at.y + by).clamp(-most, px(0.))));
                            cx.notify();
                        }),
                    )
                    .children(names),
            )
            .child(
                row()
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(NAMES))
                    .h(px(high))
                    .px(px(10.))
                    .gap(px(6.))
                    .bg(paint.page)
                    .border_r_1()
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(cx.text("projects.plan.title"))
                    .child(quiet(self.lines.len().to_string(), cx)),
            )
            .named("timeline");
        let nothing = (self.lines.is_empty() && self.items.is_empty()).then(|| {
            empty("view_timeline", cx.text("projects.plan.inMonth"), None, cx).h(px(140.))
        });
        column()
            .gap(px(10.))
            .child(self.draw_tools(&goal, cx))
            .child(chart)
            .children(nothing)
            .child(self.draw_key(&goal, cx))
    }
}

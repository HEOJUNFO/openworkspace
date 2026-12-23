//! What is drawn on the ground of the timeline: bars, lines between tasks, names.

use super::head::diamond;
use super::{Gantt, Hold, Line, ROW};
use crate::{
    axis::{Axis, Part, State, Warning, clashes, days_of, state, warning},
    goal::Record,
    sources::{EVENT, Kind},
};
use gpui::{
    AnyElement, App, Bounds, Context, CursorStyle, Hsla, IntoElement, MouseButton, MouseDownEvent,
    PathBuilder, Pixels, SharedString, Window, canvas, div, point, prelude::*, px, size,
};
use gpui_component::Sizable;
use jiff::civil::Date;
use ows_api::projects::project_get::Project;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{Pressed, column, icon_button, row, symbol},
    people::person,
};
use std::collections::HashMap;

impl Gantt {
    fn draw_bar(
        &self,
        line: &Line,
        plan: bool,
        moves: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let paint = cx.paint();
        let (mut first, mut last) = if plan { line.plan? } else { line.span? };
        let width = self.width();
        let item = &line.item;
        let held = match &self.hold {
            Some(Hold::Bar {
                id,
                part,
                plan: which,
                days,
                ..
            }) if *id == item.id && *which == plan => {
                if *part != Part::End {
                    first += days;
                }
                if *part != Part::Start {
                    last += days;
                }
                Some(*days)
            }
            _ => None,
        };
        let (ground, ink) = match (plan, state(item)) {
            (true, _) => (paint.surface_container_high, paint.on_surface_variant),
            (_, State::Done) => (paint.success_container, paint.on_success_container),
            (_, State::Late) => (paint.error_container, paint.on_error_container),
            (_, State::Event) => (paint.tertiary_container, paint.on_surface),
            (_, State::Planned) => (paint.primary_container, paint.on_primary_container),
        };
        let compared = self.compare && line.plan.is_some() && line.span.is_some();
        let (top, high) = match (plan, compared) {
            (true, true) => (30., 8.),
            (true, false) => (18., 10.),
            (false, true) => (6., 22.),
            (false, false) => (11., 24.),
        };
        let due_only = !plan && item.end.is_none() && item.kind == Kind::Task;
        let left = first as f32 * width;
        let long = ((last + 1 - first) as f32 * width).max(width / 2.);
        let name = if plan { "plan" } else { "bar" };
        let id = item.id.clone();
        let this = cx.entity().downgrade();
        let hold = move |part: Part| {
            let (this, id) = (this.clone(), id.clone());
            move |event: &MouseDownEvent, _: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                let _ = this.update(cx, |this, cx| {
                    this.hold = Some(Hold::Bar {
                        id: id.clone(),
                        part,
                        plan,
                        from: event.position.x,
                        days: 0,
                    });
                    cx.notify();
                });
            }
        };
        let shown = item.clone();
        let part = if moves { Some(Part::All) } else { None };
        let bar = div()
            .id(SharedString::from(format!("{name} {}", item.key())))
            .absolute()
            .top(px(top))
            .h(px(high));
        // A task with only a day to be done by is a diamond on that day.
        let bar = if due_only {
            bar.left(px(left + width / 2. - 9.))
                .w(px(18.))
                .child(diamond(18., ground, ink))
        } else {
            let title = (!plan && long > 90.).then(|| {
                div()
                    .px(px(8.))
                    .truncate()
                    .text_size(px(12.))
                    .child(item.title.clone())
            });
            bar.left(px(left + 1.))
                .w(px(long - 2.))
                .rounded(px(5.))
                .bg(ground)
                .text_color(ink)
                .flex()
                .items_center()
                .when(plan, |bar| bar.border_1().border_color(paint.outline))
                .children(title)
        };
        let bar = match part {
            Some(part) => bar
                .cursor(CursorStyle::OpenHand)
                .on_mouse_down(MouseButton::Left, hold(part)),
            None => bar
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| this.open(&shown, window, cx))),
        };
        let edge = |part: Part| {
            let end = part == Part::End;
            let edge = div()
                .id(SharedString::from(format!(
                    "{name} {} {}",
                    if end { "end" } else { "start" },
                    item.key()
                )))
                .absolute()
                .top_0()
                .h_full()
                .w(px(7.))
                .cursor(CursorStyle::ResizeLeftRight)
                .on_mouse_down(MouseButton::Left, hold(part));
            let edge = if end { edge.right_0() } else { edge.left_0() };
            edge.named(format!(
                "{name} {} of {}",
                if end { "end" } else { "start" },
                item.title
            ))
        };
        let edges = (moves && !due_only).then(|| [edge(Part::Start), edge(Part::End)]);
        let bubble = held
            .filter(|days| *days != 0)
            .zip(self.axis.as_ref())
            .map(|(days, axis)| {
                let dates = cx.clock().dates(axis.at(first), axis.at(last));
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(-14.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .bg(paint.on_surface)
                    .text_color(paint.page)
                    .text_size(px(11.))
                    .whitespace_nowrap()
                    .child(format!("{days:+} \u{b7} {dates}"))
            });
        Some(
            div()
                .child(
                    bar.children(edges.into_iter().flatten())
                        .named(format!("{name} {}", item.title)),
                )
                .children(bubble)
                .into_any_element(),
        )
    }
    pub(super) fn draw_line(
        &self,
        goal: &Project,
        at: usize,
        line: &Line,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let moves = self.may_move(goal, &line.item, cx);
        let bar = self.draw_bar(line, false, moves, cx);
        let plan = self.draw_bar(line, true, moves, cx);
        let connector = (moves && line.span.is_some()).then(|| {
            let id = line.item.id.clone();
            let x = (line.place().1 + 1) as f32 * self.width();
            div()
                .id(SharedString::from(format!("line {}", line.item.key())))
                .absolute()
                .left(px(x + 3.))
                .top(px(17.))
                .size(px(11.))
                .rounded_full()
                .border_2()
                .border_color(paint.outline)
                .bg(paint.page)
                .cursor(CursorStyle::Crosshair)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.hold = Some(Hold::Line {
                            id: id.clone(),
                            at: event.position,
                        });
                        cx.notify();
                    }),
                )
                .named(format!("line from {}", line.item.title))
        });
        // The meetings about a task stand on its line, on the day they are.
        let plan_of = goal.plan();
        let about = plan_of.discussions.iter().flatten();
        let about = about.filter(|one| one.task_id == line.item.id && one.r#type == EVENT);
        let ids = about.map(|one| one.id.clone()).collect::<Vec<_>>();
        let zone = cx.clock().zone.clone();
        let axis = self.axis.clone();
        let pins = self
            .items
            .iter()
            .filter(|_| self.events)
            .filter(|item| ids.contains(&item.id));
        let pins = pins.filter_map(|item| {
            let day = axis.as_ref()?.index(days_of(item, &zone)?.0);
            let shown = item.clone();
            Some(
                div()
                    .id(SharedString::from(format!("pin {}", item.key())))
                    .absolute()
                    .left(px((day as f32 + 0.5) * self.width() - 9.))
                    .top(px(28.))
                    .size(px(18.))
                    .rounded_full()
                    .bg(paint.tertiary_container)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| this.open(&shown, window, cx)))
                    .child(symbol("videocam").size(px(12.))),
            )
        });
        let pins = pins.collect::<Vec<_>>();
        div()
            .absolute()
            .left_0()
            .top(px(at as f32 * ROW))
            .w_full()
            .h(px(ROW))
            .children(plan)
            .children(bar)
            .children(pins)
            .children(connector)
            .into_any_element()
    }
    pub(super) fn draw_name(
        &self,
        at: usize,
        line: &Line,
        y: Pixels,
        links: &[ows_api::projects::project_get::Dependency],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let item = &line.item;
        let clock = cx.clock();
        let warned = warning(item, &self.items, links);
        let days = days_of(item, &clock.zone).map(|(first, last)| clock.dates(first, last));
        let (words, urgent) = match &warned {
            Some((Warning::Overlap, _)) => (cx.text("projects.plan.overlap").to_string(), true),
            Some((Warning::Blocked, _)) => (cx.text("projects.plan.blocked").to_string(), false),
            None => (
                days.unwrap_or_else(|| cx.text("projects.plan.unscheduled").to_string()),
                false,
            ),
        };
        let face = match &item.assignee {
            Some(who) => {
                person(&who.id, who.name.clone(), who.picture.clone(), 22., cx).into_any_element()
            }
            None => symbol(if item.done() {
                "check"
            } else if item.kind == Kind::Task {
                "checklist"
            } else {
                "calendar_month"
            })
            .size(px(18.))
            .into_any_element(),
        };
        // A bar that is out of sight is a click away.
        let wide = f32::from(self.scroll.bounds().size.width);
        let left = -f32::from(self.scroll.offset().x);
        let (first, last) = line.place();
        let before = (last + 1) as f32 * self.width() < left;
        let after = first as f32 * self.width() > left + wide;
        let seek = (wide > 0. && (before || after)).then(|| {
            let label = cx.text_with(
                "projects.plan.locate",
                &[("title", item.title.clone().into())],
            );
            let icon = if before {
                "arrow_back"
            } else {
                "arrow_forward"
            };
            icon_button(
                SharedString::from(format!("seek {}", item.key())),
                icon,
                label,
            )
            .xsmall()
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.look_at((first + last) as f32 / 2., cx);
            }))
            .named(format!("seek {}", item.title))
        });
        let shown = item.clone();
        row()
            .id(SharedString::from(format!("named {}", item.key())))
            .absolute()
            .left_0()
            .top(y + px(at as f32 * ROW))
            .w_full()
            .h(px(ROW))
            .gap(px(8.))
            .px(px(10.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .pressed(paint.focus_ring)
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(cx.listener(move |this, _, window, cx| this.open(&shown, window, cx)))
            .child(row().w(px(22.)).flex_none().justify_center().child(face))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(item.title.clone()))
                    .child(crate::bits::small(words, urgent, cx)),
            )
            .children(seek)
            .named(format!("timed {}", item.title))
            .into_any_element()
    }

    /// The lines of the days, of today and the deadline, and those that join tasks.
    pub(super) fn draw_ground(
        &self,
        goal: &Project,
        seen: (usize, usize),
        cx: &App,
    ) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let axis = self.axis.clone().unwrap_or(Axis {
            origin: Date::default(),
            length: 0,
            today: 0,
            first: 0,
            last: 0,
        });
        let width = self.width();
        let zone = cx.clock().zone.clone();
        let deadline = goal
            .deadline()
            .map(|at| axis.index(crate::axis::day_of(at, &zone)));
        let at = self.lines.iter().enumerate();
        let at = at.filter(|(_, line)| line.item.kind == Kind::Task);
        let at = at
            .map(|(at, line)| (line.item.id.clone(), at))
            .collect::<HashMap<_, _>>();
        // Only what begins or ends on a drawn line is painted: a line that crosses them says nothing here.
        let near = |at: usize| at >= seen.0 && at < seen.1;
        let links = goal.plan().dependencies.into_iter().filter_map(|link| {
            let (i, j) = (*at.get(&link.before)?, *at.get(&link.after)?);
            if !near(i) && !near(j) {
                return None;
            }
            let (from, to) = (&self.lines[i], &self.lines[j]);
            let half = |line: &Line| if line.item.end.is_none() { 0.5 } else { 0. };
            let start = from.place().1 as f32 + 1. - half(from);
            let end = to.place().0 as f32 + half(to);
            Some((
                i,
                j,
                start * width,
                end * width,
                clashes(&from.item, &to.item),
            ))
        });
        let links = links.collect::<Vec<_>>();
        let (from, to) = self.days_seen();
        let pulled = match &self.hold {
            Some(Hold::Line { id, at: mouse }) => at.get(id).map(|line| {
                let x = (self.lines[*line].place().1 + 1) as f32 * width + 8.;
                (point(px(x), px((*line as f32 + 0.5) * ROW)), *mouse)
            }),
            _ => None,
        };
        let chosen = match self.hold {
            Some(Hold::Days { first, last }) => Some((first.min(last), first.max(last))),
            _ => None,
        };
        let colors = (
            paint.outline_variant,
            paint.surface_container,
            paint.primary,
            paint.error,
            paint.outline,
        );
        let marks = goal.plan().milestones;
        let marks = marks
            .iter()
            .filter_map(|mark| Some(axis.index(mark.date.parse().ok()?)));
        let marks = marks.collect::<Vec<_>>();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let (faint, off, primary, wrong, plain) = colors;
                let origin = bounds.origin;
                let fill = |window: &mut Window, x: f32, wide: f32, color: Hsla| {
                    let place = Bounds::new(
                        origin + point(px(x), px(0.)),
                        size(px(wide), bounds.size.height),
                    );
                    window.paint_quad(gpui::fill(place, color));
                };
                for day in from..to {
                    let date = axis.at(day);
                    let x = day as f32 * width;
                    if date.weekday().to_monday_zero_offset() > 4 {
                        fill(window, x, width, off);
                    }
                    if date.weekday() == jiff::civil::Weekday::Monday {
                        fill(window, x, 1., faint);
                    }
                }
                if let Some((first, last)) = chosen {
                    let color = primary.opacity(0.15);
                    fill(
                        window,
                        first as f32 * width,
                        (last + 1 - first) as f32 * width,
                        color,
                    );
                }
                for day in marks {
                    fill(window, (day as f32 + 0.5) * width, 1., plain);
                }
                fill(window, (axis.today as f32 + 0.5) * width - 1., 2., primary);
                if let Some(day) = deadline {
                    fill(window, (day as f32 + 0.5) * width - 1., 2., wrong);
                }
                for (i, j, x1, x2, clash) in links {
                    let color = if clash { wrong } else { plain };
                    let y1 = (i as f32 + 0.5) * ROW;
                    let y2 = (j as f32 + 0.5) * ROW;
                    let at = |x: f32, y: f32| origin + point(px(x), px(y));
                    let mut path = PathBuilder::stroke(px(1.5));
                    path.move_to(at(x1, y1));
                    if x2 > x1 + 18. {
                        path.line_to(at(x2 - 10., y1));
                    } else {
                        let turn = y1 + if j > i { ROW / 2. } else { -ROW / 2. };
                        path.line_to(at(x1 + 9., y1));
                        path.line_to(at(x1 + 9., turn));
                        path.line_to(at(x2 - 10., turn));
                    }
                    path.line_to(at(x2 - 10., y2));
                    path.line_to(at(x2 - 1., y2));
                    path.move_to(at(x2 - 6., y2 - 4.));
                    path.line_to(at(x2 - 1., y2));
                    path.line_to(at(x2 - 6., y2 + 4.));
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                }
                if let Some((start, mouse)) = pulled {
                    let mut path = PathBuilder::stroke(px(2.));
                    path.move_to(origin + start);
                    path.line_to(mouse);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, primary);
                    }
                }
            },
        )
        .absolute()
        .size_full()
    }
}

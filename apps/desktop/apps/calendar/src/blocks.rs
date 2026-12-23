//! What stands on a day: an event, the planned hours of a to-do, and what is due. The grid of the hours and the row
//! above it draw them alike.

use crate::{
    Calendar, Thing,
    drag::Held,
    layout::Block,
    model::{color, ink_on, title_of},
};
use gpui::{
    ClickEvent, Context, Div, FontWeight, Hsla, MouseButton, MouseDownEvent, Role, SharedString,
    Stateful, div, prelude::*, px,
};
use jiff::Timestamp;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, row, symbol},
};

/// How a to-do is drawn: in a color of its own, whatever list it is in.
pub(crate) fn todo_color() -> Hsla {
    color("#4285f4")
}

impl Calendar {
    pub(crate) fn draw_bar(&self, at: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let one = &self.all()[at];
        let ground = color(&one.it.color);
        let ink = ink_on(ground);
        let title = title_of(&one.it, cx);
        self.pressable(at, cx)
            .h_full()
            .w_full()
            .px(px(8.))
            .gap(px(4.))
            .rounded(px(6.))
            .text_size(px(12.))
            .bg(ground)
            .text_color(ink)
            .hover(|bar| bar.opacity(0.9))
            .when(one.it.meeting == Some(true), |bar| {
                bar.child(symbol("videocam").size(px(14.)).flex_none())
            })
            .child(div().min_w_0().truncate().child(title))
            // Else the day under it would begin something new.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }

    /// What every event is, however it is drawn: a button that opens it.
    pub(crate) fn pressable(&self, at: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let one = &self.all()[at];
        let id = one.it.id.clone();
        let marked = self.marked.as_ref() == Some(&id);
        let title = title_of(&one.it, cx);
        let when = crate::model::when_text(&one.placed, cx.clock());
        let ring = cx.paint().primary;
        row()
            .id(SharedString::from(format!("event {id}")))
            .role(Role::Button)
            .aria_label(SharedString::from(format!("{title}, {when}")))
            .tab_index(0)
            .relative()
            .cursor_pointer()
            .overflow_hidden()
            .focus_visible(|one| one.border_2().border_color(ring))
            .when(marked, |one| one.border_2().border_color(ring))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if !std::mem::take(&mut this.dragged) {
                    this.look_at(&id, event.position(), window, cx);
                }
            }))
            .named(format!("event {title}"))
    }

    pub(crate) fn draw_event(
        &self,
        at: usize,
        block: &Block,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let one = &self.all()[at];
        let ground = color(&one.it.color);
        let short = block.bottom - block.top < 45;
        let title = title_of(&one.it, cx);
        let clock = cx.clock();
        let start = clock.at(one.placed.start.as_millisecond());
        let end = clock.at(one.placed.end.as_millisecond());
        let when = if short {
            clock.time_of(&start)
        } else {
            clock.times(start.time(), end.time())
        };
        let held = Held::Event(one.it.id.clone());
        let gone = self.is_held(&held);
        // Moving one of a series asks which of them is meant: that is the form's.
        let may_move = one.it.can_edit && !one.it.recurring;
        let answered = one.it.response.as_deref();
        // An invitation that waits for an answer, or was declined, is an outline alone.
        let hollow = one.it.invited == Some(true) && matches!(answered, None | Some("declined"));
        let paint = cx.paint();
        let ink = if hollow {
            paint.on_surface
        } else {
            ink_on(ground)
        };
        let titled = row()
            .gap(px(4.))
            .min_w_0()
            .when(one.it.meeting == Some(true), |title| {
                title.child(symbol("videocam").size(px(13.)).flex_none())
            })
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .when(answered == Some("declined"), |title| title.line_through())
                    .child(title),
            );
        let body = if short {
            row()
                .gap(px(4.))
                .child(titled)
                .child(div().flex_none().text_size(px(11.)).child(when))
        } else {
            column()
                .min_w_0()
                .child(titled)
                .child(div().truncate().text_size(px(11.)).child(when))
                .when_some(
                    one.it
                        .location
                        .clone()
                        .filter(|_| block.bottom - block.top >= 75),
                    |body, location| {
                        body.child(div().truncate().text_size(px(11.)).child(location))
                    },
                )
        };
        let (moving, longer) = (held.clone(), held);
        self.pressable(at, cx)
            .items_start()
            .size_full()
            .px(px(6.))
            .py(px(if short { 0. } else { 3. }))
            .rounded(px(6.))
            .text_size(px(12.))
            .line_height(px(15.))
            .map(|event| {
                if hollow {
                    event.bg(paint.surface).border_1().border_color(ground)
                } else {
                    event.bg(ground)
                }
            })
            .text_color(ink)
            .when(gone, |event| event.opacity(0.4))
            .child(body)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if may_move {
                        this.press_thing(moving.clone(), false, event.position, cx);
                    }
                }),
            )
            .when(may_move && !block.continues, |event| {
                event.child(self.draw_edge(longer, cx))
            })
    }

    /// The lower edge of a block, which makes it longer.
    fn draw_edge(&self, held: Held, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(7.))
            .cursor_ns_resize()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.press_thing(held.clone(), true, event.position, cx);
                }),
            )
    }

    /// The hours a to-do is planned for: a ring that finishes it, and its title. Without a block it is a bar.
    pub(crate) fn draw_plan(
        &self,
        at: usize,
        block: Option<&Block>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let item = &self.todos[at];
        let id = item.id.clone();
        let done = item.state == "done";
        let may_move = item.access != "read" && block.is_some();
        let long = block.is_some_and(|block| block.bottom - block.top >= 45);
        let ground = if done {
            todo_color().opacity(0.55)
        } else {
            todo_color()
        };
        let when = self
            .drawn
            .things
            .iter()
            .position(|thing| *thing == Thing::Plan(at));
        let when = when.map(|at| {
            let clock = cx.clock();
            let time = |at: Timestamp| clock.at(at.as_millisecond()).time();
            let placed = &self.drawn.placed[at];
            clock.times(time(placed.start), time(placed.end))
        });
        let ring = {
            let id = id.clone();
            row()
                .id("ring")
                .role(Role::CheckBox)
                .aria_label(cx.text_with(
                    if done {
                        "calendar.tasks.markUncompletedNamed"
                    } else {
                        "calendar.tasks.markCompletedNamed"
                    },
                    &[("title", (&item.title).into())],
                ))
                .relative()
                .flex_none()
                .size(px(14.))
                .mt(px(1.))
                .rounded_full()
                .border_2()
                .border_color(gpui::white())
                .when(done, |ring| ring.bg(gpui::white()))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.finish(&id, window, cx);
                }))
                .named(format!("ring {}", item.title))
        };
        let held = Held::Plan(id.clone());
        let gone = self.is_held(&held);
        let (moving, longer) = (held.clone(), held.clone());
        let opened = id.clone();
        row()
            .id(SharedString::from(format!("plan {id}")))
            .role(Role::Button)
            .aria_label(SharedString::from(item.title.clone()))
            .tab_index(0)
            .relative()
            .items_start()
            .size_full()
            .gap(px(5.))
            .px(px(6.))
            .py(px(if long { 3. } else { 1. }))
            .rounded(px(6.))
            .overflow_hidden()
            .cursor_pointer()
            .bg(ground)
            .text_color(gpui::white())
            .text_size(px(12.))
            .line_height(px(15.))
            .when(gone, |plan| plan.opacity(0.4))
            .child(ring)
            .child(
                column()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .when(done, |title| title.line_through())
                            .child(item.title.clone()),
                    )
                    .children(
                        when.filter(|_| long)
                            .map(|when| div().truncate().text_size(px(11.)).child(when)),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if may_move {
                        this.press_thing(moving.clone(), false, event.position, cx);
                    }
                }),
            )
            .when(may_move, |plan| {
                plan.child(self.draw_edge(longer, cx))
                    .on_key_down(cx.listener(move |this, event, window, cx| {
                        this.nudge(&held, event, window, cx);
                    }))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if !std::mem::take(&mut this.dragged) {
                    this.open_todo(&opened, window, cx);
                }
            }))
            .named(format!("plan {}", item.title))
    }

    /// What is due, on its day or at its time.
    pub(crate) fn draw_due(&self, at: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let paint = cx.paint();
        let item = &self.todos[at];
        let done = item.state == "done";
        let may_move = item.access != "read" && self.view.has_hours();
        let held = Held::Due(item.id.clone());
        let (moving, opened) = (held.clone(), item.id.clone());
        let line = if item.overdue && !done {
            paint.error
        } else {
            todo_color()
        };
        row()
            .id(SharedString::from(format!("due {}", item.id)))
            .role(Role::Button)
            .aria_label(SharedString::from(item.title.clone()))
            .tab_index(0)
            .relative()
            .size_full()
            .gap(px(4.))
            .px(px(6.))
            .rounded(px(6.))
            .overflow_hidden()
            .cursor_pointer()
            .bg(paint.surface)
            .border_1()
            .border_color(line)
            .text_size(px(11.))
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::BOLD)
                    .text_color(line)
                    .child(cx.text("calendar.tasks.dueWord")),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .when(done, |title| title.line_through())
                    .child(item.title.clone()),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if may_move {
                        this.press_thing(moving.clone(), false, event.position, cx);
                    }
                }),
            )
            .on_key_down(cx.listener(move |this, event, window, cx| {
                if may_move {
                    this.nudge(&held, event, window, cx);
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                if !std::mem::take(&mut this.dragged) {
                    this.open_todo(&opened, window, cx);
                }
            }))
            .named(format!("due {}", item.title))
    }
}

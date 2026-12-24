//! The booking pages of a calendar: the list of them, and what is done to one as a whole.

use crate::{
    Calendar,
    choice::choice,
    dialogs::problem_text,
    schedule::{Schedule, ScheduleSaid},
    stage::Full,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, FontWeight, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use jiff::civil::Date;
use ows_api::calendar::{
    AppointmentGet, AppointmentGetInput, AppointmentList, AppointmentListInput, AppointmentPublish,
    AppointmentPublishInput, AppointmentWithdraw, AppointmentWithdrawInput,
    appointment_list::Appointment, calendar_list::Calendar as Shared,
};
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, open_link,
    parts::{
        chip, column, confirm, empty, failed, icon_button, main_head, quiet, row, toast,
        waiting_rows,
    },
};

/// Where anyone books a time, without being a member.
pub fn public_page(id: &str, cx: &gpui::App) -> String {
    let address = Workspace::of(cx).api.address().to_string();
    format!("{}/#/bookings/{id}", address.trim_end_matches('/'))
}

pub struct Schedules {
    calendars: Vec<Shared>,
    calendar: String,
    day: Date,
    rows: Loaded<Vec<Appointment>>,
    editor: Option<(Entity<Schedule>, Subscription)>,
    problem: Option<SharedString>,
    busy: bool,
    focus: FocusHandle,
}
pub struct SchedulesLeft;
impl EventEmitter<SchedulesLeft> for Schedules {}

impl Schedules {
    fn new(
        calendars: Vec<Shared>,
        day: Date,
        new: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let first = calendars.iter().find(|one| one.primary);
        let first = first.or(calendars.first());
        let calendar = first.map(|one| one.id.clone()).unwrap_or_default();
        let mut this = Self {
            calendars,
            calendar,
            day,
            rows: Loaded::Waiting,
            editor: None,
            problem: None,
            busy: false,
            focus: cx.focus_handle(),
        };
        window.focus(&this.focus, cx);
        if new {
            this.edit(None, window, cx);
        }
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let calendar = self.calendar.clone();
        let input = AppointmentListInput {
            calendar: calendar.clone(),
        };
        cx.call::<AppointmentList>(input, move |this, answer, _| {
            if this.calendar == calendar {
                this.rows.take(answer);
            }
        });
    }
    fn edit(&mut self, schedule: Option<Appointment>, window: &mut Window, cx: &mut Context<Self>) {
        let (calendars, calendar, day) = (self.calendars.clone(), self.calendar.clone(), self.day);
        let view = cx.new(|cx| Schedule::new(schedule, calendars, calendar, day, window, cx));
        let heard = cx.subscribe_in(&view, window, |this, _, said, window, cx| {
            this.editor = None;
            window.focus(&this.focus, cx);
            if let ScheduleSaid::Saved(calendar) = said {
                this.calendar = calendar.clone();
                this.rows = Loaded::Waiting;
                toast(cx.text("calendar.schedule.saved"), window, cx);
                this.read(cx);
            }
            cx.notify();
        });
        self.editor = Some((view, heard));
        cx.notify();
    }
    /// Opens one as it is now: somebody else may have changed it since the list was read.
    fn read_one(&mut self, one: &Appointment, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        window.focus(&self.focus, cx);
        (self.busy, self.problem) = (true, None);
        let input = AppointmentGetInput {
            calendar: one.calendar.clone(),
            id: one.id.clone(),
        };
        cx.call_in::<AppointmentGet>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(one) => this.edit(Some(one), window, cx),
                Err(error) => {
                    this.problem = Some(cx.problem(&error));
                    this.read(cx);
                }
            }
            cx.notify();
        });
        cx.notify();
    }
    /// Leaves the editor for the list, if it is open.
    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((editor, _)) = &self.editor else {
            return false;
        };
        editor.update(cx, |editor, cx| editor.leave(window, cx));
        true
    }

    fn act(
        &mut self,
        work: impl FnOnce(&Api) -> Result<Appointment, CallError> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        // The button that was pressed goes away with what it did, and the keys would go with it.
        window.focus(&self.focus, cx);
        self.busy = true;
        self.problem = None;
        cx.work(
            move |api| work(&api),
            |this, answer, cx| {
                this.busy = false;
                this.problem = answer.err().map(|error| cx.problem(&error));
                this.read(cx);
                cx.notify();
            },
        );
        cx.notify();
    }
    fn publish(&mut self, one: &Appointment, window: &mut Window, cx: &mut Context<Self>) {
        let input = AppointmentPublishInput {
            calendar: one.calendar.clone(),
            expected_version: one.version,
            id: one.id.clone(),
        };
        self.act(
            move |api| api.call::<AppointmentPublish>(&input),
            window,
            cx,
        );
    }
    fn withdraw(&mut self, one: &Appointment, window: &mut Window, cx: &mut Context<Self>) {
        let input = AppointmentWithdrawInput {
            calendar: one.calendar.clone(),
            expected_version: one.version,
            id: one.id.clone(),
        };
        let this = cx.entity();
        confirm(
            cx.text("calendar.schedule.withdraw"),
            cx.text("calendar.schedule.withdrawNote"),
            cx.text("calendar.schedule.confirmWithdraw"),
            true,
            move |window, cx| {
                let input = input.clone();
                this.update(cx, |this, cx| {
                    this.act(
                        move |api| api.call::<AppointmentWithdraw>(&input),
                        window,
                        cx,
                    );
                });
            },
            window,
            cx,
        );
    }

    fn draw_one(&self, one: &Appointment, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let title = one.title.clone();
        let public = one.public_id.as_ref().map(|id| public_page(id, cx));
        let some_days = one.adjustments.iter().flatten();
        let offers =
            !one.windows.is_empty() || some_days.into_iter().any(|day| !day.periods.is_empty());
        let (ground, ink, state) = if public.is_some() {
            (
                paint.success_container,
                paint.on_success_container,
                "calendar.schedule.published",
            )
        } else {
            (
                paint.surface_container_high,
                paint.on_surface_variant,
                "calendar.schedule.draft",
            )
        };
        let edited = one.clone();
        let button = |name: &str, id: &str| {
            Button::new(SharedString::from(format!("{name} {}", one.id)))
                .small()
                .disabled(self.busy)
                .label(cx.text(id))
        };
        let edit = button("edit", "calendar.schedule.edit");
        let mut actions = row().flex_wrap().gap(px(8.)).child(
            edit.on_click(cx.listener(move |this, _, window, cx| {
                this.read_one(&edited, window, cx);
            }))
            .named(format!("edit {title}")),
        );
        if let Some(address) = public.clone() {
            let (copied, opened, gone) = (address.clone(), address, one.clone());
            actions = actions
                .child(
                    button("copy", "calendar.schedule.copy")
                        .on_click(cx.listener(move |_, _, window, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copied.clone()));
                            toast(cx.text("calendar.schedule.copied"), window, cx);
                        }))
                        .named(format!("copy {title}")),
                )
                .child(
                    button("open", "calendar.schedule.open")
                        .on_click(move |_, window, cx| open_link(&opened, window, cx))
                        .named(format!("open {title}")),
                )
                .child(
                    button("withdraw", "calendar.schedule.withdraw")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.withdraw(&gone, window, cx);
                        }))
                        .named(format!("withdraw {title}")),
                );
        } else {
            let made = one.clone();
            actions = actions.child(
                button("publish", "calendar.schedule.publish")
                    .primary()
                    .disabled(self.busy || !offers)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.publish(&made, window, cx)),
                    )
                    .named(format!("publish {title}")),
            );
        }
        let needs = (public.is_none() && !offers)
            .then(|| quiet(cx.text("calendar.schedule.needsPeriod"), cx));
        column()
            .relative()
            .gap(px(8.))
            .p(px(16.))
            .rounded(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title.clone()),
                    )
                    .child(chip(cx.text(state), ground, ink)),
            )
            .children(public.map(|address| quiet(address, cx)))
            .children(needs)
            .child(actions)
            .named(format!("schedule {title}"))
    }

    fn draw_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let options = self.calendars.iter();
        let options: Vec<_> = options
            .map(|one| (one.id.clone(), one.name.clone().into()))
            .collect();
        let this = cx.entity();
        let calendar = (options.len() > 1).then(|| {
            choice(
                "schedules-of",
                cx.text("calendar.calendar"),
                options,
                &self.calendar,
                !self.busy,
                move |calendar, _, cx| {
                    this.update(cx, |this, cx| {
                        this.calendar = calendar;
                        this.rows = Loaded::Waiting;
                        this.problem = None;
                        this.read(cx);
                        cx.notify();
                    });
                },
            )
        });
        let rows = match &self.rows {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(rows) if rows.is_empty() => empty(
                "event_available",
                cx.text("calendar.schedule.empty"),
                None::<SharedString>,
                cx,
            )
            .into_any_element(),
            Loaded::Ready(rows) => {
                let rows = rows.clone();
                let rows: Vec<_> = rows.iter().map(|one| self.draw_one(one, cx)).collect();
                column().gap(px(12.)).children(rows).into_any_element()
            }
        };
        let body = column()
            .w_full()
            .max_w(px(760.))
            .p(px(24.))
            .gap(px(16.))
            .children(calendar.map(|choice| row().child(choice)))
            .children(problem_text(self.problem.as_ref(), cx))
            .child(rows);
        column()
            .id("schedules")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .child(
                main_head(cx)
                    .child(
                        icon_button("schedules-close", "arrow_back", cx.text("calendar.close"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(SchedulesLeft)))
                            .named("schedules-close"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(18.))
                            .child(cx.text("calendar.schedule.pages")),
                    )
                    .child(
                        Button::new("new-schedule")
                            .primary()
                            .small()
                            .label(cx.text("calendar.schedule.create"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.edit(None, window, cx)),
                            )
                            .named("new-schedule"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(column().size_full().overflow_y_scrollbar().child(body)),
            )
            .named("schedules-page")
            .into_any_element()
    }
}
impl Render for Schedules {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.editor {
            Some((editor, _)) => editor.clone().into_any_element(),
            None => self.draw_list(cx),
        }
    }
}

impl Calendar {
    pub(crate) fn open_schedules(
        &mut self,
        new: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let me = Workspace::of(cx).me.user.id.clone();
        let own = self.calendars.ready().into_iter().flatten();
        let own = own.filter(|one| one.owner.id == me && one.access == "manage");
        let own: Vec<_> = own.cloned().collect();
        if own.is_empty() {
            return;
        }
        self.close(window, cx);
        let day = self.date;
        let view = cx.new(|cx| Schedules::new(own, day, new, window, cx));
        let heard = cx.subscribe_in(&view, window, |this, _, _: &SchedulesLeft, window, cx| {
            this.close(window, cx);
        });
        let open = view.clone();
        let back = move |window: &mut Window, cx: &mut gpui::App| {
            open.update(cx, |schedules, cx| schedules.back(window, cx))
        };
        self.full = Some(Full::of(view, heard).back(back));
        cx.notify();
    }
}

//! One to-do in full, beside the list. What the person changes is saved as they leave a field or choose something.

use crate::filter::due_text;
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    calendar::Date as Picked,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    menu::{DropdownMenu, PopupMenuItem},
    scroll::ScrollableElement,
    switch::Switch,
};
use jiff::{
    SignedDuration,
    civil::{Date, DateTime, Time, Weekday},
};
use ows_api::todos::{
    ItemAssign, ItemAssignInput, ItemCreate, ItemCreateInput, ItemDelegate, ItemDelegateInput,
    ItemDelete, ItemDeleteInput, ItemFollow, ItemFollowInput, ItemReview, ItemReviewInput,
    ItemSchedule, ItemScheduleInput, ItemUnschedule, ItemUnscheduleInput, ItemUpdate,
    ItemUpdateInput, item_list::Item, list_list::List,
};
use ows_ui::{
    Answer, Calls, Named, Paints, Route, When, Words, Workspace, open,
    parts::{
        Ask, column, confirm, field, icon_button, main_head, menu_item, quiet, row, symbol, toast,
        toast_problem,
    },
    pick::{Chosen, People, Someone, time_button},
};

/// What the list has to know.
pub enum Changed {
    Saved,
    Closed,
    /// A step to open.
    Open(String),
    /// A to-do to finish or open again.
    Done(String),
}

pub struct Detail {
    item: Item,
    steps: Vec<Item>,
    lists: Vec<List>,
    title: Entity<InputState>,
    notes: Entity<TextareaState>,
    step: Entity<InputState>,
    due: Entity<DatePickerState>,
    planned: Entity<DatePickerState>,
    related: Entity<People>,
    assignee: Entity<People>,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Changed> for Detail {}

fn day(text: &str) -> Option<Date> {
    text.get(..10)?.parse().ok()
}
fn moment(text: &str) -> Option<DateTime> {
    text.parse().ok()
}

impl Detail {
    pub fn new(
        item: Item,
        steps: Vec<Item>,
        lists: Vec<List>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let words = |id: &str, cx: &mut Context<Self>| cx.text(id);
        let (say_title, say_notes, say_step, say_people, say_assign) = (
            words("todos.title", cx),
            words("todos.addDetails", cx),
            words("todos.addStep", cx),
            words("todos.addPeople", cx),
            words("todos.assign", cx),
        );
        let title = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(say_title)
                .default_value(item.title.clone())
        });
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 12)
                .placeholder(say_notes)
                .default_value(item.notes.clone().unwrap_or_default())
        });
        let step = cx.new(|cx| InputState::new(window, cx).placeholder(say_step));
        let due = cx.new(|cx| DatePickerState::new(window, cx));
        let planned = cx.new(|cx| DatePickerState::new(window, cx));
        let mine = Workspace::of(cx).me.user.id.clone();
        let related: Vec<_> = item
            .related
            .iter()
            .map(|one| Someone::person(&one.id, one.name.clone().unwrap_or_default()))
            .collect();
        let without = [mine];
        let related = cx.new(|cx| {
            People::new(say_people, window, cx)
                .without(without.clone())
                .having(related)
        });
        let assignee = cx.new(|cx| People::new(say_assign, window, cx).without(without).one());
        let subscriptions = vec![
            cx.subscribe_in(&title, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    this.save_title(window, cx);
                }
            }),
            cx.subscribe_in(&notes, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::Blur) {
                    this.save_notes(window, cx);
                }
            }),
            cx.subscribe_in(&step, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_step(window, cx);
                }
            }),
            cx.subscribe_in(&due, window, |this, _, event, window, cx| {
                let DatePickerEvent::Change(value) = event;
                let date = value.start().map(|start| start.date());
                if date != this.due_date() {
                    let time = this.due_time();
                    this.save_due(date, time, window, cx);
                }
            }),
            cx.subscribe_in(&planned, window, |this, _, event, window, cx| {
                let DatePickerEvent::Change(value) = event;
                let date = value.start().map(|start| start.date());
                if date != this.block().map(|(start, _)| start.date()) {
                    this.plan_day(date, window, cx);
                }
            }),
            cx.subscribe_in(&related, window, |this, people, _: &Chosen, window, cx| {
                let related = Some(people.read(cx).ids());
                let changes = ItemUpdateInput {
                    related,
                    ..this.changes()
                };
                this.update(changes, window, cx);
            }),
            cx.subscribe_in(&assignee, window, |this, people, _: &Chosen, window, cx| {
                if let Some(to) = people.read(cx).chosen().first().cloned() {
                    this.ask_assign(to, window, cx);
                }
            }),
        ];
        let mut this = Self {
            item,
            steps,
            lists,
            title,
            notes,
            step,
            due,
            planned,
            related,
            assignee,
            _subscriptions: subscriptions,
        };
        this.show_dates(window, cx);
        this
    }

    /// Takes the to-do as it is now. What the person is writing stays.
    pub fn fresh(&mut self, item: Item, steps: Vec<Item>, cx: &mut Context<Self>) {
        self.item = item;
        self.steps = steps;
        cx.notify();
    }

    fn due_date(&self) -> Option<Date> {
        day(&self.item.due.as_ref()?.date)
    }
    fn due_time(&self) -> Option<Time> {
        self.item.due.as_ref()?.time.as_ref()?.parse().ok()
    }
    fn block(&self) -> Option<(DateTime, DateTime)> {
        let planned = self.item.planned.as_ref()?;
        Some((moment(&planned.start)?, moment(&planned.end)?))
    }
    fn show_dates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let due = Picked::Single(self.due_date());
        let planned = Picked::Single(self.block().map(|(start, _)| start.date()));
        for (field, date) in [(&self.due, due), (&self.planned, planned)] {
            // Setting a date closes the calendar, which the person may have open.
            if field.read(cx).date() != date {
                field.update(cx, |field, cx| field.set_date(date, window, cx));
            }
        }
    }

    fn may_edit(&self) -> bool {
        self.item.access != "read" && self.item.state != "done"
    }
    fn zone(&self, cx: &App) -> Option<String> {
        cx.clock().zone.iana_name().map(str::to_owned)
    }
    fn changes(&self) -> ItemUpdateInput {
        ItemUpdateInput {
            item: self.item.id.clone(),
            expected_version: Some(self.item.version),
            ..Default::default()
        }
    }

    fn update(&mut self, changes: ItemUpdateInput, window: &Window, cx: &mut Context<Self>) {
        cx.call_in::<ItemUpdate>(window, changes, |this, answer, window, cx| {
            this.took(answer, None, window, cx);
        });
    }
    fn took(
        &mut self,
        answer: Answer<Item>,
        said: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(item) => {
                self.item = item;
                if let Some(said) = said {
                    toast(cx.text(said), window, cx);
                }
            }
            Err(error) => toast_problem(&error, window, cx),
        }
        // A date that was refused goes back to what it is.
        self.show_dates(window, cx);
        cx.emit(Changed::Saved);
    }

    fn save_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.title.read(cx).value().trim().to_owned();
        if title.is_empty() {
            let title = self.item.title.clone();
            self.title
                .update(cx, |field, cx| field.set_value(title, window, cx));
        } else if title != self.item.title && self.may_edit() {
            let changes = ItemUpdateInput {
                title: Some(title),
                ..self.changes()
            };
            self.update(changes, window, cx);
        }
    }
    fn save_notes(&mut self, window: &Window, cx: &mut Context<Self>) {
        let notes = self.notes.read(cx).value().trim().to_owned();
        if notes != self.item.notes.clone().unwrap_or_default() && self.may_edit() {
            let changes = ItemUpdateInput {
                notes: Some(notes),
                ..self.changes()
            };
            self.update(changes, window, cx);
        }
    }
    fn save_due(
        &mut self,
        date: Option<Date>,
        time: Option<Time>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let due = date.map(|date| match time {
            Some(time) => format!("{date}T{}", time.strftime("%H:%M")),
            None => date.to_string(),
        });
        let changes = ItemUpdateInput {
            due_time_zone: due
                .is_some()
                .then(|| time.and_then(|_| self.zone(cx)))
                .flatten(),
            // What repeats counts from its due date.
            repeat: (due.is_none() && self.item.repeat.is_some()).then_some(None),
            due: Some(due),
            ..self.changes()
        };
        self.update(changes, window, cx);
    }

    fn plan_day(&mut self, date: Option<Date>, window: &Window, cx: &mut Context<Self>) {
        let Some(date) = date else {
            let input = ItemUnscheduleInput {
                item: self.item.id.clone(),
                expected_version: Some(self.item.version),
            };
            return cx.call_in::<ItemUnschedule>(window, input, |this, answer, window, cx| {
                this.took(answer, None, window, cx);
            });
        };
        let (start, end) = self
            .block()
            .map(|(start, end)| (start.time(), end.time()))
            .unwrap_or((Time::constant(9, 0, 0, 0), Time::constant(10, 0, 0, 0)));
        self.plan(date.to_datetime(start), date.to_datetime(end), window, cx);
    }
    fn plan(&mut self, start: DateTime, end: DateTime, window: &Window, cx: &mut Context<Self>) {
        let end = if end > start {
            end
        } else {
            start
                .checked_add(SignedDuration::from_hours(1))
                .unwrap_or(end)
        };
        let input = ItemScheduleInput {
            item: self.item.id.clone(),
            expected_version: Some(self.item.version),
            start: start.strftime("%Y-%m-%dT%H:%M").to_string(),
            end: end.strftime("%Y-%m-%dT%H:%M").to_string(),
            time_zone: self.zone(cx),
            only_if_free: None,
        };
        cx.call_in::<ItemSchedule>(window, input, |this, answer, window, cx| {
            this.took(answer, None, window, cx);
        });
    }

    fn add_step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.step.read(cx).value().trim().to_owned();
        if title.is_empty() {
            return;
        }
        self.step
            .update(cx, |field, cx| field.set_value("", window, cx));
        let input = ItemCreateInput {
            title,
            parent: Some(self.item.id.clone()),
            ..Default::default()
        };
        cx.call_in::<ItemCreate>(window, input, |this, answer, window, cx| {
            match answer {
                Ok(step) => this.steps.push(step),
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.emit(Changed::Saved);
        });
    }

    fn ask_assign(&mut self, to: Someone, window: &mut Window, cx: &mut Context<Self>) {
        self.assignee
            .update(cx, |field, cx| field.clear(window, cx));
        let this = cx.entity();
        confirm(
            cx.text_with("todos.assignTo", &[("name", (&to.name).into())]),
            cx.text("todos.assignLead"),
            cx.text("todos.assignAction"),
            false,
            move |window, cx| {
                this.update(cx, |this, cx| {
                    let input = ItemAssignInput {
                        item: this.item.id.clone(),
                        to: to.id.clone(),
                    };
                    cx.call_in::<ItemAssign>(window, input, |this, answer, window, cx| {
                        this.took(answer, Some("todos.assigned"), window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn ask_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        confirm(
            cx.text("todos.deleteTask"),
            cx.text("todos.deleteLead"),
            cx.text("todos.delete"),
            true,
            move |window, cx| {
                this.update(cx, |this, cx| {
                    let input = ItemDeleteInput {
                        item: this.item.id.clone(),
                    };
                    cx.call_in::<ItemDelete>(window, input, |_, answer, window, cx| {
                        match answer {
                            Ok(_) => {
                                toast(cx.text("todos.deleted"), window, cx);
                                cx.emit(Changed::Closed);
                            }
                            Err(error) => toast_problem(&error, window, cx),
                        }
                        cx.emit(Changed::Saved);
                    });
                });
            },
            window,
            cx,
        );
    }

    /// Asks the person's own agent for a draft, or for a change to the one it made.
    fn ask_draft(&mut self, revise: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (title, action, hint) = if revise {
            ("todos.revise", "todos.revise", "todos.feedback")
        } else {
            ("todos.draft", "todos.askDraft", "todos.instruction")
        };
        let hint = cx.text(hint);
        let words = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(hint)
        });
        let (shown, this) = (words.clone(), cx.entity());
        Ask::new(cx.text(title), cx.text(action)).open(
            move |_, _| Textarea::new(&shown).into_any_element(),
            move |window, cx| {
                let words = words.read(cx).value().trim().to_owned();
                if revise && words.is_empty() {
                    return false;
                }
                this.update(cx, |this, cx| {
                    if revise {
                        return this.review("revise", Some(words), window, cx);
                    }
                    let input = ItemDelegateInput {
                        item: this.item.id.clone(),
                        expected_version: this.item.version,
                        instruction: (!words.is_empty()).then_some(words),
                    };
                    cx.call_in::<ItemDelegate>(window, input, |this, answer, window, cx| {
                        this.took(answer, None, window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }
    fn review(
        &mut self,
        decision: &str,
        feedback: Option<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let input = ItemReviewInput {
            item: self.item.id.clone(),
            expected_version: self.item.version,
            decision: decision.into(),
            feedback,
        };
        cx.call_in::<ItemReview>(window, input, |this, answer, window, cx| {
            this.took(answer, None, window, cx);
        });
    }

    /// The rules the page offers for a due date.
    fn repeats(date: Date) -> [(&'static str, String); 6] {
        let day = match date.weekday() {
            Weekday::Monday => "MO",
            Weekday::Tuesday => "TU",
            Weekday::Wednesday => "WE",
            Weekday::Thursday => "TH",
            Weekday::Friday => "FR",
            Weekday::Saturday => "SA",
            Weekday::Sunday => "SU",
        };
        let nth = (date.day() + 6) / 7;
        let nth = if nth > 4 { -1 } else { nth };
        [
            ("daily", "FREQ=DAILY".into()),
            ("weekly", format!("FREQ=WEEKLY;BYDAY={day}")),
            ("monthly", format!("FREQ=MONTHLY;BYDAY={nth}{day}")),
            ("monthDate", "FREQ=MONTHLY".into()),
            ("yearly", "FREQ=YEARLY".into()),
            ("weekdays", "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR".into()),
        ]
    }

    fn draw_repeat(&self, date: Date, cx: &mut Context<Self>) -> Div {
        let rule = self.item.repeat.as_ref().map(|repeat| repeat.rule.clone());
        let rules = Self::repeats(date);
        let label = match &rule {
            None => cx.text("todos.repeat.none"),
            Some(rule) => match rules.iter().find(|(_, known)| known == rule) {
                Some((id, _)) => cx.text(&format!("todos.repeat.{id}")),
                None => cx.text("todos.repeat.other"),
            },
        };
        let this = cx.entity();
        div().relative().named("repeat").child(
            Button::new("repeat")
                .outline()
                .icon(symbol("repeat"))
                .label(label)
                .disabled(!self.may_edit())
                .dropdown_menu(move |menu, _, cx| {
                    let none = [("none", None)];
                    let some = rules.iter().map(|(id, rule)| (*id, Some(rule.clone())));
                    none.into_iter()
                        .chain(some)
                        .fold(menu, |menu, (id, choice)| {
                            let this = this.clone();
                            menu.item(
                                PopupMenuItem::new(cx.text(&format!("todos.repeat.{id}")))
                                    .checked(choice == rule)
                                    .on_click(move |_, window, cx| {
                                        this.update(cx, |this, cx| {
                                            let changes = ItemUpdateInput {
                                                repeat: Some(choice.clone()),
                                                ..this.changes()
                                            };
                                            this.update(changes, window, cx);
                                        });
                                    }),
                            )
                        })
                }),
        )
    }

    fn draw_due(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let edit = self.may_edit();
        let date = self.due_date();
        if !edit {
            let text = due_text(&self.item, cx);
            return div().child(text.unwrap_or_else(|| cx.text("todos.noDate").into()));
        }
        column()
            .gap(px(8.))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        div().relative().flex_1().named("due").child(
                            DatePicker::new(&self.due)
                                .cleanable(true)
                                .placeholder(cx.text("todos.noDate")),
                        ),
                    )
                    .children(date.map(|date| {
                        time_button(
                            "due-time",
                            self.due_time(),
                            Some(cx.text("todos.noTime")),
                            move |time, window, cx| {
                                this.update(cx, |this, cx| {
                                    this.save_due(Some(date), time, window, cx);
                                });
                            },
                        )
                    })),
            )
            .children(date.map(|date| row().child(self.draw_repeat(date, cx))))
    }

    fn draw_plan(&self, cx: &mut Context<Self>) -> Div {
        let block = self.block();
        if !self.may_edit() {
            let text = block.map(|(start, end)| {
                let day = cx.clock().date_of(start.date());
                format!(
                    "{day} {}\u{2013}{}",
                    start.strftime("%H:%M"),
                    end.strftime("%H:%M")
                )
            });
            return div().child(text.unwrap_or_else(|| cx.text("todos.notPlanned").into()));
        }
        let (first, second) = (cx.entity(), cx.entity());
        let times = block.map(|(start, end)| {
            row()
                .gap(px(8.))
                .child(time_button(
                    "plan-start",
                    Some(start.time()),
                    None,
                    move |time, window, cx| {
                        let Some(time) = time else { return };
                        first.update(cx, |this, cx| {
                            let moved = start.date().to_datetime(time);
                            let length = start.duration_until(end);
                            let end = moved.checked_add(length).unwrap_or(moved);
                            this.plan(moved, end, window, cx);
                        });
                    },
                ))
                .child("\u{2013}")
                .child(time_button(
                    "plan-end",
                    Some(end.time()),
                    None,
                    move |time, window, cx| {
                        let Some(time) = time else { return };
                        second.update(cx, |this, cx| {
                            this.plan(start, start.date().to_datetime(time), window, cx);
                        });
                    },
                ))
        });
        let late = self
            .item
            .planned
            .as_ref()
            .is_some_and(|planned| planned.after_due);
        column()
            .gap(px(8.))
            .child(
                div().relative().named("plan").child(
                    DatePicker::new(&self.planned)
                        .cleanable(true)
                        .placeholder(cx.text("todos.notPlanned")),
                ),
            )
            .children(times)
            .children(late.then(|| {
                div()
                    .text_size(px(12.))
                    .text_color(cx.paint().error)
                    .child(cx.text("todos.afterDue"))
            }))
    }

    fn draw_steps(&self, cx: &mut Context<Self>) -> Div {
        let edit = self.may_edit();
        let steps: Vec<_> = self
            .steps
            .iter()
            .map(|step| {
                let done = step.state == "done";
                let (tick, open) = (step.id.clone(), step.id.clone());
                let icon = if done {
                    "check_circle"
                } else {
                    "radio_button_unchecked"
                };
                let label = cx.text(if done { "todos.undone" } else { "todos.done" });
                row()
                    .id(SharedString::from(step.id.clone()))
                    .gap(px(4.))
                    .child(
                        icon_button("step-tick", icon, label)
                            .small()
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.emit(Changed::Done(tick.clone()));
                            }))
                            .named(format!("step-tick {}", step.title)),
                    )
                    .child(
                        div()
                            .id("step-open")
                            .flex_1()
                            .min_w_0()
                            .cursor_pointer()
                            .when(done, |title| {
                                title
                                    .line_through()
                                    .text_color(cx.paint().on_surface_variant)
                            })
                            .child(step.title.clone())
                            .on_click(cx.listener(move |_, _, _, cx| {
                                cx.emit(Changed::Open(open.clone()));
                            })),
                    )
            })
            .collect();
        column().gap(px(4.)).children(steps).children(edit.then(|| {
            div()
                .relative()
                .child(Input::new(&self.step).prefix(symbol("add").size(px(16.))))
                .named("add-step")
        }))
    }

    /// Where the to-do came from, as the page opens it.
    fn source(&self) -> Option<(&'static str, &'static str, Option<Route>)> {
        let source = self.item.source.as_ref()?;
        let id = source.id.as_deref().filter(|_| source.available);
        let anchor = |name: &str| {
            source
                .anchor
                .as_ref()
                .and_then(|anchor| anchor[name].as_str())
        };
        let (icon, name) = match source.r#type.as_str() {
            "chat.conversation" => ("chat", "todos.source.chat"),
            "mail.mailbox" => ("mail", "todos.source.mail"),
            "minutes.summary" => ("videocam", "todos.source.minutes"),
            _ => ("description", "todos.source.file"),
        };
        let route = id.and_then(|id| match source.r#type.as_str() {
            "chat.conversation" => {
                let mut route = Route::of(["chat", "c", id]);
                if let Some(thread) = anchor("thread") {
                    route.path.extend(["t".to_owned(), thread.to_owned()]);
                }
                if let Some(message) = anchor("id") {
                    route.path.extend(["m".to_owned(), message.to_owned()]);
                }
                Some(route)
            }
            "mail.mailbox" => Some(match anchor("id") {
                Some(message) => Route::of(["mail", "message", message]).with("mailbox", id),
                None => Route::of(["mail", id, "inbox"]),
            }),
            "minutes.summary" => Some(Route::of([
                "meet",
                "minutes",
                id,
                anchor("id").unwrap_or(""),
            ])),
            "files.file" => Some(match anchor("id") {
                Some(at) => Route::of(["file", id]).with("anchor", at),
                None => Route::of(["file", id]),
            }),
            _ => None,
        });
        Some((icon, name, route))
    }

    fn draw_draft(&self, cx: &mut Context<Self>) -> Option<Div> {
        let Some(work) = &self.item.agent_work else {
            return (self.item.can_delegate == Some(true) && self.may_edit()).then(|| {
                row().child(
                    Button::new("draft")
                        .outline()
                        .icon(symbol("smart_toy"))
                        .label(cx.text("todos.draft"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_draft(false, window, cx);
                        }))
                        .named("draft"),
                )
            });
        };
        let known = ["queued", "working", "in_review", "accepted", "failed"];
        let state = known.iter().find(|state| **state == work.state)?;
        let file = work.file.clone().map(|file| {
            Button::new("open-draft")
                .outline()
                .label(cx.text("todos.openDraft"))
                .on_click(move |_, window, cx| open(Route::of(["file", &file]), window, cx))
                .named("open-draft")
        });
        let review = (work.state == "in_review").then(|| {
            row()
                .gap(px(8.))
                .child(
                    Button::new("revise")
                        .outline()
                        .label(cx.text("todos.revise"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_draft(true, window, cx);
                        }))
                        .named("revise"),
                )
                .child(
                    Button::new("accept")
                        .primary()
                        .label(cx.text("todos.accept"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.review("accept", None, window, cx);
                        }))
                        .named("accept"),
                )
        });
        Some(
            column()
                .gap(px(8.))
                .child(
                    row()
                        .gap(px(6.))
                        .child(symbol("smart_toy").size(px(18.)))
                        .child(cx.text(&format!("todos.work.{state}"))),
                )
                .children(work.error.clone().map(|error| quiet(error, cx)))
                .children(file.map(|file| row().child(file)))
                .children(review),
        )
    }

    fn draw_lists(&self, cx: &mut Context<Self>) -> Div {
        let name = |list: &List, cx: &App| -> SharedString {
            if list.primary {
                cx.text("todos.mine")
            } else {
                list.title.clone().into()
            }
        };
        let now = self.lists.iter().find(|list| list.id == self.item.list);
        let label = now.map(|list| name(list, cx)).unwrap_or_default();
        let choices: Vec<_> = self
            .lists
            .iter()
            .filter(|list| list.access != "read")
            .map(|list| (list.id.clone(), name(list, cx)))
            .collect();
        let (this, here) = (cx.entity(), self.item.list.clone());
        row().child(
            div().relative().named("move").child(
                Button::new("move")
                    .outline()
                    .icon(symbol("list_alt"))
                    .label(label)
                    .disabled(!self.may_edit() || choices.len() < 2 || self.item.parent.is_some())
                    .dropdown_menu(move |menu, _, _| {
                        choices.iter().fold(menu, |menu, (id, name)| {
                            let (this, id) = (this.clone(), id.clone());
                            menu.item(
                                PopupMenuItem::new(name.clone())
                                    .checked(id == here)
                                    .on_click(move |_, window, cx| {
                                        this.update(cx, |this, cx| {
                                            let changes = ItemUpdateInput {
                                                list: Some(id.clone()),
                                                ..this.changes()
                                            };
                                            this.update(changes, window, cx);
                                        });
                                    }),
                            )
                        })
                    }),
            ),
        )
    }

    fn draw_menu(&self, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let may_delete = self.item.access == "manage";
        let follows = self.item.following == Some(true);
        div().relative().named("item-menu").child(
            icon_button("item-menu", "more_vert", cx.text("todos.options"))
                .disabled(!may_delete && !follows)
                .dropdown_menu(move |menu, _, cx| {
                    let (first, second) = (this.clone(), this.clone());
                    menu.when(follows, |menu| {
                        menu.item(
                            menu_item("unfollow", "close", cx.text("todos.unfollow")).on_click(
                                move |_, window, cx| {
                                    first.update(cx, |this, cx| this.unfollow(window, cx));
                                },
                            ),
                        )
                    })
                    .when(may_delete, |menu| {
                        menu.item(
                            menu_item("delete-item", "delete", cx.text("todos.deleteTask"))
                                .on_click(move |_, window, cx| {
                                    second.update(cx, |this, cx| this.ask_delete(window, cx));
                                }),
                        )
                    })
                }),
        )
    }
    fn unfollow(&mut self, window: &Window, cx: &mut Context<Self>) {
        let input = ItemFollowInput {
            item: self.item.id.clone(),
            following: false,
            message: None,
        };
        cx.call_in::<ItemFollow>(window, input, |this, answer, window, cx| {
            this.took(answer, None, window, cx);
        });
    }
}

impl Render for Detail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let edit = self.may_edit();
        let still = cx.paint().surface_container;
        let done = self.item.state == "done";
        let mine = self.item.owner.id == Workspace::of(cx).me.user.id;
        let id = self.item.id.clone();
        let finish = (self.item.access != "read" && self.item.state != "pending").then(|| {
            let label = cx.text(if done { "todos.undone" } else { "todos.done" });
            Button::new("finish")
                .outline()
                .icon(symbol(if done { "undo" } else { "check" }))
                .label(label)
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(Changed::Done(id.clone()))))
                .named("finish")
        });
        let close = icon_button("close-detail", "close", cx.text("todos.close"))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Changed::Closed)))
            .named("close-detail");
        let source = self.source().map(|(icon, name, route)| {
            let label = cx.text(if route.is_some() {
                name
            } else {
                "todos.source.gone"
            });
            row().child(
                Button::new("source")
                    .outline()
                    .icon(symbol(icon))
                    .label(label)
                    .disabled(route.is_none())
                    .on_click(move |_, window, cx| {
                        if let Some(route) = route.clone() {
                            open(route, window, cx);
                        }
                    })
                    .named("source"),
            )
        });
        let people = (mine && edit && self.item.parent.is_none()).then(|| {
            let may = self.item.members_can_edit;
            column()
                .gap(px(8.))
                .child(div().relative().child(self.related.clone()).named("people"))
                .children((!self.item.related.is_empty()).then(|| {
                    Switch::new("members-edit")
                        .checked(may)
                        .label(cx.text("todos.membersCanEdit"))
                        .on_click(cx.listener(|this, on: &bool, window, cx| {
                            let changes = ItemUpdateInput {
                                members_can_edit: Some(*on),
                                ..this.changes()
                            };
                            this.update(changes, window, cx);
                        }))
                }))
        });
        let waits = self
            .item
            .assigned_to
            .as_ref()
            .filter(|to| to.id != self.item.owner.id)
            .and_then(|to| to.name.clone());
        let assign: Option<AnyElement> = match waits {
            Some(name) => Some(
                quiet(cx.text_with("todos.waitsFor", &[("name", name.into())]), cx)
                    .into_any_element(),
            ),
            None => (mine && edit && self.item.parent.is_none()).then(|| {
                div()
                    .relative()
                    .child(self.assignee.clone())
                    .named("assign")
                    .into_any_element()
            }),
        };
        let made = self.item.created_by.name.clone().map(|name| {
            let kind = self.item.created_by.kind.as_str();
            let text = if kind == "app" {
                "todos.madeThrough"
            } else {
                "todos.madeBy"
            };
            quiet(cx.text_with(text, &[("name", name.into())]), cx)
        });
        column()
            .w(px(364.))
            .flex_none()
            .h_full()
            .bg(cx.paint().surface)
            .border_l_1()
            .border_color(cx.paint().outline_variant)
            .child(
                main_head(cx)
                    .child(
                        div()
                            .flex_1()
                            .children(finish.map(|button| row().child(button))),
                    )
                    .child(self.draw_menu(cx))
                    .child(close),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .p(px(16.))
                        .gap(px(16.))
                        .child(
                            div()
                                .relative()
                                .child(
                                    Input::new(&self.title)
                                        .disabled(!edit)
                                        .when(!edit, |field| field.bg(still)),
                                )
                                .named("title"),
                        )
                        .child(
                            div()
                                .relative()
                                .child(
                                    Textarea::new(&self.notes)
                                        .disabled(!edit)
                                        .when(!edit, |field| field.bg(still)),
                                )
                                .named("notes"),
                        )
                        .child(field(cx.text("todos.due"), self.draw_due(cx), cx))
                        .child(field(cx.text("todos.planned"), self.draw_plan(cx), cx))
                        .children(
                            self.item
                                .parent
                                .is_none()
                                .then(|| field(cx.text("todos.steps"), self.draw_steps(cx), cx)),
                        )
                        .child(field(cx.text("todos.list"), self.draw_lists(cx), cx))
                        .children(people.map(|people| field(cx.text("todos.people"), people, cx)))
                        .children(assign.map(|assign| field(cx.text("todos.assign"), assign, cx)))
                        .children(
                            self.draw_draft(cx)
                                .map(|draft| field(cx.text("todos.draftTitle"), draft, cx)),
                        )
                        .children(source)
                        .children(made),
                ),
            )
            .named("detail")
    }
}

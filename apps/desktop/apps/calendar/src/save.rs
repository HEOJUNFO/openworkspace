//! Saving what a form holds: a to-do, a new event, or a change of one, of all its occurrences or of some.

use crate::{
    calls::work_in,
    form::{Clocks, Content, FILE, Form, Kind, MEETING, Meet, Said},
    layout::{add_days, days_between},
    marks::has_marks,
    slot::Slot,
};
use gpui::{AppContext, Context, IntoElement, ParentElement, SharedString, Styled, Window, px};
use gpui_component::radio::{Radio, RadioGroup};
use jiff::civil::DateTime;
use ows_api::{
    calendar::{
        EventCreate, EventCreateInput, EventUpdate, EventUpdateInput, ReminderSet,
        ReminderSetInput,
        event_create::{Attachment, Dst, Time},
        event_get::Event,
    },
    meet::{MeetingCreate, MeetingCreateInput},
    todos::{ItemCreate, ItemCreateInput, item_create::Planned},
};
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Named, Words, Workspace,
    parts::{Ask, column},
};

/// Asks which occurrences are meant, and goes on with the answer.
pub fn ask_scope(
    title: SharedString,
    choices: Vec<&'static str>,
    then: impl Fn(&'static str, &mut Window, &mut gpui::App) + 'static,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let chosen = cx.new(|_| 0usize);
    let shown = chosen.clone();
    let named = choices.clone();
    Ask::new(title, cx.text("calendar.ok")).width(400.).open(
        move |_, cx| {
            let marked = shown.clone();
            let radios = named.iter().map(|choice| {
                Radio::new(*choice).label(cx.text(&format!("calendar.scope.{choice}")))
            });
            column()
                .relative()
                .py(px(4.))
                .child(
                    RadioGroup::vertical("scope")
                        .children(radios)
                        .selected_index(Some(*shown.read(cx)))
                        .on_change(move |at, _, cx| {
                            marked.update(cx, |marked, cx| {
                                *marked = *at;
                                cx.notify();
                            });
                        }),
                )
                .named("scope")
                .into_any_element()
        },
        move |window, cx| {
            let at = *chosen.read(cx);
            then(choices[at], window, cx);
            true
        },
        window,
        cx,
    );
}

fn minute(at: DateTime) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S").to_string()
}

impl Form {
    fn time_input(&self, cx: &gpui::App) -> Time {
        let times = self.times.read(cx);
        let own = self
            .event
            .as_ref()
            .and_then(|(event, _)| event.time.dst.as_ref());
        let dst = match &self.clocks {
            Some(clocks) => {
                let or = |of: bool, usual: &str| {
                    if of {
                        clocks.chosen.clone()
                    } else {
                        usual.into()
                    }
                };
                Some(Dst {
                    skipped: or(clocks.skipped, "shiftForward"),
                    repeated: or(!clocks.skipped, "earlier"),
                })
            }
            None => own.map(|own| Dst {
                skipped: own.skipped.clone(),
                repeated: own.repeated.clone(),
            }),
        };
        times.slot().input(times.zone(), dst)
    }

    /// The time for every occurrence: other hours keep the first day of the series, and other dates move it there.
    fn series_time(&self, before: &Content, cx: &gpui::App) -> Time {
        let changed = self.time_input(cx);
        let slot = self.times.read(cx).slot();
        let Some((event, Some(_))) = &self.event else {
            return changed;
        };
        let dates = |slot: &Slot| (slot.first, slot.last, slot.all_day);
        if event.time.kind == "allDay" || slot.all_day || dates(&slot) != dates(&before.slot) {
            return changed;
        }
        let first = event.time.start.get(..10).and_then(|day| day.parse().ok());
        let Some(first) = first else { return changed };
        let kept = Slot {
            first,
            last: add_days(first, days_between(slot.first, slot.last)),
            ..slot
        };
        Time {
            start: crate::model::local(kept.from()),
            end: crate::model::local(kept.to()),
            ..changed
        }
    }

    /// Saves it, after asking which occurrences a change is meant for.
    pub(crate) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving || self.over_limit(cx) {
            return;
        }
        if self.times.read(cx).slot().range().is_none() {
            self.problem = Some(cx.text("calendar.tasks.timeError"));
            return cx.notify();
        }
        if self.kind == Kind::Task {
            return self.save_todo(window, cx);
        }
        let now = self.content(cx);
        let Some((event, occurrence)) = &self.event else {
            return self.create(now, window, cx);
        };
        let Some(before) = self.before.clone() else {
            return;
        };
        let only_reminder = Content {
            reminder: before.reminder,
            ..now.clone()
        } == before;
        if only_reminder {
            let input = ReminderSetInput {
                event: event.id.clone(),
                minutes: now.reminder,
            };
            self.saving = true;
            return cx.call_in::<ReminderSet>(window, input, |this, answer, _, cx| {
                this.was_saved(answer.map(|_| None), cx);
            });
        }
        if event.recurrence.is_none() || occurrence.is_none() {
            return self.update("all", window, cx);
        }
        // One occurrence has a time and guests of its own, and nothing else.
        let alone = Content {
            slot: before.slot,
            zone: before.zone.clone(),
            guests: before.guests.clone(),
            ..now.clone()
        } == before;
        let choices = if !now.outside.is_empty() || !before.outside.is_empty() {
            vec!["all"]
        } else if alone {
            vec!["this", "following", "all"]
        } else {
            vec!["following", "all"]
        };
        let this = cx.entity();
        ask_scope(
            cx.text("calendar.editRecurring"),
            choices,
            move |scope, window, cx| {
                this.update(cx, |this, cx| this.update(scope, window, cx));
            },
            window,
            cx,
        );
    }

    fn save_todo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.title.read(cx).value().trim().to_owned();
        if title.is_empty() {
            self.problem = Some(cx.text("calendar.tasks.needsTitle"));
            return cx.notify();
        }
        let times = self.times.read(cx);
        let slot = times.slot();
        let notes = self.words.read(cx).plain(cx);
        // Hours reserve the time. A day alone is when it is due.
        let planned = Planned {
            start: minute(slot.from()),
            end: minute(slot.to()),
            time_zone: Some(times.zone().to_owned()),
        };
        let input = ItemCreateInput {
            title,
            notes: Some(notes).filter(|notes| !notes.is_empty()),
            list: Some(self.list.clone()).filter(|list| !list.is_empty()),
            due: slot.all_day.then(|| Some(slot.first.to_string())),
            planned: (!slot.all_day).then_some(Some(planned)),
            ..Default::default()
        };
        self.saving = true;
        self.problem = None;
        cx.call_in::<ItemCreate>(window, input, |this, answer, _, cx| match answer {
            Ok(_) => cx.emit(Said::Saved(cx.text("calendar.tasks.created"))),
            Err(error) => this.was_refused(&error, cx),
        });
    }

    /// The meeting that is still to be made for it.
    fn meeting_input(&self, now: &Content, cx: &gpui::App) -> Option<MeetingCreateInput> {
        let wanted = now.meet && !matches!(self.meet, Meet::Attached(_)) && self.made.is_none();
        if !wanted {
            return None;
        }
        let zone = self.times.read(cx).time_zone(cx);
        let (start, end) = now.slot.instants(&zone)?;
        let me = &Workspace::of(cx).me.user.id;
        let invitees = self.people(cx).into_iter().map(|(id, _)| id);
        let short = |text: &str, most: usize| text.chars().take(most).collect::<String>();
        Some(MeetingCreateInput {
            title: Some(short(&now.title, 200)).filter(|title| !title.is_empty()),
            start: Some(start.as_millisecond()),
            end: Some(end.as_millisecond()),
            time_zone: Some(now.zone.clone()),
            recurrence: now.rule.as_deref().map(|rule| short(rule, 500)),
            invitees: Some(invitees.filter(|id| id != me).collect()),
            calendar_event: Some(false),
            ..Default::default()
        })
    }
    /// The files, and the meeting that is there already.
    fn attached(&self) -> Vec<Attachment> {
        let file = |id: &String| Attachment {
            r#type: FILE.into(),
            id: id.clone(),
        };
        let mut all: Vec<_> = self.files.iter().map(|(id, _)| file(id)).collect();
        let meeting = match &self.meet {
            Meet::Attached(id) => Some(id),
            Meet::None => None,
            Meet::Unsaid | Meet::Wanted => self.made.as_ref(),
        };
        all.extend(meeting.map(|id| Attachment {
            r#type: MEETING.into(),
            id: id.clone(),
        }));
        // What else is attached stays as it is.
        if let Some((event, _)) = &self.event {
            let others = event.attachments.iter();
            let others = others.filter(|one| one.r#type != FILE && one.r#type != MEETING);
            all.extend(others.map(crate::marks::alike));
        }
        all
    }

    fn create(&mut self, now: Content, window: &mut Window, cx: &mut Context<Self>) {
        let lines = self.words.read(cx).lines(cx);
        let marked = has_marks(&lines);
        let meeting = self.meeting_input(&now, cx);
        let attached = self.attached();
        let google = now.calendar.starts_with("google-");
        let some = |text: String| Some(text).filter(|text| !text.is_empty());
        let input = EventCreateInput {
            title: Some(now.title.clone()),
            time: self.time_input(cx),
            calendar: some(now.calendar.clone()),
            recurrence: now.rule.clone(),
            location: some(now.location.clone()),
            description: some(self.words.read(cx).plain(cx)),
            description_lines: marked.then_some(lines),
            attendees: Some(now.guests.clone()).filter(|guests| !guests.is_empty()),
            external_attendees: Some(now.outside.clone()).filter(|outside| !outside.is_empty()),
            busy: self.busy.or(now.kind.guards().then_some(true)),
            visibility: Some(now.visibility.clone()),
            color: now.color.clone().map(Some),
            reminder_minutes: Some(now.reminder),
            event_kind: Some(now.kind.name().into()),
            auto_decline: now.kind.guards().then_some(now.decline),
            decline_message: some(now.decline_note.clone())
                .filter(|_| now.kind.guards() && now.decline),
            guest_permissions: (!google).then(|| self.permissions.clone()),
            resources: Some(now.rooms.clone()).filter(|rooms| !rooms.is_empty()),
            write_to_external: self.write_outside.then_some(true),
            external_account_id: self
                .accounts
                .first()
                .filter(|_| self.write_outside)
                .map(|one| one.id.clone()),
            ..Default::default()
        };
        self.send(meeting, attached, window, cx, move |api, attached| {
            let input = EventCreateInput {
                attachments: Some(attached).filter(|all| !all.is_empty()),
                ..input
            };
            api.call::<EventCreate>(&input).map(Some)
        });
    }

    fn update(&mut self, scope: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.content(cx);
        let (Some((event, occurrence)), Some(before)) = (&self.event, &self.before) else {
            return;
        };
        let touched = (now.slot, &now.zone) != (before.slot, &before.zone) || self.clocks.is_some();
        let recurrence_id = occurrence.as_ref().map(|one| one.recurrence_id.clone());
        let mut input = EventUpdateInput {
            event: event.id.clone(),
            expected_version: event.version,
            reminder_minutes: (now.reminder != before.reminder).then_some(now.reminder),
            ..Default::default()
        };
        if event.recurrence.is_some() {
            input.scope = Some(scope.into());
        }
        if scope == "this" {
            input.recurrence_id = recurrence_id;
            input.attendees = Some(now.guests.clone());
            input.time = touched.then(|| self.time_input(cx));
            return self.send(None, vec![], window, cx, move |api, _| {
                api.call::<EventUpdate>(&input)
                    .map(|answer| Some(answer.event))
            });
        }
        let following = scope == "following";
        if following {
            input.recurrence_id = recurrence_id.clone();
        }
        // Whoever was invited to the opened occurrence alone stays so, and whoever is not there stays invited.
        let known = event.occurrences.iter().flatten();
        let alone = known
            .into_iter()
            .find(|one| Some(&one.recurrence_id) == recurrence_id.as_ref());
        let mut guests = now.guests.clone();
        if let Some(alone) = alone {
            guests.retain(|id| !alone.attendees.iter().any(|one| one.id == *id));
            for id in alone.excluded.iter().flatten() {
                if !guests.contains(id) {
                    guests.push(id.clone());
                }
            }
        }
        input.attendees = Some(guests);
        if !(now.outside.is_empty() && before.outside.is_empty()) {
            input.external_attendees = Some(now.outside.clone());
        }
        input.title = Some(now.title.clone());
        input.location = Some(now.location.clone());
        input.visibility = Some(now.visibility.clone());
        input.busy = Some(now.busy);
        if now.words != before.words {
            input.description = Some(self.words.read(cx).plain(cx));
            input.description_lines = Some(self.words.read(cx).lines(cx));
        }
        if now.color != before.color {
            input.color = Some(now.color.clone());
        }
        if now.permissions != before.permissions && !now.calendar.starts_with("google-") {
            input.guest_permissions = Some(self.permissions.clone());
        }
        if now.kind.guards() {
            input.event_kind = Some(now.kind.name().into());
            input.auto_decline = Some(now.decline);
            if now.decline_note != before.decline_note {
                input.decline_message = Some(now.decline_note.clone());
            }
        } else if before.kind != now.kind {
            input.event_kind = Some(now.kind.name().into());
        }
        if now.rooms != before.rooms {
            input.resources = Some(now.rooms.clone());
        }
        if now.calendar != before.calendar {
            input.calendar = Some(now.calendar.clone());
        }
        if now.rule != before.rule {
            input.recurrence = Some(now.rule.clone());
        }
        if touched {
            input.time = Some(if following {
                self.time_input(cx)
            } else {
                self.series_time(before, cx)
            });
        }
        let changed = now.files != before.files || now.meet != before.meet;
        let meeting = self.meeting_input(&now, cx).filter(|_| changed);
        self.send(
            meeting,
            self.attached(),
            window,
            cx,
            move |api, attached| {
                if changed {
                    input.attachments = Some(attached);
                }
                api.call::<EventUpdate>(&input)
                    .map(|answer| Some(answer.event))
            },
        );
    }

    /// Makes the meeting first, where one is wanted, and then sends the event. A meeting whose event was refused is
    /// kept for the next try.
    fn send(
        &mut self,
        meeting: Option<MeetingCreateInput>,
        mut attached: Vec<Attachment>,
        window: &mut Window,
        cx: &mut Context<Self>,
        send: impl FnOnce(&Api, Vec<Attachment>) -> Result<Option<Event>, CallError> + Send + 'static,
    ) {
        self.saving = true;
        self.problem = None;
        cx.notify();
        work_in(
            cx,
            window,
            move |api| {
                let made = match meeting.map(|input| api.call::<MeetingCreate>(&input)) {
                    Some(Err(error)) => return (None, Err(error)),
                    Some(Ok(answer)) => Some(answer.meeting.id),
                    None => None,
                };
                attached.extend(made.iter().map(|id| Attachment {
                    r#type: MEETING.into(),
                    id: id.clone(),
                }));
                (made, send(api, attached))
            },
            |this, (made, answer), _, cx| {
                if made.is_some() {
                    this.made = made;
                }
                this.was_saved(answer, cx);
            },
        );
    }

    fn was_saved(&mut self, answer: Result<Option<Event>, CallError>, cx: &mut Context<Self>) {
        match answer {
            Ok(event) => {
                let outside = event.and_then(|event| event.external_sync);
                let written = outside.is_some_and(|sync| sync.written);
                let said = if self.write_outside && !written {
                    "calendar.coex.savedLocally"
                } else {
                    "calendar.saved"
                };
                self.saving = false;
                cx.emit(Said::Saved(cx.text(said)));
            }
            Err(error) => self.was_refused(&error, cx),
        }
    }

    fn was_refused(&mut self, error: &CallError, cx: &mut Context<Self>) {
        self.saving = false;
        self.problem = Some(cx.problem(error));
        if let CallError::Refused(refused) = error {
            let kind = refused.detail["kind"].as_str();
            let options = refused.detail["choices"].as_array();
            if let (Some(kind @ ("skipped" | "repeated")), Some(options)) = (kind, options) {
                // Without the one start there is nothing left: skipping is for what repeats.
                let repeats = self.times.read(cx).rule().is_some();
                let options: Vec<_> = options
                    .iter()
                    .filter_map(|option| option.as_str())
                    .filter(|option| *option != "skip" || repeats)
                    .map(str::to_owned)
                    .collect();
                self.clocks = options.first().cloned().map(|chosen| Clocks {
                    skipped: kind == "skipped",
                    options,
                    chosen,
                });
            }
        }
        cx.notify();
    }
}

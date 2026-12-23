//! An event as it is read: when, where, with whom, what belongs to it, and the person's answer to the invitation.

use crate::{
    fields::Lead,
    form::{FILE, MEETING},
    model::Shown,
    save::ask_scope,
    slot::Slot,
};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Focusable, ScrollHandle,
    SharedString, Subscription, Window, prelude::*, px,
};
use gpui_component::input::{Input, InputState, Textarea, TextareaState};
use jiff::Timestamp;
use ows_api::{
    calendar::{
        ConflictGet, ConflictGetInput, ConflictGetOutput, ConflictResolve, ConflictResolveInput,
        EventDelete, EventDeleteInput, EventGet, EventGetInput, EventRespond, EventRespondInput,
        EventUpdate, EventUpdateInput, GoogleSync, GoogleSyncInput, ReminderSet, ReminderSetInput,
        event_get::{Event, Response},
    },
    copilot::{
        MeetingprepConfigure, MeetingprepConfigureInput, MeetingprepGet, MeetingprepGetInput,
        MeetingprepGetOutput, MeetingprepSettings, MeetingprepSettingsInput,
        MeetingprepSettingsOutput,
    },
    meet::{MeetingGet, MeetingGetInput},
};
use ows_ui::{
    Calls, Loaded, Named, Route, When, Words, Workspace, open,
    parts::{Ask, column, field, toast, toast_problem},
    pick::People,
};

/// What the card tells the calendar.
pub enum Left {
    Closed,
    /// Change it; with a video meeting, where one is to be added.
    Edit(Box<Event>, bool),
    /// Make another like it.
    Copy(Box<Event>),
    Done(SharedString),
}

pub struct Details {
    pub(crate) shown: Shown,
    pub(crate) calendar: Option<SharedString>,
    /// Whether the event is on a calendar of the person's own.
    pub(crate) own: bool,
    pub(crate) event: Loaded<Event>,
    pub(crate) answer: Option<String>,
    pub(crate) sending: bool,
    pub(crate) update: Entity<TextareaState>,
    pub(crate) update_kept: bool,
    pub(crate) code: Option<Result<String, ()>>,
    pub(crate) brief: Option<MeetingprepGetOutput>,
    pub(crate) prep: Option<MeetingprepSettingsOutput>,
    pub(crate) clash: Option<ConflictGetOutput>,
    pub(crate) clash_note: Option<SharedString>,
    pub(crate) reminder: Option<i64>,
    pub(crate) own_reminder: bool,
    pub(crate) minutes: Entity<InputState>,
    /// A link leads here.
    pub(crate) marked: bool,
    pub(crate) scroll: ScrollHandle,
    focus: FocusHandle,
    _heard: Subscription,
}
impl EventEmitter<Left> for Details {}
impl Focusable for Details {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Details {
    pub fn new(
        shown: Shown,
        calendar: Option<&ows_api::calendar::calendar_list::Calendar>,
        marked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let me = &Workspace::of(cx).me.user.id;
        let own = calendar.is_some_and(|one| one.owner.id == *me);
        let hint = cx.text("calendar.agent.updatePlaceholder");
        let update = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 5)
                .placeholder(hint)
        });
        let minutes = cx.new(|cx| InputState::new(window, cx));
        let answer = shown.it.response.clone();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let heard = cx.follow(&["calendar.event.", "copilot.agent.acted"], |this, cx| {
            this.read_again(cx);
        });
        let mut this = Self {
            calendar: calendar.map(|one| one.name.clone().into()),
            shown,
            own,
            event: Loaded::Waiting,
            answer,
            sending: false,
            update,
            update_kept: false,
            code: None,
            brief: None,
            prep: None,
            clash: None,
            clash_note: None,
            reminder: None,
            own_reminder: false,
            minutes,
            marked,
            scroll: ScrollHandle::new(),
            focus,
            _heard: heard,
        };
        this.read(window, cx);
        this
    }

    fn read(&mut self, window: &Window, cx: &mut Context<Self>) {
        let input = EventGetInput {
            event: self.shown.it.event.clone(),
        };
        cx.call_in::<EventGet>(window, input, |this, answer, window, cx| {
            this.event.take(answer);
            this.take(window, cx);
        });
        if self.shown.it.recurring && self.shown.it.can_edit && self.own {
            self.read_clash(cx);
        }
        self.read_brief(cx);
    }
    pub(crate) fn read_again(&mut self, cx: &mut Context<Self>) {
        let input = EventGetInput {
            event: self.shown.it.event.clone(),
        };
        cx.call::<EventGet>(input, |this, answer, cx| {
            this.event.take(answer);
            this.read_meeting(cx);
        });
        self.read_brief(cx);
    }
    pub(crate) fn retry(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.event = Loaded::Waiting;
        self.read(window, cx);
        cx.notify();
    }
    fn take(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(event) = self.event.ready() else {
            return;
        };
        self.reminder = event.reminder_minutes;
        if let Some(minutes) = self.reminder.filter(|_| !self.own_reminder) {
            self.minutes.update(cx, |field, cx| {
                field.set_value(minutes.to_string(), window, cx);
            });
        }
        let me = Workspace::of(cx).me.user.id.clone();
        if let Some(mine) = self.response_of(&me) {
            let (response, update) = (mine.response.clone(), mine.update.clone());
            self.answer = Some(response);
            if let Some(update) = update {
                self.update
                    .update(cx, |field, cx| field.set_value(update, window, cx));
            }
        }
        self.read_meeting(cx);
    }
    fn read_meeting(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.meeting().filter(|_| self.code.is_none()) else {
            return;
        };
        let input = MeetingGetInput {
            meeting: Some(id),
            ..Default::default()
        };
        cx.call::<MeetingGet>(input, |this, answer, _| {
            this.code = Some(answer.map(|one| one.meeting.code).map_err(|_| ()));
        });
    }
    pub(crate) fn meeting(&self) -> Option<String> {
        let attachments = self.event.ready()?.attachments.iter();
        let mut meetings = attachments.filter(|one| one.r#type == MEETING);
        meetings.next().map(|one| one.id.clone())
    }
    pub(crate) fn files(&self) -> Vec<String> {
        let attachments = self.event.ready().into_iter();
        let attachments = attachments.flat_map(|event| &event.attachments);
        let files = attachments.filter(|one| one.r#type == FILE);
        files.map(|one| one.id.clone()).collect()
    }

    /// What someone answered for this occurrence, or for all of them.
    pub(crate) fn response_of(&self, person: &str) -> Option<&Response> {
        let event = self.event.ready()?;
        let id = &self.shown.it.recurrence_id;
        let all = event.responses.iter().flatten();
        let of = all.filter(|one| one.person == person).collect::<Vec<_>>();
        let own = of.iter().find(|one| one.recurrence_id.as_ref() == Some(id));
        if let Some(own) = own {
            return Some(own);
        }
        let known = event.occurrences.iter().flatten();
        let alone = known.into_iter().find(|one| one.recurrence_id == *id);
        let unanswered = alone.and_then(|one| one.unanswered.as_ref());
        if unanswered.is_some_and(|open| open.iter().any(|id| id == person)) {
            return None;
        }
        of.into_iter().find(|one| one.recurrence_id.is_none())
    }
    /// Those invited to all occurrences and to this one, without those who are not there this time.
    pub(crate) fn guests(&self) -> Vec<ows_api::calendar::event_list::Attendee> {
        let Some(event) = self.event.ready() else {
            return vec![];
        };
        let known = event.occurrences.iter().flatten();
        let alone = known
            .into_iter()
            .find(|one| one.recurrence_id == self.shown.it.recurrence_id);
        let excluded = alone.and_then(|one| one.excluded.as_ref());
        let is_out = |id: &String| excluded.is_some_and(|out| out.contains(id));
        let mut guests: Vec<_> = event
            .attendees
            .iter()
            .filter(|one| !is_out(&one.id))
            .cloned()
            .collect();
        for one in alone.iter().flat_map(|alone| &alone.attendees) {
            if !guests.iter().any(|other| other.id == one.id) {
                guests.push(one.clone());
            }
        }
        guests
    }
    /// Whether the person is invited to all occurrences, and so chooses which an answer is for.
    fn invited_to_all(&self, cx: &gpui::App) -> bool {
        let me = &Workspace::of(cx).me.user.id;
        let attendees = self.event.ready().map(|event| &event.attendees);
        !self.shown.it.recurring || attendees.is_some_and(|all| all.iter().any(|one| one.id == *me))
    }

    pub(crate) fn answer(
        &mut self,
        choice: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.shown.it.recurring {
            return self.respond(choice, false, window, cx);
        }
        if !self.invited_to_all(cx) {
            return self.respond(choice, true, window, cx);
        }
        let this = cx.entity();
        ask_scope(
            cx.text("calendar.respondRecurring"),
            vec!["this", "all"],
            move |scope, window, cx| {
                this.update(cx, |this, cx| {
                    this.respond(choice, scope == "this", window, cx);
                });
            },
            window,
            cx,
        );
    }
    pub(crate) fn save_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let alone = self.shown.it.recurring && !self.invited_to_all(cx);
        self.respond("agent", alone, window, cx);
    }
    fn respond(
        &mut self,
        choice: &'static str,
        alone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let update = self.update.read(cx).value().trim().to_owned();
        let input = EventRespondInput {
            event: Some(self.shown.it.event.clone()),
            response: Some(choice.into()),
            recurrence_id: alone.then(|| self.shown.it.recurrence_id.clone()),
            update: (choice == "agent").then_some(update),
            ics: None,
        };
        self.sending = true;
        self.update_kept = false;
        cx.call_in::<EventRespond>(window, input, move |this, answer, window, cx| {
            this.sending = false;
            match answer {
                Ok(answer) => {
                    this.answer = Some(answer.response);
                    this.update_kept = choice == "agent";
                    this.read_again(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    pub(crate) fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        if !self.shown.it.recurring {
            return ows_ui::parts::confirm(
                cx.text("calendar.deleteEvent"),
                crate::model::title_of(&self.shown.it, cx),
                cx.text("calendar.delete"),
                true,
                move |window, cx| {
                    this.update(cx, |this, cx| this.remove_scope("all", window, cx));
                },
                window,
                cx,
            );
        }
        let outside = self
            .event
            .ready()
            .and_then(|event| event.external_attendees.as_ref())
            .is_some_and(|outside| !outside.is_empty());
        let choices = if outside {
            vec!["all"]
        } else {
            vec!["this", "following", "all"]
        };
        ask_scope(
            cx.text("calendar.deleteRecurring"),
            choices,
            move |scope, window, cx| {
                this.update(cx, |this, cx| this.remove_scope(scope, window, cx));
            },
            window,
            cx,
        );
    }
    fn remove_scope(&mut self, scope: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let some = scope != "all";
        let input = EventDeleteInput {
            event: self.shown.it.event.clone(),
            scope: some.then(|| scope.into()),
            recurrence_id: some.then(|| self.shown.it.recurrence_id.clone()),
            expected_version: None,
        };
        cx.call_in::<EventDelete>(window, input, |_, answer, window, cx| match answer {
            Ok(_) => cx.emit(Left::Done(cx.text("calendar.deleted"))),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    pub(crate) fn choose_reminder(
        &mut self,
        lead: Lead,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.own_reminder = lead == Lead::Own;
        match lead {
            Lead::Off => self.set_reminder(None, window, cx),
            Lead::Usual(minutes) => self.set_reminder(Some(minutes), window, cx),
            Lead::Own => {
                let minutes = self.reminder.unwrap_or(15).to_string();
                self.minutes
                    .update(cx, |field, cx| field.set_value(minutes, window, cx));
            }
        }
        cx.notify();
    }
    pub(crate) fn save_own_reminder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(minutes @ 0..=10_080) = self.minutes.read(cx).value().trim().parse() {
            self.set_reminder(Some(minutes), window, cx);
        }
    }
    fn set_reminder(&mut self, minutes: Option<i64>, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.reminder;
        self.reminder = minutes;
        let input = ReminderSetInput {
            event: self.shown.it.event.clone(),
            minutes,
        };
        cx.call_in::<ReminderSet>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(answer) => {
                    this.reminder = answer.minutes;
                    toast(cx.text("calendar.saved"), window, cx);
                }
                Err(error) => {
                    this.reminder = before;
                    toast_problem(&error, window, cx);
                }
            },
        );
    }

    fn read_brief(&mut self, cx: &mut Context<Self>) {
        if self.shown.it.hidden == Some(true) || !Workspace::of(cx).has("copilot") {
            return;
        }
        let input = MeetingprepGetInput {
            event: self.shown.it.event.clone(),
            recurrence_id: self.shown.it.recurrence_id.clone(),
            start: self.shown.it.start.clone(),
        };
        cx.call::<MeetingprepGet>(input, |this, answer, _| this.brief = answer.ok());
        cx.call::<MeetingprepSettings>(MeetingprepSettingsInput {}, |this, answer, _| {
            this.prep = answer.ok();
        });
    }
    /// Whether a brief can be offered: for a meeting to come that the person takes part in.
    pub(crate) fn may_prepare(&self) -> bool {
        self.meeting().is_some()
            && self.shown.placed.start > Timestamp::now()
            && self.answer.as_deref() != Some("declined")
            && (self.shown.it.invited == Some(true) || self.own)
    }
    pub(crate) fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(prep) = &self.prep else { return };
        let input = MeetingprepConfigureInput {
            enabled: true,
            expected_version: prep.version,
        };
        cx.call_in::<MeetingprepConfigure>(
            window,
            input,
            |this, answer, window, cx| match answer {
                Ok(_) => this.read_brief(cx),
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }

    fn read_clash(&mut self, cx: &mut Context<Self>) {
        let input = ConflictGetInput {
            event: self.shown.it.event.clone(),
            recurrence_id: self.shown.it.recurrence_id.clone(),
        };
        cx.call::<ConflictGet>(input, |this, answer, _| {
            let clash = answer.ok();
            this.clash = clash.filter(|one| one.pending == Some(true) || one.revision.is_some());
        });
    }
    /// Chooses between two times of an occurrence that was changed here and at Google.
    pub(crate) fn keep_time(
        &mut self,
        keep: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(clash) = &self.clash else { return };
        let (Some(account), Some(revision)) = (clash.account_id.clone(), clash.revision.clone())
        else {
            return;
        };
        let input = ConflictResolveInput {
            account_id: account.clone(),
            event: self.shown.it.event.clone(),
            keep: keep.into(),
            recurrence_id: self.shown.it.recurrence_id.clone(),
            revision,
        };
        cx.work_in(
            window,
            move |api| {
                let answer = api.call::<ConflictResolve>(&input);
                let stale = answer
                    .as_ref()
                    .is_err_and(|error| error.code() == "conflict");
                if stale {
                    let _ = api.call::<GoogleSync>(&GoogleSyncInput {
                        account_id: account,
                        ..Default::default()
                    });
                }
                (answer, stale)
            },
            |this, (answer, stale), window, cx| match answer {
                Ok(_) => cx.emit(Left::Done(cx.text("calendar.coex.timeSaved"))),
                Err(_) if stale => {
                    this.clash_note = Some(cx.text("calendar.coex.reviewTimes"));
                    this.read_clash(cx);
                }
                Err(error) => {
                    toast_problem(&error, window, cx);
                    this.read_clash(cx);
                }
            },
        );
    }

    pub(crate) fn join(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Ok(code)) = &self.code {
            let route = Route::of(["meet", code.as_str()]);
            window.defer(cx, move |window, cx| open(route, window, cx));
        }
    }
    pub(crate) fn copy_link(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Ok(code)) = &self.code {
            let address = Workspace::of(cx).api.address();
            let link = format!("{address}/{}", Route::of(["meet", code.as_str()]));
            cx.write_to_clipboard(ClipboardItem::new_string(link));
            toast(cx.text("calendar.schedule.copied"), window, cx);
        }
    }

    /// What a guest may change of an event of someone else: its words, where the host lets guests do that, and more
    /// guests.
    pub(crate) fn ask_guest_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(event) = self.event.ready().cloned() else {
            return;
        };
        let Some(allowed) = event.guest_permissions.clone() else {
            return;
        };
        let input = |value: Option<&String>, window: &mut Window, cx: &mut Context<Self>| {
            let value = value.cloned().unwrap_or_default();
            cx.new(|cx| InputState::new(window, cx).default_value(value))
        };
        let title = input(Some(&event.title), window, cx);
        let place = input(event.location.as_ref(), window, cx);
        let words = event.description.clone().unwrap_or_default();
        let words = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .default_value(words)
        });
        let hint = cx.text("calendar.addGuests");
        let there: Vec<_> = event.attendees.iter().map(|one| one.id.clone()).collect();
        let people = cx.new(|cx| People::new(hint, window, cx).without(there));
        let shown = (title.clone(), place.clone(), words.clone(), people.clone());
        let name = if allowed.modify {
            "calendar.editEvent"
        } else {
            "calendar.guestInvite"
        };
        let repeats = event.recurrence.is_some();
        let this = cx.entity();
        Ask::new(cx.text(name), cx.text("calendar.save"))
            .width(480.)
            .open(
                move |_, cx| {
                    let (title, place, words, people) = &shown;
                    column()
                        .gap(px(12.))
                        .children(
                            repeats
                                .then(|| ows_ui::parts::quiet(cx.text("calendar.scope.all"), cx)),
                        )
                        .when(allowed.modify, |body| {
                            body.child(field(
                                cx.text("calendar.addTitle"),
                                gpui::div()
                                    .relative()
                                    .child(Input::new(title))
                                    .named("guest-title"),
                                cx,
                            ))
                            .child(field(
                                cx.text("calendar.addLocation"),
                                gpui::div()
                                    .relative()
                                    .child(Input::new(place))
                                    .named("guest-place"),
                                cx,
                            ))
                            .child(field(
                                cx.text("calendar.addDescription"),
                                gpui::div()
                                    .relative()
                                    .child(Textarea::new(words))
                                    .named("guest-words"),
                                cx,
                            ))
                        })
                        .when(allowed.invite, |body| {
                            body.child(
                                gpui::div()
                                    .relative()
                                    .child(people.clone())
                                    .named("guest-people"),
                            )
                        })
                        .into_any_element()
                },
                move |window, cx| {
                    let changed = |now: String, before: &str| (now != before).then_some(now);
                    let title = title.read(cx).value().trim().to_owned();
                    let place = place.read(cx).value().trim().to_owned();
                    let words = words.read(cx).value().trim().to_owned();
                    let added = people.read(cx).ids();
                    let input = EventUpdateInput {
                        event: event.id.clone(),
                        expected_version: event.version,
                        title: changed(title, &event.title),
                        location: changed(place, event.location.as_deref().unwrap_or("")),
                        description: changed(words, event.description.as_deref().unwrap_or("")),
                        attendees: Some(added).filter(|added| !added.is_empty()),
                        ..Default::default()
                    };
                    this.update(cx, |_, cx| {
                        cx.call_in::<EventUpdate>(window, input, |_, answer, window, cx| {
                            match answer {
                                Ok(_) => cx.emit(Left::Done(cx.text("calendar.saved"))),
                                Err(error) => toast_problem(&error, window, cx),
                            }
                        });
                    });
                    true
                },
                window,
                cx,
            );
    }

    /// Where the same event would stand again.
    pub(crate) fn slot(&self, cx: &gpui::App) -> Slot {
        match self.shown.placed.dates {
            Some((first, last)) => Slot::days(first, last),
            None => {
                let zone = &cx.clock().zone;
                let start = zone.to_datetime(self.shown.placed.start);
                let end = zone.to_datetime(self.shown.placed.end);
                Slot {
                    first: start.date(),
                    last: end.date(),
                    start: start.time(),
                    end: end.time(),
                    all_day: false,
                }
            }
        }
    }
}

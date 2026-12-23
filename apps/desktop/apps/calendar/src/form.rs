//! An event or a to-do as it is written: one form, small beside its place among the days, and in full over them. What
//! is typed in the small one goes on in the full one.

use crate::{
    lanes::{Lanes, SlotChosen},
    marks,
    model::{iso, own_dates},
    slot::Slot,
    times::{Times, TimesChanged},
    words::Words,
};
use gpui::{
    AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, ScrollHandle, SharedString,
    Subscription, Window,
};
use gpui_component::{
    color_picker::{ColorPickerEvent, ColorPickerState},
    input::{InputEvent, InputState},
};
use jiff::{civil::DateTime, tz::TimeZone};
use ows_api::{
    calendar::{
        ExternalAccountList, ExternalAccountListInput, ResourceList, ResourceListInput,
        calendar_list::Calendar as Shared,
        event_create::{DescriptionLine as Line, GuestPermissions},
        event_get::Event,
        event_list::Occurrence,
        external_account_list::Account,
        resource_list::Resource,
    },
    rtc::{ServiceGet, ServiceGetInput},
    todos::{ListList, ListListInput, list_list::List},
};
use ows_ui::{
    Calls, Words as _, Workspace,
    pick::{Chosen, People, Someone},
};

/// How long a meeting is that is made with a click, and how long one may last where the server names no limit.
pub const USUAL_MEETING: i32 = 30;
const LONGEST_MEETING: i32 = 1440;
pub const MEETING: &str = "meet.meeting";
pub const FILE: &str = "drive.file";
/// Before the address of a guest who is on Google's side of a calendar.
pub const GOOGLE_GUEST: &str = "google-guest:";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Event,
    Task,
    OutOfOffice,
    FocusTime,
}
impl Kind {
    /// As the server names it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Event | Self::Task => "default",
            Self::OutOfOffice => "outOfOffice",
            Self::FocusTime => "focusTime",
        }
    }
    fn of(name: Option<&str>) -> Self {
        match name {
            Some("outOfOffice") => Self::OutOfOffice,
            Some("focusTime") => Self::FocusTime,
            _ => Self::Event,
        }
    }
    /// Whether it keeps others from meeting with the person.
    pub fn guards(self) -> bool {
        matches!(self, Self::OutOfOffice | Self::FocusTime)
    }
}

/// What the form tells the calendar.
pub enum Said {
    Saved(SharedString),
    Closed,
    /// It wants all the room.
    InFull,
    /// Its time or its title changed.
    Changed,
    /// Another day is looked at for a free time.
    WorkLocation,
    Schedule,
}

/// Whether there is a video meeting.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Meet {
    /// Nobody chose: one is added where the calendar does so for guests.
    #[default]
    Unsaid,
    None,
    Wanted,
    Attached(String),
}

/// What the workspace offers for an event.
#[derive(Clone, Debug, Default)]
pub struct Services {
    pub meet: bool,
    pub drive: bool,
    pub documents: bool,
    pub suggest: bool,
}
impl Services {
    pub fn of(cx: &gpui::App) -> Self {
        let workspace = Workspace::of(cx);
        let role = workspace.me.workspace.as_ref().map(|one| one.role.as_str());
        let drive = workspace.has("drive");
        Self {
            meet: workspace.has("meet") && role != Some("guest"),
            drive,
            documents: drive && workspace.has("office"),
            suggest: workspace.has("models"),
        }
    }
}

/// What a form begins with.
pub struct Start {
    pub kind: Kind,
    pub slot: Slot,
    pub zone: String,
    pub title: String,
    pub calendar: Option<String>,
    pub location: String,
    pub description: (Vec<Line>, String),
    pub rule: Option<String>,
    pub guests: Vec<Someone>,
    pub meet: Meet,
    pub full: bool,
    /// The event that is changed: it does not stand in its own way.
    pub event: Option<String>,
}
impl Start {
    pub fn at(slot: Slot, zone: String) -> Self {
        Self {
            kind: Kind::Event,
            slot,
            zone,
            title: String::new(),
            calendar: None,
            location: String::new(),
            description: Default::default(),
            rule: None,
            guests: vec![],
            meet: Meet::Unsaid,
            full: false,
            event: None,
        }
    }
}

/// Everything a change of an event is measured by.
#[derive(Clone, Debug, PartialEq)]
pub struct Content {
    pub title: String,
    pub location: String,
    pub words: String,
    pub calendar: String,
    pub kind: Kind,
    pub decline: bool,
    pub decline_note: String,
    pub color: Option<String>,
    pub busy: bool,
    pub visibility: String,
    pub reminder: Option<i64>,
    pub guests: Vec<String>,
    pub outside: Vec<String>,
    pub permissions: (bool, bool, bool),
    pub meet: bool,
    pub files: Vec<String>,
    pub rooms: Vec<String>,
    pub rule: Option<String>,
    pub slot: Slot,
    pub zone: String,
}

/// What was asked of the clocks, where they skip or repeat the start.
#[derive(Clone, Debug)]
pub struct Clocks {
    pub skipped: bool,
    pub options: Vec<String>,
    pub chosen: String,
}

pub struct Form {
    pub(crate) kind: Kind,
    pub(crate) full: bool,
    /// What is changed, and which of its occurrences was opened.
    pub(crate) event: Option<(Event, Option<Occurrence>)>,
    pub(crate) before: Option<Content>,
    pub(crate) title: Entity<InputState>,
    pub(crate) times: Entity<Times>,
    pub(crate) times_open: bool,
    pub(crate) guests: Entity<People>,
    pub(crate) location: Entity<InputState>,
    pub(crate) words: Entity<Words>,
    pub(crate) calendars: Vec<Shared>,
    pub(crate) calendar: String,
    pub(crate) colors: Entity<ColorPickerState>,
    pub(crate) color: Option<String>,
    pub(crate) busy: Option<bool>,
    pub(crate) visibility: String,
    pub(crate) reminder: Option<i64>,
    /// The minutes of the reminder are written, not chosen.
    pub(crate) own_reminder: bool,
    pub(crate) minutes: Entity<InputState>,
    pub(crate) settings_open: bool,
    pub(crate) decline: bool,
    pub(crate) decline_note: Entity<InputState>,
    pub(crate) permissions: GuestPermissions,
    pub(crate) meet: Meet,
    /// The meeting that was made for it when saving failed after that.
    pub(crate) made: Option<String>,
    pub(crate) longest: i32,
    /// Files by their id, with the name where it is known.
    pub(crate) files: Vec<(String, Option<String>)>,
    pub(crate) rooms: Vec<Resource>,
    pub(crate) booked: Vec<String>,
    pub(crate) lanes: Entity<Lanes>,
    pub(crate) finding: bool,
    pub(crate) lists: Vec<List>,
    pub(crate) list: String,
    pub(crate) clocks: Option<Clocks>,
    pub(crate) accounts: Vec<Account>,
    pub(crate) write_outside: bool,
    pub(crate) helper: Entity<crate::helper::Helper>,
    pub(crate) helping: bool,
    pub(crate) services: Services,
    pub(crate) saving: bool,
    pub(crate) problem: Option<SharedString>,
    asked_rooms: String,
    pub(crate) scroll: ScrollHandle,
    pub(crate) focus: FocusHandle,
    _heard: Vec<Subscription>,
}
impl EventEmitter<Said> for Form {}

/// Whom an attendee is, as a field of people shows them.
pub fn someone(id: &str, name: Option<&str>, picture: Option<String>) -> Someone {
    let address = id.strip_prefix(GOOGLE_GUEST).unwrap_or(id);
    let kind = if id.starts_with("group:") {
        "group"
    } else if id.starts_with(GOOGLE_GUEST) || id.contains('@') {
        "address"
    } else {
        "person"
    };
    Someone {
        kind: kind.into(),
        id: address.into(),
        name: name.unwrap_or(address).into(),
        email: (kind == "address").then(|| address.into()),
        picture,
        ..Default::default()
    }
}

impl Form {
    pub fn new(
        start: Start,
        calendars: &[Shared],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = Services::of(cx);
        let writable: Vec<_> = calendars
            .iter()
            .filter(|one| crate::model::may_write(one))
            .cloned()
            .collect();
        let calendar = start
            .calendar
            .filter(|id| writable.iter().any(|one| one.id == *id))
            .or_else(|| {
                writable
                    .iter()
                    .find(|one| one.primary)
                    .map(|one| one.id.clone())
            })
            .or_else(|| writable.first().map(|one| one.id.clone()))
            .unwrap_or_default();
        let own = writable.iter().find(|one| one.id == calendar);
        let reminder = own.and_then(|one| one.default_reminder_minutes);
        let field = |id: &str, value: &str, window: &mut Window, cx: &mut Context<Self>| {
            let (hint, value) = (cx.text(id), value.to_owned());
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(value)
            })
        };
        let title = field("calendar.addTitle", &start.title, window, cx);
        let location = field("calendar.addLocation", &start.location, window, cx);
        let decline_note = field("calendar.declineNote", "", window, cx);
        let written = reminder.map(|minutes: i64| minutes.to_string());
        let written = written.unwrap_or_default();
        let minutes = field("calendar.reminder.minutes", &written, window, cx);
        let (lines, text) = start.description;
        let words = cx.new(|cx| Words::new(&lines, &text, window, cx));
        let (zone, rule) = (start.zone, start.rule);
        let times = cx.new(|cx| Times::new(start.slot, &zone, rule.as_deref(), window, cx));
        let here = times.read(cx).time_zone(cx);
        let lanes = cx.new(|cx| Lanes::new(start.slot, here, start.event, cx));
        let me = Workspace::of(cx).me.user.id.clone();
        let hint = cx.text("calendar.addGuests");
        let chosen = start.guests;
        let guests = cx.new(|cx| {
            People::new(hint, window, cx)
                .finds(
                    &["person", "group", "agent", "label"],
                    &[
                        "directory",
                        "group",
                        "contact",
                        "other",
                        "external",
                        "label",
                        "agent",
                    ],
                )
                .addresses()
                .without([me])
                .having(chosen)
        });
        let colors = cx.new(|cx| ColorPickerState::new(window, cx));
        let helper = cx.new(|cx| crate::helper::Helper::new(window, cx));
        let heard = vec![
            cx.subscribe(&title, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.emit(Said::Changed);
                }
            }),
            cx.subscribe_in(&minutes, window, |this, field, event, _, cx| {
                if matches!(event, InputEvent::Change)
                    && let Ok(minutes @ 0..=10_080) = field.read(cx).value().trim().parse()
                {
                    this.reminder = Some(minutes);
                }
            }),
            cx.subscribe_in(&times, window, |this, _, _: &TimesChanged, window, cx| {
                this.clocks = None;
                this.follow_times(window, cx);
            }),
            cx.subscribe_in(&guests, window, |this, _, _: &Chosen, window, cx| {
                this.settle_guests(window, cx);
                this.follow_times(window, cx);
            }),
            cx.subscribe_in(
                &lanes,
                window,
                |this, _, chosen: &SlotChosen, window, cx| {
                    this.times
                        .update(cx, |times, cx| times.choose(chosen.0, window, cx));
                },
            ),
            cx.subscribe_in(&colors, window, |this, _, event, _, cx| {
                let ColorPickerEvent::Change(color) = event;
                this.color = color.map(crate::model::hex);
                cx.notify();
            }),
            cx.subscribe_in(&helper, window, Self::take_help),
        ];
        let mut this = Self {
            kind: start.kind,
            full: start.full,
            event: None,
            before: None,
            title,
            times,
            times_open: start.full,
            guests,
            location,
            words,
            calendars: writable,
            calendar,
            colors,
            color: None,
            busy: None,
            visibility: "default".into(),
            reminder,
            own_reminder: false,
            minutes,
            settings_open: false,
            decline: true,
            decline_note,
            permissions: GuestPermissions {
                modify: false,
                invite: start.full,
                see_list: true,
            },
            meet: start.meet,
            made: None,
            longest: LONGEST_MEETING,
            files: vec![],
            rooms: vec![],
            booked: vec![],
            lanes,
            finding: false,
            lists: vec![],
            list: String::new(),
            clocks: None,
            accounts: vec![],
            write_outside: false,
            helper,
            helping: false,
            services,
            saving: false,
            problem: None,
            asked_rooms: String::new(),
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            _heard: heard,
        };
        this.read(cx);
        this.settle_guests(window, cx);
        this.follow_times(window, cx);
        this.title.update(cx, |title, cx| title.focus(window, cx));
        this
    }

    /// The form of an event that is there, on its own zone's clock. An occurrence is shown at its own time.
    pub fn of(
        event: Event,
        occurrence: Option<Occurrence>,
        calendars: &[Shared],
        with_meeting: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let time = occurrence.as_ref().map_or(&event.time, |one| &one.time);
        let here = crate::Calendar::zone_name(cx);
        let zone = time.time_zone.clone().unwrap_or(here);
        let there = TimeZone::get(&zone).unwrap_or(TimeZone::UTC);
        let local = |text: &str| -> Option<DateTime> {
            match text.parse::<jiff::Timestamp>() {
                Ok(at) => Some(there.to_datetime(at)),
                Err(_) => text.parse().ok(),
            }
        };
        let slot = match own_dates(time) {
            Some((first, last)) => Slot::days(first, last),
            None => {
                let start = local(&time.start).unwrap_or_default();
                let end = local(&time.end).unwrap_or(start);
                Slot {
                    first: start.date(),
                    last: end.date(),
                    start: start.time(),
                    end: end.time(),
                    all_day: false,
                }
            }
        };
        let meeting = event.attachments.iter().find(|one| one.r#type == MEETING);
        let meet = match meeting {
            Some(meeting) => Meet::Attached(meeting.id.clone()),
            None if with_meeting => Meet::Wanted,
            None => Meet::None,
        };
        // An occurrence's guests are the event's, and those invited to that occurrence alone.
        let alone = occurrence.as_ref().and_then(|one| {
            let known = event.occurrences.as_ref()?;
            known
                .iter()
                .find(|other| other.recurrence_id == one.recurrence_id)
        });
        let excluded = alone
            .and_then(|one| one.excluded.clone())
            .unwrap_or_default();
        let invited = event
            .attendees
            .iter()
            .filter(|one| !excluded.contains(&one.id))
            .chain(alone.iter().flat_map(|one| &one.attendees));
        let mut guests: Vec<_> = invited
            .map(|one| someone(&one.id, one.name.as_deref(), one.picture.clone()))
            .collect();
        let outside = event.external_attendees.iter().flatten();
        guests.extend(outside.map(|address| someone(address, None, None)));
        let lines = event.description_lines.iter().flatten();
        let start = Start {
            kind: Kind::of(event.event_kind.as_deref()),
            title: event.title.clone(),
            calendar: Some(event.calendar.clone()),
            location: event.location.clone().unwrap_or_default(),
            description: (
                lines.map(marks::alike).collect(),
                event.description.clone().unwrap_or_default(),
            ),
            rule: event.recurrence.clone(),
            guests,
            meet,
            full: true,
            event: Some(event.id.clone()),
            ..Start::at(slot, zone)
        };
        let mut this = Self::new(start, calendars, window, cx);
        let note = event.decline_message.clone().unwrap_or_default();
        this.decline_note
            .update(cx, |field, cx| field.set_value(note, window, cx));
        this.take_after(&event, window, cx);
        this.decline = event.auto_decline.unwrap_or(true);
        let rooms = event.resources.iter().flatten();
        this.booked = rooms.map(|one| one.id.clone()).collect();
        this.settings_open = true;
        this.event = Some((event, occurrence));
        let mut before = this.content(cx);
        before.meet = matches!(this.meet, Meet::Attached(_));
        this.before = Some(before);
        this.asked_rooms.clear();
        this.settle_guests(window, cx);
        this.follow_times(window, cx);
        this
    }

    /// What an event is besides its words, its time and who comes. A copy has it too: what was private stays so.
    pub(crate) fn take_after(
        &mut self,
        event: &Event,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.color = event.color.clone();
        self.busy = Some(event.busy);
        self.visibility = event.visibility.clone();
        self.reminder = event.reminder_minutes;
        if let Some(minutes) = self.reminder {
            self.minutes.update(cx, |field, cx| {
                field.set_value(minutes.to_string(), window, cx);
            });
        }
        if let Some(own) = &event.guest_permissions {
            self.permissions = marks::alike(own);
        } else {
            self.permissions.invite = false;
        }
        let files = event.attachments.iter().filter(|one| one.r#type == FILE);
        self.files = files.map(|one| (one.id.clone(), None)).collect();
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let (todos, rtc) = (workspace.has("todos"), workspace.has("rtc"));
        if todos {
            cx.call::<ListList>(ListListInput {}, |this, answer, _| {
                let lists = answer.unwrap_or_default();
                this.lists = lists
                    .into_iter()
                    .filter(|one| one.access != "read")
                    .collect();
                let usual = this
                    .lists
                    .iter()
                    .find(|one| one.primary)
                    .or(this.lists.first());
                this.list = usual.map(|one| one.id.clone()).unwrap_or_default();
            });
        }
        if self.services.meet && rtc {
            cx.call::<ServiceGet>(ServiceGetInput {}, |this, answer, _| {
                let longest = answer
                    .ok()
                    .and_then(|one| one.defaults.max_duration_minutes);
                this.longest = longest.map_or(LONGEST_MEETING, |longest| longest as i32);
            });
        }
        cx.call::<ExternalAccountList>(ExternalAccountListInput {}, |this, answer, _| {
            let accounts = answer.map(|one| one.accounts).unwrap_or_default();
            this.accounts = accounts.into_iter().filter(|one| one.can_write).collect();
        });
    }

    /// What goes by the time and the guests: who is free, which rooms are, and the place among the days.
    pub(crate) fn follow_times(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let times = self.times.read(cx);
        let (slot, zone) = (times.slot(), times.time_zone(cx));
        let guests = self.people(cx);
        if !guests.is_empty() || self.finding {
            self.lanes
                .update(cx, |lanes, cx| lanes.follow(slot, zone.clone(), guests, cx));
        }
        self.read_rooms(slot, &zone, cx);
        cx.emit(Said::Changed);
        cx.notify();
    }
    fn read_rooms(&mut self, slot: Slot, zone: &TimeZone, cx: &mut Context<Self>) {
        let range = slot.instants(zone).filter(|_| !slot.all_day);
        let input = ResourceListInput {
            from: range.map(|range| iso(range.0)),
            to: range.map(|range| iso(range.1)),
            exclude_event_id: self.event.as_ref().map(|(event, _)| event.id.clone()),
            ..Default::default()
        };
        let asked = format!("{:?}", (&input.from, &input.to));
        if self.asked_rooms == asked {
            return;
        }
        self.asked_rooms = asked.clone();
        cx.call::<ResourceList>(input, move |this, answer, _| {
            if let Ok(answer) = answer
                && this.asked_rooms == asked
            {
                this.rooms = answer.resources;
            }
        });
    }

    pub(crate) fn is_busy(&self, cx: &gpui::App) -> bool {
        self.busy
            .unwrap_or(!self.times.read(cx).slot().all_day || self.kind.guards())
    }
    pub(crate) fn own_calendar(&self) -> Option<&Shared> {
        self.calendars.iter().find(|one| one.id == self.calendar)
    }
    /// Whether a video meeting comes with it.
    pub(crate) fn has_meeting(&self, cx: &gpui::App) -> bool {
        match &self.meet {
            Meet::None => false,
            Meet::Wanted | Meet::Attached(_) => true,
            Meet::Unsaid => {
                let usual = self
                    .calendars
                    .iter()
                    .any(|one| one.default_conferencing == Some(true));
                usual
                    && self.kind == Kind::Event
                    && self.services.meet
                    && !self.guests.read(cx).chosen().is_empty()
                    && self.fits_meeting(cx)
            }
        }
    }
    /// A meeting has a time of the day and lasts no longer than the server lets a call.
    fn fits_meeting(&self, cx: &gpui::App) -> bool {
        let slot = self.times.read(cx).slot();
        let range = slot.range().filter(|_| !slot.all_day);
        range.is_some_and(|(start, end)| end - start <= self.longest)
    }
    pub(crate) fn over_limit(&self, cx: &gpui::App) -> bool {
        self.kind != Kind::Task && self.has_meeting(cx) && !self.fits_meeting(cx)
    }

    pub(crate) fn content(&self, cx: &gpui::App) -> Content {
        let times = self.times.read(cx);
        let (guests, outside) = self.invited(cx);
        let text = |field: &Entity<InputState>| field.read(cx).value().trim().to_owned();
        let permissions = &self.permissions;
        Content {
            title: text(&self.title),
            location: text(&self.location),
            words: marks::write(&self.words.read(cx).lines(cx)),
            calendar: self.calendar.clone(),
            kind: self.kind,
            decline: self.decline,
            decline_note: text(&self.decline_note),
            color: self.color.clone(),
            busy: self.is_busy(cx),
            visibility: self.visibility.clone(),
            reminder: self.reminder,
            guests,
            outside,
            permissions: (permissions.modify, permissions.invite, permissions.see_list),
            meet: self.has_meeting(cx),
            files: self.files.iter().map(|(id, _)| id.clone()).collect(),
            rooms: self.booked.clone(),
            rule: times.rule(),
            slot: times.slot(),
            zone: times.zone().to_owned(),
        }
    }
    /// Whether anything was written that closing would lose.
    pub(crate) fn is_dirty(&self, cx: &gpui::App) -> bool {
        match &self.before {
            Some(before) => *before != self.content(cx),
            None => {
                !self.title.read(cx).value().trim().is_empty()
                    || self.words.read(cx).changed(cx)
                    || !self.guests.read(cx).chosen().is_empty()
            }
        }
    }

    pub(crate) fn turn_kind(&mut self, kind: Kind, cx: &mut Context<Self>) {
        self.kind = kind;
        self.problem = None;
        self.times.update(cx, |times, cx| {
            times.repeats = kind != Kind::Task;
            cx.notify();
        });
        cx.emit(Said::Changed);
        cx.notify();
    }
    pub(crate) fn add_meeting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.meet = Meet::Wanted;
        if !self.fits_meeting(cx) {
            self.shorten(window, cx);
        }
        cx.notify();
    }
    /// Gives it the usual length of a meeting.
    pub(crate) fn shorten(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let slot = self.times.read(cx).slot();
        let start = i32::from(slot.start.hour()) * 60 + i32::from(slot.start.minute());
        let slot = Slot::of(slot.first, (start, start + USUAL_MEETING.min(self.longest)));
        self.times
            .update(cx, |times, cx| times.choose(slot, window, cx));
    }
    pub(crate) fn find_time(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.finding = on;
        self.follow_times(window, cx);
    }
    /// Takes more room, and what was typed along.
    pub(crate) fn go_full(&mut self, cx: &mut Context<Self>) {
        self.full = true;
        self.times_open = true;
        self.settings_open = true;
        cx.emit(Said::InFull);
        cx.notify();
    }
}

impl Focusable for Form {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

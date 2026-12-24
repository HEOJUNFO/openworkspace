//! The page of the app: where it can go on the left, and where it is on the right.

mod at_call;
pub mod files;
pub mod meetings;
pub mod names;
pub mod parts;
mod settings;
mod side;

use crate::{
    after::{held::Held, reader::Reader, source::Source},
    call::{self, At, CallView, Desk, Ending},
    home::{Home, calls::Calls as CallsPlace, code::code_of, notes::Notes},
};
use gpui::{
    AnyView, App, AppContext, Context, Entity, EntityId, EventEmitter, IntoElement, Render,
    Subscription, Window, div, prelude::*,
};
use meetings::Meetings;
use names::Names;
use ows_ui::{
    Entry, Page, Route, page,
    parts::{column, row},
};
use settings::Settings;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../../texts/en.json"),
        include_str!("../../texts/zh-CN.json"),
    );
    ows_ui::workspace::over(call::ringing);
    Entry {
        id: "meet",
        name: "meet.home.product",
        icon: "videocam",
        module: "meet",
        routes: &["meet"],
        pinned: true,
        admins: false,
        page: page!(Meet),
    }
}

/// Somewhere a part of the app leads to.
#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    /// A meeting, with its details beside the others.
    Meeting(String),
    /// What one call left behind.
    Held(Session),
    /// A recording, or the place in it that something names.
    Source(Source),
    /// Where the person was before.
    Back,
}

/// One time a meeting was held, or a call without a meeting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    pub call: String,
    pub meeting: Option<String>,
    pub started: i64,
    pub ended: Option<i64>,
    /// How the person has just come out of it.
    pub left: Option<Ending>,
}

/// The places on the left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Meetings,
    All,
    Calls,
    Notes,
    Settings,
}

/// What stands over the places until the person goes back.
#[derive(Clone)]
enum Over {
    Held(Entity<Held>),
    Source(Box<Source>, Entity<Reader>),
}

pub struct Meet {
    names: Entity<Names>,
    meetings: Entity<Meetings>,
    place: Place,
    home: Entity<Home>,
    calls: Entity<CallsPlace>,
    notes: Entity<Notes>,
    settings: Option<Entity<Settings>>,
    over: Vec<(Over, Subscription)>,
    desk: Entity<Desk>,
    /// The call there is, unless a window of its own shows it.
    call: Option<(EntityId, Entity<CallView>)>,
    /// Whether the app is at the call, and not at another of its places while that goes on.
    at_call: bool,
    /// Whether the person is in this app.
    here: bool,
    /// Whether the end of the call was told.
    told: bool,
    _subscriptions: Vec<Subscription>,
}

impl Meet {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let names = cx.new(|_| Names::default());
        let meetings = cx.new(Meetings::new);
        let home = cx.new(|cx| Home::new(meetings.clone(), names.clone(), window, cx));
        let calls = cx.new(|cx| CallsPlace::new(names.clone(), window, cx));
        let notes = cx.new(Notes::new);
        let desk = Desk::of(cx);
        let subscriptions = vec![
            cx.observe_in(&desk, window, Self::follow),
            cx.observe(&meetings, |_, _, cx| cx.notify()),
            Self::hear(&home, window, cx),
            Self::hear(&calls, window, cx),
        ];
        let mut this = Self {
            names,
            meetings,
            place: Place::Meetings,
            home,
            calls,
            notes,
            settings: None,
            over: vec![],
            desk: desk.clone(),
            call: None,
            at_call: false,
            here: false,
            told: false,
            _subscriptions: subscriptions,
        };
        this.follow(desk, window, cx);
        this
    }

    /// Goes where a part of the app leads.
    fn hear<V: EventEmitter<Go>>(
        part: &Entity<V>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe_in(part, window, |this, _, go: &Go, window, cx| {
            this.lead(go.clone(), window, cx);
        })
    }

    fn lead(&mut self, go: Go, window: &mut Window, cx: &mut Context<Self>) {
        match go {
            Go::Meeting(id) => {
                self.over.clear();
                self.place = Place::Meetings;
                self.home.update(cx, |home, cx| home.show(&id, window, cx));
            }
            Go::Held(session) => {
                let names = self.names.clone();
                let held = cx.new(|cx| Held::new(session, &self.meetings, names, window, cx));
                let heard = Self::hear(&held, window, cx);
                self.over.push((Over::Held(held), heard));
            }
            Go::Source(source) => {
                let same = |(over, _): &(Over, Subscription)| matches!(over, Over::Source(known, _) if **known == source);
                if self.over.last().is_some_and(same) {
                    return;
                }
                let (names, asked) = (self.names.clone(), source.clone());
                let reader = cx.new(|cx| Reader::new(asked, names, window, cx));
                let heard = Self::hear(&reader, window, cx);
                self.over
                    .push((Over::Source(Box::new(source), reader), heard));
            }
            Go::Back => {
                self.over.pop();
            }
        }
        self.focus(window, cx);
        cx.notify();
    }

    fn turn(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        self.over.clear();
        self.place = place;
        match place {
            Place::Meetings | Place::All => self
                .home
                .update(cx, |home, cx| home.list_all(place == Place::All, cx)),
            Place::Settings if self.settings.is_none() => {
                self.settings = Some(cx.new(|cx| Settings::new(window, cx)));
            }
            _ => {}
        }
        self.focus(window, cx);
        cx.notify();
    }

    /// The keys go to what is shown.
    fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.over.last() {
            Some((Over::Held(held), _)) => held.update(cx, |held, cx| held.focus(window, cx)),
            Some((Over::Source(_, reader), _)) => {
                reader.update(cx, |reader, cx| reader.focus(window, cx));
            }
            None => self.home.update(cx, |home, cx| home.focus(window, cx)),
        }
    }

    fn part_view(&self) -> Option<AnyView> {
        if let Some((over, _)) = self.over.last() {
            return Some(match over {
                Over::Held(held) => held.clone().into(),
                Over::Source(_, reader) => reader.clone().into(),
            });
        }
        match self.place {
            Place::Meetings | Place::All => Some(self.home.clone().into()),
            Place::Calls => Some(self.calls.clone().into()),
            Place::Notes => Some(self.notes.clone().into()),
            Place::Settings => self.settings.clone().map(Into::into),
        }
    }
}

impl Page for Meet {
    /// Every address of the page's app: `#/meet`, `#/meet/calls`, `#/meet/call/<id>`, `#/meet/<code>`,
    /// `#/meet/join/<meeting>`, `#/meet/minutes/<summary>/<item>[/<revision>[/<evidence>]]`,
    /// `#/meet/transcript/<id>/<revision>`, `#/meet/transcript-anchor/<call>/<revision>/<segment>`, and
    /// `#/meet/recording/<id>` for a recording opened from its file.
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let first = route.part(1).unwrap_or_default();
        let at = match (first, route.part(2)) {
            // Without calls in the organization a meeting has only its details.
            _ if !Home::calls_on(cx) => None,
            ("call", Some(id)) => Some(At::Call(id.to_owned())),
            // What an agent took home from a meeting names it so.
            ("m", Some(code)) => code_of(code).map(At::Meeting),
            (_, None) => code_of(first).map(At::Meeting),
            _ => None,
        };
        if let Some(at) = at {
            self.look_at_call(true, cx);
            call::go(at, route.get("answer").is_some(), window, cx);
            return cx.notify();
        }
        if first.is_empty() {
            // A call that goes on is still shown.
            return call::put_away(cx);
        }
        self.look_at_call(false, cx);
        match (first, route.part(2)) {
            ("calls", _) => self.turn(Place::Calls, window, cx),
            ("join", Some(id)) => self.lead(Go::Meeting(id.to_owned()), window, cx),
            _ => match Source::of(route) {
                Some(source) => {
                    self.over.clear();
                    self.lead(Go::Source(source), window, cx);
                }
                None => {
                    self.over.clear();
                    self.place = Place::Meetings;
                    let named = first.to_owned();
                    self.home
                        .update(cx, |home, cx| home.follow_code(&named, window, cx));
                }
            },
        }
        cx.notify();
    }

    fn shown(&mut self, shown: bool, _: &mut Window, cx: &mut Context<Self>) {
        self.here = shown;
        self.tell_desk(cx);
    }

    /// The meetings that run now and that the person is asked to.
    fn waiting(&self, cx: &App) -> usize {
        let meetings = self.meetings.read(cx).list().iter();
        meetings
            .filter(|meeting| meeting.call.is_some() && meeting.start.is_some())
            .count()
    }
}

impl Render for Meet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(call) = self.draw_call(cx) {
            return call;
        }
        let part = div().flex_1().min_h_0().children(self.part_view());
        row()
            .items_stretch()
            .size_full()
            .child(self.draw_side(cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .children(self.draw_apart(cx))
                    .child(part),
            )
    }
}

#[cfg(test)]
mod tests {
    /// Every text the code names is there, in both languages.
    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../../texts/en.json"),
            include_str!("../../texts/zh-CN.json"),
            &[
                include_str!("mod.rs"),
                include_str!("at_call.rs"),
                include_str!("files.rs"),
                include_str!("names.rs"),
                include_str!("meetings.rs"),
                include_str!("parts.rs"),
                include_str!("settings.rs"),
                include_str!("side.rs"),
                include_str!("../join.rs"),
                include_str!("../call/mod.rs"),
                include_str!("../call/bar.rs"),
                include_str!("../call/lobby.rs"),
                include_str!("../call/look.rs"),
                include_str!("../call/over.rs"),
                include_str!("../call/panels/mod.rs"),
                include_str!("../call/panels/attached.rs"),
                include_str!("../call/panels/chat.rs"),
                include_str!("../call/panels/files.rs"),
                include_str!("../call/panels/host.rs"),
                include_str!("../call/panels/info.rs"),
                include_str!("../call/panels/people.rs"),
                include_str!("../call/panels/recording.rs"),
                include_str!("../call/room.rs"),
                include_str!("../call/share.rs"),
                include_str!("../call/stage.rs"),
                include_str!("../call/strips.rs"),
                include_str!("../call/view.rs"),
                include_str!("../call/window.rs"),
                include_str!("../home/mod.rs"),
                include_str!("../home/week.rs"),
                include_str!("../home/list.rs"),
                include_str!("../home/new.rs"),
                include_str!("../home/calls.rs"),
                include_str!("../home/notes.rs"),
                include_str!("../meeting/mod.rs"),
                include_str!("../meeting/about.rs"),
                include_str!("../meeting/agents.rs"),
                include_str!("../meeting/controls.rs"),
                include_str!("../meeting/people.rs"),
                include_str!("../meeting/guests.rs"),
                include_str!("../meeting/agenda.rs"),
                include_str!("../meeting/item.rs"),
                include_str!("../meeting/history.rs"),
                include_str!("../after/mod.rs"),
                include_str!("../after/files.rs"),
                include_str!("../after/source.rs"),
                include_str!("../after/held.rs"),
                include_str!("../after/sources.rs"),
                include_str!("../after/attendance.rs"),
                include_str!("../after/reader.rs"),
                include_str!("../after/transcript.rs"),
                include_str!("../after/transcript/screen.rs"),
                include_str!("../after/passages.rs"),
                include_str!("../after/minutes.rs"),
                include_str!("../after/points.rs"),
            ],
            &["meet."],
        );
    }
}

//! A meeting or a call this client is about to enter, is in, or has left: what is known of it, and what the person
//! can do. It draws nothing, so that the app, a window of its own and the strip under other apps show the same call.

mod live;
mod seat;

use self::seat::Seat;
use super::joining::{self, At, Joined, Way};
use futures_channel::mpsc::unbounded;
use futures_util::StreamExt;
use gpui::{Context, SharedString, Subscription, Task};
use ows_api::{
    Capability,
    meet::{MeetingGet, MeetingGetInput, meeting_get::Meeting},
    rtc::{
        CallEnd, CallEndInput, CallGet, CallGetInput, CallGetOutput, CallLeave, CallLeaveInput,
        ParticipantHand, ParticipantHandInput,
        call_get::{Invitee, Participant},
    },
};
use ows_calls::{
    call::{Call, News, Start},
    captions::Captions,
    contract::{Reaction, Source},
    local::{Choice, Control, Own},
    session::{Media, Phase},
    signaling::Place,
};
use ows_client::api::Answer;
use ows_ui::{Calls as _, Loaded, Words};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_millis(250);
/// The roster is read again this often, beside the events, as the page does.
const ROSTER: Duration = Duration::from_secs(3);
const LOBBY: Duration = Duration::from_secs(15);
const CAPTIONS: Duration = Duration::from_millis(1500);
/// How long a reaction rises over the stage.
pub const RISES: Duration = Duration::from_millis(4500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Left,
    Ended,
    Removed,
    Denied,
    NoAccess,
    Failed,
    /// The call a link names is over or not the person's: asking again would answer the same.
    Refused,
}
impl Ending {
    pub fn text(self) -> &'static str {
        match self {
            Self::Left => "meet.ended.left",
            Self::Ended => "meet.ended.ended",
            Self::Removed => "meet.ended.removed",
            Self::Denied => "meet.ended.denied",
            Self::NoAccess => "meet.ended.accessChanged",
            Self::Failed | Self::Refused => "meet.ended.failed",
        }
    }
}

/// Where the person stands with the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Lobby,
    Joining,
    /// Another device of the person speaks for them in it.
    Elsewhere,
    /// Somebody has to let them in.
    Waiting,
    In,
    Over(Ending),
}

struct Voice {
    since: Instant,
    last: Instant,
}

pub struct Room {
    pub at: At,
    pub stand: Stand,
    pub meeting: Loaded<Meeting>,
    pub joined: Option<Joined>,
    pub roster: Option<CallGetOutput>,
    /// Whether the roster names everyone. The stage needs only some of a large meeting.
    pub complete: bool,
    pub media: Media,
    pub own: Own,
    /// This build of the client has nothing that carries sound and pictures.
    pub voiceless: bool,
    pub speaking: BTreeSet<String>,
    pub leading: Option<String>,
    pub captions: Captions,
    pub captions_on: bool,
    pub captions_busy: bool,
    /// Why there are no captions here, once the server said so for good.
    pub captions_why: Option<SharedString>,
    pub reactions: Vec<Rising>,
    pub reactions_on: bool,
    /// What the agents in the call do, by their participants.
    pub agents: HashMap<String, String>,
    pub problem: Option<SharedString>,
    seat: Seat,
    call: Option<Call>,
    whole: bool,
    reading: bool,
    again: bool,
    read_at: Option<Instant>,
    synced_at: Option<Instant>,
    caption_position: i64,
    /// Raised by each reading of the meeting: an answer that was overtaken is dropped.
    turn: usize,
    seen: Vec<String>,
    voices: HashMap<String, Voice>,
    on: Vec<Control>,
    choice: Choice,
    began: Instant,
    _told: Option<Task<()>>,
    _ticks: Task<()>,
    _followed: Subscription,
}

/// A reaction on its way up the stage.
#[derive(Clone)]
pub struct Rising {
    pub reaction: Reaction,
    pub sent: Instant,
    /// Where it rises, counted from the side, so that two at once can both be read.
    pub lane: usize,
}

impl Room {
    /// A meeting begins in its lobby. A call that rang, or that a link names, is entered at once, with every device
    /// off: opening a link turns nothing on.
    pub fn new(at: At, answers: bool, cx: &mut Context<Self>) -> Self {
        let followed = cx.follow(&["rtc.", "meet."], Self::changed);
        let ticks = cx.spawn(async move |room, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                if room
                    .update(cx, |room: &mut Self, cx| room.tick(cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        let mut room = Self {
            at,
            stand: Stand::Lobby,
            meeting: Loaded::Waiting,
            joined: None,
            roster: None,
            complete: false,
            media: Media::default(),
            own: Own::default(),
            voiceless: false,
            speaking: BTreeSet::new(),
            leading: None,
            captions: Captions::default(),
            captions_on: false,
            captions_busy: false,
            captions_why: None,
            reactions: vec![],
            reactions_on: true,
            agents: HashMap::new(),
            problem: None,
            seat: Seat::default(),
            call: None,
            whole: false,
            reading: false,
            again: false,
            read_at: None,
            synced_at: None,
            caption_position: 0,
            turn: 0,
            seen: vec![],
            voices: HashMap::new(),
            on: vec![],
            choice: Choice::default(),
            began: Instant::now(),
            _told: None,
            _ticks: ticks,
            _followed: followed,
        };
        match &room.at {
            At::Meeting(_) => room.read_meeting(cx),
            At::Call(_) => {
                let way = Way {
                    answers,
                    ..Way::default()
                };
                room.enter(way, vec![], Choice::default(), cx);
            }
        }
        room
    }

    // What is known.

    pub fn is_meeting(&self) -> bool {
        matches!(self.at, At::Meeting(_))
    }
    /// Whether leaving the client's view of it would leave something behind: the person is in it, or asked to be.
    pub fn goes_on(&self) -> bool {
        matches!(self.stand, Stand::In | Stand::Waiting)
    }
    pub fn id(&self) -> Option<&str> {
        match (&self.joined, &self.at) {
            (Some(joined), _) => Some(&joined.call.id),
            (None, At::Call(call)) => Some(call),
            (None, At::Meeting(_)) => {
                let call = self.meeting.ready()?.call.as_ref()?;
                call.id.as_deref()
            }
        }
    }
    pub fn title(&self, cx: &gpui::App) -> SharedString {
        let named = |name: &Option<String>| name.clone().filter(|name| !name.trim().is_empty());
        let meeting = self.meeting.ready();
        meeting
            .and_then(|meeting| named(&meeting.title).or_else(|| Some(meeting.code.clone())))
            .or_else(|| named(&self.roster.as_ref()?.call.title))
            .map_or_else(|| cx.text("meet.call.title"), Into::into)
    }
    pub fn you(&self) -> &str {
        self.joined
            .as_ref()
            .map_or("", |joined| &joined.participant)
    }
    pub fn people(&self) -> impl Iterator<Item = &Participant> {
        let all = self.roster.iter().flat_map(|roster| &roster.participants);
        all.filter(|person| person.admission == "admitted")
    }
    pub fn waiting(&self) -> impl Iterator<Item = &Participant> {
        let all = self.roster.iter().flat_map(|roster| &roster.participants);
        all.filter(|person| person.admission == "waiting")
    }
    pub fn yourself(&self) -> Option<&Participant> {
        self.people().find(|person| person.id == self.you())
    }
    pub fn name_of(&self, participant: &str) -> Option<&str> {
        let mut all = self.roster.iter().flat_map(|roster| &roster.participants);
        all.find(|person| person.id == participant)
            .map(|person| person.user.name.as_str())
    }
    /// What the server lets the person do in the call now.
    pub fn may(&self, action: &str) -> bool {
        let actions = self.roster.as_ref().and_then(|it| it.you.actions.as_ref());
        actions.is_some_and(|actions| actions.iter().any(|known| known == action))
    }
    pub fn hosts(&self) -> bool {
        self.may("call.admit")
    }
    /// Whether leaving asks first: whoever may end the call for the others there decides which of the two it is.
    pub fn may_end(&self) -> bool {
        self.may("call.end") && (self.people().count() > 1 || self.waiting().next().is_some())
    }
    /// Whom a call between two still rings.
    pub fn rings(&self) -> Option<&Invitee> {
        let roster = self.roster.as_ref()?;
        if roster.call.mode != "direct" || self.people().count() != 1 {
            return None;
        }
        let me = &self.yourself()?.user.id;
        let mut offered = roster.invitations.iter();
        offered
            .find(|it| it.state == "offered" && it.invited_by == *me)
            .map(|it| &it.invitee)
    }
    /// Whether somebody's microphone is on, or nothing where the call's tracks are not known.
    pub fn talks(&self, participant: &str) -> Option<bool> {
        let known = !matches!(self.media.phase, Phase::Connecting | Phase::Ended);
        (known && self.call.is_some()).then(|| {
            self.media.producers.iter().any(|it| {
                it.participant == participant && it.source == Source::Microphone && !it.paused
            })
        })
    }
    pub fn stopped_by_host(&self) -> bool {
        let mut why = self.media.stopped.values();
        why.any(|why| why == "stopped" || why == "policy")
    }

    /// The state of the media, where it is not simply there.
    pub fn notice(&self) -> Option<&'static str> {
        let joined = self.joined.as_ref()?;
        match joined.media.state.as_str() {
            "not_configured" => return Some("meet.call.mediaUnavailable"),
            "unavailable" => return Some("meet.call.mediaUnreachable"),
            _ if self.voiceless => return Some("meet.call.noEngine"),
            _ => {}
        }
        match self.media.phase {
            Phase::Live => None,
            Phase::Connecting => Some("meet.call.mediaConnecting"),
            Phase::Reconnecting => Some("meet.call.media.reconnecting"),
            Phase::NoDevice => Some("meet.call.media.noDevice"),
            Phase::Unsupported => Some("meet.call.media.unsupported"),
            Phase::Ended if self.seat == Seat::Moved => None,
            Phase::Ended => Some("meet.call.media.ended"),
        }
    }
    /// Why a control cannot be used now. What a host stopped is not among it: turning it on again is the person's to
    /// try, and the server's to allow.
    pub fn why_not(&self, control: Control) -> Option<&'static str> {
        let source = match control {
            Control::Microphone => Source::Microphone,
            Control::Camera => Source::Camera,
            Control::Screen => Source::Screen,
        };
        if let Some(notice) = self.notice() {
            return Some(notice);
        }
        if let Some((elsewhere, _)) = self.elsewhere() {
            return Some(elsewhere);
        }
        (!self.may(source.action())).then_some("meet.call.publishNotAllowed")
    }

    // Coming in.

    pub fn read_meeting(&mut self, cx: &mut Context<Self>) {
        let At::Meeting(code) = &self.at else { return };
        self.turn += 1;
        self.read_at = Some(Instant::now());
        let turn = self.turn;
        let input = MeetingGetInput {
            code: Some(code.clone()),
            lobby: (self.stand == Stand::Lobby).then_some(true),
            ..Default::default()
        };
        cx.call::<MeetingGet>(input, move |room, answer, _| {
            if room.turn == turn {
                room.meeting.take(answer.map(|answer| answer.meeting));
            }
        });
    }

    /// Enters with these devices on. The person turned them on themselves.
    pub fn enter(&mut self, way: Way, on: Vec<Control>, choice: Choice, cx: &mut Context<Self>) {
        if self.stand == Stand::Joining {
            return;
        }
        self.stand = Stand::Joining;
        self.problem = None;
        self.on = on;
        self.choice = choice;
        self.seat = if way.listens {
            Seat::Listens
        } else {
            Seat::Speaks
        };
        let (at, call) = (self.at.clone(), self.id().map(str::to_owned));
        cx.work(
            move |api| {
                let answer = joining::enter(&api, &at, &way);
                let refused = matches!(&answer, Err(error) if error.code() == "conflict");
                let elsewhere = refused
                    && !way.handover
                    && !way.listens
                    && call.is_some_and(|call| joining::is_elsewhere(&api, &call));
                (answer, elsewhere)
            },
            |room, (answer, elsewhere), cx| room.entered(answer, elsewhere, cx),
        );
        cx.notify();
    }

    fn entered(&mut self, answer: Answer<Joined>, elsewhere: bool, cx: &mut Context<Self>) {
        let joined = match answer {
            Ok(joined) => joined,
            Err(_) if elsewhere => return self.stand = Stand::Elsewhere,
            Err(error) => {
                self.problem = Some(cx.problem(&error));
                // The lobby is still there to try again from.
                self.stand = match self.at {
                    At::Meeting(_) => Stand::Lobby,
                    At::Call(_) if error.passes() => Stand::Over(Ending::Failed),
                    At::Call(_) => Stand::Over(Ending::Refused),
                };
                return;
            }
        };
        self.stand = match joined.admission.outcome.as_str() {
            "deny" => Stand::Over(Ending::Denied),
            "wait" => Stand::Waiting,
            _ => Stand::In,
        };
        self.joined = Some(joined);
        if self.stand == Stand::In {
            self.start(cx);
            self.sync_reactions(cx);
        }
        self.read_meeting(cx);
        self.read(cx);
    }

    /// Starts the call's sound and pictures, where the workspace has a service for them and this build a library.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.call = None;
        self.media = Media::default();
        let Some(joined) = &self.joined else { return };
        let (Some(grant), Some(endpoint)) = (joined.grant.clone(), joined.endpoint.clone()) else {
            return;
        };
        if joined.media.state != "ready" {
            return;
        }
        let Some(engine) = super::library(cx) else {
            self.voiceless = true;
            return;
        };
        let api = ows_ui::Workspace::of(cx).api.clone();
        let (tell, mut news) = unbounded();
        let again = (api.clone(), self.at.clone(), endpoint.clone());
        let start = Start {
            api,
            engine,
            place: Place {
                call: joined.call.id.clone(),
                endpoint,
                epoch: joined.call.media_epoch,
            },
            grant,
            servers: joined.ice_servers.clone().unwrap_or_default(),
            meeting: joined.call.mode == "meeting",
            again: Arc::new(move || {
                let (api, at, endpoint) = &again;
                joining::again(api, at, endpoint)
            }),
            on: std::mem::take(&mut self.on),
            choice: self.choice.clone(),
        };
        self.call = Some(Call::start(start, move |said| {
            let _ = tell.unbounded_send(said);
        }));
        self._told = Some(cx.spawn(async move |room, cx| {
            while let Some(said) = news.next().await {
                if room.update(cx, |room, cx| room.told(said, cx)).is_err() {
                    break;
                }
            }
        }));
    }

    fn told(&mut self, said: News, cx: &mut Context<Self>) {
        match said {
            News::Changed => {
                let Some(call) = &self.call else { return };
                let before = self.media.phase;
                self.media = call.media();
                self.own = call.own();
                if self.media.phase == Phase::Live && before != Phase::Live {
                    self.allow();
                    self.read(cx);
                }
                // The server ends the session of a device whose place another one took. The call says whether it did.
                if self.media.phase == Phase::Ended && before != Phase::Ended {
                    self.read(cx);
                }
            }
            News::Call => self.read(cx),
            News::Live(messages) => self.hear(messages),
            News::Relayed | News::Over => {}
        }
        cx.notify();
    }

    // What changes.

    fn changed(&mut self, cx: &mut Context<Self>) {
        match self.stand {
            Stand::Lobby | Stand::Elsewhere => self.read_meeting(cx),
            Stand::In | Stand::Waiting => {
                self.read_meeting(cx);
                self.read(cx);
            }
            Stand::Joining | Stand::Over(_) => {}
        }
    }

    /// The list of people needs everyone, the stage does not.
    pub fn need_everyone(&mut self, whole: bool, cx: &mut Context<Self>) {
        if self.whole != whole {
            self.whole = whole;
            self.read(cx);
        }
    }

    /// Reads who is in the call and what the person may do. One reading at a time: what changes meanwhile asks for
    /// one more.
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let Some(joined) = &self.joined else { return };
        if !self.goes_on() {
            return;
        }
        if self.reading {
            self.again = true;
            return;
        }
        self.reading = true;
        self.read_at = Some(Instant::now());
        let stage = joined.call.mode == "meeting" && !self.whole;
        let input = CallGetInput {
            call: joined.call.id.clone(),
            stage: stage.then_some(true),
        };
        cx.call::<CallGet>(input, move |room, answer, cx| {
            room.reading = false;
            room.took(answer, !stage, cx);
            if std::mem::take(&mut room.again) {
                room.read(cx);
            }
        });
    }

    fn took(&mut self, answer: Answer<CallGetOutput>, complete: bool, cx: &mut Context<Self>) {
        // The person left while the answer was on its way.
        if !self.goes_on() {
            return;
        }
        let roster = match answer {
            Ok(roster) => roster,
            Err(error) => {
                if ["unauthenticated", "forbidden", "not_found"].contains(&error.code()) {
                    self.finish(Ending::NoAccess);
                } else if !error.passes() {
                    self.problem = Some(cx.problem(&error));
                }
                return;
            }
        };
        let own = roster.participants.iter().find(|it| it.id == self.you());
        let admission = own.map_or("", |own| own.admission.as_str());
        if matches!(roster.call.state.as_str(), "ended" | "failed") {
            return self.finish(Ending::Ended);
        }
        match admission {
            "removed" => return self.finish(Ending::Removed),
            "denied" => return self.finish(Ending::Denied),
            "admitted" if self.stand == Stand::Waiting => {
                let (on, choice) = (std::mem::take(&mut self.on), self.choice.clone());
                self.enter(Way::default(), on, choice, cx);
            }
            _ => {}
        }
        self.roster = Some(roster);
        self.complete = complete;
        self.allow();
        self.listen_on(cx);
    }

    /// Tells the call's media what its rules let the person send.
    fn allow(&self) {
        if let (Some(call), Some(_)) = (&self.call, &self.roster) {
            let allowed = Source::ALL.into_iter();
            call.allow(allowed.filter(|it| self.may(it.action())).collect());
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let due = |at: Option<Instant>, every| at.is_none_or(|at| now - at >= every);
        if self.stand == Stand::Lobby {
            if due(self.read_at, LOBBY) {
                self.read_meeting(cx);
            }
            return;
        }
        if !self.goes_on() {
            return;
        }
        let few = self.people().count() <= super::tiles::MOST;
        if due(self.read_at, ROSTER) && (few || self.media.phase != Phase::Live) {
            self.read(cx);
        }
        if self.captions_on && due(self.synced_at, CAPTIONS) {
            self.sync_captions(cx);
        }
        let kept = self.reactions.len();
        self.reactions.retain(|it| now - it.sent < RISES);
        let quieter = self.captions.expire(self.began.elapsed());
        if self.listen(now) || quieter || kept != self.reactions.len() {
            cx.notify();
        }
    }

    fn finish(&mut self, ending: Ending) {
        // Dropping it ends the capture and the connection.
        self.call = None;
        self._told = None;
        self.media = Media::default();
        self.own = Own::default();
        self.captions.clear();
        self.captions_on = false;
        self.reactions.clear();
        self.speaking.clear();
        self.stand = Stand::Over(ending);
    }

    // What the person does.

    pub fn toggle(&self, control: Control) {
        if let Some(call) = &self.call {
            call.toggle(control);
        }
    }
    /// A screen or window by the engine's name of it, or nothing where the system asks the person itself.
    pub fn share(&self, screen: Option<String>) {
        if let Some(call) = &self.call {
            call.share(screen);
        }
    }
    pub fn stop_sharing(&self) {
        if let Some(call) = &self.call {
            call.stop_sharing();
        }
    }
    pub fn choose(&self, control: Control, device: Option<String>) {
        if let Some(call) = &self.call {
            call.choose(control, device);
        }
    }
    pub fn play_on(&self, speaker: Option<String>) {
        if let Some(call) = &self.call {
            call.play_on(speaker);
        }
    }
    /// The person read what went wrong.
    pub fn forgive(&mut self, cx: &mut Context<Self>) {
        self.problem = None;
        if let Some(call) = &self.call {
            call.forgive();
        }
        cx.notify();
    }

    /// Does something in the call, reads it again, and says what went wrong.
    pub fn act<C: Capability>(&mut self, input: C::Input, cx: &mut Context<Self>) {
        self.problem = None;
        cx.call::<C>(input, |room, answer, cx| {
            if let Err(error) = answer {
                room.problem = Some(cx.problem(&error));
            }
            room.read_meeting(cx);
            room.read(cx);
        });
    }

    pub fn hand(&mut self, cx: &mut Context<Self>) {
        let raised = self.yourself().is_some_and(|own| own.hand.is_some());
        let Some(call) = self.id().map(str::to_owned) else {
            return;
        };
        let input = ParticipantHandInput {
            call,
            raised: !raised,
        };
        self.act::<ParticipantHand>(input, cx);
    }

    /// Leaves, or ends the call for everyone. Capture stops at once, whatever the server answers.
    pub fn leave(&mut self, everyone: bool, cx: &mut Context<Self>) {
        let Some(joined) = &self.joined else {
            return self.finish(Ending::Left);
        };
        let call = joined.call.id.clone();
        if everyone {
            cx.call::<CallEnd>(CallEndInput { call }, |room, answer, cx| match answer {
                Ok(_) => room.finish(Ending::Ended),
                Err(error) => room.problem = Some(cx.problem(&error)),
            });
            return;
        }
        let endpoint = joined.endpoint.clone();
        cx.call::<CallLeave>(CallLeaveInput { call, endpoint }, |_, _, _| {});
        self.finish(Ending::Left);
        cx.notify();
    }

    /// Back to where the call was entered from, after it ended for this person.
    pub fn rejoin(&mut self, cx: &mut Context<Self>) {
        self.joined = None;
        self.roster = None;
        self.problem = None;
        self.voices.clear();
        self.leading = None;
        match self.at {
            At::Meeting(_) => {
                self.stand = Stand::Lobby;
                self.read_meeting(cx);
            }
            At::Call(_) => self.enter(Way::default(), vec![], Choice::default(), cx),
        }
        cx.notify();
    }
}

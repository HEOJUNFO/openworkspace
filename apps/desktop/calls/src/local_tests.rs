//! The page's tests of what a device captures (`local.test.ts`), against a session a test plays and devices that are
//! made up.

use super::*;
use crate::{
    session::Local as Sent,
    stand_in::{Moving, StandIn},
};
use std::cell::Cell;

struct Played {
    did: RefCell<Vec<String>>,
    media: RefCell<Media>,
    refuses: RefCell<Option<(&'static str, Refused)>>,
}
impl Played {
    fn act(&self, what: &'static str, source: Source) -> Result<(), Trouble> {
        self.did
            .borrow_mut()
            .push(format!("{what} {}", source.name()));
        match &*self.refuses.borrow() {
            Some((refused, why)) if *refused == what => Err(Trouble::Refused(why.clone())),
            _ => Ok(()),
        }
    }
    fn done(&self) -> Vec<String> {
        std::mem::take(&mut *self.did.borrow_mut())
    }
}
struct Session(Rc<Played>);
impl Session {
    fn sent(&self, source: Source, paused: bool) {
        let sent = Sent {
            producer: source.name().into(),
            paused,
        };
        let mut media = self.0.media.borrow_mut();
        media.local.insert(source, sent);
        media.stopped.remove(&source);
    }
    fn answered(&self, answer: Result<(), Trouble>) -> Soon<Result<(), Trouble>> {
        Box::pin(std::future::ready(answer))
    }
}
impl Publishes for Session {
    fn media(&self) -> Media {
        self.0.media.borrow().clone()
    }
    fn publish(&self, source: Source, _: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        let done = self.0.act("publish", source);
        if done.is_ok() {
            self.sent(source, false);
        }
        self.answered(done)
    }
    fn unpublish(&self, source: Source) -> Soon<Result<(), Trouble>> {
        let done = self.0.act("unpublish", source);
        self.0.media.borrow_mut().local.remove(&source);
        self.answered(done)
    }
    fn pause(&self, source: Source) -> Soon<Result<(), Trouble>> {
        let done = self.0.act("pause", source);
        self.sent(source, true);
        self.answered(done)
    }
    fn resume(&self, source: Source) -> Soon<Result<(), Trouble>> {
        let done = self.0.act("resume", source);
        if done.is_ok() {
            self.sent(source, false);
        }
        self.answered(done)
    }
    fn replace(&self, source: Source, _: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        let done = self.0.act("replace", source);
        self.answered(done)
    }
}

struct Scene {
    turns: Turns,
    engine: Arc<StandIn>,
    call: Rc<Played>,
    local: Local,
    told: Rc<Cell<usize>>,
}
fn scene(phase: Phase, actions: &[&str]) -> Scene {
    let turns = Turns::played();
    let engine = Arc::new(StandIn::default());
    let call = Rc::new(Played {
        did: RefCell::default(),
        media: RefCell::new(Media {
            phase,
            actions: actions.iter().map(|&action| action.into()).collect(),
            ..Media::default()
        }),
        refuses: RefCell::default(),
    });
    let told = Rc::new(Cell::new(0));
    let counts = told.clone();
    let changed = Rc::new(move || counts.set(counts.get() + 1));
    let session = Rc::new(Session(call.clone()));
    Scene {
        local: Local::new(&turns, engine.clone(), session, changed),
        turns,
        engine,
        call,
        told,
    }
}
const ALL: [&str; 3] = [
    "media.publishAudio",
    "media.publishVideo",
    "media.publishScreen",
];
impl Scene {
    fn do_it<F: Future<Output = ()> + 'static>(&self, act: impl FnOnce(Local) -> F) {
        self.local.beside(act(self.local.clone()));
        self.turns.settle();
    }
    fn toggle(&self, control: Control) {
        self.do_it(|local| async move { local.toggle(control).await });
    }
    fn say(&self, change: impl FnOnce(&mut Media)) {
        change(&mut self.call.media.borrow_mut());
        self.local.follow();
        self.turns.settle();
    }
    fn why(&self) -> Option<Why> {
        self.local.own().problem.map(|problem| problem.why)
    }
}

#[test]
fn a_device_is_opened_by_the_persons_own_act_once_the_call_is_there() {
    let scene = scene(Phase::Connecting, &ALL);
    scene.say(|_| {});
    assert!(scene.engine.asked().is_empty());
    let choice = Choice {
        camera: Some("desk-camera".into()),
        ..Choice::default()
    };
    let on = [Control::Microphone, Control::Camera];
    scene.local.join(&on, choice);
    scene.turns.settle();
    assert!(scene.engine.asked().is_empty());
    scene.say(|media| media.phase = Phase::Live);
    assert_eq!(scene.engine.asked(), ["microphone", "camera desk-camera"]);
    assert_eq!(scene.call.done(), ["publish microphone", "publish camera"]);
    let own = scene.local.own();
    assert_eq!((own.microphone, own.camera), (Held::On, Held::On));
    assert!(own.busy.is_empty());
    // It is asked once: media that is set up again opens nothing by itself.
    scene.say(|media| media.phase = Phase::Reconnecting);
    scene.say(|media| media.phase = Phase::Live);
    assert!(scene.engine.asked().is_empty());
}

#[test]
fn what_the_rules_forbid_is_not_even_opened() {
    let first = scene(Phase::Live, &ALL[..1]);
    first
        .local
        .join(&[Control::Microphone, Control::Camera], Choice::default());
    first.turns.settle();
    assert_eq!(first.engine.asked(), ["microphone"]);
    // The rules as they are now count more than those the session opened with.
    let second = scene(Phase::Live, &ALL[1..2]);
    second.local.allow(vec![Source::Microphone]);
    second
        .local
        .join(&[Control::Microphone, Control::Camera], Choice::default());
    second.turns.settle();
    assert_eq!(second.engine.asked(), ["microphone"]);
}

#[test]
fn a_muted_microphone_stays_open_and_a_camera_that_is_off_is_closed() {
    let scene = scene(Phase::Live, &ALL);
    scene.toggle(Control::Microphone);
    let microphone = scene.local.own().tracks[&Source::Microphone].clone();
    scene.toggle(Control::Microphone);
    assert_eq!(scene.local.own().microphone, Held::Muted);
    assert!(!microphone.ended());
    scene.toggle(Control::Microphone);
    let done = ["publish", "pause", "resume"].map(|act| format!("{act} microphone"));
    assert_eq!(scene.call.done(), done);
    assert_eq!(scene.engine.asked(), ["microphone"]);
    // What the server refuses to resume stays muted.
    scene.toggle(Control::Microphone);
    let refused = Refused::new("forbidden", Some("stopped"), "A host stopped this.");
    *scene.call.refuses.borrow_mut() = Some(("resume", refused));
    scene.toggle(Control::Microphone);
    assert_eq!(scene.local.own().microphone, Held::Muted);
    assert_eq!(scene.why(), Some(Why::NotAllowed));

    scene.toggle(Control::Camera);
    let camera = scene.local.own().tracks[&Source::Camera].clone();
    scene.toggle(Control::Camera);
    assert!(camera.ended());
    assert_eq!(scene.local.own().camera, Held::Off);
    assert_eq!(scene.engine.asked(), ["camera"]);
    assert!(scene.told.get() > 0);
}

#[test]
fn what_a_host_stopped_is_closed_and_stays_off() {
    let scene = scene(Phase::Live, &ALL);
    scene.toggle(Control::Microphone);
    let track = scene.local.own().tracks[&Source::Microphone].clone();
    let stop = |media: &mut Media| {
        media.local.clear();
        media.stopped.insert(Source::Microphone, "host".into());
    };
    scene.say(stop);
    assert!(track.ended());
    assert_eq!(scene.local.own().microphone, Held::Off);
    scene.call.done();
    // Turning it on again is the person's own act. What was said of the stop before is not taken for a new one.
    scene.toggle(Control::Microphone);
    assert_eq!(scene.local.own().microphone, Held::On);
    scene.say(|_| {});
    assert_eq!(scene.local.own().microphone, Held::On);
    let refused = Refused::new("forbidden", Some("stopped"), "A host stopped this.");
    *scene.call.refuses.borrow_mut() = Some(("publish", refused));
    scene.say(stop);
    scene.toggle(Control::Microphone);
    assert_eq!(scene.local.own().microphone, Held::Off);
    assert_eq!(scene.why(), Some(Why::NotAllowed));
}

#[test]
fn a_device_that_does_not_open_says_why_and_a_choice_that_was_closed_says_nothing() {
    let scene = scene(Phase::Live, &ALL);
    for failure in [Failure::Denied, Failure::Missing, Failure::Busy] {
        *scene.engine.refuses.lock().unwrap() = Some(failure.clone());
        scene.toggle(Control::Camera);
        assert_eq!(scene.why(), Some(Why::Device(failure)));
    }
    *scene.engine.refuses.lock().unwrap() = Some(Failure::Dismissed);
    scene.do_it(|local| async move { local.share(None).await });
    assert_eq!(scene.why(), None);
    assert_eq!(scene.local.own().screen, Held::Off);
    assert!(scene.call.done().is_empty());
}

/// The made-up track behind one of ours.
fn unplug(track: &Arc<dyn Track>) {
    let track: &dyn std::any::Any = &**track;
    track.downcast_ref::<Moving>().unwrap().gone();
}

#[test]
fn what_ends_by_itself_is_no_longer_published() {
    let scene = scene(Phase::Live, &ALL);
    scene.toggle(Control::Camera);
    scene.do_it(|local| async move { local.share(Some("window:1".into())).await });
    assert_eq!(scene.engine.asked(), ["camera", "screen window:1"]);
    scene.call.done();
    let tracks = scene.local.own().tracks;
    unplug(&tracks[&Source::Camera]);
    scene.turns.settle();
    assert_eq!(scene.why(), Some(Why::Ended));
    // The person stopped the share in the system, which is no trouble.
    scene.local.forgive();
    unplug(&tracks[&Source::Screen]);
    scene.turns.settle();
    assert_eq!(scene.why(), None);
    let done = ["camera", "screen", "screen-audio"].map(|source| format!("unpublish {source}"));
    assert_eq!(scene.call.done(), done);
    assert!(scene.local.own().tracks.is_empty());
}

#[test]
fn another_device_goes_out_in_the_same_place() {
    let scene = scene(Phase::Live, &ALL);
    scene.toggle(Control::Microphone);
    scene.toggle(Control::Microphone);
    let before = scene.local.own().tracks[&Source::Microphone].clone();
    let choose = |device: &'static str| {
        move |local: Local| async move {
            local.choose(Control::Microphone, Some(device.into())).await;
        }
    };
    scene.do_it(choose("headset"));
    assert!(before.ended());
    assert_eq!(scene.engine.asked(), ["microphone", "microphone headset"]);
    let own = scene.local.own();
    assert_eq!(own.microphone, Held::Muted);
    assert_eq!(own.chosen.microphone.as_deref(), Some("headset"));
    scene.call.done();
    // One that cannot be opened leaves the source off, and the choice as it was.
    *scene.engine.refuses.lock().unwrap() = Some(Failure::Busy);
    scene.do_it(choose("other"));
    let own = scene.local.own();
    assert_eq!(own.microphone, Held::Off);
    assert_eq!(own.chosen.microphone.as_deref(), Some("headset"));
    assert_eq!(scene.why(), Some(Why::Device(Failure::Busy)));
    assert_eq!(scene.call.done(), ["unpublish microphone"]);
}

#[test]
fn nothing_is_captured_once_the_call_is_over() {
    let first = scene(Phase::Live, &ALL);
    first.toggle(Control::Camera);
    let track = first.local.own().tracks[&Source::Camera].clone();
    first.say(|media| media.phase = Phase::Ended);
    assert!(track.ended());

    // What is being opened when the person leaves is closed as it arrives.
    let second = scene(Phase::Live, &ALL);
    let go = second.engine.hold();
    second.toggle(Control::Camera);
    assert!(second.local.own().busy.contains(&Control::Camera));
    second.local.stop();
    let _ = go.send(());
    second.turns.settle();
    assert!(second.call.done().is_empty());
    assert!(second.local.own().tracks.is_empty());
    second.toggle(Control::Camera);
    assert_eq!(second.engine.asked(), ["camera"]);
}

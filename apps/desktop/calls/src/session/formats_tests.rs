//! What everyone sends when a device comes that cannot show it.

use super::*;

const BOTH: &[&str] = &["video/vp8", "video/h264"];
const PLAIN: &[&str] = &["video/vp8"];

impl Call {
    fn in_formats(formats: &[&'static str]) -> Self {
        Self::with(vec![], true, ALL, |world| {
            *world.shared.borrow_mut() = formats.to_vec();
        })
    }
    fn shares(&self, formats: &[&'static str]) {
        *self.world.shared.borrow_mut() = formats.to_vec();
        let video = formats.iter().map(|name| (*name).to_owned()).collect();
        let codecs = Formats {
            audio: vec!["audio/opus".into()],
            video,
        };
        self.say(&[Change::Formats { codecs }]);
    }
    fn since(&self, count: usize) -> Vec<String> {
        let asked = self.asked().split_off(count).into_iter();
        // The numbers are the server's, and say nothing here.
        let plain = asked.map(|it| {
            let numbers = |at: char| at.is_ascii_digit() || at == '-';
            it.trim_end_matches(numbers).to_owned()
        });
        plain.collect()
    }
}

#[test]
fn a_running_picture_goes_out_again_when_somebody_cannot_show_its_format() {
    let call = Call::in_formats(BOTH);
    for (source, id) in [(Microphone, "voice"), (Camera, "face"), (Screen, "page")] {
        call.publish(source, id).unwrap();
    }
    let (count, did, old) = (call.count(), call.did().len(), call.mine(Camera));
    call.shares(PLAIN);
    call.turns.settle();
    // Each is closed right before the one that takes its place, and the voice goes on as it was.
    assert_eq!(
        call.since(count),
        [
            "producer.close mine-camera",
            "producer.create camera",
            "producer.close mine-screen",
            "producer.create screen",
        ]
    );
    let again = call.did().split_off(did);
    assert_eq!(
        again,
        [
            "send camera face",
            "stop camera",
            "send screen page",
            "stop screen"
        ]
    );
    assert_eq!(*call.world.closed.borrow(), ["video/H264"; 2]);
    assert_ne!(call.mine(Camera), old);

    // The server says that the old one is gone, and the camera is on all the same.
    call.say(&[
        removed(&old, "closed"),
        added(producer(&call.mine(Camera), Camera, "ada-desk")),
    ]);
    call.turns.settle();
    let on = vec![(Microphone, false), (Camera, false), (Screen, false)];
    assert_eq!(call.local(), on);
    assert!(call.media.media().stopped.is_empty());

    // It is not changed back: only what is started later uses what is shared then.
    let count = call.count();
    call.shares(BOTH);
    call.turns.settle();
    assert_eq!(call.count(), count);
    call.done(call.media.unpublish(Camera)).unwrap();
    call.publish(Camera, "face").unwrap();
    call.done(call.media.unpublish(Camera)).unwrap();
    assert_eq!(
        call.world.closed.borrow()[2..],
        ["video/VP8", "video/H264"],
        "the camera before, and the one after"
    );
}

#[test]
fn a_server_that_says_nothing_of_formats_changes_nothing() {
    let call = Call::in_formats(&[]);
    call.publish(Camera, "face").unwrap();
    let count = call.count();
    // Nor does one that shares what this device has none of: the next one would be no better.
    call.shares(&["video/av1"]);
    call.shares(&[]);
    call.turns.settle();
    assert_eq!(call.count(), count);
}

#[test]
fn a_camera_a_host_stops_meanwhile_does_not_come_back() {
    let call = Call::in_formats(BOTH);
    call.publish(Camera, "face").unwrap();
    let mine = call.mine(Camera);
    call.say(&[added(producer(&mine, Camera, "ada-desk"))]);
    *call.world.before_close.borrow_mut() = vec![removed(&mine, "stopped")];
    call.shares(PLAIN);
    call.turns.settle();
    assert!(call.local().is_empty());
    assert_eq!(call.media.media().stopped[&Camera], "stopped");
    let created = |it: &&String| it.starts_with("producer.create");
    assert_eq!(call.asked().iter().filter(created).count(), 1);

    // What the server does not take again is said to be gone.
    let call = Call::in_formats(BOTH);
    call.publish(Camera, "face").unwrap();
    let no = refused("forbidden", Some("policy"), "Not now.");
    let refuse = &call.world.refuse;
    refuse.borrow_mut().insert("producer.create".into(), no);
    call.shares(PLAIN);
    call.turns.settle();
    assert!(call.local().is_empty());
    assert_eq!(call.media.media().stopped[&Camera], "failed");
}

#[test]
fn a_connection_lost_on_the_way_brings_the_camera_back_with_it() {
    let call = Call::in_formats(BOTH);
    call.publish(Camera, "face").unwrap();
    call.world.cuts.set(true);
    call.shares(PLAIN);
    call.turns.settle();
    assert_eq!(call.local(), [(Camera, false)], "the camera is still on");
    call.turns.pass(seconds(1));
    assert_eq!(call.phase(), Phase::Live);
    assert_eq!(call.asked().last().unwrap(), "producer.create camera");
    assert_eq!(call.local(), [(Camera, false)]);
    call.done(call.media.unpublish(Camera)).unwrap();
    assert_eq!(call.world.closed.borrow().last(), Some(&"video/VP8"));

    // What was told while the connection was away is made up for.
    let call = Call::in_formats(BOTH);
    call.publish(Camera, "face").unwrap();
    call.drop(None);
    *call.world.shared.borrow_mut() = PLAIN.to_vec();
    call.turns.pass(seconds(1));
    assert_eq!(call.phase(), Phase::Live);
    assert_eq!(*call.world.closed.borrow(), ["video/H264"]);
}

#[test]
fn a_track_nobody_could_show_is_shown_once_it_comes_in_another_format() {
    let call = Call::with(vec![bob("sharp", Camera)], true, ALL, |world| {
        let none = refused("unsupported", Some("unsupported_codec"), "None.");
        let mut refuse = world.refuse.borrow_mut();
        refuse.insert("consumer.create sharp".into(), none);
    });
    let unsupported = Some(Problem::UnsupportedCodec);
    assert_eq!(call.remote(), [("sharp".into(), false, unsupported)]);
    let plain = bob("plain", Camera);
    call.world.producers.borrow_mut().push(plain.clone());
    call.say(&[removed("sharp", "closed"), added(plain)]);
    call.turns.settle();
    assert_eq!(call.remote(), [("plain".into(), true, None)]);
}

//! Recording and playing one's voice, walked through with a pretended microphone and speaker: nothing of the computer
//! is opened. The pictures are in the folder `OWS_PICTURES` names.

use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, div, px,
};
use ows_client::{Client, Store};
use ows_ui::{
    CallError, Language, Named, Paints, Workspace,
    parts::{column, icon_button, row},
    tour::Tour,
    voice::{Clip, Mute, Player, Recorded, Recorder, pretended::Pretended, use_sound},
    when::Clock,
    workspace::{Here, Me},
};
use std::{sync::Arc, time::Duration};

/// A composer with nothing in it but the recorder and another tool, and what was sent from it.
struct Composer {
    recorder: Entity<Recorder>,
    sent: Vec<Clip>,
    /// The next one does not arrive.
    fails: bool,
    _heard: Subscription,
}
impl Composer {
    fn new(cx: &mut Context<Self>) -> Self {
        let recorder = cx.new(Recorder::new);
        let heard = cx.subscribe(&recorder, |this, recorder, event, cx| {
            if let Recorded::Send(clip) = event {
                this.sent.push(clip.clone());
                let trouble = std::mem::take(&mut this.fails).then_some(CallError::Offline);
                recorder.update(cx, |it, cx| it.sent(trouble, cx));
            }
            cx.notify();
        });
        Self {
            recorder,
            sent: vec![],
            fails: false,
            _heard: heard,
        }
    }
}
impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let busy = self.recorder.read(cx).is_busy();
        let other = (!busy).then(|| icon_button("add", "add", "Add").named("add"));
        let field = row()
            .w_full()
            .p(px(8.))
            .gap(px(8.))
            .rounded(px(24.))
            .border_1()
            .border_color(paint.outline)
            .children(other)
            .child(self.recorder.clone());
        column()
            .size_full()
            .justify_center()
            .p(px(24.))
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .child(div().child(field))
    }
}

fn opens(name: &str, look: &str, language: Language, width: f32) -> (Tour, Entity<Composer>) {
    let mut composer = None;
    let tour = Tour::open(name, look, language, (width, 160.), |_, cx| {
        let made = cx.new(Composer::new);
        composer = Some(made.clone());
        made
    });
    (tour, composer.unwrap())
}

fn seconds(count: f32) -> Duration {
    Duration::from_secs_f32(count)
}

fn records(look: &str, language: Language, width: f32) {
    let (mut tour, composer) = opens("voice", look, language, width);
    let sent = |tour: &mut Tour| {
        tour.update(|_, cx: &mut App| composer.read(cx).sent.iter().map(clone).collect::<Vec<_>>())
    };
    fn clone(clip: &Clip) -> Clip {
        clip.clone()
    }
    tour.shot("still");
    // Recorded, heard and sent, the second time with success.
    tour.click("voice-record");
    tour.wait("voice-stop");
    assert!(!tour.sees("add"));
    tour.pass(seconds(2.2));
    tour.shot("records");
    tour.click("voice-stop");
    tour.wait("voice-listen");
    tour.click("voice-listen");
    tour.wait("voice-pause");
    tour.pass(seconds(1.));
    tour.shot("listens");
    tour.click("voice-pause");
    tour.wait("voice-listen");
    // It goes on from where it was, and stands at its beginning once it is over.
    tour.click("voice-listen");
    tour.wait("voice-pause");
    tour.wait("voice-listen");
    tour.update(|_, cx| composer.update(cx, |it, _| it.fails = true));
    tour.click("voice-send");
    tour.pass(seconds(0.3));
    tour.shot("fails");
    tour.click("voice-send");
    tour.wait("add");
    let clips = sent(&mut tour);
    assert_eq!(clips.len(), 2);
    let [first, second] = [&clips[0], &clips[1]];
    assert_eq!(first.id, second.id, "sent again it is the same message");
    assert!((1.8..3.5).contains(&first.seconds), "{}", first.seconds);
    assert_eq!(first.wav.len() % 2, 0);
    assert_eq!(&first.wav[..4], b"RIFF");
    assert!(!first.waveform.is_empty() && first.waveform.iter().any(|it| *it > 300));
    // Sent at once, while it records.
    tour.click("voice-record");
    tour.wait("voice-stop");
    tour.pass(seconds(0.5));
    tour.click("voice-send");
    tour.wait("add");
    assert_eq!(sent(&mut tour).len(), 3);
    // Deleted by the button, and by the key.
    for by_key in [false, true] {
        tour.click("voice-record");
        tour.wait("voice-stop");
        tour.pass(seconds(0.3));
        if by_key {
            tour.keys("escape");
        } else {
            tour.click("voice-delete");
        }
        tour.wait("add");
    }
    assert_eq!(sent(&mut tour).len(), 3);
}

#[test]
fn records_in_the_light() {
    records("google:light", Language::Chinese, 760.);
}
#[test]
fn records_in_the_dark() {
    records("slack:dark", Language::English, 760.);
}
#[test]
fn records_beside_a_thread() {
    records("google:dark", Language::English, 420.);
}

#[test]
fn a_recording_ends_where_it_is_as_long_as_it_may_be() {
    let (mut tour, composer) = opens("voice-long", "google:light", Language::English, 760.);
    tour.update(|_, cx| {
        let recorder = composer.read(cx).recorder.clone();
        recorder.update(cx, |it, _| it.longest(1));
    });
    tour.click("voice-record");
    tour.wait("voice-listen");
    tour.shot("full");
    tour.click("voice-send");
    tour.wait("add");
    let seconds = tour.update(|_, cx| composer.read(cx).sent[0].seconds);
    assert_eq!(seconds, 1.);
}

#[test]
fn a_microphone_that_is_not_there_or_goes_away() {
    let (mut tour, _) = opens("voice-none", "slack:light", Language::English, 760.);
    for (mute, shot) in [(Mute::Denied, "denied"), (Mute::Missing, "missing")] {
        tour.update(|_, cx| use_sound(Arc::new(Pretended::without(mute)), cx));
        tour.click("voice-record");
        tour.pass(seconds(0.6));
        assert!(tour.sees("add"), "the composer is as it was");
        tour.shot(shot);
    }
    let goes = Pretended::that_goes(seconds(0.6));
    tour.update(|_, cx| use_sound(Arc::new(goes), cx));
    tour.click("voice-record");
    // What was said until then can still be heard and sent.
    tour.wait("voice-listen");
    tour.shot("went");
    tour.click("voice-again");
    tour.wait("voice-stop");
    tour.click("voice-delete");
    tour.wait("add");
}

/// The recordings of a few messages: one, one whose length and waveform nobody kept, one in a format this client does
/// not read, and one that is gone.
struct Messages(Vec<(&'static str, Entity<Player>)>);
impl Messages {
    fn new(cx: &mut App) -> Self {
        let clip = Clip::of(
            (0..32_000)
                .map(|at: i32| ((at % 40 - 20) * (at / 4)).clamp(-20_000, 20_000) as i16)
                .collect(),
        );
        let (kept, bare) = (clip.base64(), clip.base64());
        let whole = move |_: &_| Ok((kept.clone(), "audio/wav".to_owned()));
        let bare = move |_: &_| Ok((bare.clone(), "audio/wav; codecs=1".to_owned()));
        let strange = |_: &_| Ok(("SUQzBAAAAAAAAA==".to_owned(), "audio/ogg".to_owned()));
        let gone = |_: &_| Err(CallError::Offline);
        let (seconds, bars) = (clip.seconds, clip.waveform.clone());
        let route = ows_ui::Route::of(["chat"]);
        Self(vec![
            (
                "whole",
                cx.new(|cx| Player::new(Some(seconds), bars.clone(), whole, cx)),
            ),
            ("bare", cx.new(|cx| Player::new(None, vec![], bare, cx))),
            (
                "strange",
                cx.new(|cx| Player::new(Some(7.), vec![400; 24], strange, cx).or_in_browser(route)),
            ),
            (
                "gone",
                cx.new(|cx| Player::new(Some(65.), vec![900; 40], gone, cx)),
            ),
        ])
    }
}
impl Render for Messages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let messages = self.0.iter().map(|(name, player)| {
            // Its button is the first thing in it.
            row()
                .relative()
                .child(
                    div()
                        .relative()
                        .w(px(36.))
                        .child(name.to_string())
                        .named(*name),
                )
                .gap(px(24.))
                .child(player.clone())
        });
        column()
            .size_full()
            .p(px(24.))
            .gap(px(16.))
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .children(messages)
    }
}

fn plays(look: &str, language: Language) {
    let folder = std::env::temp_dir().join(format!("ows-voice-{}", std::process::id()));
    let mut messages = None;
    let mut tour = Tour::open("voices", look, language, (560., 280.), |_, cx| {
        // Nothing listens there: what is played comes from here.
        let address = ows_client::Address::parse("http://127.0.0.1:9").expect("an address");
        let here = Here {
            api: ows_client::Api::new(&Client::default(), address, None, language.tag()),
            store: Store::open(&folder).expect("a folder of its own"),
            me: Me::default(),
            clock: Clock::new(language),
            modules: Default::default(),
            portraits: false,
        };
        Workspace::begin(here, |_, _, _| {}, cx);
        let made = cx.new(|cx| Messages::new(cx));
        messages = Some(made.clone());
        made
    });
    let messages = messages.unwrap();
    let press = |tour: &mut Tour, at: usize| {
        let name = tour.update(|_, cx| messages.read(cx).0[at].0);
        let beside = tour.wait(name);
        tour.click_at(beside.center() + gpui::point(px(36. / 2. + 24. + 18.), px(0.)));
    };
    let playing = |tour: &mut Tour| {
        tour.update(|_, cx| {
            let all = messages.read(cx).0.iter();
            all.map(|(_, player)| player.read(cx).plays())
                .collect::<Vec<_>>()
        })
    };
    press(&mut tour, 0);
    tour.wait("voice-pause");
    tour.pass(seconds(0.6));
    assert_eq!(playing(&mut tour), [true, false, false, false]);
    tour.shot("one");
    // Another one pauses the first, which keeps its place.
    press(&mut tour, 1);
    tour.pass(seconds(0.5));
    assert_eq!(playing(&mut tour), [false, true, false, false]);
    press(&mut tour, 2);
    press(&mut tour, 3);
    tour.wait("voice-browser");
    tour.pass(seconds(0.3));
    tour.shot("troubles");
    tour.click("voice-browser");
    assert_eq!(tour.opened().len(), 1);
    tour.wait_gone("voice-pause");
    assert_eq!(playing(&mut tour), [false; 4]);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn plays_in_the_light() {
    plays("google:light", Language::Chinese);
}
#[test]
fn plays_in_the_dark() {
    plays("slack:dark", Language::English);
}

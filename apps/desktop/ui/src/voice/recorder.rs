//! The microphone button of a composer, and what stands in its place while something is recorded: how loud it is, how
//! long, delete, stop and send. What was stopped can be heard first, recorded again, deleted or sent. Nothing reaches
//! the server before it is sent.

use super::{Clip, Heard, Held, Mute, Player, RATE, silence, sound, wav};
use crate::{
    CallError, Named, Paints, Words,
    parts::{icon_button, quiet, row, toast_note},
    when,
};
use futures_channel::mpsc;
use futures_util::StreamExt;
use gpui::{
    Context, Entity, EntityId, EventEmitter, FocusHandle, IntoElement, KeyDownEvent, ParentElement,
    Render, SharedString, Styled, Task, Window, div, prelude::*, px, relative,
};
use gpui_component::{
    Disableable, Selectable,
    button::{Button, ButtonVariants},
};
use std::collections::VecDeque;

/// Ten minutes, the longest the workspace takes where nothing else is set.
const LONGEST: u32 = 600;
/// The bars of the level while something is recorded, and how much sound each stands for.
const LEVELS: usize = 32;
const PIECE: usize = RATE as usize / 25;

pub enum Recorded {
    /// It begins or ends: whoever draws it beside other tools looks at `is_busy` again.
    Changed,
    /// To be sent. The answer is told with `sent`.
    Send(Clip),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    /// The microphone is on its way, and the person may still be asked for it.
    Opening,
    Recording,
    Stopped,
    Sending,
}
/// What becomes of a recording that ends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Then {
    Hear,
    Send,
    /// It is as long as it may be.
    Full,
}

pub struct Recorder {
    phase: Phase,
    longest: u32,
    forbidden: Option<SharedString>,
    said: Option<SharedString>,
    heard: Vec<i16>,
    /// What of `heard` is in `levels` already.
    measured: usize,
    levels: VecDeque<f32>,
    microphone: Option<Held>,
    /// Asked before the microphone was open.
    then: Option<Then>,
    clip: Option<(Clip, Entity<Player>)>,
    focus: FocusHandle,
    turn: Task<()>,
}
impl EventEmitter<Recorded> for Recorder {}

impl Recorder {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            phase: Phase::Idle,
            longest: LONGEST,
            forbidden: None,
            said: None,
            heard: vec![],
            measured: 0,
            levels: still(),
            microphone: None,
            then: None,
            clip: None,
            focus: cx.focus_handle(),
            turn: Task::ready(()),
        }
    }

    /// The most seconds a recording may have: `voiceMessageSeconds` of a conversation, `maxSeconds` of a use.
    pub fn longest(&mut self, seconds: u32) {
        self.longest = seconds.max(1);
    }
    /// Turns the button off and says why, or on again.
    pub fn forbid(&mut self, why: Option<SharedString>, cx: &mut Context<Self>) {
        self.forbidden = why;
        cx.notify();
    }
    /// Whether something is recorded, or waits to be sent.
    pub fn is_busy(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// What became of what was to be sent. With trouble the recording stays, to be sent again or deleted.
    pub fn sent(&mut self, trouble: Option<CallError>, cx: &mut Context<Self>) {
        if self.phase != Phase::Sending {
            return;
        }
        match trouble {
            None => self.reset(cx),
            Some(error) => {
                self.said = Some(cx.problem(&error));
                self.turn_to(Phase::Stopped, cx);
            }
        }
    }

    fn turn_to(&mut self, phase: Phase, cx: &mut Context<Self>) {
        self.phase = phase;
        cx.emit(Recorded::Changed);
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.turn = Task::ready(());
        self.microphone = None;
        self.heard = vec![];
        self.measured = 0;
        self.levels = still();
        self.then = None;
        self.clip = None;
        self.said = None;
        self.turn_to(Phase::Idle, cx);
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sound) = sound(cx) else { return };
        // What plays would be recorded with the voice.
        silence(cx);
        self.reset(cx);
        self.focus.focus(window, cx);
        self.said = Some(cx.text("ui.voice.starting"));
        self.turn_to(Phase::Opening, cx);
        let (tell, mut told) = mpsc::unbounded();
        let opens = sound.listen(Box::new(move |heard| {
            let _ = tell.unbounded_send(heard);
        }));
        self.turn = cx.spawn_in(window, async move |this, cx| {
            let opened = opens.await.unwrap_or(Err(Mute::Missing));
            let opened = this.update_in(cx, |this, window, cx| this.opened(opened, window, cx));
            if opened.is_err() {
                return;
            }
            while let Some(heard) = told.next().await {
                let there = this.update_in(cx, |this, window, cx| this.hear(heard, window, cx));
                if there.is_err() {
                    return;
                }
            }
        });
    }

    fn opened(&mut self, opened: Result<Held, Mute>, window: &mut Window, cx: &mut Context<Self>) {
        match opened {
            Ok(microphone) => {
                self.microphone = Some(microphone);
                self.said = Some(cx.text("ui.voice.recording"));
                self.turn_to(Phase::Recording, cx);
            }
            Err(mute) => {
                let why = match mute {
                    Mute::Denied => "ui.voice.permission",
                    Mute::Missing | Mute::Other(_) => "ui.voice.noMicrophone",
                };
                self.reset(cx);
                toast_note(cx.text(why), window, cx);
            }
        }
    }

    fn hear(&mut self, heard: Heard, window: &mut Window, cx: &mut Context<Self>) {
        if self.phase != Phase::Recording {
            return;
        }
        match heard {
            Heard::Values(values) => {
                let most = self.longest as usize * RATE as usize;
                self.heard.extend(values);
                self.heard.truncate(most);
                while let Some(piece) = self.heard.get(self.measured..self.measured + PIECE) {
                    self.levels.pop_front();
                    self.levels
                        .push_back((0.14 + wav::level(piece).sqrt() * 2.).min(1.));
                    self.measured += PIECE;
                }
                if let Some(then) = self.then.take() {
                    self.finish(then, window, cx);
                } else if self.heard.len() == most {
                    self.finish(Then::Full, window, cx);
                }
            }
            // What was recorded until then stays, to be heard or sent.
            Heard::Gone if self.heard.is_empty() => {
                self.reset(cx);
                toast_note(cx.text("ui.voice.interrupted"), window, cx);
            }
            Heard::Gone => {
                self.finish(Then::Hear, window, cx);
                self.said = Some(cx.text("ui.voice.interrupted"));
            }
        }
        cx.notify();
    }

    fn finish(&mut self, then: Then, window: &mut Window, cx: &mut Context<Self>) {
        if self.phase == Phase::Opening {
            self.then = Some(then);
            return;
        }
        if self.phase != Phase::Recording {
            return;
        }
        self.microphone = None;
        self.turn = Task::ready(());
        if self.heard.is_empty() {
            self.reset(cx);
            return toast_note(cx.text("ui.voice.nothing"), window, cx);
        }
        let clip = Clip::of(std::mem::take(&mut self.heard));
        let player = Player::of(&clip);
        self.clip = Some((clip, cx.new(|_| player)));
        if then == Then::Send {
            return self.send(cx);
        }
        self.said = Some(if then == Then::Full {
            let minutes = (f64::from(self.longest) / 60.).round().max(1.) as i64;
            cx.text_with("ui.voice.limit", &[("minutes", minutes.into())])
        } else {
            cx.text("ui.voice.recorded")
        });
        self.turn_to(Phase::Stopped, cx);
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let Some((clip, player)) = self.clip.clone() else {
            return;
        };
        player.update(cx, Player::stop);
        self.said = Some(cx.text("ui.voice.sending"));
        self.turn_to(Phase::Sending, cx);
        cx.emit(Recorded::Send(clip));
    }

    fn discard(&mut self, cx: &mut Context<Self>) {
        if self.phase != Phase::Sending {
            self.reset(cx);
        }
    }

    fn button(&self, name: &'static str, icon: &str, text: &str, cx: &Context<Self>) -> Button {
        let id: (&'static str, EntityId) = (name, cx.entity_id());
        icon_button(id, icon, cx.text(text))
    }

    /// The level of the last moments, and how long it is by now.
    fn meter(&self, cx: &Context<Self>) -> [gpui::Div; 2] {
        let paint = cx.paint();
        let bars = self.levels.iter().map(|level| {
            div()
                .flex_1()
                .h(relative(*level))
                .rounded(px(2.))
                .bg(paint.primary)
        });
        let seconds = self.heard.len() as i64 / i64::from(RATE);
        [
            row()
                .w(px(190.))
                .min_w(px(48.))
                .h(px(32.))
                .gap(px(2.))
                .children(bars),
            quiet(when::length(seconds), cx),
        ]
    }
}

/// The level before anything was heard.
fn still() -> VecDeque<f32> {
    VecDeque::from([0.14; LEVELS])
}

impl Render for Recorder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = row().relative().track_focus(&self.focus);
        if self.phase == Phase::Idle {
            let none = sound(cx).is_none().then(|| cx.text("ui.voice.notHere"));
            let why = self.forbidden.clone().or(none);
            let button = self.button("voice-record", "mic", "ui.voice.record", cx);
            let button = match why {
                Some(why) => button.disabled(true).tooltip(why),
                None => button.on_click(cx.listener(|this, _, window, cx| this.start(window, cx))),
            };
            return line.child(button.named("voice-record"));
        }
        let records = matches!(self.phase, Phase::Opening | Phase::Recording);
        let sends = self.phase == Phase::Sending;
        let delete = self
            .button("voice-delete", "delete", "ui.voice.delete", cx)
            .disabled(sends)
            .on_click(cx.listener(|this, _, _, cx| this.discard(cx)))
            .named("voice-delete");
        let send = self
            .button("voice-send", "send", "ui.voice.send", cx)
            .primary()
            .loading(sends)
            .disabled(sends)
            .on_click(cx.listener(move |this, _, window, cx| {
                if records {
                    this.finish(Then::Send, window, cx);
                } else {
                    this.send(cx);
                }
            }))
            .named("voice-send");
        let said = self.said.clone().map(|said| {
            quiet(said, cx)
                .relative()
                .flex_1()
                .min_w(px(140.))
                .named("voice-said")
        });
        let line = line
            .w_full()
            .min_w_0()
            .flex_wrap()
            .gap(px(8.))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.discard(cx);
                }
            }));
        if records {
            let stop = || cx.listener(|this, _, window, cx| this.finish(Then::Hear, window, cx));
            let microphone = self
                .button("voice-record", "mic-fill", "ui.voice.stop", cx)
                .selected(true)
                .on_click(stop());
            let ends = self
                .button("voice-stop", "stop-fill", "ui.voice.review", cx)
                .text_color(cx.paint().error)
                .on_click(stop())
                .named("voice-stop");
            return line
                .child(microphone)
                .children(self.meter(cx))
                .children(said)
                .child(delete)
                .child(ends)
                .child(send);
        }
        let again = self
            .button("voice-again", "refresh", "ui.voice.again", cx)
            .disabled(sends)
            .on_click(cx.listener(|this, _, window, cx| this.start(window, cx)))
            .named("voice-again");
        let player = self.clip.as_ref().map(|(_, player)| player.clone());
        line.children(player.map(|player| div().min_w_0().child(player)))
            .children(said)
            .child(again)
            .child(delete)
            .child(send)
    }
}

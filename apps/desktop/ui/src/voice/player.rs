//! A recording that can be played: play and pause, how loud it is over time, and its length.

use super::{Clip, HIGHEST, Mute, Playing, Samples, Sound, sound, wav};
use crate::{
    CallError, Named, Paints, Route, Words, Workspace,
    parts::{column, icon_button, quiet, row},
    when, work,
    workspace::open_in_browser,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gpui::{
    App, Context, EntityId, Global, IntoElement, ParentElement, Render, SharedString, Styled, Task,
    WeakEntity, Window, div, prelude::*, px, relative,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_client::Api;
use std::{sync::Arc, time::Duration};

type Fetch = Arc<dyn Fn(&Api) -> Result<(String, String), CallError> + Send + Sync>;

/// Play and pause, the waveform with how far it is, and the length. One plays at a time in the whole client, and goes
/// on while the message it stands in is scrolled away.
pub struct Player {
    seconds: Option<f64>,
    waveform: Vec<i64>,
    fetch: Option<Fetch>,
    /// Once it was fetched.
    sound: Option<Arc<Samples>>,
    plays: Option<Box<dyn Playing>>,
    at: Duration,
    busy: bool,
    problem: Option<SharedString>,
    browser: Option<Route>,
    name: &'static str,
    turn: Task<()>,
}

/// The one that plays.
struct Plays(WeakEntity<Player>);
impl Global for Plays {}

/// Pauses what plays, as before something is recorded.
pub fn silence(cx: &mut App) {
    if let Some(player) = cx.try_global::<Plays>().and_then(|it| it.0.upgrade()) {
        player.update(cx, Player::stop);
    }
}

/// What became of the bytes of a recording.
enum Fetched {
    Sound(Samples),
    /// It is in a format this client does not play.
    Strange,
    Failed(CallError),
}

impl Player {
    /// `fetch` runs off the main thread when it is played first, and answers the recording in base64 and its media
    /// type. Without a waveform it has one once it was fetched.
    pub fn new(
        seconds: Option<f64>,
        waveform: Vec<i64>,
        fetch: impl Fn(&Api) -> Result<(String, String), CallError> + Send + Sync + 'static,
        _: &mut Context<Self>,
    ) -> Self {
        Self {
            fetch: Some(Arc::new(fetch)),
            ..Self::blank(seconds, waveform, "voice-play")
        }
    }

    /// Plays what was just recorded.
    pub(super) fn of(clip: &Clip) -> Self {
        Self {
            sound: Some(clip.sound.clone()),
            ..Self::blank(Some(clip.seconds), clip.waveform.clone(), "voice-listen")
        }
    }

    fn blank(seconds: Option<f64>, waveform: Vec<i64>, name: &'static str) -> Self {
        Self {
            seconds,
            waveform,
            fetch: None,
            sound: None,
            plays: None,
            at: Duration::ZERO,
            busy: false,
            problem: None,
            browser: None,
            name,
            turn: Task::ready(()),
        }
    }

    /// Where the page plays it. A recording this client cannot play is offered there.
    pub fn or_in_browser(mut self, route: Route) -> Self {
        self.browser = Some(route);
        self
    }

    pub fn plays(&self) -> bool {
        self.plays.is_some()
    }

    /// Pauses it. It goes on from there when it is played again.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(at) = self.plays.take().and_then(|plays| plays.at()) {
            self.at = at;
        }
        self.turn = Task::ready(());
        cx.notify();
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.problem = None;
        if self.plays() {
            self.stop(cx);
        } else if let Some(sound) = self.sound.clone() {
            self.play(sound, cx);
        } else {
            self.get(cx);
        }
    }

    fn get(&mut self, cx: &mut Context<Self>) {
        let api = Workspace::try_of(cx).map(|workspace| workspace.api.clone());
        let (Some(api), Some(fetch)) = (api, self.fetch.clone()) else {
            return;
        };
        let reads = sound(cx);
        let answer = work::aside(move || match fetch(&api) {
            Ok((base64, kind)) => {
                read(&base64, &kind, reads.as_deref()).map_or(Fetched::Strange, Fetched::Sound)
            }
            Err(error) => Fetched::Failed(error),
        });
        self.busy = true;
        self.turn = cx.spawn(async move |this, cx| {
            let Ok(fetched) = answer.await else { return };
            let _ = this.update(cx, |this, cx| this.got(fetched, cx));
        });
        cx.notify();
    }

    fn got(&mut self, fetched: Fetched, cx: &mut Context<Self>) {
        self.busy = false;
        cx.notify();
        match fetched {
            Fetched::Sound(sound) => {
                if self.waveform.is_empty() {
                    self.waveform = wav::bars(&sound);
                }
                let length = sound.length().as_secs_f64();
                self.seconds = self.seconds.or(Some(length));
                let sound = Arc::new(sound);
                self.sound = Some(sound.clone());
                self.play(sound, cx);
            }
            Fetched::Strange => self.problem = Some(cx.text("ui.voice.cannotPlay")),
            Fetched::Failed(error) => self.problem = Some(cx.problem(&error)),
        }
    }

    fn play(&mut self, sound: Arc<Samples>, cx: &mut Context<Self>) {
        // This one is held here, and is not playing: another one is asked to stop.
        let own = cx.entity_id();
        let other = cx.try_global::<Plays>().map(|it| it.0.clone());
        if other.is_some_and(|other| other.entity_id() != own) {
            silence(cx);
        }
        cx.set_global(Plays(cx.weak_entity()));
        let Some(speaker) = self::sound(cx) else {
            self.problem = Some(cx.text("ui.voice.noSpeaker"));
            return cx.notify();
        };
        let begins = speaker.play(sound, self.at);
        self.busy = true;
        self.turn = cx.spawn(async move |this, cx| {
            let begun = begins.await.unwrap_or(Err(Mute::Missing));
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match begun {
                    Ok(playing) => this.plays = Some(playing),
                    Err(_) => this.problem = Some(cx.text("ui.voice.noSpeaker")),
                }
                cx.notify();
            });
            while let Ok(true) = this.update(cx, Self::goes_on) {
                let timer = cx.background_executor().timer(Duration::from_millis(80));
                timer.await;
            }
        });
        cx.notify();
    }

    /// Reads how far it is. Once it is over it stands at its beginning again.
    fn goes_on(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(plays) = &self.plays else {
            return false;
        };
        let at = plays.at();
        if at.is_none() {
            self.plays = None;
        }
        self.at = at.unwrap_or_default();
        cx.notify();
        at.is_some()
    }

    fn id(&self, name: &'static str, cx: &Context<Self>) -> (&'static str, EntityId) {
        (name, cx.entity_id())
    }
}

/// The recording in base64 as sound. The media type may carry the names of its codecs.
fn read(base64: &str, kind: &str, reads: Option<&dyn Sound>) -> Option<Samples> {
    let bytes = STANDARD.decode(base64).ok()?;
    let kind = kind.split(';').next().unwrap_or_default().trim();
    wav::read(&bytes).or_else(|| reads?.read(&kind.to_ascii_lowercase(), &bytes))
}

impl Render for Player {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let part = match (self.seconds, self.plays() || !self.at.is_zero()) {
            (Some(seconds), true) => self.at.as_secs_f64() / seconds.max(0.1),
            _ => 0.,
        };
        let (icon, label) = match (self.plays(), self.name) {
            (true, _) => ("pause", "ui.voice.pause"),
            (false, "voice-listen") => ("play_arrow", "ui.voice.listen"),
            (false, _) => ("play_arrow", "ui.voice.play"),
        };
        let button = icon_button(self.id("voice-play", cx), icon, cx.text(label))
            .loading(self.busy)
            .disabled(self.busy)
            .on_click(cx.listener(|this, _, _, cx| this.toggle(cx)));
        let button = if self.plays() {
            button.named("voice-pause")
        } else {
            button.named(self.name)
        };
        let count = self.waveform.len().max(1);
        let bars = self.waveform.iter().enumerate().map(|(at, height)| {
            let played = (at + 1) as f64 / count as f64 <= part;
            // The lowest is a dot, so that silence is seen as a line.
            let height = (*height as f32 / HIGHEST as f32).clamp(0.12, 1.);
            div()
                .flex_1()
                .min_w(px(1.))
                .h(relative(height))
                .rounded(px(2.))
                .bg(if played { paint.primary } else { paint.outline })
        });
        let bars: Vec<_> = bars.collect();
        let length = self.seconds.map(|seconds| when::length(seconds as i64));
        let browser = self.browser.clone().filter(|_| self.problem.is_some());
        let browser = browser.map(|route| {
            Button::new(self.id("voice-browser", cx))
                .link()
                .small()
                .label(cx.text("ui.voice.inBrowser"))
                .on_click(move |_, _, cx| open_in_browser(&route, cx))
                .named("voice-browser")
        });
        column()
            .min_w_0()
            .gap(px(4.))
            .child(
                row()
                    .min_w_0()
                    .gap(px(8.))
                    .child(button)
                    .children((!bars.is_empty()).then(|| {
                        row()
                            .flex_shrink_1()
                            .min_w(px(48.))
                            .w(px(4. * bars.len() as f32))
                            .h(px(24.))
                            .gap(px(2.))
                            .overflow_hidden()
                            .children(bars)
                    }))
                    .children(length.map(|length| quiet(length, cx))),
            )
            .children(self.problem.clone().map(|problem| {
                row()
                    .gap(px(8.))
                    .child(quiet(problem, cx).named("voice-problem"))
                    .children(browser)
            }))
    }
}

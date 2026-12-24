//! Recording a call: what everyone in it sees while it is recorded, and the panel in which a host starts and stops it
//! (docs/ui/meet.md, "Recording").

use super::{super::Room, Does, Doing, beat};
use crate::page::parts::{switch_line, trouble};
use gpui::{
    App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription, Task, Window, div, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::{
    meet::{PreferencesGet, PreferencesGetInput, PreferencesUpdate, PreferencesUpdateInput},
    minutes::{RecordingRequest, RecordingRequestInput},
    recording::{
        CallGet, CallGetInput, CallGetOutput, RecordingGet, RecordingGetInput, RecordingStart,
        RecordingStartInput, RecordingStop, RecordingStopInput, call_get::Recording as Taken,
    },
};
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{Ask, chip, column, confirm, field, quiet, row},
    pick::choice_button,
};

/// The state is read again this often, as the page does it: the recorder tells nobody when it is ready.
const PAUSE: u64 = 3;
const QUALITIES: [&str; 3] = ["standard", "high", "screen_hd"];

pub struct Recording {
    room: Entity<Room>,
    /// Nothing where the workspace does not record.
    status: Option<CallGetOutput>,
    quality: String,
    /// The recording whose private notes the person asked for.
    noted: Option<String>,
    /// The last recording failed while the person was there.
    lost: bool,
    doing: Doing,
    _beat: Option<(Subscription, Task<()>)>,
}

/// What is asked before a recording starts.
struct Asked {
    /// A meeting may be recorded without its cameras and screens. Every other recording has them.
    chooses: bool,
    upgrades: bool,
    video: bool,
    quality: String,
}

impl Recording {
    pub fn new(room: Entity<Room>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            room,
            status: None,
            quality: QUALITIES[0].into(),
            noted: None,
            lost: false,
            doing: Doing::default(),
            _beat: None,
        };
        if Workspace::of(cx).has("recording") {
            this._beat = Some(beat(&["recording."], PAUSE, cx, Self::read));
            cx.call::<PreferencesGet>(PreferencesGetInput::default(), |this, answer, _| {
                if let Ok(answer) = answer {
                    this.quality = answer.preferences.recording_quality;
                }
            });
        }
        this
    }

    fn call(&self, cx: &App) -> Option<String> {
        self.room.read(cx).id().map(str::to_owned)
    }

    fn take(&mut self, answer: CallGetOutput, cx: &mut Context<Self>) {
        let went = self.is_on() || self.state() == "finalizing";
        let went = self.taken().filter(|_| went).map(|it| it.id.clone());
        self.status = Some(answer);
        if self.is_on() {
            self.lost = false;
        }
        let now = self.taken().map(|it| &it.id);
        if let Some(gone) = went.filter(|went| Some(went) != now) {
            self.look_after(gone, cx);
        }
    }

    /// A recording that is over is no longer told of. Whether it was kept, whoever may read it can ask.
    fn look_after(&mut self, recording: String, cx: &mut Context<Self>) {
        cx.call::<RecordingGet>(RecordingGetInput { recording }, |this, answer, _| {
            this.lost = !this.is_on() && answer.is_ok_and(|it| it.state == "failed");
        });
    }

    /// Whether the workspace records calls at all.
    pub fn is_there(&self) -> bool {
        self.status.is_some()
    }

    fn taken(&self) -> Option<&Taken> {
        self.status.as_ref()?.recording.as_ref()
    }

    fn state(&self) -> &str {
        self.taken().map_or("", |recording| &recording.state)
    }

    fn is_on(&self) -> bool {
        matches!(self.state(), "requested" | "starting" | "recording")
    }

    /// What everyone in the call is told while it is recorded, whatever they may do with the recording.
    pub fn told(&self) -> Option<&'static str> {
        let recording = self.taken().filter(|_| self.is_on())?;
        let video = recording.mode == "tracks";
        Some(match (recording.notes.unwrap_or_default(), video) {
            (true, true) => "meet.recording.videoNotesPill",
            (true, false) => "meet.recording.notesPill",
            (false, _) => "meet.recording.pill",
        })
    }

    /// What went wrong with the recording, for the strip over the stage: it was lost, or the meeting was to be
    /// recorded by itself and could not be.
    pub fn trouble(&self, cx: &App) -> Option<&'static str> {
        if self.lost {
            return Some("meet.call.recordingLost");
        }
        let status = self.status.as_ref()?;
        let meeting = self.room.read(cx).meeting.ready()?;
        let leads = matches!(meeting.you.as_str(), "host" | "cohost");
        let by_itself = meeting
            .auto_capture
            .as_ref()
            .is_some_and(|it| [it.recording, it.transcript, it.notes].contains(&Some(true)));
        let fails = status.recording.is_none() && !status.start.allowed;
        (leads && by_itself && fails).then_some("meet.recording.unavailable")
    }

    pub fn forgive(&mut self, cx: &mut Context<Self>) {
        self.lost = false;
        cx.notify();
    }

    /// The recording that runs, by its id.
    fn running(&self) -> Option<String> {
        let running = self.taken().filter(|it| it.state == "recording");
        running.map(|it| it.id.clone())
    }

    /// Asks for everyone's agreement before it starts. `upgrades` is the recording that gets pictures from now on.
    fn ask(&mut self, upgrades: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let meeting = self.room.read(cx).is_meeting();
        let quality = self.quality.clone();
        let asked = cx.new(|_| Asked {
            chooses: meeting && upgrades.is_none(),
            upgrades: upgrades.is_some(),
            video: !meeting || upgrades.is_some(),
            quality,
        });
        let (this, shown) = (cx.entity(), asked.clone());
        Ask::new(
            cx.text("meet.recording.confirmTitle"),
            cx.text("meet.recording.confirmStart"),
        )
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                let (video, quality) = {
                    let asked = asked.read(cx);
                    (asked.video, asked.quality.clone())
                };
                this.update(cx, |this, cx| {
                    let Some(call) = this.call(cx) else { return };
                    // It may have ended while the person was asked.
                    if upgrades.is_some() && this.running() != upgrades {
                        return;
                    }
                    if quality != this.quality {
                        this.keep_quality(quality.clone(), cx);
                    }
                    let input = RecordingStartInput {
                        call,
                        mode: Some(if video { "tracks" } else { "audio" }.into()),
                        quality: Some(quality.clone()),
                        notes: (meeting && upgrades.is_none()).then_some(true),
                        upgrade_recording: upgrades.clone(),
                        ..Default::default()
                    };
                    this.act::<RecordingStart>(input, window, cx, |_, _, _| {});
                });
                true
            },
            window,
            cx,
        );
    }

    /// The choice is kept for the next recording too.
    fn keep_quality(&mut self, quality: String, cx: &mut Context<Self>) {
        self.quality.clone_from(&quality);
        let input = PreferencesUpdateInput {
            recording_quality: Some(quality),
            ..Default::default()
        };
        cx.call::<PreferencesUpdate>(input, |_, _, _| {});
    }

    fn stop(&mut self, notes: bool, window: &mut Window, cx: &mut Context<Self>) {
        let said = if notes {
            [
                "meet.recording.stopNotesTitle",
                "meet.recording.stopNotesText",
                "meet.recording.stopNotes",
            ]
        } else {
            [
                "meet.recording.stopTitle",
                "meet.recording.stopText",
                "meet.recording.stop",
            ]
        };
        let [title, lead, action] = said.map(|id| cx.text(id));
        let this = cx.entity();
        let then = move |window: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| {
                let Some(call) = this.call(cx) else { return };
                let input = RecordingStopInput { call };
                this.act::<RecordingStop>(input, window, cx, |_, _, _| {});
            });
        };
        confirm(title, lead, action, false, then, window, cx);
    }

    /// A summary and a transcript of what is recorded, for the person alone.
    fn ask_for_notes(&mut self, recording: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(call) = self.call(cx) else { return };
        let input = RecordingRequestInput {
            call,
            recording: recording.clone(),
        };
        self.act::<RecordingRequest>(input, window, cx, move |this, _, _| {
            this.noted = Some(recording);
        });
    }
}

impl Does for Recording {
    fn doing(&mut self) -> &mut Doing {
        &mut self.doing
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(call) = self.call(cx) else { return };
        cx.call::<CallGet>(CallGetInput { call }, |this, answer, cx| {
            if let Ok(answer) = answer {
                this.take(answer, cx);
            }
        });
    }
}

impl Render for Asked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let video = self.chooses.then(|| {
            let hint = cx.text(if self.video {
                "meet.green.notesVideo"
            } else {
                "meet.green.notesHint"
            });
            let changed = cx.listener(|this, on: &bool, _, cx| {
                this.video = *on;
                cx.notify();
            });
            let label = cx.text("meet.green.video");
            switch_line("include-video", label, Some(hint), self.video, changed, cx)
        });
        let quality = self.video.then(|| {
            let choices = QUALITIES.map(|quality| {
                let text = cx.text(&format!("meet.recording.quality.{quality}"));
                (quality.to_owned(), text)
            });
            let chosen = move |quality, _: &mut Window, cx: &mut App| {
                this.update(cx, |this, cx| {
                    this.quality = quality;
                    cx.notify();
                });
            };
            field(
                cx.text("meet.recording.qualityLabel"),
                row().child(choice_button(
                    "recording-quality",
                    &self.quality,
                    choices.into(),
                    chosen,
                )),
                cx,
            )
        });
        let upgrades = self
            .upgrades
            .then(|| quiet(cx.text("meet.recording.upgradeHint"), cx));
        column()
            .gap(px(16.))
            .child(div().child(cx.text("meet.recording.confirmText")))
            .children(video)
            .children(upgrades)
            .children(quality)
    }
}

impl Render for Recording {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(status) = self.status.clone() else {
            return div();
        };
        let workspace = Workspace::of(cx);
        let writes = workspace.has("minutes") && workspace.has("transcription");
        let drive = workspace.has("drive");
        let (meeting, organizer) = {
            let room = self.room.read(cx);
            let organizer = room.meeting.ready().is_some_and(|it| it.you == "host");
            (room.is_meeting(), organizer)
        };
        let (on, running) = (self.is_on(), self.running());
        let taken = status.recording.as_ref();
        let video = taken.is_some_and(|it| it.mode == "tracks");
        let noted = running.is_some() && running == self.noted;
        let notes = noted || taken.is_some_and(|it| it.notes == Some(true));
        let lead = match (on, notes, video) {
            (true, true, true) => "meet.green.notesVideo",
            (true, true, false) => "meet.green.notesHint",
            (true, false, true) => "meet.recording.videoTracks",
            (true, false, false) => "meet.recording.audioActive",
            (false, _, _) if meeting => "meet.green.notesHint",
            (false, _, _) => "meet.recording.tracks",
        };
        let quality = taken.filter(|_| on && video);
        let quality = quality.and_then(|it| it.quality.as_ref()).map(|quality| {
            let paint = cx.paint();
            row().child(chip(
                cx.text(&format!("meet.recording.quality.{quality}")),
                paint.surface_container_high,
                paint.on_surface,
            ))
        });
        let button = |id: &'static str, text: &str, off: bool, cx: &mut Context<Self>| {
            Button::new(id)
                .label(cx.text(text))
                .disabled(off || self.doing.busy)
        };
        let upgrades = running
            .clone()
            .filter(|_| !video && status.stop.allowed && (!meeting || notes));
        let upgrades = upgrades.map(|recording| {
            button("add-video", "meet.recording.addVideo", false, cx)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask(Some(recording.clone()), window, cx);
                }))
                .named("add-video")
        });
        let asks = running.filter(|_| organizer && writes && !notes);
        let asks = asks.map(|recording| {
            let ask = button("ask-for-notes", "meet.recording.requestNotes", false, cx).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.ask_for_notes(recording.clone(), window, cx);
                }),
            );
            column()
                .gap(px(8.))
                .child(quiet(cx.text("meet.recording.notesScope"), cx))
                .child(row().child(div().relative().child(ask.named("ask-for-notes"))))
        });
        let said = [
            noted.then_some("meet.recording.notesRequested"),
            (self.state() == "finalizing").then_some("meet.recording.saving"),
            (!on && meeting && !writes).then_some("meet.recording.notesUnavailable"),
        ];
        let said = said.into_iter().flatten();
        let said: Vec<Div> = said.map(|id| div().child(cx.text(id))).collect();
        let lost = self.lost.then(|| cx.text("meet.call.recordingLost"));
        let main = if on {
            let text = if notes {
                "meet.recording.stopNotes"
            } else {
                "meet.recording.stop"
            };
            button("stop-recording", text, !status.stop.allowed, cx)
                .on_click(cx.listener(move |this, _, window, cx| this.stop(notes, window, cx)))
                .named("stop-recording")
        } else {
            let text = if meeting {
                "meet.recording.startNotes"
            } else {
                "meet.recording.start"
            };
            let may = status.start.allowed && (!meeting || writes);
            button("start-recording", text, !may, cx)
                .primary()
                .on_click(cx.listener(|this, _, window, cx| this.ask(None, window, cx)))
                .named("start-recording")
        };
        let why = if on { &status.stop } else { &status.start };
        let why = why.reason.clone().filter(|_| !why.allowed);
        let kept = if drive {
            "meet.recording.drive"
        } else {
            "meet.recording.private"
        };
        let problem = self.doing.problem.clone().or(lost);
        let does = row().flex_wrap().gap(px(8.));
        let main = div().relative().child(main);
        let upgrades = upgrades.map(|button| div().relative().child(button));
        column()
            .gap(px(14.))
            .child(div().child(cx.text(lead)))
            .children(quality)
            .children(said)
            .children(problem.map(|problem| trouble(problem, cx)))
            .child(does.child(main).children(upgrades))
            .children(why.map(|why| quiet(why, cx)))
            .children(asks)
            .child(quiet(cx.text(kept), cx))
            .child(quiet(cx.text("meet.recording.encryption"), cx))
    }
}

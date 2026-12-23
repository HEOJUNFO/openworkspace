//! One passage of a transcript: when it was said, by whom, how sure that is, and the form that corrects it.

use super::{clock_of, files::play, transcript::Speech};
use crate::page::{names::chip as person_chip, parts::link};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement,
    Role, SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use ows_api::transcription::{TranscriptEdit, TranscriptEditInput, transcript_get::Segment};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{chip, column, field, icon_button, quiet, row, symbol, toast_problem},
    pick::{People, Someone},
};

/// A passage that is being corrected.
pub struct Correcting {
    segment: String,
    text: Entity<TextareaState>,
    speaker: Entity<People>,
    busy: bool,
}

impl Speech {
    /// Who a passage is put down to: the person that was confirmed, or whose microphone it came through.
    fn speaker(&self, segment: &Segment, cx: &App) -> SharedString {
        if let Some(id) = &segment.speaker.confirmed_user_id {
            return self.names.read(cx).name(id, cx);
        }
        let endpoint = segment.speaker.endpoint_id.as_ref();
        let tracks = self
            .recording
            .iter()
            .flat_map(|recording| &recording.tracks);
        let mut heard = tracks.filter(|track| track.source == "microphone");
        let of = heard
            .find(|track| track.id == segment.source_track || Some(&track.endpoint) == endpoint);
        match of {
            Some(track) => track.user.name.clone().into(),
            None => {
                let endpoint = endpoint.unwrap_or(&segment.source_track);
                let endpoint = [("endpoint", endpoint.into())];
                cx.text_with("meet.transcript.endpoint", &endpoint)
            }
        }
    }

    /// Whether the passages may be corrected: only in the latest revision.
    fn may_correct(&self) -> bool {
        self.transcript.ready().is_some_and(|transcript| {
            let latest = transcript.latest_revision.unwrap_or(transcript.revision);
            let you = transcript.you.as_ref();
            transcript.state == "ready"
                && transcript.revision == latest
                && you.is_some_and(|you| you.edit == Some(true))
        })
    }

    fn correct(&mut self, segment: &Segment, window: &mut Window, cx: &mut Context<Self>) {
        let words = segment.text.clone();
        let hint = cx.text("meet.transcript.chooseSpeaker");
        let speaker = segment.speaker.confirmed_user_id.clone();
        let speaker = speaker.map(|id| Someone::person(&id, self.names.read(cx).name(&id, cx)));
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 10)
                .default_value(words)
        });
        let speaker = cx.new(|cx| {
            People::new(hint, window, cx)
                .one()
                .having(speaker.into_iter().collect())
        });
        text.update(cx, |text, cx| text.focus(window, cx));
        self.focused = Some(segment.segment_id.clone());
        self.correcting = Some(Correcting {
            segment: segment.segment_id.clone(),
            text,
            speaker,
            busy: false,
        });
        self.list.remeasure();
        cx.notify();
    }

    fn save_correction(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(correcting), Some(transcript)) = (&self.correcting, self.transcript.ready())
        else {
            return;
        };
        let Some(known) = self.segment(&correcting.segment) else {
            return;
        };
        let text = correcting.text.read(cx).value().trim().to_owned();
        let speaker = correcting.speaker.read(cx).ids().pop();
        let input = TranscriptEditInput {
            transcript: transcript.id.clone(),
            expected_revision: transcript.revision,
            segment_id: known.segment_id.clone(),
            text: (text != known.text.trim()).then_some(text.clone()),
            confirmed_user_id: (speaker != known.speaker.confirmed_user_id).then_some(speaker),
        };
        if input.text.is_none() && input.confirmed_user_id.is_none() {
            return self.leave_correction(cx);
        }
        if text.is_empty() {
            return;
        }
        if let Some(correcting) = &mut self.correcting {
            correcting.busy = true;
        }
        cx.call_in::<TranscriptEdit>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => {
                this.leave_correction(cx);
                this.read_latest(cx);
            }
            Err(error) => {
                if let Some(correcting) = &mut this.correcting {
                    correcting.busy = false;
                }
                toast_problem(&error, window, cx);
            }
        });
        cx.notify();
    }

    fn leave_correction(&mut self, cx: &mut Context<Self>) {
        self.correcting = None;
        self.list.remeasure();
        cx.notify();
    }

    pub(super) fn draw_row(
        &mut self,
        at: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(segment) = self.rows.get(at).cloned() else {
            return div().into_any_element();
        };
        let paint = cx.paint();
        let id = segment.segment_id.clone();
        let focused = self.focused.as_ref() == Some(&id);
        let correcting = self.correcting.as_ref().filter(|it| it.segment == id);
        let speaker = self.speaker(&segment, cx);
        let marks = segment.evidence.as_ref().and_then(|it| it.marks.clone());
        let marks = marks.into_iter().flatten().map(|mark| {
            chip(
                cx.text(&format!("meet.transcript.mark.{mark}")),
                paint.warning_container,
                paint.on_warning_container,
            )
        });
        let marks: Vec<_> = marks.collect();
        let words = match correcting {
            Some(correcting) => self.draw_correcting(correcting, cx).into_any_element(),
            None => div().child(segment.text.clone()).into_any_element(),
        };
        let about = (focused && correcting.is_none()).then(|| self.draw_about(&segment, cx));
        div()
            .pb(px(4.))
            .child(
                row()
                    .id(SharedString::from(id.clone()))
                    .role(Role::Button)
                    .aria_label(segment.text.clone())
                    .relative()
                    .items_start()
                    .gap(px(12.))
                    .p(px(8.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .map(|row| {
                        if focused {
                            row.bg(paint.secondary_container)
                        } else {
                            row.hover(|row| row.bg(paint.surface_container))
                        }
                    })
                    .child(quiet(clock_of(segment.start_ms), cx).w(px(52.)).flex_none())
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(3.))
                            .child(
                                row()
                                    .flex_wrap()
                                    .gap(px(8.))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(speaker),
                                    )
                                    .children(marks),
                            )
                            .child(words)
                            .children(about),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.focused.as_ref() != Some(&id) {
                            this.focused = Some(id.clone());
                            this.list.remeasure();
                            cx.notify();
                        }
                    }))
                    .named(format!("passage {at}")),
            )
            .into_any_element()
    }

    /// What is known about a passage, and what can be done with it. Shown for the one that is chosen.
    fn draw_about(&self, segment: &Segment, cx: &mut Context<Self>) -> Div {
        let confirmed = segment.speaker.confirmed_user_id.as_ref().map(|id| {
            row()
                .gap(px(6.))
                .child(quiet(cx.text("meet.transcript.confirmedSpeaker"), cx))
                .child(person_chip(&self.names, id, cx))
        });
        let voice = segment.speaker.label.as_ref().map(|voice| {
            let voice = [("voice", voice.into())];
            quiet(cx.text_with("meet.transcript.estimatedVoice", &voice), cx)
        });
        let evidence = segment.evidence.as_ref().map(|evidence| {
            let model = [("model", (&evidence.model).into())];
            let score = |id: &str, value: Option<f64>| {
                let value = [("value", format!("{:.2}", value?).into())];
                Some(quiet(cx.text_with(id, &value), cx))
            };
            let whisper = evidence.whisper.as_ref();
            let sure = whisper.and_then(|it| score("meet.transcript.avgLogprob", it.avg_logprob));
            let still =
                whisper.and_then(|it| score("meet.transcript.noSpeechProb", it.no_speech_prob));
            column()
                .child(quiet(
                    cx.text_with("meet.transcript.recognitionSource", &model),
                    cx,
                ))
                .children(sure)
                .children(still)
        });
        let plays = self.recording.as_ref().map(|recording| {
            let (recording, segment) = (recording.id.clone(), segment.clone());
            link(
                "play-passage",
                cx.text("meet.detail.playFrom"),
                cx.listener(move |this, _, window, cx| {
                    let Some(transcript) = this.transcript.ready().cloned() else {
                        return;
                    };
                    play(&recording, Some((&transcript, &segment)), window, cx);
                }),
                cx,
            )
            .named("play-passage")
        });
        let corrected = segment.clone();
        let corrects = self.may_correct().then(|| {
            link(
                "correct",
                cx.text("meet.transcript.correct"),
                cx.listener(move |this, _, window, cx| this.correct(&corrected, window, cx)),
                cx,
            )
            .named("correct")
        });
        column()
            .gap(px(4.))
            .pt(px(4.))
            .children(confirmed)
            .children(voice)
            .children(evidence)
            .child(row().gap(px(16.)).children(plays).children(corrects))
    }

    fn draw_correcting(&self, correcting: &Correcting, cx: &mut Context<Self>) -> Div {
        let speaker = &correcting.speaker;
        let clears = (!speaker.read(cx).chosen().is_empty()).then(|| {
            let speaker = speaker.clone();
            icon_button(
                "clear-speaker",
                "person_off",
                cx.text("meet.transcript.clearSpeaker"),
            )
            .on_click(move |_, window, cx| {
                speaker.update(cx, |speaker, cx| speaker.clear(window, cx));
            })
            .named("clear-speaker")
        });
        let unsaid = correcting.text.read(cx).value().trim().is_empty();
        column()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .child(Textarea::new(&correcting.text))
                    .named("words"),
            )
            .child(field(
                cx.text("meet.transcript.confirmedSpeaker"),
                row()
                    .items_start()
                    .gap(px(4.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(speaker.clone())
                            .named("speaker"),
                    )
                    .children(clears),
                cx,
            ))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("save-words")
                            .small()
                            .primary()
                            .icon(symbol("check").size(px(16.)))
                            .label(cx.text("meet.minutes.save"))
                            .loading(correcting.busy)
                            .disabled(unsaid)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.save_correction(window, cx);
                            }))
                            .named("save-words"),
                    )
                    .child(
                        Button::new("leave-words")
                            .small()
                            .outline()
                            .label(cx.text("ui.cancel"))
                            .on_click(cx.listener(|this, _, _, cx| this.leave_correction(cx)))
                            .named("leave-words"),
                    ),
            )
    }
}

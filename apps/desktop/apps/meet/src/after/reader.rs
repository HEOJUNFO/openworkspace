//! A recording, opened: what it is and what can be done with it, over its transcript and its minutes.

use super::{
    Recording, being_made, clock_of,
    files::{label_of, play, playable, save},
    later, leave,
    minutes::Minutes,
    source::{Cited, Found, How, Source, find, find_revision},
    transcript::Speech,
};
use crate::page::{
    Go,
    names::Names,
    parts::{is_narrow, note, trouble},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
};
use ows_api::{
    meet::{MeetingGet, MeetingGetInput},
    minutes::{SummaryGet, SummaryGetInput, summary_get::Summary},
    recording::{
        RecordingDelete, RecordingDeleteInput, RecordingGet, RecordingGetInput, RecordingShare,
        RecordingShareInput,
    },
};
use ows_client::api::Api;
use ows_ui::{
    CallError, Calls, Loaded, Named, Paints, When, Words, Workspace,
    parts::{
        Ask, chip, column, confirm, empty, failed, field, heading, icon_button, main_head,
        menu_item, quiet, row, symbol, toast, toast_problem, waiting,
    },
    pick::{People, choice_button},
};

/// How often a recording that is still being made is looked at.
const PAUSE: u64 = 4;

pub struct Reader {
    source: Source,
    names: Entity<Names>,
    /// The meeting's title, for a recording that has none of its own.
    meeting: Option<String>,
    /// `Ready(None)` for the transcript of a call that was not recorded.
    recording: Loaded<Option<Recording>>,
    /// What the link names is gone, or may not be read.
    gone: Option<&'static str>,
    speech: Option<Entity<Speech>>,
    minutes: Option<Entity<Minutes>>,
    chosen: Option<usize>,
    /// The role a person gets who the recording is shared with.
    role: String,
    focus: FocusHandle,
    /// The next look, while it is being made.
    again: Option<gpui::Task<()>>,
    subscriptions: Vec<Subscription>,
}
impl EventEmitter<Go> for Reader {}

impl Reader {
    pub fn new(
        source: Source,
        names: Entity<Names>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![cx.follow(&["recording."], Self::read_again)];
        let mut this = Self {
            source,
            names,
            meeting: None,
            recording: Loaded::Waiting,
            gone: None,
            speech: None,
            minutes: None,
            chosen: None,
            role: "viewer".into(),
            focus: cx.focus_handle(),
            again: None,
            subscriptions,
        };
        this.open(window, cx);
        this
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.source.clone() {
            Source::Recording { id, cited: None } => {
                let input = RecordingGetInput { recording: id };
                cx.call_in::<RecordingGet>(
                    window,
                    input,
                    |this, answer, window, cx| match answer {
                        Ok(recording) => {
                            this.begin(Some(recording), window, cx)
                                .update(cx, |speech, cx| speech.look(cx));
                        }
                        Err(CallError::Refused(refused)) if refused.code == "not_found" => {
                            this.gone = Some("meet.detail.recordingGone");
                        }
                        Err(error) => this.recording.take(Err(error)),
                    },
                );
            }
            Source::Recording {
                id,
                cited: Some(cited),
            } => {
                // A passage that is gone from it leaves the recording to be read all the same.
                self.seek(cited, Some(id), window, cx);
            }
            Source::Passage(cited) => self.seek(cited, None, window, cx),
            Source::Minutes {
                summary,
                item,
                revision,
                evidence,
            } => {
                let find = move |api: Api| find_point(&api, summary, item, revision, evidence);
                cx.work_in(window, find, move |this, found, window, cx| match found {
                    Some((found, item)) => {
                        this.chosen = Some(item);
                        this.show(found, window, cx);
                    }
                    None => this.gone = Some("meet.minutes.unavailable"),
                });
            }
        }
        cx.notify();
    }

    fn seek(
        &mut self,
        cited: Cited,
        recording: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.work_in(
            window,
            move |api| find(&api, &cited),
            move |this, found, window, cx| match (found, recording) {
                (Some(found), _) => this.show(found, window, cx),
                (None, Some(id)) => {
                    toast(cx.text("meet.transcript.citationUnavailable"), window, cx);
                    this.source = Source::recording(id);
                    this.open(window, cx);
                }
                (None, None) => this.gone = Some("meet.transcript.citationUnavailable"),
            },
        );
    }

    fn show(&mut self, found: Found, window: &mut Window, cx: &mut Context<Self>) {
        let how = (found.how != How::Exact).then_some(found.how);
        self.begin(found.recording, window, cx)
            .update(cx, |speech, cx| {
                speech.show(found.transcript, found.segment, how, cx)
            });
    }

    /// Sets the recording, and makes the part that reads its transcript.
    fn begin(
        &mut self,
        recording: Option<Recording>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Speech> {
        let names = self.names.clone();
        let known = recording.clone();
        let speech = cx.new(|cx| Speech::new(known, names, window, cx));
        let watched = cx.observe(&speech, |this, _, cx| this.follow_transcript(cx));
        self.subscriptions.push(watched);
        self.speech = Some(speech.clone());
        if recording.as_ref().is_some_and(being_made) {
            self.again = Some(later(PAUSE, cx, Self::read_again));
        }
        if let Some(recording) = recording.as_ref().filter(|it| it.title.is_none()) {
            self.read_title(recording, cx);
        }
        self.recording = Loaded::Ready(recording);
        cx.notify();
        speech
    }

    fn read_title(&mut self, recording: &Recording, cx: &mut Context<Self>) {
        let origin = &recording.origin;
        if origin.r#type != concat!("meet", ".meeting") {
            return;
        }
        let input = MeetingGetInput {
            meeting: Some(origin.id.clone()),
            ..Default::default()
        };
        cx.call::<MeetingGet>(input, |this, answer, cx| {
            this.meeting = answer.ok().and_then(|answer| answer.meeting.title);
            cx.notify();
        });
    }

    /// Minutes belong to one revision of a transcript. Another revision has its own.
    fn follow_transcript(&mut self, cx: &mut Context<Self>) {
        let Some(speech) = self.speech.clone() else {
            return;
        };
        let Some(transcript) = speech.read(cx).transcript.ready().cloned() else {
            return;
        };
        if transcript.state != "ready" || !Workspace::of(cx).has("minutes") {
            return;
        }
        let minutes = self.minutes.as_ref();
        if minutes.is_some_and(|minutes| minutes.read(cx).of(&transcript)) {
            return;
        }
        let recording = self.recording.ready().cloned().flatten();
        let (names, chosen) = (self.names.clone(), self.chosen);
        self.minutes = Some(cx.new(|cx| {
            let mut minutes = Minutes::new(recording.as_ref(), &transcript, speech, names, cx);
            minutes.choose(chosen, cx);
            minutes
        }));
        cx.notify();
    }

    /// Reads the recording again after something changed about it. A new revision has a transcript of its own.
    fn read_again(&mut self, cx: &mut Context<Self>) {
        let Some(Some(known)) = self.recording.ready() else {
            return;
        };
        let (id, revision, state) = (known.id.clone(), known.revision, known.state.clone());
        let input = RecordingGetInput { recording: id };
        cx.call::<RecordingGet>(input, move |this, answer, cx| {
            let recording = match answer {
                Ok(recording) => recording,
                Err(CallError::Refused(_)) => {
                    this.gone = Some("meet.detail.recordingGone");
                    return cx.notify();
                }
                Err(_) => return,
            };
            if being_made(&recording) {
                this.again = Some(later(PAUSE, cx, Self::read_again));
            }
            let changed = recording.revision != revision || recording.state != state;
            if let Some(speech) = this.speech.as_ref().filter(|_| changed) {
                speech.update(cx, |speech, cx| {
                    speech.recording = Some(recording.clone());
                    if speech.transcript.ready().is_none() {
                        speech.look(cx);
                    }
                });
            }
            this.recording = Loaded::Ready(Some(recording));
            cx.notify();
        });
    }

    fn delete(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = RecordingDeleteInput { recording: id };
        cx.call_in::<RecordingDelete>(window, input, |_, answer, window, cx| match answer {
            Ok(_) => {
                toast(cx.text("meet.detail.recordingDeleted"), window, cx);
                cx.emit(Go::Back);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn ask_share(&mut self, recording: &Recording, window: &mut Window, cx: &mut Context<Self>) {
        let hint = cx.text("meet.minutes.evidenceEmployee");
        let me = Workspace::of(cx).me.user.id.clone();
        let person = cx.new(|cx| People::new(hint, window, cx).one().without([me]));
        let (this, shown, id) = (cx.entity(), person.clone(), recording.id.clone());
        let drawn = this.clone();
        Ask::new(
            cx.text("meet.detail.shareRecording"),
            cx.text("meet.detail.share"),
        )
        .open(
            move |_, cx| {
                let role = drawn.read(cx).role.clone();
                let roles = [
                    ("viewer", "meet.detail.mayPlay"),
                    ("editor", "meet.detail.mayExport"),
                    ("manager", "meet.detail.mayShare"),
                ];
                let roles = roles.map(|(role, label)| (role.to_owned(), cx.text(label)));
                let set = drawn.clone();
                column()
                    .gap(px(12.))
                    .child(div().relative().child(shown.clone()).named("share-person"))
                    .child(field(
                        cx.text("meet.detail.access"),
                        div().flex().child(choice_button(
                            "share-role",
                            &role,
                            roles.into(),
                            move |role, _, cx| {
                                set.update(cx, |this, cx| {
                                    this.role = role;
                                    cx.notify();
                                });
                            },
                        )),
                        cx,
                    ))
                    .into_any_element()
            },
            move |window, cx| {
                let Some(one) = person.read(cx).chosen().first().cloned() else {
                    return false;
                };
                this.update(cx, |this, cx| {
                    let input = RecordingShareInput {
                        recording: id.clone(),
                        user: one.id,
                        role: this.role.clone(),
                    };
                    cx.call_in::<RecordingShare>(window, input, move |_, answer, window, cx| {
                        match answer {
                            Ok(_) => {
                                let name = [("name", one.name.into())];
                                let said = cx.text_with("meet.detail.sharedWith", &name);
                                toast(said, window, cx);
                            }
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    fn draw_head(&self, recording: Option<&Recording>, cx: &mut Context<Self>) -> Div {
        let title = recording.and_then(|recording| recording.title.clone());
        let title = title.or(self.meeting.clone());
        let title = title.unwrap_or(cx.text("meet.recording.list").into());
        let actions = recording.map(|recording| self.draw_actions(recording, cx));
        main_head(cx)
            .child(
                icon_button("back", "arrow_back", cx.text("meet.recordingFile.back"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Go::Back)))
                    .named("back"),
            )
            .child(div().flex_1().min_w_0().child(heading(title).truncate()))
            .children(actions)
    }

    fn draw_actions(&self, recording: &Recording, cx: &mut Context<Self>) -> Div {
        let objects = playable(recording);
        let id = recording.id.clone();
        let plays = (!objects.is_empty()).then(|| {
            Button::new("play")
                .primary()
                .icon(symbol("open_in_new").size(px(18.)))
                .label(cx.text("meet.detail.play"))
                .on_click(move |_, window, cx| play(&id, None, window, cx))
                .named("play")
        });
        let this = cx.entity();
        let known = recording.clone();
        let saves = (recording.you.export && !objects.is_empty()).then(|| {
            let labelled: Vec<_> = objects
                .iter()
                .map(|object| (object.clone(), label_of(recording, object, cx)))
                .collect();
            div().relative().named("download").child(
                Button::new("download")
                    .icon(symbol("download").size(px(18.)))
                    .label(cx.text("meet.recordingFile.download"))
                    .dropdown_caret(true)
                    .dropdown_menu(move |menu, _, _| {
                        let menu = menu.scrollable(true).max_h(px(360.));
                        labelled.iter().fold(menu, |menu, (object, label)| {
                            let (this, known) = (this.clone(), known.clone());
                            let object = object.clone();
                            let size = ows_ui::when::size(object.size);
                            let icon = if object.media_type.starts_with("audio/") {
                                "graphic_eq"
                            } else {
                                "movie"
                            };
                            menu.item(
                                menu_item(
                                    format!("save {}", object.name),
                                    icon,
                                    format!("{label} · {size}"),
                                )
                                .on_click(move |_, window, cx| {
                                    this.update(cx, |_, cx| save(&known, &object, window, cx));
                                }),
                            )
                        })
                    }),
            )
        });
        let shared = recording.clone();
        let shares = recording.you.share.then(|| {
            icon_button("share", "person_add", cx.text("meet.detail.shareRecording"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask_share(&shared, window, cx);
                }))
                .named("share")
        });
        let (this, id) = (cx.entity(), recording.id.clone());
        let deletes = recording.you.delete.then(|| {
            icon_button("delete", "delete", cx.text("meet.detail.deleteRecording"))
                .on_click(move |_, window, cx| {
                    let (this, id) = (this.clone(), id.clone());
                    confirm(
                        cx.text("meet.detail.deleteRecording"),
                        cx.text("meet.detail.deleteLead"),
                        cx.text("meet.detail.delete"),
                        true,
                        move |window, cx| {
                            this.update(cx, |this, cx| this.delete(id.clone(), window, cx));
                        },
                        window,
                        cx,
                    );
                })
                .named("delete")
        });
        row()
            .flex_none()
            .gap(px(6.))
            .children(plays)
            .children(saves)
            .children(shares)
            .children(deletes)
    }

    fn draw_facts(&self, recording: &Recording, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let (ground, ink) = state_colours(&recording.state, paint);
        let length = recording.timeline.duration_ms.map(clock_of);
        let quality = recording.quality.as_ref();
        let video = recording.tracks.iter().any(|track| track.kind == "video");
        let quality = quality.filter(|_| video).map(|quality| {
            let quality = cx.text(&format!("meet.recording.quality.{quality}"));
            quiet(quality, cx)
        });
        let by = [("name", (&recording.started_by.name).into())];
        let reason = recording
            .reason
            .clone()
            .filter(|_| recording.state == "failed");
        let reason = reason.map(|reason| trouble(reason, cx));
        let partial = (recording.state == "partial")
            .then(|| note("info", cx.text("meet.recording.partial"), cx));
        column()
            .flex_none()
            .gap(px(8.))
            .px(px(16.))
            .py(px(10.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .relative()
                    .flex_wrap()
                    .gap(px(12.))
                    .child(chip(state_text(recording, cx), ground, ink))
                    .child(quiet(cx.long(recording.timeline.started_at), cx))
                    .children(length.map(|length| quiet(length, cx)))
                    .children(quality)
                    .child(quiet(cx.text_with("meet.detail.startedBy", &by), cx))
                    .named("recording-facts"),
            )
            .children(partial)
            .children(reason)
    }
}

pub fn state_text(recording: &Recording, cx: &gpui::App) -> gpui::SharedString {
    cx.text(&format!("meet.recording.state.{}", recording.state))
}

/// What tells the states of a recording apart at a glance.
pub fn state_colours(state: &str, paint: ows_ui::palette::Paint) -> (gpui::Hsla, gpui::Hsla) {
    match state {
        "ready" => (paint.secondary_container, paint.on_secondary_container),
        "partial" => (paint.warning_container, paint.on_warning_container),
        "failed" | "recording" => (paint.error_container, paint.on_error_container),
        _ => (paint.surface_container_high, paint.on_surface_variant),
    }
}

/// Finds the transcript a point of the minutes was drafted from, and the passage of it that is named.
fn find_point(
    api: &Api,
    summary: String,
    item: Option<usize>,
    revision: Option<i64>,
    evidence: Option<usize>,
) -> Option<(Found, usize)> {
    let input = SummaryGetInput { summary };
    let summary: Summary = api.call::<SummaryGet>(&input).ok()?;
    if revision.is_some_and(|revision| revision != summary.revision) {
        return None;
    }
    let item = item?;
    let point = summary.structured_result.get(item)?;
    let segment = match evidence {
        Some(at) => Some(point.evidence.get(at)?.segment_id.clone()),
        None => point.evidence.first().map(|cite| cite.segment_id.clone()),
    };
    let (transcript, revision) = (summary.transcript_ref.id, summary.source_revision);
    Some((find_revision(api, &transcript, revision, segment)?, item))
}

impl Render for Reader {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let known = self.recording.ready().cloned().flatten();
        let head = self.draw_head(known.as_ref().filter(|_| self.gone.is_none()), cx);
        let body: AnyElement = match (&self.recording, self.gone) {
            (_, Some(gone)) => empty("link_off", cx.text(gone), None, cx)
                .relative()
                .named("gone")
                .into_any_element(),
            (Loaded::Waiting, _) => waiting(cx).into_any_element(),
            (Loaded::Failed(error), _) => {
                let again = cx.listener(|this, _, window, cx| this.open(window, cx));
                failed(error, again, cx).into_any_element()
            }
            (Loaded::Ready(_), _) => {
                let line = cx.paint().outline_variant;
                // In a narrow window the minutes stand under what was said.
                let under = is_narrow(window);
                let minutes = self.minutes.clone().map(|minutes| {
                    div()
                        .border_color(line)
                        .when(under, |pane| pane.flex_1().min_h_0().border_t_1())
                        .when(!under, |pane| {
                            pane.w(px(380.)).flex_none().h_full().border_l_1()
                        })
                        .child(minutes)
                });
                let both = if under {
                    column()
                } else {
                    row().items_stretch()
                };
                column()
                    .size_full()
                    .children(known.as_ref().map(|it| self.draw_facts(it, cx)))
                    .child(
                        both.flex_1()
                            .min_h_0()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .h_full()
                                    .children(self.speech.clone()),
                            )
                            .children(minutes),
                    )
                    .into_any_element()
            }
        };
        column()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(leave))
            .size_full()
            .child(head)
            .child(div().flex_1().min_h_0().child(body))
    }
}

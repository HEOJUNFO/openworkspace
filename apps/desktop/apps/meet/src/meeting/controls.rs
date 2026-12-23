//! What the host decides beforehand: who comes in without asking, what is kept of the meeting, and where its minutes
//! go.

use super::Detail;
use crate::page::parts::{link, note, section, switch_line, trouble};
use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use ows_api::{
    chat::conversation_list::Conversation,
    meet::{
        meeting_create::{AutoCapture, Conversation as Conversation2, PostMinutes},
        meeting_get::Meeting,
    },
};
use ows_ui::{
    Loaded, Words, Workspace,
    parts::{column, field},
    pick::choice_button,
};

const ACCESS: [&str; 3] = ["open", "trusted", "restricted"];
const QUALITIES: [&str; 3] = ["standard", "high", "screen_hd"];
const SHARES: [(&str, &str); 2] = [
    ("viewer", "meet.afterMeeting.shareViewer"),
    ("editor", "meet.afterMeeting.shareEditor"),
];

/// What a conversation is called. A direct one has the names of its people.
fn name_of(conversation: &Conversation, cx: &App) -> SharedString {
    if let Some(name) = conversation.name.as_ref().filter(|name| !name.is_empty()) {
        return name.clone().into();
    }
    let me = &Workspace::of(cx).me.user.id;
    let people = conversation.people.as_ref();
    let people = people.or(conversation.avatar_people.as_ref());
    let others = people.into_iter().flatten().filter(|one| one.id != *me);
    let names: Vec<_> = others.map(|one| one.name.clone()).collect();
    if names.is_empty() {
        return cx.text("meet.detail.conversation");
    }
    names.join(&cx.text("meet.detail.comma")).into()
}

impl Detail {
    pub(super) fn draw_controls(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let access = ACCESS.map(|choice| {
            let label = cx.text(&format!("meet.host.access.{choice}"));
            (choice.to_owned(), label)
        });
        column()
            .gap(px(12.))
            .child(section(cx.text("meet.panel.host")))
            .child(field(
                cx.text("meet.host.accessPolicy"),
                div().flex().child(choice_button(
                    "access",
                    &meeting.access,
                    access.into(),
                    move |choice, window, cx| {
                        this.update(cx, |this, cx| {
                            this.change(|input| input.access = Some(choice), window, cx);
                        });
                    },
                )),
                cx,
            ))
            .child(switch_line(
                "guests",
                cx.text("meet.host.allowGuests"),
                None,
                meeting.guests,
                cx.listener(|this, on: &bool, window, cx| {
                    let on = *on;
                    this.change(|input| input.guests = Some(on), window, cx);
                }),
                cx,
            ))
            .child(switch_line(
                "attending",
                cx.text("meet.host.allowAttendingAgents"),
                None,
                meeting.allow_attending_agents,
                cx.listener(|this, on: &bool, window, cx| {
                    let on = *on;
                    this.change(|input| input.allow_attending_agents = Some(on), window, cx);
                }),
                cx,
            ))
            .children(self.draw_notes(meeting, cx))
    }

    /// AI notes and the recording under them. The two are one decision for the host: notes, and with them the video.
    fn draw_notes(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Option<AnyElement> {
        let workspace = Workspace::of(cx);
        if !workspace.has("recording") {
            return None;
        }
        let kept = meeting.auto_capture.clone().unwrap_or_default();
        let notes = kept.notes == Some(true) && kept.notes_audio == Some(true);
        let video = kept.recording == Some(true);
        let writes = workspace.has("minutes") && workspace.has("transcription");
        if !writes {
            // Something set earlier still records. It can be turned off, and nothing can be added to it.
            let text = if video {
                "meet.green.scheduledVideo"
            } else if notes {
                "meet.green.scheduledAudio"
            } else {
                return None;
            };
            return Some(
                column()
                    .gap(px(6.))
                    .child(note("radio_button_checked", cx.text(text), cx))
                    .child(link(
                        "cancel-video",
                        cx.text("meet.green.cancelVideo"),
                        cx.listener(|this, _, window, cx| this.keep(false, false, window, cx)),
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        let hint = if video && notes {
            "meet.green.notesVideo"
        } else {
            "meet.green.notesHint"
        };
        let quality = kept.quality.clone().unwrap_or("standard".into());
        let this = cx.entity();
        let qualities = QUALITIES.map(|choice| {
            let label = cx.text(&format!("meet.recording.quality.{choice}"));
            (choice.to_owned(), label)
        });
        Some(
            column()
                .gap(px(12.))
                .child(switch_line(
                    "notes",
                    cx.text("meet.green.notes"),
                    Some(cx.text(hint)),
                    notes,
                    cx.listener(move |this, on: &bool, window, cx| {
                        this.keep(*on, *on && video, window, cx);
                    }),
                    cx,
                ))
                .children((notes || video).then(|| {
                    switch_line(
                        "video",
                        cx.text("meet.green.video"),
                        Some(cx.text("meet.green.videoHint")),
                        video,
                        cx.listener(move |this, on: &bool, window, cx| {
                            this.keep(notes, *on, window, cx);
                        }),
                        cx,
                    )
                }))
                .children((notes && video).then(|| {
                    field(
                        cx.text("meet.recording.qualityLabel"),
                        div().flex().child(choice_button(
                            "capture-quality",
                            &quality,
                            qualities.into(),
                            move |choice, window, cx| {
                                this.update(cx, |this, cx| {
                                    let kept = AutoCapture {
                                        notes: Some(true),
                                        notes_audio: Some(true),
                                        recording: Some(true),
                                        quality: Some(choice),
                                        ..Default::default()
                                    };
                                    let set = |input: &mut _| set_capture(input, kept);
                                    this.change(set, window, cx);
                                });
                            },
                        )),
                        cx,
                    )
                }))
                .children(
                    (notes && !video)
                        .then(|| note("lock", cx.text("meet.green.recordingAccess"), cx)),
                )
                .children((!notes && video).then(|| {
                    note(
                        "radio_button_checked",
                        cx.text("meet.green.legacyVideo"),
                        cx,
                    )
                }))
                .into_any_element(),
        )
    }

    fn keep(
        &mut self,
        notes: bool,
        video: bool,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let kept = AutoCapture {
            notes: Some(notes),
            notes_audio: Some(notes),
            recording: Some(video),
            ..Default::default()
        };
        self.change(|input| set_capture(input, kept), window, cx);
    }

    /// Where the minutes go once they are written. The host decides it alone.
    pub(super) fn draw_after(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Div {
        let mut after = column().gap(px(12.));
        if !Workspace::of(cx).has("chat") || !Workspace::of(cx).has("minutes") {
            return after;
        }
        let post = meeting.post_minutes.clone().unwrap_or_default();
        let review = post.review_before_post.unwrap_or(true);
        let share = post.share.clone().unwrap_or("viewer".into());
        let linked = meeting.conversation.as_ref().map(|one| one.id.clone());
        let mut choices = vec![(None, cx.text("meet.afterMeeting.noConversation"))];
        let known = self.conversations.ready().into_iter().flatten();
        choices.extend(known.map(|one| (Some(one.id.clone()), name_of(one, cx))));
        if linked.is_some() && !choices.iter().any(|(id, _)| *id == linked) {
            choices.push((linked.clone(), cx.text("meet.detail.conversation")));
        }
        let this = cx.entity();
        after = after
            .child(section(cx.text("meet.afterMeeting.title")))
            .child(field(
                cx.text("meet.afterMeeting.conversation"),
                div().flex().child(choice_button(
                    "post-to",
                    &linked,
                    choices,
                    move |choice: Option<String>, window, cx| {
                        this.update(cx, |this, cx| {
                            this.change(
                                |input| match choice {
                                    Some(id) => {
                                        input.conversation =
                                            Some(Conversation2 { id, thread: None });
                                    }
                                    None => input.clear_conversation = Some(true),
                                },
                                window,
                                cx,
                            );
                        });
                    },
                )),
                cx,
            ));
        if let Loaded::Failed(error) = &self.conversations {
            after = after.child(trouble(cx.problem(error), cx));
        }
        if linked.is_none() {
            return after;
        }
        let kept = share.clone();
        let shares = SHARES.map(|(choice, label)| (choice.to_owned(), cx.text(label)));
        let that = cx.entity();
        after
            .child(switch_line(
                "review",
                cx.text("meet.afterMeeting.reviewBeforePost"),
                Some(cx.text("meet.afterMeeting.reviewHint")),
                review,
                cx.listener(move |this, on: &bool, window, cx| {
                    let post = PostMinutes {
                        review_before_post: Some(*on),
                        share: Some(kept.clone()),
                    };
                    this.change(|input| input.post_minutes = Some(post), window, cx);
                }),
                cx,
            ))
            .child(field(
                cx.text("meet.afterMeeting.shareAccess"),
                div().flex().child(choice_button(
                    "share-access",
                    &share,
                    shares.into(),
                    move |choice, window, cx| {
                        that.update(cx, |this, cx| {
                            let post = PostMinutes {
                                review_before_post: Some(review),
                                share: Some(choice),
                            };
                            this.change(|input| input.post_minutes = Some(post), window, cx);
                        });
                    },
                )),
                cx,
            ))
    }
}

fn set_capture(input: &mut ows_api::meet::MeetingUpdateInput, kept: AutoCapture) {
    input.auto_capture = Some(kept);
}

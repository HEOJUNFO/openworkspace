//! Asking the agent of a space to find times for a meeting. It sees when people are free, never what they do, and posts
//! what it found as a poll.

use crate::{form::Form, wire::Room};
use gpui::{App, Window};
use ows_api::chat;
use ows_ui::{Words, Workspace};

/// How long a meeting can be, in minutes.
const LENGTHS: [i64; 4] = [15, 30, 45, 60];

/// Whether the agent of a conversation arranges meetings for whoever is there.
pub fn arranges(room: &Room) -> bool {
    let agent = room.agent.as_ref();
    room.is_space()
        && agent.is_some_and(|agent| agent.meetings == Some(true))
        && room.encrypted != Some(true)
        && room.allows("post")
}

pub fn ask_meeting(room: &Room, thread: Option<String>, window: &mut Window, cx: &mut App) {
    let me = Workspace::of(cx).me.user.id.clone();
    let people = room.people().iter();
    let people = people.filter(|person| person.external != Some(true));
    let people = people.map(|person| {
        let own = person.id == me;
        let name = if own {
            format!("{} ({})", person.name, cx.text("chat.you"))
        } else {
            person.name.clone()
        };
        // Whoever asks is there.
        (person.id.clone(), name.into(), own)
    });
    let people = people.collect();
    let lengths = LENGTHS.map(|minutes| {
        let label = [("minutes", minutes.into())];
        let label = cx.text_with("chat.meeting.durationOption", &label);
        (minutes.to_string(), label)
    });
    let conversation = room.id.clone();
    Form::new()
        .note(cx.text("chat.meeting.arrangeMeans"))
        .line(
            "meeting-title",
            cx.text("chat.meeting.titleField"),
            "",
            window,
            cx,
        )
        .hint(cx.text("chat.meeting.titlePlaceholder"), window, cx)
        .choice(
            "meeting-length",
            cx.text("chat.meeting.duration"),
            "30",
            lengths.into(),
        )
        .checks("meeting-people", cx.text("chat.meeting.invitees"), people)
        .lines(
            "meeting-agenda",
            cx.text("chat.meeting.agendaField"),
            "",
            window,
            cx,
        )
        .hint(cx.text("chat.meeting.agendaPlaceholder"), window, cx)
        .open(
            cx.text("chat.meeting.arrangeTitle"),
            cx.text("chat.meeting.findTimes"),
            move |form, window, cx| {
                let given = |text: String| Some(text).filter(|text| !text.is_empty());
                let input = chat::MeetingProposeInput {
                    conversation: conversation.clone(),
                    thread: thread.clone(),
                    title: given(form.text("meeting-title", cx)),
                    duration_minutes: form.number("meeting-length", cx),
                    people: Some(form.checked("meeting-people")),
                    agenda: given(form.text("meeting-agenda", cx)),
                    ..Default::default()
                };
                form.send::<chat::MeetingPropose>(input, window, cx, |_, _, _| {});
            },
            window,
            cx,
        );
}

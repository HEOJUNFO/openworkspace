//! What a notice in a conversation says: who came, what it is called now, which agent acts there.

use crate::{
    new::span,
    timeline::Timeline,
    wire::{Notice, NoticeAgent},
};
use gpui::{App, SharedString};
use ows_ui::Words;

/// The name of someone who is in the conversation, or who wrote in it before they left.
fn name_of(id: &str, timeline: &Timeline, cx: &App) -> String {
    let mut people = timeline.room.people().iter();
    let here = people.find(|person| person.id == id);
    let here = here.map(|person| &person.name);
    let left = || {
        timeline
            .posts()
            .map(|post| &post.sender)
            .find(|one| one.id == id)
    };
    let known = here.or_else(|| left().map(|sender| &sender.name));
    known.map_or_else(|| cx.text("chat.someone").to_string(), String::clone)
}

/// An agent's name and whose it is, where the reader knows its person.
fn named(agent: &NoticeAgent, timeline: &Timeline, cx: &App) -> String {
    let whose = match (agent.kind.as_str(), &agent.of) {
        ("space", _) => cx.text("chat.spaceAgent.dedicated"),
        ("organization", _) => cx.text("chat.spaceAgent.organization"),
        (_, Some(of)) if timeline.room.people().iter().any(|person| person.id == *of) => {
            let person = name_of(of, timeline, cx);
            cx.text_with("chat.spaceAgent.of", &[("person", (&person).into())])
        }
        _ => return agent.name.clone(),
    };
    let given = [
        ("agent", (&agent.name).into()),
        ("whose", (&whose.to_string()).into()),
    ];
    cx.text_with("chat.notice.agentName", &given).to_string()
}

/// The text a notice is written with, by what happened. None: something this version does not know.
fn text_of(notice: &Notice) -> Option<&'static str> {
    Some(match notice.kind.as_str() {
        "agent" => match notice.change.as_deref() {
            Some("appointed") => "chat.notice.agentAppointed",
            Some("managed") => "chat.notice.agentManaged",
            Some("mentioned") => "chat.notice.agentMentioned",
            _ if notice.by.is_some() => "chat.notice.agentStoppedBy",
            _ => "chat.notice.agentStopped",
        },
        "created" => "chat.notice.created",
        "added" => "chat.notice.added",
        "removed" => "chat.notice.removed",
        "left" => "chat.notice.left",
        "renamed" => "chat.notice.renamed",
        "space" => "chat.notice.space",
        "guests_off" => "chat.notice.guestsOff",
        "history" if notice.enabled => "chat.notice.historyOn",
        "history" => "chat.notice.historyOff",
        "ephemeral_timer" => "chat.notice.ephemeralTimer",
        "ephemeral_ended" => "chat.notice.ephemeralEnded",
        "avatar" if notice.action.as_deref() == Some("set") => "chat.notice.avatarSet",
        "avatar" => "chat.notice.avatarCleared",
        "call" => "chat.notice.call",
        _ => return None,
    })
}

pub fn said(notice: &Notice, timeline: &Timeline, cx: &App) -> SharedString {
    let Some(text) = text_of(notice) else {
        return cx.text("chat.messageUnavailable");
    };
    let by = notice.by.as_deref().map(|id| name_of(id, timeline, cx));
    let by = by.unwrap_or_default();
    let people: Vec<_> = notice
        .people
        .iter()
        .map(|id| name_of(id, timeline, cx))
        .collect();
    let people = people.join(&cx.text("chat.notice.between"));
    let count = i64::try_from(notice.people.len()).unwrap_or(0);
    let earlier = notice.history.as_ref().map(|earlier| {
        let count = earlier.count.unwrap_or(0);
        let id = format!("chat.history.{}", earlier.mode);
        cx.text_with(&id, &[("count", count.into())]).to_string()
    });
    let agent = notice
        .agent
        .as_ref()
        .map(|agent| named(agent, timeline, cx));
    let reason = notice.reason.as_deref().unwrap_or("other");
    let read = span(notice.read_seconds, cx).to_string();
    let unread = span(notice.unread_seconds, cx).to_string();
    // Where a notice names only one person, it is who did it; otherwise the name is what something is called now.
    let name = notice.name.clone().unwrap_or_else(|| by.clone());
    let given = [
        ("by", (&by).into()),
        ("name", (&name).into()),
        ("people", (&people).into()),
        ("count", count.into()),
        ("history", (&earlier.unwrap_or_default()).into()),
        ("agent", (&agent.unwrap_or_default()).into()),
        ("reason", reason.into()),
        ("read", (&read).into()),
        ("unread", (&unread).into()),
    ];
    cx.text_with(text, &given)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_the_server_writes_has_its_text() {
        let kinds = [
            "agent",
            "created",
            "added",
            "removed",
            "left",
            "renamed",
            "space",
            "guests_off",
            "history",
            "ephemeral_timer",
            "ephemeral_ended",
            "avatar",
            "call",
        ];
        for kind in kinds {
            let notice = Notice {
                kind: kind.to_owned(),
                ..Notice::default()
            };
            assert!(text_of(&notice).is_some(), "{kind}");
        }
        let later = Notice {
            kind: "something new".to_owned(),
            ..Notice::default()
        };
        assert!(text_of(&later).is_none());
    }
}

//! What a meeting is: when, who, where its link leads, and what follows it.

use super::{
    Detail,
    agents::Agents,
    guests::{External, GuestLink},
};
use crate::{
    call::At,
    home::{
        Home,
        list::{event_of, own_time},
    },
    join::join,
    page::{
        meetings::{address_of, end_of, hosts, start_of},
        parts::{copy, fact, link, note},
    },
};
use gpui::{
    AppContext, Context, Div, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use gpui_component::Disableable;
use gpui_component::button::{Button, ButtonVariants};
use ows_api::meet::meeting_get::{Lobby, Meeting};
use ows_ui::{
    Named, Route, When, Words, Workspace, open,
    parts::{column, icon_button, quiet, row, symbol},
    people::person,
};

/// What a repeating meeting's rule says, in words, where the rule is one of the plain ones.
fn repeats(rule: &str) -> &'static str {
    let part = |name: &str| rule.split(';').find_map(|part| part.strip_prefix(name));
    match part("FREQ=") {
        _ if part("INTERVAL=").is_some_and(|every| every != "1") => "meet.detail.repeats",
        Some("DAILY") => "meet.detail.daily",
        Some("WEEKLY") => "meet.detail.weekly",
        Some("MONTHLY") => "meet.detail.monthly",
        Some("YEARLY") => "meet.detail.yearly",
        _ => "meet.detail.repeats",
    }
}

impl Detail {
    pub(super) fn draw_about(
        &mut self,
        meeting: &Meeting,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let host = hosts(meeting);
        if host && self.guests.is_none() {
            let link = cx.new(|cx| GuestLink::new(meeting, cx));
            let external = cx.new(|cx| External::new(meeting, window, cx));
            self.guests = Some((link, external));
        }
        if self.agents.is_none() {
            self.agents = Some(cx.new(|cx| Agents::new(meeting, window, cx)));
        }
        column()
            .gap(px(18.))
            .child(self.draw_join(meeting, cx))
            .child(self.draw_when(meeting, cx))
            .child(self.draw_joining(meeting, cx))
            .child(self.draw_people(meeting, cx))
            .children(self.guests.as_ref().map(|(_, external)| external.clone()))
            .child(self.files.clone())
            .children(host.then(|| self.draw_controls(meeting, cx)))
            .children(self.guests.as_ref().map(|(link, _)| link.clone()))
            .children((meeting.you == "host").then(|| self.draw_after(meeting, cx)))
            .children(self.agents.clone())
    }

    fn draw_join(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Div {
        let at = At::Meeting(meeting.code.clone());
        let on = Home::calls_on(cx);
        let here = match &meeting.lobby {
            Some(lobby) if !lobby.people.is_empty() => Some(draw_lobby(lobby, cx)),
            _ if meeting.call.is_some() => {
                Some(row().child(quiet(cx.text("meet.green.inProgress"), cx)))
            }
            _ => None,
        };
        column()
            .gap(px(10.))
            .child(
                Button::new("join-meeting")
                    .primary()
                    .icon(symbol("videocam").size(px(18.)))
                    .label(cx.text("meet.home.joinNow"))
                    .disabled(!on)
                    .on_click(move |_, window, cx| join(&at, window, cx))
                    .named("join-meeting"),
            )
            .children(here)
    }

    fn draw_when(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Div {
        let clock = cx.clock().clone();
        let when: SharedString = match (start_of(meeting), end_of(meeting)) {
            (Some(start), Some(end)) => clock.span(start, end).into(),
            (Some(start), None) => clock.long(start).into(),
            _ => cx.text("meet.home.anytime"),
        };
        let own = own_time(meeting, &clock).map(|own| {
            let zone = [("zone", (&meeting.time_zone).into())];
            let said = cx.text_with("meet.home.ownZone", &zone);
            quiet(format!("{own} · {said}"), cx)
        });
        let again = meeting
            .recurrence
            .as_deref()
            .map(|rule| quiet(cx.text(repeats(rule)), cx));
        let label = if hosts(meeting) {
            "meet.home.manageSchedule"
        } else {
            "meet.home.viewInvitation"
        };
        let event = event_of(meeting, &clock).map(|event| {
            row().child(
                link(
                    "event",
                    cx.text(label),
                    move |_, window, cx| open(event.clone(), window, cx),
                    cx,
                )
                .named("event"),
            )
        });
        fact(
            "schedule",
            column()
                .gap(px(3.))
                .child(when)
                .children(own)
                .children(again)
                .children(event),
            cx,
        )
    }

    fn draw_joining(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Div {
        let address = address_of(meeting, cx);
        let code = meeting.code.clone();
        let code_line = [("code", (&code).into())];
        let (copied, whole) = (code.clone(), address.clone());
        let languages = meeting.languages.as_ref().map(|languages| {
            let captions = languages.caption.as_ref().map(|language| {
                let language = [("language", language.into())];
                quiet(cx.text_with("meet.detail.captions", &language), cx)
            });
            let spoken = languages.transcription.as_ref().map(|language| {
                let language = [("language", language.into())];
                quiet(cx.text_with("meet.detail.transcription", &language), cx)
            });
            column().children(captions).children(spoken)
        });
        let conversation = meeting
            .conversation
            .as_ref()
            .filter(|_| Workspace::of(cx).has("chat"))
            .map(|conversation| {
                let route = Route::of(["chat", &conversation.id]);
                fact(
                    "chat_bubble",
                    link(
                        "conversation",
                        cx.text("meet.afterMeeting.openConversation"),
                        move |_, window, cx| open(route.clone(), window, cx),
                        cx,
                    )
                    .named("conversation"),
                    cx,
                )
            });
        column()
            .gap(px(12.))
            .child(fact(
                "link",
                row()
                    .gap(px(4.))
                    .child(div().flex_1().min_w_0().truncate().child(address))
                    .child(
                        icon_button("copy-link", "content_copy", cx.text("meet.home.copyLink"))
                            .on_click(move |_, window, cx| copy(whole.clone(), window, cx))
                            .named("copy-link"),
                    ),
                cx,
            ))
            .child(fact(
                "keyboard",
                row()
                    .gap(px(4.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(cx.text_with("meet.detail.code", &code_line)),
                    )
                    .child(
                        icon_button("copy-code", "content_copy", cx.text("meet.home.copyCode"))
                            .on_click(move |_, window, cx| copy(copied.clone(), window, cx))
                            .named("copy-code"),
                    ),
                cx,
            ))
            .children(languages)
            .children(conversation)
            .children(self.draw_kept(meeting, cx))
    }

    /// What will be kept of the meeting, for those who do not decide it.
    fn draw_kept(&self, meeting: &Meeting, cx: &mut Context<Self>) -> Option<Div> {
        let kept = meeting.auto_capture.as_ref()?;
        let on = |choice: Option<bool>| choice == Some(true);
        let notes = on(kept.notes) && on(kept.notes_audio);
        let text = match (notes, on(kept.recording)) {
            _ if hosts(meeting) => return None,
            (true, true) => "meet.green.bothHint",
            (true, false) => "meet.detail.notesHint",
            (false, true) => "meet.green.legacyVideo",
            (false, false) => return None,
        };
        Some(note("radio_button_checked", cx.text(text), cx))
    }
}

/// Who is in the call now.
fn draw_lobby(lobby: &Lobby, cx: &mut Context<Detail>) -> Div {
    let more = lobby.count - lobby.people.len() as i64;
    let mut names: Vec<_> = lobby.people.iter().map(|one| one.name.clone()).collect();
    if more > 0 {
        let count = [("count", more.into())];
        names.push(if more == 1 {
            cx.text("meet.green.oneMore").to_string()
        } else {
            cx.text_with("meet.green.more", &count).to_string()
        });
    }
    let id = if lobby.count == 1 {
        "meet.green.presentOne"
    } else {
        "meet.green.presentMany"
    };
    let joined = names.join(&cx.text("meet.detail.comma"));
    let faces = lobby.people.iter().map(|one| {
        let (id, name) = (one.id.clone(), one.name.clone());
        person(&id, name, one.picture.clone(), 26., cx).into_any_element()
    });
    let faces: Vec<_> = faces.collect();
    row()
        .gap(px(6.))
        .children(faces)
        .child(quiet(cx.text_with(id, &[("names", joined.into())]), cx))
}

#[cfg(test)]
mod tests {
    use super::repeats;

    #[test]
    fn plain_rules_are_said_in_words() {
        assert_eq!(repeats("FREQ=WEEKLY"), "meet.detail.weekly");
        assert_eq!(repeats("FREQ=DAILY;INTERVAL=1"), "meet.detail.daily");
        assert_eq!(repeats("FREQ=WEEKLY;INTERVAL=2"), "meet.detail.repeats");
        assert_eq!(repeats("BYDAY=MO"), "meet.detail.repeats");
    }
}

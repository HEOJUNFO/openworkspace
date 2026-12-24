//! What changes a conversation as a whole: who is in it, its settings, its cover, and leaving or deleting it.

use crate::{
    Chat,
    form::Form,
    new::{from_outside, open_room, people_field, timers},
    wire::{As, ChangeRoom, HistoryRule, Room},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::{App, Context, SharedString, Window};
use ows_api::chat;
use ows_ui::{
    Answer, Calls, Words, files,
    parts::{confirm, toast, toast_problem},
};

/// The largest cover the workspace takes, and what it may be.
const COVER: u64 = 2 * 1024 * 1024;

/// The names of the two fields that ask how much may be read.
fn history_fields(guests: bool) -> (&'static str, &'static str) {
    if guests {
        ("guest-history", "guest-history-count")
    } else {
        ("history", "history-count")
    }
}

/// Asks how much of what was said before they may read, while those the rule is for are chosen.
fn ask_history(
    form: Form,
    offers: &HistoryRule,
    guests: bool,
    window: &mut Window,
    cx: &mut App,
) -> Form {
    let choice = |mode: &String| {
        let label = match mode.as_str() {
            "all" => cx.text("chat.historyChoice.all"),
            "last" => cx.text("chat.historyChoice.last"),
            _ => cx.text("chat.historyChoice.none"),
        };
        (mode.clone(), label)
    };
    let choices = offers.offers.iter().map(choice).collect();
    let most = cx.text_with("chat.historyMax", &[("count", offers.max_count.into())]);
    let (name, count) = history_fields(guests);
    let shown = move |form: &Form, cx: &App| from_outside(form, cx) == guests;
    let last = move |form: &Form, cx: &App| shown(form, cx) && form.text(name, cx) == "last";
    let question = cx.text("chat.historyQuestion");
    let label = cx.text("chat.historyCount");
    let form = form
        .choice(name, question, &offers.mode, choices)
        .only_if(shown)
        .line(count, label, &offers.count.to_string(), window, cx)
        .only_if(last)
        .note(most)
        .only_if(last);
    if offers.locked {
        form.note(cx.text("chat.historyLocked")).only_if(shown)
    } else {
        form
    }
}

/// Asks whom to add, and how much of what was said before they may read.
pub fn ask_people(room: &Room, window: &mut Window, cx: &mut App) {
    let here = room
        .people()
        .iter()
        .map(|person| person.id.clone())
        .collect();
    let people = people_field(here, room.allows("addGuests"), window, cx);
    let mut form = Form::new()
        .people("people", cx.text("chat.addPeople"), people)
        .note(cx.text("chat.addingGuests"))
        .only_if(from_outside);
    // What members and what guests may be shown of it are rules of their own.
    let said = room.last_at() > room.created_at.unwrap_or(0);
    let history = room.history.clone().filter(|_| said).unwrap_or_default();
    let asks =
        |offers: &Option<HistoryRule>| offers.as_ref().is_some_and(|one| !one.offers.is_empty());
    let asked = (asks(&history.member), asks(&history.guest));
    for (offers, guests) in [(history.member, false), (history.guest, true)] {
        if let Some(offers) = offers.filter(|offers| !offers.offers.is_empty()) {
            form = ask_history(form, &offers, guests, window, cx);
        }
    }
    let id = room.id.clone();
    form.open(
        cx.text("chat.addPeople"),
        cx.text("chat.addButton"),
        move |form, window, cx| {
            let chosen = form.chosen("people", cx);
            if chosen.is_empty() {
                return;
            }
            let guests = from_outside(form, cx);
            let history = if guests { asked.1 } else { asked.0 };
            let history = history.then(|| {
                let (name, count) = history_fields(guests);
                let mode = form.text(name, cx);
                let count = form.number(count, cx).filter(|_| mode == "last");
                chat::member_add::History { mode, count }
            });
            let conversation = id.clone();
            form.expand(chosen, window, cx, move |form, people, window, cx| {
                let input = chat::MemberAddInput {
                    conversation,
                    people,
                    history,
                };
                form.send::<chat::MemberAdd>(input, window, cx, |added, window, cx| {
                    let invited = added.invited.map_or(0, |invited| invited.len());
                    if invited > 0 {
                        let count = i64::try_from(invited).unwrap_or(0);
                        toast(
                            cx.text_with("chat.invitedCount", &[("count", count.into())]),
                            window,
                            cx,
                        );
                    }
                });
            });
        },
        window,
        cx,
    );
}

impl Chat {
    /// Reads the conversation again where it is shown.
    fn changed(&mut self, room: &str, cx: &mut Context<Self>) {
        self.book.update(cx, |book, cx| book.again(room, cx));
        cx.notify();
    }
    fn heed<T>(
        &mut self,
        room: &str,
        answer: Answer<T>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ok = answer.is_ok();
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
        self.changed(room, cx);
        ok
    }

    pub fn add_people(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        ask_people(room, window, cx);
    }

    /// A space's name, description and rules. What the person may not change says why.
    pub fn space_settings(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let (rename, change) = (
            room.may("rename", cx).err(),
            room.may("changeSettings", cx).err(),
        );
        let history = room.may("toggleHistory", cx).err();
        let own = room.settings.clone().unwrap_or_default();
        let name = room.name.clone().unwrap_or_default();
        let about = room.description.clone().unwrap_or_default();
        let guests = room.allows_guests == Some(true);
        let plain = room.encrypted != Some(true);
        let discoverable = room.discoverable == Some(true);
        let told = room.history_enabled != Some(false);
        let mut form = Form::new()
            .line("space-name", cx.text("chat.spaceName"), &name, window, cx)
            .line(
                "space-about",
                cx.text("chat.spaceDescription"),
                &about,
                window,
                cx,
            )
            .switch(
                "members-add",
                cx.text("chat.membersMayAdd"),
                own.members_may_add == Some(true),
                None,
                change.clone(),
            )
            .switch(
                "everyone",
                cx.text("chat.membersMentionAll"),
                own.everyone.as_deref() == Some("members"),
                None,
                change.clone(),
            );
        if plain {
            form = form.switch(
                "secretaries",
                cx.text("chat.secretary.allow"),
                own.personal_secretaries == Some(true),
                None,
                change.clone(),
            );
        }
        form = form.switch(
            "agent-answers",
            cx.text("chat.spaceQuestion.allowMessages"),
            own.agent_message_answers == Some(true),
            None,
            change.clone(),
        );
        if plain && !guests {
            form = form.switch(
                "topics",
                cx.text("chat.spaceQuestion.extractTopics"),
                own.knowledge_topics == Some(true),
                None,
                change.clone(),
            );
        }
        let no_guests = guests.then(|| cx.text("chat.discoverableNoGuests"));
        let form = form
            .switch(
                "space-open",
                cx.text("chat.discoverable"),
                discoverable,
                Some(cx.text("chat.discoverableMeans")),
                no_guests.or_else(|| change.clone()),
            )
            .switch(
                "join-approval",
                cx.text("chat.joinApproval"),
                own.join_approval == Some(true),
                Some(cx.text("chat.joinApprovalMeans")),
                change.clone(),
            )
            .only_if(|form, _| form.is("space-open"))
            .switch(
                "keep-history",
                cx.text("chat.history.setting"),
                told,
                Some(cx.text("chat.history.settingMeans")),
                history.clone(),
            );
        let (view, id) = (cx.entity(), room.id.clone());
        form.open(
            cx.text("chat.spaceSettings"),
            cx.text("chat.save"),
            move |form, window, cx| {
                let entered = form.text("space-name", cx);
                let on = |name: &str| Some(form.is(name));
                let settings = chat::conversation_update::Settings {
                    members_may_add: on("members-add"),
                    everyone: Some(
                        if form.is("everyone") {
                            "members"
                        } else {
                            "managers"
                        }
                        .into(),
                    ),
                    personal_secretaries: plain.then(|| form.is("secretaries")),
                    agent_message_answers: on("agent-answers"),
                    knowledge_topics: (plain && !guests).then(|| form.is("topics")),
                    join_approval: Some(form.is("space-open") && form.is("join-approval")),
                };
                let may = change.is_none();
                let input = chat::ConversationUpdateInput {
                    conversation: id.clone(),
                    name: Some(entered).filter(|entered| rename.is_none() && *entered != name),
                    description: may.then(|| form.text("space-about", cx)),
                    settings: may.then_some(settings),
                    discoverable: may.then(|| form.is("space-open")),
                    ..Default::default()
                };
                let changes = may || input.name.is_some();
                let keep = form.is("keep-history");
                let turn = history.is_none() && keep != told;
                let (view, room) = (view.clone(), id.clone());
                form.run(
                    window,
                    cx,
                    move |api| {
                        if changes {
                            api.call::<ChangeRoom>(&input)?;
                        }
                        if turn {
                            type Turn = As<chat::ConversationHistorySet, Room>;
                            api.call::<Turn>(&chat::ConversationHistorySetInput {
                                conversation: input.conversation.clone(),
                                history_enabled: keep,
                            })?;
                        }
                        Ok(())
                    },
                    move |(), _, cx| view.update(cx, |this, cx| this.changed(&room, cx)),
                );
            },
            window,
            cx,
        );
    }

    pub fn turn_history(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        type Turn = As<chat::ConversationHistorySet, Room>;
        let input = chat::ConversationHistorySetInput {
            conversation: room.id.clone(),
            history_enabled: room.history_enabled == Some(false),
        };
        let id = room.id.clone();
        cx.call_in::<Turn>(window, input, move |this, answer, window, cx| {
            this.heed(&id, answer, window, cx);
        });
    }

    pub fn choose_cover(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let id = room.id.clone();
        files::choose(false, window, cx, move |_, paths, window, cx| {
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let kind = ows_client::transfer::media_type(&path.to_string_lossy());
            if !matches!(kind, Some("image/png" | "image/jpeg" | "image/webp")) {
                return toast(cx.text("chat.cover.invalidType"), window, cx);
            }
            if std::fs::metadata(&path).is_ok_and(|file| file.len() > COVER) {
                return toast(cx.text("chat.cover.tooLarge"), window, cx);
            }
            let Ok(bytes) = std::fs::read(&path) else {
                return toast(cx.text("chat.cover.unreadable"), window, cx);
            };
            type Cover = As<chat::ConversationAvatarSet, Room>;
            let input = chat::ConversationAvatarSetInput {
                conversation: id.clone(),
                content: STANDARD.encode(bytes),
            };
            cx.call_in::<Cover>(window, input, move |this, answer, window, cx| {
                this.heed(&id, answer, window, cx);
            });
        });
    }
    pub fn clear_cover(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        type Clear = As<chat::ConversationAvatarClear, Room>;
        let conversation = room.id.clone();
        let id = conversation.clone();
        let input = chat::ConversationAvatarClearInput { conversation };
        cx.call_in::<Clear>(window, input, move |this, answer, window, cx| {
            this.heed(&id, answer, window, cx);
        });
    }

    /// Turns a group into a space, which has a name, managers and settings.
    pub fn make_space(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let name = room.name(cx);
        let form = Form::new().note(cx.text("chat.makeSpaceText")).line(
            "space-name",
            cx.text("chat.spaceName"),
            &name,
            window,
            cx,
        );
        let (id, view) = (room.id.clone(), cx.entity());
        form.open(
            cx.text("chat.makeSpace"),
            cx.text("chat.makeSpace"),
            move |form, window, cx| {
                let name = form.text("space-name", cx);
                if name.is_empty() {
                    return;
                }
                let input = chat::ConversationUpdateInput {
                    conversation: id.clone(),
                    space: Some(true),
                    name: Some(name),
                    ..Default::default()
                };
                let (view, id) = (view.clone(), id.clone());
                form.send::<ChangeRoom>(input, window, cx, move |_, _, cx| {
                    view.update(cx, |this, cx| this.changed(&id, cx));
                });
            },
            window,
            cx,
        );
    }

    /// Asks first, then does something that ends what the person has of a conversation.
    fn ask_first(
        &mut self,
        words: [SharedString; 3],
        then: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity();
        let [title, lead, action] = words;
        let then = move |window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| then(this, window, cx));
        };
        confirm(title, lead, action, true, then, window, cx);
    }

    pub fn ask_leave(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let name = room.name(cx).to_string();
        let title = cx.text_with("chat.leaveTitle", &[("name", (&name).into())]);
        let words = [title, cx.text("chat.leaveText"), cx.text("chat.leave")];
        let id = room.id.clone();
        let leave = move |_: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            let (conversation, id) = (id.clone(), id.clone());
            let input = chat::ConversationLeaveInput { conversation };
            cx.call_in::<chat::ConversationLeave>(
                window,
                input,
                move |this, answer, window, cx| {
                    if this.heed(&id, answer, window, cx) {
                        this.leave_place(&id, window, cx);
                    }
                },
            );
        };
        self.ask_first(words, leave, window, cx);
    }
    pub fn ask_delete(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let name = room.name(cx).to_string();
        let title = cx.text_with("chat.deleteTitle", &[("name", (&name).into())]);
        let words = [
            title,
            cx.text("chat.deleteText"),
            cx.text("chat.deleteSpace"),
        ];
        let id = room.id.clone();
        let delete = move |_: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            let (conversation, id) = (id.clone(), id.clone());
            let input = chat::ConversationDeleteInput { conversation };
            cx.call_in::<chat::ConversationDelete>(
                window,
                input,
                move |this, answer, window, cx| {
                    if this.heed(&id, answer, window, cx) {
                        this.leave_place(&id, window, cx);
                    }
                },
            );
        };
        self.ask_first(words, delete, window, cx);
    }
    /// Clears one's own history; the others keep theirs.
    pub fn ask_clear(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let name = room.name(cx).to_string();
        let title = cx.text_with("chat.clearHistory.title", &[("name", (&name).into())]);
        let words = [
            title,
            cx.text("chat.clearHistory.text"),
            cx.text("chat.clearHistory.confirm"),
        ];
        let id = room.id.clone();
        let clear = move |_: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            let id = id.clone();
            let input = chat::ConversationClearInput {
                conversation: id.clone(),
                hide: None,
            };
            cx.call_in::<chat::ConversationClear>(
                window,
                input,
                move |this, answer, window, cx| {
                    if this.heed(&id, answer, window, cx) {
                        this.open_again(window, cx);
                    }
                },
            );
        };
        self.ask_first(words, clear, window, cx);
    }

    pub fn ask_end(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let name = room.name(cx).to_string();
        let lead = cx.text_with("chat.ephemeral.endText", &[("name", (&name).into())]);
        let words = [
            cx.text("chat.ephemeral.endTitle"),
            lead,
            cx.text("chat.ephemeral.endAction"),
        ];
        let id = room.id.clone();
        let end = move |_: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            let (conversation, id) = (id.clone(), id.clone());
            let input = chat::EphemeralEndInput { conversation };
            cx.call_in::<chat::EphemeralEnd>(window, input, move |this, answer, window, cx| {
                if this.heed(&id, answer, window, cx) {
                    open_room(&id, window, cx);
                    this.open_again(window, cx);
                }
            });
        };
        self.ask_first(words, end, window, cx);
    }
    pub fn ask_timers(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let limits = self.book.read(cx).status.ephemeral.clone();
        let (Some(limits), Some(now)) = (limits, room.ephemeral.clone()) else {
            return;
        };
        let now = Some((now.read_seconds, now.unread_seconds));
        let form = Form::new().note(cx.text("chat.ephemeral.timersNote"));
        let form = timers(form, &limits, now, window, cx);
        let (id, view) = (room.id.clone(), cx.entity());
        form.open(
            cx.text("chat.ephemeral.timersTitle"),
            cx.text("chat.save"),
            move |form, window, cx| {
                let read = form.number("read-seconds", cx);
                let (Some(read), Some(unread)) = (read, form.number("unread-seconds", cx)) else {
                    return;
                };
                let input = chat::EphemeralTimerSetInput {
                    conversation: id.clone(),
                    read_seconds: read,
                    unread_seconds: unread,
                };
                type Set = As<chat::EphemeralTimerSet, Room>;
                let (view, id) = (view.clone(), id.clone());
                form.send::<Set>(input, window, cx, move |_, _, cx| {
                    view.update(cx, |this, cx| this.changed(&id, cx));
                });
            },
            window,
            cx,
        );
    }
}

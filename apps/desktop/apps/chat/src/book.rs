//! What every part of the chat shares: the conversations, the person's own settings, their sections and invitations.
//! It is read once, kept for the next start, and follows what changes.

use crate::{
    secretary::{self, Prepared},
    wire::{ListRooms, Room},
};
use gpui::{Context, Subscription, Task, Window};
use ows_api::{chat, translation};
use ows_ui::{Answer, Calls, Loaded, News, Workspace, parts::toast_problem};
use serde_json::json;
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

/// Where the choice of section is kept on this computer.
const GROUPS: &str = "chat.groups";

pub struct Book {
    pub rooms: Loaded<Vec<Room>>,
    pub status: chat::StatusGetOutput,
    /// The workspace has no message server, so nobody writes to anybody here.
    pub absent: bool,
    pub settings: chat::PreferenceUpdateOutput,
    pub sections: Vec<chat::section_list::Section>,
    pub invitations: Vec<chat::invitation_list::Invitation>,
    pub agents: Vec<chat::agent_home::Space>,
    /// The organization's own emoji, by name.
    pub emoji: Vec<String>,
    /// What the person's own secretary wrote for them to send or discard.
    pub prepared: Vec<Prepared>,
    /// Whether messages can be translated, and whether that happens by itself.
    pub translation: Option<translation::StatusGetOutput>,
    /// Whether one may write to people outside the organization, and have them in spaces.
    pub guests: bool,
    pub guest_spaces: bool,
    /// Conversations the person keeps under the other one of the two sections the chat has itself, on this computer.
    groups: HashMap<String, String>,
    /// Conversations something happened in since they were read.
    changed: HashSet<String>,
    whole: bool,
    reading: Option<Task<()>>,
    _live: Subscription,
}

impl Book {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let live = cx.subscribe(&Workspace::hub(cx), |this, _, news, cx| this.hear(news, cx));
        let mut this = Self {
            rooms: Loaded::Waiting,
            status: chat::StatusGetOutput::default(),
            absent: false,
            settings: chat::PreferenceUpdateOutput::default(),
            sections: vec![],
            invitations: vec![],
            agents: vec![],
            emoji: vec![],
            prepared: vec![],
            translation: None,
            guests: false,
            guest_spaces: false,
            groups: Workspace::of(cx).store.choice(GROUPS).unwrap_or_default(),
            changed: HashSet::new(),
            whole: false,
            reading: None,
            _live: live,
        };
        this.read(cx);
        this
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<ListRooms>(
            "",
            chat::ConversationListInput::default(),
            |this, rooms, _| {
                this.rooms.take(rooms);
            },
        );
        cx.read::<chat::StatusGet>("", chat::StatusGetInput {}, |this, status, _| {
            if let Ok(status) = status {
                this.absent = !status.configured;
                this.status = status;
            }
        });
        self.read_settings(cx);
        self.read_sections(cx);
        self.read_invitations(cx);
        self.read_emoji(cx);
        self.read_prepared(cx);
        self.read_policy(cx);
        self.read_translation(cx);
        cx.read::<chat::AgentHome>("", chat::AgentHomeInput {}, |this, home, _| {
            this.agents = home.map(|home| home.spaces).unwrap_or_default();
        });
    }
    fn read_settings(&mut self, cx: &mut Context<Self>) {
        let input = chat::PreferenceUpdateInput::default();
        cx.call::<chat::PreferenceUpdate>(input, |this, settings, _| {
            if let Ok(settings) = settings {
                this.settings = settings;
            }
        });
    }
    pub fn read_sections(&mut self, cx: &mut Context<Self>) {
        cx.read::<chat::SectionList>("", chat::SectionListInput {}, |this, sections, _| {
            this.sections = sections.unwrap_or_default();
            this.sections.sort_by_key(|section| section.position);
        });
    }
    pub fn read_translation(&mut self, cx: &mut Context<Self>) {
        let input = translation::StatusGetInput::default();
        cx.call::<translation::StatusGet>(input, |this, status, cx| {
            this.translation = status.ok();
            cx.notify();
        });
    }
    /// What the organization lets its people do with others from outside.
    fn read_policy(&mut self, cx: &mut Context<Self>) {
        cx.work(
            |api| api.call_value("admin.setting.list", &json!({ "scope": "user" })),
            |this, settings, cx| {
                let settings = settings.unwrap_or_default();
                let allows = |key: &str| {
                    let mut settings = settings.as_array().into_iter().flatten();
                    let setting = settings.find(|setting| setting["key"] == key);
                    let value = setting.and_then(|setting| setting["effective"]["value"].as_str());
                    value.is_some_and(|value| value != "off")
                };
                this.guests = allows("chat.externalMessaging");
                this.guest_spaces = allows("chat.externalSpaces");
                cx.notify();
            },
        );
    }
    pub fn read_invitations(&mut self, cx: &mut Context<Self>) {
        cx.call::<chat::InvitationList>(chat::InvitationListInput {}, |this, invitations, _| {
            this.invitations = invitations.unwrap_or_default();
            this.invitations
                .retain(|invitation| invitation.state == "pending");
        });
    }
    fn read_emoji(&mut self, cx: &mut Context<Self>) {
        cx.call::<chat::EmojiList>(chat::EmojiListInput {}, |this, emoji, _| {
            let items = emoji.map(|emoji| emoji.items).unwrap_or_default();
            let usable = items.into_iter().filter(|item| item.status == "approved");
            this.emoji = usable.map(|item| item.name).collect();
        });
    }

    pub fn read_prepared(&mut self, cx: &mut Context<Self>) {
        let me = Workspace::of(cx).me.user.id.clone();
        cx.work(
            move |api| secretary::prepared(&api, &me),
            |this, drafts, cx| {
                this.prepared = drafts.unwrap_or_default();
                cx.notify();
            },
        );
    }

    fn hear(&mut self, news: &News, cx: &mut Context<Self>) {
        let event = match news {
            News::Event(event) => event,
            News::Reread => return self.read(cx),
            _ => return,
        };
        if event.kind.starts_with("workspace.request.") {
            return self.read_prepared(cx);
        }
        let Some(kind) = event.kind.strip_prefix("chat.") else {
            return;
        };
        if kind.starts_with("section.") {
            self.read_sections(cx);
        } else if kind.starts_with("invitation.") {
            self.read_invitations(cx);
        } else if kind.starts_with("emoji.") {
            self.read_emoji(cx);
        } else if kind == "preference.changed" || kind == "policy.changed" {
            self.read_settings(cx);
        }
        match event
            .data
            .get("conversation")
            .and_then(|room| room.as_str())
        {
            Some(room) => _ = self.changed.insert(room.to_owned()),
            None if kind.starts_with("membership.") => self.whole = true,
            None => return,
        }
        if self.reading.is_none() {
            self.reading = Some(cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                this.update(cx, Self::catch_up).ok();
            }));
        }
    }

    /// Reads the conversations something happened in. One that is not among the answers is no longer the person's.
    fn catch_up(&mut self, cx: &mut Context<Self>) {
        self.reading = None;
        if std::mem::take(&mut self.whole) || self.changed.len() > 50 {
            self.changed.clear();
            cx.read::<ListRooms>(
                "",
                chat::ConversationListInput::default(),
                |this, rooms, _| {
                    this.rooms.take(rooms);
                },
            );
            return;
        }
        let ids: Vec<_> = self.changed.drain().collect();
        let input = chat::ConversationListInput {
            ids: Some(ids.clone()),
            ..Default::default()
        };
        cx.call::<ListRooms>(input, move |this, answer, _| {
            let (Ok(fresh), Some(rooms)) = (answer, this.rooms.ready_mut()) else {
                return;
            };
            rooms.retain(|room| !ids.contains(&room.id));
            rooms.extend(fresh);
        });
    }

    pub fn all(&self) -> &[Room] {
        self.rooms.ready().map_or(&[], Vec::as_slice)
    }
    pub fn room(&self, id: &str) -> Option<&Room> {
        self.all().iter().find(|room| room.id == id)
    }
    pub fn room_mut(&mut self, id: &str) -> Option<&mut Room> {
        self.rooms
            .ready_mut()?
            .iter_mut()
            .find(|room| room.id == id)
    }
    /// Conversations with something unread, each once and muted ones not: the number on the app's icon.
    pub fn waiting(&self) -> usize {
        let rooms = self.all().iter();
        rooms
            .filter(|room| !room.muted() && room.is_unread())
            .count()
    }
    pub fn mentions(&self) -> usize {
        let mentions = self.all().iter().map(|room| room.mentions);
        usize::try_from(mentions.sum::<i64>()).unwrap_or(0)
    }
    pub fn quick_reactions(&self) -> Vec<String> {
        let own = self
            .settings
            .quick_reactions
            .clone()
            .filter(|own| !own.is_empty());
        own.or_else(|| self.status.quick_reactions.clone())
            .unwrap_or_default()
    }

    /// Changes how the person keeps one conversation: muted, pinned, hidden, starred. What the list shows follows at
    /// once, and is read again where the server does not agree.
    pub fn prefer(
        &mut self,
        input: chat::PreferenceUpdateInput,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let id = input.conversation.clone().unwrap_or_default();
        if let Some(room) = self.room_mut(&id).map(|room| &mut room.0) {
            room.muted = input.muted.or(room.muted);
            room.notify = input.notify.clone().or(room.notify.take());
            room.starred = input.starred.or(room.starred);
            room.blocked_by_me = input.blocked.or(room.blocked_by_me);
            if let Some(until) = input.conversation_paused_until {
                room.conversation_paused_until = until;
            }
            match input.pinned {
                Some(true) => room.pinned_at = Some(i64::MAX),
                Some(false) => room.pinned_at = None,
                None => {}
            }
        }
        if input.hidden == Some(true)
            && let Some(rooms) = self.rooms.ready_mut()
        {
            rooms.retain(|room| room.id != id);
        }
        cx.notify();
        cx.call_in::<chat::PreferenceUpdate>(window, input, move |this, answer, window, cx| {
            match answer {
                Ok(settings) if id.is_empty() => this.settings = settings,
                Ok(_) => {}
                Err(error) => toast_problem(&error, window, cx),
            }
            this.again(&id, cx);
        });
    }
    /// Reads one conversation again.
    pub fn again(&mut self, id: &str, cx: &mut Context<Self>) {
        if !id.is_empty() {
            self.changed.insert(id.to_owned());
            self.catch_up(cx);
        }
    }

    pub fn mark_read(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        if let Some(room) = self.room_mut(id).map(|room| &mut room.0) {
            (room.unread, room.thread_unread, room.mentions) = (0, 0, 0);
        }
        cx.notify();
        let input = chat::ReadMarkInput {
            conversation: id.to_owned(),
            all: Some(true),
            ..Default::default()
        };
        let id = id.to_owned();
        cx.call_in::<chat::ReadMark>(window, input, move |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.again(&id, cx);
        });
    }
    pub fn mark_unread(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        let last = self
            .room(id)
            .and_then(|room| room.last.as_ref()?.id.clone());
        let Some(message) = last else { return };
        let input = chat::UnreadMarkInput {
            conversation: id.to_owned(),
            message,
            thread: None,
        };
        let id = id.to_owned();
        cx.call_in::<chat::UnreadMark>(window, input, move |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.again(&id, cx);
        });
    }

    /// Marks a conversation or one of its threads read, or unread from a message on.
    pub fn turn(
        &mut self,
        id: &str,
        thread: Option<&str>,
        unread_from: Option<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let (conversation, thread) = (id.to_owned(), thread.map(str::to_owned));
        let id = id.to_owned();
        let turned = move |api: ows_client::Api| match unread_from {
            Some(message) => {
                let input = chat::UnreadMarkInput {
                    conversation,
                    message,
                    thread,
                };
                api.call::<chat::UnreadMark>(&input).map(|_| ())
            }
            None => {
                let input = chat::ReadMarkInput {
                    conversation,
                    thread,
                    ..Default::default()
                };
                api.call::<chat::ReadMark>(&input).map(|_| ())
            }
        };
        cx.work_in(window, turned, move |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.again(&id, cx);
        });
    }

    /// The section a conversation stands in: one of the person's own by its id, or `direct` or `spaces`.
    pub fn place_of(&self, room: &str) -> String {
        let has = |section: &&chat::section_list::Section| {
            section.conversations.iter().any(|id| id == room)
        };
        if let Some(section) = self.sections.iter().find(has) {
            return section.id.clone();
        }
        let built =
            self.room(room).map_or(
                "direct",
                |room| {
                    if room.is_space() { "spaces" } else { "direct" }
                },
            );
        let kept = self.groups.get(room).cloned();
        kept.unwrap_or_else(|| built.to_owned())
    }
    /// Moves a conversation into a section.
    pub fn put(&mut self, room: &str, section: &str, window: &Window, cx: &mut Context<Self>) {
        if self.place_of(room) == section {
            return;
        }
        let built = matches!(section, "direct" | "spaces");
        if built {
            self.groups.insert(room.to_owned(), section.to_owned());
            let store = &Workspace::of(cx).store;
            store.choose(GROUPS, &self.groups);
        }
        let own = self
            .sections
            .iter()
            .any(|own| own.conversations.iter().any(|id| id == room));
        for own in &mut self.sections {
            own.conversations.retain(|id| id != room);
            if own.id == section {
                own.conversations.push(room.to_owned());
            }
        }
        cx.notify();
        if own || !built {
            let input = chat::SectionAssignInput {
                conversation: room.to_owned(),
                section: (!built).then(|| section.to_owned()),
            };
            cx.call_in::<chat::SectionAssign>(window, input, Self::arranged);
        }
    }
    /// Moves one of the person's own sections up or down.
    pub fn shift(&mut self, section: &str, by: isize, window: &Window, cx: &mut Context<Self>) {
        let Some(at) = self.sections.iter().position(|own| own.id == section) else {
            return;
        };
        let to = at.saturating_add_signed(by).min(self.sections.len() - 1);
        self.sections.swap(at, to);
        cx.notify();
        let sections = self.sections.iter().map(|own| own.id.clone()).collect();
        let input = chat::SectionReorderInput { sections };
        cx.call_in::<chat::SectionReorder>(window, input, Self::arranged);
    }
    /// Opens or closes one of the person's own sections.
    pub fn fold(&mut self, section: &str, closed: bool, window: &Window, cx: &mut Context<Self>) {
        if let Some(own) = self.sections.iter_mut().find(|own| own.id == section) {
            own.collapsed = closed;
        }
        cx.notify();
        let input = chat::SectionUpdateInput {
            section: section.to_owned(),
            name: None,
            collapsed: Some(closed),
        };
        cx.call_in::<chat::SectionUpdate>(window, input, Self::arranged);
    }

    /// Runs a change of sections and reads them again.
    pub fn arranged<T>(&mut self, answer: Answer<T>, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
        self.read_sections(cx);
    }
}

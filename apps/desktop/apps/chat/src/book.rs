//! What every part of the chat shares: the conversations, the person's own settings, their sections and invitations.
//! It is read once, kept for the next start, and follows what changes.

use crate::wire::{ListRooms, Room};
use gpui::{Context, Subscription, Task, Window};
use ows_api::chat;
use ows_ui::{CallError, Calls, Loaded, News, Workspace, parts::toast_problem};
use std::{collections::HashSet, time::Duration};

pub struct Book {
    pub rooms: Loaded<Vec<Room>>,
    pub status: chat::StatusGetOutput,
    pub settings: chat::PreferenceUpdateOutput,
    pub sections: Vec<chat::section_list::Section>,
    pub invitations: Vec<chat::invitation_list::Invitation>,
    pub agents: Vec<chat::agent_home::Space>,
    /// The organization's own emoji, by name.
    pub emoji: Vec<String>,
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
            settings: chat::PreferenceUpdateOutput::default(),
            sections: vec![],
            invitations: vec![],
            agents: vec![],
            emoji: vec![],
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
                this.status = status;
            }
        });
        self.read_settings(cx);
        self.read_sections(cx);
        self.read_invitations(cx);
        self.read_emoji(cx);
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
    fn read_invitations(&mut self, cx: &mut Context<Self>) {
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

    fn hear(&mut self, news: &News, cx: &mut Context<Self>) {
        let event = match news {
            News::Event(event) => event,
            News::Reread => return self.read(cx),
            _ => return,
        };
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

    /// Runs a change of sections and reads them again.
    pub fn arranged<T>(
        &mut self,
        answer: Result<T, CallError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
        self.read_sections(cx);
    }
}

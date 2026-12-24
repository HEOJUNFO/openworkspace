//! What the workspace says of a conversation and of a message, with what its description of them leaves out: the whole
//! of a notice, the card of an approval, and whether a model wrote the text.

use crate::text::{self, Block, Named};
use gpui::{App, SharedString};
use ows_api::{Capability, chat};
use ows_ui::{When, Words, Workspace};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{marker::PhantomData, ops::Deref};

/// A capability whose answer is read as `O`.
pub struct As<C, O>(PhantomData<(C, O)>);
impl<C: Capability, O: DeserializeOwned + Send + 'static> Capability for As<C, O> {
    const ID: &'static str = C::ID;
    type Input = C::Input;
    type Output = O;
}
pub type ListRooms = As<chat::ConversationList, Vec<Room>>;
pub type GetRoom = As<chat::ConversationGet, Room>;
pub type OwnRoom = As<chat::ConversationSelf, Room>;
pub type MakeRoom = As<chat::ConversationCreate, Room>;
pub type ChangeRoom = As<chat::ConversationUpdate, Room>;
pub type JoinRoom = As<chat::ConversationJoin, Room>;
pub type ListPosts = As<chat::MessageList, Posts>;
pub type GetPost = As<chat::MessageGet, Post>;
pub type SendPost = As<chat::MessageSend, Post>;
pub type EditPost = As<chat::MessageEdit, Post>;
pub type React = As<chat::ReactionAdd, Post>;
pub type Unreact = As<chat::ReactionRemove, Post>;
pub type FindPosts = As<chat::MessageSearch, Found>;
pub type ListMentions = As<chat::MentionList, Vec<Post>>;
pub type ListThreads = As<chat::ThreadList, Vec<Post>>;

/// The same thing under the name another capability's types have for it.
pub fn again<T: Serialize, U: DeserializeOwned + Default>(thing: &T) -> U {
    let value = serde_json::to_value(thing).unwrap_or_default();
    serde_json::from_value(value).unwrap_or_default()
}

/// Someone in a conversation.
pub type Person = chat::conversation_get::AvatarPeopleItem;
/// How much of what was said before someone new may read.
pub type HistoryRule = chat::conversation_get::Member;

/// A conversation: a direct message, a group, a space, or the one with oneself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Room(pub chat::conversation_list::Conversation);
impl Deref for Room {
    type Target = chat::conversation_list::Conversation;
    fn deref(&self) -> &chat::conversation_list::Conversation {
        &self.0
    }
}

impl Room {
    pub fn kind(&self) -> &str {
        self.0.kind.as_deref().unwrap_or_default()
    }
    pub fn is_space(&self) -> bool {
        self.kind() == "space"
    }
    /// A direct message or an ephemeral one: it goes by the other person.
    pub fn is_direct(&self) -> bool {
        matches!(self.kind(), "direct" | "ephemeral")
    }
    pub fn is_group(&self) -> bool {
        matches!(self.kind(), "group" | "space")
    }
    pub fn people(&self) -> &[Person] {
        self.0.people.as_deref().unwrap_or_default()
    }
    pub fn other(&self, me: &str) -> Option<&Person> {
        self.people().iter().find(|person| person.id != me)
    }
    /// How someone here is called, `You` for oneself.
    pub fn name_of(&self, id: &str, cx: &App) -> SharedString {
        if id == Workspace::of(cx).me.user.id {
            return cx.text("chat.you");
        }
        let known = self.people().iter().find(|person| person.id == id);
        known.map_or_else(
            || cx.text("chat.someone"),
            |person| person.name.clone().into(),
        )
    }
    pub fn muted(&self) -> bool {
        self.0.muted == Some(true)
    }
    pub fn manages(&self) -> bool {
        self.is_space() && matches!(self.role.as_deref(), Some("manager" | "owner"))
    }
    pub fn is_unread(&self) -> bool {
        self.unread > 0 || self.thread_unread > 0
    }
    pub fn last_at(&self) -> i64 {
        self.last_activity_at.or(self.created_at).unwrap_or(0)
    }
    /// Until when its notifications are paused, where they are.
    pub fn paused_until(&self, cx: &App) -> Option<i64> {
        let now = cx.clock().now().timestamp().as_millisecond();
        self.conversation_paused_until.filter(|until| *until > now)
    }
    /// What may be told of it: each level with its name, and whether it is the one now.
    pub fn notify_levels(&self, cx: &App) -> Vec<(&'static str, SharedString, bool)> {
        let direct = self.is_direct();
        let levels: &[&str] = if direct {
            &["all", "none"]
        } else {
            &["all", "default", "none"]
        };
        let now = self.0.notify.as_deref().unwrap_or("default");
        let now = if direct && now == "default" {
            "all"
        } else {
            now
        };
        let level = |level: &&'static str| {
            let label = if direct && *level == "all" {
                "on"
            } else {
                *level
            };
            (
                *level,
                cx.text(&format!("chat.notify.{label}")),
                *level == now,
            )
        };
        levels.iter().map(level).collect()
    }
    pub fn blocks(&self, person: &str) -> bool {
        let blocked = self.blocked_senders.as_deref().unwrap_or_default();
        blocked.iter().any(|id| id == person)
    }

    /// Whether the person may do something here, or the reason why not.
    pub fn may(&self, what: &str, cx: &App) -> Result<(), SharedString> {
        let Some(answer) = self.0.may.as_ref().and_then(|may| may.get(what)) else {
            return Ok(());
        };
        if answer.allowed {
            return Ok(());
        }
        let why = answer.why.as_deref().unwrap_or_default();
        let said = cx.language().text_if(&format!("chat.why.{why}"));
        Err(said.unwrap_or_else(|| answer.reason.clone().unwrap_or_default().into()))
    }
    pub fn allows(&self, what: &str) -> bool {
        let may = self.0.may.as_ref().and_then(|may| may.get(what));
        may.is_none_or(|may| may.allowed)
    }

    /// What the conversation is called: by its own name, or by who is in it.
    pub fn name(&self, cx: &App) -> SharedString {
        let own = self.0.name.as_deref().unwrap_or_default();
        if !own.is_empty() {
            return own.to_owned().into();
        }
        let me = &Workspace::of(cx).me.user;
        if self.kind() == "self" {
            return cx.text_with("chat.self.name", &[("name", (&me.name).into())]);
        }
        let named = |person: &Person| {
            if person.state.as_deref() == Some("erased") {
                cx.text("chat.deletedUser").to_string()
            } else {
                person.name.clone()
            }
        };
        if self.is_direct() {
            return match self.other(&me.id) {
                Some(person) => named(person).into(),
                None => cx.text("chat.someone"),
            };
        }
        let others = self.people().iter().filter(|person| person.id != me.id);
        let names: Vec<_> = others.map(named).collect();
        if names.is_empty() {
            cx.text("chat.justYou")
        } else {
            names.join(", ").into()
        }
    }
}

/// A message, a line that says what happened in the conversation, or what is left of a message that was removed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Post {
    #[serde(flatten)]
    pub message: chat::message_get::Message,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_card: Option<Approval>,
    /// How the message may be shown in place of its text.
    #[serde(rename = "post", skip_serializing_if = "Option::is_none")]
    pub presentation: Option<Presentation>,
    pub ai_generated: bool,
}
impl Deref for Post {
    type Target = chat::message_get::Message;
    fn deref(&self) -> &chat::message_get::Message {
        &self.message
    }
}

impl Post {
    pub fn is_mine(&self, me: &str) -> bool {
        self.sender.kind == "person" && self.sender.platform.is_none() && self.sender.id == me
    }
    /// Text and what it carries, as a person wrote it: no notice, and neither removed nor out of reach.
    pub fn is_whole(&self) -> bool {
        self.notice.is_none() && self.removed.is_none() && self.unavailable != Some(true)
    }
    pub fn blocks(&self) -> Vec<Block> {
        text::blocks(
            &self.text,
            &named(&self.text, &self.mentions),
            self.everyone,
        )
    }
    /// What the message says in one line, or what it is where it says nothing.
    pub fn line(&self, cx: &App) -> SharedString {
        if self.unavailable == Some(true) {
            return cx.text("chat.messageUnavailable");
        }
        if self.removed.is_some() {
            return cx.text("chat.messageRemoved");
        }
        let words = text::snippet(&self.text, 240);
        if !words.is_empty() {
            return words.into();
        }
        if self.voice.is_some() {
            return cx.text("chat.voice.message");
        }
        if let Some(poll) = &self.poll {
            return poll.question.clone().into();
        }
        if let Some(survey) = &self.survey {
            return survey.title.clone().into();
        }
        if self.meeting.is_some() || self.meeting_proposal.is_some() {
            return cx.text("chat.meeting");
        }
        let names: Vec<_> = self
            .files
            .iter()
            .filter_map(|file| file.name.clone())
            .collect();
        if names.is_empty() {
            cx.text("chat.attachment")
        } else {
            names.join(", ").into()
        }
    }
}

/// The people and agents a text names, with their places in bytes.
pub fn named(text: &str, mentions: &[chat::message_get::Mention]) -> Vec<Named> {
    let one = |mention: &chat::message_get::Mention| {
        let units = |units: i64| usize::try_from(units).ok();
        let start = units(mention.start)?;
        let end = start + units(mention.length)?;
        Some(Named {
            place: text::byte_at(text, start)?..text::byte_at(text, end)?,
            kind: mention.r#ref.kind.clone(),
            id: mention.r#ref.id.clone(),
        })
    };
    mentions.iter().filter_map(one).collect()
}

/// Something that happened in a conversation. Which fields there are depends on `kind`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Notice {
    pub kind: String,
    pub by: Option<String>,
    pub people: Vec<String>,
    pub name: Option<String>,
    pub history: Option<Earlier>,
    pub enabled: bool,
    pub read_seconds: i64,
    pub unread_seconds: i64,
    pub action: Option<String>,
    pub change: Option<String>,
    pub agent: Option<NoticeAgent>,
    pub reason: Option<String>,
    pub call: Option<String>,
    pub mode: Option<String>,
    pub started_at: Option<i64>,
    pub ended_at: Option<i64>,
}
/// How much of what was said before someone may read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Earlier {
    pub mode: String,
    pub count: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NoticeAgent {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub of: Option<String>,
}

/// A message with a title, a lead and points under it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Presentation {
    pub title: String,
    pub lead: String,
    pub points: Vec<Point>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Point {
    pub label: String,
    pub detail: String,
}

/// A request that waits for a decision, as its card in a conversation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Approval {
    pub title: String,
    pub requester_name: String,
    pub summary: String,
    pub status: String,
    pub can_decide: bool,
    pub link: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Posts {
    pub messages: Vec<Post>,
    pub older: bool,
    pub newer: bool,
    pub root: Option<Post>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Found {
    pub results: Vec<Post>,
    pub cursor: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_notice_is_read_whole_and_a_message_keeps_its_fields() {
        let post: Post = serde_json::from_value(json!({
            "id": "m", "conversation": "c", "position": 4, "sentAt": 1_700_000_000_000_i64, "text": "",
            "sender": { "kind": "person", "id": "a", "name": "Ada" }, "mentions": [], "everyone": false,
            "files": [], "reactions": [], "aiGenerated": true,
            "notice": { "kind": "added", "by": "a", "people": ["b"], "history": { "mode": "last", "count": 20 } },
        }))
        .unwrap();
        assert_eq!((post.position, post.id.as_str()), (4, "m"));
        assert!(post.ai_generated && post.is_mine("a") && !post.is_whole());
        let notice = post.notice.unwrap();
        assert_eq!(notice.people, ["b"]);
        assert_eq!(notice.history.unwrap().count, Some(20));
    }
}

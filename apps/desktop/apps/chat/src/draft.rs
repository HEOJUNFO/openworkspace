//! What is being written: the text, who is named in it, what goes with it and what it answers. It is kept until it is
//! sent, whatever happens to the client meanwhile.

use crate::{
    text::{self, EVERYONE, units},
    wire::Post,
};
use gpui_base::input::InlineToken;
use gpui_component::input::InputContent;
use ows_api::chat;
use serde::{Deserialize, Serialize};

/// The kind of thing a message names that stands for everyone in the conversation.
pub const ALL: &str = "everyone:all";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub text: String,
    pub picks: Vec<Pick>,
    pub quote: Option<Quoted>,
    pub files: Vec<File>,
    pub meeting: bool,
    /// The links that keep their cards, where the person took one away.
    pub links: Option<Vec<chat::message_edit::Link>>,
    /// The preview of an address outside. `Some(None)` is one that was taken away.
    pub preview: Option<Option<chat::message_edit::LinkPreview>>,
}
/// Someone or something named in the text: `kind:id`, and its place in bytes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pick {
    pub id: String,
    pub start: usize,
    pub length: usize,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quoted {
    pub id: String,
    pub name: String,
    pub words: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct File {
    pub id: String,
    pub name: String,
}

impl Draft {
    /// A message as it can be written anew.
    pub fn of(post: &Post) -> Self {
        let named = post.mentions.iter();
        let named = named.filter(|one| one.secretary != Some(true));
        let named = named.map(|one| (&one.r#ref.kind, &one.r#ref.id, one.start, one.length));
        Self::anew(&post.text, post.everyone, named)
    }
    /// What the person recalled, to be written anew.
    pub fn recalled(said: &chat::message_remove::RecalledText) -> Self {
        let named = said.mentions.iter();
        let named = named.filter(|one| one.secretary != Some(true));
        let named = named.map(|one| (&one.r#ref.kind, &one.r#ref.id, one.start, one.length));
        Self::anew(&said.text, said.everyone, named)
    }
    fn anew<'a>(
        words: &str,
        everyone: bool,
        named: impl Iterator<Item = (&'a String, &'a String, i64, i64)>,
    ) -> Self {
        let picks = named.filter_map(|(kind, id, start, length)| {
            let start = usize::try_from(start).ok()?;
            let end = start + usize::try_from(length).ok()?;
            let start = text::byte_at(words, start)?;
            Some(Pick {
                id: format!("{kind}:{id}"),
                start,
                length: text::byte_at(words, end)? - start,
            })
        });
        let mut picks: Vec<_> = picks.collect();
        let mut all = words.match_indices(EVERYONE);
        // The server keeps only that everyone was called: one "@all" in the text says where.
        if let (true, Some((start, _)), None) = (everyone, all.next(), all.next()) {
            picks.push(Pick {
                id: ALL.into(),
                start,
                length: EVERYONE.len(),
            });
        }
        Self {
            text: words.to_owned(),
            picks,
            ..Default::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.files.is_empty() && !self.meeting
    }

    /// The text for the field, with each name as one piece.
    pub fn content(&self) -> InputContent {
        let whole = InputContent::new(self.text.clone());
        self.picks.iter().fold(whole, |content, pick| {
            let place = pick.start..pick.start + pick.length;
            let Some(words) = self.text.get(place.clone()) else {
                return content;
            };
            let token = InlineToken::new(pick.id.clone(), words.to_owned());
            content.clone().with_token(place, token).unwrap_or(content)
        })
    }

    /// Whom the text names, as the server wants it: with places in UTF-16 units.
    fn mentions(&self, workspace: &str, room: &str) -> Option<Vec<chat::message_edit::Mention>> {
        let named = self.picks.iter().filter(|pick| pick.id != ALL);
        let mentions = named.filter_map(|pick| {
            let (kind, id) = pick.id.split_once(':')?;
            let words = self.text.get(pick.start..pick.start + pick.length)?;
            Some(chat::message_edit::Mention {
                secretary: (kind == "secretary").then_some(true),
                r#ref: chat::message_edit::Ref {
                    kind: if kind == "secretary" { "agent" } else { kind }.to_owned(),
                    id: id.to_owned(),
                    resource: chat::message_edit::Resource {
                        workspace: workspace.to_owned(),
                        r#type: "chat.conversation".into(),
                        id: room.to_owned(),
                    },
                    anchor: None,
                },
                start: units(&self.text[..pick.start]) as i64,
                length: units(words) as i64,
            })
        });
        let mentions: Vec<_> = mentions.collect();
        (!mentions.is_empty()).then_some(mentions)
    }
    fn everyone(&self) -> Option<bool> {
        self.picks.iter().any(|pick| pick.id == ALL).then_some(true)
    }

    pub fn message(&self, workspace: &str, room: &str) -> chat::MessageSendInput {
        let files = self.files.iter().map(|file| file.id.clone());
        let files: Vec<_> = files.collect();
        chat::MessageSendInput {
            conversation: room.to_owned(),
            text: Some(self.text.clone()).filter(|text| !text.trim().is_empty()),
            quote: self.quote.as_ref().map(|quote| quote.id.clone()),
            mentions: self.mentions(workspace, room),
            everyone: self.everyone(),
            files: (!files.is_empty()).then_some(files),
            links: self.links.clone(),
            meeting: self.meeting.then(chat::message_send::Meeting::default),
            link_preview: self.preview.clone(),
            ..Default::default()
        }
    }
    pub fn change(&self, workspace: &str, room: &str, message: &str) -> chat::MessageEditInput {
        chat::MessageEditInput {
            conversation: room.to_owned(),
            message: message.to_owned(),
            text: self.text.clone(),
            mentions: self.mentions(workspace, room),
            everyone: self.everyone(),
            links: self.links.clone(),
            link_preview: self.preview.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_placed_in_the_units_of_the_server() {
        let text = "\u{1f600} \u{4f60} @Grace, @all".to_owned();
        let at = text.find("@Grace").unwrap();
        let pick = |id: &str, start, length| Pick {
            id: id.into(),
            start,
            length,
        };
        let all = pick(ALL, text.find(EVERYONE).unwrap(), 4);
        let draft = Draft {
            text,
            picks: vec![pick("person:grace", at, 6), all],
            ..Default::default()
        };
        let sent = draft.message("home", "room");
        let named = sent.mentions.unwrap();
        assert_eq!(named.len(), 1);
        assert_eq!((named[0].start, named[0].length), (5, 6));
        assert_eq!(named[0].r#ref.id, "grace");
        assert_eq!((sent.everyone, sent.files), (Some(true), None));
        assert_eq!(draft.content().tokens().len(), 2);
        // What is recalled comes back as it was written.
        let mention = chat::message_remove::Mention {
            start: named[0].start,
            length: named[0].length,
            r#ref: chat::message_remove::Ref {
                kind: "person".into(),
                id: "grace".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let said = chat::message_remove::RecalledText {
            text: draft.text.clone(),
            everyone: true,
            mentions: vec![mention],
        };
        assert_eq!(Draft::recalled(&said), draft);
    }
}

//! What one's own secretary prepared: a reply, a poll or a survey that only the person sees, under the message that
//! asked for it, until they send it or discard it. Everyone sees that the secretary was asked.

use crate::{
    mention,
    place::RoomPlace,
    rich,
    text::{self, Block, Inline, Mark},
    timeline::Timeline,
    wire::{Post, Presentation, Room},
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    tooltip::Tooltip,
};
use ows_api::chat;
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Named, Paints, Words, Workspace, open,
    parts::{Parts, column, quiet, row, symbol},
    people,
};
use serde::Deserialize;
use serde_json::{Value, json};

/// The action under which a secretary asks for a decision.
const PREPARED: &str = "chat.secretary.prepare";

/// Something a secretary wrote for its owner to decide on.
#[derive(Clone)]
pub struct Prepared {
    request: String,
    /// The secretary's name.
    name: String,
    input: Input,
    text: String,
    /// What the links in it lead to.
    cards: Vec<chat::message_get::Card>,
    /// How many in the conversation cannot open one of them.
    without: Option<i64>,
}
#[derive(Clone, Deserialize)]
struct Input {
    owner: String,
    conversation: String,
    message: String,
    /// Where it goes, by name.
    destination: String,
    thread: Option<String>,
    text: Option<String>,
    preview: Option<String>,
    survey: Option<Value>,
    poll: Option<Choices>,
    post: Option<Presentation>,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Choices {
    options: Vec<String>,
    #[serde(default)]
    anonymous: bool,
    #[serde(default)]
    multiple: bool,
    close_in_minutes: Option<i64>,
}

impl Prepared {
    pub fn room(&self) -> &str {
        &self.input.conversation
    }
    pub fn place(&self) -> RoomPlace {
        let place = RoomPlace::of(self.room());
        let place = place.thread(self.input.thread.as_deref());
        place.message(&self.input.message)
    }
    fn of(request: &Value, me: &str) -> Option<Self> {
        if request["action"] != PREPARED || request["mayDecide"] != true {
            return None;
        }
        let input = Input::deserialize(&request["input"]).ok();
        let input = input.filter(|input| input.owner == me)?;
        let text = if input.survey.is_some() {
            input.preview.clone()
        } else {
            input.text.clone()
        };
        Some(Self {
            request: request["id"].as_str()?.to_owned(),
            name: request["app"]["name"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            text: text.filter(|text| !text.trim().is_empty())?,
            input,
            cards: vec![],
            without: None,
        })
    }
}

/// Reads what waits for the person, with what its links lead to.
pub fn prepared(api: &Api, me: &str) -> Answer<Vec<Prepared>> {
    let input = json!({ "role": "decider", "inPlace": true, "states": ["waiting"], "limit": 200 });
    let requests = api.call_value("workspace.request.list", &input)?;
    let requests = requests.as_array().into_iter().flatten();
    let mut all: Vec<_> = requests.filter_map(|one| Prepared::of(one, me)).collect();
    let address = api.address().to_string();
    for one in &mut all {
        let places = text::addresses(&one.text).into_iter();
        let urls = places.map(|place| one.text[place].to_owned());
        let urls: Vec<_> = urls.filter(|url| url.starts_with(&address)).collect();
        if one.input.survey.is_some() || one.input.poll.is_some() || urls.is_empty() {
            continue;
        }
        let input = json!({ "urls": urls, "conversation": one.room() });
        // Without them the whole text is still there to be read.
        if let Ok(found) = api.call_value("chat.link.resolve", &input) {
            one.cards = serde_json::from_value(found["cards"].clone()).unwrap_or_default();
            one.without = found["affectedMembers"].as_i64();
        }
    }
    Ok(all)
}

/// How many drafts wait in a conversation, in words, and where the first is.
pub fn waiting_in(room: &str, drafts: &[Prepared], cx: &App) -> Option<(SharedString, RoomPlace)> {
    let here = drafts.iter().filter(|draft| draft.room() == room);
    let here: Vec<_> = here.collect();
    let count = i64::try_from(here.len()).unwrap_or(i64::MAX);
    let words = cx.text_with("chat.secretary.pending", &[("count", count.into())]);
    here.first().map(|first| (words, first.place()))
}

/// The secretary a message speaks to, and its name as it was written.
fn asked(post: &Post) -> Option<(&chat::message_get::Mention, String)> {
    if !post.is_whole() || post.edited.is_some() {
        return None;
    }
    let mut mentions = post.mentions.iter();
    let mention = mentions.find(|mention| mention.secretary == Some(true))?;
    let start = usize::try_from(mention.start).ok()?;
    let end = start + usize::try_from(mention.length).ok()?;
    let from = text::byte_at(&post.text, start)?;
    let to = text::byte_at(&post.text, end)?;
    let name = post.text.get(from..to)?.trim_start_matches('@');
    Some((mention, name.to_owned()))
}

/// That a secretary was asked, as everyone sees it: its face, and that it has the request.
pub fn received(post: &Post, cx: &App) -> Option<AnyElement> {
    let (mention, name) = asked(post)?;
    let given = [
        ("name", (&name).into()),
        ("owner", (&post.sender.name).into()),
    ];
    let identity = cx.text_with("chat.secretary.identity", &given);
    let received = cx.text_with("chat.secretary.received", &given);
    let look = mention.secretary_face.as_ref().map(mention::face);
    let face = people::agent(&mention.r#ref.id, name, look, "idle", 18.);
    let mark = |id: &str, what: AnyElement, words: SharedString| {
        div()
            .id(SharedString::from(format!("{id} {}", post.id)))
            .relative()
            .child(what)
            .tooltip(move |window, cx| Tooltip::new(words.clone()).build(window, cx))
    };
    let marks = row()
        .gap(px(6.))
        .pt(px(4.))
        .child(mark("secretary", face.into_any_element(), identity).named("secretary-face"))
        .child(
            mark("received", "\u{1f44c}".into_any_element(), received).named("secretary-received"),
        );
    Some(marks.into_any_element())
}

impl Timeline {
    fn draft_under(&self, post: &Post, cx: &App) -> Option<Prepared> {
        let (mention, _) = asked(post)?;
        let own = self.room.secretary.as_ref()?;
        let mine = post.is_mine(&Workspace::of(cx).me.user.id) && own.id == mention.r#ref.id;
        let drafts = self.book.read(cx).prepared.iter();
        let mut here = drafts.filter(|draft| draft.input.message == post.id);
        here.next().filter(|_| mine).cloned()
    }

    /// Lays the messages out again that a draft came to, or went from.
    pub fn drafts_changed(&mut self, cx: &mut Context<Self>) {
        let asking = self.root.iter().chain(self.posts());
        let asking = asking.filter(|post| asked(post).is_some());
        let asking: Vec<_> = asking.map(|post| post.id.clone()).collect();
        for id in asking {
            self.measure(&id, cx);
        }
    }

    /// What the secretary prepared for a message, to be sent or discarded.
    pub fn review(
        &self,
        post: &Post,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let draft = self.draft_under(post, cx)?;
        let paint = cx.paint();
        let input = &draft.input;
        let given = [("destination", (&input.destination).into())];
        let destination = cx.text_with(
            if input.thread.is_some() {
                "chat.secretary.threadDestination"
            } else {
                "chat.secretary.destination"
            },
            &given,
        );
        let presentation = input.post.as_ref();
        let presentation = presentation.filter(|shown| shown.matches(&draft.text, &draft.cards));
        // Where the links are all there is, their cards say it.
        let links: Vec<_> = draft
            .cards
            .iter()
            .filter_map(|card| card.url.as_deref())
            .collect();
        let only_links = !links.is_empty() && draft.text.split_whitespace().eq(links);
        let words = if let Some(shown) = presentation {
            Some(shown.draw(&draft.request, cx).into_any_element())
        } else if only_links {
            None
        } else {
            let blocks = text::blocks(&draft.text, &[], false);
            Some(rich::blocks(&draft.request, &blocks, cx).into_any_element())
        };
        let mut lines: Parts = words.into_iter().collect();
        for card in &draft.cards {
            lines.push(self.link(post, card, window, cx));
        }
        lines.extend(self.closed_files(&draft, cx));
        lines.extend(input.poll.iter().map(|poll| choices(poll, cx)));
        lines.push(quiet(destination, cx).into_any_element());
        let busy = self.busy.contains(&post.id);
        let decide = |decision: &'static str| {
            let (request, post) = (draft.request.clone(), post.id.clone());
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, window, cx| {
                this.decide_draft(&request, &post, decision, window, cx);
            })
        };
        let send = if input.survey.is_some() {
            "chat.secretary.startSurvey"
        } else if input.poll.is_some() {
            "chat.secretary.startPoll"
        } else {
            "chat.secretary.send"
        };
        let discard = Button::new(SharedString::from(format!("discard {}", draft.request)))
            .ghost()
            .small()
            .label(cx.text("chat.secretary.discard"))
            .disabled(busy)
            .on_click(decide("decline"));
        let send = Button::new(SharedString::from(format!("send {}", draft.request)))
            .primary()
            .small()
            .label(cx.text(send))
            .loading(busy)
            .disabled(busy)
            .on_click(decide("approve"));
        let head = row()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(draft.name.clone()),
            )
            .child(quiet(cx.text("chat.secretary.onlyYou"), cx));
        Some(
            column()
                .relative()
                .max_w(px(560.))
                .gap(px(8.))
                .mt(px(6.))
                .p(px(12.))
                .rounded(px(10.))
                .border_1()
                .border_color(paint.outline_variant)
                .bg(paint.surface_container)
                .child(head)
                .children(lines)
                .child(
                    row()
                        .justify_end()
                        .gap(px(8.))
                        .child(discard.named("draft-discard"))
                        .child(send.named("draft-send")),
                )
                .named("draft-review")
                .into_any_element(),
        )
    }
    /// That some here cannot open a file of the draft. Its card offers to change that.
    fn closed_files(&self, draft: &Prepared, cx: &App) -> Option<AnyElement> {
        let closed = |card: &&chat::message_get::Card| {
            let shares = card.reader.as_ref().is_some_and(|reader| reader.can_share);
            card.state == "ok" && shares && card.cannot_open.is_some_and(|count| count > 0)
        };
        let count = draft.cards.iter().filter(closed).count();
        let files = i64::try_from(count).unwrap_or(i64::MAX);
        let words = match draft.without {
            Some(members) => cx.text_with(
                "chat.secretary.access",
                &[("members", members.into()), ("files", files.into())],
            ),
            None => cx.text_with("chat.secretary.accessUnknown", &[("files", files.into())]),
        };
        (count > 0).then(|| {
            row()
                .relative()
                .gap(px(6.))
                .child(symbol("lock").size(px(16.)))
                .child(words)
                .named("draft-access")
                .into_any_element()
        })
    }
    fn decide_draft(
        &mut self,
        request: &str,
        post: &str,
        decision: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = json!({ "id": request, "decision": decision });
        let post = post.to_owned();
        self.busy.insert(post.clone());
        cx.work_in(
            window,
            move |api| api.call_value("workspace.request.decide", &input),
            move |this, answer: Answer<Value>, window, cx| {
                if answer.is_ok() && decision == "approve" {
                    this.latest(window, cx);
                }
                this.acted(&post, answer.map(|_| ()), window, cx);
                this.book.update(cx, |book, cx| book.read_prepared(cx));
            },
        );
        cx.notify();
    }

    /// The way to a draft that waits in this conversation and is not in sight.
    pub fn draft_waits(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let drafts = &self.book.read(cx).prepared;
        let away = drafts.iter().filter(|draft| {
            let row = self.row_of(&draft.input.message);
            let bounds = row.and_then(|row| self.list.bounds_for_item(row));
            let seen = self.list.viewport_bounds();
            !bounds.is_some_and(|bounds| bounds.intersects(&seen))
        });
        let away: Vec<_> = away.cloned().collect();
        let (words, place) = waiting_in(&self.room.id, &away, cx)?;
        let button = Button::new("draft-waits")
            .outline()
            .small()
            .label(words)
            .icon(symbol("checklist"))
            .on_click(cx.listener(move |this, _, window, cx| {
                match place
                    .message
                    .as_deref()
                    .filter(|_| place.thread == this.thread)
                {
                    Some(message) => this.jump(message, window, cx),
                    None => open(place.route(), window, cx),
                }
            }))
            .named("draft-waits");
        Some(button.into_any_element())
    }
}

fn choices(poll: &Choices, cx: &App) -> AnyElement {
    let kind = [
        if poll.anonymous {
            "chat.secretary.anonymous"
        } else {
            "chat.secretary.named"
        },
        if poll.multiple {
            "chat.secretary.multiple"
        } else {
            "chat.secretary.single"
        },
    ];
    let mut kind: Vec<_> = kind.map(|id| cx.text(id).to_string()).to_vec();
    kind.extend(poll.close_in_minutes.map(|minutes| {
        let words = cx.text_with("chat.secretary.closes", &[("minutes", minutes.into())]);
        words.to_string()
    }));
    let options = poll
        .options
        .iter()
        .map(|option| format!("\u{2022} {option}"));
    column()
        .gap(px(4.))
        .children(options)
        .child(quiet(kind.join(" \u{b7} "), cx))
        .into_any_element()
}

/// The mark in the list of conversations that a draft waits there.
pub fn marker(room: &Room, drafts: &[Prepared], cx: &App) -> Option<AnyElement> {
    let (words, place) = waiting_in(&room.id, drafts, cx)?;
    let mark = div()
        .id(SharedString::from(format!("draft {}", room.id)))
        .relative()
        .flex_none()
        .child(symbol("checklist").size(px(16.)))
        .tooltip(move |window, cx| Tooltip::new(words.clone()).build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            open(place.route(), window, cx);
        });
    Some(
        mark.named(format!("draft-in {}", room.name(cx)))
            .into_any_element(),
    )
}

impl Presentation {
    /// Whether it says all that the message says, with every link in its order. Else the text is shown.
    pub fn matches(&self, text: &str, cards: &[chat::message_get::Card]) -> bool {
        let points = self.points.iter();
        let points = points.map(|point| format!("- {} \u{b7} {}", point.label, point.detail));
        let mut lines = vec![self.title.clone(), self.lead.clone()];
        lines.extend(points);
        for card in cards {
            let Some(url) = &card.url else { return false };
            lines.push(url.clone());
        }
        lines.join("\n") == text
    }
    /// A title, a lead and the points under it.
    pub fn draw(&self, id: &str, cx: &App) -> Div {
        let points = self.points.iter().map(|point| {
            let label = Inline::Text(point.label.clone());
            let label = Inline::Marked(Mark::Bold, vec![label]);
            vec![label, Inline::Text(format!(" {}", point.detail))]
        });
        let points = Block::List {
            ordered: false,
            items: points.collect(),
        };
        let lead = Block::Paragraph(vec![Inline::Text(self.lead.clone())]);
        let title = div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD);
        column()
            .gap(px(6.))
            .child(title.child(self.title.clone()))
            .child(rich::blocks(id, &[lead, points], cx))
    }
}

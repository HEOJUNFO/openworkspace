//! A task of the space, sent as a card to whom it concerns: they take it on, or keep it among their own tasks.

use crate::{
    timeline::Timeline,
    wire::{self, Post},
};
use gpui::{
    AnyElement, App, ClickEvent, Context, FontWeight, IntoElement, ParentElement, SharedString,
    Styled, Window, div, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::{chat, todos};
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Named, Paints, Route, When, Words, Workspace, open,
    parts::{chip, column, icon_button, quiet, row, symbol},
};

/// The message that asks someone to look at a task: their name and the task's address, and nothing else.
pub fn message(
    room: &str,
    item: &str,
    person: &str,
    name: &str,
    workspace: &str,
) -> chat::MessageSendInput {
    let text = format!("@{name}");
    let at = |kind: &str, id: &str| serde_json::json!({ "workspace": workspace, "type": kind, "id": id });
    let mention = serde_json::json!({
        "ref": { "kind": "person", "id": person, "resource": at("chat.conversation", room) },
        "start": 0,
        "length": crate::text::units(&text),
    });
    let link =
        serde_json::json!({ "url": address(item).to_string(), "ref": at("todos.item", item) });
    chat::MessageSendInput {
        conversation: room.to_owned(),
        text: Some(text),
        mentions: Some(vec![wire::again(&mention)]),
        links: Some(vec![wire::again(&link)]),
        ..Default::default()
    }
}
fn address(item: &str) -> Route {
    Route::of(["tasks", "item", item])
}

/// What the button of a task does with it.
#[derive(Clone)]
struct Change {
    item: String,
    /// The message that shows it, which is the reason for the change.
    message: String,
    version: Option<i64>,
    accept: bool,
    follow: bool,
}
impl Change {
    fn listener(
        self,
        cx: &Context<Timeline>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
        let timeline = cx.weak_entity();
        move |_, window, cx| {
            let (change, message) = (self.clone(), self.message.clone());
            let _ = timeline.update(cx, |timeline, cx| {
                timeline.busy.insert(message.clone());
                cx.work_in(
                    window,
                    move |api| change.carry_out(&api),
                    move |timeline, answer, window, cx| {
                        timeline.acted(&message, answer, window, cx);
                    },
                );
                cx.notify();
            });
        }
    }
    fn carry_out(self, api: &Api) -> Answer<()> {
        if self.accept {
            let input = todos::ItemConfirmInput {
                item: self.item,
                expected_version: self.version,
                message: Some(self.message),
                ..Default::default()
            };
            return api.call::<todos::ItemConfirm>(&input).map(|_| ());
        }
        let input = todos::ItemFollowInput {
            item: self.item,
            following: self.follow,
            message: self.follow.then_some(self.message),
        };
        api.call::<todos::ItemFollow>(&input).map(|_| ())
    }
}

impl Timeline {
    /// The task a message is the card of.
    pub fn task_of<'a>(&self, post: &'a Post) -> Option<&'a chat::message_get::Card> {
        let [mention] = &post.mentions[..] else {
            return None;
        };
        let [link] = post.links.as_deref()? else {
            return None;
        };
        let whole = usize::try_from(mention.length) == Ok(crate::text::units(&post.text));
        let only = mention.r#ref.kind == "person" && mention.start == 0 && whole;
        let plain = post.quote.is_none() && post.forwarded.is_none() && post.files.is_empty();
        let list = link
            .details
            .as_ref()
            .and_then(|details| details["listId"].as_str());
        let here = list == Some(&format!("space:{}", self.room.id));
        let person = post.is_whole() && post.sender.kind == "person" && self.room.is_space();
        let task = link.r#ref.r#type == "todos.item" && link.kind.as_deref() == Some("task");
        (person && only && plain && here && task && link.state == "ok").then_some(link)
    }

    pub fn task_card(
        &self,
        post: &Post,
        task: &chat::message_get::Card,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let me = Workspace::of(cx).me.user.id.clone();
        let id = task.r#ref.id.clone();
        let title = task.name.clone().unwrap_or_default();
        let details = task.details.clone().unwrap_or_default();
        let holds = |name: &str| details[name] == true;
        let owner = task.owner.clone().unwrap_or_default();
        let waiting = details["state"] == "pending";
        let may_accept = holds("canConfirm");
        let mine = !waiting && (owner.is_caller || holds("following"));
        let may_add = if waiting {
            may_accept
        } else {
            !mine && holds("canFollow")
        };
        let version = details["version"].as_i64();
        let asked = &post.mentions[0].r#ref.id;
        let assignee = details["assignedTo"].as_str().unwrap_or(&owner.id);
        let name_of = |id: &str| {
            if id == me {
                cx.text("chat.you")
            } else {
                self.room.name_of(id, cx)
            }
        };
        let other = (assignee != asked).then(|| {
            let words = format!("{} {}", cx.text("chat.tasks.assignee"), name_of(assignee));
            quiet(words, cx)
        });
        let due = details["due"]["date"]
            .as_str()
            .and_then(|day| day.parse().ok());
        let due = due.map(|day: jiff::civil::Date| {
            let time = details["due"]["time"].as_str().unwrap_or_default();
            let words = format!("{} {time}", cx.clock().date_of(day));
            row()
                .gap(px(4.))
                .child(symbol("schedule").size(px(16.)))
                .child(quiet(words.trim_end().to_owned(), cx))
        });
        let state = cx.text(if waiting {
            "chat.tasks.awaiting"
        } else if details["state"] == "done" {
            "chat.tasks.done"
        } else {
            "chat.tasks.openBadge"
        });
        let busy = self.busy.contains(&post.id);
        let change = Change {
            item: id.clone(),
            message: post.id.clone(),
            version: may_accept.then_some(version).flatten(),
            accept: may_accept,
            follow: !holds("following"),
        };
        let show = Button::new(SharedString::from(format!("open-task {}", post.id)))
            .outline()
            .small()
            .label(cx.text("chat.task.open"));
        let route = address(&id);
        let show = show.on_click(move |_, window, cx| open(route.clone(), window, cx));
        let add = may_add.then(|| {
            Button::new(SharedString::from(format!("add-task {}", post.id)))
                .primary()
                .small()
                .label(cx.text("chat.tasks.addToMine"))
                .loading(busy)
                .disabled(busy)
                .on_click(change.clone().listener(cx))
                .named(format!("take {title}"))
        });
        let kept = mine.then(|| {
            let leave = (!owner.is_caller).then(|| {
                let id = SharedString::from(format!("leave-task {}", post.id));
                icon_button(id, "close", cx.text("chat.tasks.removeFromMine"))
                    .small()
                    .disabled(busy)
                    .on_click(change.listener(cx))
                    .named(format!("leave {title}"))
            });
            row()
                .gap(px(4.))
                .child(symbol("check").size(px(16.)))
                .child(cx.text("chat.tasks.inMine"))
                .children(leave)
        });
        let hint = may_accept.then(|| quiet(cx.text("chat.tasks.acceptHint"), cx));
        column()
            .relative()
            .w(px(380.))
            .max_w_full()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(symbol("check_circle").size(px(20.)))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(div().font_weight(FontWeight::MEDIUM).child(title.clone()))
                            .child(
                                div()
                                    .text_color(paint.primary)
                                    .child(format!("@{}", name_of(asked))),
                            )
                            .children(other)
                            .children(due),
                    )
                    .child(
                        chip(
                            state,
                            paint.surface_container_high,
                            paint.on_surface_variant,
                        )
                        .flex_none(),
                    ),
            )
            .children(hint)
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(show.named(format!("open {title}")))
                    .children(add)
                    .children(kept),
            )
            .named(format!("task-card {title}"))
            .into_any_element()
    }

    /// A task changed: its cards say so.
    pub fn task_changed(&mut self, item: &str, cx: &mut Context<Self>) {
        let of_it = |post: &&Post| {
            let mut links = post.links.iter().flatten();
            links.any(|link| link.r#ref.r#type == "todos.item" && link.r#ref.id == item)
        };
        let posts = self.root.iter().chain(self.posts());
        let ids: Vec<_> = posts.filter(of_it).map(|post| post.id.clone()).collect();
        for id in ids {
            self.read_one(&id, cx);
        }
    }
}

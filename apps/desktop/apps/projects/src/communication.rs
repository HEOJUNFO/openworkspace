//! What was said about the project: passages quoted from chats, letters and comments, and the chats and meetings that
//! belong to it.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::projects::{
    project_advisor_list::Anchor,
    project_get::{Binding, Project},
};
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words, open,
    parts::{card, column, quiet, row, symbol, waiting_rows},
    people::person,
};

use crate::{
    bits::{head, line, small},
    brief::Brief,
    goal::{Goal, Record, name_of},
    link, rooms,
    sources::{Kind, Row, ms},
};

pub struct Communication {
    goal: Entity<Goal>,
    brief: Entity<Brief>,
    _heard: Subscription,
}

/// Where a quoted passage stands.
pub fn origin(source: &Anchor) -> Option<Route> {
    let (at, id) = (&source.anchor, source.resource.id.as_str());
    match at.kind.as_str() {
        "message" => {
            let room = at.conversation.as_deref()?;
            Some(match &at.thread {
                Some(thread) => Route::of(["chat", "c", room, "t", thread.as_str(), "m", id]),
                None => Route::of(["chat", "c", room, "m", id]),
            })
        }
        "mailPart" => {
            let mut route = Route::of(["mail", "message", at.message_id.as_deref()?]);
            if let Some(mailbox) = &at.mailbox_id {
                route = route.with("mailbox", mailbox);
            }
            let part = at.mime_part.clone().unwrap_or_default();
            let offset = at.start_offset.unwrap_or(0).max(0).to_string();
            Some(route.with("part", part).with("offset", offset))
        }
        "comment" => {
            let mut route = Route::of(["file", id]).with("anchorKind", "comment");
            let named = [
                ("subUnit", &at.sub_unit_id),
                ("thread", &at.thread_id),
                ("comment", &at.comment_id),
            ];
            for (name, value) in named {
                if let Some(value) = value {
                    route = route.with(name, value);
                }
            }
            Some(route)
        }
        _ => None,
    }
}

impl Communication {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = cx.observe(&goal, |_, _, cx| cx.notify());
        Self {
            brief: cx.new(|cx| Brief::new(goal.clone(), cx)),
            goal,
            _heard: heard,
        }
    }
    fn unlink(&self, binding: &Binding, name: &str, cx: &App) -> AnyElement {
        let (goal, binding) = (self.goal.clone(), binding.clone());
        Button::new(SharedString::from(format!("unlink {}", binding.id)))
            .ghost()
            .small()
            .label(cx.text("projects.panel.unlink"))
            .disabled(self.goal.read(cx).busy)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                goal.update(cx, |goal, cx| goal.unlink(&binding, window, cx));
            })
            .named(format!("unlink {name}"))
            .into_any_element()
    }
    fn draw_quote(
        &self,
        goal: &Project,
        binding: &Binding,
        edits: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let paint = cx.paint();
        let source = binding.communication.as_ref()?;
        let kind = source.anchor.kind.as_str();
        let icon = match kind {
            "message" => "forum",
            "comment" => "comment",
            "mailPart" => "mail",
            _ => return None,
        };
        let who = goal.person(&binding.added_by).map(name_of);
        let who = who.unwrap_or_else(|| cx.text("projects.summary.member").to_string());
        let quote = source
            .anchor
            .quote
            .as_ref()
            .map(|quote| quote.exact.clone())
            .unwrap_or_default();
        let when = ms(&binding.added_at)
            .map(|at| cx.short(at))
            .unwrap_or_default();
        let title = cx.text(&format!("projects.communication.kind.{kind}"));
        let by = cx.text_with(
            "projects.communication.addedBy",
            &[("name", who.clone().into())],
        );
        let see = origin(source).map(|to| {
            Button::new(SharedString::from(format!("origin {}", binding.id)))
                .ghost()
                .small()
                .label(cx.text("projects.communication.open"))
                .on_click(move |_, window, cx| open(to.clone(), window, cx))
                .named(format!("origin {quote}"))
        });
        let unlink = edits.then(|| self.unlink(binding, &quote, cx));
        Some(
            row()
                .items_start()
                .gap(px(12.))
                .py(px(10.))
                .border_t_1()
                .border_color(paint.outline_variant)
                .child(symbol(icon).size(px(20.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .child(
                            row()
                                .flex_wrap()
                                .gap(px(8.))
                                .child(title)
                                .child(person(&binding.added_by, who, None, 18., cx))
                                .child(small(format!("{by} \u{b7} {when}"), false, cx)),
                        )
                        .child(
                            div()
                                .pl(px(10.))
                                .border_l_2()
                                .border_color(paint.primary)
                                .child(quote.clone()),
                        ),
                )
                .child(row().flex_none().children(see).children(unlink))
                .into_any_element(),
        )
    }
    fn draw_room(&self, one: &Row, edits: bool, cx: &mut Context<Self>) -> AnyElement {
        let label = cx.text(&format!("projects.panel.kind.{}", one.kind.id()));
        let title = match &one.item {
            Some(item) if !item.title.is_empty() => item.title.clone(),
            Some(_) => label.to_string(),
            None => cx.text("projects.panel.unavailable").to_string(),
        };
        let start = one.item.as_ref().and_then(|item| item.start);
        let under = start.map_or(label, |at| cx.long(at));
        let unlink = edits.then(|| self.unlink(&one.binding, &title, cx));
        line(
            format!("channel {title}"),
            symbol(one.kind.icon()).size(px(20.)),
            title,
            Some(small(under, false, cx).into_any_element()),
            unlink,
            one.item.as_ref().and_then(|item| item.route.clone()),
            cx,
        )
    }
}
impl Render for Communication {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let (edits, held) = (goal.editable(), goal.keeps() == Some(true));
        let mut quotes = goal
            .bindings
            .iter()
            .filter(|binding| binding.communication.is_some())
            .cloned()
            .collect::<Vec<_>>();
        quotes.sort_by(|a, b| b.added_at.cmp(&a.added_at));
        let count = quotes.len();
        let lines = quotes
            .iter()
            .filter_map(|one| self.draw_quote(&goal, one, edits && !held, cx))
            .collect::<Vec<_>>();
        let subject = goal.title.clone();
        let mail = Button::new("search-mail")
            .ghost()
            .small()
            .icon(symbol("mail").size(px(16.)))
            .label(cx.text("projects.panel.mail"))
            .on_click(move |_, window, cx| {
                open(
                    Route::of(["mail", "", "search", subject.as_str()]),
                    window,
                    cx,
                );
            })
            .named("search-mail");
        let title = format!(
            "{} \u{b7} {count}",
            cx.text("projects.communication.excerpts")
        );
        let passages = card(cx)
            .relative()
            .p(px(16.))
            .gap(px(8.))
            .child(head(title, mail))
            .children(
                (edits && held && count > 0).then(|| quiet(cx.text("projects.head.protected"), cx)),
            )
            .children(
                (count == 0).then(|| quiet(cx.text("projects.panel.empty.communication"), cx)),
            )
            .children(lines)
            .named("passages");
        let loaded = matches!(self.goal.read(cx).rows, Loaded::Ready(_));
        let rows = self.goal.read(cx).all();
        let channels = rows
            .iter()
            .filter(|row| matches!(row.kind, Kind::Conversation | Kind::Meeting))
            .collect::<Vec<_>>();
        let add = edits.then(|| {
            let act = |id: &'static str, icon: &str, label: &str, cx: &App| {
                Button::new(id)
                    .outline()
                    .small()
                    .icon(symbol(icon).size(px(16.)))
                    .label(cx.text(label))
            };
            let (chat, meeting, now) = (self.goal.clone(), self.goal.clone(), self.goal.clone());
            row()
                .gap(px(6.))
                .child(
                    act("link-chat", "link", "projects.panel.add.conversation", cx)
                        .on_click(move |_, window, cx| {
                            link::open(&chat, Kind::Conversation, window, cx)
                        })
                        .named("link-chat"),
                )
                .child(
                    act("link-meeting", "link", "projects.panel.add.meeting", cx)
                        .on_click(move |_, window, cx| {
                            link::open(&meeting, Kind::Meeting, window, cx)
                        })
                        .named("link-meeting"),
                )
                .children(rooms::may(cx).then(|| {
                    act("meet-now", "videocam", "projects.plan.instant", cx)
                        .on_click(move |_, window, cx| rooms::begin(&now, None, window, cx))
                        .named("meet-now")
                }))
        });
        let title = format!(
            "{} \u{b7} {}",
            cx.text("projects.communication.rooms"),
            channels.len()
        );
        let none = channels.is_empty().then(|| {
            if loaded {
                quiet(cx.text("projects.communication.noRooms"), cx)
            } else {
                waiting_rows(2)
            }
        });
        let lines = channels
            .iter()
            .map(|one| self.draw_room(one, edits, cx))
            .collect::<Vec<_>>();
        let channels = card(cx)
            .p(px(16.))
            .gap(px(4.))
            .child(head(title, row().children(add)))
            .children(none)
            .children(lines);
        column()
            .gap(px(16.))
            .child(self.brief.clone())
            .child(passages)
            .child(channels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_leads_back_to_where_it_stands() {
        let mut source = Anchor::default();
        source.resource.id = "m-1".into();
        source.anchor.kind = "message".into();
        source.anchor.conversation = Some("room".into());
        let shown = |source: &Anchor| origin(source).map(|route| route.to_string());
        assert_eq!(shown(&source).as_deref(), Some("#/chat/c/room/m/m-1"));
        source.anchor.thread = Some("t".into());
        assert_eq!(shown(&source).as_deref(), Some("#/chat/c/room/t/t/m/m-1"));
        source.anchor.kind = "cell".into();
        assert_eq!(shown(&source), None);
    }
}

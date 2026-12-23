//! Who has read what one wrote. The messages in sight are asked about together, every few seconds while the window is
//! in front, and the mark at a message opens the list of its readers.

use crate::{
    new::reach,
    timeline::{Row, Timeline},
    wire::Post,
};
use gpui::{
    AnyElement, Context, EventEmitter, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::Escape,
    scroll::ScrollableElement,
    tooltip::Tooltip,
};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{column, failed, quiet, row, symbol, waiting},
    people::person,
};
use std::{collections::HashMap, time::Duration};

const AGAIN: Duration = Duration::from_secs(5);
/// The workspace answers for this many messages at once.
const TOGETHER: usize = 100;

#[derive(Default)]
pub struct Receipts {
    /// How many read each message. In a conversation of two it is one or none.
    counts: HashMap<String, i64>,
    off: bool,
}

impl Timeline {
    /// Keeps asking while the timeline is there. A conversation whose organization has no receipts is left alone.
    pub fn watch_receipts(&mut self, window: &Window, cx: &mut Context<Self>) {
        let kinds = matches!(self.room.kind(), "direct" | "group" | "space");
        if !kinds || self.room.receipts_available == Some(false) {
            self.receipts.off = true;
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let asked = this.update_in(cx, |this, window, cx| {
                    if window.is_window_active() {
                        this.ask_receipts(cx);
                    }
                    this.receipts.off
                });
                if asked.unwrap_or(true) {
                    return;
                }
                cx.background_executor().timer(AGAIN).await;
            }
        })
        .detach();
    }
    pub fn ask_receipts(&mut self, cx: &mut Context<Self>) {
        let me = &Workspace::of(cx).me.user.id;
        // A list that stands at its end says that it begins after its last row.
        let last = self.rows.len().saturating_sub(TOGETHER);
        let first = self.list.logical_scroll_top().item_ix.min(last);
        let shown = self.rows.iter().skip(first).take(TOGETHER);
        let shown = shown.filter_map(|row| match row {
            Row::Post { id, .. } => self.post(id),
            _ => None,
        });
        let shown = shown.filter(|post| post.is_mine(me) && post.is_whole());
        let messages: Vec<_> = shown.map(|post| post.id.clone()).collect();
        if messages.is_empty() {
            return;
        }
        let direct = self.room.kind() == "direct";
        let input = chat::ReceiptListInput {
            conversation: self.room.id.clone(),
            messages,
            summary: (!direct).then_some(true),
            ..Default::default()
        };
        cx.call::<chat::ReceiptList>(input, |this, answer, cx| {
            let Ok(found) = answer else { return };
            this.receipts.off = found.disabled;
            let seen = found.seen.into_iter().map(|id| (id, 1));
            let counted = found
                .counts
                .into_iter()
                .flatten()
                .map(|one| (one.message, one.count));
            this.receipts.counts.extend(seen.chain(counted));
            cx.notify();
        });
    }

    /// The mark at a message of one's own: a ring that is ticked once it was read, or with how many did.
    pub fn receipt(&self, post: &Post, cx: &mut Context<Self>) -> Option<AnyElement> {
        let paint = cx.paint();
        let mine = post.is_mine(&Workspace::of(cx).me.user.id) && post.is_whole();
        if !mine || self.receipts.off || self.room.kind() == "self" {
            return None;
        }
        let count = self.receipts.counts.get(&post.id).copied();
        let read = count.is_some_and(|count| count > 0);
        let color = if read {
            paint.primary
        } else {
            paint.on_surface_variant
        };
        let ring = row()
            .id(SharedString::from(format!("receipt {}", post.id)))
            .relative()
            .justify_center()
            .size(px(18.))
            .rounded_full()
            .border_1()
            .border_color(color)
            .text_color(color)
            .text_size(px(10.));
        if self.room.kind() == "direct" {
            let label = cx.text(if read {
                "chat.receipts.read"
            } else {
                "chat.receipts.pending"
            });
            let ring = ring.children(read.then(|| symbol("check").size(px(12.))));
            let ring =
                ring.tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx));
            return Some(
                ring.named(if read { "read" } else { "not-read" })
                    .into_any_element(),
            );
        }
        let label = match count {
            Some(count) => cx.text_with("chat.receipts.count", &[("count", count.into())]),
            None => cx.text("chat.receipts.show"),
        };
        let id = post.id.clone();
        let ring = ring
            .cursor_pointer()
            .child(count.map_or_else(|| "\u{2026}".into(), |count| count.to_string()))
            .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    this.open_readers(&id, event.position(), window, cx);
                }),
            );
        let name = count.map_or_else(|| "readers".to_owned(), |count| format!("readers {count}"));
        Some(ring.named(name).into_any_element())
    }

    pub fn open_readers(
        &mut self,
        id: &str,
        at: gpui::Point<gpui::Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (room, message) = (self.room.id.clone(), id.to_owned());
        let readers = cx.new(|cx| Readers::new(room, message, cx));
        readers.read(cx).focus.clone().focus(window, cx);
        let gone = cx.subscribe(&readers, |this, _, _: &gpui::DismissEvent, cx| {
            this.let_go(cx)
        });
        self.hold(id, at, readers.into(), vec![gone], cx);
    }
}

/// The list of those who read a message, and of those who did not yet.
struct Readers {
    room: String,
    message: String,
    unread: bool,
    people: Loaded<Vec<chat::receipt_list::Reader>>,
    totals: Option<chat::receipt_list::Totals>,
    next: Option<String>,
    focus: FocusHandle,
}
impl EventEmitter<gpui::DismissEvent> for Readers {}
impl Readers {
    fn new(room: String, message: String, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            room,
            message,
            unread: false,
            people: Loaded::Waiting,
            totals: None,
            next: None,
            focus: cx.focus_handle(),
        };
        this.read(None, cx);
        this
    }
    fn read(&mut self, after: Option<String>, cx: &mut Context<Self>) {
        let more = after.is_some();
        if !more {
            self.people = Loaded::Waiting;
        }
        let unread = self.unread;
        let input = chat::ReceiptListInput {
            conversation: self.room.clone(),
            messages: vec![self.message.clone()],
            status: Some(if unread { "unread" } else { "read" }.into()),
            after,
            ..Default::default()
        };
        cx.call::<chat::ReceiptList>(input, move |this, answer, _| {
            if this.unread != unread {
                return;
            }
            match answer {
                Ok(found) => {
                    let page = if unread {
                        found.unread.unwrap_or_default()
                    } else {
                        found.readers
                    };
                    this.totals = found.totals.or(this.totals.take());
                    this.next = found.next;
                    match this.people.ready_mut().filter(|_| more) {
                        Some(people) => people.extend(page),
                        None => this.people = Loaded::Ready(page),
                    }
                }
                Err(error) => this.people = Loaded::Failed(error),
            }
        });
    }
    fn tab(&self, unread: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (name, label) = if unread {
            ("readers-unread", "chat.unread")
        } else {
            ("readers-read", "chat.receipts.read")
        };
        let total = self
            .totals
            .as_ref()
            .map(|totals| if unread { totals.unread } else { totals.read });
        let total = total.map_or_else(|| "\u{2026}".to_owned(), |total| total.to_string());
        Button::new(name)
            .ghost()
            .small()
            .label(format!("{total} {}", cx.text(label)))
            .selected(self.unread == unread)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.unread = unread;
                this.read(None, cx);
                cx.notify();
            }))
            .named(name)
    }
}
impl Render for Readers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let body = match &self.people {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(None, cx)), cx)
                    .into_any_element()
            }
            Loaded::Ready(people) if people.is_empty() => {
                let words = if self.unread {
                    "chat.receipts.emptyUnread"
                } else {
                    "chat.receipts.empty"
                };
                div()
                    .p(px(12.))
                    .child(quiet(cx.text(words), cx))
                    .into_any_element()
            }
            Loaded::Ready(people) => {
                let rows = people.iter().map(|one| {
                    let reader = one.clone();
                    row()
                        .id(SharedString::from(one.id.clone()))
                        .relative()
                        .gap(px(10.))
                        .px(px(12.))
                        .h(px(40.))
                        .cursor_pointer()
                        .hover(|line| line.bg(cx.paint().surface_hover))
                        .child(person(
                            &one.id,
                            one.name.clone(),
                            one.picture.clone(),
                            26.,
                            cx,
                        ))
                        .child(div().truncate().child(one.name.clone()))
                        .on_click(cx.listener(move |_, _, window, cx| {
                            cx.emit(gpui::DismissEvent);
                            let own = reader.id == Workspace::of(cx).me.user.id;
                            let found = chat::recipient_search::Result {
                                kind: if own { "me" } else { "member" }.into(),
                                name: reader.name.clone(),
                                id: Some(reader.id.clone()),
                                ..Default::default()
                            };
                            reach(found, window, cx);
                        }))
                        .named(format!("reader {}", one.name))
                });
                let rows: Vec<_> = rows.collect();
                let more = self.next.clone().map(|next| {
                    Button::new("more-readers")
                        .link()
                        .label(cx.text("chat.loadMore"))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.read(Some(next.clone()), cx)),
                        )
                });
                column().children(rows).children(more).into_any_element()
            }
        };
        column()
            .track_focus(&self.focus)
            .key_context("Readers")
            .relative()
            .occlude()
            .w(px(280.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(gpui::DismissEvent)))
            .on_action(cx.listener(|_, _: &Escape, _, cx| cx.emit(gpui::DismissEvent)))
            .child(
                row()
                    .gap(px(4.))
                    .p(px(8.))
                    .child(self.tab(false, cx))
                    .child(self.tab(true, cx)),
            )
            .child(
                div()
                    .max_h(px(300.))
                    .min_h(px(64.))
                    .pb(px(6.))
                    .child(body)
                    .overflow_y_scrollbar(),
            )
            .named("readers-list")
    }
}

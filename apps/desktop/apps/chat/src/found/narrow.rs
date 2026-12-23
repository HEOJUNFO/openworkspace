//! What narrows a list: the kinds, the people, the places and the days of a search, and the state of threads.

use super::{Found, Sieve};
use crate::place::Terms;
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, px};
use gpui_component::Sizable;
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::date_picker::DatePicker;
use ows_ui::parts::{column, row};
use ows_ui::pick::choice_button;
use ows_ui::{Named, Words};
use std::collections::HashSet;

/// A button that leaves things out, or in. The one that holds now stands out.
pub fn sieve_button(name: impl Into<SharedString>, label: SharedString, on: bool) -> Button {
    let button = Button::new(name.into()).small().label(label);
    if on {
        button.primary()
    } else {
        button.outline()
    }
}

impl Found {
    /// What narrows a search.
    pub(super) fn narrows(&self, terms: &Terms, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let kinds = [
            None,
            Some("text"),
            Some("image"),
            Some("video"),
            Some("link"),
            Some("file"),
        ];
        let kinds = kinds.map(|kind| {
            let label = cx.text(&format!("chat.searchType.{}", kind.unwrap_or("all")));
            let now = terms.kind.as_deref() == kind;
            let word = kind.unwrap_or("all");
            sieve_button(format!("kind {word}"), label, now)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let kind = kind.map(str::to_owned);
                    this.look(
                        Terms {
                            kind,
                            ..this.terms(cx)
                        },
                        window,
                        cx,
                    );
                }))
                .named(format!("kind {word}"))
        });
        let book = self.book.read(cx);
        let mut rooms = vec![(None, cx.text("chat.allConversations"))];
        let mut people = vec![(None, cx.text("chat.anyone"))];
        let mut seen = HashSet::new();
        for room in book.all().iter().filter(|room| room.kind() != "ephemeral") {
            rooms.push((Some(room.id.clone()), room.name(cx)));
            for person in room
                .people()
                .iter()
                .filter(|person| seen.insert(&person.id))
            {
                people.push((Some(person.id.clone()), person.name.clone().into()));
            }
        }
        let mine = view.clone();
        let inside = choice_button("search-in", &terms.room, rooms, move |room, window, cx| {
            mine.update(cx, |this, cx| {
                this.look(
                    Terms {
                        room,
                        ..this.terms(cx)
                    },
                    window,
                    cx,
                )
            });
        });
        let from = choice_button(
            "search-from",
            &terms.sender,
            people,
            move |sender, window, cx| {
                view.update(cx, |this, cx| {
                    this.look(
                        Terms {
                            sender,
                            ..this.terms(cx)
                        },
                        window,
                        cx,
                    )
                });
            },
        );
        let days = format!(
            "{} \u{2013} {}",
            cx.text("chat.searchAfter"),
            cx.text("chat.searchBefore")
        );
        let days = DatePicker::new(&self.days)
            .placeholder(days)
            .cleanable(true)
            .small();
        column()
            .gap(px(8.))
            .px(px(16.))
            .py(px(8.))
            .child(row().flex_wrap().gap(px(6.)).children(kinds))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(inside)
                    .child(from)
                    .child(
                        div()
                            .w(px(230.))
                            .relative()
                            .child(days)
                            .named("search-days"),
                    ),
            )
            .into_any_element()
    }
    /// Whether all mentions are shown or only the ones that are not read yet.
    pub(super) fn unread_sieve(&self, cx: &mut Context<Self>) -> AnyElement {
        let button = |name: &'static str, label: &str, unread: bool, cx: &mut Context<Self>| {
            sieve_button(name, cx.text(label), self.sieve.unread == unread)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.sieve.unread = unread;
                    this.read(cx);
                }))
                .named(name)
        };
        row()
            .gap(px(6.))
            .px(px(16.))
            .pt(px(12.))
            .child(button("mentions-all", "chat.feed.all", false, cx))
            .child(button("mentions-unread", "chat.unreadOnly", true, cx))
            .into_any_element()
    }
    pub(super) fn sieves(&self, cx: &mut Context<Self>) -> AnyElement {
        let sieve = self.sieve;
        let button =
            |word: &'static str, label: &str, on: bool, next: Sieve, cx: &mut Context<Self>| {
                sieve_button(word, cx.text(label), on)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.sieve = next;
                        this.read(cx);
                    }))
                    .named(word)
            };
        let state = |resolution| Sieve {
            resolution,
            ..sieve
        };
        let followed = Sieve {
            followed: !sieve.followed,
            ..sieve
        };
        let unread = Sieve {
            unread: !sieve.unread,
            ..sieve
        };
        let open = sieve.resolution == Some("open");
        let resolved = sieve.resolution == Some("resolved");
        row()
            .flex_wrap()
            .gap(px(6.))
            .px(px(16.))
            .py(px(8.))
            .child(button(
                "threads-all",
                "chat.threadFilter.all",
                !open && !resolved,
                state(None),
                cx,
            ))
            .child(button(
                "threads-open",
                "chat.thread.open",
                open,
                state(Some("open")),
                cx,
            ))
            .child(button(
                "threads-resolved",
                "chat.thread.resolved",
                resolved,
                state(Some("resolved")),
                cx,
            ))
            .child(button(
                "threads-followed",
                "chat.following",
                sieve.followed,
                followed,
                cx,
            ))
            .child(button(
                "threads-unread",
                "chat.unreadOnly",
                sieve.unread,
                unread,
                cx,
            ))
            .into_any_element()
    }
}

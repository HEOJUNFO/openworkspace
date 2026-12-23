//! The rows of the list: one line each over its whole width, three beside an open conversation.

use super::{star, subject};
use crate::known::Listed;
use crate::{
    Mail, View,
    act::{Act, acts},
    pages::Key,
    reading,
    side::able,
    told,
};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, FontWeight, IntoElement, Role, SharedString, div,
    prelude::*, px, uniform_list,
};
use gpui_component::{checkbox::Checkbox, scroll::ScrollableElement, skeleton::Skeleton};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{chip, column, empty, failed, icon_button, row, symbol, waiting_rows},
};
use std::ops::Range;

impl Mail {
    pub(super) fn draw_rows(&mut self, beside: bool, cx: &mut Context<Self>) -> AnyElement {
        if self.pages.len() == 0 {
            if let Some(error) = &self.problem {
                let again = cx.listener(|this, _, _, cx| {
                    this.problem = None;
                    this.refresh(cx);
                });
                return failed(error, again, cx).into_any_element();
            }
            if !self.pages.is_known() {
                return waiting_rows(8).into_any_element();
            }
            let (icon, text) = match &self.view {
                View::Search(_) => ("search", "mail.web.nothingFound".to_owned()),
                View::Label(_) => ("label", "mail.web.empty.label".to_owned()),
                view => (
                    "inbox",
                    format!("mail.web.empty.{}", view.folder().unwrap_or("inbox")),
                ),
            };
            return empty(icon, cx.text(&text), None, cx)
                .named("nothing")
                .into_any_element();
        }
        let rows = uniform_list(
            "messages",
            self.pages.len(),
            cx.processor(move |this: &mut Self, range: Range<usize>, _, cx| {
                this.read_rows(range.clone(), cx);
                range
                    .map(|at| this.draw_row(at, beside, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        div()
            .id("rows")
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if this.key(&event.keystroke, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(rows)
            .vertical_scrollbar(&self.scroll)
            .into_any_element()
    }

    fn draw_row(&self, at: usize, beside: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let height = if beside { 80. } else { 42. };
        let line = div()
            .id(at)
            .w_full()
            .h(px(height))
            .border_b_1()
            .border_color(paint.outline_variant);
        let Some((mailbox, message)) = self.pages.get(at) else {
            let bar = |width: f32| Skeleton::new().w(px(width)).h(px(12.)).rounded(px(4.));
            return line
                .flex()
                .items_center()
                .gap(px(16.))
                .px(px(16.))
                .child(bar(120.))
                .child(bar(if beside { 160. } else { 420. }))
                .into_any_element();
        };
        let key: Key = (mailbox.to_owned(), message.id.clone());
        let chosen = self.chosen.contains(&key);
        let open = self
            .reading
            .as_ref()
            .is_some_and(|reading| reading.read(cx).holds(&key));
        let under = self.cursor == Some(at) && self.reading.is_none();
        let held = self.view == View::Drafts && self.held.contains(&message.id);
        let subject = subject(&message.subject, cx);
        let label = format!("{} {subject}", self.who(message, cx));
        let line = line
            .relative()
            .group("message")
            .role(Role::Button)
            .aria_label(SharedString::from(label))
            .cursor_pointer()
            .map(|line| {
                if chosen || open {
                    line.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                } else if message.unread {
                    line.hover(|line| line.bg(paint.surface_hover))
                } else {
                    // What is read stands back a little behind what is not.
                    line.bg(paint.surface_container.opacity(0.45))
                        .hover(|line| line.bg(paint.surface_hover))
                }
            })
            .when(under, |line| line.border_l_2().border_color(paint.primary))
            .when(held, |line| line.opacity(0.5))
            .on_click(cx.listener({
                let key = key.clone();
                move |this, event: &ClickEvent, window, cx| {
                    let keys = event.modifiers();
                    if keys.shift {
                        this.choose_to(at, cx);
                    } else if keys.platform || keys.control {
                        this.turn_chosen(key.clone(), cx);
                        this.cursor = Some(at);
                    } else {
                        this.open_message(key.clone(), window, cx);
                    }
                }
            }));
        let inner = if beside {
            self.draw_narrow(&key, message, chosen, cx)
        } else {
            self.draw_wide(&key, message, chosen, cx)
        };
        line.child(inner)
            .named(format!("message {}", message.subject))
            .into_any_element()
    }

    /// Who a line is about: who wrote it, or whom it was written to.
    fn who(&self, message: &Listed, cx: &App) -> String {
        if !matches!(self.view, View::Sent | View::Drafts) {
            return told::who(&message.from).0;
        }
        let to = if message.to.is_empty() {
            cx.text("mail.web.noRecipients").to_string()
        } else {
            told::names(&message.to)
        };
        cx.text_with("mail.web.toWhom", &[("to", to.into())])
            .to_string()
    }

    fn draw_tick(&self, key: &Key, message: &Listed, chosen: bool, cx: &mut Context<Self>) -> Div {
        let given = [("subject", (&message.subject).into())];
        let own = key.clone();
        div()
            .relative()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                Checkbox::new("choose")
                    .accessibility_label(cx.text_with("mail.files.select", &given))
                    .checked(chosen)
                    .on_change(cx.listener(move |this, _: &bool, _, cx| {
                        cx.stop_propagation();
                        this.turn_chosen(own.clone(), cx);
                    })),
            )
            .named(format!("tick {}", message.subject))
    }

    fn draw_star(&self, key: &Key, message: &Listed, cx: &mut Context<Self>) -> Option<Div> {
        let mailbox = self.mailbox_of(&key.0)?;
        let reason = able(mailbox, "stars").err();
        let on = message.starred == Some(true);
        let text = if on {
            "mail.web.unstar"
        } else {
            "mail.web.star"
        };
        let title = reason
            .clone()
            .flatten()
            .map_or(cx.text(text), SharedString::from);
        Some(
            star(on, title, reason.is_some(), cx, {
                let key = key.clone();
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.star(key.clone(), !on, window, cx);
                })
            })
            .named(format!("star {}", message.subject)),
        )
    }

    fn draw_wide(&self, key: &Key, message: &Listed, chosen: bool, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let weight = if message.unread {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        };
        let quiet_ink = if chosen {
            paint.on_primary_container
        } else {
            paint.on_surface_variant
        };
        let draft = self.view == View::Drafts;
        let files = reading::files::pills(message, key, cx);
        let preview = message
            .preview
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let unread = message.unread;
        let quick = acts(self.mailbox_of(&key.0), &self.view, unread);
        let quick: Vec<_> = quick
            .into_iter()
            .filter(|act| *act != Act::Spam)
            .map(|act| {
                let (name, icon, text) = act.looks();
                let key = key.clone();
                icon_button(name, icon, cx.text(text))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.act(vec![key.clone()], act, window, cx);
                    }))
                    .named(format!("quick {name}"))
            })
            .collect();
        row()
            .size_full()
            .pl(px(16.))
            .pr(px(12.))
            .gap(px(10.))
            .child(self.draw_tick(key, message, chosen, cx))
            .children(self.draw_star(key, message, cx))
            .child(
                div()
                    .w(px(190.))
                    .flex_none()
                    .truncate()
                    .font_weight(weight)
                    .when(draft, |who| who.text_color(paint.error))
                    .child(if draft {
                        cx.text("mail.web.draftMark").to_string()
                    } else {
                        self.who(message, cx)
                    }),
            )
            .children(self.draw_label_chips(message, cx))
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_none()
                            .max_w(gpui::relative(0.7))
                            .truncate()
                            .font_weight(weight)
                            .child(subject(&message.subject, cx)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(quiet_ink)
                            .child(preview),
                    ),
            )
            .children(files)
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(px(110.))
                    .h_full()
                    .child(
                        row()
                            .absolute()
                            .size_full()
                            .justify_end()
                            .text_size(px(12.))
                            .font_weight(weight)
                            .group_hover("message", |time| time.opacity(0.))
                            .child(cx.short(message.received_at)),
                    )
                    .child(
                        row()
                            .absolute()
                            .size_full()
                            .justify_end()
                            .opacity(0.)
                            .group_hover("message", |quick| quick.opacity(1.))
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .children(quick),
                    ),
            )
    }

    fn draw_narrow(
        &self,
        key: &Key,
        message: &Listed,
        chosen: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let weight = if message.unread {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        };
        let preview = message
            .preview
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let holds = message.has_attachment == Some(true);
        row()
            .size_full()
            .items_start()
            .pl(px(12.))
            .pr(px(12.))
            .pt(px(9.))
            .gap(px(8.))
            .child(
                div()
                    .pt(px(2.))
                    .child(self.draw_tick(key, message, chosen, cx)),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(1.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(weight)
                                    .child(self.who(message, cx)),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(12.))
                                    .child(cx.short(message.received_at)),
                            ),
                    )
                    .child(
                        row()
                            .gap(px(6.))
                            .children(self.draw_label_chips(message, cx))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(weight)
                                    .child(subject(&message.subject, cx)),
                            )
                            .children(holds.then(|| symbol("attach_file").size(px(16.)))),
                    )
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .text_size(px(12.))
                            .opacity(0.85)
                            .child(preview),
                    ),
            )
            .children(self.draw_star(key, message, cx))
    }

    fn draw_label_chips(&self, message: &Listed, cx: &App) -> Vec<Div> {
        let paint = cx.paint();
        let carried = message.labels.as_deref().unwrap_or_default();
        let shown = self.labels.iter().filter(|label| {
            carried.contains(&label.id) && self.view != View::Label(label.id.clone())
        });
        shown
            .take(2)
            .map(|label| {
                chip(
                    label.name.clone(),
                    paint.secondary_container,
                    paint.on_secondary_container,
                )
                .max_w(px(110.))
                .truncate()
            })
            .collect()
    }
}

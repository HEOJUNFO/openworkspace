//! The list of messages: one line each while nothing is open, and three beside an open conversation or in a small
//! window.

mod rows;

use crate::{
    ALL, Mail, View,
    act::{Act, acts},
    pages::Key,
    side::able,
};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, SharedString, Window, div, prelude::*,
    px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    menu::DropdownMenu,
};
use ows_ui::{
    Loaded, Named, Paints, Route, Words,
    parts::{
        banner, column, empty, failed, heading, icon_button, main_head, quiet, row, symbol,
        waiting_rows,
    },
    workspace::open_in_browser,
};

/// How wide the list is beside an open conversation.
const BESIDE: f32 = 380.;
/// How wide the assistant's panel is.
pub(crate) const PANEL: f32 = 320.;

/// The room for the mail beside the rail and the folders.
fn room(window: &Window) -> f32 {
    f32::from(window.viewport_size().width) - 272. - 60.
}
/// Whether the window is too small for a conversation with the assistant's panel beside it.
pub(crate) fn panel_alone(window: &Window) -> bool {
    room(window) < PANEL + 360.
}

impl Mail {
    pub(crate) fn draw_main(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if let Some(instead) = self.draw_not_ready(cx) {
            return instead;
        }
        let beside = self.reading.is_some();
        let panel = if self.panel.is_some() { PANEL } else { 0. };
        // Without room for both, the conversation stands in the list's place.
        let room = room(window) - panel;
        let hidden = beside && room < BESIDE + 420.;
        // One line has to hold the sender, the subject, the files and the time.
        let narrow = beside || room < 640.;
        let list = (!hidden).then(|| {
            column()
                .h_full()
                .min_w_0()
                .map(|list| {
                    if beside {
                        list.w(px(BESIDE)).flex_none()
                    } else {
                        list.flex_1()
                    }
                })
                .when(beside, |list| {
                    list.border_r_1().border_color(cx.paint().outline_variant)
                })
                .children(self.draw_bar(beside, cx))
                .children(self.draw_notes(cx))
                .child(self.draw_rows(narrow, cx))
        });
        column()
            .size_full()
            .child(self.draw_head(cx))
            .child(
                row()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .children(list)
                    .children(
                        self.reading
                            .clone()
                            .map(|reading| div().flex_1().min_w_0().h_full().child(reading)),
                    ),
            )
            .children(self.draw_options(cx))
            .into_any_element()
    }

    /// What stands in place of the list while there is no mailbox to show.
    fn draw_not_ready(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let again =
            |this: &mut Self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
                this.read(window, cx);
            };
        match (&self.mailboxes, &self.status) {
            (Loaded::Failed(error), _) => {
                return Some(failed(error, cx.listener(again), cx).into_any_element());
            }
            (Loaded::Waiting, _) => return Some(waiting_rows(8).into_any_element()),
            (Loaded::Ready(all), _) if !all.is_empty() => return None,
            (_, Loaded::Failed(error)) => {
                return Some(failed(error, cx.listener(again), cx).into_any_element());
            }
            (_, Loaded::Waiting) => return Some(waiting_rows(8).into_any_element()),
            _ => {}
        }
        let status = self.status.ready()?;
        let ways = status.connect.as_deref().unwrap_or_default();
        let connects = ways.iter().any(|way| way.available);
        let (title, lead) = if connects {
            ("mail.web.noMailbox", cx.text("mail.web.noMailboxConnect"))
        } else if status.ready {
            ("mail.web.noMailbox", cx.text("mail.web.noMailboxHint"))
        } else if let Some(reason) = &status.reason {
            ("mail.web.notReady", reason.clone().into())
        } else if status.self_hosted {
            ("mail.web.notSetUp", cx.text("mail.web.serverMissing"))
        } else {
            ("mail.web.notSetUp", cx.text("mail.web.hostingUnavailable"))
        };
        let add = connects.then(|| {
            Button::new("add-first")
                .primary()
                .icon(symbol("open_in_new").size(px(18.)))
                .label(cx.text("mail.add.add"))
                .on_click(|_, _, cx| {
                    open_in_browser(&Route::of(["mail"]).with("setup", "1"), cx);
                })
                .named("add-first")
        });
        Some(
            empty("mail", cx.text(title), Some(lead), cx)
                .children(add)
                .named("no-mailbox")
                .into_any_element(),
        )
    }

    fn title(&self, cx: &App) -> SharedString {
        match &self.view {
            View::Search(query) => cx.text_with("mail.web.results", &[("query", query.into())]),
            View::Label(id) => {
                let label = self.labels.iter().find(|label| label.id == *id);
                label.map_or("".into(), |label| label.name.clone().into())
            }
            _ if self.mailbox == ALL => cx.text("mail.web.allInboxes"),
            view => cx.text(&format!("mail.folder.{}", view.folder().unwrap_or("inbox"))),
        }
    }

    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let assistant = self
            .status
            .ready()
            .and_then(|status| status.assistant.as_ref());
        let helps = assistant.is_some_and(|assistant| assistant.state == "ready");
        main_head(cx)
            .child(
                div()
                    .max_w(px(260.))
                    .min_w_0()
                    .child(heading(self.title(cx))),
            )
            .children(
                (self.pages.is_known())
                    .then(|| quiet(self.pages.total().to_string(), cx).text_size(px(14.))),
            )
            .child(div().flex_1())
            .child(self.draw_search(cx))
            .children(helps.then(|| {
                icon_button(
                    "assistant-panel",
                    "diamond_shine",
                    cx.text("mail.ai.panel.open"),
                )
                .selected(self.panel.is_some())
                .on_click(cx.listener(|this, _, window, cx| this.turn_panel(window, cx)))
                .named("assistant-panel")
            }))
            .child(
                icon_button("refresh", "refresh", cx.text("mail.web.refresh"))
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))
                    .named("refresh"),
            )
    }

    /// The bar over the rows: what is done with those that are chosen.
    fn draw_bar(&self, beside: bool, cx: &mut Context<Self>) -> Option<Div> {
        if self.pages.len() == 0 {
            return None;
        }
        let paint = cx.paint();
        let many = self.chosen.len();
        let here = self.pages.here().count();
        let all = Checkbox::new("choose-all")
            .accessibility_label(cx.text("mail.files.selectPage"))
            .checked(many > 0 && many == here)
            .indeterminate(many > 0 && many < here)
            .on_change(cx.listener(|this, on: &bool, _, cx| {
                this.chosen.clear();
                if *on {
                    let here = this.pages.here();
                    let keys = here.map(|(mailbox, one)| (mailbox.to_owned(), one.id.clone()));
                    this.chosen = keys.collect();
                }
                cx.notify();
            }));
        let bar = row()
            .flex_none()
            .h(px(40.))
            .pl(px(16.))
            .pr(px(8.))
            .gap(px(2.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(div().relative().mr(px(8.)).child(all).named("choose-all"));
        if many == 0 {
            let hint = if beside {
                "mail.files.hintShort"
            } else {
                "mail.files.hint"
            };
            return Some(bar.child(quiet(cx.text(hint), cx).truncate()));
        }
        let unread = self.pages.here().any(|(mailbox, message)| {
            message.unread
                && self
                    .chosen
                    .contains(&(mailbox.to_owned(), message.id.clone()))
        });
        let mailbox = self
            .chosen
            .iter()
            .next()
            .and_then(|key| self.mailbox_of(&key.0));
        let labels = mailbox.is_some_and(|mailbox| able(mailbox, "labels").is_ok());
        let buttons = acts(mailbox, &self.view, unread).into_iter().map(|act| {
            let (name, icon, text) = act.looks();
            icon_button(name, icon, cx.text(text))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(this.chosen.iter().cloned().collect(), act, window, cx);
                }))
                .named(format!("all {name}"))
        });
        let buttons: Vec<_> = buttons.collect();
        let mail = cx.entity();
        let label = (labels && self.mailbox != ALL).then(|| {
            let chosen: Vec<_> = self.chosen.iter().map(|key| key.1.clone()).collect();
            let carried = self
                .pages
                .here()
                .filter(|(_, message)| chosen.contains(&message.id));
            let carried: Vec<_> = carried
                .map(|(_, message)| message.labels.clone().unwrap_or_default())
                .collect();
            div().relative().named("all label").child(
                icon_button("label", "label", cx.text("mail.label.labels")).dropdown_menu(
                    move |menu, _, cx| {
                        Self::label_menu(&mail, chosen.clone(), carried.clone(), menu, cx)
                    },
                ),
            )
        });
        Some(
            bar.bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(
                    div()
                        .pr(px(8.))
                        .flex_none()
                        .child(cx.text_with("mail.files.chosen", &[("count", many.into())])),
                )
                .children(buttons)
                .children(label)
                .child(div().flex_1())
                .child(
                    icon_button("clear", "close", cx.text("mail.files.clear"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.chosen.clear();
                            cx.notify();
                        }))
                        .named("clear"),
                ),
        )
    }

    fn draw_notes(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![];
        if let Some(mailbox) = self.readable().find(|mailbox| {
            mailbox.state.as_deref() == Some("reconnect")
                && (self.mailbox == ALL || self.mailbox == mailbox.address)
        }) {
            let given = [("address", (&mailbox.address).into())];
            let strip = banner(
                "warning",
                cx.text_with("mail.web.reconnectSays", &given),
                cx,
            );
            out.push(
                strip
                    .child(
                        Button::new("reconnect")
                            .small()
                            .outline()
                            .icon(symbol("open_in_new").size(px(16.)))
                            .label(cx.text("mail.web.reconnect"))
                            .on_click(|_, _, cx| {
                                open_in_browser(&Route::of(["mail"]).with("setup", "1"), cx);
                            }),
                    )
                    .into_any_element(),
            );
        }
        let note = match self.view {
            View::Trash => Some("mail.web.trashNote"),
            View::Spam => Some("mail.web.spamNote"),
            _ => None,
        };
        out.extend(note.map(|note| banner("info", cx.text(note), cx).into_any_element()));
        out
    }

    fn turn_chosen(&mut self, key: Key, cx: &mut Context<Self>) {
        if !self.chosen.remove(&key) {
            self.chosen.insert(key);
        }
        cx.notify();
    }
    /// Chooses everything from the last row that was touched to this one.
    fn choose_to(&mut self, at: usize, cx: &mut Context<Self>) {
        let from = self.cursor.unwrap_or(at);
        for at in from.min(at)..=from.max(at) {
            self.chosen.extend(self.pages.key(at));
        }
        self.cursor = Some(at);
        cx.notify();
    }

    /// What a key does in the list. Answers whether it was one of the list's.
    fn key(&mut self, key: &gpui::Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if key.modifiers.platform || key.modifiers.control || key.modifiers.alt {
            return false;
        }
        let at = self.cursor;
        match key.key.as_str() {
            "down" | "up" => {
                let last = self.pages.len().saturating_sub(1);
                let next = match (at, key.key.as_str()) {
                    (None, _) => 0,
                    (Some(at), "down") => (at + 1).min(last),
                    (Some(at), _) => at.saturating_sub(1),
                };
                if key.modifiers.shift {
                    self.choose_to(next, cx);
                }
                self.cursor = Some(next);
                self.scroll
                    .scroll_to_item(next, gpui::ScrollStrategy::Nearest);
                if self.reading.is_some()
                    && self.view != View::Drafts
                    && let Some(key) = self.pages.key(next)
                {
                    self.open_message(key, window, cx);
                }
            }
            "enter" => {
                if let Some(key) = at.and_then(|at| self.pages.key(at)) {
                    self.open_message(key, window, cx);
                }
            }
            "space" => {
                if let Some(key) = at.and_then(|at| self.pages.key(at)) {
                    self.turn_chosen(key, cx);
                }
            }
            "escape" if !self.chosen.is_empty() => self.chosen.clear(),
            "escape" if self.reading.is_some() => self.close_reading(window, cx),
            "backspace" | "delete" => {
                let under = at.and_then(|at| self.pages.key(at));
                let keys: Vec<_> = if self.chosen.is_empty() {
                    under.into_iter().collect()
                } else {
                    self.chosen.iter().cloned().collect()
                };
                let mailbox = keys.first().and_then(|key| self.mailbox_of(&key.0));
                if acts(mailbox, &self.view, false).contains(&Act::Trash) {
                    self.act(keys, Act::Trash, window, cx);
                }
            }
            _ => return false,
        }
        cx.notify();
        true
    }

    /// Opens the message after the one that has just left, or the last one there is.
    pub(crate) fn read_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let at = self
            .cursor
            .map(|at| at.min(self.pages.len().saturating_sub(1)));
        match at
            .and_then(|at| self.pages.key(at))
            .filter(|_| self.view != View::Drafts)
        {
            Some(key) => self.open_message(key, window, cx),
            None => self.close_reading(window, cx),
        }
    }
}

pub(crate) fn subject(subject: &str, cx: &App) -> SharedString {
    if subject.trim().is_empty() {
        cx.text("mail.web.noSubject")
    } else {
        subject.to_owned().into()
    }
}

/// The star of a message, which says why where the mailbox has none.
pub(crate) fn star(
    on: bool,
    title: SharedString,
    disabled: bool,
    cx: &App,
    turn: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let paint = cx.paint();
    let icon = if on { "star-fill" } else { "star" };
    let ink = if on {
        paint.warning
    } else {
        paint.on_surface_variant
    };
    div()
        .relative()
        .flex_none()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            icon_button("star", icon, title)
                .icon(symbol(icon).size(px(18.)).text_color(ink))
                .disabled(disabled)
                .on_click(turn),
        )
}

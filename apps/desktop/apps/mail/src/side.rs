//! The mailboxes, folders and labels on the left.

use crate::known::{Label, Mailbox};
use crate::{ALL, Mail, View, compose::Start};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    menu::{DropdownMenu, PopupMenuItem},
    scroll::ScrollableElement,
};
use ows_api::mail::{
    AccountRemove, AccountRemoveInput, ExternalSync, ExternalSyncInput, LabelCreate,
    LabelCreateInput, LabelDelete, LabelDeleteInput, LabelRename, LabelRenameInput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words,
    parts::{
        Ask, column, confirm, count, menu_item, row, side, side_button, side_head, side_row,
        side_section, symbol, toast, toast_problem,
    },
    workspace::open_in_browser,
};

/// Whether a mailbox can do something, or why not.
pub(crate) fn able(mailbox: &Mailbox, ability: &str) -> Result<(), Option<String>> {
    let known = mailbox.abilities.as_ref();
    let found = known.and_then(|all| all.iter().find(|one| one.ability == ability));
    match found {
        Some(found) if found.available => Ok(()),
        Some(found) => Err(found.reason.clone()),
        None => Err(None),
    }
}

/// Where a mailbox is kept, by its provider's id.
pub(crate) fn provider(provider: &str, cx: &App) -> SharedString {
    let known = ["native", "gmail", "microsoft", "imap"];
    match known.iter().find(|known| **known == provider) {
        Some(known) => cx.text(&format!("mail.provider.{known}")),
        None => provider.to_owned().into(),
    }
}

impl Mail {
    pub(crate) fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let write = side_button("compose", "edit", cx.text("mail.web.compose"), cx)
            .disabled(self.sender().is_none())
            .on_click(cx.listener(|this, _, window, cx| {
                this.compose(Start::New, None, window, cx);
            }))
            .named("compose");
        let actions = row().child(self.draw_settings_menu(cx)).child(write);
        let inside = match &self.mailboxes {
            Loaded::Ready(all) if !all.is_empty() => column()
                .size_full()
                .overflow_y_scrollbar()
                .pb(px(12.))
                .child(self.draw_mailboxes(cx))
                .children(self.draw_account(cx))
                .children(self.draw_folders(cx))
                .children(self.draw_labels(cx))
                .into_any_element(),
            _ => div().into_any_element(),
        };
        side(cx)
            .child(side_head(cx.text("mail.name"), actions))
            .child(div().flex_1().min_h_0().child(inside))
    }

    /// The mailbox that is open, and a menu of the others.
    fn draw_mailboxes(&self, cx: &mut Context<Self>) -> AnyElement {
        let many = self.readable().count();
        let all: i64 = self.unread.values().sum();
        let mut entries: Vec<(String, SharedString, SharedString, i64)> = vec![];
        if many > 1 {
            let hint = cx.text_with("mail.web.allInboxesHint", &[("count", many.into())]);
            entries.push((ALL.into(), cx.text("mail.web.allInboxes"), hint, all));
        }
        for mailbox in self.readable() {
            let note = if mailbox.state.as_deref() == Some("reconnect") {
                cx.text("mail.web.reconnectNeeded")
            } else {
                match (mailbox.kind.as_str(), mailbox.rights.send_as) {
                    ("shared", Some(true)) => cx.text("mail.web.sharedSend"),
                    ("shared", _) => cx.text("mail.web.sharedRead"),
                    ("delegated", _) => cx.text("mail.web.sharedByProvider"),
                    _ => mailbox.address.clone().into(),
                }
            };
            let unread = self.unread.get(&mailbox.address).copied().unwrap_or(0);
            entries.push((
                mailbox.address.clone(),
                mailbox.name.clone().into(),
                note,
                unread,
            ));
        }
        let open = entries.iter().find(|entry| entry.0 == self.mailbox);
        let (name, address) = match open {
            Some((address, name, hint, _)) if address == ALL => (name.clone(), hint.clone()),
            Some((address, name, ..)) => (name.clone(), address.clone().into()),
            None => Default::default(),
        };
        let connects = self.status.ready().is_some_and(|status| {
            let ways = status.connect.as_deref().unwrap_or_default();
            ways.iter().any(|way| way.available)
        });
        let this = cx.entity();
        let button = Button::new("mailboxes")
            .custom(self.on_side(cx))
            .w_full()
            .h(px(48.))
            .accessibility_label(cx.text_with(
                "mail.web.mailboxMenu",
                &[("address", address.to_string().into())],
            ))
            .child(
                row()
                    .w_full()
                    .gap(px(8.))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .items_start()
                            .child(div().w_full().truncate().text_left().child(name))
                            .child(
                                div()
                                    .w_full()
                                    .truncate()
                                    .text_left()
                                    .text_size(px(12.))
                                    .opacity(0.8)
                                    .child(address),
                            ),
                    )
                    .child(symbol("keyboard_arrow_down").size(px(18.))),
            )
            .dropdown_menu(move |menu, _, cx| {
                let menu = menu.min_w(px(280.)).scrollable(true);
                let menu = entries
                    .iter()
                    .fold(menu, |menu, (address, name, note, unread)| {
                        let (this, to) = (this.clone(), address.clone());
                        let (name, note, unread) = (name.clone(), note.clone(), *unread);
                        let tour = format!("mailbox {address}");
                        menu.item(
                            PopupMenuItem::element(move |_, cx| {
                                row()
                                    .relative()
                                    .w_full()
                                    .py(px(4.))
                                    .gap(px(12.))
                                    .child(
                                        column()
                                            .flex_1()
                                            .min_w_0()
                                            .child(name.clone())
                                            .child(ows_ui::parts::quiet(note.clone(), cx)),
                                    )
                                    .children((unread > 0).then(|| unread.to_string()))
                                    .named(tour.clone())
                            })
                            .on_click(move |_, window, cx| {
                                this.update(cx, |this, cx| {
                                    this.show(to.clone(), View::Inbox, window, cx);
                                });
                            }),
                        )
                    });
                if !connects {
                    return menu;
                }
                menu.separator().item(
                    menu_item("add-mailbox", "open_in_new", cx.text("mail.web.addMailbox"))
                        .on_click(|_, _, cx| {
                            open_in_browser(&Route::of(["mail"]).with("setup", "1"), cx);
                        }),
                )
            });
        div()
            .relative()
            .px(px(8.))
            .pb(px(8.))
            .child(button)
            .named("mailboxes")
            .into_any_element()
    }

    /// Where a mailbox outside the workspace is kept, and when it was last looked at.
    fn draw_account(&self, cx: &mut Context<Self>) -> Option<Div> {
        let mailbox = self
            .current()
            .filter(|mailbox| mailbox.provider != "native")?;
        let at = provider(&mailbox.provider, cx);
        let last = mailbox.sync.as_ref().and_then(|sync| sync.last_synced_at);
        let last = match last {
            Some(at) => cx.text_with(
                "mail.web.lastSyncedAt",
                &[("time", cx.long(at).as_ref().into())],
            ),
            None => cx.text("mail.web.notSyncedYet"),
        };
        let line =
            |text: SharedString| div().truncate().text_size(px(12.)).opacity(0.8).child(text);
        let sync = side_button("sync", "sync", cx.text("mail.web.syncNow"), cx)
            .loading(self.syncing)
            .on_click(cx.listener(|this, _, window, cx| this.sync(window, cx)))
            .named("sync");
        let remove = side_button(
            "disconnect",
            "logout",
            cx.text("mail.web.disconnectMailbox"),
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| this.ask_disconnect(window, cx)))
        .named("disconnect");
        Some(
            row()
                .px(px(16.))
                .pb(px(8.))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(line(cx.text_with(
                            "mail.web.connectedAt",
                            &[("provider", at.as_ref().into())],
                        )))
                        .child(line(last)),
                )
                .child(sync)
                .child(remove),
        )
    }
    fn sync(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.syncing = true;
        let input = ExternalSyncInput {
            mailbox: self.mailbox.clone(),
        };
        cx.call_in::<ExternalSync>(window, input, |this, answer, window, cx| {
            this.syncing = false;
            match answer {
                Ok(done) => {
                    let given = [
                        ("count", done.inbox_total.into()),
                        ("unread", done.inbox_unread.into()),
                    ];
                    toast(cx.text_with("mail.web.syncedNotice", &given), window, cx);
                    this.read(window, cx);
                    this.refresh(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }
    fn ask_disconnect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.mailbox.clone();
        let lead = cx.text_with(
            "mail.web.removeConfirm",
            &[("address", address.to_string().into())],
        );
        let (title, this) = (cx.text("mail.web.disconnectMailbox"), cx.entity());
        confirm(
            title.clone(),
            lead,
            title,
            true,
            move |window, cx| {
                let input = AccountRemoveInput {
                    address: address.clone(),
                };
                this.update(cx, |_, cx| {
                    cx.call_in::<AccountRemove>(window, input, |this, answer, window, cx| {
                        match answer {
                            Ok(_) => {
                                this.mailbox.clear();
                                this.read(window, cx);
                            }
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                });
            },
            window,
            cx,
        );
    }

    fn draw_folders(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let all = self.mailbox == ALL;
        let shown = View::FOLDERS
            .iter()
            .filter(|(view, ..)| !all || *view == View::Inbox);
        let rows = shown.map(|(view, folder, icon)| {
            let known = self.folders.iter().find(|known| known.folder == *folder);
            let held = self.held.len() as i64;
            let waits = match view {
                View::Inbox if all => self.unread.values().sum(),
                View::Inbox => known.map_or(0, |known| known.unread),
                View::Drafts => known.map_or(0, |known| known.total - held),
                View::Spam => known.map_or(0, |known| known.total),
                _ => 0,
            };
            let waits = usize::try_from(waits).unwrap_or(0);
            let open = self.view == *view;
            let view = view.clone();
            let mark = if matches!(view, View::Inbox) {
                count(waits, cx).map(IntoElement::into_any_element)
            } else {
                (waits > 0).then(|| {
                    div()
                        .text_size(px(12.))
                        .opacity(0.8)
                        .child(waits.to_string())
                        .into_any_element()
                })
            };
            side_row(*folder, open, cx)
                .child(symbol(icon).size(px(18.)))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .child(cx.text(&format!("mail.folder.{folder}"))),
                )
                .children(mark)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show(this.mailbox.clone(), view.clone(), window, cx);
                }))
                .named(format!("folder {folder}"))
                .into_any_element()
        });
        rows.collect()
    }

    fn draw_labels(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(mailbox) = self.current() else {
            return vec![];
        };
        let labels = able(mailbox, "labels");
        if labels == Err(None) {
            return vec![];
        }
        let reason = labels.err().flatten();
        let title = reason
            .clone()
            .map_or(cx.text("mail.label.createNew"), SharedString::from);
        let create = side_button("new-label", "add", title, cx)
            .disabled(reason.is_some())
            .on_click(cx.listener(|this, _, window, cx| this.ask_label(None, vec![], window, cx)))
            .named("new-label");
        let head = row()
            .justify_between()
            .pr(px(8.))
            .child(side_section(cx.text("mail.label.labels")))
            .child(create)
            .into_any_element();
        let none = (self.labels.is_empty() && reason.is_none()).then(|| {
            div()
                .px(px(20.))
                .text_size(px(12.))
                .opacity(0.8)
                .child(cx.text("mail.label.none"))
                .into_any_element()
        });
        let rows: Vec<_> = self
            .labels
            .iter()
            .map(|label| self.draw_label(label, cx))
            .collect();
        [head].into_iter().chain(none).chain(rows).collect()
    }

    fn draw_label(&self, label: &Label, cx: &mut Context<Self>) -> AnyElement {
        let view = View::Label(label.id.clone());
        let open = self.view == view;
        let (this, own) = (cx.entity(), label.clone());
        let button = side_button("label-menu", "more_vert", cx.text("mail.files.actions"), cx)
            .dropdown_menu(move |menu, _, cx| {
                let (rename, delete) = (own.clone(), own.clone());
                let (first, second) = (this.clone(), this.clone());
                let named = |id: &str, cx: &App| cx.text_with(id, &[("name", (&own.name).into())]);
                menu.item(
                    menu_item("rename-label", "edit", named("mail.label.rename", cx)).on_click(
                        move |_, window, cx| {
                            first.update(cx, |this, cx| {
                                this.ask_label(Some(rename.clone()), vec![], window, cx);
                            });
                        },
                    ),
                )
                .item(
                    menu_item("delete-label", "delete", named("mail.label.delete", cx)).on_click(
                        move |_, window, cx| {
                            second.update(cx, |this, cx| {
                                this.ask_delete_label(&delete, window, cx);
                            });
                        },
                    ),
                )
            });
        let menu = div()
            .relative()
            .named(format!("label-menu {}", label.name))
            // The menu's button is no click on the label.
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(button);
        let unread = label.unread.filter(|unread| *unread > 0);
        side_row(SharedString::from(label.id.clone()), open, cx)
            .pr(px(0.))
            .child(symbol("label").size(px(18.)))
            .child(div().flex_1().truncate().child(label.name.clone()))
            .children(unread.map(|unread| {
                div()
                    .text_size(px(12.))
                    .opacity(0.8)
                    .child(unread.to_string())
            }))
            .child(menu)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.show(this.mailbox.clone(), view.clone(), window, cx);
            }))
            .named(format!("label {}", label.name))
            .into_any_element()
    }

    /// Asks for a label's name: a new one, which `messages` then carry, or another for one there is.
    pub(crate) fn ask_label(
        &mut self,
        label: Option<Label>,
        messages: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name: Entity<InputState> = cx.new(|cx| InputState::new(window, cx));
        name.update(cx, |name, cx| {
            if let Some(label) = &label {
                name.set_value(label.name.clone(), window, cx);
            }
            name.focus(window, cx);
            name.select_all(window, cx);
        });
        let (title, action) = match label {
            Some(_) => ("mail.label.renameTitle", "mail.label.save"),
            None => ("mail.label.newTitle", "mail.label.create"),
        };
        let (lead, field) = (cx.text("mail.label.nameField"), name.clone());
        let this = cx.entity();
        Ask::new(cx.text(title), cx.text(action)).width(400.).open(
            move |_, cx| {
                let input = div()
                    .relative()
                    .child(Input::new(&field))
                    .named("label-name");
                ows_ui::parts::field(lead.clone(), input, cx).into_any_element()
            },
            move |window, cx| {
                let name = name.read(cx).value().trim().to_owned();
                if name.is_empty() {
                    return false;
                }
                let (label, messages) = (label.clone(), messages.clone());
                this.update(cx, |this, cx| {
                    this.name_label(label, name, messages, window, cx)
                });
                true
            },
            window,
            cx,
        );
    }
    fn name_label(
        &mut self,
        label: Option<Label>,
        name: String,
        messages: Vec<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let mailbox = self.mailbox.clone();
        if let Some(label) = label {
            let input = LabelRenameInput {
                mailbox,
                label: label.id,
                name,
            };
            return cx.call_in::<LabelRename>(
                window,
                input,
                |this, answer, window, cx| match answer {
                    Ok(_) => this.refresh(cx),
                    Err(error) => toast_problem(&error, window, cx),
                },
            );
        }
        let input = LabelCreateInput { mailbox, name };
        cx.call_in::<LabelCreate>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(made) if !messages.is_empty() => {
                    this.label(messages, made.label.id, true, window, cx);
                }
                Ok(_) => this.refresh(cx),
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }
    fn ask_delete_label(&mut self, label: &Label, window: &mut Window, cx: &mut Context<Self>) {
        let given = [("name", (&label.name).into())];
        let lead = cx.text_with("mail.label.deleteConfirm", &given);
        let (this, label) = (cx.entity(), label.id.clone());
        confirm(
            cx.text("mail.label.deleteTitle"),
            lead,
            cx.text("mail.web.delete"),
            true,
            move |window, cx| {
                let id = label.clone();
                this.update(cx, |this, cx| {
                    let input = LabelDeleteInput {
                        mailbox: this.mailbox.clone(),
                        label: id.clone(),
                    };
                    cx.call_in::<LabelDelete>(window, input, move |this, answer, window, cx| {
                        match answer {
                            Ok(_) if this.view == View::Label(id) => {
                                this.show(this.mailbox.clone(), View::Inbox, window, cx);
                            }
                            Ok(_) => this.refresh(cx),
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                });
            },
            window,
            cx,
        );
    }

    /// The colors of a button on the list on the left.
    fn on_side(&self, cx: &App) -> gpui_component::button::ButtonCustomVariant {
        let paint = cx.paint();
        gpui_component::button::ButtonCustomVariant::new(cx)
            .color(gpui::transparent_black())
            .foreground(paint.on_chrome_container)
            .hover(paint.on_chrome_container.opacity(0.12))
            .active(paint.on_chrome_container.opacity(0.2))
    }
}

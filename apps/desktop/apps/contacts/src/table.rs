//! The person's own contacts as a table: a letter where a new one begins, the columns the person wants, and what can
//! be done with those that are chosen.

use crate::known::Contact;
use crate::{Contacts, facts};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, IntoElement, Role, SharedString, Window, div,
    prelude::*, px, uniform_list,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::contacts::{
    ContactHide, ContactHideInput, ContactList, ContactListInput, ContactUpdate, ContactUpdateInput,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words, open,
    parts::{
        avatar, empty, failed, icon_button, menu_item, quiet, row, symbol, toast, toast_problem,
        waiting_rows,
    },
};
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// What a column of the table shows.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Column {
    Email,
    Phone,
    Work,
    Labels,
}
impl Column {
    pub const ALL: [Self; 4] = [Self::Email, Self::Phone, Self::Work, Self::Labels];
    pub fn text(self) -> &'static str {
        match self {
            Self::Email => "contacts.email",
            Self::Phone => "contacts.phone",
            Self::Work => "contacts.titleCompany",
            Self::Labels => "contacts.labels",
        }
    }
}

/// How the person wants the table. It is kept on this computer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Looks {
    pub compact: bool,
    pub columns: [Column; 4],
}
impl Default for Looks {
    fn default() -> Self {
        Self {
            compact: false,
            columns: Column::ALL,
        }
    }
}
impl Looks {
    /// Puts a column in a place; the one that was there takes its place.
    pub fn put(&mut self, at: usize, column: Column) {
        if let Some(from) = self.columns.iter().position(|one| *one == column) {
            self.columns.swap(from, at);
        }
    }
}

/// Narrower than this, a table has room for the first column alone.
const ROOM: f32 = 760.;

impl Contacts {
    pub(crate) fn draw_book(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        match &self.book {
            Loaded::Failed(error) => {
                return failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                    .into_any_element();
            }
            Loaded::Waiting => return waiting_rows(8).into_any_element(),
            Loaded::Ready(people) if people.is_empty() => {
                return self.draw_no_contacts(cx).into_any_element();
            }
            Loaded::Ready(_) => {}
        }
        let beside = if self.shown.is_some() { 380. } else { 0. };
        let room = f32::from(window.viewport_size().width) - 272. - 60. - beside;
        let columns = if room < ROOM { 1 } else { 4 };
        let height = if self.looks.compact { 36. } else { 48. };
        let rows = uniform_list(
            "book",
            self.people().len(),
            cx.processor(move |this: &mut Self, range: Range<usize>, _, cx| {
                if range.end + 20 > this.people().len() {
                    this.read_more(cx);
                }
                range
                    .map(|at| this.draw_contact(at, columns, height, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(if self.chosen.is_empty() {
                self.draw_columns(columns, cx)
            } else {
                self.draw_chosen(cx)
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(rows)
                    .vertical_scrollbar(&self.scroll),
            )
            .into_any_element()
    }

    fn draw_no_contacts(&self, cx: &mut Context<Self>) -> Div {
        if !self.query.is_empty() {
            return empty("search", cx.text("contacts.noSearch"), None, cx).named("nothing");
        }
        empty("contacts", cx.text("contacts.empty"), None, cx)
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("first")
                            .primary()
                            .label(cx.text("contacts.create"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.edit(None, window, cx)),
                            )
                            .named("first"),
                    )
                    .child(
                        Button::new("first-import")
                            .outline()
                            .label(cx.text("contacts.import"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.ask_import(window, cx)),
                            ),
                    ),
            )
            .named("empty")
    }

    /// The names of the columns, with the box that chooses everybody.
    fn draw_columns(&self, columns: usize, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let head = |text: SharedString| div().flex_1().min_w_0().truncate().child(text);
        row()
            .flex_none()
            .h(px(36.))
            .pl(px(28.))
            .pr(px(110.))
            .gap(px(12.))
            .text_size(px(12.))
            .text_color(paint.on_surface_variant)
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(self.draw_everybody(cx))
            .child(head(cx.text("contacts.person")).ml(px(40.)))
            .children(
                self.looks.columns[..columns]
                    .iter()
                    .map(|column| head(cx.text(column.text()))),
            )
    }

    fn draw_everybody(&self, cx: &mut Context<Self>) -> Div {
        let all = !self.chosen.is_empty() && self.chosen.len() == self.people().len();
        div().relative().named("choose-all").child(
            Checkbox::new("choose-all")
                .accessibility_label(cx.text("contacts.selectAll"))
                .checked(all && self.next.is_none())
                .indeterminate(!self.chosen.is_empty() && !all)
                .on_change(cx.listener(|this, on: &bool, window, cx| {
                    if *on {
                        this.choose_all(window, cx);
                    } else {
                        this.chosen.clear();
                        cx.notify();
                    }
                })),
        )
    }

    /// What can be done with all that are chosen.
    fn draw_chosen(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let many = self.chosen.len();
        let button = |name: &'static str, icon: &str, text: &str, cx: &App| {
            Button::new(name)
                .ghost()
                .small()
                .icon(symbol(icon).size(px(18.)))
                .label(cx.text(text))
                .named(name)
        };
        row()
            .flex_none()
            .h(px(44.))
            .pl(px(28.))
            .pr(px(12.))
            .gap(px(4.))
            .bg(paint.primary_container)
            .text_color(paint.on_primary_container)
            .child(self.draw_everybody(cx))
            .child(
                div()
                    .px(px(8.))
                    .child(cx.text_with("contacts.selection", &[("count", many.into())])),
            )
            .children((many > 1).then(|| {
                button("merge", "merge", "contacts.merge", cx)
                    .on_click(cx.listener(|this, _, window, cx| this.ask_combine(window, cx)))
            }))
            .child(
                button("assign", "label", "contacts.assign", cx)
                    .on_click(cx.listener(|this, _, window, cx| this.ask_assign(window, cx))),
            )
            .child(
                button("write", "mail", "contacts.sendEmail", cx)
                    .on_click(cx.listener(|this, _, window, cx| this.write_to_chosen(window, cx))),
            )
            .child(
                button("export-chosen", "download", "contacts.exportShort", cx)
                    .on_click(cx.listener(|this, _, window, cx| this.ask_export(window, cx))),
            )
            .child(
                button("delete", "delete", "contacts.deleteShort", cx).on_click(cx.listener(
                    |this, _, window, cx| {
                        let people = this.chosen_people();
                        this.ask_trash(people, window, cx);
                    },
                )),
            )
            .child(div().flex_1())
            .child(
                icon_button("clear", "close", cx.text("contacts.clearSelection"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.chosen.clear();
                        cx.notify();
                    }))
                    .named("clear"),
            )
    }

    fn draw_contact(
        &self,
        at: usize,
        columns: usize,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let contact = &self.people()[at];
        let name = &contact.name.full;
        let letter = facts::initial(name);
        let begins = at == 0 || facts::initial(&self.people()[at - 1].name.full) != letter;
        let chosen = self.chosen.contains(&contact.id);
        let open_now = self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.id() == contact.id);
        let work = [contact.title.clone(), contact.company.clone()];
        let work: Vec<_> = work
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect();
        let starred = contact.starred == Some(true);
        let cells = self.looks.columns[..columns].iter().map(|column| {
            let text = match column {
                Column::Email => contact.emails.first().cloned().unwrap_or_default(),
                Column::Phone => contact
                    .phones
                    .first()
                    .map(|phone| phone.value.clone())
                    .unwrap_or_default(),
                Column::Work => work.join(", "),
                Column::Labels => self.label_names(contact.label_ids.as_ref()),
            };
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(paint.on_surface_variant)
                .child(text)
        });
        let id = contact.id.clone();
        let tick = {
            let id = id.clone();
            div()
                .relative()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Checkbox::new("choose")
                        .accessibility_label(
                            cx.text_with("contacts.selectPerson", &[("name", name.into())]),
                        )
                        .checked(chosen)
                        .on_change(cx.listener(move |this, on: &bool, _, cx| {
                            cx.stop_propagation();
                            if *on {
                                this.chosen.insert(id.clone());
                            } else {
                                this.chosen.remove(&id);
                            }
                            cx.notify();
                        })),
                )
                .named(format!("tick {name}"))
        };
        let size = if self.looks.compact { 24. } else { 32. };
        let wide = columns > 1;
        row()
            .id(SharedString::from(id.clone()))
            .group("contact")
            .role(Role::Button)
            .aria_label(SharedString::from(name.clone()))
            .relative()
            .w_full()
            .h(px(height))
            .gap(px(12.))
            .pr(px(12.))
            .cursor_pointer()
            .map(|row| match (chosen, open_now) {
                (true, _) | (_, true) => row.bg(paint.primary_container),
                _ => row.hover(|row| row.bg(paint.surface_container)),
            })
            .child(
                row()
                    .w(px(16.))
                    .ml(px(6.))
                    .mr(px(-6.))
                    .flex_none()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .children(begins.then_some(letter)),
            )
            .child(tick)
            .child(avatar(name.clone(), contact.photo.clone(), size))
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .gap(px(6.))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .children(
                        starred
                            .then(|| symbol("star-fill").size(px(14.)).text_color(paint.primary)),
                    ),
            )
            .children(cells)
            .children(wide.then(|| self.draw_contact_tools(contact, cx)))
            .on_click(cx.listener(move |this, _, _, cx| this.open_contact(&id, cx)))
            .named(format!("contact {name}"))
            .into_any_element()
    }

    /// What stands at the end of a line: copy the address, edit, and a menu with the rest.
    fn draw_contact_tools(&self, contact: &Contact, cx: &mut Context<Self>) -> Div {
        let name = contact.name.full.clone();
        let copied = contact.emails.first().cloned();
        let has_email = copied.is_some();
        let edited = contact.clone();
        let (this, own) = (cx.entity(), contact.clone());
        row()
            .flex_none()
            .w(px(96.))
            .justify_end()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                row()
                    .invisible()
                    .group_hover("contact", |tools| tools.visible())
                    .child(
                        icon_button("copy", "content_copy", cx.text("contacts.copyEmail"))
                            .small()
                            .disabled(!has_email)
                            .on_click(cx.listener(move |_, _, window, cx| {
                                cx.stop_propagation();
                                if let Some(email) = &copied {
                                    cx.write_to_clipboard(ClipboardItem::new_string(email.clone()));
                                    toast(cx.text("contacts.copied"), window, cx);
                                }
                            }))
                            .named(format!("copy {name}")),
                    )
                    .child(
                        icon_button("edit", "edit", cx.text("contacts.edit"))
                            .small()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.edit(Some(edited.clone()), window, cx);
                            }))
                            .named(format!("edit {name}")),
                    ),
            )
            .child(
                div().relative().named(format!("menu {name}")).child(
                    icon_button("menu", "more_vert", cx.text("contacts.more"))
                        .small()
                        .dropdown_menu(move |menu, _, cx| contact_menu(menu, &this, &own, cx)),
                ),
            )
    }

    pub(crate) fn choose_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chosen = self.people().iter().map(|one| one.id.clone()).collect();
        cx.notify();
        let (turn, next) = (self.turn, self.next.clone());
        let Some(next) = next else { return };
        // The rest is not read yet: everybody means them too.
        let input = self.book_input(Some(next));
        let window = window.window_handle();
        cx.work(
            move |api| {
                let mut people = vec![];
                let mut input = ContactListInput { ..input };
                loop {
                    let answer = api.call::<ContactList>(&input)?;
                    people.extend(answer.contacts);
                    match answer.next {
                        Some(next) => input.after = Some(next),
                        None => return Ok(people),
                    }
                }
            },
            move |this, answer, cx| match answer {
                Ok(people) if this.turn == turn => {
                    this.chosen.extend(people.iter().map(|one| one.id.clone()));
                    if let Some(book) = this.book.ready_mut() {
                        book.extend(people);
                    }
                    this.next = None;
                }
                Ok(_) => {}
                Err(error) => {
                    let _ = window.update(cx, |_, window, cx| toast_problem(&error, window, cx));
                }
            },
        );
    }

    fn write_to_chosen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let people = self.chosen_people();
        let to: Vec<_> = people
            .iter()
            .filter_map(|one| one.emails.first().cloned())
            .collect();
        if to.is_empty() {
            return toast(cx.text("contacts.unavailable"), window, cx);
        }
        open(
            Route::of(["mail"]).with("composeTo", to.join(",")),
            window,
            cx,
        );
    }

    pub(crate) fn star(&mut self, contact: &Contact, window: &Window, cx: &mut Context<Self>) {
        let mut changes = facts::changes_of(contact);
        changes.starred = Some(contact.starred != Some(true));
        let input = ContactUpdateInput {
            id: contact.id.clone(),
            expected_version: contact.version,
            contact: changes,
        };
        cx.call_in::<ContactUpdate>(window, input, |this, answer, window, cx| {
            this.took_contact(answer, None, window, cx);
        });
    }

    pub(crate) fn hide(&mut self, contact: &Contact, window: &Window, cx: &mut Context<Self>) {
        let input = ContactHideInput {
            id: contact.id.clone(),
            expected_version: contact.version,
        };
        cx.call_in::<ContactHide>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => {
                this.shown = None;
                toast(cx.text("contacts.hidden"), window, cx);
                this.read(cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }
}

/// What can be done with one contact, in its line and in its details.
pub fn contact_menu(
    menu: gpui_component::menu::PopupMenu,
    this: &gpui::Entity<Contacts>,
    contact: &Contact,
    cx: &App,
) -> gpui_component::menu::PopupMenu {
    let act = |then: fn(&mut Contacts, &Contact, &mut Window, &mut Context<Contacts>)| {
        let (this, contact) = (this.clone(), contact.clone());
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| then(this, &contact, window, cx));
        }
    };
    let starred = contact.starred == Some(true);
    menu.item(
        menu_item(
            "star",
            if starred { "star-fill" } else { "star" },
            cx.text(if starred {
                "contacts.unstar"
            } else {
                "contacts.star"
            }),
        )
        .on_click(act(|this, contact, window, cx| {
            this.star(contact, window, cx)
        })),
    )
    .item(
        menu_item("print", "print", cx.text("contacts.print")).on_click(act(
            |_, contact, _, cx| {
                // The browser prints: its page has the same contact.
                ows_ui::workspace::open_in_browser(&Route::of(["contacts", &contact.id]), cx);
            },
        )),
    )
    .item(
        menu_item("export-one", "download", cx.text("contacts.exportShort")).on_click(act(
            |this, contact, window, cx| {
                this.chosen = [contact.id.clone()].into();
                this.ask_export(window, cx);
            },
        )),
    )
    .item(
        menu_item("hide", "visibility_off", cx.text("contacts.hide")).on_click(act(
            |this, contact, window, cx| this.hide(contact, window, cx),
        )),
    )
    .item(
        menu_item("delete-one", "delete", cx.text("contacts.deleteShort")).on_click(act(
            |this, contact, window, cx| this.ask_trash(vec![contact.clone()], window, cx),
        )),
    )
}

/// The words under a table that say what it holds.
pub fn lead(text: SharedString, cx: &App) -> Div {
    quiet(text, cx).px(px(16.)).py(px(10.))
}

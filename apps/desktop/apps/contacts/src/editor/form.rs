//! How the form looks: the picture, the names, every way to reach the contact, and the rest.

use super::{Editor, Save, Written};
use gpui::{
    App, Context, Div, Entity, Focusable, IntoElement, Render, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea},
    scroll::ScrollableElement,
    select::Select,
};
use ows_api::contacts::{batch_create::Address, contact_get::Phone};
use ows_ui::{
    Named, Paints, Words,
    parts::{avatar, chip, column, field, heading, icon_button, main_head, row, symbol},
    pick::choice_button,
};

fn small(name: impl Into<String>, icon: &str, text: SharedString) -> Button {
    let name = name.into();
    Button::new(SharedString::from(name.clone()))
        .ghost()
        .small()
        .icon(symbol(icon).size(px(18.)))
        .label(text)
        .named(name)
}

impl Editor {
    fn line(&self, name: &str, label: &str, input: &Entity<InputState>, cx: &App) -> Div {
        div().relative().flex_1().min_w_0().named(name).child(field(
            cx.text(label),
            Input::new(input),
            cx,
        ))
    }
    fn remove(&self, name: String, label: &str, cx: &App) -> Button {
        icon_button(SharedString::from(name.clone()), "close", cx.text(label)).named(name)
    }

    fn draw_photo(&self, cx: &mut Context<Self>) -> Div {
        let name = self.full.read(cx).value();
        let picture = Some(self.photo.clone()).filter(|photo| !photo.is_empty());
        let has = picture.is_some();
        row()
            .gap(px(16.))
            .child(avatar(name, picture, 72.))
            .child(
                Button::new("choose-photo")
                    .outline()
                    .label(cx.text("contacts.choosePhoto"))
                    .on_click(cx.listener(|this, _, window, cx| this.choose_photo(window, cx)))
                    .named("choose-photo"),
            )
            .children(has.then(|| {
                Button::new("remove-photo")
                    .ghost()
                    .label(cx.text("contacts.removePhoto"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.photo.clear();
                        cx.notify();
                    }))
                    .named("remove-photo")
            }))
    }

    fn draw_reach(&self, cx: &mut Context<Self>) -> Div {
        let emails = self.emails.iter().enumerate().map(|(at, email)| {
            row()
                .items_end()
                .gap(px(4.))
                .child(self.line(&format!("email {at}"), "contacts.email", email, cx))
                .child(
                    self.remove(format!("without-email {at}"), "contacts.removeField", cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.emails.remove(at);
                            cx.notify();
                        })),
                )
        });
        let emails: Vec<_> = emails.collect();
        let phones = self.phones.iter().enumerate().map(|(at, phone)| {
            row()
                .items_end()
                .gap(px(8.))
                .child(
                    div()
                        .relative()
                        .w(px(130.))
                        .named(format!("calling {at}"))
                        .child(field(
                            cx.text("contacts.callingCode"),
                            Select::new(&phone.region)
                                .menu_width(px(300.))
                                .cleanable(true)
                                .placeholder(cx.text("contacts.callingShort"))
                                .search_placeholder(cx.text("contacts.chooseRegion")),
                            cx,
                        )),
                )
                .child(self.line(&format!("phone {at}"), "contacts.phone", &phone.rest, cx))
                .child(
                    self.remove(format!("without-phone {at}"), "contacts.removeField", cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.phones.remove(at);
                            cx.notify();
                        })),
                )
        });
        let phones: Vec<_> = phones.collect();
        column()
            .gap(px(12.))
            .children(emails)
            .child(row().child(
                small("add-email", "add", cx.text("contacts.addEmail")).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.add_email("", window, cx);
                        if let Some(input) = this.emails.last() {
                            input.focus_handle(cx).focus(window, cx);
                        }
                        cx.notify();
                    },
                )),
            ))
            .children(phones)
            .child(row().child(
                small("add-phone", "add", cx.text("contacts.addPhone")).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.add_phone(Phone::default(), window, cx);
                        cx.notify();
                    },
                )),
            ))
    }

    fn draw_addresses(&self, cx: &mut Context<Self>) -> Div {
        let addresses = self.addresses.iter().enumerate().map(|(at, form)| {
            column()
                .gap(px(10.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(cx.paint().outline_variant)
                .child(
                    row()
                        .items_end()
                        .gap(px(8.))
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .named(format!("country {at}"))
                                .child(field(
                                    cx.text("contacts.country"),
                                    Select::new(&form.country)
                                        .placeholder(cx.text("contacts.chooseRegion"))
                                        .search_placeholder(cx.text("contacts.chooseRegion")),
                                    cx,
                                )),
                        )
                        .child(self.line(
                            &format!("locality {at}"),
                            "contacts.locality",
                            &form.locality,
                            cx,
                        ))
                        .child(
                            self.remove(
                                format!("without-address {at}"),
                                "contacts.removeAddress",
                                cx,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.addresses.remove(at);
                                    cx.notify();
                                },
                            )),
                        ),
                )
                .child(div().relative().named(format!("lines {at}")).child(field(
                    cx.text("contacts.addressLines"),
                    Textarea::new(&form.lines),
                    cx,
                )))
                .child(
                    row()
                        .gap(px(8.))
                        .child(self.line(
                            &format!("region {at}"),
                            "contacts.region",
                            &form.region,
                            cx,
                        ))
                        .child(self.line(
                            &format!("postcode {at}"),
                            "contacts.postcode",
                            &form.postcode,
                            cx,
                        )),
                )
        });
        let addresses: Vec<_> = addresses.collect();
        column().gap(px(12.)).children(addresses).child(row().child(
            small("add-address", "add", cx.text("contacts.addAddress")).on_click(cx.listener(
                |this, _, window, cx| {
                    this.add_address(Address::default(), window, cx);
                    cx.notify();
                },
            )),
        ))
    }

    fn draw_birthday(&self, cx: &mut Context<Self>) -> Div {
        let none = |text: &str, cx: &App| (None, cx.text(text));
        let numbers = |to: i64| (1..=to).map(|number| (Some(number), number.to_string().into()));
        let months = std::iter::once(none("contacts.month", cx))
            .chain(numbers(12))
            .collect();
        let days = std::iter::once(none("contacts.day", cx))
            .chain(numbers(31))
            .collect();
        let (first, second) = (cx.entity(), cx.entity());
        field(
            cx.text("contacts.birthday"),
            row()
                .gap(px(8.))
                .child(choice_button(
                    "month",
                    &self.month,
                    months,
                    move |month, _, cx| {
                        first.update(cx, |this, cx| {
                            this.month = month;
                            cx.notify();
                        });
                    },
                ))
                .child(choice_button("day", &self.day, days, move |day, _, cx| {
                    second.update(cx, |this, cx| {
                        this.day = day;
                        cx.notify();
                    });
                }))
                .child(
                    div()
                        .relative()
                        .w(px(150.))
                        .named("year")
                        .child(Input::new(&self.year)),
                )
                .child(ows_ui::parts::quiet(cx.text("contacts.year"), cx)),
            cx,
        )
    }

    fn draw_labels(&self, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let labels: Vec<_> = self
            .labels
            .iter()
            .map(|label| {
                let on = self.chosen.contains(&label.id);
                let id = label.id.clone();
                let (ground, ink) = if on {
                    (paint.secondary_container, paint.on_secondary_container)
                } else {
                    (paint.surface_container, paint.on_surface_variant)
                };
                chip("", ground, ink)
                    .h(px(28.))
                    .gap(px(4.))
                    .id(SharedString::from(id.clone()))
                    .role(gpui::Role::CheckBox)
                    .relative()
                    .cursor_pointer()
                    .children(on.then(|| symbol("check").size(px(16.))))
                    .child(label.name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match this.chosen.iter().position(|chosen| *chosen == id) {
                            Some(at) => {
                                this.chosen.remove(at);
                            }
                            None => this.chosen.push(id.clone()),
                        }
                        cx.notify();
                    }))
                    .named(format!("with-label {}", label.name))
            })
            .collect();
        (!labels.is_empty()).then(|| {
            field(
                cx.text("contacts.labels"),
                row().flex_wrap().gap(px(8.)).children(labels),
                cx,
            )
        })
    }

    fn draw_fields(&self, cx: &mut Context<Self>) -> Div {
        let fields = self.fields.iter().enumerate().map(|(at, (label, value))| {
            row()
                .gap(px(8.))
                .child(
                    div()
                        .relative()
                        .w(px(200.))
                        .named(format!("field {at}"))
                        .child(Input::new(label)),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .named(format!("value {at}"))
                        .child(Input::new(value)),
                )
                .child(
                    self.remove(format!("without-field {at}"), "contacts.removeField", cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.fields.remove(at);
                            cx.notify();
                        })),
                )
        });
        let fields: Vec<_> = fields.collect();
        column().gap(px(12.)).children(fields).child(row().child(
            small("add-field", "add", cx.text("contacts.addField")).on_click(cx.listener(
                |this, _, window, cx| {
                    this.add_field("", "", window, cx);
                    cx.notify();
                },
            )),
        ))
    }
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let may_save = self.may_save(cx);
        let title = if self.contact.is_some() {
            "contacts.edit"
        } else {
            "contacts.create"
        };
        let leave = cx.listener(|this, _, window, cx| {
            if !this.is_changed(cx) {
                return cx.emit(Written::Left);
            }
            let editor = cx.entity();
            let left = move |_: &mut Window, cx: &mut App| {
                editor.update(cx, |_, cx| cx.emit(Written::Left));
            };
            this.leave(left, window, cx);
        });
        let star = if self.starred { "star-fill" } else { "star" };
        let head = main_head(cx)
            .child(
                icon_button("leave", "arrow_back", cx.text("contacts.back"))
                    .on_click(leave)
                    .named("leave"),
            )
            .child(heading(cx.text(title)))
            .child(div().flex_1())
            .child(
                icon_button("star", star, cx.text("contacts.star"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.starred = !this.starred;
                        cx.notify();
                    }))
                    .named("star-editor"),
            )
            .child(
                Button::new("save")
                    .primary()
                    .label(cx.text("contacts.save"))
                    .loading(self.saving)
                    .disabled(!may_save)
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
                    .named("save"),
            );
        let notes = div().relative().named("notes").child(field(
            cx.text("contacts.notes"),
            Textarea::new(&self.notes),
            cx,
        ));
        let form = column()
            .w_full()
            .max_w(px(680.))
            .gap(px(16.))
            .p(px(20.))
            .child(self.draw_photo(cx))
            .child(self.line("full", "contacts.full", &self.full, cx))
            .child(
                row()
                    .gap(px(12.))
                    .child(self.line("given", "contacts.given", &self.given, cx))
                    .child(self.line("family", "contacts.family", &self.family, cx))
                    .child(self.line("reading", "contacts.reading", &self.reading, cx)),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(self.line("company", "contacts.company", &self.company, cx))
                    .child(self.line("job", "contacts.jobTitle", &self.title, cx)),
            )
            .child(self.draw_reach(cx))
            .child(self.draw_addresses(cx))
            .child(self.draw_birthday(cx))
            .children(self.draw_labels(cx))
            .child(notes)
            .child(self.draw_fields(cx));
        column()
            .size_full()
            .key_context("ContactEditor")
            .on_action(cx.listener(|this, _: &Save, window, cx| this.save(window, cx)))
            .child(head)
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .items_center()
                        .child(form),
                ),
            )
    }
}

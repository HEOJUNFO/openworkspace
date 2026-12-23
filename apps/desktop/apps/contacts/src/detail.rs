//! Whoever is open, beside the list: a contact of the person's own with everything written about them, or anybody
//! else of the address book by their card.

mod told;

use crate::{
    Contacts, facts,
    others::{reach, reasons},
    table::contact_menu,
};
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable, button::Button, menu::DropdownMenu, scroll::ScrollableElement,
};
use ows_api::contacts::{
    AddressbookResolve, AddressbookResolveInput, ContactCreate, ContactCreateInput,
    ContactDuplicates, ContactDuplicatesInput, ContactGet, ContactGetInput, OtherPromote,
    OtherPromoteInput,
    addressbook_resolve::Entry,
    batch_create::{Batch, Contact, Name, Phone},
    contact_duplicates::Contact as Contact2,
};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{
        avatar, card, chip, column, confirm, empty, failed, icon_button, main_head, quiet, row,
        symbol, toast, toast_problem, waiting,
    },
    people::person,
};
use serde_json::{Value, json};
use told::Facts;

/// What is known of whoever is open.
pub struct Shown {
    /// A contact's id, or `other:…`, `external:…` or a member's own.
    id: String,
    who: Who,
    /// The member of the organization they are, for chat and calls.
    member: Option<Entry>,
    matches: Vec<Contact2>,
}
enum Who {
    Own(Loaded<Box<Batch>>),
    Card(Loaded<Box<Entry>>),
}
impl Shown {
    pub fn id(&self) -> &str {
        &self.id
    }
}

fn is_reachable(entry: &Entry) -> bool {
    entry.kind == "person"
        && entry.source == "directory"
        && entry
            .member_state
            .as_deref()
            .is_none_or(|state| state == "active")
}

impl Contacts {
    pub(crate) fn open_contact(&mut self, id: &str, cx: &mut Context<Self>) {
        let known = self.people().iter().find(|one| one.id == id).cloned();
        self.shown = Some(Shown {
            id: id.to_owned(),
            who: Who::Own(known.map_or(Loaded::Waiting, |one| Loaded::Ready(Box::new(one)))),
            member: None,
            matches: vec![],
        });
        self.read_shown(cx);
        cx.notify();
    }
    pub(crate) fn open_card(&mut self, id: &str, cx: &mut Context<Self>) {
        self.shown = Some(Shown {
            id: id.to_owned(),
            who: Who::Card(Loaded::Waiting),
            member: None,
            matches: vec![],
        });
        self.read_shown(cx);
        cx.notify();
    }
    /// Opens somebody of whom only an id is known: a contact with all that is written about them, or their card.
    pub(crate) fn open_anybody(&mut self, id: &str, cx: &mut Context<Self>) {
        let own = id.strip_prefix("contact:").unwrap_or(id).to_owned();
        let input = AddressbookResolveInput {
            ids: Some(vec![id.to_owned(), format!("contact:{own}")]),
            emails: None,
        };
        self.open_card(id, cx);
        cx.call::<AddressbookResolve>(input, move |this, answer, cx| {
            let entries = answer.map(|answer| answer.entries).unwrap_or_default();
            let contact = entries.iter().find(|entry| entry.source == "contact");
            if let Some(contact) = contact.and_then(|entry| entry.contact_id.clone()) {
                this.open_contact(&contact, cx);
            }
        });
    }

    pub(crate) fn read_shown(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let id = shown.id.clone();
        if matches!(shown.who, Who::Card(_)) {
            let input = AddressbookResolveInput {
                ids: Some(vec![id.clone()]),
                emails: None,
            };
            return cx.read::<AddressbookResolve>(&id.clone(), input, move |this, answer, _| {
                let Some(shown) = this.shown.as_mut().filter(|shown| shown.id == id) else {
                    return;
                };
                let entry = answer.map(|answer| answer.entries.into_iter().next());
                match entry {
                    Ok(Some(entry)) => {
                        shown.member = is_reachable(&entry).then(|| entry.clone());
                        shown.who = Who::Card(Loaded::Ready(Box::new(entry)));
                    }
                    // Nobody is found by this id any more.
                    Ok(None) => this.shown = None,
                    Err(error) => {
                        if let Who::Card(card) = &mut shown.who {
                            card.take(Err(error));
                        }
                    }
                }
            });
        }
        let input = ContactGetInput { id: id.clone() };
        let asked = id.clone();
        cx.read::<ContactGet>(&id.clone(), input, move |this, answer, cx| {
            let Some(shown) = this.shown.as_mut().filter(|shown| shown.id == asked) else {
                return;
            };
            if let Who::Own(own) = &mut shown.who {
                let emails = answer.as_ref().ok().map(|contact| contact.emails.clone());
                own.take(answer.map(Box::new));
                this.find_member(asked.clone(), emails.unwrap_or_default(), cx);
            }
        });
        let input = ContactDuplicatesInput { id: id.clone() };
        cx.call::<ContactDuplicates>(input, move |this, answer, _| {
            if let (Some(shown), Ok(matches)) =
                (this.shown.as_mut().filter(|shown| shown.id == id), answer)
            {
                shown.matches = matches;
            }
        });
    }
    fn find_member(&mut self, id: String, emails: Vec<String>, cx: &mut Context<Self>) {
        if emails.is_empty() {
            return;
        }
        let input = AddressbookResolveInput {
            ids: None,
            emails: Some(emails),
        };
        cx.call::<AddressbookResolve>(input, move |this, answer, _| {
            if let (Some(shown), Ok(answer)) =
                (this.shown.as_mut().filter(|shown| shown.id == id), answer)
            {
                shown.member = answer.entries.into_iter().find(is_reachable);
            }
        });
    }

    /// Takes a contact as a change answered it.
    pub(crate) fn took_contact(
        &mut self,
        answer: Answer<Batch>,
        said: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(contact) => {
                if let Some(said) = said {
                    toast(cx.text(said), window, cx);
                }
                if let Some(book) = self.book.ready_mut()
                    && let Some(old) = book.iter_mut().find(|old| old.id == contact.id)
                {
                    *old = contact.clone();
                }
                if let Some(shown) = self.shown.as_mut().filter(|shown| shown.id == contact.id) {
                    shown.who = Who::Own(Loaded::Ready(Box::new(contact)));
                }
            }
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read(cx);
    }

    pub(crate) fn draw_shown(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let close = icon_button("close", "close", cx.text("contacts.close"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.shown = None;
                cx.notify();
            }))
            .named("close-detail");
        let (tools, body) = match &shown.who {
            Who::Own(Loaded::Ready(contact)) => (
                Some(self.draw_tools(contact, cx).into_any_element()),
                self.draw_own(shown, contact, cx).into_any_element(),
            ),
            Who::Card(Loaded::Ready(entry)) => {
                (None, self.draw_card(shown, entry, cx).into_any_element())
            }
            Who::Own(Loaded::Failed(error)) | Who::Card(Loaded::Failed(error)) => {
                let again = cx.listener(|this, _, _, cx| this.read_shown(cx));
                (None, failed(error, again, cx).into_any_element())
            }
            _ => (None, waiting(cx).into_any_element()),
        };
        column()
            .relative()
            .w(px(380.))
            .flex_none()
            .h_full()
            .bg(paint.surface)
            .border_l_1()
            .border_color(paint.outline_variant)
            .child(
                main_head(cx)
                    .justify_end()
                    .gap(px(2.))
                    .children(tools)
                    .child(close),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .p(px(16.))
                        .gap(px(16.))
                        // What was done is said over this corner: the last lines scroll clear of it.
                        .pb(px(88.))
                        .child(body),
                ),
            )
            .named("detail")
            .into_any_element()
    }

    fn draw_tools(&self, contact: &Batch, cx: &mut Context<Self>) -> Div {
        let starred = contact.starred == Some(true);
        let (stars, edits, own) = (contact.clone(), contact.clone(), contact.clone());
        let this = cx.entity();
        let (icon, label, name) = if starred {
            ("star-fill", "contacts.unstar", "unstar")
        } else {
            ("star", "contacts.star", "star")
        };
        row()
            .gap(px(2.))
            .child(
                icon_button("star", icon, cx.text(label))
                    .on_click(cx.listener(move |this, _, window, cx| this.star(&stars, window, cx)))
                    .named(name),
            )
            .child(
                icon_button("edit", "edit", cx.text("contacts.edit"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.edit(Some(edits.clone()), window, cx);
                    }))
                    .named("edit"),
            )
            .child(
                div().relative().named("detail-menu").child(
                    icon_button("detail-menu", "more_vert", cx.text("contacts.more"))
                        .dropdown_menu(move |menu, _, cx| contact_menu(menu, &this, &own, cx)),
                ),
            )
    }

    fn draw_face(
        &self,
        face: ows_ui::parts::Avatar,
        name: &str,
        lead: String,
        labels: Vec<String>,
        cx: &App,
    ) -> Div {
        let paint = cx.paint();
        column()
            .items_center()
            .gap(px(6.))
            .child(face)
            .child(
                div()
                    .pt(px(6.))
                    .text_size(px(20.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_center()
                    .child(name.to_owned()),
            )
            .children((!lead.is_empty()).then(|| {
                div()
                    .text_center()
                    .text_color(paint.on_surface_variant)
                    .child(lead)
            }))
            .children((!labels.is_empty()).then(|| {
                row()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(6.))
                    .children(labels.into_iter().map(|label| {
                        chip(
                            label,
                            paint.secondary_container,
                            paint.on_secondary_container,
                        )
                    }))
            }))
    }

    /// Ways to reach somebody. What another app does is a place of that app.
    fn draw_ways(
        &self,
        email: Option<String>,
        member: Option<&Entry>,
        cx: &mut Context<Self>,
    ) -> Div {
        let workspace = Workspace::of(cx);
        let mine = member.is_some_and(|member| member.id == workspace.me.user.id);
        let has = |module: &str| workspace.has(module);
        let (mail, calendar) = (has("mail"), has("calendar"));
        let (chat, meet) = (has("chat"), has("meet"));
        let way = |name: &'static str, icon: &str, text: &str, on: bool, cx: &App| {
            let label = cx.text(text);
            Button::new(name)
                .outline()
                .disabled(!on)
                .tooltip(if on {
                    label.clone()
                } else {
                    cx.text("contacts.unavailable")
                })
                .child(
                    column()
                        .items_center()
                        .gap(px(2.))
                        .child(symbol(icon).size(px(20.)))
                        .child(div().text_size(px(12.)).child(label)),
                )
                .h(px(54.))
                .flex_1()
                .named(name)
        };
        let member_id = member.map(|member| member.id.clone()).filter(|_| !mine);
        let (chats, calls) = (member_id.clone(), member_id.clone());
        let (writes, invites) = (email.clone(), email.clone());
        row()
            .gap(px(8.))
            .children(mail.then(|| {
                way("mail", "mail", "contacts.emailShort", email.is_some(), cx).on_click(
                    move |_, window, cx| {
                        let to = writes.clone().unwrap_or_default();
                        open(Route::of(["mail"]).with("composeTo", to), window, cx);
                    },
                )
            }))
            .children(calendar.then(|| {
                way(
                    "schedule",
                    "calendar_month",
                    "contacts.schedule",
                    email.is_some(),
                    cx,
                )
                .on_click(move |_, window, cx| {
                    let who = invites.clone().unwrap_or_default();
                    open(Route::of(["calendar"]).with("invite", who), window, cx);
                })
            }))
            .children(chat.then(|| {
                way("chat", "chat", "contacts.chat", member_id.is_some(), cx).on_click(cx.listener(
                    move |this, _, window, cx| {
                        let input = json!({ "kind": "direct", "people": [chats] });
                        this.reach("chat.conversation.create", input, window, cx);
                    },
                ))
            }))
            .children(meet.then(|| {
                way(
                    "video",
                    "videocam",
                    "contacts.video",
                    member_id.is_some(),
                    cx,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    let input = json!({ "users": [calls] });
                    this.reach("meet.call.start", input, window, cx);
                }))
            }))
    }
    /// Begins a conversation or a call, and goes there.
    fn reach(&mut self, id: &'static str, input: Value, window: &Window, cx: &mut Context<Self>) {
        let window = window.window_handle();
        cx.work(
            move |api| api.call_value(id, &input),
            move |_, answer, cx| {
                let _ = window.update(cx, |_, window, cx| match answer {
                    Ok(made) => {
                        let route = match made["call"]["id"].as_str() {
                            Some(call) => Route::of(["meet", "call", call]),
                            None => {
                                let id = made["id"].as_str().unwrap_or_default();
                                Route::of(["chat", "c", id])
                            }
                        };
                        open(route, window, cx);
                    }
                    Err(error) => toast_problem(&error, window, cx),
                });
            },
        );
    }

    fn draw_own(&self, shown: &Shown, contact: &Batch, cx: &mut Context<Self>) -> Div {
        let language = cx.language();
        let lead = [contact.title.clone(), contact.company.clone()];
        let lead: Vec<_> = lead
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect();
        let labels = contact.label_ids.iter().flatten();
        let labels = labels
            .filter_map(|id| Some(self.label(id)?.name.clone()))
            .collect();
        let face = avatar(contact.name.full.clone(), contact.photo.clone(), 88.);
        let mut facts = Facts::default();
        let reading = contact
            .name
            .phonetic
            .as_ref()
            .and_then(|phonetic| phonetic.full.clone());
        facts.text("contacts.reading", reading);
        for email in &contact.emails {
            facts.link("contacts.email", email, format!("mailto:{email}"));
        }
        for phone in &contact.phones {
            facts.text("contacts.phone", Some(phone.value.clone()));
        }
        for address in &contact.addresses {
            facts.text("contacts.address", Some(facts::address(address, language)));
        }
        let birthday = contact.birthday.as_ref();
        facts.text(
            "contacts.birthday",
            birthday.map(|day| facts::birthday(day, language)),
        );
        facts.text("contacts.notes", contact.notes.clone());
        for field in contact.extra_fields.iter().flatten() {
            facts.named(&field.label, &field.value);
        }
        let sources = contact.sources.iter().map(|source| {
            let text = match source.provider.as_str() {
                "personal" => "contacts.sourcePersonal",
                "vcard" => "contacts.sourceVcard",
                "csv" => "contacts.sourceCsv",
                "carddav" => "contacts.sourceCarddav",
                _ => "contacts.other",
            };
            cx.text(text).to_string()
        });
        let mut sources: Vec<_> = sources.collect();
        sources.dedup();
        facts.text("contacts.source", Some(sources.join(", ")));
        let email = contact.emails.first().cloned();
        column()
            .gap(px(16.))
            .child(self.draw_face(face, &contact.name.full, lead.join(" \u{b7} "), labels, cx))
            .child(self.draw_ways(email, shown.member.as_ref(), cx))
            .child(facts.draw(cx))
            .children(
                (!shown.matches.is_empty()).then(|| self.draw_matches(contact, &shown.matches, cx)),
            )
    }

    fn draw_matches(&self, kept: &Batch, matches: &[Contact2], cx: &mut Context<Self>) -> Div {
        let matches: Vec<_> = matches
            .iter()
            .map(|found| {
                let (kept, duplicate) = (kept.clone(), found.duplicate.clone());
                let name = duplicate.name.full.clone();
                card(cx)
                    .p(px(12.))
                    .gap(px(6.))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(name.clone()),
                    )
                    .child(quiet(reach(&found.duplicate), cx))
                    .child(quiet(reasons(&found.reasons, cx), cx))
                    .child(
                        row().child(
                            Button::new(SharedString::from(duplicate.id.clone()))
                                .outline()
                                .small()
                                .label(cx.text("contacts.review"))
                                .on_click(cx.listener(move |_, _, window, cx| {
                                    let words = [
                                        ("name", (&kept.name.full).into()),
                                        ("duplicate", (&duplicate.name.full).into()),
                                    ];
                                    let (this, kept, duplicate) =
                                        (cx.entity(), kept.clone(), duplicate.clone());
                                    confirm(
                                        cx.text("contacts.merge"),
                                        cx.text_with("contacts.mergeConfirm", &words),
                                        cx.text("contacts.mergeShort"),
                                        false,
                                        move |window, cx| {
                                            this.update(cx, |this, cx| {
                                                this.merge_pair(&kept, &duplicate, window, cx);
                                            });
                                        },
                                        window,
                                        cx,
                                    );
                                }))
                                .named(format!("review {name}")),
                        ),
                    )
            })
            .collect();
        column()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(cx.text("contacts.duplicates")),
            )
            .children(matches)
    }

    fn draw_card(&self, shown: &Shown, entry: &Entry, cx: &mut Context<Self>) -> Div {
        if !matches!(entry.kind.as_str(), "person" | "group" | "agent") {
            return empty("person", entry.name.clone(), None, cx);
        }
        let state = entry.member_state.as_deref().unwrap_or("active");
        let face = if entry.source == "directory" {
            person(
                &entry.id,
                entry.name.clone(),
                entry.picture.clone(),
                88.,
                cx,
            )
        } else {
            avatar(entry.name.clone(), entry.picture.clone(), 88.)
        };
        let lead = [entry.title.clone(), entry.company.clone()];
        let lead: Vec<_> = lead
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect();
        let mut marks = vec![];
        if entry.guest == Some(true) {
            marks.push(cx.text("contacts.guest").to_string());
        }
        if state != "active" {
            marks.push(cx.text("contacts.inactive").to_string());
        }
        let mut facts = Facts::default();
        let emails = entry.emails.clone().filter(|emails| !emails.is_empty());
        for email in emails
            .or(entry.email.clone().map(|email| vec![email]))
            .into_iter()
            .flatten()
        {
            facts.link("contacts.email", &email, format!("mailto:{email}"));
        }
        let phones = entry
            .phones
            .iter()
            .flatten()
            .map(|phone| phone.value.clone());
        let phones: Vec<_> = phones.collect();
        let phones = if phones.is_empty() {
            entry.phone.clone().into_iter().collect()
        } else {
            phones
        };
        for phone in phones {
            facts.text("contacts.phone", Some(phone));
        }
        facts.text("contacts.department", entry.department_path.clone());
        if let Some(manager) = &entry.manager {
            facts.link(
                "contacts.manager",
                &manager.name,
                format!("#/contacts/person/{}", manager.id),
            );
        }
        let team = entry.direct_report_count.filter(|count| *count > 0);
        facts.text(
            "contacts.team",
            team.map(|count| {
                cx.text_with("contacts.reports", &[("count", count.into())])
                    .to_string()
            }),
        );
        let groups = entry
            .groups
            .iter()
            .flatten()
            .map(|group| group.name.clone());
        let groups: Vec<_> = groups.collect();
        facts.text(
            "contacts.groups",
            (!groups.is_empty()).then(|| groups.join(", ")),
        );
        let here = entry.time_zone.as_deref().and_then(|zone| {
            let there = cx.clock().now().in_tz(zone).ok()?;
            Some(format!("{} ({zone})", cx.clock().time_of(&there)))
        });
        facts.text("contacts.localTime", here);
        for address in entry.addresses.iter().flatten() {
            facts.text(
                "contacts.address",
                address
                    .formatted
                    .clone()
                    .or_else(|| Some(address.lines.join(", ")).filter(|lines| !lines.is_empty())),
            );
        }
        facts.text("contacts.notes", entry.notes.clone());
        let known = entry.in_personal_contacts == Some(true);
        let mine = entry.id == Workspace::of(cx).me.user.id;
        let added = entry.clone();
        let add = (!mine && entry.kind == "person").then(|| {
            let (icon, text) = if known {
                ("check", "contacts.added")
            } else {
                ("person_add", "contacts.add")
            };
            Button::new("add-card")
                .outline()
                .icon(symbol(icon).size(px(18.)))
                .label(cx.text(text))
                .disabled(known)
                .on_click(cx.listener(move |this, _, window, cx| this.add_card(&added, window, cx)))
                .named("add-card")
        });
        let email = entry.email.clone();
        column()
            .gap(px(16.))
            .child(self.draw_face(face, &entry.name, lead.join(" \u{b7} "), marks, cx))
            .child(self.draw_ways(email, shown.member.as_ref(), cx))
            .children(add)
            .child(facts.draw(cx))
    }

    /// Makes a contact of the person's own out of a card.
    fn add_card(&mut self, entry: &Entry, window: &Window, cx: &mut Context<Self>) {
        if let Some(id) = entry.id.strip_prefix("other:") {
            let input = OtherPromoteInput { id: id.to_owned() };
            return cx.call_in::<OtherPromote>(window, input, |this, answer, window, cx| {
                this.took_card(answer, window, cx);
            });
        }
        let emails = entry
            .emails
            .clone()
            .or(entry.email.clone().map(|email| vec![email]));
        let phones = entry.phones.iter().flatten().map(|phone| Phone {
            value: phone.value.clone(),
            e164: phone.e164.clone(),
            kind: phone.kind.clone(),
        });
        let contact = Contact {
            name: Name {
                full: Some(entry.name.clone()),
                ..Default::default()
            },
            emails,
            phones: Some(phones.collect()),
            company: entry.company.clone(),
            title: entry.title.clone(),
            ..Default::default()
        };
        let input = ContactCreateInput { contact };
        cx.call_in::<ContactCreate>(window, input, |this, answer, window, cx| {
            this.took_card(answer, window, cx);
        });
    }
    fn took_card(&mut self, answer: Answer<Batch>, window: &mut Window, cx: &mut Context<Self>) {
        match answer {
            Ok(_) => toast(cx.text("contacts.promoted"), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read(cx);
    }
}

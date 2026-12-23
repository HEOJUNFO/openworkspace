//! Who someone is, opened by their name in a conversation: how to reach them, and the chats both are in.

use crate::{faces::cover, new::reach, place::RoomPlace, wire::again};
use gpui::{
    App, AppContext, Context, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, open,
    parts::{Parts, chip, column, failed, quiet, row, symbol, waiting},
    people::person,
};
use serde::Deserialize;
use serde_json::json;

/// What the organization's directory says of someone, as far as the reader may see it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Entry {
    name: String,
    email: Option<String>,
    picture: Option<String>,
    title: Option<String>,
    department_path: Option<String>,
    phone: Option<String>,
    location: Option<String>,
    bio: Option<String>,
    guest: bool,
    member_state: Option<String>,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Entries {
    people: Vec<Entry>,
}

struct Profile {
    id: String,
    entry: Loaded<Entry>,
    rooms: Loaded<Vec<chat::conversation_common::Item>>,
    next: Option<chat::conversation_common::After>,
}

/// Opens the card of a person. `name` is what they are called where they were clicked.
pub fn open_person(id: &str, name: &str, window: &mut Window, cx: &mut App) {
    let (id, name) = (id.to_owned(), name.to_owned());
    let view = cx.new(|cx| Profile::new(id, name, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog.w(px(420.)).child(view.clone())
    });
}

impl Profile {
    fn new(id: String, name: String, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            id: id.clone(),
            entry: Loaded::Waiting,
            rooms: Loaded::Waiting,
            next: None,
        };
        cx.work(
            move |api| api.call_value("organization.people.get", &json!({ "ids": [id] })),
            move |this, answer, cx| {
                let found = answer.map(|answer| {
                    let found: Entries = serde_json::from_value(answer).unwrap_or_default();
                    // Whoever the directory does not show is still known by name here.
                    found.people.into_iter().next().unwrap_or(Entry {
                        name,
                        ..Entry::default()
                    })
                });
                this.entry.take(found);
                cx.notify();
            },
        );
        this.read_rooms(cx);
        this
    }

    fn read_rooms(&mut self, cx: &mut Context<Self>) {
        let input = chat::ConversationCommonInput {
            user: self.id.clone(),
            after: self.next.take(),
        };
        cx.call::<chat::ConversationCommon>(input, |this, answer, cx| {
            match answer {
                Ok(page) => {
                    let mut rooms = this.rooms.ready().cloned().unwrap_or_default();
                    rooms.extend(page.items);
                    this.rooms = Loaded::Ready(rooms);
                    this.next = page.next.as_ref().map(again);
                }
                Err(error) => this.rooms = Loaded::Failed(error),
            }
            cx.notify();
        });
    }

    fn head(&self, entry: &Entry, cx: &Context<Self>) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let gone = match entry.member_state.as_deref() {
            Some("departed") => Some("chat.formerMember"),
            Some("erased") => Some("chat.deletedUser"),
            _ => entry.guest.then_some("chat.external"),
        };
        let gone = gone.map(|id| {
            chip(
                cx.text(id),
                paint.surface_container,
                paint.on_surface_variant,
            )
        });
        let name = row()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::BOLD)
                    .child(entry.name.clone()),
            )
            .children(gone);
        let about = [&entry.title, &entry.department_path].into_iter().flatten();
        let about: Vec<_> = about.map(|words| quiet(words.clone(), cx)).collect();
        row()
            .gap(px(16.))
            .child(person(
                &self.id,
                entry.name.clone(),
                entry.picture.clone(),
                64.,
                cx,
            ))
            .child(column().min_w_0().child(name).children(about))
    }

    fn lines(entry: &Entry, cx: &App) -> Parts {
        let lines = [
            ("mail", &entry.email),
            ("call", &entry.phone),
            ("location_on", &entry.location),
            ("info", &entry.bio),
        ];
        let lines = lines.into_iter().filter_map(|(icon, words)| {
            let words = words.clone().filter(|words| !words.is_empty())?;
            let icon = symbol(icon).size(px(18.)).flex_none();
            let icon = icon.text_color(cx.paint().on_surface_variant);
            let line = row().gap(px(10.)).child(icon);
            Some(line.child(div().min_w_0().child(words)).into_any_element())
        });
        lines.collect()
    }

    fn shared(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let head = div()
            .font_weight(FontWeight::MEDIUM)
            .child(cx.text("chat.personAction.common"));
        let list = match &self.rooms {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read_rooms(cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(rooms) if rooms.is_empty() => {
                quiet(cx.text("chat.common.empty"), cx).into_any_element()
            }
            Loaded::Ready(rooms) => {
                let paint = cx.paint();
                let lines = rooms.iter().map(|room| {
                    let people = room.avatar_people.iter().flatten().map(again);
                    let people: Vec<_> = people.collect();
                    let name = if room.name.is_empty() {
                        cx.text("chat.adminGroup")
                    } else {
                        room.name.clone().into()
                    };
                    let id = room.id.clone();
                    row()
                        .id(SharedString::from(format!("common {id}")))
                        .relative()
                        .gap(px(10.))
                        .px(px(8.))
                        .py(px(6.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|line| line.bg(paint.surface_hover))
                        .child(cover(&name, room.avatar_url.as_deref(), &people, 28., cx))
                        .child(div().min_w_0().truncate().child(name.clone()))
                        .on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            open(RoomPlace::of(&id).route(), window, cx);
                        })
                        .named(format!("common {name}"))
                        .into_any_element()
                });
                let more = self.next.is_some().then(|| {
                    Button::new("common-more")
                        .ghost()
                        .label(cx.text("chat.common.more"))
                        .on_click(cx.listener(|this, _, _, cx| this.read_rooms(cx)))
                        .named("common-more")
                });
                let lines: Parts = lines.collect();
                column().children(lines).children(more).into_any_element()
            }
        };
        column().gap(px(6.)).child(head).child(list)
    }
}

impl Render for Profile {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entry = match &self.entry {
            Loaded::Ready(entry) => entry.clone(),
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let words = cx.problem(error);
                return quiet(words, cx).into_any_element();
            }
        };
        let me = Workspace::of(cx).me.user.id == self.id;
        let gone = matches!(entry.member_state.as_deref(), Some("departed" | "erased"));
        let write = (!gone).then(|| {
            let found = chat::recipient_search::Result {
                kind: if me { "me" } else { "member" }.to_owned(),
                id: Some(self.id.clone()),
                name: entry.name.clone(),
                ..Default::default()
            };
            Button::new("write-to")
                .primary()
                .icon(symbol("chat"))
                .label(cx.text("chat.personAction.message"))
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    reach(found.clone(), window, cx);
                })
                .named("write-to")
        });
        column()
            .gap(px(16.))
            .child(self.head(&entry, cx))
            .child(row().children(write))
            .children(Self::lines(&entry, cx))
            .children((!me).then(|| self.shared(cx)))
            .named("person-card")
            .into_any_element()
    }
}

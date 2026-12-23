//! What a link in a message leads to: a file or folder of the workspace, another resource of it, or a page outside.
//! Whoever may share a file here says on its card who else in the conversation can open it.

use crate::{
    card::route_of,
    timeline::Timeline,
    wire::{Post, Room},
};
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ObjectFit, ParentElement, Pixels, Point,
    SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::Button,
    menu::{PopupMenu, PopupMenuItem},
};
use ows_api::chat;
use ows_ui::{
    Calls, Named, Paints, Words, open, open_link,
    parts::{Parts, column, icon_button, menu_item, quiet, row, symbol, toast, toast_problem},
    picture::picture,
};
use serde_json::json;

/// Where the workspace keeps the pictures of pages outside. Nothing is ever read from the page itself.
const PREVIEWS: &str = "/workspace-api/chat/link-previews/";
const ROLES: [&str; 3] = ["viewer", "commenter", "editor"];

/// Whether a card stands for something in Drive.
fn is_file(card: &chat::message_get::Card) -> bool {
    card.r#ref.r#type.starts_with("drive.")
}
fn icon_of(card: &chat::message_get::Card) -> &'static str {
    match card.kind.as_deref().unwrap_or_default() {
        "folder" => "folder",
        "meeting" | "call" => "videocam",
        "message" | "conversation" | "thread" => "chat",
        "task" | "todo" => "task_alt",
        "event" => "event",
        "image" => "image",
        "video" => "videocam",
        _ if is_file(card) => "description",
        _ => "link",
    }
}

/// What the chip on a file's card says: who of this conversation may open the file.
fn told(card: &chat::message_get::Card, room: &Room, cx: &App) -> SharedString {
    let grant = card.grant.as_ref();
    if let Some(role) = grant
        .filter(|grant| grant.to == "conversation")
        .and_then(|grant| grant.role.as_ref())
    {
        let place = if room.is_space() {
            "space"
        } else if room.is_direct() {
            "direct"
        } else {
            "group"
        };
        let name = room.name(cx).to_string();
        let id = format!("chat.cardAccess.{place}.{role}");
        return cx.text_with(&id, &[("name", (&name).into())]);
    }
    if let Some(count) = card.cannot_open.filter(|count| *count > 0) {
        return cx.text_with("chat.cardAccess.cannotOpen", &[("count", count.into())]);
    }
    let shared = grant
        .filter(|grant| grant.to == "members")
        .and_then(|grant| grant.count);
    match shared.filter(|count| *count > 0) {
        Some(count) => cx.text_with("chat.cardAccess.sharedWith", &[("count", count.into())]),
        None => cx.text("chat.cardAccess.manage"),
    }
}

impl Timeline {
    /// The cards of the links in a message.
    pub fn links(&self, post: &Post, window: &mut Window, cx: &mut Context<Self>) -> Parts {
        if let Some(task) = self.task_of(post) {
            return vec![self.task_card(post, task, cx)];
        }
        let links = post.links.iter().flatten();
        let mut cards: Parts = links
            .map(|card| self.link(post, card, window, cx))
            .collect();
        let outside = post
            .link_preview
            .as_ref()
            .filter(|_| post.meeting.is_none());
        cards.extend(outside.map(|page| preview(page, window, cx)));
        cards
    }

    pub fn link(
        &self,
        post: &Post,
        card: &chat::message_get::Card,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let id = SharedString::from(format!("link {} {}", post.id, card.r#ref.id));
        let frame = column()
            .id(id)
            .relative()
            .w(px(340.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .overflow_hidden();
        if card.state != "ok" {
            return frame
                .child(self.closed(card, cx))
                .named("link closed")
                .into_any_element();
        }
        let name = card.name.clone().unwrap_or_default();
        let cover = card.cover.as_ref().and_then(|cover| cover.image.clone());
        let cover = cover
            .and_then(|cover| picture(&cover, window, cx))
            .map(|cover| {
                let cover = cover.w_full().object_fit(ObjectFit::Cover);
                div().h(px(130.)).w_full().overflow_hidden().child(cover)
            });
        let owner = card
            .owner
            .as_ref()
            .filter(|owner| owner.is_caller || !owner.name.is_empty());
        let owner = owner.map(|owner| {
            if owner.is_caller {
                cx.text("chat.card.ownerYou")
            } else {
                cx.text_with("chat.card.ownerOther", &[("name", (&owner.name).into())])
            }
        });
        let kind = card.kind.as_deref().unwrap_or_default();
        let kind = cx.language().text_if(&format!("chat.kind.{kind}"));
        let about = owner.or(kind).map(|about| quiet(about, cx));
        let (url, route) = (
            card.url.clone(),
            is_file(card)
                .then(|| route_of(&card.r#ref.id, card.kind.as_deref().unwrap_or_default())),
        );
        let access = self.access(card, post, cx);
        frame
            .cursor_pointer()
            .hover(|card| card.bg(paint.surface_hover))
            .on_click(move |_, window, cx| match (&route, &url) {
                (Some(route), _) => open(route.clone(), window, cx),
                (None, Some(url)) => open_link(url, window, cx),
                _ => {}
            })
            .children(cover)
            .child(
                row()
                    .items_start()
                    .gap(px(10.))
                    .p(px(10.))
                    .child(symbol(icon_of(card)).size(px(22.)))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(name.clone()),
                            )
                            .children(about)
                            .children(access),
                    ),
            )
            .named(format!("link {name}"))
            .into_any_element()
    }

    /// The card of something the person cannot open. The one who owns it may be asked for access.
    fn closed(&self, card: &chat::message_get::Card, cx: &mut Context<Self>) -> AnyElement {
        let words = match (card.state.as_str(), &card.name) {
            ("restricted", _) => cx.text("chat.card.restricted"),
            ("trashed", Some(name)) => cx.text_with("chat.card.trashed", &[("name", name.into())]),
            ("trashed", None) => cx.text("chat.card.trashedUnnamed"),
            _ => cx.text("chat.card.deleted"),
        };
        let asks = card.state == "restricted" && card.can_request_access == Some(true);
        let ask = asks.then(|| {
            let id = card.r#ref.id.clone();
            let asked = self.busy.contains(&id);
            let label = cx.text(if asked {
                "chat.card.accessRequested"
            } else {
                "chat.card.requestAccess"
            });
            Button::new(SharedString::from(format!("ask {id}")))
                .outline()
                .small()
                .label(label)
                .disabled(asked)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.busy.insert(id.clone());
                    let input = json!({ "id": id, "role": "viewer" });
                    let id = id.clone();
                    cx.work_in(
                        window,
                        move |api| api.call_value("drive.access.request", &input),
                        move |this, answer, window, cx| {
                            if let Err(error) = answer {
                                this.busy.remove(&id);
                                toast_problem(&error, window, cx);
                            }
                            cx.notify();
                        },
                    );
                    cx.notify();
                }))
                .named("request-access")
        });
        row()
            .gap(px(8.))
            .p(px(10.))
            .child(symbol("lock").size(px(18.)))
            .child(div().flex_1().min_w_0().child(words))
            .children(ask)
            .into_any_element()
    }

    /// Who of the conversation may open a file, for those who may change it.
    pub fn access(
        &self,
        card: &chat::message_get::Card,
        post: &Post,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let reader = card.reader.as_ref()?;
        if !is_file(card) || card.state != "ok" || self.room.kind() == "self" {
            return None;
        }
        let misses = card.cannot_open.is_some_and(|count| count > 0);
        let label = if reader.can_manage {
            told(card, &self.room, cx)
        } else if reader.can_share && misses {
            cx.text("chat.giveAccess")
        } else {
            return None;
        };
        let (card, message) = (card.clone(), post.id.clone());
        let button = Button::new(SharedString::from(format!("access {}", card.r#ref.id)))
            .outline()
            .xsmall()
            .label(label)
            .icon(symbol("arrow_drop_down"))
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    cx.stop_propagation();
                    this.access_menu(&card, &message, event.position(), window, cx);
                }),
            )
            .named("card-access");
        Some(row().pt(px(4.)).child(button).into_any_element())
    }
    fn access_menu(
        &mut self,
        card: &chat::message_get::Card,
        message: &str,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity();
        let grant = card
            .grant
            .as_ref()
            .filter(|grant| grant.to == "conversation");
        let role_now = grant.and_then(|grant| grant.role.clone());
        let why = self.room.may("shareFiles", cx).err();
        let (file, message) = (card.r#ref.id.clone(), message.to_owned());
        let set = |role: Option<&'static str>| {
            let (view, file, message) = (view.clone(), file.clone(), message.clone());
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    this.set_access(&file, &message, role, window, cx)
                });
            }
        };
        let roles = ROLES.map(|role| {
            let label = cx.text(&format!("chat.cardAccess.can.{role}"));
            menu_item(format!("access {role}"), "", label)
                .checked(role_now.as_deref() == Some(role))
                .disabled(why.is_some())
                .on_click(set(Some(role)))
        });
        let remove = role_now.is_some().then(|| {
            let label = cx.text(match self.room.kind() {
                "space" => "chat.cardAccess.removeSpace",
                "direct" => "chat.cardAccess.removeDirect",
                _ => "chat.cardAccess.removeGroup",
            });
            menu_item("access remove", "", label).on_click(set(None))
        });
        let route =
            route_of(&card.r#ref.id, card.kind.as_deref().unwrap_or_default()).with("share", "1");
        let settings = menu_item(
            "access settings",
            "",
            cx.text("chat.cardAccess.openSettings"),
        );
        let settings = settings.on_click(move |_, window, cx| open(route.clone(), window, cx));
        let items: Vec<PopupMenuItem> = roles.into_iter().chain(remove).collect();
        let menu = PopupMenu::build(window, cx, move |menu, _, _| {
            let menu = items.into_iter().fold(menu, PopupMenu::item);
            menu.separator().item(settings)
        });
        self.hold_menu(&message, at, menu, window, cx);
    }
    fn set_access(
        &mut self,
        file: &str,
        message: &str,
        role: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = chat::FileGrantInput {
            conversation: self.room.id.clone(),
            file: Some(file.to_owned()),
            scope: Some("conversation".into()),
            role: role.map(str::to_owned),
            remove: role.is_none().then_some(true),
            ..Default::default()
        };
        let message = message.to_owned();
        cx.call_in::<chat::FileGrant>(window, input, move |this, answer, window, cx| {
            this.acted(&message, answer.map(|_| ()), window, cx);
            // A draft that names the file tells who cannot open it.
            this.book.update(cx, |book, cx| book.read_prepared(cx));
        });
    }
}

/// A page outside, as the workspace saw it when the message was sent.
fn preview(
    page: &chat::message_get::LinkPreview,
    window: &mut Window,
    cx: &mut Context<Timeline>,
) -> AnyElement {
    let paint = cx.paint();
    let host = page.url.split("//").nth(1).unwrap_or(&page.url);
    let host = host
        .split('/')
        .next()
        .unwrap_or(host)
        .trim_start_matches("www.")
        .to_owned();
    let site = match &page.site_name {
        Some(name) if *name != host => format!("{host} \u{b7} {name}"),
        _ => host,
    };
    let cover = page
        .image_key
        .as_ref()
        .map(|key| format!("{PREVIEWS}{key}"));
    let cover = cover
        .and_then(|cover| picture(&cover, window, cx))
        .map(|cover| {
            let cover = cover.w_full().object_fit(ObjectFit::Cover);
            div().h(px(150.)).w_full().overflow_hidden().child(cover)
        });
    let icon = page
        .favicon_url
        .as_ref()
        .and_then(|icon| picture(icon, window, cx));
    let icon = match icon {
        Some(icon) => icon.size(px(18.)).into_any_element(),
        None => symbol("language").size(px(18.)).into_any_element(),
    };
    let (url, copied) = (page.url.clone(), page.url.clone());
    let copy = icon_button(
        SharedString::from(format!("copy {}", page.url)),
        "content_copy",
        cx.text("chat.copyLink"),
    )
    .xsmall()
    .on_click(move |_, window, cx| {
        cx.stop_propagation();
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(copied.clone()));
        toast(cx.text("chat.linkCopied"), window, cx);
    });
    let about = page
        .description
        .clone()
        .map(|about| quiet(about, cx).line_clamp(3));
    column()
        .id(SharedString::from(format!("page {}", page.url)))
        .relative()
        .w(px(360.))
        .rounded(px(8.))
        .border_1()
        .border_color(paint.outline_variant)
        .overflow_hidden()
        .cursor_pointer()
        .hover(|card| card.bg(paint.surface_hover))
        .on_click(move |_, window, cx| open_link(&url, window, cx))
        .child(
            row()
                .gap(px(8.))
                .p(px(10.))
                .child(icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(page.title.clone()),
                )
                .child(copy),
        )
        .children(cover)
        .child(column().p(px(10.)).children(about).child(quiet(site, cx)))
        .named(format!("page {}", page.title))
        .into_any_element()
}

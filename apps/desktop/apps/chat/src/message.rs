//! One message as it stands in a timeline: who wrote it and when, what it says and carries, and what people did with it.

use crate::{
    actions::who, agent::agent_mark, card, kinds, place::RoomPlace, profile::open_person, rich,
    sending::Unsent, stickers, timeline::Timeline, wire::Post,
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants};
use ows_api::chat;
use ows_ui::{
    Named, Paints, When, Words, Workspace, open,
    parts::{chip, column, quiet, row, symbol},
    people::{Face, agent, person},
};

pub fn sender_face(sender: &chat::message_get::Sender, size: f32, cx: &App) -> AnyElement {
    if sender.kind == "person" {
        let picture = sender.picture.clone();
        return person(&sender.id, sender.name.clone(), picture, size, cx)
            .square()
            .into_any_element();
    }
    let face = sender.face.clone().map(|face| Face {
        shape: face.shape,
        color: face.color,
        eyes: face.eyes,
    });
    agent(&sender.id, sender.name.clone(), face, "idle", size)
        .square()
        .into_any_element()
}

fn name_of(sender: &chat::message_get::Sender, cx: &App) -> SharedString {
    if sender.kind == "person" && sender.state.as_deref() == Some("erased") {
        return cx.text("chat.deletedUser");
    }
    sender.name.clone().into()
}

/// The name of whoever wrote a message, which opens the card of a person.
fn sender_name(sender: &chat::message_get::Sender, cx: &App) -> AnyElement {
    let name = name_of(sender, cx);
    let shown = div().font_weight(FontWeight::BOLD).child(name.clone());
    let known = sender.kind == "person"
        && sender.platform.is_none()
        && sender.state.as_deref() != Some("erased");
    if !known {
        return shown.into_any_element();
    }
    let (id, called) = (sender.id.clone(), name.to_string());
    shown
        .id("sender")
        .relative()
        .cursor_pointer()
        .hover(Styled::underline)
        .on_click(move |_, window, cx| open_person(&id, &called, window, cx))
        .named(format!("sender {name}"))
        .into_any_element()
}

/// What stands beside a sender who is not simply a member: an app, an agent and whose it is, someone who left.
fn marks(sender: &chat::message_get::Sender, cx: &App) -> Vec<AnyElement> {
    let paint = cx.paint();
    let plain = |id| {
        chip(
            cx.text(id),
            paint.surface_container,
            paint.on_surface_variant,
        )
        .into_any_element()
    };
    if sender.kind == "person" {
        let left = sender.state.as_deref() == Some("departed");
        return left
            .then(|| plain("chat.formerMember"))
            .into_iter()
            .collect();
    }
    if sender.space_agent == Some(true) {
        return vec![plain("chat.spaceAgent.dedicated")];
    }
    if sender.personal_agent == Some(true) {
        let whose = sender.of.as_ref().map(|person| {
            let given = [("person", person.into())];
            quiet(cx.text_with("chat.spaceAgent.of", &given), cx).into_any_element()
        });
        return [agent_mark(cx)].into_iter().chain(whose).collect();
    }
    match (sender.organization_agent, &sender.platform) {
        (Some(true), _) => vec![plain("chat.organizationAgent")],
        // Someone who writes from another chat has a chip of their own there.
        (_, Some(_)) => Vec::new(),
        _ => vec![plain("chat.appLabel")],
    }
}

/// The frame of a message: the picture's place on the left, the content beside it.
fn frame(gutter: impl IntoElement) -> Div {
    row()
        .w_full()
        .items_start()
        .relative()
        .gap(px(10.))
        .px(px(20.))
        .py(px(4.))
        .child(div().w(px(36.)).flex_none().child(gutter))
}

pub fn draw(
    timeline: &Timeline,
    post: &Post,
    headed: bool,
    window: &mut Window,
    cx: &mut Context<Timeline>,
) -> AnyElement {
    let paint = cx.paint();
    if let Some(notice) = post.notice.as_ref().filter(|notice| notice.kind == "call") {
        return kinds::call(post, notice, cx);
    }
    if timeline.room.blocks(&post.sender.id) && !timeline.revealed.contains(&post.id) {
        return hidden(post, cx);
    }
    if let Some(notice) = &post.notice {
        let words = crate::notice::said(notice, &timeline.room, cx);
        return quiet(words, cx)
            .relative()
            .w_full()
            .px(px(20.))
            .py(px(6.))
            .text_center()
            .named(format!("told {}", notice.kind))
            .into_any_element();
    }
    let gutter = headed.then(|| sender_face(&post.sender, 36., cx));
    let head = headed.then(|| {
        row()
            .gap(px(8.))
            .child(sender_name(&post.sender, cx))
            .children(marks(&post.sender, cx))
            .when(post.sender.external == Some(true), |head| {
                let label = cx.text("chat.external");
                head.child(chip(
                    label,
                    paint.warning_container,
                    paint.on_warning_container,
                ))
            })
            .child(quiet(cx.clock().time(post.sent_at), cx))
    });
    let voice = timeline.voice(post, cx);
    let cards = post.links.as_deref().unwrap_or_default();
    let presentation = post.presentation.as_ref();
    let presentation = presentation.filter(|shown| shown.matches(&post.text, cards));
    let words = if !post.is_whole() {
        Some(gone(timeline, post, cx))
    } else if let Some(shown) = presentation {
        Some(shown.draw(&post.id, cx))
    } else if voice.is_some() || post.text.is_empty() || timeline.task_of(post).is_some() {
        None
    } else {
        let blocks = timeline.shown_blocks(post);
        let sticker = stickers::is_one(&post.text);
        let large = (sticker || is_one_emoji(&post.text))
            && post.quote.is_none()
            && post.forwarded.is_none();
        let words = rich::blocks(&post.id, &blocks, cx);
        Some(words.when(large, |words| {
            let (size, line) = if sticker { (64., 80.) } else { (34., 44.) };
            words.text_size(px(size)).line_height(px(line))
        }))
    };
    let state = row()
        .gap(px(6.))
        .children(timeline.receipt(post, cx))
        .children(timeline.fades(post, cx));
    let id = post.id.clone();
    let lit = timeline.target.as_deref() == Some(&post.id);
    let name = format!("message {}", post.line(cx));
    frame(div().children(gutter))
        .id(SharedString::from(format!("row {id}")))
        .when(lit, |row| row.bg(paint.warning_container.opacity(0.5)))
        .hover(|row| row.bg(paint.surface_hover))
        .on_hover(cx.listener({
            let id = id.clone();
            move |this, over: &bool, _, cx| {
                if *over {
                    this.hovered = Some(id.clone());
                } else if this.hovered.as_ref() == Some(&id) {
                    this.hovered = None;
                }
                cx.notify();
            }
        }))
        .on_mouse_down(
            gpui::MouseButton::Right,
            cx.listener({
                let id = id.clone();
                move |this, event: &gpui::MouseDownEvent, window, cx| {
                    this.open_menu(&id, event.position, window, cx);
                }
            }),
        )
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .children(head)
                .children(kinds::origin(post, cx))
                .children(quote(post, cx))
                .children(voice)
                .children(words)
                .when(post.edited.is_some() && post.is_whole(), |body| {
                    body.child(quiet(cx.text("chat.edited"), cx))
                })
                .children(timeline.translation_line(post, cx))
                .children(files(timeline, post, window, cx))
                .children(timeline.cards(post, window, cx))
                .children(crate::secretary::received(post, cx))
                .children(reactions(timeline, post, window, cx))
                .children(timeline.review(post, window, cx))
                .children(replies(timeline, post, cx)),
        )
        .child(div().absolute().right(px(20.)).bottom(px(4.)).child(state))
        .children(timeline.toolbar(post, window, cx))
        .named(name)
        .into_any_element()
}

fn files(
    timeline: &Timeline,
    post: &Post,
    window: &mut Window,
    cx: &mut Context<Timeline>,
) -> Option<Div> {
    (post.is_whole() && !post.files.is_empty()).then(|| {
        let files = post.files.iter().map(|file| {
            let access = file
                .card
                .as_ref()
                .and_then(|card| timeline.access(card, post, cx));
            card::draw(file, access, window, cx)
        });
        let files: Vec<_> = files.collect();
        row()
            .flex_wrap()
            .items_start()
            .gap(px(8.))
            .pt(px(4.))
            .children(files)
    })
}

/// A message of someone one has blocked: it stays hidden until it is asked for.
fn hidden(post: &Post, cx: &mut Context<Timeline>) -> AnyElement {
    let id = post.id.clone();
    let show = Button::new(SharedString::from(format!("show {id}")))
        .link()
        .compact()
        .label(cx.text("chat.dm.showPost"))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.revealed.insert(id.clone());
            this.measure(&id, cx);
        }))
        .named("show-blocked");
    frame(div())
        .child(
            row()
                .gap(px(6.))
                .child(quiet(cx.text("chat.dm.hiddenPost"), cx))
                .child(show),
        )
        .into_any_element()
}

/// What is left of a message that was taken back. The one who recalled it just now may write it again.
fn gone(timeline: &Timeline, post: &Post, cx: &mut Context<Timeline>) -> Div {
    let paint = cx.paint();
    let removed = post.removed.as_ref();
    let recalled = removed.is_some_and(|removed| removed.mode.as_deref() == Some("recall"));
    let by_manager = removed.and_then(|removed| removed.by.as_deref()) == Some("manager");
    let name = [("name", (&post.sender.name).into())];
    let words = if !recalled {
        post.line(cx)
    } else if by_manager {
        cx.text_with("chat.managerRemoved", &name)
    } else if post.is_mine(&Workspace::of(cx).me.user.id) {
        cx.text("chat.youRecalled")
    } else {
        cx.text_with("chat.recalledBy", &name)
    };
    let again = timeline.recalled.get(&post.id).cloned().map(|text| {
        Button::new(SharedString::from(format!("again {}", post.id)))
            .link()
            .compact()
            .label(cx.text("chat.reedit"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.write(text.clone(), window, cx);
            }))
            .named("write-again")
    });
    row()
        .gap(px(4.))
        .italic()
        .text_color(paint.on_surface_variant)
        .child(words)
        .children(again)
}

/// The message this one answers.
fn quote(post: &Post, cx: &App) -> Option<Div> {
    let quote = post.quote.as_ref().filter(|_| post.is_whole())?;
    let text = quote
        .text
        .as_deref()
        .map(|text| crate::text::snippet(text, 240));
    let text = text.filter(|text| !text.is_empty());
    let words = match text {
        _ if quote.state == "unavailable" => cx.text("chat.quote.unavailable"),
        Some(text) => text.into(),
        None => cx.text(match quote.kind.as_deref() {
            Some("voice") => "chat.voice.message",
            Some("meeting") => "chat.meeting",
            _ => "chat.files",
        }),
    };
    let name = format!("quote {words}");
    let me = &Workspace::of(cx).me.user.id;
    let sender = quote.sender.as_ref().map(|sender| {
        if sender.id == *me {
            cx.text("chat.you")
        } else {
            sender.name.clone().into()
        }
    });
    let paint = cx.paint();
    let place = quote.message.as_ref().map(|message| {
        let place = RoomPlace::of(&post.conversation).thread(quote.thread.as_deref());
        place.message(message).route()
    });
    let body = column()
        .id(SharedString::from(format!("quote {}", post.id)))
        .relative()
        .my(px(2.))
        .pl(px(10.))
        .border_l_3()
        .border_color(paint.outline_variant)
        .text_color(paint.on_surface_variant)
        .children(sender.map(|name| div().font_weight(FontWeight::MEDIUM).child(name)))
        .child(div().truncate().child(words))
        .when_some(place, |quote, place| {
            quote
                .cursor_pointer()
                .on_click(move |_, window, cx| open(place.clone(), window, cx))
        });
    Some(div().child(body.named(name)))
}

fn reactions(
    timeline: &Timeline,
    post: &Post,
    window: &mut Window,
    cx: &mut Context<Timeline>,
) -> Option<Div> {
    let paint = cx.paint();
    if !post.is_whole() || post.reactions.is_empty() {
        return None;
    }
    let chips = post.reactions.iter().map(|given| {
        let mine = given.mine == Some(true);
        let emoji = given.emoji.clone().unwrap_or_default();
        let id = post.id.clone();
        let names = who(
            &timeline.room,
            given.people.as_deref().unwrap_or_default(),
            cx,
        );
        row()
            .id(SharedString::from(format!("{} {emoji}", post.id)))
            .relative()
            .gap(px(4.))
            .h(px(24.))
            .px(px(8.))
            .border_1()
            .rounded(px(12.))
            .text_size(px(12.))
            .cursor_pointer()
            .border_color(if mine {
                paint.primary
            } else {
                paint.outline_variant
            })
            .when(mine, |chip| chip.bg(paint.primary_container))
            .child(stickers::emoji(&emoji, 13., window, cx))
            .child(given.count.unwrap_or(0).to_string())
            .tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(names.clone()).build(window, cx)
            })
            .on_click(cx.listener({
                let emoji = emoji.clone();
                move |this, _, window, cx| this.react(&id, &emoji, window, cx)
            }))
            .named(format!("reaction {emoji}"))
    });
    let chips: Vec<_> = chips.collect();
    Some(row().flex_wrap().gap(px(4.)).pt(px(4.)).children(chips))
}

/// How the thread that began with this message goes on. It opens beside the conversation.
fn replies(timeline: &Timeline, post: &Post, cx: &App) -> Option<Div> {
    let state = post.message.replies.as_ref()?;
    let count = state.replies.unwrap_or(0);
    if count == 0 || timeline.thread.is_some() {
        return None;
    }
    let paint = cx.paint();
    let place = RoomPlace::of(&post.conversation)
        .thread(Some(&post.id))
        .route();
    let faces = state.repliers.as_deref().unwrap_or_default().iter().take(4);
    let faces = faces.map(|one| person(&one.id, one.name.clone(), one.picture.clone(), 20., cx));
    let unread = usize::try_from(state.unread.unwrap_or(0)).unwrap_or(0);
    let last = state.last_at.map(|at| quiet(cx.short(at), cx));
    let line = row()
        .id(SharedString::from(format!("replies {}", post.id)))
        .relative()
        .gap(px(6.))
        .py(px(4.))
        .cursor_pointer()
        .children(faces.map(|face| face.square()).collect::<Vec<_>>())
        .child(
            div()
                .text_color(paint.primary)
                .font_weight(FontWeight::MEDIUM)
                .child(cx.text_with("chat.replies", &[("count", count.into())])),
        )
        .children(ows_ui::parts::count(unread, cx).map(|new| new.relative().named("replies-new")))
        .children(last)
        .on_click(move |_, window, cx| open(place.clone(), window, cx))
        .named(format!("replies {count}"));
    Some(row().child(line))
}

/// A message that has not arrived yet, or could not.
pub fn draw_unsent(unsent: &Unsent, cx: &mut Context<Timeline>) -> AnyElement {
    let paint = cx.paint();
    let state = match &unsent.problem {
        None => quiet(cx.text("chat.sending"), cx).into_any_element(),
        Some(problem) => {
            let id = unsent.id.clone();
            row()
                .gap(px(8.))
                .text_size(px(12.))
                .text_color(paint.error)
                .child(cx.text("chat.notSent"))
                .child(problem.clone())
                .child(
                    Button::new(SharedString::from(format!("drop {}", unsent.id)))
                        .link()
                        .compact()
                        .label(cx.text("chat.deleteMessage"))
                        .on_click(cx.listener({
                            let id = unsent.id.clone();
                            move |this, _, _, cx| this.drop_unsent(&id, cx)
                        }))
                        .named(format!("drop-unsent {}", unsent.draft.text)),
                )
                .child(
                    Button::new(SharedString::from(format!("retry {id}")))
                        .link()
                        .compact()
                        .label(cx.text("chat.retry"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.deliver(vec![id.clone()], cx);
                        }))
                        .named(format!("send-again {}", unsent.draft.text)),
                )
                .into_any_element()
        }
    };
    let picks = unsent.draft.picks.iter().filter_map(|pick| {
        let (kind, id) = pick.id.split_once(':')?;
        Some(crate::text::Named {
            place: pick.start..pick.start + pick.length,
            kind: kind.to_owned(),
            id: id.to_owned(),
        })
    });
    let picks: Vec<_> = picks.collect();
    let blocks = crate::text::blocks(&unsent.draft.text, &picks, true);
    let files = unsent.draft.files.iter().map(|file| {
        let icon = symbol(crate::attach::icon_of(&file.name)).size(px(18.));
        row().gap(px(6.)).child(icon).child(file.name.clone())
    });
    let files: Vec<_> = files.collect();
    frame(div())
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(rich::blocks(&unsent.id, &blocks, cx).opacity(0.6))
                .children(files)
                .child(state),
        )
        .into_any_element()
}

/// Whether a message is one emoji and nothing else, which is drawn large.
fn is_one_emoji(text: &str) -> bool {
    let text = text.trim();
    let mut letters = text.chars();
    let begins = letters.next().map(u32::from).is_some_and(|letter| {
        matches!(letter, 0x2190..=0x21ff | 0x2300..=0x27bf | 0x2b00..=0x2bff | 0x1f000..=0x1ffff)
    });
    // A flag, a skin tone or a family is several characters that are drawn as one.
    let joined = |letter: char| matches!(u32::from(letter), 0x200d | 0xfe0f | 0x1f3fb..=0x1f3ff);
    let base = text.chars().filter(|letter| !joined(*letter)).count();
    let links = text.chars().filter(|letter| *letter == '\u{200d}').count();
    let flag = base == 2
        && text
            .chars()
            .all(|letter| matches!(u32::from(letter), 0x1f1e6..=0x1f1ff));
    begins && (base == links + 1 || flag)
}

#[cfg(test)]
mod tests {
    use super::is_one_emoji;

    #[test]
    fn one_emoji_alone_is_drawn_large() {
        for one in [
            "\u{1f44d}",
            " \u{2764}\u{fe0f} ",
            "\u{1f44d}\u{1f3fd}",
            "\u{1f1e9}\u{1f1ea}",
        ] {
            assert!(is_one_emoji(one), "{one}");
        }
        assert!(is_one_emoji("\u{1f468}\u{200d}\u{1f4bb}"));
        for more in ["\u{1f44d}\u{1f44d}", "ok \u{1f44d}", "", "\u{3002}", "a"] {
            assert!(!is_one_emoji(more), "{more}");
        }
    }
}

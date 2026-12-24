//! What the call is: whose, how one gets into it, and the files that belong to it.

use super::super::Room;
use crate::page::files::FileCards;
use gpui::{
    AppContext, ClipboardItem, Context, Div, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_component::button::Button;
use ows_api::meet::{FileList, FileListInput};
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{column, field, quiet, row, symbol, toast},
};

pub struct Info {
    room: Entity<Room>,
    files: Entity<FileCards>,
    _subscriptions: Vec<Subscription>,
}

impl Info {
    pub fn new(room: Entity<Room>, cx: &mut Context<Self>) -> Self {
        let kinds = &["meet.message.", "meet.meeting.", "meet.present."];
        let subscriptions = vec![
            cx.observe(&room, |_, _, cx| cx.notify()),
            cx.follow(kinds, Self::read),
        ];
        let mut this = Self {
            room,
            files: cx.new(|_| FileCards::new("meet.files.title")),
            _subscriptions: subscriptions,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let Some(call) = self.room.read(cx).id().map(str::to_owned) else {
            return;
        };
        cx.call::<FileList>(FileListInput { call }, |this, answer, cx| {
            if let Ok(answer) = answer {
                this.files
                    .update(cx, |cards, cx| cards.show(answer.files, cx));
            }
        });
    }

    fn meeting(&self, cx: &mut Context<Self>) -> Option<Div> {
        let room = self.room.read(cx);
        let paint = cx.paint();
        let meeting = room.meeting.ready()?;
        // A workspace that was not told its own address answers with the part after it.
        let link = if meeting.link.contains("://") {
            meeting.link.clone()
        } else {
            format!("{}/{}", Workspace::of(cx).api.address(), meeting.link)
        };
        let host: SharedString = meeting.host.name.clone().unwrap_or_default().into();
        let code = meeting.code.clone();
        let call = room.roster.as_ref().map(|it| &it.call);
        let most = call.and_then(|call| call.max_duration_minutes);
        let most = most.map(|most| {
            let text = cx.text_with("meet.info.most", &[("minutes", most.into())]);
            field(cx.text("meet.info.length"), div().child(text), cx)
        });
        let copied = link.clone();
        let copies = Button::new("copy-link")
            .icon(symbol("content_copy").size(px(18.)))
            .label(cx.text("meet.info.copy"))
            .on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                toast(cx.text("meet.info.copied"), window, cx);
            })
            .named("copy-link");
        let link = div().text_color(paint.primary).child(link);
        Some(
            column()
                .gap(px(20.))
                .child(field(cx.text("meet.info.host"), div().child(host), cx))
                .child(field(cx.text("meet.info.link"), link, cx))
                .child(field(cx.text("meet.info.code"), div().child(code), cx))
                .children(most)
                .child(row().child(div().relative().child(copies))),
        )
    }
}

impl Render for Info {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let meeting = self.meeting(cx);
        let plain = meeting.is_none();
        column()
            .gap(px(20.))
            .children(meeting)
            .children(plain.then(|| quiet(cx.text("meet.info.call"), cx)))
            .child(self.files.clone())
    }
}

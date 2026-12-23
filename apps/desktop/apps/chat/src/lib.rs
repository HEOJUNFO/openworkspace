//! Chat: conversations on the left, the one that is open on the right. The page's app is `modules/chat/client`.

mod actions;
mod book;
mod emoji;
mod faces;
mod message;
mod place;
mod rich;
mod side;
mod text;
mod timeline;
mod wire;

use book::Book;
use faces::room_face;
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, px,
};
use ows_api::chat;
use ows_ui::{
    Calls, Entry, Loaded, Named, Page, Paints, Route, Words, open, page,
    parts::{column, empty, failed, heading, icon_button, main_head, quiet, row, waiting},
};
use place::{Place, RoomPlace};
use timeline::Timeline;
use wire::GetRoom;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "chat",
        name: "chat.name",
        icon: "chat",
        module: "chat",
        routes: &["chat"],
        pinned: true,
        admins: false,
        page: page!(Chat),
    }
}

pub struct Chat {
    book: Entity<Book>,
    place: Place,
    room: Loaded<Entity<Timeline>>,
    /// The thread that is open beside the conversation, by the message it began with.
    thread: Option<(String, Entity<Timeline>)>,
    _follows: Subscription,
}

impl Chat {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let book = cx.new(Book::new);
        let follows = cx.observe(&book, |_, _, cx| cx.notify());
        Self {
            book,
            place: Place::Home,
            room: Loaded::Waiting,
            thread: None,
            _follows: follows,
        }
    }

    fn open_room(&mut self, place: RoomPlace, window: &Window, cx: &mut Context<Self>) {
        self.room = Loaded::Waiting;
        self.thread = None;
        let input = chat::ConversationGetInput {
            conversation: place.room.clone(),
            omit_preview: Some(true),
            ..Default::default()
        };
        cx.call_in::<GetRoom>(window, input, move |this, answer, window, cx| {
            // The person may have gone on in the meantime.
            if this.place != Place::Room(place.clone()) {
                return;
            }
            match answer {
                Ok(room) => {
                    let message = place.message.clone().filter(|_| place.thread.is_none());
                    let book = this.book.clone();
                    let timeline = |cx: &mut Context<Timeline>| {
                        Timeline::new(book, room, None, message, window, cx)
                    };
                    this.room = Loaded::Ready(cx.new(timeline));
                    this.open_thread(&place, window, cx);
                }
                Err(error) => this.room = Loaded::Failed(error),
            }
            cx.notify();
        });
    }

    /// Shows the thread a place names, or none.
    fn open_thread(&mut self, place: &RoomPlace, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(thread), Loaded::Ready(room)) = (&place.thread, &self.room) else {
            self.thread = None;
            return;
        };
        if let Some((open, timeline)) = &self.thread
            && open == thread
        {
            if let Some(message) = &place.message {
                timeline.update(cx, |timeline, cx| timeline.jump(message, window, cx));
            }
            return;
        }
        let (book, room) = (self.book.clone(), room.read(cx).room.clone());
        let (root, message) = (Some(thread.clone()), place.message.clone());
        let timeline = cx.new(|cx| Timeline::new(book, room, root, message, window, cx));
        self.thread = Some((thread.clone(), timeline));
    }

    fn thread_pane(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let (_, timeline) = self.thread.as_ref()?;
        let room = &timeline.read(cx).room;
        let (name, back) = (room.name(cx), RoomPlace::of(&room.id).route());
        let close = icon_button("close-thread", "close", cx.text("chat.closeThread"))
            .on_click(move |_, window, cx| open(back.clone(), window, cx))
            .named("close-thread");
        let head = main_head(cx)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(heading(cx.text("chat.thread")))
                    .child(quiet(name, cx).truncate()),
            )
            .child(close);
        let pane = column()
            .relative()
            .w(px(400.))
            .flex_none()
            .h_full()
            .border_l_1()
            .border_color(cx.paint().outline_variant)
            .child(head)
            .child(gpui::div().flex_1().min_h(px(0.)).child(timeline.clone()));
        Some(pane.named("thread").into_any_element())
    }

    fn main(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Place::Room(place) = &self.place else {
            let (title, lead) = ("chat.noConversationOpen", "chat.noConversationHint");
            let lead = Some(cx.text(lead));
            return empty("chat", cx.text(title), lead, cx).into_any_element();
        };
        match &self.room {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let place = place.clone();
                let again = cx.listener(move |this, _, window, cx| {
                    this.open_room(place.clone(), window, cx);
                });
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(timeline) => {
                let room = &timeline.read(cx).room;
                let members = room.member_count.unwrap_or(0);
                let lead = if room.is_group() {
                    Some(cx.text_with("chat.memberCount", &[("count", members.into())]))
                } else {
                    (room.kind() == "self").then(|| cx.text("chat.self.subtitle"))
                };
                column()
                    .size_full()
                    .min_w_0()
                    .child(
                        main_head(cx).child(room_face(room, 32., cx)).child(
                            column()
                                .min_w_0()
                                .child(heading(room.name(cx)))
                                .children(lead.map(|lead| quiet(lead, cx))),
                        ),
                    )
                    .child(gpui::div().flex_1().min_h(px(0.)).child(timeline.clone()))
                    .into_any_element()
            }
        }
    }
}

impl Page for Chat {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let place = Place::read(route);
        if place == self.place {
            return;
        }
        let before = std::mem::replace(&mut self.place, place.clone());
        if let Place::Room(place) = place {
            // Another place in the conversation that is open leaves the conversation as it is.
            let here = matches!(&before, Place::Room(before) if before.room == place.room);
            match &self.room {
                Loaded::Ready(timeline) if here => {
                    if let (None, Some(message)) = (&place.thread, &place.message) {
                        timeline.update(cx, |timeline, cx| timeline.jump(message, window, cx));
                    }
                    self.open_thread(&place, window, cx);
                }
                _ => self.open_room(place, window, cx),
            }
        }
        cx.notify();
    }
    fn waiting(&self, cx: &App) -> usize {
        self.book.read(cx).waiting()
    }
}

impl Render for Chat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        row()
            .items_start()
            .size_full()
            .child(self.side(cx))
            .child(gpui::div().flex_1().min_w_0().h_full().child(self.main(cx)))
            .children(self.thread_pane(cx))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_is_there_in_both_languages() {
        let code = [
            include_str!("actions.rs"),
            include_str!("book.rs"),
            include_str!("emoji.rs"),
            include_str!("faces.rs"),
            include_str!("lib.rs"),
            include_str!("message.rs"),
            include_str!("place.rs"),
            include_str!("rich.rs"),
            include_str!("side.rs"),
            include_str!("text.rs"),
            include_str!("timeline.rs"),
            include_str!("wire.rs"),
        ];
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &code,
            &["chat."],
        );
    }
}

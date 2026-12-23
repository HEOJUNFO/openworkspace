//! The messages of a group that wait until a manager lets them through.

use crate::shared::*;
use ows_api::organization::{
    GroupModerationDecide, GroupModerationDecideInput, GroupTopicGet, GroupTopicGetInput,
    GroupTopicList, GroupTopicListInput,
};

/// A message that waits: a conversation that is not begun yet, or a reply in one.
pub struct Waiting {
    pub group: String,
    pub kind: &'static str,
    pub id: String,
    pub author: String,
}

/// Lets a message through, or keeps it back once the person agrees to that.
pub fn decide(
    message: &Waiting,
    approves: bool,
    board: &WeakEntity<Board<Detail>>,
    window: &mut Window,
    cx: &mut App,
) {
    let input = GroupModerationDecideInput {
        group_id: message.group.clone(),
        target_kind: message.kind.to_owned(),
        target_id: message.id.clone(),
        decision: if approves { "approve" } else { "reject" }.to_owned(),
        reason: None,
    };
    let words = (
        with("groups.rejectTitle", "name", &message.author, cx),
        cx.text("groups.rejectImpact"),
        cx.text("groups.app.reject"),
    );
    let work = move |api: &Api| api.call::<GroupModerationDecide>(&input);
    let _ = board.update(cx, |board, cx| {
        if approves {
            board.act("groups.approved", window, cx, work);
        } else {
            board.sure(words, true, "groups.rejected", window, cx, work);
        }
    });
}
/// The two buttons beside a message that waits.
pub fn draw_decision(message: Waiting, board: WeakEntity<Board<Detail>>, cx: &App) -> AnyElement {
    let message = std::rc::Rc::new(message);
    let button = |name: &str, label: &str, approves: bool| {
        let (message, board) = (message.clone(), board.clone());
        Button::new(SharedString::from(format!("{name}-{}", message.id)))
            .small()
            .label(cx.text(label))
            .on_click(move |_, window, cx| decide(&message, approves, &board, window, cx))
    };
    row()
        .gap(px(8.))
        .child(
            button("reject", "groups.app.reject", false)
                .outline()
                .named(format!("reject {}", message.author)),
        )
        .child(
            button("approve", "groups.app.approve", true)
                .primary()
                .named(format!("approve {}", message.author)),
        )
        .into_any_element()
}

pub struct Moderation {
    id: String,
    board: WeakEntity<Board<Detail>>,
    /// The conversations that wait, each with what its first message says.
    waiting: Loaded<Vec<(Topic, String)>>,
}
impl Moderation {
    pub fn new(id: String, board: WeakEntity<Board<Detail>>, cx: &mut Context<Self>) -> Self {
        let mut moderation = Self {
            id,
            board,
            waiting: Loaded::Waiting,
        };
        moderation.again(cx);
        moderation
    }
    pub fn again(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        let read = move |api: Api| {
            let input = GroupTopicListInput {
                group_id: id.clone(),
                moderation_state: Some("pending".into()),
                ..Default::default()
            };
            let mut waiting = vec![];
            for topic in api.call::<GroupTopicList>(&input)? {
                let input = GroupTopicGetInput {
                    group_id: id.clone(),
                    topic_id: topic.id.clone(),
                };
                let thread = api.call::<GroupTopicGet>(&input)?;
                let first = thread.posts.into_iter().next();
                waiting.push((topic, first.map(|post| post.body).unwrap_or_default()));
            }
            Ok(waiting)
        };
        cx.work(read, |this, answer, _| this.waiting.take(answer));
    }
}
impl Render for Moderation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_component::scroll::ScrollableElement;
        let list = match &self.waiting {
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.waiting = Loaded::Waiting;
                    this.again(cx);
                    cx.notify();
                });
                return failed(error, retry, cx).into_any_element();
            }
            Loaded::Ready(list) if list.is_empty() => {
                let words = cx.text("groups.app.noPendingModeration");
                return empty("check_circle", words, None, cx).into_any_element();
            }
            Loaded::Ready(list) => list,
        };
        let cards = list.iter().map(|(topic, body)| {
            let message = Waiting {
                group: topic.group_id.clone(),
                kind: "topic",
                id: topic.id.clone(),
                author: topic.author_name.clone(),
            };
            let decide = draw_decision(message, self.board.clone(), cx);
            block(topic.subject.clone(), None, vec![decide], cx)
                .child(
                    row()
                        .justify_between()
                        .child(who(
                            &topic.author_id,
                            &topic.author_name,
                            None,
                            topic.author_email.as_ref(),
                            cx,
                        ))
                        .child(quiet(when(topic.created_at, cx), cx)),
                )
                .child(div().child(body.clone()))
        });
        let cards: Vec<_> = cards.collect();
        div()
            .size_full()
            .overflow_y_scrollbar()
            .child(
                column()
                    .max_w(px(820.))
                    .p(px(16.))
                    .gap(px(14.))
                    .children(cards),
            )
            .into_any_element()
    }
}

//! The conversations of a group: the list, with the states and the search of a collaborative inbox, and the one that is
//! open beside it.

use crate::{shared::*, thread::Thread};
use gpui::{Role, Subscription};
use gpui_component::{
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::organization::{
    GroupTopicCreate, GroupTopicCreateInput, GroupTopicList, GroupTopicListInput,
};

pub struct Conversations {
    id: String,
    board: WeakEntity<Board<Detail>>,
    topics: Loaded<Vec<Topic>>,
    search: Entity<InputState>,
    /// Which conversations of an inbox are listed: a state, or whose they are.
    state: String,
    open: Option<(String, Entity<Thread>)>,
    /// Replies that were begun, by their conversations.
    drafts: std::collections::BTreeMap<String, String>,
    _heard: Vec<Subscription>,
}

impl Conversations {
    pub fn new(
        id: String,
        board: WeakEntity<Board<Detail>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("groups.searchTopics");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = vec![
            cx.subscribe(&search, |_, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.follow(&["organization."], Self::again),
        ];
        let mut conversations = Self {
            id,
            board,
            topics: Loaded::Waiting,
            search,
            state: "all".into(),
            open: None,
            drafts: Default::default(),
            _heard: heard,
        };
        conversations.again(cx);
        conversations
    }
    pub fn again(&mut self, cx: &mut Context<Self>) {
        let input = GroupTopicListInput {
            group_id: self.id.clone(),
            ..Default::default()
        };
        cx.call::<GroupTopicList>(input, |this, answer, _| {
            this.topics.take(answer.map(|mut topics| {
                topics.sort_by(|a, b| b.last_post_at.total_cmp(&a.last_post_at));
                topics
            }));
        });
        if let Some((_, thread)) = &self.open {
            thread.update(cx, |thread, cx| thread.again(cx));
        }
    }
    /// Opens a conversation, or none. A reply that was begun in the one before is kept.
    pub fn turn_to(&mut self, topic: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.as_ref().map(|(open, _)| open) == topic.as_ref() {
            return;
        }
        if let Some((before, thread)) = self.open.take() {
            self.drafts.insert(before, thread.read(cx).draft(cx));
        }
        self.open = topic.map(|topic| {
            let draft = self.drafts.remove(&topic).unwrap_or_default();
            let (group, board) = (self.id.clone(), self.board.clone());
            let id = topic.clone();
            let thread = cx.new(|cx| Thread::new(group, id, draft, board, window, cx));
            (topic, thread)
        });
        cx.notify();
    }

    fn shown(&self, cx: &App) -> Vec<Topic> {
        let words = self.search.read(cx).value().trim().to_lowercase();
        let me = Workspace::of(cx).me.user.id.as_str();
        let topics = self.topics.ready().into_iter().flatten();
        let shown = topics.filter(|topic| match self.state.as_str() {
            "all" => true,
            "mine" => topic.assignee_id.as_deref() == Some(me),
            "unassigned" => topic.assignee_id.is_none(),
            state => topic.status == state,
        });
        let shown = shown.filter(|topic| {
            let assignee = topic.assignee_name.as_deref().unwrap_or_default();
            let note = topic.resolution_note.as_deref().unwrap_or_default();
            [&topic.subject, &topic.author_name, assignee, note]
                .iter()
                .any(|text| text.to_lowercase().contains(&words))
        });
        shown.cloned().collect()
    }

    fn compose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = Form::new(window, cx, |form| {
            form.line("subject", "groups.app.subject", "")
                .needed()
                .lines("body", "groups.app.message", "")
                .needed();
        });
        let ask = Ask::new(
            cx.text("groups.app.newTopic"),
            cx.text("groups.app.postTopic"),
        )
        .width(620.);
        let (id, group) = (self.id.clone(), self.id.clone());
        let work = move |api: &Api, given: &Given| {
            api.call::<GroupTopicCreate>(&GroupTopicCreateInput {
                group_id: id.clone(),
                subject: given.text("subject"),
                body: given.text("body"),
                ..Default::default()
            })
        };
        let _ = self.board.update(cx, |board, cx| {
            board.ask_then(ask, form, window, cx, work, move |_, answer, window, cx| {
                let delivered = answer.delivered_to.len();
                let said = if answer.topic.moderation_state == "pending" {
                    cx.text("groups.app.pendingModerationNotice")
                } else if delivered > 0 {
                    counted("groups.app.postedAndDistributed", delivered, cx)
                } else {
                    cx.text("groups.app.postedNotice")
                };
                toast(said, window, cx);
                let place = ["groups", &group, "conversations", &answer.topic.id];
                open(Route::of(place), window, cx);
            });
        });
    }

    fn star(&self, topic: &Topic, starred: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (group, topic) = (self.id.clone(), topic.id.clone());
        let _ = self.board.update(cx, |board, cx| {
            board.act("", window, cx, move |api| {
                prefer(api, &group, |input| {
                    input.topic_id = Some(topic);
                    input.starred = Some(starred);
                })
            });
        });
    }

    fn draw_topic(&self, topic: &Topic, group: &Group, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let is_open = self
            .open
            .as_ref()
            .is_some_and(|(open, _)| *open == topic.id);
        let starred = preference(group)
            .starred
            .unwrap_or_default()
            .contains(&topic.id);
        let inbox = group.settings.collaborative_inbox == Some(true);
        let place = Route::of(["groups", &self.id, "conversations", &topic.id]);
        let one = topic.clone();
        let star = icon_button(
            SharedString::from(format!("star-{}", topic.id)),
            if starred { "star-fill" } else { "star" },
            cx.text("groups.starTopic"),
        )
        .small()
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.star(&one, !starred, window, cx);
        }))
        .named(format!("star {}", topic.subject));
        let count = [("count", (topic.post_count as i64).into())];
        let posts = cx.text_with("groups.app.postCount", &count);
        let assigned = topic.assignee_name.as_ref();
        let assigned = assigned.map(|name| with("groups.app.assignedTo", "name", name, cx));
        let state = inbox.then(|| {
            row()
                .gap(px(4.))
                .child(symbol(status_icon(&topic.status)).size(px(14.)))
                .child(status_text(&topic.status, cx))
        });
        row()
            .id(SharedString::from(format!("topic-{}", topic.id)))
            .role(Role::ListItem)
            .items_start()
            .gap(px(6.))
            .px(px(10.))
            .py(px(10.))
            .cursor_pointer()
            .border_b_1()
            .border_color(paint.outline_variant)
            .when(is_open, |row| row.bg(paint.primary_container))
            .when(!is_open, |row| row.hover(|row| row.bg(paint.surface_hover)))
            .child(star)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(3.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::BOLD)
                                    .child(topic.subject.clone()),
                            )
                            .children(moderation_chip(&topic.moderation_state, cx)),
                    )
                    .child(
                        row()
                            .gap(px(8.))
                            .text_size(px(12.))
                            .child(div().min_w_0().truncate().child(topic.author_name.clone()))
                            .child(div().flex_none().child(posts)),
                    )
                    .child(
                        row()
                            .gap(px(8.))
                            .text_size(px(12.))
                            .children(state)
                            .children(assigned.map(|words| div().min_w_0().truncate().child(words)))
                            .child(div().flex_1())
                            .child(div().flex_none().child(when(topic.last_post_at, cx))),
                    ),
            )
            .on_click(move |_, window, cx| open(place.clone(), window, cx))
            .named(format!("topic {}", topic.subject))
            .into_any_element()
    }

    fn draw_list(&self, group: &Group, rights: Rights, cx: &mut Context<Self>) -> AnyElement {
        let list = match &self.topics {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.topics = Loaded::Waiting;
                    this.again(cx);
                    cx.notify();
                });
                failed(error, retry, cx).into_any_element()
            }
            Loaded::Ready(all) => {
                let shown = self.shown(cx);
                if shown.is_empty() {
                    let (icon, words) = if all.is_empty() {
                        ("chat", "groups.app.noTopics")
                    } else {
                        ("search", "groups.noMatchingTopics")
                    };
                    empty(icon, cx.text(words), None, cx).into_any_element()
                } else {
                    let rows: Vec<_> = shown
                        .iter()
                        .map(|topic| self.draw_topic(topic, group, cx))
                        .collect();
                    div()
                        .size_full()
                        .overflow_y_scrollbar()
                        .child(column().children(rows))
                        .into_any_element()
                }
            }
        };
        let states = (group.settings.collaborative_inbox == Some(true)).then(|| {
            let mut states = vec![("all".to_owned(), cx.text("groups.app.statusAll"))];
            for state in ["mine", "unassigned"].into_iter().chain(STATUSES) {
                states.push((state.to_owned(), status_text(state, cx)));
            }
            let view = cx.weak_entity();
            choice_button("state", &self.state, states, move |state, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.state = state;
                    cx.notify();
                });
            })
        });
        let compose = rights.posts.then(|| {
            press_first("compose", "groups.app.newTopic", cx)
                .on_click(cx.listener(|this, _, window, cx| this.compose(window, cx)))
        });
        column()
            .size_full()
            .child(
                column()
                    .flex_none()
                    .gap(px(8.))
                    .p(px(10.))
                    .child(
                        row()
                            .gap(px(8.))
                            .justify_between()
                            .children(compose)
                            .children(states),
                    )
                    .child(
                        div()
                            .relative()
                            .child(
                                Input::new(&self.search)
                                    .cleanable(true)
                                    .prefix(symbol("search").size(px(16.))),
                            )
                            .named("search-topics"),
                    )
                    .children((!rights.posts).then(|| quiet(cx.text("groups.readOnly"), cx))),
            )
            .child(div().flex_1().min_h_0().child(list))
            .into_any_element()
    }
}

impl Render for Conversations {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(group) = group_of(&self.board, cx) else {
            return waiting(cx).into_any_element();
        };
        let rights = Rights::of(&group, cx);
        if !rights.reads {
            let policy = group
                .settings
                .archive_visibility
                .clone()
                .unwrap_or_default();
            let who = cx.text(&format!("groups.archiveVisibility.{policy}"));
            let write = rights.posts.then(|| {
                press_first("compose", "groups.app.newTopic", cx)
                    .on_click(cx.listener(|this, _, window, cx| this.compose(window, cx)))
            });
            return column()
                .size_full()
                .items_center()
                .child(empty(
                    "lock",
                    cx.text("groups.privateArchive"),
                    Some(who),
                    cx,
                ))
                .children(write)
                .into_any_element();
        }
        let thread = match &self.open {
            Some((_, thread)) => thread.clone().into_any_element(),
            None => empty("chat", cx.text("groups.app.selectTopic"), None, cx).into_any_element(),
        };
        row()
            .items_stretch()
            .size_full()
            .border_t_1()
            .border_color(cx.paint().outline_variant)
            .child(
                div()
                    .w(px(360.))
                    .flex_none()
                    .h_full()
                    .border_r_1()
                    .border_color(cx.paint().outline_variant)
                    .child(self.draw_list(&group, rights, cx)),
            )
            .child(div().flex_1().min_w_0().h_full().child(thread))
            .into_any_element()
    }
}

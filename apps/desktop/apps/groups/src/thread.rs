//! A conversation that is open: its messages, the state it has in a collaborative inbox, and the reply.

use crate::{
    moderation::{Waiting, draw_decision},
    shared::*,
};
use gpui::Subscription;
use gpui_component::{
    input::{InputEvent, Textarea, TextareaState},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::organization::{
    GroupMembersExpanded, GroupMembersExpandedInput, GroupPostCreate, GroupPostCreateInput,
    GroupTopicGet, GroupTopicGetInput, GroupTopicGetOutput, GroupTopicManage,
    GroupTopicManageInput,
};
use ows_ui::parts::menu_item;

pub struct Thread {
    group: String,
    id: String,
    board: WeakEntity<Board<Detail>>,
    read: Loaded<GroupTopicGetOutput>,
    reply: Entity<TextareaState>,
    busy: bool,
    _heard: Subscription,
}

impl Thread {
    pub fn new(
        group: String,
        id: String,
        draft: String,
        board: WeakEntity<Board<Detail>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("groups.replyPlaceholder");
        let reply = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 10)
                .placeholder(hint)
                .default_value(draft)
        });
        let _heard = cx.subscribe_in(&reply, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter {
                secondary: true, ..
            } => this.send(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        let mut thread = Self {
            group,
            id,
            board,
            read: Loaded::Waiting,
            reply,
            busy: false,
            _heard,
        };
        thread.again(cx);
        thread
    }
    pub fn again(&mut self, cx: &mut Context<Self>) {
        let input = GroupTopicGetInput {
            group_id: self.group.clone(),
            topic_id: self.id.clone(),
        };
        cx.call::<GroupTopicGet>(input, |this, answer, _| this.read.take(answer));
    }
    /// What was written and not sent.
    pub fn draft(&self, cx: &App) -> String {
        self.reply.read(cx).value().to_string()
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.draft(cx).trim().to_owned();
        if body.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let input = GroupPostCreateInput {
            group_id: self.group.clone(),
            topic_id: self.id.clone(),
            body,
            ..Default::default()
        };
        let work = move |api: Api| api.call::<GroupPostCreate>(&input);
        cx.work_in(window, work, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.reply
                        .update(cx, |reply, cx| reply.set_value("", window, cx));
                    if answer.post.moderation_state == "pending" {
                        toast(cx.text("groups.app.pendingModerationNotice"), window, cx);
                    }
                    touch(&this.board, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }

    fn manage(
        &self,
        change: impl FnOnce(&mut GroupTopicManageInput),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut input = GroupTopicManageInput {
            group_id: self.group.clone(),
            topic_id: self.id.clone(),
            ..Default::default()
        };
        change(&mut input);
        let _ = self.board.update(cx, |board, cx| {
            board.act("", window, cx, move |api| {
                api.call::<GroupTopicManage>(&input)
            });
        });
    }
    /// Asks which member looks after the conversation.
    fn ask_assignee(&self, now: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let (group, topic) = (self.group.clone(), self.id.clone());
        let id = group.clone();
        let read =
            move |api: Api| api.call::<GroupMembersExpanded>(&GroupMembersExpandedInput { id });
        let board = self.board.clone();
        cx.work_in(window, read, move |_, answer, window, cx| {
            let members = match answer {
                Ok(answer) => answer.members,
                Err(error) => return toast_problem(&error, window, cx),
            };
            let nobody = Choice::from(("", cx.text("groups.app.unassigned")));
            let members = members.into_iter().map(|member| {
                let choice = Choice::from((member.user_id, member.name));
                choice.with(member.email.unwrap_or_default())
            });
            let choices = std::iter::once(nobody).chain(members).collect();
            let form = Form::new(window, cx, |form| {
                form.pick(
                    "who",
                    "groups.app.assignee",
                    &now.unwrap_or_default(),
                    choices,
                );
            });
            let ask = asking("groups.app.assignee", "groups.save", cx);
            let _ = board.update(cx, |board, cx| {
                board.ask(ask, form, "", window, cx, move |api, given| {
                    api.call::<GroupTopicManage>(&GroupTopicManageInput {
                        group_id: group.clone(),
                        topic_id: topic.clone(),
                        assignee_id: Some(given.some("who")),
                        ..Default::default()
                    })
                });
            });
        });
    }
    fn ask_note(&self, now: String, window: &mut Window, cx: &mut Context<Self>) {
        let (group, topic) = (self.group.clone(), self.id.clone());
        let form = Form::new(window, cx, |form| {
            form.lines("note", "groups.app.resolutionNote", &now);
        });
        let ask = asking("groups.app.resolutionNote", "groups.save", cx);
        let _ = self.board.update(cx, |board, cx| {
            board.ask(ask, form, "groups.saved", window, cx, move |api, given| {
                api.call::<GroupTopicManage>(&GroupTopicManageInput {
                    group_id: group.clone(),
                    topic_id: topic.clone(),
                    resolution_note: Some(given.some("note")),
                    ..Default::default()
                })
            });
        });
    }

    fn draw_inbox(&self, topic: &Topic, rights: Rights, cx: &mut Context<Self>) -> AnyElement {
        let me = &Workspace::of(cx).me.user.id;
        let editable = rights.manages || topic.assignee_id.as_ref() == Some(me);
        let state = row()
            .gap(px(6.))
            .child(symbol(status_icon(&topic.status)).size(px(16.)))
            .child(status_text(&topic.status, cx));
        let state =
            if editable {
                let (view, now) = (cx.weak_entity(), topic.status.clone());
                let button = Button::new("status").small().child(state).dropdown_menu(
                    move |mut menu, _, cx| {
                        for status in STATUSES.into_iter().filter(|status| *status != now) {
                            let view = view.clone();
                            let words = status_text(status, cx);
                            let choose =
                                move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.manage(
                                            |input| input.status = Some(status.to_owned()),
                                            window,
                                            cx,
                                        );
                                    });
                                };
                            let name = format!("status {status}");
                            menu = menu
                                .item(menu_item(name, status_icon(status), words).on_click(choose));
                        }
                        menu
                    },
                );
                div()
                    .relative()
                    .child(button)
                    .named("status")
                    .into_any_element()
            } else {
                state.into_any_element()
            };
        let name = topic.assignee_name.clone().map(SharedString::from);
        let name = name.unwrap_or_else(|| cx.text("groups.app.unassigned"));
        let assignee = if rights.manages {
            let now = topic.assignee_id.clone();
            Button::new("assignee")
                .small()
                .icon(symbol("person"))
                .label(name)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask_assignee(now.clone(), window, cx);
                }))
                .named("assignee")
                .into_any_element()
        } else {
            quiet(name, cx).into_any_element()
        };
        let note = topic.resolution_note.clone().unwrap_or_default();
        let edit = editable.then(|| {
            let label = if note.is_empty() {
                "groups.addNote"
            } else {
                "groups.editNote"
            };
            let now = note.clone();
            Button::new("note")
                .ghost()
                .small()
                .label(cx.text(label))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.ask_note(now.clone(), window, cx)),
                )
                .named("note")
        });
        column()
            .gap(px(8.))
            .child(
                row()
                    .gap(px(8.))
                    .child(state)
                    .child(assignee)
                    .children(edit),
            )
            .children(
                (!note.is_empty())
                    .then(|| ows_ui::cards::note("description", note, Tone::Plain, cx)),
            )
            .into_any_element()
    }

    fn draw_post(&self, post: &Post, topic: &Topic, rights: Rights, cx: &App) -> AnyElement {
        let by_mail =
            (post.source == "email").then(|| chip_in(cx.text("groups.email"), Tone::Plain, cx));
        let waits = rights.manages
            && topic.moderation_state == "approved"
            && post.moderation_state == "pending";
        let decision = waits.then(|| {
            let message = Waiting {
                group: self.group.clone(),
                kind: "post",
                id: post.id.clone(),
                author: post.author_name.clone(),
            };
            draw_decision(message, self.board.clone(), cx)
        });
        column()
            .gap(px(8.))
            .py(px(12.))
            .border_b_1()
            .border_color(cx.paint().outline_variant)
            .child(
                row()
                    .gap(px(10.))
                    .child(who(&post.author_id, &post.author_name, None, None, cx))
                    .children(by_mail)
                    .children(moderation_chip(&post.moderation_state, cx))
                    .child(div().flex_1())
                    .child(quiet(when(post.created_at, cx), cx).text_size(px(12.))),
            )
            .child(div().child(post.body.clone()))
            .children(decision)
            .into_any_element()
    }
}

impl Render for Thread {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let read = match &self.read {
            Loaded::Ready(read) => read,
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.read = Loaded::Waiting;
                    this.again(cx);
                    cx.notify();
                });
                return failed(error, retry, cx).into_any_element();
            }
        };
        let Some(group) = group_of(&self.board, cx) else {
            return waiting(cx).into_any_element();
        };
        let (topic, rights) = (&read.topic, Rights::of(&group, cx));
        let approved = topic.moderation_state == "approved";
        let inbox = group.settings.collaborative_inbox == Some(true) && approved;
        let posts: Vec<_> = read
            .posts
            .iter()
            .map(|post| self.draw_post(post, topic, rights, cx))
            .collect();
        let count = [("count", (topic.post_count as i64).into())];
        let empty = self.draft(cx).trim().is_empty();
        let reply = (rights.posts && approved).then(|| {
            row()
                .flex_none()
                .items_end()
                .gap(px(8.))
                .p(px(12.))
                .border_t_1()
                .border_color(cx.paint().outline_variant)
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(Textarea::new(&self.reply))
                        .named("reply"),
                )
                .child(
                    press_first("send", "groups.app.sendReply", cx)
                        .disabled(empty || self.busy)
                        .on_click(cx.listener(|this, _, window, cx| this.send(window, cx))),
                )
        });
        column()
            .size_full()
            .child(
                div().flex_1().min_h_0().child(
                    div().size_full().overflow_y_scrollbar().child(
                        column()
                            .max_w(px(820.))
                            .p(px(16.))
                            .gap(px(10.))
                            .child(heading(topic.subject.clone()))
                            .child(quiet(cx.text_with("groups.app.postCount", &count), cx))
                            .children(inbox.then(|| self.draw_inbox(topic, rights, cx)))
                            .children(posts),
                    ),
                ),
            )
            .children(reply)
            .into_any_element()
    }
}

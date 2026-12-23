//! The tasks of a conversation, and the dialog that makes or changes one.

use crate::{
    form::Form,
    place::RoomPlace,
    task_card,
    wire::{Room, SendPost},
};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    scroll::ScrollableElement,
};
use ows_api::{chat, todos};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{
        chip, column, confirm, empty, failed, icon_button, quiet, row, symbol, toast_problem,
        waiting,
    },
    people::person,
};

pub struct Tasks {
    room: Room,
    board: Loaded<chat::TodosBoardOutput>,
    members: Vec<chat::member_list::Member>,
    show_done: bool,
    _follows: Subscription,
}

/// What a new task or a changed one says.
#[derive(Clone, Default)]
pub struct Wanted {
    pub item: Option<chat::todos_board::Item>,
    /// The list of the space, where it is not one's own.
    pub list: Option<String>,
    pub title: String,
    pub notes: String,
    /// Who can be asked to do it, by their ids.
    pub people: Vec<(String, SharedString)>,
}

impl Tasks {
    pub fn new(room: Room, cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(&["todos.", "chat.todos."], Self::read);
        let mut this = Self {
            room,
            board: Loaded::Waiting,
            members: vec![],
            show_done: false,
            _follows: follows,
        };
        let input = chat::MemberListInput {
            conversation: this.room.id.clone(),
        };
        cx.call::<chat::MemberList>(input, |this, members, cx| {
            this.members = members.unwrap_or_default();
            cx.notify();
        });
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = chat::TodosBoardInput {
            conversation: self.room.id.clone(),
        };
        cx.call::<chat::TodosBoard>(input, |this, board, _| this.board.take(board));
    }
    fn done(&mut self, answer: Answer<()>, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
        self.read(cx);
    }

    fn people(&self, cx: &App) -> Vec<(String, SharedString)> {
        let me = Workspace::of(cx).me.user.id.clone();
        let mut people = vec![(me.clone(), cx.text("chat.you"))];
        let others = self
            .members
            .iter()
            .filter(|one| one.id != me && one.external != Some(true));
        people.extend(others.map(|one| (one.id.clone(), one.name.clone().into())));
        people
    }
    fn edit(
        &self,
        item: Option<chat::todos_board::Item>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let list = self.board.ready().map(|board| board.list.clone());
        let title = item
            .as_ref()
            .map(|item| item.title.clone())
            .unwrap_or_default();
        let notes = item
            .as_ref()
            .and_then(|item| item.notes.clone())
            .unwrap_or_default();
        let wanted = Wanted {
            item,
            list,
            title,
            notes,
            people: self.people(cx),
        };
        let view = cx.entity();
        ask_task(
            wanted,
            move |_, _, cx| view.update(cx, |this, cx| this.read(cx)),
            window,
            cx,
        );
    }

    fn line(&self, item: &chat::todos_board::Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let me = &Workspace::of(cx).me.user.id;
        let owner = item.assigned_to.as_ref().unwrap_or(&item.owner);
        let mine = item.owner.id == *me;
        let (finished, waits) = (item.state == "done", item.assigned_to.is_some());
        let known = self.members.iter().find(|member| member.id == owner.id);
        let name = known
            .map(|member| member.name.clone())
            .or_else(|| owner.name.clone())
            .unwrap_or_default();
        let check = {
            let id = item.id.clone();
            let label = cx.text(if finished {
                "chat.tasks.reopen"
            } else {
                "chat.tasks.markDone"
            });
            Checkbox::new(SharedString::from(format!("done {id}")))
                .checked(finished)
                .accessibility_label(label)
                .on_click(cx.listener(move |_, on: &bool, window, cx| {
                    let (id, on) = (id.clone(), *on);
                    cx.work_in(
                        window,
                        move |api| {
                            if on {
                                let input = todos::ItemCompleteInput {
                                    item: id,
                                    ..Default::default()
                                };
                                api.call::<todos::ItemComplete>(&input).map(|_| ())
                            } else {
                                let input = todos::ItemReopenInput { item: id };
                                api.call::<todos::ItemReopen>(&input).map(|_| ())
                            }
                        },
                        Self::done,
                    );
                }))
        };
        let changed = item.clone();
        let due = item.due.as_ref().and_then(|due| {
            let day: jiff::civil::Date = due.date.as_deref()?.parse().ok()?;
            Some(cx.clock().date_of(day))
        });
        let due = due.map(|due| {
            let words = quiet(due, cx);
            if item.overdue {
                words.text_color(paint.error)
            } else {
                words
            }
        });
        let source = item
            .source
            .as_ref()
            .filter(|source| source.r#type.as_deref() == Some("chat.message"));
        let source = source.and_then(|source| source.id.clone()).map(|message| {
            let place = RoomPlace::of(&self.room.id).message(&message);
            icon_button(
                SharedString::from(format!("source {}", item.id)),
                "link",
                cx.text("chat.tasks.sourceMessage"),
            )
            .small()
            .on_click(move |_, window, cx| open(place.route(), window, cx))
        });
        let discuss = known.filter(|_| self.room.allows("post")).map(|person| {
            let workspace = Workspace::of(cx).me.workspace.as_ref();
            let workspace = workspace.map(|one| one.id.clone()).unwrap_or_default();
            let (room, id) = (&self.room.id, &item.id);
            let input = task_card::message(room, id, &person.id, &person.name, &workspace);
            let name = SharedString::from(format!("discuss {}", item.title));
            icon_button(
                SharedString::from(format!("discuss {id}")),
                "chat",
                cx.text("chat.tasks.discuss"),
            )
            .small()
            .on_click(cx.listener(move |_, _, window, cx| {
                cx.call_in::<SendPost>(window, input.clone(), |this, answer, window, cx| {
                    this.done(answer.map(|_| ()), window, cx);
                });
            }))
            .named(name)
        });
        let remove = mine.then(|| {
            let (view, name) = (cx.entity(), format!("remove-task {}", item.title));
            let (item, label) = (item.clone(), cx.text("chat.tasks.remove"));
            icon_button(
                SharedString::from(format!("remove {}", item.id)),
                "delete",
                label.clone(),
            )
            .small()
            .on_click(move |_, window, cx| {
                let (view, id) = (view.clone(), item.id.clone());
                let lead =
                    cx.text_with("chat.tasks.removeText", &[("title", (&item.title).into())]);
                let then = move |window: &mut Window, cx: &mut App| {
                    let input = todos::ItemDeleteInput { item: id.clone() };
                    view.update(cx, |_, cx| {
                        cx.call_in::<todos::ItemDelete>(
                            window,
                            input,
                            |this, answer, window, cx| {
                                this.done(answer.map(|_| ()), window, cx);
                            },
                        );
                    });
                };
                confirm(label.clone(), lead, label.clone(), true, then, window, cx);
            })
            .named(name)
        });
        let given = [("name", (&name).into())];
        row()
            .group("task")
            .w_full()
            .items_start()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .child(
                div()
                    .relative()
                    .when(!mine, |check| check.opacity(0.5))
                    .child(check)
                    .named(format!("check {}", item.title)),
            )
            .child(
                column()
                    .id(SharedString::from(format!("task {}", item.id)))
                    .flex_1()
                    .min_w_0()
                    .relative()
                    .cursor_pointer()
                    .child(
                        div()
                            .when(finished, |title| title.line_through().opacity(0.6))
                            .child(item.title.clone()),
                    )
                    .children(waits.then(|| quiet(cx.text_with("chat.tasks.waiting", &given), cx)))
                    .children(due)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.edit(Some(changed.clone()), window, cx)
                    }))
                    .named(format!("task {}", item.title)),
            )
            .children(source)
            .children(discuss)
            .children(remove)
            .child(person(
                &owner.id,
                name.clone(),
                known.and_then(|one| one.picture.clone()),
                22.,
                cx,
            ))
            .into_any_element()
    }

    /// Something an agent proposed, or that waits for one's own yes.
    fn proposal(&self, item: &chat::todos_board::Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let button = |yes: bool, label: &str, cx: &mut Context<Self>| {
            let (id, version) = (item.id.clone(), item.version);
            let word = if yes { "yes" } else { "no" };
            let button = Button::new(SharedString::from(format!("{word} {id}")))
                .small()
                .label(cx.text(label));
            let button = if yes {
                button.primary()
            } else {
                button.outline()
            };
            button
                .on_click(cx.listener(move |_, _, window, cx| {
                    let id = id.clone();
                    cx.work_in(
                        window,
                        move |api| {
                            if yes {
                                let input = todos::ItemConfirmInput {
                                    item: id,
                                    expected_version: Some(version),
                                    ..Default::default()
                                };
                                api.call::<todos::ItemConfirm>(&input).map(|_| ())
                            } else {
                                let input = todos::ItemDismissInput { item: id };
                                api.call::<todos::ItemDismiss>(&input).map(|_| ())
                            }
                        },
                        Self::done,
                    );
                }))
                .named(format!("{word} {}", item.title))
        };
        column()
            .gap(px(6.))
            .mx(px(12.))
            .my(px(4.))
            .p(px(10.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .child(item.title.clone())
            .child(
                row()
                    .gap(px(6.))
                    .child(button(true, "chat.tasks.confirm", cx))
                    .child(button(false, "chat.tasks.dismiss", cx)),
            )
            .into_any_element()
    }
}

/// Asks what is to be done, by when and by whom, and makes the task or changes it.
pub fn ask_task(
    wanted: Wanted,
    then: impl Fn(String, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let me = Workspace::of(cx).me.user.id.clone();
    let item = wanted.item.clone();
    let due = item
        .as_ref()
        .and_then(|item| item.due.as_ref()?.date.as_deref()?.parse().ok());
    let owner = item
        .as_ref()
        .map(|item| item.assigned_to.as_ref().unwrap_or(&item.owner).id.clone());
    let owner = owner.unwrap_or_else(|| me.clone());
    let form = Form::new()
        .line(
            "task-title",
            cx.text("chat.tasks.column"),
            &wanted.title,
            window,
            cx,
        )
        .lines(
            "task-notes",
            cx.text("chat.tasks.notes"),
            &wanted.notes,
            window,
            cx,
        )
        .day("task-due", cx.text("chat.tasks.dueDate"), due, window, cx);
    let several = wanted.people.len() > 1;
    let form = if several {
        form.choice(
            "task-owner",
            cx.text("chat.tasks.assignee"),
            &owner,
            wanted.people.clone(),
        )
        .note(cx.text("chat.tasks.spaceHint"))
        .only_if({
            let me = me.clone();
            move |form, cx| form.text("task-owner", cx) == me
        })
        .note(cx.text("chat.tasks.invitationHint"))
        .only_if(move |form, cx| form.text("task-owner", cx) != me)
    } else {
        let hint = if wanted.list.is_some() {
            "chat.tasks.spaceHint"
        } else {
            "chat.tasks.personalHint"
        };
        form.note(cx.text(hint))
    };
    let (title, action) = if item.is_some() {
        ("chat.tasks.edit", "chat.save")
    } else {
        ("chat.tasks.new", "chat.tasks.add")
    };
    let then = std::rc::Rc::new(then);
    form.open(
        cx.text(title),
        cx.text(action),
        move |form, window, cx| {
            let title = form.text("task-title", cx);
            if title.is_empty() {
                return;
            }
            let notes = Some(form.text("task-notes", cx));
            let due = form.date("task-due", cx);
            let to = if several {
                form.text("task-owner", cx)
            } else {
                owner.clone()
            };
            let (assigned, item, list) = (to != owner, item.clone(), wanted.list.clone());
            let (then, said) = (then.clone(), title.clone());
            form.run(
                window,
                cx,
                move |api| {
                    let id = match item {
                        Some(item) => {
                            let input = todos::ItemUpdateInput {
                                item: item.id,
                                expected_version: Some(item.version),
                                title: Some(title),
                                notes,
                                due: Some(due),
                                ..Default::default()
                            };
                            api.call::<todos::ItemUpdate>(&input)?.id
                        }
                        None => {
                            let input = todos::ItemCreateInput {
                                title,
                                notes,
                                list,
                                due: due.map(Some),
                                proposed: assigned.then_some(true),
                                ..Default::default()
                            };
                            api.call::<todos::ItemCreate>(&input)?.id
                        }
                    };
                    if assigned {
                        api.call::<todos::ItemAssign>(&todos::ItemAssignInput { item: id, to })?;
                    }
                    Ok(())
                },
                move |(), window, cx| then(said, window, cx),
            );
        },
        window,
        cx,
    );
}

impl Render for Tasks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let board = match &self.board {
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                return failed(error, again, cx).into_any_element();
            }
            Loaded::Ready(board) => board.clone(),
        };
        let (done, open_ones): (Vec<_>, Vec<_>) =
            board.items.iter().partition(|item| item.state == "done");
        let add = board.can_create.then(|| {
            Button::new("add-task")
                .outline()
                .icon(symbol("add"))
                .label(cx.text("chat.tasks.new"))
                .on_click(cx.listener(|this, _, window, cx| this.edit(None, window, cx)))
                .named("add-task")
        });
        let all = Button::new("all-tasks")
            .link()
            .label(cx.text("chat.tasks.openInTasks"))
            .on_click(|_, window, cx| open(Route::of(["tasks"]), window, cx));
        let pending = board.pending.iter().map(|item| self.proposal(item, cx));
        let pending: Vec<_> = pending.collect();
        let count = i64::try_from(pending.len()).unwrap_or(0);
        let proposed = (count > 0).then(|| {
            let words = cx.text_with("chat.tasks.pendingCount", &[("count", count.into())]);
            row()
                .px(px(12.))
                .pt(px(8.))
                .gap(px(6.))
                .child(words)
                .child(chip(
                    cx.text("chat.tasks.onlyYou"),
                    cx.paint().surface_container_high,
                    cx.paint().on_surface_variant,
                ))
        });
        let nothing = open_ones
            .is_empty()
            .then(|| empty("check_circle", cx.text("chat.tasks.empty"), None, cx).h(px(160.)));
        let finished = i64::try_from(done.len()).unwrap_or(0);
        let toggle = (finished > 0).then(|| {
            let words = cx.text_with("chat.tasks.completedCount", &[("count", finished.into())]);
            let icon = if self.show_done {
                "keyboard_arrow_down"
            } else {
                "chevron_right"
            };
            Button::new("show-done")
                .ghost()
                .icon(symbol(icon))
                .label(words)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_done = !this.show_done;
                    cx.notify();
                }))
                .named("show-done")
        });
        let open_ones: Vec<_> = open_ones
            .into_iter()
            .map(|item| self.line(item, cx))
            .collect();
        let done: Vec<_> = if self.show_done {
            done.into_iter().map(|item| self.line(item, cx)).collect()
        } else {
            vec![]
        };
        let private = {
            let conversation = self.room.id.clone();
            Checkbox::new("remind-private")
                .label(cx.text("chat.tasks.remindPrivate"))
                .checked(board.remind_in_private)
                .on_click(cx.listener(move |_, on: &bool, window, cx| {
                    let input = chat::TodosPreferencesSetInput {
                        conversation: conversation.clone(),
                        remind_in_private: *on,
                    };
                    cx.call_in::<chat::TodosPreferencesSet>(
                        window,
                        input,
                        |this, answer, window, cx| {
                            this.done(answer.map(|_| ()), window, cx);
                        },
                    );
                }))
        };
        let body = column()
            .child(
                row()
                    .justify_between()
                    .px(px(12.))
                    .py(px(8.))
                    .children(add)
                    .child(all),
            )
            .children(proposed)
            .children(pending)
            .children(nothing)
            .children(open_ones)
            .children(toggle)
            .children(done)
            .child(div().px(px(12.)).py(px(12.)).child(private));
        div()
            .size_full()
            .child(body)
            .overflow_y_scrollbar()
            .into_any_element()
    }
}

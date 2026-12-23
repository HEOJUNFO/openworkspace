//! What the person was told: the list by what is to be done with it, and the details of what is to be decided beside
//! it. The page's is `modules/notifications/client/List.tsx`.

use crate::{
    act,
    detail::{Closed, Detail},
    notice,
    words::{safe, title, waits},
};
use gpui::{
    AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement,
    KeyDownEvent, Render, Role, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    scroll::ScrollableElement,
    spinner::Spinner,
};
use ows_api::notifications::{
    AttentionDigest, AttentionDigestInput, AttentionDismiss, AttentionDismissInput, AttentionList,
    AttentionListInput, AttentionRestore, AttentionRestoreInput, NotificationRead,
    NotificationReadInput, NotificationRemove, NotificationRemoveInput, attention_list::Item,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open, open_link,
    parts::{
        column, empty, failed, heading, icon_button, main_head, menu_item, row, symbol, toast,
        toast_problem, waiting_rows,
    },
    pick::choice_button,
};

const PAGE: i64 = 30;
/// How the list can be narrowed: the page's address, and the text beside it.
pub const STATES: [(&str, &str, &str); 5] = [
    ("all", "inbox", "notices.all"),
    ("unread", "mail", "notices.unreadOnly"),
    ("todo", "pending_actions", "notices.attention.filterTodo"),
    ("done", "task_alt", "notices.attention.filterDone"),
    (
        "dismissed",
        "do_not_disturb_on",
        "notices.attention.state.dismissed",
    ),
];
const KINDS: [(&str, &str); 9] = [
    ("todos.task.due", "todosDue"),
    ("approvals.request.pending", "approvals"),
    ("copilot.pending_change", "pendingChanges"),
    ("copilot.proposal", "copilotProposals"),
    ("admin.incident", "incidents"),
    ("models.learning.proposal", "learningProposals"),
    ("notifications.request.pending", "requests"),
    ("notifications.mention", "mentions"),
    ("notifications.digest", "digest"),
];

pub struct Inbox {
    state: &'static str,
    kind: String,
    pub unread: usize,
    list: Loaded<Vec<Item>>,
    next: Option<String>,
    more: bool,
    /// What the arrows stand on.
    at: Option<String>,
    detail: Option<(Entity<Detail>, Subscription)>,
    focus: FocusHandle,
    _heard: Subscription,
}
/// Said when the number of unread changes.
pub struct Counted;
impl EventEmitter<Counted> for Inbox {}
impl Focusable for Inbox {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Inbox {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            state: STATES[0].0,
            kind: String::new(),
            unread: 0,
            list: Loaded::Waiting,
            next: None,
            more: false,
            at: None,
            detail: None,
            focus: cx.focus_handle(),
            _heard: cx.follow(&["notifications."], Self::read),
        };
        this.read(cx);
        this
    }

    pub fn state(&self) -> &'static str {
        self.state
    }
    pub fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let state = route.get("status").unwrap_or_default();
        let state = STATES.iter().find(|(id, ..)| *id == state);
        let state = state.map_or(STATES[0].0, |(id, ..)| id);
        let kind = route.get("kind").unwrap_or_default();
        let kind = KINDS.iter().find(|(id, _)| *id == kind);
        let kind = kind.map_or("", |(id, _)| id);
        if state != self.state || kind != self.kind {
            (self.state, self.kind) = (state, kind.to_owned());
            (self.list, self.next, self.at) = (Loaded::Waiting, None, None);
            self.read(cx);
        }
        self.focus.focus(window, cx);
        cx.notify();
    }
    fn route(state: &str, kind: &str) -> Route {
        let mut route = Route::of(["notifications"]);
        if state != STATES[0].0 {
            route = route.with("status", state);
        }
        if !kind.is_empty() {
            route = route.with("kind", kind);
        }
        route
    }

    fn input(&self, limit: i64, before: Option<String>) -> AttentionListInput {
        AttentionListInput {
            status: Some(self.state.into()),
            kind: (!self.kind.is_empty()).then(|| self.kind.clone()),
            limit: Some(limit),
            before,
            ..Default::default()
        }
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        // As many as are shown, so that what was read further down stays in its place.
        let shown = self.list.ready().map_or(0, Vec::len) as i64;
        let input = self.input(shown.clamp(PAGE, 100), None);
        let asked = (self.state, self.kind.clone());
        let name = format!("{} {}", asked.0, asked.1);
        cx.read::<AttentionList>(&name, input, move |this, answer, cx| {
            if asked != (this.state, this.kind.clone()) {
                return;
            }
            if let Ok(answer) = &answer {
                this.next = answer.next.clone();
                this.unread = answer.unread as usize;
                cx.emit(Counted);
            }
            this.list.take(answer.map(|answer| answer.items));
        });
    }
    fn read_on(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(before) = self.next.take() else {
            return;
        };
        self.more = true;
        let input = self.input(PAGE, Some(before.clone()));
        let asked = (self.state, self.kind.clone());
        cx.call_in::<AttentionList>(window, input, move |this, answer, window, cx| {
            this.more = false;
            if asked != (this.state, this.kind.clone()) {
                return;
            }
            match answer {
                Ok(answer) => {
                    this.next = answer.next;
                    if let Some(list) = this.list.ready_mut() {
                        list.extend(answer.items);
                    }
                }
                Err(error) => {
                    this.next = Some(before);
                    toast_problem(&error, window, cx);
                }
            }
        });
        cx.notify();
    }

    fn mark(
        &mut self,
        ids: Option<Vec<String>>,
        read: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // Shown at once, and put right by the answer.
        let now = read.then(|| cx.clock().now().timestamp().as_millisecond() as f64);
        for item in self.list.ready_mut().into_iter().flatten() {
            if ids.as_ref().is_none_or(|ids| ids.contains(&item.id)) {
                item.read_at = now;
            }
        }
        let input = NotificationReadInput {
            all: ids.is_none().then_some(true),
            ids,
            read: Some(read),
        };
        cx.call_in::<NotificationRead>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
        cx.notify();
    }
    /// Takes an item out of the list before the workspace answers, which then says what stands there.
    fn take(&mut self, id: &str) {
        if let Some(list) = self.list.ready_mut() {
            list.retain(|item| item.id != id);
        }
    }
    fn dismiss(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        self.take(&id);
        let input = AttentionDismissInput { id: id.clone() };
        cx.call_in::<AttentionDismiss>(window, input, move |this, answer, window, cx| {
            match answer {
                Ok(_) => act::dismissed(id, window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
        cx.notify();
    }
    fn restore(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        self.take(&id);
        let input = AttentionRestoreInput { id };
        cx.call_in::<AttentionRestore>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
        cx.notify();
    }
    fn remove(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        self.take(&id);
        let input = NotificationRemoveInput { ids: vec![id] };
        cx.call_in::<NotificationRemove>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
        cx.notify();
    }
    fn digest(&mut self, window: &Window, cx: &mut Context<Self>) {
        let input = AttentionDigestInput::default();
        cx.call_in::<AttentionDigest>(window, input, |this, answer, window, cx| {
            match answer {
                Ok(made) if made.item_count > 0 => {
                    let given = [("count", made.item_count.into())];
                    let text = cx.text_with("notices.attention.digestCreated", &given);
                    toast(text, window, cx);
                }
                Ok(_) => toast(cx.text("notices.attention.digestEmpty"), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
    }

    /// What is to be decided opens beside the list. Anything else was read by that, and leads to its place.
    fn enter(&mut self, item: &Item, window: &mut Window, cx: &mut Context<Self>) {
        self.at = Some(item.id.clone());
        let link = safe(item.link.as_deref()).map(str::to_owned);
        if !item.decision
            && let Some(link) = link
        {
            if item.read_at.is_none() {
                self.mark(Some(vec![item.id.clone()]), true, window, cx);
            }
            return open_link(&link, window, cx);
        }
        self.show(item.id.clone(), window, cx);
    }
    fn show(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let detail = cx.new(|cx| Detail::new(id, window, cx));
        let closed = cx.subscribe_in(&detail, window, |this, _, _: &Closed, window, cx| {
            this.detail = None;
            this.focus.focus(window, cx);
            this.read(cx);
            cx.notify();
        });
        self.detail = Some((detail, closed));
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.list.ready().map(Vec::as_slice).unwrap_or_default();
        let at = list
            .iter()
            .position(|item| Some(&item.id) == self.at.as_ref());
        let step = |at: Option<usize>| at.and_then(|at| list.get(at)).map(|item| item.id.clone());
        match event.keystroke.key.as_str() {
            "down" => self.at = step(Some(at.map_or(0, |at| at + 1))).or(self.at.take()),
            "up" => self.at = step(at.and_then(|at| at.checked_sub(1))).or(self.at.take()),
            "enter" => {
                if let Some(item) = at.and_then(|at| list.get(at)).cloned() {
                    self.enter(&item, window, cx);
                }
            }
            "escape" if self.detail.is_some() => self.detail = None,
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// What can be done with an item from its row.
    fn actions(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let new = item.read_at.is_none();
        let button = |icon: &'static str, label: &str, cx: &Context<Self>| {
            icon_button(icon, icon, cx.text(label)).small()
        };
        let (read, gone, back) = (item.id.clone(), item.id.clone(), item.id.clone());
        let removed = item.id.clone();
        let (icon, label) = if new {
            ("check", "notices.markRead")
        } else {
            ("mail", "notices.markUnread")
        };
        let actions = if item.state == "dismissed" {
            vec![
                button("undo", "notices.restore", cx)
                    .named(format!("restore {}", item.id))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.restore(back.clone(), window, cx);
                    })),
            ]
        } else {
            let mark = button(icon, label, cx)
                .named(format!(
                    "{} {}",
                    if new { "read" } else { "unread" },
                    item.id
                ))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.mark(Some(vec![read.clone()]), new, window, cx);
                }));
            let dismiss = waits(&item.state).then(|| {
                button("close", "notices.attention.dismiss", cx)
                    .named(format!("dismiss {}", item.id))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.dismiss(gone.clone(), window, cx);
                    }))
            });
            [Some(mark), dismiss].into_iter().flatten().collect()
        };
        row()
            .children(actions)
            .child(
                button("delete", "notices.remove", cx)
                    .named(format!("remove {}", item.id))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.remove(removed.clone(), window, cx);
                    })),
            )
            .into_any_element()
    }

    fn entry(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let here = self.at.as_ref() == Some(&item.id);
        let group = SharedString::from(format!("notice {}", item.id));
        let opened = item.clone();
        row()
            .id(group.clone())
            .group(group.clone())
            .role(Role::Button)
            .aria_label(title(cx.language(), item))
            .relative()
            .items_start()
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .when(here, |row| row.bg(paint.surface_container))
            .hover(|row| row.bg(paint.surface_hover))
            .child(notice::body(item, cx))
            .child(
                div()
                    .absolute()
                    .top(px(8.))
                    .right(px(10.))
                    .rounded(px(6.))
                    .bg(paint.surface)
                    .border_1()
                    .border_color(paint.outline_variant)
                    .invisible()
                    .group_hover(group.clone(), |actions| actions.visible())
                    .child(self.actions(item, cx)),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.enter(&opened, window, cx)))
            .named(group)
            .into_any_element()
    }

    fn list(&self, items: &[Item], cx: &mut Context<Self>) -> AnyElement {
        // What is to be done stands in the order of its importance, where a day says nothing.
        let dated = self.state != "todo";
        let clock = cx.clock().clone();
        let today = clock.now().date();
        let day = |item: &Item| {
            let days = (today - clock.at(item.at as i64).date()).get_days();
            match days {
                ..=0 => "notices.section.today",
                1 => "notices.section.yesterday",
                _ => "notices.section.earlier",
            }
        };
        let mut rows = vec![];
        let mut last = "";
        for item in items {
            let section = day(item);
            if dated && section != last {
                last = section;
                rows.push(
                    div()
                        .px(px(12.))
                        .pt(px(14.))
                        .pb(px(4.))
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(cx.paint().on_surface_variant)
                        .child(cx.text(section))
                        .into_any_element(),
                );
            }
            rows.push(self.entry(item, cx));
        }
        column()
            .id("items")
            .relative()
            .size_full()
            .overflow_y_scrollbar()
            .child(
                column()
                    .w_full()
                    .max_w(px(860.))
                    .mx_auto()
                    .p(px(12.))
                    .children(rows)
                    .when(self.next.is_some(), |list| {
                        list.child(
                            row().justify_center().p(px(10.)).child(
                                Button::new("more")
                                    .outline()
                                    .small()
                                    .label(cx.text("notices.showMore"))
                                    .named("more")
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.read_on(window, cx)),
                                    ),
                            ),
                        )
                    })
                    .when(self.more, |list| {
                        list.child(row().justify_center().p(px(10.)).child(Spinner::new()))
                    }),
            )
            .named("items")
            .into_any_element()
    }

    fn head(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (_, _, label) = STATES[STATES
            .iter()
            .position(|(id, ..)| *id == self.state)
            .unwrap_or_default()];
        let language = cx.language();
        let every = (String::new(), cx.text("notices.attention.allKinds"));
        let kinds = KINDS.iter().map(|(id, name)| {
            let name = language.text(&format!("notices.attention.kind.{name}"));
            (id.to_string(), name)
        });
        let kinds = std::iter::once(every).chain(kinds).collect();
        let state = self.state;
        let read = if self.unread > 0 {
            cx.text_with("notices.markAllReadCount", &[("count", self.unread.into())])
        } else {
            cx.text("notices.markAllRead")
        };
        let this = cx.entity();
        main_head(cx)
            .child(heading(cx.text(label)))
            .child(div().flex_1())
            .child(choice_button(
                "kind",
                &self.kind,
                kinds,
                move |kind: String, window, cx| open(Self::route(state, &kind), window, cx),
            ))
            .when(self.state != "dismissed", |head| {
                head.child(
                    Button::new("read-all")
                        .ghost()
                        .icon(symbol("done_all"))
                        .label(read)
                        .disabled(self.unread == 0)
                        .named("read-all")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.mark(None, true, window, cx)),
                        ),
                )
                .child(
                    icon_button("more-actions", "more_vert", cx.text("notices.moreActions"))
                        .named("more-actions")
                        .dropdown_menu(move |menu, _, cx| {
                            let this = this.clone();
                            let label = cx.text("notices.attention.buildDigest");
                            menu.item(menu_item("digest", "summarize", label).on_click(
                                move |_, window, cx| {
                                    this.update(cx, |this, cx| this.digest(window, cx));
                                },
                            ))
                        }),
                )
            })
    }
}

impl Render for Inbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = if !Workspace::of(cx).has("notifications") {
            empty("notifications_off", cx.text("notices.off"), None, cx).into_any_element()
        } else {
            match &self.list {
                Loaded::Waiting => waiting_rows(8).into_any_element(),
                Loaded::Failed(error) => {
                    failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                        .into_any_element()
                }
                Loaded::Ready(items) if items.is_empty() => {
                    let text = match self.state {
                        "unread" => "notices.noneUnread",
                        "todo" => "notices.noTasks",
                        "done" => "notices.noneDone",
                        "dismissed" => "notices.noneDismissed",
                        _ => "notices.none",
                    };
                    empty("notifications", cx.text(text), None, cx)
                        .relative()
                        .named("nothing")
                        .into_any_element()
                }
                Loaded::Ready(items) => self.list(&items.clone(), cx),
            }
        };
        // On a narrow window the details take the list's place.
        let narrow = window.viewport_size().width < px(1120.);
        let detail = self.detail.as_ref().map(|(detail, _)| detail.clone());
        div()
            .flex()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .when(detail.is_none() || !narrow, |page| {
                page.child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .child(self.head(cx))
                        .child(div().flex_1().min_h_0().child(content)),
                )
            })
            .children(detail.map(|detail| {
                div()
                    .h_full()
                    .map(|pane| {
                        if narrow {
                            pane.flex_1().min_w_0()
                        } else {
                            pane.flex_none()
                                .w(px(440.))
                                .border_l_1()
                                .border_color(cx.paint().outline_variant)
                        }
                    })
                    .child(detail)
            }))
    }
}

//! What waits for the person's decision, what they asked for, and what they decided.

use crate::{
    asked,
    request::{asker, icon, state},
};
use gpui::{
    AnyElement, Context, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement,
    KeyDownEvent, Render, Role, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use ows_api::workspace::{RequestList, RequestListInput, request_list::Request};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, open,
    parts::{column, empty, failed, heading, main_head, quiet, row, waiting_rows},
};

/// The lists: the server's name of each, its icon, its heading, and what stands there when it is empty.
pub const ROLES: [(&str, &str, &str, &str); 3] = [
    (
        "decider",
        "approval",
        "notices.request.toDecide",
        "notices.request.noneToDecide",
    ),
    (
        "asker",
        "send",
        "notices.request.asked",
        "notices.request.noneAsked",
    ),
    (
        "decided",
        "history",
        "notices.request.decided",
        "notices.request.noneDecided",
    ),
];

pub struct Requests {
    /// Which of the lists is shown.
    pub role: usize,
    lists: [Loaded<Vec<Request>>; 3],
    at: Option<String>,
    focus: FocusHandle,
    _heard: Subscription,
}
/// Said when the number of those that wait may have changed.
pub struct Counted;
impl EventEmitter<Counted> for Requests {}
impl Focusable for Requests {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Requests {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let kinds = &["workspace.request.", "automation.flow.taskownerchanged"];
        let mut this = Self {
            role: 0,
            lists: [Loaded::Waiting, Loaded::Waiting, Loaded::Waiting],
            at: None,
            focus: cx.focus_handle(),
            _heard: cx.follow(kinds, Self::read),
        };
        this.read(cx);
        this
    }
    pub fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let role = route.get("role").unwrap_or_default();
        self.role = ROLES
            .iter()
            .position(|(id, ..)| *id == role)
            .unwrap_or_default();
        self.focus.focus(window, cx);
        cx.notify();
    }
    /// How many wait for the person's decision.
    pub fn waiting(&self) -> usize {
        self.lists[0].ready().map_or(0, Vec::len)
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        for (at, (role, ..)) in ROLES.iter().enumerate() {
            let input = RequestListInput {
                role: Some((*role).into()),
                limit: Some(50),
                ..Default::default()
            };
            cx.read::<RequestList>(role, input, move |this, answer, cx| {
                this.lists[at].take(answer);
                cx.emit(Counted);
            });
        }
    }

    fn enter(id: &str, window: &mut Window, cx: &mut gpui::App) {
        open(Route::of(["requests", id]), window, cx);
    }
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.lists[self.role].ready();
        let list = list.map(Vec::as_slice).unwrap_or_default();
        let at = list
            .iter()
            .position(|one| Some(&one.id) == self.at.as_ref());
        let step = |at: Option<usize>| at.and_then(|at| list.get(at)).map(|one| one.id.clone());
        match event.keystroke.key.as_str() {
            "down" => self.at = step(Some(at.map_or(0, |at| at + 1))).or(self.at.take()),
            "up" => self.at = step(at.and_then(|at| at.checked_sub(1))).or(self.at.take()),
            "enter" => {
                if let Some(id) = step(at) {
                    Self::enter(&id, window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn entry(&self, request: &Request, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let title = asked::title(cx.language(), request);
        let name = SharedString::from(format!("request {}", request.id));
        let id = request.id.clone();
        let when = request.decided_at.unwrap_or(request.created_at);
        row()
            .id(name.clone())
            .role(Role::Button)
            .aria_label(title.clone())
            .relative()
            .items_start()
            .gap(px(12.))
            .px(px(12.))
            .py(px(12.))
            .rounded(px(8.))
            .cursor_pointer()
            .when(self.at.as_ref() == Some(&request.id), |row| {
                row.bg(paint.surface_container)
            })
            .hover(|row| row.bg(paint.surface_hover))
            .child(crate::notice::mark(icon(request), 36., cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .line_clamp(2)
                            .child(title),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(10.))
                            .child(asker(request, 20., cx))
                            .child(quiet(cx.short(when as i64), cx)),
                    ),
            )
            .child(state(request, cx).flex_none())
            .on_click(move |_, window, cx| Self::enter(&id, window, cx))
            .named(name)
            .into_any_element()
    }
}

impl Render for Requests {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (_, _, title, none) = ROLES[self.role];
        let content = match &self.lists[self.role] {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(list) if list.is_empty() => {
                empty("verified_user", cx.text(none), None, cx)
                    .relative()
                    .named("nothing")
                    .into_any_element()
            }
            Loaded::Ready(list) => {
                let list = list.clone();
                let rows: Vec<_> = list.iter().map(|one| self.entry(one, cx)).collect();
                column()
                    .id("requests")
                    .relative()
                    .size_full()
                    .overflow_y_scrollbar()
                    .child(
                        column()
                            .w_full()
                            .max_w(px(860.))
                            .mx_auto()
                            .p(px(12.))
                            .children(rows),
                    )
                    .named("requests")
                    .into_any_element()
            }
        };
        column()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(main_head(cx).child(heading(cx.text(title))))
            .child(div().flex_1().min_h_0().child(content))
    }
}

//! A field that chooses one of the project's tasks, or several: type a part of its name and take it.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable,
    IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    input::{Input, InputEvent, InputState},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{Pressed, column, icon_button, quiet, row, symbol},
};

use crate::sources::Item;

/// The chosen task is another one.
pub struct Picked;

pub struct PickTask {
    label: SharedString,
    tasks: Vec<Item>,
    find: Entity<InputState>,
    pub chosen: Option<Item>,
    /// Which of the found ones Enter takes.
    at: usize,
    _heard: Subscription,
}
impl EventEmitter<Picked> for PickTask {}
impl Focusable for PickTask {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.find.focus_handle(cx)
    }
}

impl PickTask {
    pub fn new(
        label: SharedString,
        tasks: Vec<Item>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("projects.plan.select");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = cx.subscribe_in(&find, window, |this, _, event, window, cx| match event {
            InputEvent::Change => {
                this.at = 0;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                if let Some(task) = this.found(cx).get(this.at).cloned() {
                    this.take(task, window, cx);
                }
            }
            _ => {}
        });
        Self {
            label,
            tasks,
            find,
            chosen: None,
            at: 0,
            _heard: heard,
        }
    }
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.chosen = None;
        cx.emit(Picked);
        cx.notify();
    }
    fn take(&mut self, task: Item, window: &mut Window, cx: &mut Context<Self>) {
        self.chosen = Some(task);
        self.find
            .update(cx, |find, cx| find.set_value("", window, cx));
        cx.emit(Picked);
        cx.notify();
    }
    fn found(&self, cx: &App) -> Vec<Item> {
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        self.tasks
            .iter()
            .filter(|task| task.title.to_lowercase().contains(&wanted))
            .take(20)
            .cloned()
            .collect()
    }
    fn draw_chosen(&self, task: &Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        row()
            .h(px(34.))
            .gap(px(8.))
            .px(px(10.))
            .rounded(px(6.))
            .bg(paint.primary_container)
            .text_color(paint.on_primary_container)
            .child(symbol("check_circle").size(px(16.)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(task.title.clone()),
            )
            .child(
                icon_button("another task", "close", cx.text("projects.plan.remove"))
                    .xsmall()
                    .on_click(cx.listener(|this, _, _, cx| this.clear(cx))),
            )
            .into_any_element()
    }
    fn draw_found(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let found = self.found(cx);
        if found.is_empty() {
            return quiet(cx.text("projects.plan.noResults"), cx).into_any_element();
        }
        let lines = found.into_iter().enumerate().map(|(at, task)| {
            let title = task.title.clone();
            row()
                .id(("task", at))
                .relative()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .pressed(paint.focus_ring)
                .hover(|line| line.bg(paint.surface_container_high))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.take(task.clone(), window, cx);
                }))
                .child(div().min_w_0().truncate().child(title.clone()))
                .named(format!("take {title}"))
        });
        column()
            .id("found tasks")
            .max_h(px(150.))
            .overflow_y_scroll()
            .children(lines)
            .into_any_element()
    }
}
impl Render for PickTask {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.chosen.clone() {
            Some(task) => self.draw_chosen(&task, cx),
            None => column()
                .gap(px(6.))
                .child(
                    div()
                        .relative()
                        .child(Input::new(&self.find))
                        .named(format!("find {}", self.label)),
                )
                .child(self.draw_found(cx))
                .into_any_element(),
        };
        column()
            .gap(px(4.))
            .child(quiet(self.label.clone(), cx))
            .child(body)
    }
}

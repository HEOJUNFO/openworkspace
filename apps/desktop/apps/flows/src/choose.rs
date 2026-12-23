//! A dialog to choose one of many: a field to search in, and the list below it. Used wherever a menu would be too long.

use crate::draw::searched;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render,
    Role, ScrollStrategy, SharedString, Subscription, UniformListScrollHandle, Window, div,
    prelude::*, px, uniform_list,
};
use gpui_component::{
    WindowExt,
    input::{InputEvent, InputState},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, quiet, row, symbol},
};
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct Offer {
    pub value: String,
    pub label: SharedString,
    pub line: SharedString,
    pub icon: Option<&'static str>,
}
impl Offer {
    pub fn new(value: impl Into<String>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            ..Self::default()
        }
    }
    pub fn line(mut self, line: impl Into<SharedString>) -> Self {
        self.line = line.into();
        self
    }
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }
}

type Chosen = Rc<dyn Fn(String, &mut Window, &mut App)>;

struct Chooser {
    options: Vec<Offer>,
    /// The options that fit what is typed, by their places.
    found: Vec<usize>,
    at: usize,
    search: Entity<InputState>,
    chosen: Chosen,
    list: UniformListScrollHandle,
    _typed: Subscription,
}

/// Opens the dialog, its field saying `hint` while it is empty. `chosen` gets the value and the dialog closes.
pub fn choose(
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    options: Vec<Offer>,
    chosen: impl Fn(String, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (title, hint) = (title.into(), hint.into());
    let chooser = cx.new(|cx| {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = cx.subscribe_in(
            &search,
            window,
            |this: &mut Chooser, _, event, window, cx| match event {
                InputEvent::Change => this.find(cx),
                InputEvent::PressEnter { .. } => this.take(this.at, window, cx),
                _ => {}
            },
        );
        Chooser {
            found: (0..options.len()).collect(),
            options,
            at: 0,
            search,
            chosen: Rc::new(chosen),
            list: UniformListScrollHandle::new(),
            _typed: typed,
        }
    });
    let focus = chooser.focus_handle(cx);
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .w(px(520.))
            .title(title.clone())
            .child(chooser.clone())
    });
    window.focus(&focus, cx);
}

impl Focusable for Chooser {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.search.focus_handle(cx)
    }
}
impl Chooser {
    fn find(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let fits = |option: &Offer| {
            let text = format!("{} {} {}", option.label, option.line, option.value).to_lowercase();
            query.split_whitespace().all(|word| text.contains(word))
        };
        let options = self.options.iter().enumerate();
        self.found = options
            .filter(|(_, option)| fits(option))
            .map(|(at, _)| at)
            .collect();
        self.at = 0;
        cx.notify();
    }
    fn take(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(option) = self.found.get(at).map(|at| &self.options[*at]) else {
            return;
        };
        let (value, chosen) = (option.value.clone(), self.chosen.clone());
        window.close_dialog(cx);
        window.defer(cx, move |window, cx| chosen(value, window, cx));
    }
    fn pressed(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let last = self.found.len().saturating_sub(1);
        self.at = match event.keystroke.key.as_str() {
            "down" => (self.at + 1).min(last),
            "up" => self.at.saturating_sub(1),
            _ => return,
        };
        self.list.scroll_to_item(self.at, ScrollStrategy::Nearest);
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for Chooser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let lined = self.options.iter().any(|option| !option.line.is_empty());
        let height = px(if lined { 52. } else { 36. });
        let rows = uniform_list(
            "options",
            self.found.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|at| {
                        let option = this.options.get(*this.found.get(at)?)?.clone();
                        Some(
                            row()
                                .id(at)
                                .role(Role::ListBoxOption)
                                .aria_label(option.label.clone())
                                .h(height)
                                .w_full()
                                .gap(px(10.))
                                .px(px(10.))
                                .rounded(px(6.))
                                .cursor_pointer()
                                .when(at == this.at, |row| row.bg(paint.surface_hover))
                                .hover(|row| row.bg(paint.surface_hover))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.take(at, window, cx);
                                }))
                                .children(option.icon.map(|icon| symbol(icon).size(px(18.))))
                                .child(
                                    column()
                                        .min_w_0()
                                        .flex_1()
                                        .child(div().truncate().child(option.label.clone()))
                                        .when(!option.line.is_empty(), |text| {
                                            text.child(
                                                quiet(option.line.clone(), cx)
                                                    .text_size(px(12.))
                                                    .truncate(),
                                            )
                                        }),
                                )
                                .named(format!("option {}", option.value)),
                        )
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.list)
        .h(height * (self.found.len().clamp(1, 8) as f32));
        column()
            .gap(px(10.))
            .on_key_down(cx.listener(Self::pressed))
            .child(searched("search", &self.search))
            .child(if self.found.is_empty() {
                quiet(cx.text("flows.catalog.empty"), cx)
                    .py(px(8.))
                    .into_any_element()
            } else {
                rows.into_any_element()
            })
    }
}

//! Adds sources to a notebook: something of the workspace that a search finds, or a text that is pasted.

use crate::{
    cited::one_line,
    model::{self, Page},
    notebook::Notebook,
};
use gpui::{
    AnyElement, AppContext, Context, Entity, Focusable, IntoElement, Render, SharedString, Window,
    div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
};
use ows_api::{Capability, knowledge::NotebookSourceAdd};
use ows_ui::{
    Calls, Loaded, Named, Words,
    fields::problem,
    parts::{column, field, quiet, row, symbol, waiting_rows},
    passage::{Passage, source_line},
};
use serde_json::{Value, json};
use std::collections::HashSet;

/// As much of a passage as names a source, as on the page.
const TITLE: usize = 80;

pub struct Adding {
    notebook: Entity<Notebook>,
    id: String,
    /// A text is pasted, and nothing is searched.
    pastes: bool,
    query: Entity<InputState>,
    found: Option<Loaded<Page>>,
    /// What was added since the dialog was opened, by the passages' ids.
    added: HashSet<String>,
    title: Entity<InputState>,
    content: Entity<TextareaState>,
    busy: bool,
    problem: Option<SharedString>,
}

impl Adding {
    pub fn new(
        id: String,
        notebook: Entity<Notebook>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("knowledge.notebooks.searchPlaceholder");
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        cx.subscribe_in(&query, window, |this: &mut Self, _, event, _, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.search(cx);
            }
            cx.notify();
        })
        .detach();
        let title = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe(&title, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        let hint = cx.text("knowledge.notebooks.noteContent");
        let content = cx.new(|cx| TextareaState::new(window, cx).placeholder(hint));
        cx.observe(&content, |_, _, cx| cx.notify()).detach();
        query.focus_handle(cx).focus(window, cx);
        Self {
            notebook,
            id,
            pastes: false,
            query,
            found: None,
            added: HashSet::new(),
            title,
            content,
            busy: false,
            problem: None,
        }
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        let query = self.query.read(cx).value().trim().to_owned();
        if query.is_empty() {
            return;
        }
        (self.found, self.problem) = (Some(Loaded::Waiting), None);
        let input = json!({ "query": query, "ranking": "keyword", "limit": 10 });
        cx.work(
            move |api| model::search(&api, &input),
            |this, answer, cx| {
                let mut found = Loaded::Waiting;
                found.take(answer);
                this.found = Some(found);
                cx.notify();
            },
        );
        cx.notify();
    }

    fn send(
        &mut self,
        input: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        (self.busy, self.problem) = (true, None);
        cx.work_in(
            window,
            move |api| api.call_value(NotebookSourceAdd::ID, &input),
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(_) => {
                        this.notebook.update(cx, |notebook, cx| notebook.added(cx));
                        then(this, window, cx);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    fn add(&mut self, passage: &Passage, window: &mut Window, cx: &mut Context<Self>) {
        let title: String = passage.text.trim().chars().take(TITLE).collect();
        let input = json!({
            "notebookId": self.id, "kind": "resource", "title": title,
            "resource": passage.resource, "passageId": passage.id,
        });
        let id = passage.id.clone();
        self.send(input, window, cx, |this, _, _| {
            this.added.insert(id);
        });
    }
    fn add_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = json!({
            "notebookId": self.id, "kind": "note",
            "title": self.title.read(cx).value().trim(),
            "content": self.content.read(cx).value().trim(),
        });
        self.send(input, window, cx, |_, window, cx| window.close_dialog(cx));
    }

    fn draw_found(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        Some(match self.found.as_ref()? {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => problem(cx.problem(error), cx).into_any_element(),
            Loaded::Ready(page) if page.passages.is_empty() => {
                quiet(cx.text("knowledge.notebooks.searchNoResults"), cx)
                    .named("nothing-found")
                    .into_any_element()
            }
            Loaded::Ready(page) => {
                let words = self.query.read(cx).value();
                let lines: Vec<_> = page
                    .passages
                    .iter()
                    .map(|passage| {
                        let (added, chosen) = (self.added.contains(&passage.id), passage.clone());
                        let name: String = one_line(&passage.text).chars().take(40).collect();
                        let add = Button::new(SharedString::from(format!("add {}", passage.id)))
                            .outline()
                            .small()
                            .label(cx.text(if added {
                                "knowledge.added"
                            } else {
                                "knowledge.notebooks.addAction"
                            }))
                            .disabled(added || self.busy)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.add(&chosen, window, cx);
                            }))
                            .named(format!("add {name}"));
                        row()
                            .items_start()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(source_line(passage, None, None, &words, cx)),
                            )
                            .child(add)
                    })
                    .collect();
                column().children(lines).into_any_element()
            }
        })
    }

    fn draw_search(&self, cx: &mut Context<Self>) -> AnyElement {
        let empty = self.query.read(cx).value().trim().is_empty();
        column()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .relative()
                            .child(Input::new(&self.query))
                            .named("source-query"),
                    )
                    .child(
                        Button::new("find-sources")
                            .primary()
                            .icon(symbol("search"))
                            .label(cx.text("knowledge.notebooks.searchAction"))
                            .disabled(empty)
                            .on_click(cx.listener(|this, _, _, cx| this.search(cx)))
                            .named("find-sources"),
                    ),
            )
            .children(self.draw_found(cx))
            .into_any_element()
    }
    fn draw_note(&self, cx: &mut Context<Self>) -> AnyElement {
        let empty = self.title.read(cx).value().trim().is_empty()
            || self.content.read(cx).value().trim().is_empty();
        column()
            .gap(px(12.))
            .child(field(
                cx.text("knowledge.notebooks.noteTitle"),
                div()
                    .relative()
                    .child(Input::new(&self.title))
                    .named("note-title"),
                cx,
            ))
            .child(
                div()
                    .relative()
                    .h(px(180.))
                    .child(Textarea::new(&self.content).h_full())
                    .named("note-content"),
            )
            .child(
                row().justify_end().child(
                    Button::new("add-note")
                        .primary()
                        .label(cx.text("knowledge.notebooks.addNote"))
                        .disabled(empty || self.busy)
                        .on_click(cx.listener(|this, _, window, cx| this.add_note(window, cx)))
                        .named("add-note"),
                ),
            )
            .into_any_element()
    }
}

impl Render for Adding {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = |name: &'static str, text: &str, pastes: bool, cx: &mut Context<Self>| {
            let on = self.pastes == pastes;
            Button::new(name)
                .small()
                .map(|tab| if on { tab.primary() } else { tab.outline() })
                .label(cx.text(text))
                .on_click(cx.listener(move |this, _, _, cx| {
                    (this.pastes, this.problem) = (pastes, None);
                    cx.notify();
                }))
                .named(name)
        };
        let tabs = row()
            .gap(px(6.))
            .child(tab(
                "from-workspace",
                "knowledge.notebooks.tabWorkspace",
                false,
                cx,
            ))
            .child(tab("from-note", "knowledge.notebooks.tabNote", true, cx));
        column()
            .gap(px(14.))
            .child(tabs)
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .child(if self.pastes {
                self.draw_note(cx)
            } else {
                self.draw_search(cx)
            })
    }
}

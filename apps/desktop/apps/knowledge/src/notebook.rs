//! One research notebook: its sources on the left, and beside them the questions they answered and the briefings that
//! were written from them. Only the sources that are ticked are used. The page's `Notebooks.tsx`.

use crate::{
    Knowledge,
    adding::Adding,
    cited::{self, one_line},
    model::{self, Grounded, Note, Notebook as Detail, Ready, Source},
};
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    menu::DropdownMenu,
    scroll::ScrollableElement,
    spinner::Spinner,
};
use ows_api::{
    Capability,
    knowledge::{NotebookAsk, NotebookBrief, NotebookSourceRemove},
};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, Words,
    fields::{panel, problem},
    open,
    parts::{
        banner, chip, column, failed, heading, icon_button, main_head, menu_item, quiet, row,
        symbol, toast_problem, waiting,
    },
    passage::FILE,
};
use serde_json::json;
use std::collections::HashSet;

/// The briefings that can be written, as the workspace names them and by their text here.
const BRIEFS: [(&str, &str); 4] = [
    ("study_guide", "knowledge.brief.studyGuide"),
    ("briefing", "knowledge.brief.briefing"),
    ("faq", "knowledge.brief.faq"),
    ("timeline", "knowledge.brief.timeline"),
];

/// What stands beside the sources.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Questions,
    Notes,
}
/// A question that was asked since the notebook was opened. The workspace does not keep them.
struct Turn {
    question: String,
    answer: Loaded<Grounded>,
}

pub struct Notebook {
    pub id: String,
    knowledge: Entity<Knowledge>,
    detail: Loaded<Detail>,
    /// The sources that are not used, by their ids.
    left_out: HashSet<String>,
    part: Part,
    question: Entity<InputState>,
    turns: Vec<Turn>,
    /// The briefing that is being written.
    writing: Option<&'static str>,
    problem: Option<SharedString>,
    ready: Ready,
    /// The source whose number was clicked, with the answer or the note it was clicked in.
    shown: Option<(String, usize)>,
    _entered: Subscription,
}

impl Notebook {
    pub fn new(
        id: String,
        knowledge: Entity<Knowledge>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("knowledge.notebooks.questionPlaceholder");
        let question = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let _entered = cx.subscribe_in(&question, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.ask(window, cx);
            }
            cx.notify();
        });
        let mut this = Self {
            id,
            knowledge,
            detail: Loaded::Waiting,
            left_out: HashSet::new(),
            part: Part::Questions,
            question,
            turns: vec![],
            writing: None,
            problem: None,
            ready: Ready::Unknown,
            shown: None,
            _entered,
        };
        this.read(cx);
        cx.work(
            |api| Ready::ask(&api, NotebookAsk::ID),
            |this, ready, cx| {
                this.ready = ready;
                cx.notify();
            },
        );
        this
    }

    pub fn is_there(&self) -> bool {
        self.detail.ready().is_some()
    }
    pub fn read(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        cx.work(
            move |api| model::notebook(&api, &id),
            |this, answer, cx| {
                this.detail.take(answer);
                cx.notify();
            },
        );
    }

    /// The sources an answer is drawn from.
    fn used(&self) -> Vec<String> {
        let sources = self.detail.ready().map_or(&[][..], |one| &one.sources);
        sources
            .iter()
            .filter(|source| source.is_readable() && !self.left_out.contains(&source.id))
            .map(|source| source.id.clone())
            .collect()
    }
    fn is_asking(&self) -> bool {
        let last = self.turns.last();
        last.is_some_and(|turn| matches!(turn.answer, Loaded::Waiting))
    }

    fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let question = self.question.read(cx).value().trim().to_owned();
        let used = self.used();
        if question.is_empty() || used.is_empty() || self.is_asking() || self.ready != Ready::Yes {
            return;
        }
        self.question
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.turns.push(Turn {
            question: question.clone(),
            answer: Loaded::Waiting,
        });
        self.shown = None;
        let (id, at) = (self.id.clone(), self.turns.len() - 1);
        cx.work(
            move |api| model::ask_notebook(&api, &id, &question, &used),
            move |this, answer, cx| {
                if let Some(turn) = this.turns.get_mut(at) {
                    turn.answer.take(answer);
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn write(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        let input = json!({ "notebookId": self.id, "kind": kind, "sourceIds": self.used() });
        (self.writing, self.problem, self.shown) = (Some(kind), None, None);
        cx.work(
            move |api| api.call_value(NotebookBrief::ID, &input),
            |this, answer, cx| {
                this.writing = None;
                if let Err(error) = answer {
                    this.problem = Some(cx.problem(&error));
                }
                this.read(cx);
                this.tell(cx);
                cx.notify();
            },
        );
        cx.notify();
    }

    fn remove(&mut self, source: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = json!({ "notebookId": self.id, "sourceId": source });
        cx.work_in(
            window,
            move |api| api.call_value(NotebookSourceRemove::ID, &input),
            |this, answer: Answer<_>, window, cx| {
                if let Err(error) = answer {
                    toast_problem(&error, window, cx);
                }
                this.read(cx);
                this.tell(cx);
            },
        );
    }
    /// The list on the left counts the sources and the notes.
    fn tell(&self, cx: &mut Context<Self>) {
        let knowledge = self.knowledge.clone();
        cx.defer(move |cx| knowledge.update(cx, |knowledge, cx| knowledge.read(cx)));
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (id, notebook) = (self.id.clone(), cx.entity());
        let view = cx.new(|cx| Adding::new(id, notebook, window, cx));
        panel(
            |cx| cx.text("knowledge.notebooks.addSource"),
            560.,
            view,
            window,
            cx,
        );
    }
    /// A source was added, which the dialog tells.
    pub fn added(&mut self, cx: &mut Context<Self>) {
        self.read(cx);
        self.tell(cx);
    }

    fn draw_head(&self, detail: &Detail, cx: &mut Context<Self>) -> AnyElement {
        let known = detail.clone();
        let (renamed, deleted) = (self.knowledge.clone(), self.knowledge.clone());
        let about = one_line(&detail.description);
        main_head(cx)
            .child(symbol("menu_book").size(px(20.)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(heading(detail.title.clone())),
            )
            .child(div().flex_1().min_w_0().truncate().child(quiet(about, cx)))
            .child(
                div()
                    .relative()
                    .child(
                        icon_button("notebook-more", "more_vert", cx.text("knowledge.more"))
                            .dropdown_menu(move |menu, _, cx| {
                                let (renamed, named) = (renamed.clone(), known.clone());
                                let (deleted, gone) = (deleted.clone(), known.clone());
                                menu.item(
                                    menu_item("rename", "edit", cx.text("knowledge.rename"))
                                        .on_click(move |_, window, cx| {
                                            let known = Some(named.clone());
                                            renamed.update(cx, |all, cx| {
                                                all.name(known, window, cx);
                                            });
                                        }),
                                )
                                .item(
                                    menu_item(
                                        "delete",
                                        "delete",
                                        cx.text("knowledge.notebooks.delete"),
                                    )
                                    .on_click(
                                        move |_, window, cx| {
                                            deleted.update(cx, |all, cx| {
                                                all.ask_to_delete(&gone, window, cx);
                                            });
                                        },
                                    ),
                                )
                            }),
                    )
                    .named("notebook-more"),
            )
            .into_any_element()
    }

    fn draw_source(&self, source: &Source, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let used = source.is_readable() && !self.left_out.contains(&source.id);
        let (ticked, removed) = (source.id.clone(), source.id.clone());
        let name = one_line(&source.title);
        let kind = if source.kind == "note" {
            "knowledge.notebooks.kindNote"
        } else {
            "knowledge.notebooks.kindResource"
        };
        let file = source
            .resource
            .as_ref()
            .filter(|resource| resource.kind == FILE && source.is_readable())
            .map(|resource| Route::of(["file", &resource.id]));
        let tick = Checkbox::new(SharedString::from(format!("use {}", source.id)))
            .checked(used)
            .disabled(!source.is_readable())
            .on_click(cx.listener(move |this, on, _, cx| {
                if *on {
                    this.left_out.remove(&ticked);
                } else {
                    this.left_out.insert(ticked.clone());
                }
                cx.notify();
            }));
        row()
            .items_start()
            .gap(px(8.))
            .py(px(6.))
            .child(div().relative().child(tick).named(format!("use {name}")))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.))
                    .child(div().line_clamp(2).child(name.clone()))
                    .child(
                        row()
                            .gap(px(6.))
                            .child(chip(
                                cx.text(kind),
                                paint.surface_container_high,
                                paint.on_surface,
                            ))
                            .children((!source.is_readable()).then(|| {
                                chip(
                                    cx.text("knowledge.notebooks.unavailable"),
                                    paint.error_container,
                                    paint.on_error_container,
                                )
                            })),
                    ),
            )
            .children(file.map(|route| {
                icon_button(
                    SharedString::from(format!("open {}", source.id)),
                    "open_in_new",
                    cx.text("knowledge.notebooks.openCitation"),
                )
                .xsmall()
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named(format!("open {name}"))
            }))
            .child(
                icon_button(
                    SharedString::from(format!("remove {}", source.id)),
                    "close",
                    cx.text("knowledge.notebooks.removeSource"),
                )
                .xsmall()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.remove(removed.clone(), window, cx);
                }))
                .named(format!("remove {name}")),
            )
            .into_any_element()
    }

    fn draw_sources(&self, detail: &Detail, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let sources: Vec<_> = detail
            .sources
            .iter()
            .map(|source| self.draw_source(source, cx))
            .collect();
        let none = sources
            .is_empty()
            .then(|| quiet(cx.text("knowledge.noSources"), cx).py(px(8.)));
        column()
            .w(px(320.))
            .flex_none()
            .h_full()
            .border_r_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .justify_between()
                    .p(px(16.))
                    .pb(px(8.))
                    .child(
                        heading(cx.text("knowledge.notebooks.sourcesHeading")).text_size(px(15.)),
                    )
                    .child(
                        Button::new("add-source")
                            .outline()
                            .small()
                            .icon(symbol("add"))
                            .label(cx.text("knowledge.notebooks.addSource"))
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))
                            .named("add-source"),
                    ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .px(px(16.))
                        .pb(px(16.))
                        .children(none)
                        .children(sources),
                ),
            )
            .into_any_element()
    }

    /// An answer or a note, whose numbers show the source they stand for.
    fn draw_text(
        &self,
        id: String,
        text: &str,
        citations: &[model::Citation],
        cx: &Context<Self>,
    ) -> AnyElement {
        let shown = self.shown.as_ref().filter(|(of, _)| *of == id);
        let (view, of) = (cx.entity().downgrade(), id.clone());
        cited::draw(
            &id,
            text,
            citations,
            shown.map(|(_, number)| *number),
            move |number, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.shown = Some((of.clone(), number));
                    cx.notify();
                });
            },
            cx,
        )
    }

    fn draw_turn(&self, at: usize, turn: &Turn, cx: &Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let answer = match &turn.answer {
            Loaded::Waiting => row()
                .gap(px(8.))
                .child(Spinner::new().small())
                .child(quiet(cx.text("knowledge.notebooks.asking"), cx))
                .into_any_element(),
            Loaded::Failed(error) => problem(cx.problem(error), cx).into_any_element(),
            Loaded::Ready(answer) => {
                let left_out = (answer.excluded_sources > 0).then(|| {
                    let count = answer.excluded_sources.into();
                    let count = [("count", count)];
                    quiet(
                        cx.text_with("knowledge.notebooks.excludedSources", &count),
                        cx,
                    )
                });
                let text = match &answer.answer {
                    Some(text) if answer.found => {
                        self.draw_text(format!("turn {at}"), text, &answer.citations, cx)
                    }
                    _ => quiet(cx.text("knowledge.notebooks.noAnswer"), cx)
                        .named("no-answer")
                        .into_any_element(),
                };
                column()
                    .gap(px(8.))
                    .children(left_out)
                    .child(text)
                    .into_any_element()
            }
        };
        column()
            .gap(px(10.))
            .pb(px(20.))
            .child(
                row().justify_end().child(
                    div()
                        .max_w(px(520.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(12.))
                        .bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                        .child(turn.question.clone()),
                ),
            )
            .child(answer)
            .into_any_element()
    }

    fn draw_questions(&self, cx: &mut Context<Self>) -> AnyElement {
        let turns: Vec<_> = self
            .turns
            .iter()
            .enumerate()
            .map(|(at, turn)| self.draw_turn(at, turn, cx))
            .collect();
        let none = turns
            .is_empty()
            .then(|| quiet(cx.text("knowledge.notebooks.qaEmpty"), cx));
        let can_ask = self.ready == Ready::Yes && !self.used().is_empty() && !self.is_asking();
        let written = !self.question.read(cx).value().trim().is_empty();
        column()
            .size_full()
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .p(px(16.))
                        .children(none)
                        .children(turns),
                ),
            )
            .child(
                row()
                    .flex_none()
                    .gap(px(8.))
                    .p(px(16.))
                    .child(
                        div()
                            .flex_1()
                            .relative()
                            .child(Input::new(&self.question).disabled(self.ready != Ready::Yes))
                            .named("question"),
                    )
                    .child(
                        Button::new("ask")
                            .primary()
                            .icon(symbol("send"))
                            .label(cx.text("knowledge.notebooks.ask"))
                            .disabled(!can_ask || !written)
                            .on_click(cx.listener(|this, _, window, cx| this.ask(window, cx)))
                            .named("ask"),
                    ),
            )
            .into_any_element()
    }

    fn draw_note(&self, note: &Note, cx: &Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let kind = BRIEFS
            .iter()
            .find(|(kind, _)| *kind == note.kind)
            .map_or_else(|| note.kind.clone().into(), |(_, text)| cx.text(text));
        column()
            .relative()
            .gap(px(8.))
            .p(px(14.))
            .mb(px(12.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .gap(px(8.))
                    .child(chip(kind, paint.surface_container_high, paint.on_surface))
                    .child(heading(note.title.clone()).text_size(px(15.))),
            )
            .child(self.draw_text(
                format!("note {}", note.id),
                &note.content,
                &note.citations,
                cx,
            ))
            .named(format!("note {}", note.kind))
            .into_any_element()
    }

    fn draw_notes(&self, detail: &Detail, cx: &mut Context<Self>) -> AnyElement {
        let can_write =
            self.ready == Ready::Yes && self.writing.is_none() && !self.used().is_empty();
        let offered: Vec<_> = BRIEFS
            .iter()
            .map(|(kind, text)| {
                Button::new(*kind)
                    .outline()
                    .small()
                    .label(cx.text(text))
                    .loading(self.writing == Some(kind))
                    .disabled(!can_write)
                    .on_click(cx.listener(move |this, _, _, cx| this.write(kind, cx)))
                    .named(format!("brief {kind}"))
            })
            .collect();
        let writing = self
            .writing
            .map(|_| quiet(cx.text("knowledge.notebooks.briefGenerating"), cx));
        let none = (detail.notes.is_empty() && self.writing.is_none())
            .then(|| quiet(cx.text("knowledge.notebooks.notesEmpty"), cx));
        let notes: Vec<_> = detail
            .notes
            .iter()
            .map(|note| self.draw_note(note, cx))
            .collect();
        column()
            .size_full()
            .child(
                row()
                    .flex_none()
                    .flex_wrap()
                    .gap(px(8.))
                    .p(px(16.))
                    .children(offered),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .px(px(16.))
                        .children(self.problem.clone().map(|text| problem(text, cx)))
                        .children(writing)
                        .children(none)
                        .children(notes),
                ),
            )
            .into_any_element()
    }

    fn draw_part(
        &self,
        part: Part,
        name: &'static str,
        text: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let on = self.part == part;
        Button::new(name)
            .small()
            .map(|tab| if on { tab.primary() } else { tab.ghost() })
            .label(cx.text(text))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.part = part;
                cx.notify();
            }))
            .named(name)
            .into_any_element()
    }
}

impl Render for Notebook {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let detail = match &self.detail {
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                return failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                    .into_any_element();
            }
            Loaded::Ready(detail) => detail,
        };
        let refused = match &self.ready {
            Ready::No(reason) => {
                let reason = reason.clone().unwrap_or_default();
                let text = cx.text_with(
                    "knowledge.notebooks.modelUnavailable",
                    &[("reason", reason.into())],
                );
                Some(banner("info", text, cx).named("no-model"))
            }
            _ => None,
        };
        let main = match self.part {
            Part::Questions => self.draw_questions(cx),
            Part::Notes => self.draw_notes(detail, cx),
        };
        column()
            .size_full()
            .child(self.draw_head(detail, cx))
            .children(refused)
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(self.draw_sources(detail, cx))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(
                                row()
                                    .flex_none()
                                    .gap(px(4.))
                                    .px(px(16.))
                                    .pt(px(12.))
                                    .child(self.draw_part(
                                        Part::Questions,
                                        "questions",
                                        "knowledge.notebooks.qaHeading",
                                        cx,
                                    ))
                                    .child(self.draw_part(
                                        Part::Notes,
                                        "notes",
                                        "knowledge.notebooks.briefHeading",
                                        cx,
                                    )),
                            )
                            .child(div().flex_1().min_h_0().child(main)),
                    ),
            )
            .into_any_element()
    }
}

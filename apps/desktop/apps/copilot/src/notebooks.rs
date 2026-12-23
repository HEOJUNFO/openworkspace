//! Notebooks: a few chosen sources, questions answered from them alone, and briefings written from them.

use crate::said::named_passage;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::Button,
    input::{Input, InputEvent, InputState},
};
use ows_api::{
    copilot::run_read::Passage,
    knowledge::{
        NotebookAsk, NotebookAskInput, NotebookAskOutput, NotebookBrief, NotebookBriefInput,
        NotebookCreate, NotebookCreateInput, NotebookDelete, NotebookDeleteInput, NotebookGet,
        NotebookGetInput, NotebookList, NotebookListInput, NotebookListOutput, NotebookSourceAdd,
        NotebookSourceAddInput, NotebookSourceRemove, NotebookSourceRemoveInput, NotebookUpdate,
        NotebookUpdateInput,
        notebook_get::{Citation, Note, Notebook, Source},
        search::Place,
    },
};
use ows_client::api::CallError;
use ows_ui::{
    Named, Off, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, front, line, lines, note, state},
    form::Form,
    markdown::markdown,
    open,
    parts::{Ask, Parts, card, column, confirm, empty, icon_button, quiet, row, toast},
    workspace::open_link,
};
use serde_json::json;
use std::collections::BTreeSet;

const BRIEFS: [&str; 4] = ["study_guide", "briefing", "faq", "timeline"];
/// The longest name of a source, as the page cuts it.
const TITLE_MOST: usize = 80;

fn notebook(id: &str) -> Route {
    Route::of(["copilot", "notebooks", id])
}

/// The list, or the notebook its address names.
pub struct Notebooks {
    question: Entity<InputState>,
    /// The sources that are not asked, of those there are.
    left_out: BTreeSet<String>,
    answer: Option<(String, NotebookAskOutput)>,
    _asked: Subscription,
}

pub enum Read {
    List(NotebookListOutput),
    One(Box<Notebook>),
}

impl Notebooks {
    pub fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let hint = cx.text("copilot.notebooks.questionPlaceholder");
        let question = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let asked = cx.subscribe_in(&question, window, |board, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                ask(board, window, cx);
            }
        });
        Self {
            question,
            left_out: BTreeSet::new(),
            answer: None,
            _asked: asked,
        }
    }

    fn asked(&self, book: &Notebook) -> Vec<String> {
        let readable = book
            .sources
            .iter()
            .filter(|one| one.readable != Some(false));
        let chosen = readable.filter(|one| !self.left_out.contains(&one.id));
        chosen.map(|one| one.id.clone()).collect()
    }
}

impl Sheet for Notebooks {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["knowledge.notebook."];

    fn read(&self, at: &Route, _: &App) -> Reading<Read> {
        let id = at.part(0).map(str::to_owned);
        reading(move |api| match id {
            Some(id) => {
                let book = api.call::<NotebookGet>(&NotebookGetInput { id })?;
                Ok(Read::One(Box::new(book)))
            }
            None => {
                let all = api.call::<NotebookList>(&NotebookListInput::default())?;
                Ok(Read::List(all))
            }
        })
    }
    fn title(&self, read: Option<&Read>, cx: &App) -> SharedString {
        match read {
            Some(Read::One(book)) => book.title.clone().into(),
            _ => cx.text("copilot.notebooks.heading"),
        }
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        // What was asked belongs to the notebook that was open.
        board.sheet.answer = None;
        board.sheet.left_out.clear();
        let question = board.sheet.question.clone();
        question.update(cx, |field, cx| field.set_value("", window, cx));
    }
    fn actions(board: &Board<Self>, read: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        match read {
            Read::List(_) => {
                let new = press_first("new-notebook", "copilot.notebooks.new", cx)
                    .disabled(board.busy)
                    .on_click(cx.listener(|board, _, window, cx| create(board, window, cx)));
                vec![new.into_any_element()]
            }
            Read::One(book) => book_actions(board, book, cx),
        }
    }

    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match read {
            Read::List(all) if all.notebooks.is_empty() => {
                let none = cx.text("copilot.notebooks.empty");
                Body::Parts(vec![empty("menu_book", none, None, cx).into_any_element()])
            }
            Read::List(all) => {
                let rows = all.notebooks.iter().map(|book| {
                    let counts = [
                        ("sources", book.source_count.into()),
                        ("notes", book.note_count.into()),
                    ];
                    let counts = cx.text_with("copilot.notebooks.counts", &counts);
                    let when = quiet(cx.clock().short(book.updated_at), cx).into_any_element();
                    let to = notebook(&book.id);
                    let under = [SharedString::from(&book.description), counts];
                    let under = under.into_iter().filter(|text| !text.is_empty());
                    let icon = Some(front("menu_book", cx));
                    let name = SharedString::from(format!("notebook {}", book.title));
                    div()
                        .id(name.clone())
                        .relative()
                        .w_full()
                        .cursor_pointer()
                        .child(line(icon, &book.title, under, vec![when], cx))
                        .on_click(move |_, window, cx| open(to.clone(), window, cx))
                        .named(name)
                        .into_any_element()
                });
                Body::Parts(vec![lines(rows.collect(), cx).into_any_element()])
            }
            Read::One(book) => {
                let mut parts = vec![];
                if !book.description.is_empty() {
                    parts.push(quiet(&book.description, cx).into_any_element());
                }
                parts.push(sources(board, book, cx));
                parts.push(questions(board, book, cx));
                parts.push(briefs(board, book, cx));
                Body::Parts(parts)
            }
        }
    }
}

fn create(board: &mut Board<Notebooks>, window: &mut Window, cx: &mut Context<Board<Notebooks>>) {
    let form = Form::new(window, cx, |form| {
        form.line("title", "copilot.notebooks.titlePlaceholder", "")
            .needed();
        form.line("about", "copilot.notebooks.descriptionPlaceholder", "");
    });
    let ask = Ask::new(
        cx.text("copilot.notebooks.new"),
        cx.text("copilot.notebooks.create"),
    );
    board.ask_then(
        ask,
        form,
        window,
        cx,
        |api, given| {
            api.call::<NotebookCreate>(&NotebookCreateInput {
                title: given.text("title"),
                description: given.some("about"),
            })
        },
        |_, book, window, cx| open(notebook(&book.id), window, cx),
    );
}

fn book_actions(
    board: &Board<Notebooks>,
    book: &Notebook,
    cx: &mut Context<Board<Notebooks>>,
) -> Parts {
    let back = press("all-notebooks", "copilot.notebooks.title", cx)
        .on_click(|_, window, cx| open(Route::of(["copilot", "notebooks"]), window, cx));
    let id = book.id.clone();
    let delete = press("delete-notebook", "copilot.notebooks.delete", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |_, _, window, cx| {
            let (id, view) = (id.clone(), cx.entity());
            confirm(
                cx.text("copilot.notebooks.delete"),
                cx.text("copilot.own.deleteNotebook.lead"),
                cx.text("copilot.bp29.common.delete"),
                true,
                move |window, cx| {
                    let input = NotebookDeleteInput { id: id.clone() };
                    view.update(cx, |board, cx| {
                        board.act_then(
                            window,
                            cx,
                            move |api| api.call::<NotebookDelete>(&input),
                            |_, _, window, cx| {
                                open(Route::of(["copilot", "notebooks"]), window, cx);
                            },
                        );
                    });
                },
                window,
                cx,
            );
        }));
    let before = (
        book.id.clone(),
        book.title.clone(),
        book.description.clone(),
    );
    let version = book.version;
    let edit = press("edit-notebook", "copilot.own.change", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let (id, title, about) = before.clone();
            let form = Form::new(window, cx, |form| {
                form.line("title", "copilot.notebooks.titlePlaceholder", &title)
                    .needed();
                form.line("about", "copilot.notebooks.descriptionPlaceholder", &about);
            });
            let ask = Ask::new(title, cx.text("copilot.notebooks.save"));
            board.ask(ask, form, "", window, cx, move |api, given| {
                api.call::<NotebookUpdate>(&NotebookUpdateInput {
                    id: id.clone(),
                    title: Some(given.text("title")),
                    description: Some(given.text("about")),
                    expected_version: Some(version),
                })
            });
        }));
    vec![
        back.into_any_element(),
        delete.into_any_element(),
        edit.into_any_element(),
    ]
}

fn sources(
    board: &Board<Notebooks>,
    book: &Notebook,
    cx: &mut Context<Board<Notebooks>>,
) -> AnyElement {
    let rows = book.sources.iter().enumerate();
    let rows = rows.map(|(at, source)| source_line(board, book, source, at, cx));
    let rows: Vec<_> = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("copilot.notebooks.sourcesEmpty"), cx));
    let id = book.id.clone();
    let find = press("find-source", "copilot.own.findSource", cx).on_click(cx.listener(
        move |board, _, window, cx| {
            let id = id.clone();
            board.beside("finder", window, cx, |window, cx| {
                Finder::new(id, window, cx)
            });
        },
    ));
    let id = book.id.clone();
    let paste = press("paste-note", "copilot.notebooks.tabNote", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let id = id.clone();
            let form = Form::new(window, cx, |form| {
                form.line("title", "copilot.notebooks.noteTitle", "")
                    .needed();
                form.lines("content", "copilot.notebooks.noteContent", "")
                    .needed();
            });
            let ask = Ask::new(
                cx.text("copilot.notebooks.tabNote"),
                cx.text("copilot.notebooks.addNote"),
            )
            .width(560.);
            board.ask(ask, form, "", window, cx, move |api, given| {
                api.call::<NotebookSourceAdd>(&NotebookSourceAddInput {
                    notebook_id: id.clone(),
                    kind: "note".into(),
                    title: Some(given.text("title")),
                    content: Some(given.text("content")),
                    ..Default::default()
                })
            });
        }));
    let actions = vec![paste.into_any_element(), find.into_any_element()];
    block(
        cx.text("copilot.notebooks.sourcesHeading"),
        None,
        actions,
        cx,
    )
    .child(lines(rows, cx))
    .children(none)
    .into_any_element()
}

fn source_line(
    board: &Board<Notebooks>,
    book: &Notebook,
    source: &Source,
    at: usize,
    cx: &mut Context<Board<Notebooks>>,
) -> AnyElement {
    let readable = source.readable != Some(false);
    let asked = readable && !board.sheet.left_out.contains(&source.id);
    let id = source.id.clone();
    let name = SharedString::from(format!("source {}", source.title));
    let tick = gpui_component::checkbox::Checkbox::new(("source", at))
        .checked(asked)
        .disabled(!readable)
        .accessibility_label(SharedString::from(&source.title))
        .on_click(cx.listener(move |board, on: &bool, _, cx| {
            if *on {
                board.sheet.left_out.remove(&id);
            } else {
                board.sheet.left_out.insert(id.clone());
            }
            cx.notify();
        }));
    let tick = div().relative().child(tick).named(name).into_any_element();
    let kind = if source.kind == "note" {
        "kindNote"
    } else {
        "kindResource"
    };
    let mut back = vec![];
    if !readable {
        let word = cx.text("copilot.notebooks.unavailable");
        back.push(state(word, Tone::Look, cx).into_any_element());
    }
    let input = NotebookSourceRemoveInput {
        notebook_id: book.id.clone(),
        source_id: source.id.clone(),
    };
    let remove = icon_button(
        ("remove-source", at),
        "close",
        cx.text("copilot.notebooks.removeSource"),
    )
    .disabled(board.busy)
    .on_click(cx.listener(move |board, _, window, cx| {
        let input = input.clone();
        board.act("", window, cx, move |api| {
            api.call::<NotebookSourceRemove>(&input)
        });
    }))
    .named(format!("remove source {at}"));
    back.push(remove.into_any_element());
    let kind = cx.text(&format!("copilot.notebooks.{kind}"));
    line(Some(tick), &source.title, [kind], back, cx).into_any_element()
}

fn ask(board: &mut Board<Notebooks>, window: &mut Window, cx: &mut Context<Board<Notebooks>>) {
    let Some(Read::One(book)) = board.read.ready() else {
        return;
    };
    let question = board.sheet.question.read(cx).value().trim().to_owned();
    let sources = board.sheet.asked(book);
    if board.busy || question.is_empty() || sources.is_empty() {
        return;
    }
    let input = NotebookAskInput {
        notebook_id: book.id.clone(),
        question: question.clone(),
        source_ids: Some(sources),
    };
    board.sheet.answer = None;
    board.act_then(
        window,
        cx,
        move |api| api.call::<NotebookAsk>(&input),
        move |board, answer, window, cx| {
            board.sheet.answer = Some((question, answer));
            let field = board.sheet.question.clone();
            field.update(cx, |field, cx| field.set_value("", window, cx));
        },
    );
}

fn questions(
    board: &Board<Notebooks>,
    book: &Notebook,
    cx: &mut Context<Board<Notebooks>>,
) -> AnyElement {
    let field = Input::new(&board.sheet.question).off(board.busy, cx);
    let button = press_first("ask-sources", "copilot.notebooks.ask", cx)
        .loading(board.busy)
        .disabled(board.busy || board.sheet.asked(book).is_empty())
        .on_click(cx.listener(|board, _, window, cx| ask(board, window, cx)));
    let answer = board.sheet.answer.as_ref().map(|(question, answer)| {
        let mut body = column().gap(px(10.)).child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(SharedString::from(question)),
        );
        body = match answer.answer.as_ref().filter(|_| answer.found) {
            Some(text) => body
                .child(markdown("notebook-answer", text.clone(), cx))
                .children(citations(&answer.citations, cx)),
            None => body.child(quiet(cx.text("copilot.notebooks.noAnswer"), cx)),
        };
        body = body.children((answer.excluded_sources > 0).then(|| {
            let count = [("count", answer.excluded_sources.into())];
            quiet(
                cx.text_with("copilot.notebooks.excludedSources", &count),
                cx,
            )
        }));
        card(cx)
            .relative()
            .p(px(14.))
            .child(body)
            .named("notebook-answer")
    });
    let lead = answer
        .is_none()
        .then(|| cx.text("copilot.notebooks.qaEmpty"));
    block(cx.text("copilot.notebooks.qaHeading"), lead, vec![], cx)
        .child(
            row()
                .gap(px(8.))
                .child(div().relative().flex_1().child(field).named("question"))
                .child(button),
        )
        .children(answer)
        .into_any_element()
}

/// The places an answer or a briefing rests on, by their numbers in the text.
fn citations(all: &[Citation], cx: &App) -> Option<AnyElement> {
    if all.is_empty() {
        return None;
    }
    let rows = all.iter().map(|one| {
        let excerpt = SharedString::from(&one.excerpt);
        let words = column()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .child(SharedString::from(&one.source_title)),
            )
            .child(quiet(excerpt, cx).line_clamp(2).text_ellipsis());
        let row = row()
            .id(SharedString::from(format!("citation {}", one.number)))
            .relative()
            .items_start()
            .gap(px(8.))
            .child(quiet(format!("[{}]", one.number), cx).flex_none())
            .child(words);
        let row = match one.href.clone() {
            Some(href) => row
                .cursor_pointer()
                .hover(|row| row.underline())
                .on_click(move |_, window, cx| open_link(&href, window, cx)),
            None => row,
        };
        row.named(format!("citation {}", one.number))
    });
    let rows: Vec<_> = rows.collect();
    let title = quiet(cx.text("copilot.notebooks.citations"), cx);
    Some(
        column()
            .gap(px(8.))
            .child(title)
            .children(rows)
            .into_any_element(),
    )
}

/// What was written from the sources, and what can be.
fn briefs(
    board: &Board<Notebooks>,
    book: &Notebook,
    cx: &mut Context<Board<Notebooks>>,
) -> AnyElement {
    let sources = board.sheet.asked(book);
    let buttons = BRIEFS.map(|kind| {
        let input = NotebookBriefInput {
            notebook_id: book.id.clone(),
            kind: kind.into(),
            source_ids: Some(sources.clone()),
            ..Default::default()
        };
        press(kind, &format!("copilot.notebooks.brief.{kind}"), cx)
            .disabled(board.busy || sources.is_empty())
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = input.clone();
                let work = move |api: &ows_client::Api| api.call::<NotebookBrief>(&input);
                board.act_then(window, cx, work, |_, made, window, cx| {
                    if made.excluded_sources > 0 {
                        let count = [("count", made.excluded_sources.into())];
                        let said = cx.text_with("copilot.notebooks.excludedSources", &count);
                        toast(said, window, cx);
                    }
                });
            }))
            .into_any_element()
    });
    let writing = board
        .busy
        .then(|| quiet(cx.text("copilot.own.writing"), cx));
    let notes = book.notes.iter().map(|one| written(one, cx));
    let notes: Vec<_> = notes.collect();
    let none = notes
        .is_empty()
        .then(|| quiet(cx.text("copilot.notebooks.notesEmpty"), cx));
    block(
        cx.text("copilot.notebooks.briefHeading"),
        None,
        buttons.into(),
        cx,
    )
    .children(writing)
    .children(notes)
    .children(none)
    .into_any_element()
}

fn written(one: &Note, cx: &App) -> AnyElement {
    let id = SharedString::from(format!("note-{}", one.id));
    let when = quiet(cx.clock().short(one.created_at), cx).flex_none();
    let title = SharedString::from(&one.title);
    card(cx)
        .relative()
        .w_full()
        .p(px(14.))
        .gap(px(10.))
        .child(
            row()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(title.clone()),
                )
                .child(when),
        )
        .child(markdown(id, one.content.clone(), cx))
        .children(citations(&one.citations, cx))
        .named(format!("written {title}"))
        .into_any_element()
}

/// Finds what the workspace holds, to add it to a notebook.
struct Finder {
    notebook: String,
    words: Entity<InputState>,
    found: Option<Vec<Passage>>,
    _entered: Subscription,
}

impl Finder {
    fn new(notebook: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let hint = cx.text("copilot.notebooks.searchPlaceholder");
        let words = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        words.update(cx, |words, cx| words.focus(window, cx));
        let entered = cx.subscribe_in(&words, window, |board, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                find(board, window, cx);
            }
        });
        Self {
            notebook,
            words,
            found: None,
            _entered: entered,
        }
    }
}

fn find(board: &mut Board<Finder>, window: &mut Window, cx: &mut Context<Board<Finder>>) {
    let query = board.sheet.words.read(cx).value().trim().to_owned();
    if query.is_empty() || board.busy {
        return;
    }
    let input = json!({ "query": query, "ranking": "keyword", "limit": 10 });
    board.act_then(
        window,
        cx,
        move |api| {
            let found = api.call_value("knowledge.search", &input)?;
            let passages = serde_json::from_value::<Vec<Passage>>(found["passages"].clone());
            passages.map_err(|error| CallError::Unreadable(error.to_string()))
        },
        |board, found, _, cx| {
            board.sheet.found = Some(found);
            cx.notify();
        },
    );
}

impl Sheet for Finder {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        ows_ui::board::nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("copilot.notebooks.addSource")
    }

    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let button = press_first("find", "copilot.notebooks.searchAction", cx)
            .loading(board.busy)
            .on_click(cx.listener(|board, _, window, cx| find(board, window, cx)));
        let field = Input::new(&board.sheet.words);
        let mut parts = vec![
            row()
                .gap(px(8.))
                .child(div().relative().flex_1().child(field).named("find-words"))
                .child(button)
                .into_any_element(),
        ];
        let found = board.sheet.found.as_ref();
        if found.is_some_and(Vec::is_empty) {
            let none = cx.text("copilot.notebooks.searchNoResults");
            parts.push(note("search_off", none, Tone::Plain, cx).into_any_element());
        }
        let rows = found
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(at, passage)| {
                let first = passage.text.lines().find(|line| !line.trim().is_empty());
                let title = first.unwrap_or(&passage.resource.r#type).trim();
                let input = NotebookSourceAddInput {
                    notebook_id: board.sheet.notebook.clone(),
                    kind: "resource".into(),
                    title: Some(title.chars().take(TITLE_MOST).collect()),
                    resource: Some(Place {
                        workspace: passage.resource.workspace.clone(),
                        r#type: passage.resource.r#type.clone(),
                        id: passage.resource.id.clone(),
                        source: None,
                    }),
                    passage_id: Some(passage.id.clone()),
                    content: None,
                };
                let label = cx.text("copilot.notebooks.addAction");
                let add = Button::new(("add-source", at))
                    .small()
                    .label(label)
                    .disabled(board.busy)
                    .on_click(cx.listener(move |board, _, window, cx| {
                        let input = input.clone();
                        board.act("copilot.own.sourceAdded", window, cx, move |api| {
                            api.call::<NotebookSourceAdd>(&input)
                        });
                    }));
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(named_passage(passage, None, cx)),
                    )
                    .child(
                        div()
                            .relative()
                            .child(add)
                            .named(format!("add source {at}")),
                    )
                    .into_any_element()
            });
        parts.extend(rows);
        Body::Parts(parts)
    }
}

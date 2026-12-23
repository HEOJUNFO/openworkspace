//! Specialist assistants: instructions with their own files and connectors, asked by themselves.

use crate::tools::cited;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    input::{Textarea, TextareaState},
};
use ows_api::{
    automation::{ConnectorList, ConnectorListInput},
    copilot::{
        GemCreate, GemCreateInput, GemDelete, GemDeleteInput, GemList, GemListInput, GemRun,
        GemRunInput, GemRunOutput, gem_list::Gem,
    },
    drive::{FileSearch, FileSearchInput},
};
use ows_ui::{
    Named, Off, Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{block, front, line, lines},
    form::{Choice, Form},
    markdown::markdown,
    parts::{Ask, Parts, card, confirm, empty, quiet, row, toast},
};

const NAME_MOST: usize = 120;
/// How many files are offered as sources, the last changed first: as many as one page of a search holds.
const FILES: i64 = 100;

#[derive(Default)]
pub struct Gems;

pub struct Kept {
    gems: Vec<Gem>,
    files: Vec<(String, String)>,
    connectors: Vec<(String, String)>,
}

impl Sheet for Gems {
    type Read = Kept;
    const FOLLOWS: &'static [&'static str] = &["copilot.gem."];

    fn read(&self, _: &Route, _: &App) -> Reading<Kept> {
        reading(|api| {
            let gems = api.call::<GemList>(&GemListInput::default())?.gems;
            // What a new one can be given. Without them it is made of its instructions alone.
            let files = api.call::<FileSearch>(&FileSearchInput {
                sort: Some("modifiedAt".into()),
                order: Some("desc".into()),
                limit: Some(FILES),
                ..Default::default()
            });
            let files = files.map(|found| found.files).unwrap_or_default();
            let files = files.into_iter().filter(|file| file.kind != "folder");
            let connectors = api.call::<ConnectorList>(&ConnectorListInput::default());
            let connectors = connectors.map(|all| all.connectors).unwrap_or_default();
            Ok(Kept {
                gems,
                files: files.map(|file| (file.id, file.name)).collect(),
                connectors: connectors
                    .into_iter()
                    .map(|one| (one.id, one.name))
                    .collect(),
            })
        })
    }
    fn title(&self, _: Option<&Kept>, cx: &App) -> SharedString {
        cx.text("copilot.bp29.gems.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.bp29.gems.subtitle"))
    }
    fn actions(board: &Board<Self>, _: &Kept, cx: &mut Context<Board<Self>>) -> Parts {
        let new = press_first("new-gem", "copilot.bp29.gems.new", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| create(board, window, cx)));
        vec![new.into_any_element()]
    }

    fn draw(_: &Board<Self>, read: &Kept, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        if read.gems.is_empty() {
            let none = cx.text("copilot.bp29.gems.empty");
            return Body::Parts(vec![empty("psychology", none, None, cx).into_any_element()]);
        }
        let rows = read.gems.iter().map(|gem| {
            let name = SharedString::from(format!("gem {}", gem.name));
            let shown = gem.clone();
            let under = Some(SharedString::from(&gem.description));
            let under = under.filter(|text| !text.is_empty());
            let icon = Some(front("psychology", cx));
            div()
                .id(name.clone())
                .relative()
                .w_full()
                .cursor_pointer()
                .child(line(icon, &gem.name, under, vec![], cx))
                .on_click(cx.listener(move |board, _, window, cx| {
                    let gem = shown.clone();
                    let name = gem.id.clone();
                    board.beside(name, window, cx, |window, cx| One::new(gem, window, cx));
                }))
                .named(name)
                .into_any_element()
        });
        let rows = lines(rows.collect(), cx);
        let list = block(cx.text("copilot.bp29.gems.list"), None, vec![], cx).child(rows);
        Body::Parts(vec![list.into_any_element()])
    }
}

fn create(board: &mut Board<Gems>, window: &mut Window, cx: &mut Context<Board<Gems>>) {
    let (files, connectors) = match board.read.ready() {
        Some(read) => (read.files.clone(), read.connectors.clone()),
        None => return,
    };
    let name = cx.text("copilot.bp29.gems.namePlaceholder");
    let about = cx.text("copilot.bp29.gems.descriptionPlaceholder");
    let instructions = cx.text("copilot.bp29.gems.instructionsPlaceholder");
    let form = Form::new(window, cx, |form| {
        form.line("name", "copilot.bp29.gems.name", "")
            .needed()
            .hint(name);
        form.line("about", "copilot.bp29.gems.description", "")
            .hint(about);
        form.lines("instructions", "copilot.bp29.gems.instructions", "")
            .needed()
            .hint(instructions);
        let scopes = ["personal", "organization"].map(|scope| {
            let name = form.app().text(&format!("copilot.bp29.scope.{scope}"));
            Choice::from((scope, name))
        });
        form.one(
            "scope",
            "copilot.bp29.gems.scope",
            "personal",
            scopes.into(),
        );
        let choices = |all: Vec<(String, String)>| all.into_iter().map(Choice::from).collect();
        if !files.is_empty() {
            form.ticks("files", "copilot.own.gemFiles", vec![], choices(files));
        }
        if !connectors.is_empty() {
            let all = choices(connectors);
            form.ticks("connectors", "copilot.bp29.gems.connectors", vec![], all);
        }
    });
    let ask = Ask::new(
        cx.text("copilot.bp29.gems.new"),
        cx.text("copilot.bp29.gems.create"),
    )
    .width(600.);
    board.ask(
        ask,
        form,
        "copilot.own.gemSaved",
        window,
        cx,
        |api, given| {
            let some = |all: Vec<String>| Some(all).filter(|all| !all.is_empty());
            api.call::<GemCreate>(&GemCreateInput {
                name: given.text("name").chars().take(NAME_MOST).collect(),
                description: given.some("about"),
                instructions: given.text("instructions"),
                scope: given.some("scope"),
                source_files: some(given.many("files")),
                connector_ids: some(given.many("connectors")),
                apps: None,
            })
        },
    );
}

/// One of them, with what it is asked.
struct One {
    gem: Gem,
    prompt: Entity<TextareaState>,
    answer: Option<GemRunOutput>,
}

impl One {
    fn new(gem: Gem, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let hint = cx.text("copilot.bp29.gems.promptPlaceholder");
        let prompt = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 8)
                .placeholder(hint)
        });
        Self {
            gem,
            prompt,
            answer: None,
        }
    }
}

impl Sheet for One {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        ows_ui::board::nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.gem.name.clone().into()
    }
    fn actions(board: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        let id = board.sheet.gem.id.clone();
        let delete = press("delete-gem", "copilot.bp29.common.delete", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let (id, view) = (id.clone(), cx.entity());
                let named = [("name", (&board.sheet.gem.name).into())];
                confirm(
                    cx.text_with("copilot.own.deleteGem", &named),
                    cx.text("copilot.own.deleteGem.lead"),
                    cx.text("copilot.bp29.common.delete"),
                    true,
                    move |window, cx| {
                        let input = GemDeleteInput { id: id.clone() };
                        view.update(cx, |board, cx| {
                            let work = move |api: &ows_client::Api| api.call::<GemDelete>(&input);
                            board.act_then(window, cx, work, |board, _, window, cx| {
                                toast(cx.text("copilot.own.gemDeleted"), window, cx);
                                board.close(window, cx);
                            });
                        });
                    },
                    window,
                    cx,
                );
            }));
        vec![delete.into_any_element()]
    }

    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let gem = &board.sheet.gem;
        let mut parts: Vec<AnyElement> = vec![];
        if !gem.description.is_empty() {
            parts.push(quiet(&gem.description, cx).into_any_element());
        }
        let run = press_first("run-gem", "copilot.bp29.gems.run", cx)
            .loading(board.busy)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| {
                let prompt = board.sheet.prompt.read(cx).value().trim().to_owned();
                if prompt.is_empty() {
                    return;
                }
                let input = GemRunInput {
                    id: board.sheet.gem.id.clone(),
                    prompt,
                };
                board.sheet.answer = None;
                let work = move |api: &ows_client::Api| api.call::<GemRun>(&input);
                board.act_then(window, cx, work, |board, answer, _, _| {
                    board.sheet.answer = Some(answer);
                });
            }));
        let field = Textarea::new(&board.sheet.prompt).off(board.busy, cx);
        parts.push(
            block(cx.text("copilot.bp29.gems.prompt"), None, vec![], cx)
                .child(div().relative().w_full().child(field).named("prompt"))
                .child(row().child(run))
                .into_any_element(),
        );
        if let Some(answer) = &board.sheet.answer {
            let notices = answer.notices.iter().flatten();
            let notices = notices.map(|notice| quiet(notice, cx));
            let title = cx.text("copilot.bp29.gems.answer");
            let sources = answer.citations.iter().map(|one| {
                let flagged = one.injection_flagged == Some(true);
                let source = one.connection_name.as_ref().unwrap_or(&one.source);
                (
                    one.title.clone(),
                    source.clone(),
                    one.excerpt.clone(),
                    flagged,
                )
            });
            let body = card(cx)
                .relative()
                .p(px(14.))
                .gap(px(10.))
                .child(markdown("gem-answer", answer.answer.clone(), cx))
                .children(notices)
                .children(cited(sources, cx))
                .named("gem-answer");
            parts.push(
                block(title, None, vec![], cx)
                    .child(body)
                    .into_any_element(),
            );
        }
        let text = markdown("gem-instructions", gem.instructions.clone(), cx);
        let title = cx.text("copilot.bp29.gems.instructions");
        parts.push(
            block(title, None, vec![], cx)
                .child(text)
                .into_any_element(),
        );
        Body::Parts(parts)
    }
}

//! What may be indexed: each source as a whole, and one folder, shared drive or space of it.

use super::{Page, Whole, places, shown};
use crate::common::*;
use gpui_component::switch::Switch;
use ows_api::{
    admin::{
        IndexingChange, IndexingChangeInput, IndexingGet, IndexingGetInput,
        IndexingGetOutput as State, indexing_get::Place as Target,
    },
    chat::{AdminConversationList, AdminConversationListInput},
    drive::{AdminFileSearch, AdminFileSearchInput},
};

const DRIVE_PAGE: usize = 50;
const CHAT_PAGE: usize = 200;

/// The switch of a source, or of one place in it.
fn switch<S: Sheet>(
    module: &str,
    place: Option<Target>,
    state: &State,
    name: SharedString,
    board: &Board<S>,
    cx: &Context<Board<S>>,
) -> AnyElement {
    let input = IndexingChangeInput {
        module: module.to_owned(),
        place,
        enabled: !state.enabled,
        expected_version: state.version,
        expected_workspace: here(cx).unwrap_or_default(),
    };
    let id = SharedString::from(format!("index {module}"));
    let turns_off = state.enabled;
    let switch = Switch::new(id.clone())
        .checked(state.enabled)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let input = input.clone();
            let work = move |api: &Api| api.call::<IndexingChange>(&input);
            if !turns_off {
                return board.act("ui.saved", window, cx, work);
            }
            let words = (
                with("admin.knowledge.offTitle", "what", name.to_string(), cx),
                cx.text("admin.knowledge.offLead"),
                cx.text("admin.knowledge.off"),
            );
            board.sure(words, true, "ui.saved", window, cx, work);
        }));
    div().child(switch).named(id).into_any_element()
}
fn inherited(state: &State, cx: &App) -> Option<SharedString> {
    let above = state.enabled && !state.effective;
    above.then(|| cx.text("admin.indexing.inherited"))
}

pub fn draw(board: &Page, read: &Whole, cx: &mut Context<Page>) -> Parts {
    let rows = read.sources.iter().map(|(source, state)| {
        let name = shown(source.display.as_ref(), &source.module, cx);
        let whole = with("admin.indexing.whole", "source", name.to_string(), cx);
        let mut back = vec![];
        let parts = [
            ("drive", "admin.knowledge.folders"),
            ("chat", "admin.knowledge.spaces"),
        ];
        let found = parts.into_iter().find(|(id, _)| *id == source.module);
        if let Some((id, label)) = found {
            back.push(also(id, label, cx, move |board, window, cx| {
                places(board, id, window, cx);
            }));
        }
        back.push(switch(&source.module, None, state, name, board, cx));
        line(None, whole, inherited(state, cx), back, cx).into_any_element()
    });
    let rows = rows.collect();
    vec![
        lead("admin.knowledge.indexingLead", cx),
        lines(rows, cx).into_any_element(),
    ]
}

#[derive(Clone)]
struct Found {
    id: String,
    name: String,
    path: String,
}
fn folders(api: &Api, words: Option<String>, after: Option<String>) -> Answer<Batch<Found>> {
    let files = api.call::<AdminFileSearch>(&AdminFileSearchInput {
        query: words,
        limit: Some(DRIVE_PAGE as i64),
        after,
        trashed: Some(false),
        ..Default::default()
    })?;
    let full = files.len() == DRIVE_PAGE;
    let next = files.last().map(|last| last.id.clone()).filter(|_| full);
    let folders = files.into_iter();
    let folders = folders.filter(|file| file.kind == "folder" || file.kind == "project");
    let rows = folders.map(|file| {
        let path = file.path.into_iter().filter_map(|part| part.name);
        Found {
            id: file.id,
            name: file.name,
            path: path.collect::<Vec<_>>().join(" / "),
        }
    });
    Ok(Batch {
        rows: rows.collect(),
        next,
    })
}
fn spaces(api: &Api, words: Option<String>, after: Option<String>) -> Answer<Batch<Found>> {
    let rooms = api.call::<AdminConversationList>(&AdminConversationListInput {
        limit: Some(CHAT_PAGE as i64),
        after,
        ..Default::default()
    })?;
    let full = rooms.len() == CHAT_PAGE;
    let next = rooms.last().map(|last| last.id.clone()).filter(|_| full);
    let wanted = words.unwrap_or_default().to_lowercase();
    let rooms = rooms
        .into_iter()
        .filter(|room| room.kind == "space" && room.name.to_lowercase().contains(&wanted));
    let rows = rooms.map(|room| Found {
        id: room.id,
        name: room.name,
        path: String::new(),
    });
    Ok(Batch {
        rows: rows.collect(),
        next,
    })
}

/// Beside the sources: the places of one, found by their names, and the switch of the one that is chosen.
pub struct Place {
    source: &'static str,
    list: Entity<Records<Found>>,
    chosen: Option<Found>,
}
impl Place {
    pub fn new(source: &'static str, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let choose = on(cx, |board: &mut Board<Self>, found: Found, _, cx| {
            let id = found.id.clone();
            board
                .sheet
                .list
                .update(cx, |list, cx| list.mark(Some(id), cx));
            board.sheet.chosen = Some(found);
            board.again(cx);
        });
        let (hint, none, icon) = match source {
            "chat" => ("admin.indexing.space", "admin.indexing.noSpaces", "forum"),
            _ => ("admin.indexing.folder", "admin.indexing.noPlaces", "folder"),
        };
        let list = cx.new(|cx| {
            Records::<Found>::new(
                |found| found.id.clone(),
                move |api, query| {
                    let find = if source == "chat" { spaces } else { folders };
                    find(api, query.words(), query.after.clone())
                },
                window,
                cx,
            )
            .column(hint, |found, _| found.name.clone().into())
            .drawn(|found, cx| two(found.name.clone(), found.path.clone(), cx))
            .asked(hint, window, cx)
            .opens(move |found, window, cx| choose(found.clone(), window, cx))
            .says(icon, none, None)
        });
        Self {
            source,
            list,
            chosen: None,
        }
    }
    fn target(&self, cx: &App) -> Option<Target> {
        let chosen = self.chosen.as_ref()?;
        let kind = match self.source {
            "chat" => "chat.conversation",
            _ => "drive.file",
        };
        Some(Target {
            workspace: here(cx)?,
            r#type: kind.into(),
            id: chosen.id.clone(),
            ..Default::default()
        })
    }
}
impl Sheet for Place {
    type Read = Option<State>;
    const FOLLOWS: &'static [&'static str] = &[admin!("indexing")];

    fn read(&self, _: &Route, cx: &App) -> Reading<Self::Read> {
        let (module, place) = (self.source.to_owned(), self.target(cx));
        reading(move |api| {
            let Some(place) = place else {
                return Ok(None);
            };
            let place = Some(place);
            Ok(Some(api.call::<IndexingGet>(&IndexingGetInput {
                module,
                place,
            })?))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.indexing.title")
    }
    fn draw(
        board: &Board<Self>,
        state: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let sheet = &board.sheet;
        let chosen = sheet
            .chosen
            .as_ref()
            .zip(state.as_ref())
            .map(|(chosen, state)| {
                let label = with("admin.indexing.place", "name", chosen.name.clone(), cx);
                let (target, name) = (sheet.target(cx), chosen.name.clone().into());
                let back = vec![switch(sheet.source, target, state, name, board, cx)];
                let place = line(None, label, inherited(state, cx), back, cx);
                div().px(px(12.)).pt(px(8.)).child(place).into_any_element()
            });
        filling(chosen.into_iter().collect(), sheet.list.clone())
    }
}

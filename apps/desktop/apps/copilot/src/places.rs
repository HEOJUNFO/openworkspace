//! What the agent keeps for a space of Chat or a series of meetings: shared notes, for all who are there.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, px,
};
use gpui_component::Disableable;
use ows_api::copilot::{
    PlaceMemoryAdd, PlaceMemoryAddInput, PlaceMemoryClear, PlaceMemoryClearInput,
    PlaceMemoryForget, PlaceMemoryForgetInput, PlaceMemoryList, PlaceMemoryListInput,
    PlaceMemoryUpdate, PlaceMemoryUpdateInput, place_memory_list::Entry,
};
use ows_client::Api;
use ows_ui::{
    Named, Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, line, lines, state},
    form::{Choice, Form},
    parts::{Ask, icon_button, quiet, row},
    pick::choice_button,
};
use serde_json::{Value, json};

const SPACE: &str = "space";
const SERIES: &str = "meeting_series";

/// What a note can be, in a space and in a series of meetings.
fn categories(kind: &str, cx: &App) -> Vec<Choice> {
    let names: &[&str] = match kind {
        SPACE => &["rule", "open_item", "decision", "faq", "contact", "note"],
        _ => &["decision", "action_item", "parked", "preference", "note"],
    };
    let choice = |name: &&str| {
        let label = cx.text(&format!("copilot.placeMemory.category.{name}"));
        Choice::from((name.to_string(), label))
    };
    names.iter().map(choice).collect()
}

#[derive(Default)]
pub struct Places {
    /// The place that is shown. The first there is where none was chosen.
    place: Option<String>,
}

pub struct Shown {
    places: Vec<(String, SharedString)>,
    place: String,
    entries: Vec<Entry>,
    can_manage: bool,
}

/// The person's spaces or their meetings, by their ids.
fn places(api: &Api, kind: &str) -> ows_ui::Answer<Vec<(String, SharedString)>> {
    let (id, input) = match kind {
        SPACE => ("chat.conversation.list", json!({ "kind": "space" })),
        _ => ("meet.meeting.list", json!({})),
    };
    let found = api.call_value(id, &input)?;
    let found = if kind == SPACE {
        &found
    } else {
        &found["meetings"]
    };
    let named = |one: &Value| {
        let name = one["name"].as_str().or(one["title"].as_str());
        let name = name
            .filter(|name| !name.is_empty())
            .or(one["code"].as_str());
        Some((one["id"].as_str()?.to_owned(), name?.to_owned().into()))
    };
    Ok(found
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(named)
        .collect())
}

fn kind(at: &Route) -> &'static str {
    match at.get("tab") {
        Some(SERIES) => SERIES,
        _ => SPACE,
    }
}

impl Sheet for Places {
    type Read = Shown;
    const FOLLOWS: &'static [&'static str] = &["copilot.place."];

    fn read(&self, at: &Route, _: &App) -> Reading<Shown> {
        let (kind, wanted) = (kind(at), self.place.clone());
        reading(move |api| {
            let places = places(api, kind)?;
            let there = |id: &String| places.iter().any(|(place, _)| place == id);
            let place = wanted.filter(there);
            let place = place.or_else(|| Some(places.first()?.0.clone()));
            let Some(place) = place else {
                return Ok(Shown {
                    places,
                    place: String::new(),
                    entries: vec![],
                    can_manage: false,
                });
            };
            let kept = api.call::<PlaceMemoryList>(&PlaceMemoryListInput {
                place_kind: kind.into(),
                place_id: place.clone(),
                ..Default::default()
            })?;
            Ok(Shown {
                places,
                place,
                entries: kept.entries,
                can_manage: kept.can_manage,
            })
        })
    }
    fn title(&self, _: Option<&Shown>, cx: &App) -> SharedString {
        cx.text("copilot.placeMemory.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.placeMemory.intro"))
    }
    fn tabs(&self, _: &Shown) -> Vec<(&'static str, &'static str)> {
        vec![
            (SPACE, "copilot.placeMemory.tab.space"),
            (SERIES, "copilot.placeMemory.tab.meeting_series"),
        ]
    }

    fn draw(
        board: &Board<Self>,
        read: &Shown,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let kind = kind(&board.at);
        if read.places.is_empty() {
            let none = cx.text(&format!("copilot.placeMemory.noPlaces.{kind}"));
            return Body::Parts(vec![quiet(none, cx).into_any_element()]);
        }
        let view = cx.entity();
        let choose = choice_button(
            "place",
            &read.place,
            read.places.clone(),
            move |id, _, cx| {
                view.update(cx, |board, cx| {
                    board.sheet.place = Some(id);
                    board.again(cx);
                });
            },
        );
        let mut actions = vec![choose.into_any_element()];
        let place = read.place.clone();
        if read.can_manage && !read.entries.is_empty() {
            let gone = place.clone();
            let clear = press("clear-place", "copilot.placeMemory.clear", cx)
                .disabled(board.busy)
                .on_click(cx.listener(move |board, _, window, cx| {
                    let ask = (
                        cx.text("copilot.placeMemory.clear"),
                        cx.text("copilot.own.clearPlace.lead"),
                        cx.text("copilot.placeMemory.clear"),
                    );
                    let input = PlaceMemoryClearInput {
                        place_kind: kind.into(),
                        place_id: gone.clone(),
                        category: None,
                    };
                    board.sure(
                        ask,
                        true,
                        "copilot.own.notesCleared",
                        window,
                        cx,
                        move |api| api.call::<PlaceMemoryClear>(&input),
                    );
                }));
            actions.push(clear.into_any_element());
        }
        let add = press_first("add-place-note", "copilot.placeMemory.add", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                write(board, kind, place.clone(), None, window, cx);
            }));
        actions.push(add.into_any_element());
        let rows = read.entries.iter().enumerate();
        let rows = rows.map(|(at, entry)| entry_line(board, entry, at, read.can_manage, cx));
        let rows: Vec<_> = rows.collect();
        let none = rows
            .is_empty()
            .then(|| quiet(cx.text("copilot.placeMemory.empty"), cx));
        let title = cx.text(&format!("copilot.placeMemory.tab.{kind}"));
        let block = block(title, None, actions, cx)
            .child(lines(rows, cx))
            .children(none);
        Body::Parts(vec![block.into_any_element()])
    }
}

fn entry_line(
    board: &Board<Places>,
    entry: &Entry,
    at: usize,
    can_manage: bool,
    cx: &mut Context<Board<Places>>,
) -> AnyElement {
    let category = cx.text(&format!("copilot.placeMemory.category.{}", entry.category));
    let mut back = vec![state(category, Tone::Plain, cx).into_any_element()];
    if can_manage {
        let again = entry.clone();
        let edit = icon_button(
            ("edit-entry", at),
            "edit",
            cx.text("copilot.placeMemory.edit"),
        )
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let (kind, place) = (kind(&board.at), again.place_id.clone());
            write(board, kind, place, Some(again.clone()), window, cx);
        }))
        .named(format!("edit entry {at}"));
        let input = PlaceMemoryForgetInput {
            place_kind: entry.place_kind.clone(),
            place_id: entry.place_id.clone(),
            id: entry.id.clone(),
        };
        let label = cx.text("copilot.placeMemory.forget");
        let forget = icon_button(("forget-entry", at), "delete", label)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = input.clone();
                board.act("copilot.own.noteRemoved", window, cx, move |api| {
                    api.call::<PlaceMemoryForget>(&input)
                });
            }))
            .named(format!("forget entry {at}"));
        back.push(
            row()
                .gap(px(2.))
                .child(edit)
                .child(forget)
                .into_any_element(),
        );
    }
    line(None, &entry.text, [], back, cx).into_any_element()
}

/// Asks for a note of a place, a new one or one there is.
fn write(
    board: &mut Board<Places>,
    kind: &'static str,
    place: String,
    entry: Option<Entry>,
    window: &mut Window,
    cx: &mut Context<Board<Places>>,
) {
    let text = entry.as_ref().map(|entry| entry.text.clone());
    let category = entry
        .as_ref()
        .map_or("note", |entry| &entry.category)
        .to_owned();
    let form = Form::new(window, cx, |form| {
        let hint = form
            .app()
            .text(&format!("copilot.placeMemory.placeholder.{kind}"));
        let categories = categories(kind, form.app());
        form.lines("text", "copilot.own.note", &text.unwrap_or_default())
            .needed()
            .hint(hint);
        form.one(
            "category",
            "copilot.placeMemory.categoryLabel",
            &category,
            categories,
        );
    });
    let title = if entry.is_some() { "editText" } else { "add" };
    let ask = Ask::new(
        cx.text(&format!("copilot.placeMemory.{title}")),
        cx.text("copilot.placeMemory.save"),
    );
    board.ask(
        ask,
        form,
        "copilot.own.noteSaved",
        window,
        cx,
        move |api, given| {
            let (text, category) = (given.text("text"), given.some("category"));
            match &entry {
                Some(entry) => api.call::<PlaceMemoryUpdate>(&PlaceMemoryUpdateInput {
                    place_kind: kind.into(),
                    place_id: place.clone(),
                    id: entry.id.clone(),
                    expected_version: Some(entry.version),
                    text: Some(text),
                    category,
                    ..Default::default()
                }),
                None => api.call::<PlaceMemoryAdd>(&PlaceMemoryAddInput {
                    place_kind: kind.into(),
                    place_id: place.clone(),
                    text,
                    category,
                    ..Default::default()
                }),
            }
        },
    );
}

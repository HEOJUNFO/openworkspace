//! What the agent keeps about the person's work: its notes, the sources that suggest them to colleagues, and the
//! references they saved. What it keeps for a space or a series of meetings is in `places.rs`.

use crate::{
    places::Places,
    rules::{Groups, MEMORY, groups, name, rule, rules},
};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Window, prelude::*,
};
use gpui_component::Disableable;
use ows_api::{
    copilot::{
        MemoryList, MemoryListInput, MemoryRemove, MemoryRemoveInput, MemorySave, MemorySaveInput,
        PendingchangeReference, PendingchangeReferenceInput, PendingchangeReferences,
        PendingchangeReferencesInput, PendingchangeReferencesOutput, memory_list::Memory,
        policy_get::Policy,
    },
    knowledge::{
        ExpertiseCorrect, ExpertiseCorrectInput, ExpertiseMine, ExpertiseMineInput,
        ExpertiseMineOutput,
    },
};
use ows_ui::{
    Named, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, front, line, lines, note},
    form::Form,
    parts::{Ask, icon_button, quiet},
    workspace::open_link,
};
use serde_json::json;

pub struct Kept {
    rule: Option<Policy>,
    groups: Groups,
    notes: Vec<Memory>,
    expertise: Option<ExpertiseMineOutput>,
    references: Option<PendingchangeReferencesOutput>,
}

pub struct Memories;

impl Sheet for Memories {
    type Read = Kept;
    const FOLLOWS: &'static [&'static str] = &["copilot.memory.", "copilot.policy."];

    fn read(&self, _: &Route, _: &App) -> Reading<Kept> {
        reading(|api| {
            let rules = rules(api)?;
            let mut expertise = api
                .call::<ExpertiseMine>(&ExpertiseMineInput::default())
                .ok();
            // The page after page is read here, since what one corrects is found by looking through all of it.
            while let Some(read) = &mut expertise {
                let Some(cursor) = read.next_cursor.take() else {
                    break;
                };
                let input = ExpertiseMineInput {
                    cursor: Some(cursor),
                };
                let more = api.call::<ExpertiseMine>(&input)?;
                read.entries.extend(more.entries);
                read.next_cursor = more.next_cursor;
            }
            let input = PendingchangeReferencesInput::default();
            Ok(Kept {
                rule: rules.into_iter().find(|rule| name(rule) == MEMORY),
                groups: groups(api),
                notes: api.call::<MemoryList>(&MemoryListInput::default())?,
                expertise,
                references: api.call::<PendingchangeReferences>(&input).ok(),
            })
        })
    }
    fn title(&self, _: Option<&Kept>, cx: &App) -> SharedString {
        cx.text("copilot.memory.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.memory.intro"))
    }

    fn draw(
        board: &Board<Self>,
        read: &Kept,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let off = |rule: &Policy| rule.value == json!(false) || rule.value == json!("false");
        let off = read.rule.as_ref().is_some_and(off);
        let mut parts: Vec<AnyElement> = vec![];
        parts.extend(read.rule.as_ref().map(|one| rule(one, &read.groups, cx)));
        if off {
            let text = cx.text("copilot.memory.off");
            parts.push(note("info", text, Tone::Look, cx).into_any_element());
        }
        parts.push(notes(board, &read.notes, off, cx));
        let places = press("place-memory", "copilot.own.openPlaces", cx).on_click(cx.listener(
            |board, _, window, cx| {
                board.beside("places", window, cx, |_, _| Places::default());
            },
        ));
        parts.push(
            block(
                cx.text("copilot.placeMemory.title"),
                Some(cx.text("copilot.placeMemory.intro")),
                vec![places.into_any_element()],
                cx,
            )
            .into_any_element(),
        );
        let expertise = read.expertise.as_ref().filter(|read| read.enabled);
        parts.extend(expertise.map(|read| contributions(board, read, cx)));
        parts.extend(references(board, read.references.as_ref(), cx));
        Body::Parts(parts)
    }
}

/// Asks for a note, a new one or the words of one there is.
fn write(
    board: &mut Board<Memories>,
    kept: Option<Memory>,
    window: &mut Window,
    cx: &mut Context<Board<Memories>>,
) {
    let (id, text) = kept.map_or((None, String::new()), |kept| (Some(kept.id), kept.text));
    let form = Form::new(window, cx, |form| {
        let hint = form.app().text("copilot.memory.placeholder");
        form.lines("text", "copilot.own.note", &text)
            .needed()
            .hint(hint);
    });
    let title = if id.is_some() {
        "copilot.own.editNote"
    } else {
        "copilot.memory.add"
    };
    let ask = Ask::new(cx.text(title), cx.text("copilot.profile.save"));
    board.ask(
        ask,
        form,
        "copilot.own.noteSaved",
        window,
        cx,
        move |api, given| {
            api.call::<MemorySave>(&MemorySaveInput {
                id: id.clone(),
                text: given.text("text"),
            })
        },
    );
}

fn notes(
    board: &Board<Memories>,
    notes: &[Memory],
    off: bool,
    cx: &mut Context<Board<Memories>>,
) -> AnyElement {
    let rows = notes.iter().enumerate().map(|(at, kept)| {
        let label = cx.text_with("copilot.own.removeNote", &[("note", (&kept.text).into())]);
        let id = kept.id.clone();
        let remove = icon_button(("remove-note", at), "delete", label)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = MemoryRemoveInput {
                    id: Some(id.clone()),
                };
                board.act("copilot.own.noteRemoved", window, cx, move |api| {
                    api.call::<MemoryRemove>(&input)
                });
            }))
            .named(format!("remove note {at}"));
        let again = kept.clone();
        let edit = icon_button(("edit-note", at), "edit", cx.text("copilot.own.editNote"))
            .disabled(board.busy || off)
            .on_click(cx.listener(move |board, _, window, cx| {
                write(board, Some(again.clone()), window, cx);
            }))
            .named(format!("edit note {at}"));
        let when = cx.clock().short(kept.updated_at as i64);
        let back = vec![edit.into_any_element(), remove.into_any_element()];
        line(None, &kept.text, [when.into()], back, cx).into_any_element()
    });
    let rows: Vec<_> = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("copilot.memory.empty"), cx));
    let mut actions = vec![];
    if !notes.is_empty() {
        let clear = press("clear-memory", "copilot.memory.clear", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| {
                let ask = (
                    cx.text("copilot.own.clearNotes"),
                    cx.text("copilot.own.clearNotes.lead"),
                    cx.text("copilot.memory.clear"),
                );
                board.sure(ask, true, "copilot.own.notesCleared", window, cx, |api| {
                    api.call::<MemoryRemove>(&MemoryRemoveInput::default())
                });
            }));
        actions.push(clear.into_any_element());
    }
    let add = press_first("add-note", "copilot.memory.add", cx)
        .disabled(board.busy || off)
        .on_click(cx.listener(|board, _, window, cx| write(board, None, window, cx)));
    actions.push(add.into_any_element());
    block(cx.text("copilot.own.notes"), None, actions, cx)
        .child(lines(rows, cx))
        .children(none)
        .into_any_element()
}

/// The sources that let colleagues find the person, each to be left out.
fn contributions(
    board: &Board<Memories>,
    read: &ExpertiseMineOutput,
    cx: &mut Context<Board<Memories>>,
) -> AnyElement {
    let rows = read.entries.iter().enumerate().map(|(at, entry)| {
        let hidden = entry.hidden == Some(true);
        let label = if hidden { "include" } else { "exclude" };
        let relation = entry.relation.clone();
        let change = press("contribution", &format!("copilot.knowledge.{label}"), cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = ExpertiseCorrectInput {
                    relation: relation.clone(),
                    hidden: !hidden,
                };
                board.act("", window, cx, move |api| {
                    api.call::<ExpertiseCorrect>(&input)
                });
            }));
        let change = gpui::div().id(("contribution", at)).child(change);
        let icon = front("school", cx);
        let under = [SharedString::from(&entry.role)];
        line(
            Some(icon),
            &entry.subject,
            under,
            vec![change.into_any_element()],
            cx,
        )
        .into_any_element()
    });
    let rows: Vec<_> = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("copilot.knowledge.noContributions"), cx));
    block(
        cx.text("copilot.knowledge.contributions"),
        Some(cx.text("copilot.knowledge.explanation")),
        vec![],
        cx,
    )
    .child(lines(rows, cx))
    .children(none)
    .into_any_element()
}

/// The sources the person linked to documents for their own reviews.
fn references(
    board: &Board<Memories>,
    read: Option<&PendingchangeReferencesOutput>,
    cx: &mut Context<Board<Memories>>,
) -> Option<AnyElement> {
    let saved = read?
        .choices
        .iter()
        .filter_map(|choice| Some((choice.saved_id.clone()?, choice)));
    let rows = saved.enumerate().map(|(at, (id, choice))| {
        let remove = press("remove-reference", "copilot.reference.remove", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = PendingchangeReferenceInput {
                    remove: Some(id.clone()),
                    ..Default::default()
                };
                board.act("copilot.reference.removed", window, cx, move |api| {
                    api.call::<PendingchangeReference>(&input)
                });
            }));
        let href = choice.href.clone();
        let source = press("open-reference", "copilot.reference.excerpt", cx)
            .on_click(move |_, window, cx| open_link(&href, window, cx));
        let back = gpui::div()
            .id(("reference", at))
            .flex()
            .gap_2()
            .child(source)
            .child(remove);
        let under = [SharedString::from(&choice.document)];
        line(
            None,
            &choice.title,
            under,
            vec![back.into_any_element()],
            cx,
        )
        .into_any_element()
    });
    let rows: Vec<_> = rows.collect();
    if rows.is_empty() {
        return None;
    }
    let title = cx.text("copilot.reference.title");
    let only = cx.text("copilot.reference.private");
    let block = block(title, Some(only), vec![], cx).child(lines(rows, cx));
    Some(block.into_any_element())
}

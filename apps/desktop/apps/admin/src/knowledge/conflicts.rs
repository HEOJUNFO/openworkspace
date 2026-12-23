//! Facts on which two sources disagree: until one is accepted, answers name both.

use super::Page;
use crate::common::*;
use ows_api::knowledge::{
    ConflictList, ConflictListInput, ConflictResolve, ConflictResolveInput,
    conflict_list::{Conflict, Fact},
};

pub type Conflicts = Entity<Records<Conflict>>;

fn day_or_open(at: Option<i64>, cx: &App) -> SharedString {
    match at {
        Some(at) => day(Some(at as f64), cx),
        None => cx.text("admin.conflicts.openEnded"),
    }
}
fn overlap(one: &Conflict, cx: &App) -> SharedString {
    let from = day_or_open(Some(one.overlap_start), cx);
    let to = day_or_open(one.overlap_end, cx);
    format!("{from} \u{2192} {to}").into()
}
fn value(fact: &Fact) -> String {
    let said = fact.value.clone().filter(|value| !value.is_empty());
    said.or_else(|| fact.value_json.as_ref().map(Value::to_string))
        .or_else(|| fact.object_id.clone())
        .unwrap_or_else(|| "\u{2014}".into())
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Conflicts {
    let opened = on(cx, |board: &mut Page, conflict: Conflict, window, cx| {
        let id = conflict.id.clone();
        let list = &board.sheet.conflicts;
        list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
        board.beside::<One>(id, window, cx, |_, _| One { conflict });
    });
    let states = choices("admin.conflicts.status.", ["resolved", "all"], cx);
    let states = all_and("admin.conflicts.status.open", states, cx);
    cx.new(|cx| {
        Records::<Conflict>::new(
            |conflict| conflict.id.clone(),
            |api, query| {
                let found = api.call::<ConflictList>(&ConflictListInput {
                    status: Some(query.get("state").unwrap_or_else(|| "open".into())),
                    limit: Some(100),
                    ..Default::default()
                })?;
                Ok(found.conflicts.into())
            },
            window,
            cx,
        )
        .column("admin.knowledge.fact", |one, _| {
            one.predicate.clone().into()
        })
        .drawn(|one, cx| {
            let title = format!("{} \u{b7} {}", one.entity_type, one.predicate);
            two(title, one.fact_key.clone(), cx)
        })
        .column("admin.knowledge.values", |one, _| {
            let values = one.facts.iter().map(value);
            values.collect::<Vec<_>>().join(" / ").into()
        })
        .column("admin.conflicts.overlap", overlap)
        .wide(220.)
        .column("admin.conflicts.filter", |one, cx| {
            cx.text(&format!("admin.conflicts.status.{}", one.status))
        })
        .drawn(|one, cx| {
            let tone = if one.status == "open" {
                Tone::Look
            } else {
                Tone::Good
            };
            let words = cx.text(&format!("admin.conflicts.status.{}", one.status));
            chip_in(words, tone, cx)
        })
        .wide(130.)
        .searched("ui.search", window, cx)
        .filtered("state", states)
        .opens(move |one, window, cx| opened(one.clone(), window, cx))
        .says("fact_check", "admin.conflicts.empty", None)
    })
}

struct One {
    conflict: Conflict,
}
impl Sheet for One {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.conflict.predicate.clone().into()
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let one = &board.sheet.conflict;
        let mut known = vec![(cx.text("admin.conflicts.overlap"), overlap(one, cx))];
        if let Some(owner) = &one.assigned_to_owner_id {
            known.push((cx.text("admin.conflicts.owner"), Known::person(owner, cx)));
        }
        if let Some(at) = one.resolved_at {
            let mut said = when(Some(at as f64), cx).to_string();
            if let Some(by) = &one.resolved_by {
                said = format!("{said} \u{b7} {}", Known::person(by, cx));
            }
            known.push((cx.text("admin.conflicts.resolvedAt"), said.into()));
        }
        if let Some(said) = &one.resolution_note {
            known.push((cx.text("admin.conflicts.note"), said.clone().into()));
        }
        let mut parts = vec![facts(known, cx).into_any_element()];
        parts.extend(one.facts.iter().map(|fact| draw_fact(board, fact, cx)));
        Body::Parts(parts)
    }
}
fn draw_fact(board: &Board<One>, fact: &Fact, cx: &mut Context<Board<One>>) -> AnyElement {
    let conflict = &board.sheet.conflict;
    let mut actions = vec![];
    if conflict.status == "open" && fact.superseded_at.is_none() {
        let (chosen, id) = (fact.clone(), format!("accept {}", value(fact)));
        let button = Button::new(SharedString::from(fact.id.clone()))
            .label(cx.text("admin.conflicts.acceptValue"))
            .on_click(cx.listener(move |board, _, window, cx| accept(board, &chosen, window, cx)))
            .named(id);
        actions.push(button.into_any_element());
    }
    let valid = [
        (
            "from",
            day_or_open(Some(fact.valid_from), cx).to_string().into(),
        ),
        ("to", day_or_open(fact.valid_to, cx).to_string().into()),
    ];
    let recorded = when(Some(fact.recorded_at as f64), cx).to_string();
    let how = if fact.extracted {
        let sure = fact.confidence.map(|sure| format!("{:.0}%", sure * 100.));
        let sure = sure.unwrap_or_else(|| "\u{2014}".into());
        with("admin.conflicts.extracted", "confidence", sure, cx)
    } else {
        cx.text("admin.conflicts.declared")
    };
    let mut said = vec![
        cx.text_with("admin.conflicts.validRange", &valid),
        with("admin.conflicts.recordedAt", "at", recorded, cx),
        how,
    ];
    if let Some(source) = fact.sources.first() {
        let source = format!("{}:{}", source.resource.r#type, source.resource.id);
        said.push(with("admin.conflicts.source", "source", source, cx));
    }
    let won = conflict.resolved_winning_fact_id.as_ref() == Some(&fact.id);
    let won = won.then(|| state(cx.text("admin.conflicts.winner"), Tone::Good, cx));
    let said = said.into_iter().map(|said| quiet(said, cx));
    block(value(fact), None, actions, cx)
        .children(won)
        .children(said)
        .into_any_element()
}
fn accept(board: &mut Board<One>, fact: &Fact, window: &mut Window, cx: &mut Context<Board<One>>) {
    let hint = cx.text("admin.conflicts.notePlaceholder");
    let form = Form::new(window, cx, |form| {
        form.note("admin.knowledge.acceptLead")
            .line("note", "admin.conflicts.noteInput", "")
            .hint(hint);
    });
    let title = with("admin.knowledge.acceptTitle", "value", value(fact), cx);
    let ask = Ask::new(title, cx.text("admin.conflicts.acceptValue"));
    let (id, fact) = (board.sheet.conflict.id.clone(), fact.id.clone());
    let work = move |api: &Api, given: &Given| {
        api.call::<ConflictResolve>(&ConflictResolveInput {
            id: id.clone(),
            winning_fact_id: Some(fact.clone()),
            note: given.some("note"),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, answer, window, cx| {
        let name = answer.conflict.predicate.clone();
        toast(
            with("admin.conflicts.resolvedNotice", "predicate", name, cx),
            window,
            cx,
        );
        board.sheet.conflict = answer.conflict;
    });
}

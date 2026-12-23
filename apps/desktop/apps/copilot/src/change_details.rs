//! One change the agent prepared, with everything the workspace knows of it, and what a suggested flow is about.

use crate::{
    approvals::{badges, confirm, discard, waits},
    change::{author, facts, named, summary, title},
};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use gpui_component::{Disableable, button::ButtonVariants, checkbox::Checkbox};
use ows_api::copilot::{
    PendingchangeGet, PendingchangeGetInput, PendingchangeMarkopened, PendingchangeMarkopenedInput,
    PendingchangeReference, PendingchangeReferenceInput, PendingchangeReferences,
    PendingchangeReferencesInput, PendingchangeReferencesOutput, PendingchangeRequestchanges,
    PendingchangeRequestchangesInput, pendingchange_get::Item as Change,
};
use ows_ui::{
    Named, Paints, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, facts as told, line, note},
    form::Form,
    open, open_link,
    parts::{Ask, column, quiet, row},
    pick::choice_button,
};
use serde_json::{Value, json};
use std::sync::Arc;

/// One change, with everything the workspace knows of it.
pub struct Details {
    id: String,
    /// The person's confirmation and edits are kept out of what the agent learns from.
    apart: bool,
    project: Option<String>,
}
impl Details {
    pub fn new(id: String) -> Self {
        Self {
            id,
            apart: false,
            project: None,
        }
    }
}

pub struct Looked {
    change: Change,
    /// None where the person has no projects or the workspace refuses them: the change can be decided without.
    references: Option<PendingchangeReferencesOutput>,
}

impl Sheet for Details {
    type Read = Looked;

    fn read(&self, _: &Route, _: &App) -> Reading<Looked> {
        let (id, project_id) = (self.id.clone(), self.project.clone());
        reading(move |api| {
            let get = PendingchangeGetInput {
                id: id.clone(),
                ..Default::default()
            };
            let mut change = api.call::<PendingchangeGet>(&get)?.item;
            if waits(&change) && change.detail_opened_at.is_none() {
                let input = PendingchangeMarkopenedInput {
                    id: id.clone(),
                    comparison_opened: None,
                };
                change.detail_opened_at = api
                    .call::<PendingchangeMarkopened>(&input)?
                    .detail_opened_at;
            }
            let input = PendingchangeReferencesInput {
                id: Some(id),
                project_id,
            };
            let references = change.worktree_id.is_some();
            let references = references.then(|| api.call::<PendingchangeReferences>(&input).ok());
            // Both come from modules of the same shape.
            let change: Change =
                serde_json::from_value(serde_json::to_value(change).unwrap_or_default())
                    .map_err(|error| ows_client::CallError::Unreadable(error.to_string()))?;
            Ok(Looked {
                change,
                references: references.flatten(),
            })
        })
    }
    fn title(&self, read: Option<&Looked>, cx: &App) -> SharedString {
        read.map_or_else(
            || cx.text("copilot.pending.viewDetails"),
            |read| title(&read.change, cx),
        )
    }
    fn draw(
        board: &Board<Self>,
        read: &Looked,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let change = &read.change;
        let provenance = &change.provenance;
        let outside = provenance
            .outside_org
            .then(|| cx.text("copilot.pending.outsideOrg"));
        let trigger = format!("copilot.attention.trigger.{}", provenance.trigger_kind);
        let by = [Some(cx.text(&trigger)), author(change, cx), outside];
        let by: Vec<_> = by
            .into_iter()
            .flatten()
            .map(|part| part.to_string())
            .collect();
        let size = (change.storage_bytes > 0).then(|| ows_ui::when::size(change.storage_bytes));
        let known = vec![
            (
                cx.text("copilot.pending.reasonsLabel"),
                change.require_detail_reasons.join(" \u{b7} ").into(),
            ),
            (
                cx.text("copilot.pending.provenanceLabel"),
                by.join(" \u{b7} ").into(),
            ),
            (
                cx.text("copilot.pending.storageLabel"),
                size.unwrap_or_default().into(),
            ),
        ];
        let mut parts = vec![
            badges(change, cx).into_any_element(),
            div().child(summary(change, cx)).into_any_element(),
        ];
        let done = facts(&change.computed_facts, cx).into_iter();
        let done = done.map(|fact| row().gap(px(8.)).child("\u{2022}").child(fact));
        parts.push(column().gap(px(4.)).children(done).into_any_element());
        parts.push(told(known, cx).into_any_element());
        if let Some(why) = &change.conflict_message {
            let why = named(why, cx);
            parts.push(note("error", why, Tone::Bad, cx).into_any_element());
        }
        let document = (change.target_kind == "drive.file").then(|| change.target_id.clone());
        if let Some(file) = document {
            let place = Route::of(["file", &file]);
            let look = press("open-document", "copilot.pending.openDocument", cx)
                .on_click(move |_, window, cx| open(place.clone(), window, cx));
            let compare = (change.worktree_id.is_some() && change.status == "pending").then(|| {
                let place = Route::of(["file", &file]).with("compareChange", &change.id);
                press(
                    "compare",
                    "copilot.attention.defaultText.compareChanges",
                    cx,
                )
                .on_click(move |_, window, cx| open(place.clone(), window, cx))
            });
            let row = row().gap(px(8.)).child(look).children(compare);
            parts.push(row.into_any_element());
        }
        if change.worktree_id.is_some() {
            let apart = Checkbox::new("apart")
                .label(cx.text("copilot.reference.exclude"))
                .checked(board.sheet.apart)
                .on_click(cx.listener(|board, on: &bool, _, cx| {
                    board.sheet.apart = *on;
                    cx.notify();
                }));
            parts.push(
                div()
                    .relative()
                    .child(apart)
                    .named("apart")
                    .into_any_element(),
            );
            parts.push(quiet(cx.text("copilot.reference.discard"), cx).into_any_element());
        }
        if let Some(references) = &read.references {
            parts.extend(refer(board, references, cx));
        }
        if waits(change) {
            parts.push(decision(board, change, cx));
        }
        Body::Parts(parts)
    }
}

fn decision(
    board: &Board<Details>,
    change: &Change,
    cx: &mut Context<Board<Details>>,
) -> AnyElement {
    let of = change.id.clone();
    let away = press("discard-looked", "copilot.pending.discard", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            discard(board, of.clone(), window, cx);
        }));
    let of = change.id.clone();
    let revise = change.worktree_id.is_some().then(|| {
        press("ask-changes", "copilot.pending.askForChanges", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let form = Form::new(window, cx, |form| {
                    let hint = form.app().text("copilot.pending.notePlaceholder");
                    form.lines("note", "copilot.pending.noteLabel", "")
                        .needed()
                        .hint(hint);
                });
                let title = cx.text("copilot.pending.askForChanges");
                let ask = Ask::new(title, cx.text("copilot.pending.sendChanges"));
                let id: Arc<str> = of.as_str().into();
                board.ask(
                    ask,
                    form,
                    "copilot.pending.changesRequestedNotice",
                    window,
                    cx,
                    move |api, given| {
                        let input = PendingchangeRequestchangesInput {
                            id: id.to_string(),
                            note: given.text("note"),
                        };
                        api.call::<PendingchangeRequestchanges>(&input)
                    },
                );
            }))
    });
    let of = change.id.clone();
    let yes = press_first("confirm-looked", "copilot.pending.confirm", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let apart = board.sheet.apart;
            confirm(board, of.clone(), false, apart, window, cx);
        }));
    row()
        .flex_wrap()
        .gap(px(8.))
        .child(away)
        .children(revise)
        .child(yes)
        .into_any_element()
}

/// Sources of a project the person links to the document, for themselves alone.
fn refer(
    board: &Board<Details>,
    references: &PendingchangeReferencesOutput,
    cx: &mut Context<Board<Details>>,
) -> Vec<AnyElement> {
    if references.projects.is_empty() && references.unavailable.is_empty() {
        return vec![];
    }
    let paint = cx.paint();
    let mut lines = vec![];
    if references.projects.len() > 1 {
        let none = (String::new(), cx.text("copilot.reference.choose"));
        let projects = references.projects.iter();
        let projects = projects.map(|one| (one.id.clone(), one.title.clone().into()));
        let choices = std::iter::once(none).chain(projects).collect();
        let chosen = references.project_id.clone().unwrap_or_default();
        let view = cx.entity();
        let pick = choice_button("reference-project", &chosen, choices, move |id, _, cx| {
            view.update(cx, |board, cx| {
                board.sheet.project = Some(id).filter(|id| !id.is_empty());
                board.again(cx);
            });
        });
        lines.push(row().child(pick).into_any_element());
    }
    for choice in &references.choices {
        let id = board.sheet.id.clone();
        let remove = choice.saved_id.clone();
        let label = if remove.is_some() { "remove" } else { "save" };
        let said = if remove.is_some() {
            "copilot.reference.removed"
        } else {
            "copilot.reference.saved"
        };
        let input = match remove {
            Some(remove) => PendingchangeReferenceInput {
                remove: Some(remove),
                ..Default::default()
            },
            None => PendingchangeReferenceInput {
                id: Some(id),
                project_id: references.project_id.clone(),
                document_binding: Some(choice.document_binding.clone()),
                source_binding: Some(choice.source_binding.clone()),
                remove: None,
            },
        };
        let link = press("link-reference", &format!("copilot.reference.{label}"), cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = input.clone();
                board.act(said, window, cx, move |api| {
                    api.call::<PendingchangeReference>(&input)
                });
            }));
        let href = choice.href.clone();
        let see = if choice.kind == "approval" {
            "copilot.reference.approval"
        } else {
            "copilot.reference.excerpt"
        };
        let see = press("see-reference", see, cx)
            .ghost()
            .on_click(move |_, window, cx| open_link(&href, window, cx));
        lines.push(
            column()
                .gap(px(4.))
                .p(px(10.))
                .border_1()
                .border_color(paint.outline_variant)
                .rounded(px(8.))
                .child(quiet(choice.document.clone(), cx))
                .child(div().child(choice.title.clone()))
                .child(row().gap(px(8.)).child(link).child(see))
                .into_any_element(),
        );
    }
    let lead = references
        .enabled
        .then(|| cx.text("copilot.reference.hint"));
    let title = cx.text("copilot.reference.title");
    vec![
        block(title, lead, vec![], cx)
            .children(lines)
            .into_any_element(),
    ]
}

/// What a suggested flow is about, read with the person's own rights when they ask for it.
pub struct Evidence(pub String);
pub struct Known {
    name: String,
    owner: Option<String>,
    status: Option<String>,
    at: Option<String>,
    task: Option<String>,
    current: bool,
}
impl Sheet for Evidence {
    type Read = Option<Known>;

    fn read(&self, _: &Route, _: &App) -> Reading<Option<Known>> {
        let entity = self.0.clone();
        reading(move |api| {
            let context =
                api.call_value("knowledge.graph.context", &json!({ "entity": entity }))?;
            let text = |value: &Value| value.as_str().map(str::to_owned);
            let entities = context["entities"].as_array().cloned().unwrap_or_default();
            let Some(item) = entities.into_iter().find(|one| one["id"] == entity) else {
                return Ok(None);
            };
            if item["resource"]["type"] == "todos.item" {
                let input = json!({ "item": item["resource"]["id"] });
                let task = api.call_value("todos.item.get", &input)?;
                let owner = text(&task["assignedTo"]["name"]);
                return Ok(Some(Known {
                    name: text(&task["title"]).unwrap_or_default(),
                    owner: owner.or_else(|| text(&task["owner"]["name"])),
                    status: None,
                    at: text(&task["updatedAt"]),
                    task: text(&item["resource"]["id"]),
                    current: task["state"] == "open",
                }));
            }
            let risks = context["risks"].as_array().cloned().unwrap_or_default();
            Ok(text(&item["name"]).map(|name| Known {
                name,
                owner: None,
                status: text(&item["observation"]["status"]),
                at: text(&item["observation"]["seenAt"]),
                task: None,
                current: risks.iter().any(|risk| risk["entity"] == entity),
            }))
        })
    }
    fn title(&self, _: Option<&Option<Known>>, cx: &App) -> SharedString {
        cx.text("copilot.work.evidence")
    }
    fn draw(
        _: &Board<Self>,
        read: &Option<Known>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Some(known) = read else {
            let text = cx.text("copilot.work.sourceUnavailable");
            return Body::Parts(vec![quiet(text, cx).into_any_element()]);
        };
        let say = |id: &str, name: &'static str, value: &Option<String>| {
            let value = value.as_ref()?;
            Some(cx.text_with(id, &[(name, value.into())]))
        };
        let at = known
            .at
            .as_ref()
            .and_then(|at| at.parse::<jiff::Timestamp>().ok());
        let at = at.map(|at| cx.clock().long(at.as_millisecond()));
        let gone = (!known.current).then(|| cx.text("copilot.work.noLongerOpen"));
        let under = [
            say("copilot.work.responsible", "name", &known.owner),
            say("copilot.work.observation", "status", &known.status),
            say("copilot.work.sourceTime", "time", &at),
            gone,
        ];
        let task = known.task.clone().map(|task| {
            let place = Route::of(["calendar", "tasks", "item", &task]);
            press("view-task", "copilot.work.viewTask", cx)
                .on_click(move |_, window, cx| open(place.clone(), window, cx))
                .into_any_element()
        });
        let known = line(
            None,
            known.name.clone(),
            under.into_iter().flatten(),
            vec![],
            cx,
        );
        Body::Parts(
            std::iter::once(known.into_any_element())
                .chain(task)
                .collect(),
        )
    }
}

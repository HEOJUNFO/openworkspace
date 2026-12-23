//! What waits for the person's word: the requests of their agent, and the changes it prepared. Each says what it would
//! do and to whom; nothing is chosen beforehand, and what weighs more is looked at before it can be confirmed.

use crate::{
    change::{facts, summary, title},
    change_details::{Details, Evidence},
    drawn::capability_title,
};
use gpui::{
    AnyElement, App, ClickEvent, Context, IntoElement, ParentElement, SharedString, Styled, Window,
    div, px,
};
use gpui_component::{Disableable, button::ButtonVariants};
use ows_api::{
    copilot::{
        AgentGet, AgentGetInput, PendingchangeConfirm, PendingchangeConfirmInput,
        PendingchangeDiscard, PendingchangeDiscardInput, PendingchangeList, PendingchangeListInput,
        PendingchangeUndo, PendingchangeUndoInput, pendingchange_get::Item as Change,
        pendingchange_list::DirectEdit,
    },
    workspace::{
        RequestDecide, RequestDecideInput, RequestList, RequestListInput, request_list::Request,
    },
};
use ows_client::{Api, api::Answer};
use ows_ui::{
    Named, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{Tone, block, front, line, lines, note, state},
    open, open_link,
    parts::{column, empty, quiet, row, toast},
};
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Default)]
pub struct Approvals {
    /// Changes the person put off for half an hour.
    later: HashSet<String>,
    /// Requests whose reason is unfolded.
    told: HashSet<String>,
    all: bool,
}

pub struct Waiting {
    requests: Vec<Request>,
    changes: Vec<Change>,
    edits: Vec<DirectEdit>,
}

pub fn waits(change: &Change) -> bool {
    matches!(change.status.as_str(), "pending" | "changes_requested")
}

/// How many things of the agent wait for the person.
pub fn requests(api: &Api, agent: &str) -> Answer<Vec<Request>> {
    let input = RequestListInput {
        role: Some("decider".into()),
        states: Some(vec!["waiting".into()]),
        limit: Some(50),
        ..Default::default()
    };
    let client = format!("agent:{agent}");
    let mut requests = api.call::<RequestList>(&input)?;
    requests.retain(|request| {
        let of_agent = request.app.as_ref().is_some_and(|app| app.client == client);
        of_agent && request.state == "waiting" && request.may_decide
    });
    Ok(requests)
}

impl Sheet for Approvals {
    type Read = Waiting;
    const FOLLOWS: &'static [&'static str] = &["copilot.", "workspace.request."];

    fn read(&self, _: &Route, _: &App) -> Reading<Waiting> {
        reading(|api| {
            let agent = api.call::<AgentGet>(&AgentGetInput::default())?;
            let statuses = ["pending", "changes_requested", "confirmed"].map(str::to_owned);
            let changes = api.call::<PendingchangeList>(&PendingchangeListInput {
                statuses: Some(statuses.into()),
                include_direct_edits: Some(true),
                limit: Some(50),
                ..Default::default()
            })?;
            let edits = changes.direct_edits.unwrap_or_default();
            Ok(Waiting {
                requests: requests(api, &agent.id)?,
                changes: changes.items,
                edits: edits.into_iter().filter(|edit| edit.can_undo).collect(),
            })
        })
    }
    fn title(&self, _: Option<&Waiting>, cx: &App) -> SharedString {
        cx.text("copilot.nav.approvals")
    }

    fn draw(
        board: &Board<Self>,
        read: &Waiting,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let asked = |change: &&Change| {
            let of = |request: &Request| Some(&request.id) == change.request_id.as_ref();
            read.requests.iter().any(of)
        };
        let put_off = |change: &&Change| board.sheet.later.contains(&change.id);
        let waiting: Vec<_> = read.changes.iter().filter(|change| waits(change)).collect();
        let count = waiting.iter().filter(|change| put_off(change)).count();
        let waiting = waiting
            .into_iter()
            .filter(|one| board.sheet.all || !put_off(one));
        let (linked, alone): (Vec<_>, Vec<_>) = waiting.partition(asked);
        let undone: Vec<_> = (read.changes.iter())
            .filter(|change| {
                change.status == "confirmed"
                    && change.worktree_id.is_some()
                    && change.can_undo
                    && change.undone_at.is_none()
            })
            .take(5)
            .collect();
        let mut parts: Vec<AnyElement> = vec![];
        let nothing = read.requests.is_empty()
            && linked.is_empty()
            && alone.is_empty()
            && count == 0
            && undone.is_empty()
            && read.edits.is_empty();
        if nothing {
            let clear = cx.text("copilot.work.clear");
            return Body::Whole(empty("check_circle", clear, None, cx).into_any_element());
        }
        if !read.requests.is_empty() {
            let requests = read.requests.iter();
            let requests = requests.map(|request| proposal(board, request, &read.changes, cx));
            let requests = lines(requests.collect(), cx);
            let title = cx.text("copilot.work.proposals");
            parts.push(
                block(title, None, vec![], cx)
                    .child(requests)
                    .into_any_element(),
            );
        }
        if !alone.is_empty() || !linked.is_empty() || count > 0 {
            let put_off = (count > 0).then(|| {
                let given = [("count", count.into())];
                let label = if board.sheet.all {
                    cx.text("copilot.pending.hideSnoozed")
                } else {
                    cx.text_with("copilot.pending.showSnoozed", &given)
                };
                press("put-off", "copilot.pending.later", cx)
                    .label(label)
                    .on_click(cx.listener(|board, _, _, cx| {
                        board.sheet.all = !board.sheet.all;
                        cx.notify();
                    }))
                    .into_any_element()
            });
            let title = cx.text("copilot.pending.title");
            let changes = alone.into_iter().map(|change| card(board, change, cx));
            let changes = lines(changes.collect(), cx);
            let more = (!linked.is_empty()).then(|| {
                let given = [("count", linked.len().into())];
                let title = cx.text_with("copilot.pending.relatedChanges", &given);
                let linked = linked.iter().map(|change| card(board, change, cx));
                let linked = lines(linked.collect(), cx);
                column().gap(px(6.)).child(quiet(title, cx)).child(linked)
            });
            parts.push(
                block(title, None, put_off.into_iter().collect(), cx)
                    .child(changes)
                    .children(more)
                    .into_any_element(),
            );
        }
        if !undone.is_empty() || !read.edits.is_empty() {
            let edits = read.edits.iter().map(|edit| edited(board, edit, cx));
            let edits: Vec<_> = edits.collect();
            let confirmed = undone.iter().map(|change| {
                let back = undo(board, &change.id, "pending_change", cx);
                let under = cx.text("copilot.pending.confirmedCanUndo");
                line(
                    Some(front("check", cx)),
                    summary(change, cx),
                    [under],
                    vec![back],
                    cx,
                )
                .into_any_element()
            });
            let recent = lines(edits.into_iter().chain(confirmed).collect(), cx);
            let title = cx.text("copilot.pending.recentUndoHeading");
            parts.push(
                block(title, None, vec![], cx)
                    .child(recent)
                    .into_any_element(),
            );
        }
        Body::Parts(parts)
    }
}

/// Says yes or no to a request. One that belongs to a prepared change is decided through the change.
fn decide(api: &Api, request: &str, change: Option<&str>, yes: bool) -> Answer<()> {
    match (change, yes) {
        (Some(change), true) => {
            let input = PendingchangeConfirmInput {
                id: change.into(),
                from_card: Some(true),
                ..Default::default()
            };
            api.call::<PendingchangeConfirm>(&input).map(drop)
        }
        (Some(change), false) => {
            let id = change.into();
            let input = PendingchangeDiscardInput { id, reason: None };
            api.call::<PendingchangeDiscard>(&input).map(drop)
        }
        (None, yes) => {
            let input = RequestDecideInput {
                id: request.into(),
                decision: if yes { "approve" } else { "decline" }.into(),
                reason: None,
            };
            api.call::<RequestDecide>(&input).map(drop)
        }
    }
}

/// What a button that answers a request does.
fn says(
    request: &str,
    change: Option<&str>,
    yes: bool,
) -> impl Fn(&mut Board<Approvals>, &ClickEvent, &mut Window, &mut Context<Board<Approvals>>)
+ 'static
+ use<> {
    let (request, change) = (request.to_owned(), change.map(str::to_owned));
    move |board, _, window, cx| {
        let (request, change) = (request.clone(), change.clone());
        board.act("", window, cx, move |api| {
            decide(api, &request, change.as_deref(), yes)
        });
    }
}

/// What the request is about beside its action: the name in what the call is given.
fn subject(request: &Request) -> Option<String> {
    let input = request.input.as_ref()?;
    let capability = request.capability.as_deref()?;
    let said = request
        .description
        .clone()
        .filter(|said| said != capability);
    if capability == "drive.file.update" && input["starred"] == true
        || capability == "automation.flow.create"
    {
        return said;
    }
    let shown = request
        .shown
        .as_ref()
        .and_then(|shown| shown.calendar.as_ref());
    let shown = shown.and_then(|calendar| calendar.title.clone());
    let given = |name: &str| input[name].as_str().map(str::to_owned);
    shown.or_else(|| given("title")).or_else(|| given("name"))
}

fn proposal(
    board: &Board<Approvals>,
    request: &Request,
    changes: &[Change],
    cx: &mut Context<Board<Approvals>>,
) -> AnyElement {
    let capability = request.capability.clone().unwrap_or_default();
    let saves_flow = capability == "automation.flow.create";
    let described = request.description.clone().unwrap_or_default();
    let first = described.split_inclusive(". ").next().unwrap_or_default();
    let first = first.trim().to_owned();
    let title = if request.kind == "plan" {
        let plan = request.plan.as_ref().map(|plan| plan.title.clone());
        plan.unwrap_or(described.clone()).into()
    } else if let Some(name) = described.strip_prefix("Run ")
        && capability == "automation.flow.run"
    {
        cx.text_with("copilot.work.runFlow", &[("name", name.into())])
    } else if !capability.is_empty() {
        capability_title(&capability, "", &first, cx)
    } else {
        first.into()
    };
    let subject = subject(request).filter(|subject| *subject != title.as_ref());
    let to = request.shown.as_ref().and_then(|shown| {
        let to = shown.recipients.as_ref().or(shown.guests.as_ref())?;
        let some = !to.is_empty();
        let to = [("to", to.join(", ").into())];
        some.then(|| cx.text_with("copilot.work.to", &to))
    });
    let acts = request.plan.as_ref().map(|plan| {
        let given = [("count", plan.acts.len().into())];
        cx.text_with("copilot.work.planActs", &given)
    });
    let (title, about) = match (saves_flow, subject) {
        (true, Some(subject)) => (subject.into(), Some(cx.text("copilot.work.flowSuggestion"))),
        (_, subject) => (title, subject.map(SharedString::from)),
    };
    let draft = saves_flow.then(|| cx.text("copilot.work.approveDraft"));
    let reason = request.message.clone().map(SharedString::from);
    let told = board.sheet.told.contains(&request.id);
    let under = [
        about.clone(),
        to,
        acts,
        draft,
        reason.clone().filter(|_| told),
    ];
    let of = request.id.clone();
    let why = reason.map(|_| {
        press("why", "copilot.work.requestNote", cx)
            .ghost()
            .on_click(cx.listener(move |board, _, _, cx| {
                let told = &mut board.sheet.told;
                if !told.remove(&of) {
                    told.insert(of.clone());
                }
                cx.notify();
            }))
    });
    let change = changes.iter().find(|change| {
        change.request_id.as_ref() == Some(&request.id)
            && change.worktree_id.is_none()
            && waits(change)
    });
    let change = change.map(|change| change.id.clone());
    let accept = if saves_flow { "saveDraft" } else { "accept" };
    let link = request.link.clone();
    let open = press("open-request", "copilot.work.openRequest", cx)
        .ghost()
        .on_click(move |_, window, cx| open_link(&link, window, cx));
    let decline = press("decline", "copilot.work.decline", cx)
        .disabled(board.busy)
        .on_click(cx.listener(says(&request.id, change.as_deref(), false)))
        .named(format!("decline {}", request.id));
    let approve = press("approve", &format!("copilot.work.{accept}"), cx)
        .disabled(board.busy)
        .on_click(cx.listener(says(&request.id, change.as_deref(), true)))
        .named(format!("approve {}", request.id));
    let evidence = request.input.as_ref().and_then(entity).map(|entity| {
        press("evidence", "copilot.work.evidence", cx)
            .ghost()
            .on_click(cx.listener(move |board, _, window, cx| {
                let entity = entity.clone();
                board.beside("evidence", window, cx, |_, _| Evidence(entity));
            }))
            .into_any_element()
    });
    column()
        .child(line(
            Some(front(
                if saves_flow {
                    "account_tree"
                } else {
                    "approval"
                },
                cx,
            )),
            title.clone(),
            under.into_iter().flatten(),
            vec![],
            cx,
        ))
        .child(
            row()
                .flex_wrap()
                .pl(px(44.))
                .pb(px(8.))
                .gap(px(8.))
                .child(decline)
                .child(approve)
                .child(open)
                .children(evidence)
                .children(why),
        )
        .relative()
        .named(format!("proposal {}", about.unwrap_or(title)))
        .into_any_element()
}

/// What a suggested flow looks at: only the one read of the graph the workspace writes itself is recognized.
fn entity(input: &Value) -> Option<String> {
    let review = &input["definition"]["do"][0]["review"];
    let call = review["call"].as_str()?;
    let version = call
        .strip_prefix("knowledge.graph.context:")?
        .strip_suffix("@default")?;
    let id = review["with"]["entity"].as_str()?;
    let hash = id.strip_prefix("outside:").unwrap_or(id);
    let right = version.bytes().all(|byte| byte.is_ascii_digit())
        && hash.len() == 64
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    right.then(|| id.to_owned())
}

/// The change as it stands in the list.
fn card(
    board: &Board<Approvals>,
    change: &Change,
    cx: &mut Context<Board<Approvals>>,
) -> AnyElement {
    let title = title(change, cx);
    let label = change
        .target_label
        .clone()
        .filter(|label| *label != title.as_ref());
    let facts = facts(&change.computed_facts, cx).into_iter();
    let facts = facts
        .filter(|fact| *fact != title)
        .map(|fact| quiet(fact, cx));
    let facts: Vec<_> = facts.collect();
    let gate = change.requires_detail_review && change.detail_opened_at.is_none();
    let of = change.id.clone();
    let look = press("view-details", "copilot.pending.viewDetails", cx).on_click(cx.listener(
        move |board, _, window, cx| {
            let id = of.clone();
            board.beside(of.clone(), window, cx, |_, _| Details::new(id));
        },
    ));
    let look = look.named(format!("look {}", change.id));
    let of = change.id.clone();
    let confirm = (!gate).then(|| {
        press("confirm-change", "copilot.pending.confirm", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let id = of.clone();
                confirm(board, id, true, false, window, cx);
            }))
            .named(format!("confirm {}", change.id))
    });
    let of = change.id.clone();
    let later = press("later", "copilot.pending.later", cx)
        .ghost()
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let (id, off) = (of.clone(), of.clone());
            board.act_then(
                window,
                cx,
                move |api| put_off(api, &id),
                move |board, (), window, cx| {
                    board.sheet.later.insert(off);
                    toast(cx.text("copilot.pending.snoozedNotice"), window, cx);
                },
            );
        }))
        .named(format!("later {}", change.id));
    let of = change.id.clone();
    let discard = press("discard", "copilot.pending.discard", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            discard(board, of.clone(), window, cx);
        }))
        .named(format!("discard {}", change.id));
    column()
        .relative()
        .w_full()
        .gap(px(6.))
        .py(px(10.))
        .child(badges(change, cx))
        .child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(title.clone()),
        )
        .children(label.map(|label| quiet(label, cx)))
        .children(facts)
        .children(gate.then(|| {
            let gate = cx.text("copilot.pending.detailsRequired");
            note("info", gate, Tone::Look, cx)
        }))
        .child(
            row()
                .flex_wrap()
                .gap(px(8.))
                .child(discard)
                .children(confirm)
                .child(look)
                .child(later),
        )
        .named(format!("change {title}"))
        .into_any_element()
}

pub fn badges(change: &Change, cx: &App) -> gpui::Div {
    let mut badges = vec![(SharedString::from(&change.priority), Tone::Plain)];
    let mut badge = |is: bool, id: &str, tone: Tone| {
        if is {
            badges.push((cx.text(id), tone));
        }
    };
    let conflict = change.sibling_conflict == Some(true) || change.conflict_message.is_some();
    let by_content = change.provenance.suggested_by_content;
    badge(by_content, "copilot.pending.suggestedByContent", Tone::Look);
    badge(!change.can_undo, "copilot.pending.cannotUndo", Tone::Look);
    badge(conflict, "copilot.pending.conflictBadge", Tone::Bad);
    let asked = change.status == "changes_requested";
    badge(asked, "copilot.pending.changesRequestedBadge", Tone::Plain);
    row()
        .flex_wrap()
        .gap(px(6.))
        .children(badges.into_iter().map(|(text, tone)| state(text, tone, cx)))
        .child(quiet(cx.clock().short(change.created_at as i64), cx))
}

pub fn confirm<S: Sheet>(
    board: &mut Board<S>,
    id: String,
    from_card: bool,
    apart: bool,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    board.act_then(
        window,
        cx,
        move |api| {
            api.call::<PendingchangeConfirm>(&PendingchangeConfirmInput {
                id,
                from_card: Some(from_card),
                exclude_from_learning: apart.then_some(true),
                ..Default::default()
            })
        },
        move |board, answer, window, cx| {
            if answer.status == "conflict" {
                let why = answer.conflict_message.map(SharedString::from);
                let why = why.unwrap_or_else(|| cx.text("copilot.pending.conflict"));
                return ows_ui::cards::tell(
                    cx.text("copilot.pending.conflictBadge"),
                    440.,
                    move |_, cx| note("error", why.clone(), Tone::Bad, cx).into_any_element(),
                    window,
                    cx,
                );
            }
            let said = if apart {
                "copilot.reference.confirmed"
            } else {
                "copilot.pending.confirmedNotice"
            };
            toast(cx.text(said), window, cx);
            board.close(window, cx);
        },
    );
}

pub fn discard<S: Sheet>(
    board: &mut Board<S>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    board.act_then(
        window,
        cx,
        move |api| {
            api.call::<PendingchangeDiscard>(&PendingchangeDiscardInput { id, reason: None })
        },
        |board, _, window, cx| {
            toast(cx.text("copilot.pending.discardedNotice"), window, cx);
            board.close(window, cx);
        },
    );
}

/// Half an hour later the workspace reminds of it. One the workspace does not list yet is only put aside here.
fn put_off(api: &Api, id: &str) -> Answer<()> {
    let kind = "copilot.pending_change";
    let input = json!({ "status": "todo", "kind": kind, "limit": 100 });
    let list = api.call_value("notifications.attention.list", &input)?;
    let entries = list["items"].as_array().cloned().unwrap_or_default();
    let entry = entries
        .iter()
        .find(|entry| entry["resource"]["type"] == kind && entry["resource"]["id"] == id);
    if let Some(entry) = entry {
        let until = jiff::Timestamp::now().as_millisecond() + 30 * 60_000;
        let input = json!({ "id": entry["id"], "until": until });
        api.call_value("notifications.attention.snooze", &input)?;
    }
    Ok(())
}

fn undo(
    board: &Board<Approvals>,
    id: &str,
    kind: &'static str,
    cx: &mut Context<Board<Approvals>>,
) -> AnyElement {
    let (id, name) = (id.to_owned(), id.to_owned());
    press("undo", "copilot.pending.undo", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let input = PendingchangeUndoInput {
                id: id.clone(),
                kind: Some(kind.into()),
            };
            board.act("copilot.pending.undoneNotice", window, cx, move |api| {
                api.call::<PendingchangeUndo>(&input)
            });
        }))
        .named(format!("undo {name}"))
        .into_any_element()
}

fn edited(
    board: &Board<Approvals>,
    edit: &DirectEdit,
    cx: &mut Context<Board<Approvals>>,
) -> AnyElement {
    let action = capability_title(&edit.capability, "", "", cx);
    let given = [("capability", action.to_string().into())];
    let under = cx.text_with("copilot.pending.byYourSecretary", &given);
    let name = edit.file_name.clone().unwrap_or(edit.file_id.clone());
    let file = edit.file_id.clone();
    let look = press("open-edited", "copilot.pending.openDocument", cx)
        .ghost()
        .on_click(move |_, window, cx| open(Route::of(["file", &file]), window, cx));
    let back = undo(board, &edit.id, "direct_edit", cx);
    let actions = vec![look.into_any_element(), back];
    line(Some(front("edit", cx)), name, [under], actions, cx).into_any_element()
}

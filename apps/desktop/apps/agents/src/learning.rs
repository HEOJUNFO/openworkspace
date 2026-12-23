//! What of the person's work was used for learning: which capture applies to them, what they opt out of, having it
//! erased, what was proposed from it, and their own feedback on answers. The organization's side is administration.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px,
};
use gpui_component::{Disableable, WindowExt, switch::Switch};
use ows_api::{
    copilot::{
        FeedbackDelete, FeedbackDeleteInput, FeedbackList, FeedbackListInput, FeedbackListOutput,
        FeedbackPreferencesGet, FeedbackPreferencesGetInput, FeedbackPreferencesSet,
        FeedbackPreferencesSetInput,
    },
    models::{
        DisclosurePreferencesGet, DisclosurePreferencesGetInput, DisclosurePreferencesSet,
        DisclosurePreferencesSetInput, LearningErasureRequest, LearningErasureRequestInput,
        LearningMine, LearningMineInput, LearningMineOutput, LearningOptoutSet,
        LearningOptoutSetInput, LearningProposalsDecide, LearningProposalsDecideInput,
        LearningProposalsScan, LearningProposalsScanInput,
    },
};
use ows_client::{Api, api::CallError};
use ows_ui::{
    Named, Route, When, Words, Workspace,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, facts, front, line, lines, note, state, tell},
    form::Form,
    open,
    parts::{Ask, Parts, column, quiet, row, toast},
};
use serde_json::Value;

/// How much of one's own feedback is listed, as the page lists it.
const MOST: i64 = 100;

pub struct Learning;

pub struct Mine {
    /// None where the organization does not learn from its people's work, or has no model.
    learning: Option<LearningMineOutput>,
    hides_badges: bool,
    /// Whether one may be asked for feedback, and what one gave.
    feedback: Option<(bool, FeedbackListOutput)>,
}

/// None where the workspace does not offer it. What went wrong otherwise is said.
fn offered<T>(answer: ows_ui::Answer<T>) -> ows_ui::Answer<Option<T>> {
    match answer {
        Ok(found) => Ok(Some(found)),
        Err(CallError::Refused(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

impl Sheet for Learning {
    type Read = Mine;
    const FOLLOWS: &'static [&'static str] = &["models.learning.", "copilot.feedback."];

    fn read(&self, _: &Route, _: &App) -> Reading<Mine> {
        reading(|api| {
            let learning = api.call::<LearningMine>(&LearningMineInput::default());
            let badges =
                api.call::<DisclosurePreferencesGet>(&DisclosurePreferencesGetInput::default());
            let asked = FeedbackPreferencesGetInput::default();
            let asked = offered(api.call::<FeedbackPreferencesGet>(&asked))?;
            let given = api.call::<FeedbackList>(&FeedbackListInput {
                limit: Some(MOST),
                ..Default::default()
            });
            let given = offered(given)?;
            Ok(Mine {
                learning: offered(learning)?,
                hides_badges: badges?.preferences.hide_badges_own_view,
                feedback: asked.map(|asked| asked.requests_enabled).zip(given),
            })
        })
    }
    fn title(&self, _: Option<&Mine>, cx: &App) -> SharedString {
        cx.text("agents.learning.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("agents.learning.lead"))
    }

    fn draw(
        board: &Board<Self>,
        read: &Mine,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts: Parts = vec![];
        match &read.learning {
            Some(mine) => {
                parts.push(applies(mine, cx));
                parts.push(leaves(board, mine, cx));
                parts.push(proposed(board, mine, cx));
                parts.push(erases(board, mine, cx));
            }
            None => {
                let none = cx.text("agents.own.noLearning");
                parts.push(note("info", none, Tone::Plain, cx).into_any_element());
            }
        }
        let hides = read.hides_badges;
        let badges = switch(
            "hide-badges",
            "agents.learning.ownViewToggle",
            "agents.learning.ownViewBoundary",
            hides,
            board.busy,
            |api, on| {
                let input = DisclosurePreferencesSetInput {
                    hide_badges_own_view: on,
                };
                api.call::<DisclosurePreferencesSet>(&input).map(|_| ())
            },
            cx,
        );
        let title = cx.text("agents.learning.ownViewTitle");
        let lead = Some(cx.text("agents.learning.ownViewLead"));
        parts.push(
            block(title, lead, vec![], cx)
                .child(badges)
                .into_any_element(),
        );
        if let Some((asks, given)) = &read.feedback {
            let asked = switch(
                "ask-feedback",
                "agents.learning.feedbackRequestsToggle",
                "agents.learning.feedbackRequestsHint",
                *asks,
                board.busy,
                |api, on| {
                    let input = FeedbackPreferencesSetInput {
                        requests_enabled: on,
                    };
                    api.call::<FeedbackPreferencesSet>(&input).map(|_| ())
                },
                cx,
            );
            let title = cx.text("agents.learning.feedbackPrefsTitle");
            let lead = Some(cx.text("agents.learning.feedbackPrefsLead"));
            parts.push(
                block(title, lead, vec![], cx)
                    .child(asked)
                    .into_any_element(),
            );
            parts.push(judged(board, given, cx));
        }
        Body::Parts(parts)
    }
}

/// A choice that is kept as soon as it is made.
fn switch(
    name: &'static str,
    label: &str,
    lead: &str,
    on: bool,
    busy: bool,
    work: fn(&Api, bool) -> ows_ui::Answer<()>,
    cx: &mut Context<Board<Learning>>,
) -> AnyElement {
    let label = cx.text(label);
    let lead = [cx.text(lead)];
    let switch = Switch::new(name)
        .checked(on)
        .disabled(busy)
        .accessibility_label(label.clone())
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            let on = *on;
            board.act("agents.own.saved", window, cx, move |api| work(api, on));
        }));
    let switch = div().relative().child(switch).named(name);
    let row = line(None, label, lead, vec![switch.into_any_element()], cx);
    lines(vec![row.into_any_element()], cx).into_any_element()
}

fn applies(mine: &LearningMineOutput, cx: &App) -> AnyElement {
    let on = |on: bool| {
        let id = if on {
            "agents.learning.on"
        } else {
            "agents.learning.off"
        };
        let tone = if on { Tone::Look } else { Tone::Plain };
        (cx.text(id), tone)
    };
    let shown = |id: &str, enabled: bool| {
        let (word, tone) = on(enabled);
        state(cx.text_with(id, &[("state", (&*word).into())]), tone, cx)
    };
    let erased = mine.erased.then(|| {
        let text = cx.text("agents.learning.erasedActive");
        note("check_circle", text, Tone::Good, cx)
    });
    let department = mine
        .department_name
        .as_ref()
        .map(|name| cx.text_with("agents.learning.department", &[("name", name.into())]));
    let apps = match mine.content_enabled_apps.as_slice() {
        [] => cx.text("agents.learning.noContentApps"),
        apps => apps.join(", ").into(),
    };
    let own = &mine.own_summary;
    let counts = [
        ("total", own.total_captures.into()),
        ("structure", own.structure_only_captures.into()),
        ("content", own.content_captures.into()),
    ];
    let by_app = own.by_app.iter().map(|(app, count)| {
        let count = SharedString::from(count.to_string());
        (SharedString::from(app), count)
    });
    let mut known = vec![
        (cx.text("agents.learning.contentEnabledApps"), apps),
        (
            cx.text("agents.learning.summaryTitle"),
            cx.text_with("agents.learning.summaryCounts", &counts),
        ),
    ];
    known.extend(by_app);
    // The workspace's own words where the organization wrote none.
    let notice = Some(cx.text("agents.learning.notice"));
    block(cx.text("agents.learning.switchesTitle"), notice, vec![], cx)
        .children(department)
        .child(
            row()
                .gap(px(8.))
                .child(shown(
                    "agents.learning.structureState",
                    mine.structure_capture_enabled,
                ))
                .child(shown(
                    "agents.learning.contentState",
                    mine.content_capture_enabled,
                )),
        )
        .children(erased)
        .child(facts(known, cx))
        .into_any_element()
}

fn leaves(
    board: &Board<Learning>,
    mine: &LearningMineOutput,
    cx: &mut Context<Board<Learning>>,
) -> AnyElement {
    let out = |key: &str| mine.opt_out[key].as_bool() == Some(true);
    let structure = switch(
        "leave-structure",
        "agents.learning.optOutStructure",
        "agents.own.optOutStructure",
        out("structureOptOut"),
        board.busy,
        |api, on| {
            let input = LearningOptoutSetInput {
                structure_opt_out: Some(on),
                ..Default::default()
            };
            api.call::<LearningOptoutSet>(&input).map(|_| ())
        },
        cx,
    );
    let content = switch(
        "leave-content",
        "agents.learning.optOutContent",
        "agents.own.optOutContent",
        out("contentOptOut"),
        board.busy,
        |api, on| {
            let input = LearningOptoutSetInput {
                content_opt_out: Some(on),
                ..Default::default()
            };
            api.call::<LearningOptoutSet>(&input).map(|_| ())
        },
        cx,
    );
    block(cx.text("agents.learning.optOutTitle"), None, vec![], cx)
        .child(structure)
        .child(content)
        .into_any_element()
}

/// Skills and flows somebody could make from what the person does often.
fn proposed(
    board: &Board<Learning>,
    mine: &LearningMineOutput,
    cx: &mut Context<Board<Learning>>,
) -> AnyElement {
    let scan = press("scan", "agents.learning.scanMine", cx)
        .loading(board.busy)
        .disabled(board.busy)
        .on_click(cx.listener(|board, _, window, cx| {
            let work = |api: &Api| {
                api.call::<LearningProposalsScan>(&LearningProposalsScanInput {
                    target_scope: Some("personal".into()),
                })
            };
            board.act_then(window, cx, work, |_, found, window, cx| {
                let count = [("count", found.created.len().into())];
                let said = cx.text_with("agents.learning.proposalsScanned", &count);
                toast(said, window, cx);
            });
        }));
    let title = cx.text("agents.learning.proposalsTitle");
    let block = block(title, None, vec![scan.into_any_element()], cx);
    if mine.pending_proposals.is_empty() {
        let none = quiet(cx.text("agents.learning.noProposals"), cx);
        return block.child(none).into_any_element();
    }
    let rows = mine.pending_proposals.iter().map(|proposal| {
        let text = |key: &str| proposal[key].as_str().unwrap_or_default().to_owned();
        let id = text("id");
        let accepted = id.clone();
        let accept = press_first("accept", "agents.learning.proposalAccept", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                accept(board, accepted.clone(), window, cx);
            }));
        let decline = press("decline", "agents.learning.proposalDecline", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = LearningProposalsDecideInput {
                    id: id.clone(),
                    decision: "decline".into(),
                    reason: None,
                };
                board.act("agents.learning.proposalDeclined", window, cx, move |api| {
                    api.call::<LearningProposalsDecide>(&input)
                });
            }));
        let back = vec![decline.into_any_element(), accept.into_any_element()];
        let title = text("title");
        let under = [SharedString::from(text("description"))];
        let row = line(Some(front("lightbulb", cx)), &title, under, back, cx);
        div()
            .id(SharedString::from(text("id")))
            .relative()
            .w_full()
            .child(row)
            .named(format!("proposal {title}"))
            .into_any_element()
    });
    let rows = lines(rows.collect(), cx);
    block.child(rows).into_any_element()
}

/// Makes the draft that was proposed, and says where it is.
fn accept(
    board: &mut Board<Learning>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<Learning>>,
) {
    let input = LearningProposalsDecideInput {
        id,
        decision: "accept".into(),
        reason: None,
    };
    let work = move |api: &Api| api.call::<LearningProposalsDecide>(&input);
    board.act_then(window, cx, work, |_, made, window, cx| {
        let proposed = made.proposal["title"].as_str().unwrap_or_default();
        let name = |made: &Option<Value>| {
            let name = made.as_ref().and_then(|made| made["name"].as_str());
            SharedString::from(name.unwrap_or(proposed).to_owned())
        };
        let flow = made.flow_id.is_some() || made.drafted_flow.is_some();
        let (title, name, lead) = if flow {
            (
                "agents.learning.flowDraftCreated",
                name(&made.drafted_flow),
                "agents.learning.flowDisabledNote",
            )
        } else if made.published_skill_id.is_some() {
            (
                "agents.learning.skillCreated",
                name(&made.drafted_skill),
                "agents.learning.skillPublishedNote",
            )
        } else {
            (
                "agents.learning.skillCreated",
                name(&made.drafted_skill),
                "agents.learning.skillPersonalNote",
            )
        };
        let to = match &made.flow_id {
            Some(flow) => Route::of(["flows", "f", flow]),
            None if flow => Route::of(["flows"]),
            None => Route::of(["agent", "skills"]),
        };
        let body = move |_: &mut Window, cx: &mut App| {
            let to = to.clone();
            let place = press("open-made", "agents.own.open", cx).on_click(move |_, window, cx| {
                window.close_dialog(cx);
                open(to.clone(), window, cx);
            });
            column()
                .gap(px(8.))
                .child(name.clone())
                .child(quiet(cx.text(lead), cx))
                .child(row().child(place))
                .into_any_element()
        };
        tell(cx.text(title), 480., body, window, cx);
    });
}

fn erases(
    board: &Board<Learning>,
    mine: &LearningMineOutput,
    cx: &mut Context<Board<Learning>>,
) -> AnyElement {
    let erase = press("erase", "agents.learning.requestErasure", cx)
        .disabled(board.busy)
        .on_click(cx.listener(|board, _, window, cx| erase(board, window, cx)));
    let title = cx.text("agents.learning.erasureTitle");
    let lead = Some(cx.text("agents.learning.erasureLead"));
    let erased = mine.erased.then(|| {
        let text = cx.text("agents.learning.erasedActive");
        quiet(text, cx)
    });
    block(title, lead, vec![erase.into_any_element()], cx)
        .children(erased)
        .into_any_element()
}

fn erase(board: &mut Board<Learning>, window: &mut Window, cx: &mut Context<Board<Learning>>) {
    let form = Form::new(window, cx, |form| {
        form.note("agents.learning.eraseBody");
        let hint = form.app().text("agents.learning.erasureReasonPlaceholder");
        form.line("reason", "agents.learning.erasureReason", "")
            .hint(hint);
    });
    let title = cx.text("agents.learning.eraseTitle");
    let mut ask = Ask::new(title, cx.text("agents.learning.erase"));
    ask.danger = true;
    board.ask_then(
        ask,
        form,
        window,
        cx,
        |api, given| {
            api.call::<LearningErasureRequest>(&LearningErasureRequestInput {
                user_id: None,
                reason: given.some("reason"),
            })
        },
        |_, erased, window, cx| {
            let given = [
                ("purged", erased.captures_purged.into()),
                ("affected", erased.affected_releases.len().into()),
            ];
            let said = cx.text_with("agents.learning.erasureRequested", &given);
            toast(said, window, cx);
        },
    );
}

/// What the person said of answers. Taking one back removes it from everything that learned from it.
fn judged(
    board: &Board<Learning>,
    given: &FeedbackListOutput,
    cx: &mut Context<Board<Learning>>,
) -> AnyElement {
    let title = cx.text("agents.learning.feedbackListTitle");
    let lead = Some(cx.text("agents.learning.feedbackListLead"));
    let block = block(title, lead, vec![], cx);
    if given.items.is_empty() {
        let none = quiet(cx.text("agents.learning.feedbackEmpty"), cx);
        return block.child(none).into_any_element();
    }
    let rows = given.items.iter().map(|item| {
        let language = Workspace::of(cx).clock.language;
        let kind = language.text_if(&format!("agents.output.{}", item.output_kind));
        let kind = kind.unwrap_or_else(|| item.output_kind.clone().into());
        let reasons = item.reasons.iter();
        let reasons = reasons.map(|reason| cx.text(&format!("agents.reason.{reason}")));
        let reasons: Vec<_> = reasons.collect();
        let note = item.note.iter().map(SharedString::from);
        let when = SharedString::from(cx.clock().long(item.created_at as i64));
        let under = [reasons.join(" \u{00b7} ").into()].into_iter().chain(note);
        let under = [when]
            .into_iter()
            .chain(under.filter(|text| !text.is_empty()));
        let mut back: Parts = vec![];
        if let Some(verdict) = &item.verdict {
            let tone = match verdict.as_str() {
                "good" => Tone::Good,
                "problem" => Tone::Bad,
                _ => Tone::Look,
            };
            let said = cx.text(&format!("agents.verdict.{verdict}"));
            back.push(state(said, tone, cx).into_any_element());
        }
        let id = item.id.clone();
        let delete = press("delete-feedback", "agents.learning.feedbackDelete", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let sure = (
                    cx.text("agents.own.deleteFeedback"),
                    cx.text("agents.own.deleteFeedback.lead"),
                    cx.text("agents.learning.feedbackDelete"),
                );
                let input = FeedbackDeleteInput { id: id.clone() };
                let said = "agents.learning.feedbackDeleted";
                board.sure(sure, true, said, window, cx, move |api| {
                    api.call::<FeedbackDelete>(&input)
                });
            }));
        back.push(delete.into_any_element());
        let row = line(Some(front("thumb_up", cx)), kind, under, back, cx);
        div()
            .id(SharedString::from(&item.id))
            .relative()
            .w_full()
            .child(row)
            .named(format!("feedback {}", item.id))
            .into_any_element()
    });
    let rows = lines(rows.collect(), cx);
    block.child(rows).into_any_element()
}

//! Apps, Releases: the organization's whole AI configuration in versions, each tried on recorded cases before it
//! applies, given to a part of the organization first, and taken back in one step.

mod act;

use super::{asked, chip, count_at, is_at, list_at, number_at, text_at, usable};
use crate::common::*;
use act::*;
use ows_api::{
    copilot::{FeedbackRequestCreate, FeedbackRequestCreateInput},
    models::{
        AssetEvaluate, AssetEvaluateInput, AssetList, AssetListInput, AssetPromote,
        AssetPromoteInput, AssetRegister, AssetRegisterInput, AssetRetire, AssetRetireInput,
        ConnectionList, ConnectionListInput, ModelList, ModelListInput, ReleaseAbEvaluate,
        ReleaseAbEvaluateInput, ReleaseDiff, ReleaseDiffInput, ReleaseGuardrailsCheck,
        ReleaseGuardrailsCheckInput, ReleaseList, ReleaseListInput, ReleasePromote,
        ReleasePromoteInput, ReleasePropose, ReleaseProposeInput, ReleaseReplay,
        ReleaseReplayInput, ReleaseReplayOutput as Trial, ReleaseRollback, ReleaseRollbackInput,
        ReleaseRollout, ReleaseRolloutInput, release_propose::Changes, release_rollout::Guardrails,
    },
};
use serde_json::json;

const DAY: i64 = 86_400_000;

pub struct Releases;
pub struct Read {
    releases: Vec<Value>,
    replays: Vec<Value>,
    rollouts: Vec<Value>,
    assets: Vec<Value>,
    models: Vec<Choice>,
}
impl Made for Releases {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

/// What a trial on recorded cases came to.
pub fn outcome(trial: &Value, cx: &App) -> SharedString {
    if !is_at(trial, "/passed") {
        let failed = list_at(trial, "/failingCases").len() as i64;
        let given = [("failed", failed.into())];
        return cx.text_with("admin.models.releases.replayFailed", &given);
    }
    let accuracy = number_at(trial, "/scores/overallCandidateAccuracy").unwrap_or_default();
    let given = [
        ("acc", ((accuracy * 100.).round() as i64).into()),
        (
            "intercepted",
            count_at(trial, "/scores/interceptedSideEffects").into(),
        ),
    ];
    cx.text_with("admin.models.releases.replayPassed", &given)
}
/// What a trial would cost, and what is left of the budget for trials.
fn estimate(trial: &Trial, cx: &App) -> SharedString {
    let money = |amount: f64| format!("${amount:.4}");
    let given = [
        ("cost", money(trial.budget_estimate_usd).into()),
        ("total", trial.case_count.into()),
        (
            "captured",
            trial.captured_cases_count.unwrap_or_default().into(),
        ),
        (
            "simulated",
            trial.simulated_cases_count.unwrap_or_default().into(),
        ),
    ];
    let said = cx.text_with("admin.models.releases.budgetPreview", &given);
    let Some(limit) = trial.replay_budget_limit_usd else {
        return said;
    };
    let given = [
        (
            "spent",
            money(trial.replay_budget_spent_usd.unwrap_or_default()).into(),
        ),
        ("limit", money(limit).into()),
        (
            "remaining",
            money(trial.replay_budget_remaining_usd.unwrap_or_default()).into(),
        ),
    ];
    let left = cx.text_with("admin.models.releases.replayBudgetCapNote", &given);
    format!("{said} {left}").into()
}
fn release_name(release: &Value) -> String {
    format!(
        "v{} \u{b7} {}",
        count_at(release, "/versionNumber"),
        text_at(release, "/name")
    )
}
fn chosen_releases<'a>(releases: impl Iterator<Item = &'a Value>) -> Vec<Choice> {
    let releases = releases
        .map(|release| Choice::from((text_at(release, "/id").to_owned(), release_name(release))));
    releases.collect()
}

impl Sheet for Releases {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            let all = api.call::<ReleaseList>(&ReleaseListInput::default())?;
            let assets = super::or_nothing(api.call::<AssetList>(&AssetListInput::default()))?;
            let models = super::or_nothing(api.call::<ModelList>(&ModelListInput::default()))?;
            let connections =
                super::or_nothing(api.call::<ConnectionList>(&ConnectionListInput {}))?;
            Ok(Read {
                releases: all.releases,
                replays: all.replays,
                rollouts: all.rollouts,
                assets: assets.assets,
                models: usable(&models, &connections, "chat", &[]),
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.models.releases")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.models.releases.lead"))
    }
    fn actions(_: &Board<Self>, read: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        let mut actions = Vec::new();
        if read.releases.len() > 1 {
            actions.push(also(
                "compare",
                "admin.models.releases.diffTitle",
                cx,
                compare,
            ));
        }
        actions.push(first(
            "propose",
            "admin.models.releases.propose",
            cx,
            propose,
        ));
        actions
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![draw_releases(board, read, cx)];
        parts.extend(draw_failed(read, cx));
        parts.push(draw_rollouts(board, read, cx));
        parts.push(draw_assets(board, read, cx));
        Body::Parts(parts)
    }
}
fn draw_releases(
    board: &Board<Releases>,
    read: &Read,
    cx: &mut Context<Board<Releases>>,
) -> AnyElement {
    let part = block(cx.text("admin.models.releases.listTitle"), None, vec![], cx);
    if read.releases.is_empty() {
        let none = quiet(cx.text("admin.models.releases.none"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read.releases.iter().map(|release| {
        let id = text_at(release, "/id").to_owned();
        let status = text_at(release, "/status");
        let mut replays = read.replays.iter();
        let replay = replays.find(|one| text_at(one, "/releaseId") == id);
        let mut under = vec![SharedString::from(
            text_at(release, "/description").to_owned(),
        )];
        under.extend(replay.map(|replay| trial_in_short(replay, cx)));
        let mut back = vec![chip(status, cx)];
        for (name, icon, label, only_cost) in [
            (
                "cost",
                "payments",
                "admin.models.releases.previewReplay",
                true,
            ),
            (
                "try",
                "play_arrow",
                "admin.models.releases.runReplay",
                false,
            ),
        ] {
            let release = id.clone();
            let name = format!("{name} {id}");
            back.push(tool(
                name,
                icon,
                label,
                board,
                cx,
                move |board, window, cx| {
                    try_out(board, &release, only_cost, window, cx);
                },
            ));
        }
        if matches!(status, "replay_passed" | "rolling_out") {
            let release = release.clone();
            let label = "admin.models.releases.promote";
            let name = format!("promote {id}");
            back.push(tool(
                name,
                "publish",
                label,
                board,
                cx,
                move |board, window, cx| {
                    promote(board, &release, window, cx);
                },
            ));
        }
        if matches!(status, "active" | "rolling_out") {
            let (release, name) = (id.clone(), release_name(release));
            let label = "admin.models.releases.rollback";
            let button = format!("back {id}");
            back.push(tool(
                button,
                "undo",
                label,
                board,
                cx,
                move |board, window, cx| {
                    roll_back(board, &release, name.clone(), window, cx);
                },
            ));
        }
        line(None, release_name(release), under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn trial_in_short(replay: &Value, cx: &App) -> SharedString {
    let accuracy = number_at(replay, "/scores/overallCandidateAccuracy").unwrap_or_default();
    let given = [
        ("acc", ((accuracy * 100.).round() as i64).into()),
        ("count", count_at(replay, "/caseCount").into()),
    ];
    let id = if is_at(replay, "/passed") {
        "admin.models.releases.replayPassedSummary"
    } else {
        "admin.models.releases.replayFailedSummary"
    };
    let score = cx.text("admin.models.releases.replayScore");
    format!("{score}: {}", cx.text_with(id, &given)).into()
}
/// The cases the last trial that failed got wrong.
fn draw_failed(read: &Read, cx: &App) -> Option<AnyElement> {
    let mut replays = read.replays.iter();
    let failed =
        replays.find(|one| !is_at(one, "/passed") && !list_at(one, "/failingCases").is_empty())?;
    let cases = list_at(failed, "/failingCases").iter().take(5).map(|case| {
        let title = format!(
            "{} ({})",
            text_at(case, "/caseId"),
            text_at(case, "/processSlug")
        );
        let under = [
            SharedString::from(text_at(case, "/reason").to_owned()),
            text_at(case, "/diff").to_owned().into(),
        ];
        line(None, title, under, vec![], cx).into_any_element()
    });
    let title = cx.text("admin.models.releases.failingCases");
    let part = block(title, None, vec![], cx).child(lines(cases.collect(), cx));
    Some(part.into_any_element())
}
fn draw_rollouts(
    board: &Board<Releases>,
    read: &Read,
    cx: &mut Context<Board<Releases>>,
) -> AnyElement {
    let actions = vec![
        also(
            "guards",
            "admin.models.releases.checkGuardrails",
            cx,
            check_guards,
        ),
        also(
            "roll-out",
            "admin.models.releases.startRollout",
            cx,
            roll_out,
        ),
    ];
    let title = cx.text("admin.models.releases.rolloutTitle");
    let lead = cx.text("admin.models.releases.smallOrgProcessNote");
    let part = block(title, Some(lead), actions, cx);
    if read.rollouts.is_empty() {
        let none = quiet(cx.text("admin.releases.noRollouts"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read
        .rollouts
        .iter()
        .map(|rollout| draw_rollout(board, rollout, read, cx));
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn draw_rollout(
    board: &Board<Releases>,
    rollout: &Value,
    read: &Read,
    cx: &mut Context<Board<Releases>>,
) -> AnyElement {
    let (id, status) = (
        text_at(rollout, "/id").to_owned(),
        text_at(rollout, "/status"),
    );
    let of = text_at(rollout, "/releaseId").to_owned();
    let release = read
        .releases
        .iter()
        .find(|one| text_at(one, "/id") == of)
        .cloned();
    let name = release
        .as_ref()
        .map(release_name)
        .unwrap_or_else(|| of.clone());
    let department = text_at(rollout, "/mode") == "department";
    let mode = cx.text(if department {
        "admin.models.releases.modeDept"
    } else {
        "admin.models.releases.modeAb"
    });
    let departments = list_at(rollout, "/departmentIds")
        .iter()
        .filter_map(Value::as_str);
    let departments: Vec<_> = departments.map(str::to_owned).collect();
    let names = departments.iter().map(|id| Known::department(id, cx));
    let names = names.collect::<Vec<_>>().join(", ");
    let least = number_at(rollout, "/abConfig/minSampleSizePerArm").map(|least| {
        with(
            "admin.models.releases.abMinSamplePerArm",
            "count",
            (least as i64).to_string(),
            cx,
        )
    });
    let mut under = vec![mode, names.into()];
    under.extend(least.filter(|_| !department));
    under.push(text_at(rollout, "/breachReason").to_owned().into());
    let mut back = vec![chip(status, cx)];
    if !department {
        let (rollout, label) = (id.clone(), "admin.models.releases.evaluateAb");
        let name = format!("winner {id}");
        back.push(tool(
            name,
            "balance",
            label,
            board,
            cx,
            move |board, window, cx| {
                let input = ReleaseAbEvaluateInput {
                    rollout_id: rollout.clone(),
                    ..Default::default()
                };
                let work = move |api: &Api| api.call::<ReleaseAbEvaluate>(&input);
                board.act_then(window, cx, work, |_, answer, window, cx| {
                    let title = cx.text("admin.models.releases.evaluateAb");
                    let said = format!("{}: {}", answer.winner, answer.reason);
                    tell(title, 520., move |_, _| words(said.clone()), window, cx);
                });
            },
        ));
    }
    if status == "active" {
        if let Some(release) = release.filter(|_| !departments.is_empty()) {
            let label = "admin.models.releases.startFeedbackRequest";
            let name = format!("feedback {id}");
            back.push(tool(
                name,
                "feedback",
                label,
                board,
                cx,
                move |board, window, cx| {
                    ask_feedback(board, &release, departments.clone(), window, cx);
                },
            ));
        }
        let (release, called) = (of, name.clone());
        let label = "admin.models.releases.rollback";
        let button = format!("stop {id}");
        back.push(tool(
            button,
            "undo",
            label,
            board,
            cx,
            move |board, window, cx| {
                roll_back(board, &release, called.clone(), window, cx);
            },
        ));
    }
    line(None, name, under, back, cx).into_any_element()
}
fn draw_assets(
    board: &Board<Releases>,
    read: &Read,
    cx: &mut Context<Board<Releases>>,
) -> AnyElement {
    let label = "admin.models.releases.registerAsset";
    let actions = vec![also("register", label, cx, register)];
    let title = cx.text("admin.models.releases.assetsTitle");
    let part = block(title, None, actions, cx);
    if read.assets.is_empty() {
        let none = quiet(cx.text("admin.releases.noAssets"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read.assets.iter().map(|asset| {
        let (id, status) = (text_at(asset, "/id").to_owned(), text_at(asset, "/status"));
        let (model, license) = (text_at(asset, "/baseModel"), text_at(asset, "/baseLicense"));
        let under = format!(
            "{model} \u{b7} {license} \u{b7} {}",
            text_at(asset, "/sensitivityLabelId")
        );
        let mut back = vec![chip(status, cx)];
        if status == "registered" {
            let asset = id.clone();
            let label = "admin.models.releases.assetEvaluate";
            let name = format!("evaluated {id}");
            back.push(tool(
                name,
                "check",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let input = AssetEvaluateInput {
                        id: asset.clone(),
                        passed: true,
                        ..Default::default()
                    };
                    board.act("ui.saved", window, cx, move |api| {
                        api.call::<AssetEvaluate>(&input)
                    });
                },
            ));
        }
        if status == "evaluated" {
            let asset = id.clone();
            let label = "admin.models.releases.assetPromote";
            let name = format!("promote {id}");
            back.push(tool(
                name,
                "publish",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let input = AssetPromoteInput { id: asset.clone() };
                    board.act("ui.saved", window, cx, move |api| {
                        api.call::<AssetPromote>(&input)
                    });
                },
            ));
        }
        if status != "retired" {
            let (id, name) = (id.clone(), text_at(asset, "/name").to_owned());
            let label = "admin.models.releases.assetRetire";
            let button = format!("retire {id}");
            back.push(tool(
                button,
                "archive",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let words = (
                        with("admin.releases.retireTitle", "name", name.clone(), cx),
                        cx.text("admin.releases.retireLead"),
                        cx.text("admin.models.releases.assetRetire"),
                    );
                    let input = AssetRetireInput { id: id.clone() };
                    board.sure(words, true, "ui.saved", window, cx, move |api| {
                        api.call::<AssetRetire>(&input)
                    });
                },
            ));
        }
        let name = text_at(asset, "/name").to_owned();
        line(None, name, [under.into()], back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}

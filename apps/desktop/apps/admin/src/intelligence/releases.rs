//! Apps, Releases: the organization's whole AI configuration in versions, each tried on recorded cases before it
//! applies, given to a part of the organization first, and taken back in one step.

use super::{asked, chip, count_at, is_at, list_at, number_at, text_at, usable};
use crate::common::*;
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

fn propose(board: &mut Board<Releases>, window: &mut Window, cx: &mut Context<Board<Releases>>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let keep = cx.text("admin.models.releases.keepCurrent");
    let mut models = vec![Choice::from((String::new(), keep))];
    models.extend(read.models.iter().cloned());
    let form = Form::new(window, cx, |form| {
        let hint = form.app().text("admin.models.releases.namePlaceholder");
        form.line("name", "admin.models.releases.name", "")
            .needed()
            .hint(hint)
            .line("about", "admin.models.releases.description", "")
            .pick("model", "admin.models.releases.roleOverride", "", models)
            .line("key", "admin.models.releases.promptKey", "")
            .hint("expense_pre_review")
            .lines("prompt", "admin.models.releases.promptValue", "");
    });
    let title = "admin.models.releases.proposeTitle";
    let ask = asking(title, "admin.models.releases.propose", cx).width(560.);
    let work = |api: &Api, given: &Given| {
        let model = asked(&given.text("model"));
        let prompt = given.some("key").zip(given.some("prompt"));
        let changes = Changes {
            roles: model.map(|model| json!({ "chat": { "model": model } })),
            prompts: prompt.map(|(key, prompt)| json!({ key: prompt })),
            ..Default::default()
        };
        let any = changes.roles.is_some() || changes.prompts.is_some();
        let proposed = api.call::<ReleasePropose>(&ReleaseProposeInput {
            name: given.text("name"),
            description: given.some("about"),
            changes: any.then_some(changes),
            ..Default::default()
        })?;
        Ok(proposed.release)
    };
    board.ask_then(ask, form, window, cx, work, |_, release, window, cx| {
        let version = count_at(&release, "/versionNumber").to_string();
        let said = with("admin.models.releases.proposed", "version", version, cx);
        toast(said, window, cx);
    });
}
fn try_out(
    board: &mut Board<Releases>,
    release: &str,
    only_cost: bool,
    window: &mut Window,
    cx: &mut Context<Board<Releases>>,
) {
    let input = ReleaseReplayInput {
        release_id: release.to_owned(),
        preview_only: only_cost.then_some(true),
        ..Default::default()
    };
    let work = move |api: &Api| api.call::<ReleaseReplay>(&input);
    board.act_then(window, cx, work, move |board, trial, window, cx| {
        let said = match trial.replay.as_ref().filter(|_| !only_cost) {
            Some(trial) => outcome(trial, cx),
            None => estimate(&trial, cx),
        };
        let title = cx.text(if only_cost {
            "admin.models.releases.previewReplay"
        } else {
            "admin.models.releases.runReplay"
        });
        tell(title, 520., move |_, _| words(said.clone()), window, cx);
        board.touched(cx);
    });
}
fn promote(
    board: &mut Board<Releases>,
    release: &Value,
    window: &mut Window,
    cx: &mut Context<Board<Releases>>,
) {
    let name = release_name(release);
    let words = (
        with("admin.releases.promoteTitle", "name", name, cx),
        cx.text("admin.releases.promoteLead"),
        cx.text("admin.models.releases.promote"),
    );
    let input = ReleasePromoteInput {
        release_id: text_at(release, "/id").to_owned(),
        resolved_feedback: None,
    };
    let said = "admin.models.releases.promoted";
    board.sure(words, false, said, window, cx, move |api| {
        api.call::<ReleasePromote>(&input)
    });
}
fn roll_back(
    board: &mut Board<Releases>,
    release: &str,
    name: String,
    window: &mut Window,
    cx: &mut Context<Board<Releases>>,
) {
    let words = (
        with("admin.releases.rollBackTitle", "name", name, cx),
        cx.text("admin.releases.rollBackLead"),
        cx.text("admin.models.releases.rollback"),
    );
    let input = ReleaseRollbackInput {
        release_id: release.to_owned(),
        ..Default::default()
    };
    let said = "admin.models.releases.rolledBack";
    board.sure(words, true, said, window, cx, move |api| {
        api.call::<ReleaseRollback>(&input)
    });
}
fn compare(board: &mut Board<Releases>, window: &mut Window, cx: &mut Context<Board<Releases>>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let releases = chosen_releases(read.releases.iter());
    let newest = |at: usize| {
        let release = read.releases.get(at);
        release
            .map(|one| text_at(one, "/id").to_owned())
            .unwrap_or_default()
    };
    let (candidate, baseline) = (newest(0), newest(1));
    let form = Form::new(window, cx, |form| {
        let label = "admin.models.releases.baseline";
        form.pick("baseline", label, &baseline, releases.clone())
            .needed()
            .pick(
                "candidate",
                "admin.models.releases.candidate",
                &candidate,
                releases,
            )
            .needed();
    });
    let title = "admin.models.releases.diffTitle";
    let ask = asking(title, "admin.models.releases.compare", cx);
    let work = |api: &Api, given: &Given| {
        let changes = api.call::<ReleaseDiff>(&ReleaseDiffInput {
            baseline_id: given.text("baseline"),
            candidate_id: given.text("candidate"),
        })?;
        Ok(changes.changes)
    };
    board.ask_then(ask, form, window, cx, work, |_, changes, window, cx| {
        let title = cx.text("admin.models.releases.diffTitle");
        tell(
            title,
            640.,
            move |_, cx| draw_changes(&changes, cx),
            window,
            cx,
        );
    });
}
/// Each thing that differs between two versions: what it is, and its value before and after.
fn draw_changes(changes: &[Value], cx: &App) -> AnyElement {
    if changes.is_empty() {
        return words(cx.text("admin.models.releases.noDiff"));
    }
    let written = |value: Option<&Value>| match value {
        None | Some(Value::Null) => "\u{2014}".to_owned(),
        Some(Value::String(words)) => words.clone(),
        Some(value) => value.to_string(),
    };
    let rows = changes.iter().map(|change| {
        let (section, key) = (text_at(change, "/section"), text_at(change, "/key"));
        vec![
            words(format!("{section} \u{b7} {key}")),
            words(written(change.get("before"))),
            words(written(change.get("after"))),
        ]
    });
    let columns = [
        ("admin.releases.what", None),
        ("admin.models.releases.baseline", None),
        ("admin.models.releases.candidate", None),
    ];
    table(heads(&columns, cx), rows.collect(), cx).into_any_element()
}
/// What stops a rollout by itself: the field, its text, and where the measure goes.
type Guard = (&'static str, &'static str);
const GUARDS: [Guard; 13] = [
    ("yield", "admin.models.releases.minYield"),
    ("cycle", "admin.models.releases.maxCycleMs"),
    ("overdue", "admin.models.releases.maxOverdue"),
    ("cost", "admin.models.releases.maxCostPerCase"),
    ("satisfaction", "admin.models.releases.minSatisfaction"),
    ("cases", "admin.models.releases.minCasesPerPersonWeek"),
    ("alerts", "admin.models.releases.maxAttentionP0"),
    ("discard", "admin.models.releases.maxDiscardRate"),
    ("decision", "admin.models.releases.maxTimeToDecisionMs"),
    ("confirm", "admin.models.releases.minCardConfirmRate"),
    ("escalation", "admin.models.releases.maxEscalationRate"),
    ("opened", "admin.models.releases.minDetailOpenRate"),
    ("bad", "admin.models.releases.maxBadFeedbackRate"),
];
fn guards(given: &Given) -> Guardrails {
    let whole = |name: &str| given.number(name).map(|value| value.round() as i64);
    Guardrails {
        process_slug: given.some("process"),
        min_first_pass_yield: given.number("yield"),
        max_cycle_time_ms: whole("cycle"),
        max_overdue_share: given.number("overdue"),
        max_cost_per_case_usd: given.number("cost"),
        min_satisfaction_score: given.number("satisfaction"),
        min_cases_per_person_per_week: given.number("cases"),
        max_attention_p0per_person_per_day: given.number("alerts"),
        max_discard_rate: given.number("discard"),
        max_time_to_decision_ms: whole("decision"),
        min_card_confirm_rate: given.number("confirm"),
        max_escalation_rate: given.number("escalation"),
        min_detail_open_rate: given.number("opened"),
        max_bad_feedback_rate: given
            .number("bad")
            .map(|share| (share / 100.).clamp(0., 1.)),
    }
}
fn roll_out(board: &mut Board<Releases>, window: &mut Window, cx: &mut Context<Board<Releases>>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let passed = read
        .releases
        .iter()
        .filter(|release| matches!(text_at(release, "/status"), "replay_passed" | "rolling_out"));
    let releases = chosen_releases(passed);
    if releases.is_empty() {
        return toast(cx.text("admin.releases.nonePassed"), window, cx);
    }
    let one = releases[0].value.clone();
    let departments = Known::of(cx).departments.clone();
    let modes = vec![
        Choice::from(("department", cx.text("admin.models.releases.modeDept"))),
        Choice::from(("ab", cx.text("admin.models.releases.modeAb"))),
    ];
    let form = Form::new(window, cx, |form| {
        form.note("admin.models.releases.smallOrgProcessNote")
            .pick(
                "release",
                "admin.models.releases.selectRelease",
                &one,
                releases,
            )
            .needed()
            .one("mode", "admin.models.releases.mode", "department", modes)
            .pick(
                "department",
                "admin.models.learning.department",
                "",
                departments,
            )
            .needed()
            .when("mode", &["department"])
            .heading("admin.releases.guards")
            .line(
                "process",
                "admin.models.releases.processSlug",
                "expense_pre_review",
            );
        for (field, label) in GUARDS {
            form.line(field, label, "");
        }
    });
    let title = "admin.models.releases.rolloutTitle";
    let ask = asking(title, "admin.models.releases.startRollout", cx).width(580.);
    let work = |api: &Api, given: &Given| {
        let mode = given.text("mode");
        let department = given.some("department").filter(|_| mode == "department");
        api.call::<ReleaseRollout>(&ReleaseRolloutInput {
            release_id: given.text("release"),
            mode,
            department_ids: department.map(|department| vec![department]),
            guardrails: Some(guards(given)),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, started, window, cx| {
        toast(cx.text("admin.models.releases.rolloutStarted"), window, cx);
        let offer = started.feedback_request_offer.unwrap_or_default();
        let departments = offer.target_departments.unwrap_or_default();
        if offer.eligible == Some(true) && !departments.is_empty() {
            ask_feedback(board, &started.release, departments, window, cx);
        }
    });
}
/// Asks the people of the departments that have a release first what they think of it, after that was agreed to.
fn ask_feedback(
    board: &mut Board<Releases>,
    release: &Value,
    departments: Vec<String>,
    window: &mut Window,
    cx: &mut Context<Board<Releases>>,
) {
    let name = text_at(release, "/name").to_owned();
    let words = (
        cx.text("admin.releases.feedbackTitle"),
        with(
            "admin.models.releases.feedbackOfferLead",
            "release",
            name.clone(),
            cx,
        ),
        cx.text("admin.releases.feedbackAsk"),
    );
    let input = FeedbackRequestCreateInput {
        asker_label: cx.text("admin.models.releases.feedbackDefaultAsker").into(),
        target_kind: "release_rollout".into(),
        target_id: text_at(release, "/id").to_owned(),
        target_label: name,
        target_departments: Some(departments),
        ends_at: (cx.clock().now().timestamp().as_millisecond() + 7 * DAY) as f64,
        max_per_person: Some(3),
        ..Default::default()
    };
    let said = "admin.models.releases.feedbackRequestStarted";
    board.sure(words, false, said, window, cx, move |api| {
        api.call::<FeedbackRequestCreate>(&input)
    });
}
fn check_guards(
    board: &mut Board<Releases>,
    window: &mut Window,
    cx: &mut Context<Board<Releases>>,
) {
    let work =
        |api: &Api| api.call::<ReleaseGuardrailsCheck>(&ReleaseGuardrailsCheckInput::default());
    board.act_then(window, cx, work, |board, checked, window, cx| {
        let said = if checked.breached > 0 {
            let given = [("count", checked.breached.into())];
            cx.text_with("admin.models.releases.guardrailsBreached", &given)
        } else {
            cx.text("admin.models.releases.guardrailsOk")
        };
        toast(said, window, cx);
        board.touched(cx);
    });
}
fn register(board: &mut Board<Releases>, window: &mut Window, cx: &mut Context<Board<Releases>>) {
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.models.releases.assetName", "")
            .needed()
            .line("model", "admin.models.releases.assetBaseModel", "")
            .needed()
            .line("license", "admin.models.releases.assetLicense", "")
            .needed()
            .line("label", "admin.models.releases.assetSensitivity", "")
            .needed()
            .line("place", "admin.models.releases.assetEncryptedRef", "")
            .needed();
    });
    let label = "admin.models.releases.registerAsset";
    let said = "admin.models.releases.assetRegistered";
    board.ask(
        asking(label, label, cx),
        form,
        said,
        window,
        cx,
        |api, given| {
            api.call::<AssetRegister>(&AssetRegisterInput {
                name: given.text("name"),
                base_model: given.text("model"),
                base_license: given.text("license"),
                sensitivity_label_id: given.text("label"),
                encrypted_ref: given.text("place"),
            })
        },
    );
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

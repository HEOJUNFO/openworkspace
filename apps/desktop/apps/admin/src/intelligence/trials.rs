//! Learning data, Trials: a candidate held against the model a use has, and given to a part of the organization.

use super::{
    asked, chip, count_at,
    datasets::release_name,
    key_of,
    learning::{Learning, Read, department},
    number_at,
};
use crate::common::*;
use ows_api::models::{
    LearningEvaluationRun, LearningEvaluationRunInput, LearningRolloutCreate,
    LearningRolloutCreateInput, LearningRolloutRollback, LearningRolloutRollbackInput,
    LearningRolloutUpdate, LearningRolloutUpdateInput, learning_rollout_list::Rollout,
};

type Page = Board<Learning>;

fn uses(read: &Read) -> Vec<Choice> {
    let uses = read.uses.iter();
    let uses =
        uses.map(|one| Choice::from((one.id.clone(), one.label.clone())).with(one.id.clone()));
    uses.collect()
}
fn models(read: &Read) -> Vec<Choice> {
    let models = read.models.iter().filter(|model| model.enabled);
    let models = models.map(|model| {
        let name = format!("{} / {}", model.connection_name, model.name);
        Choice::from((super::key(&model.connection, &model.model), name))
    });
    models.collect()
}
/// A trial needs a use, a model to try and, for an evaluation, samples to try it on: what is missing is said instead.
fn lacking(words: &str, window: &mut Window, cx: &mut App) {
    toast(cx.text(words), window, cx);
}
pub fn evaluate(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let (uses, models) = (uses(read), models(read));
    let releases = read.releases.iter();
    let releases = releases.map(|one| Choice::from((one.id.clone(), release_name(one))));
    let releases: Vec<_> = releases.collect();
    if releases.is_empty() {
        return lacking("admin.models.learning.noReleases", window, cx);
    }
    if models.is_empty() {
        return lacking("admin.models.models.none", window, cx);
    }
    let form = Form::new(window, cx, |form| {
        let hint = form.app().text("admin.models.learning.evalNamePlaceholder");
        form.line("name", "admin.models.learning.evalName", "")
            .hint(hint)
            .pick("release", "admin.models.learning.releaseCol", "", releases)
            .needed()
            .pick("use", "admin.models.learning.useId", "", uses)
            .needed()
            .pick("model", "admin.models.learning.candidateModel", "", models)
            .needed();
    });
    let label = "admin.models.learning.runEval";
    let said = "admin.models.learning.evalCompleted";
    let ask = asking(label, label, cx).width(560.);
    board.ask(ask, form, said, window, cx, |api, given| {
        let use_id = given.text("use");
        api.call::<LearningEvaluationRun>(&LearningEvaluationRunInput {
            name: given.some("name").unwrap_or_else(|| use_id.clone()),
            release_id: given.text("release"),
            use_id,
            candidate_model: asked(&given.text("model")).unwrap_or_default(),
            baseline_model: None,
        })
    });
}
pub fn roll_out(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let (uses, models) = (uses(read), models(read));
    if models.is_empty() {
        return lacking("admin.models.models.none", window, cx);
    }
    let everyone = cx.text("admin.models.learning.allDepartments");
    let mut departments = vec![Choice::from((String::new(), everyone))];
    departments.extend(Known::of(cx).departments.iter().cloned());
    let form = Form::new(window, cx, |form| {
        form.pick("use", "admin.models.learning.useId", "", uses)
            .needed()
            .pick("model", "admin.models.learning.candidateModel", "", models)
            .needed()
            .pick(
                "department",
                "admin.models.learning.department",
                "",
                departments,
            )
            .number("share", "admin.models.learning.rolloutPercentage", Some(10))
            .needed();
    });
    let label = "admin.models.learning.createRollout";
    let said = "admin.models.learning.rolloutCreated";
    let ask = asking(label, label, cx).width(560.);
    board.ask(ask, form, said, window, cx, |api, given| {
        api.call::<LearningRolloutCreate>(&LearningRolloutCreateInput {
            use_id: given.text("use"),
            department_id: given.some("department"),
            candidate_model: asked(&given.text("model")).unwrap_or_default(),
            baseline_model: None,
            evaluation_id: None,
            percentage: given.whole("share").unwrap_or(10).clamp(0, 100),
        })
    });
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    vec![
        draw_evaluations(read, cx),
        draw_rollouts(board, &read.rollouts, cx),
    ]
}
fn draw_evaluations(read: &Read, cx: &App) -> AnyElement {
    let title = cx.text("admin.models.learning.evalRolloutTitle");
    let part = block(title, None, vec![], cx);
    if read.evaluations.is_empty() {
        let none = quiet(cx.text("admin.learning.noEvaluations"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read.evaluations.iter().map(|one| {
        let (candidate, baseline) = (&one.candidate_model.model, &one.baseline_model.model);
        let mut under = vec![SharedString::from(format!("{candidate} / {baseline}"))];
        under.push(one.use_id.clone().into());
        if let Some(metrics) = &one.metrics {
            let share =
                |place: &str| (number_at(metrics, place).unwrap_or_default() * 100.).round() as i64;
            let given = [
                ("candScore", share("/candidateAvgScore").into()),
                ("baseScore", share("/baselineAvgScore").into()),
                ("wins", count_at(metrics, "/candidateWins").into()),
                ("total", count_at(metrics, "/totalItems").into()),
            ];
            under.push(cx.text_with("admin.models.learning.evalSummary", &given));
        }
        under.extend(one.error.clone().map(SharedString::from));
        line(
            None,
            one.name.clone(),
            under,
            vec![chip(&one.status, cx)],
            cx,
        )
        .into_any_element()
    });
    part.child(lines(rows.collect(), cx)).into_any_element()
}
fn draw_rollouts(board: &Page, rollouts: &[Rollout], cx: &mut Context<Page>) -> AnyElement {
    let title = cx.text("admin.models.learning.rolloutsTitle");
    let part = block(title, None, vec![], cx);
    if rollouts.is_empty() {
        let none = quiet(cx.text("admin.releases.noRollouts"), cx);
        return part.child(none).into_any_element();
    }
    let rows = rollouts.iter().map(|rollout| {
        let whom = department(rollout.department_id.as_deref(), cx);
        let share = cx.text("admin.models.learning.rolloutPercentage");
        let model = key_of(&rollout.candidate_model);
        let under = [
            SharedString::from(model),
            format!("{whom} \u{b7} {share}: {}", rollout.percentage).into(),
        ];
        let mut back = vec![chip(&rollout.status, cx)];
        if rollout.status == "active" {
            let one = rollout.clone();
            let label = "admin.models.learning.updateRollout";
            let name = format!("share {}", rollout.id);
            back.push(tool(
                name,
                "edit",
                label,
                board,
                cx,
                move |board, window, cx| {
                    change_share(board, &one, window, cx);
                },
            ));
            let one = rollout.clone();
            let label = "admin.models.learning.rollback";
            let name = format!("back {}", rollout.id);
            back.push(tool(
                name,
                "undo",
                label,
                board,
                cx,
                move |board, window, cx| {
                    roll_back(board, &one, window, cx);
                },
            ));
        }
        line(None, rollout.use_id.clone(), under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn change_share(board: &mut Page, rollout: &Rollout, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        form.number(
            "share",
            "admin.models.learning.rolloutPercentage",
            Some(rollout.percentage),
        )
        .needed();
    });
    let ask = Ask::new(
        rollout.use_id.clone(),
        cx.text("admin.models.learning.updateRollout"),
    );
    let id = rollout.id.clone();
    let work = move |api: &Api, given: &Given| {
        api.call::<LearningRolloutUpdate>(&LearningRolloutUpdateInput {
            id: id.clone(),
            percentage: given.whole("share").unwrap_or_default().clamp(0, 100),
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, rollout, window, cx| {
        let given = [("percentage", rollout.percentage.into())];
        toast(
            cx.text_with("admin.models.learning.rolloutUpdated", &given),
            window,
            cx,
        );
    });
}
fn roll_back(board: &mut Page, rollout: &Rollout, window: &mut Window, cx: &mut Context<Page>) {
    let words = (
        with(
            "admin.learning.rollBackTitle",
            "name",
            rollout.use_id.clone(),
            cx,
        ),
        cx.text("admin.learning.rollBackLead"),
        cx.text("admin.models.learning.rollback"),
    );
    let input = LearningRolloutRollbackInput {
        id: rollout.id.clone(),
    };
    let said = "admin.models.learning.rolloutRolledBack";
    board.sure(words, true, said, window, cx, move |api| {
        api.call::<LearningRolloutRollback>(&input)
    });
}

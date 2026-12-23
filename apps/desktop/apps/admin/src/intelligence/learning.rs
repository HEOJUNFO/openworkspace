//! Apps, Learning data: what the organization keeps of its work with AI, under which policy, what people think of the
//! answers, and the data sets that are made of it, looked through by a person before they leave.

use super::{
    chip, count_at, datasets, is_at, number_at, opinions, or_nothing, percent, text_at, trials,
};
use crate::common::*;
use ows_api::{
    copilot::{
        FeedbackCandidatesList, FeedbackCandidatesListInput, FeedbackRequestList,
        FeedbackRequestListInput, FeedbackStats, FeedbackStatsInput,
        FeedbackStatsOutput as Opinions, feedback_candidates_list::Candidate,
        feedback_request_list::Request,
    },
    models::{
        ConnectionList, ConnectionListInput, LearningConsentList, LearningConsentListInput,
        LearningDatasetList, LearningDatasetListInput, LearningErasureList,
        LearningErasureListInput, LearningEvaluationList, LearningEvaluationListInput,
        LearningExportList, LearningExportListInput, LearningPolicyList, LearningPolicyListInput,
        LearningPolicySet, LearningPolicySetInput, LearningProposalsDecide,
        LearningProposalsDecideInput, LearningProposalsList, LearningProposalsListInput,
        LearningProposalsScan, LearningProposalsScanInput, LearningReadinessList,
        LearningReadinessListInput, LearningReleaseList, LearningReleaseListInput,
        LearningRolloutList, LearningRolloutListInput, LearningStats, LearningStatsInput,
        LearningStatsOutput as Stats, ModelList, ModelListInput, UseList, UseListInput,
        connection_list::Connection, learning_dataset_list::Dataset,
        learning_erasure_list::Erasure, learning_evaluation_get::Evaluation,
        learning_export_get::Export, learning_policy_list::Policy, learning_release_get::Release,
        learning_rollout_list::Rollout, model_list::Model, use_list::Use,
    },
};

type Page = Board<Learning>;

pub struct Learning {
    /// The candidates for trials that are shown: those nobody decided on, or those that were.
    pub(super) shown: &'static str,
}
pub struct Read {
    policies: Vec<Policy>,
    notice: String,
    consents: Vec<Value>,
    proposals: Vec<Value>,
    readiness: Vec<Value>,
    erasures: Vec<Erasure>,
    stats: Stats,
    pub(super) opinions: Opinions,
    pub(super) requests: Vec<Request>,
    pub(super) candidates: Vec<Candidate>,
    pub(super) datasets: Vec<Dataset>,
    pub(super) releases: Vec<Release>,
    pub(super) exports: Vec<Export>,
    pub(super) evaluations: Vec<Evaluation>,
    pub(super) rollouts: Vec<Rollout>,
    pub(super) connections: Vec<Connection>,
    pub(super) models: Vec<Model>,
    pub(super) uses: Vec<Use>,
}
impl Made for Learning {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self { shown: "offered" }
    }
}
/// A department by its name, and all of them where none is meant.
pub(super) fn department(id: Option<&str>, cx: &App) -> SharedString {
    match id.filter(|id| !id.is_empty() && *id != "*") {
        Some(id) => Known::department(id, cx),
        None => cx.text("admin.models.learning.allDepartments"),
    }
}
/// Too few people to say anything of them.
pub(super) fn too_few(least: i64, cx: &App) -> SharedString {
    let given = [("count", least.into())];
    cx.text_with("admin.models.learning.fewerThanPeople", &given)
}

impl Sheet for Learning {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["models.", "copilot.feedback"];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        let shown = self.shown.to_owned();
        reading(move |api| {
            let policies = api.call::<LearningPolicyList>(&LearningPolicyListInput {})?;
            let proposals = LearningProposalsListInput {
                target_scope: Some("organization".into()),
                ..Default::default()
            };
            let candidates = FeedbackCandidatesListInput {
                state: Some(shown),
                ..Default::default()
            };
            let stats = LearningStatsInput {
                by_department: Some(true),
                ..Default::default()
            };
            let opinions = api.call::<FeedbackStats>(&FeedbackStatsInput::default());
            let requests = api.call::<FeedbackRequestList>(&FeedbackRequestListInput::default());
            Ok(Read {
                policies: policies.policies,
                notice: policies.default_notice,
                consents: api
                    .call::<LearningConsentList>(&LearningConsentListInput {})?
                    .acknowledgments,
                proposals: api.call::<LearningProposalsList>(&proposals)?.proposals,
                readiness: api
                    .call::<LearningReadinessList>(&LearningReadinessListInput {})?
                    .cards,
                erasures: api
                    .call::<LearningErasureList>(&LearningErasureListInput::default())?
                    .erasures,
                stats: api.call::<LearningStats>(&stats)?,
                opinions: or_nothing(opinions)?,
                requests: or_nothing(requests)?.requests,
                candidates: or_nothing(api.call::<FeedbackCandidatesList>(&candidates))?.candidates,
                datasets: api
                    .call::<LearningDatasetList>(&LearningDatasetListInput {})?
                    .datasets,
                releases: api
                    .call::<LearningReleaseList>(&LearningReleaseListInput::default())?
                    .releases,
                exports: api
                    .call::<LearningExportList>(&LearningExportListInput::default())?
                    .exports,
                evaluations: api
                    .call::<LearningEvaluationList>(&LearningEvaluationListInput::default())?
                    .evaluations,
                rollouts: api
                    .call::<LearningRolloutList>(&LearningRolloutListInput::default())?
                    .rollouts,
                connections: or_nothing(api.call::<ConnectionList>(&ConnectionListInput {}))?,
                models: or_nothing(api.call::<ModelList>(&ModelListInput::default()))?,
                uses: or_nothing(api.call::<UseList>(&UseListInput {}))?.uses,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.models.learning")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("overview", "admin.learning.overview"),
            ("feedback", "admin.learning.feedback"),
            ("datasets", "admin.learning.datasets"),
            ("trials", "admin.learning.trials"),
        ]
    }
    fn actions(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
        match board.tab() {
            "feedback" => {
                let label = "admin.models.feedback.createRequest";
                vec![first("ask", label, cx, opinions::ask)]
            }
            "datasets" => {
                let label = "admin.models.learning.createDataset";
                vec![first("dataset", label, cx, datasets::create)]
            }
            "trials" => vec![
                also(
                    "roll-out",
                    "admin.models.learning.createRollout",
                    cx,
                    trials::roll_out,
                ),
                first(
                    "evaluate",
                    "admin.models.learning.runEval",
                    cx,
                    trials::evaluate,
                ),
            ],
            _ => vec![first(
                "policy",
                "admin.learning.setPolicy",
                cx,
                |board, window, cx| {
                    set_policy(board, None, window, cx);
                },
            )],
        }
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let parts = match board.tab() {
            "feedback" => opinions::draw(board, read, cx),
            "datasets" => datasets::draw(board, read, cx),
            "trials" => trials::draw(board, read, cx),
            _ => vec![
                lead("admin.models.learning.lead", cx),
                draw_stats(&read.stats, cx),
                draw_policies(board, read, cx),
                draw_proposals(board, read, cx),
                draw_readiness(&read.readiness, cx),
                draw_erasures(&read.erasures, cx),
            ],
        };
        Body::Parts(parts)
    }
}
fn draw_stats(stats: &Stats, cx: &App) -> AnyElement {
    let title = cx.text("admin.models.learning.overviewTitle");
    let part = block(
        title,
        Some(cx.text("admin.models.learning.overviewLead")),
        vec![],
        cx,
    );
    if stats.suppressed {
        let few = words(too_few(stats.minimum_group_size, cx));
        return part.child(few).into_any_element();
    }
    let share = |rate: Option<f64>| percent(rate.unwrap_or_default());
    let one =
        |label: &str, value: String| figure(cx.text(label), value, None, cx).into_any_element();
    let part = part.child(figures(vec![
        one(
            "admin.models.learning.headcount",
            stats.headcount.to_string(),
        ),
        one(
            "admin.models.learning.totalCaptures",
            stats.total_captures.unwrap_or_default().to_string(),
        ),
        one(
            "admin.models.learning.confirmRate",
            share(stats.acceptance_rate),
        ),
        one("admin.models.learning.editRate", share(stats.edit_rate)),
        one(
            "admin.models.learning.discardRate",
            share(stats.rejection_rate),
        ),
    ]));
    let departments = stats.by_department.iter().flatten();
    let rows = departments.map(|department| {
        if department.suppressed {
            let few = too_few(department.minimum_group_size, cx);
            return vec![words(department.department_name.clone()), words(few)];
        }
        let given = [
            ("name", department.department_name.clone().into()),
            ("count", department.headcount.into()),
        ];
        vec![
            words(cx.text_with("admin.models.learning.cohortPeople", &given)),
            words(department.total_captures.unwrap_or_default().to_string()),
            words(share(department.acceptance_rate)),
            words(share(department.edit_rate)),
            words(share(department.rejection_rate)),
        ]
    });
    let rows: Vec<_> = rows.collect();
    if rows.is_empty() {
        return part.into_any_element();
    }
    let columns = [
        ("admin.models.learning.department", None),
        ("admin.models.learning.totalCaptures", Some(140.)),
        ("admin.models.learning.confirmRate", Some(110.)),
        ("admin.models.learning.editRate", Some(110.)),
        ("admin.models.learning.discardRate", Some(110.)),
    ];
    part.child(table(heads(&columns, cx), rows, cx))
        .into_any_element()
}
fn draw_policies(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let title = cx.text("admin.models.learning.policyTitle");
    let notice = if read.notice.is_empty() {
        cx.text("admin.models.learning.policyLead")
    } else {
        read.notice.clone().into()
    };
    let rows = read.policies.iter().map(|policy| {
        let whom = if policy.scope_type == "organization" {
            cx.text("admin.models.learning.scopeOrg")
        } else {
            department(Some(&policy.scope_id), cx)
        };
        let on = |label: &str, on: bool| {
            let state = if on {
                "admin.models.learning.on"
            } else {
                "admin.models.learning.off"
            };
            format!("{}: {}", cx.text(label), cx.text(state))
        };
        let app = format!("{}: {}", cx.text("admin.models.learning.app"), policy.app);
        let captures = [
            app,
            on(
                "admin.models.learning.structureCaptureShort",
                policy.structure_capture,
            ),
            on(
                "admin.models.learning.contentCaptureShort",
                policy.content_capture,
            ),
        ];
        let now = policy.clone();
        let name = format!("policy {} {}", policy.scope_id, policy.app);
        let edit = tool(
            name,
            "edit",
            "admin.change",
            board,
            cx,
            move |board, window, cx| {
                set_policy(board, Some(&now), window, cx);
            },
        );
        let under = [
            SharedString::from(captures.join(" \u{b7} ")),
            policy.employee_notice.clone().unwrap_or_default().into(),
        ];
        line(None, whom, under, vec![edit], cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let mut part = block(title, Some(notice), vec![], cx);
    if rows.is_empty() {
        part = part.child(quiet(cx.text("admin.learning.noPolicies"), cx));
    } else {
        part = part.child(lines(rows, cx));
    }
    if !read.consents.is_empty() {
        let confirmed = read.consents.iter().map(|consent| {
            let whom = department(Some(text_at(consent, "/departmentId")), cx);
            format!("{whom} \u{b7} EU/APPI")
        });
        let confirmed = confirmed.collect::<Vec<_>>().join(", ");
        let title = cx.text("admin.models.learning.consentAcksTitle");
        part = part.child(quiet(format!("{title}: {confirmed}"), cx));
    }
    part.into_any_element()
}
fn set_policy(board: &mut Page, now: Option<&Policy>, window: &mut Window, cx: &mut Context<Page>) {
    let now = now.cloned().unwrap_or(Policy {
        scope_type: "organization".into(),
        app: "*".into(),
        structure_capture: true,
        ..Default::default()
    });
    let departments = Known::of(cx).departments.clone();
    let scopes = vec![
        Choice::from(("organization", cx.text("admin.models.learning.scopeOrg"))),
        Choice::from(("department", cx.text("admin.models.learning.scopeDept"))),
    ];
    let form = Form::new(window, cx, |form| {
        form.one(
            "scope",
            "admin.models.learning.scope",
            &now.scope_type,
            scopes,
        )
        .pick(
            "department",
            "admin.models.learning.department",
            &now.scope_id,
            departments,
        )
        .needed()
        .when("scope", &["department"])
        .line("app", "admin.models.learning.app", &now.app)
        .help("admin.learning.appHelp")
        .yes(
            "structure",
            "admin.models.learning.structureCapture",
            now.structure_capture,
        )
        .yes(
            "content",
            "admin.models.learning.contentCapture",
            now.content_capture,
        )
        .note("admin.models.learning.regionalDutiesLead")
        .yes(
            "duties",
            "admin.models.learning.regionalDutiesConfirm",
            false,
        )
        .line(
            "notice",
            "admin.models.learning.customNotice",
            now.employee_notice.as_deref().unwrap_or_default(),
        )
        .help("admin.models.learning.customNoticeHint");
    });
    let title = "admin.models.learning.policyTitle";
    let ask = asking(title, "admin.models.learning.savePolicy", cx).width(580.);
    let said = "admin.models.learning.policySaved";
    let missing = cx.text("admin.models.learning.regionalDutiesTitle");
    board.ask(ask, form, said, window, cx, move |api, given| {
        let content = given.yes("content");
        if content && !given.yes("duties") {
            return Err(gone(missing.clone()));
        }
        let scope = given.text("scope");
        api.call::<LearningPolicySet>(&LearningPolicySetInput {
            scope_id: given.some("department").filter(|_| scope == "department"),
            scope_type: scope,
            app: Some(given.some("app").unwrap_or_else(|| "*".into())),
            structure_capture: Some(given.yes("structure")),
            content_capture: Some(content),
            employee_notice: given.some("notice"),
            regional_duties_confirmed: content.then_some(true),
            eu_works_council_confirmed: content.then_some(true),
            jp_appi_notice_confirmed: content.then_some(true),
        })
    });
}
fn draw_proposals(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let label = "admin.models.learning.proposalsScan";
    let scan = also("scan", label, cx, |board, window, cx| {
        let input = LearningProposalsScanInput {
            target_scope: Some("organization".into()),
        };
        let work = move |api: &Api| api.call::<LearningProposalsScan>(&input);
        board.act_then(window, cx, work, |board, found, window, cx| {
            let given = [("count", (found.created.len() as i64).into())];
            let said = cx.text_with("admin.models.learning.proposalsScanned", &given);
            toast(said, window, cx);
            board.touched(cx);
        });
    });
    let title = cx.text("admin.models.learning.proposalsTitle");
    let part = block(title, None, vec![scan], cx);
    if read.proposals.is_empty() {
        let none = quiet(cx.text("admin.models.learning.noProposals"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read.proposals.iter().map(|proposal| {
        let id = text_at(proposal, "/id").to_owned();
        let status = text_at(proposal, "/status");
        let mut back = vec![chip(status, cx)];
        if status == "proposed" {
            for (decision, icon, label, said) in [
                (
                    "accept",
                    "check",
                    "admin.models.learning.proposalAccept",
                    "admin.models.learning.proposalAccepted",
                ),
                (
                    "decline",
                    "close",
                    "admin.models.learning.proposalDecline",
                    "admin.models.learning.proposalDeclined",
                ),
            ] {
                let input = LearningProposalsDecideInput {
                    id: id.clone(),
                    decision: decision.into(),
                    reason: None,
                };
                let name = format!("{decision} {id}");
                back.push(tool(
                    name,
                    icon,
                    label,
                    board,
                    cx,
                    move |board, window, cx| {
                        let input = input.clone();
                        board.act(said, window, cx, move |api| {
                            api.call::<LearningProposalsDecide>(&input)
                        });
                    },
                ));
            }
        }
        let about = text_at(proposal, "/description").to_owned().into();
        let title = text_at(proposal, "/title").to_owned();
        line(None, title, [about], back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn draw_readiness(cards: &[Value], cx: &App) -> AnyElement {
    let money = |amount: f64| format!("${amount:.2}");
    let rows = cards.iter().map(|card| {
        let ready = text_at(card, "/recommendation") == "ready_to_train";
        let (recommended, tone) = if ready {
            ("admin.models.learning.readinessReady", Tone::Good)
        } else {
            ("admin.models.learning.readinessKeepFast", Tone::Plain)
        };
        let samples = if is_at(card, "/suppressed") {
            too_few(
                number_at(card, "/minimumGroupSize").unwrap_or(10.) as i64,
                cx,
            )
        } else {
            let given = [
                ("confirmed", count_at(card, "/confirmedSamples").into()),
                ("pairs", count_at(card, "/preferencePairs").into()),
            ];
            cx.text_with("admin.models.learning.readinessSamples", &given)
        };
        let amount = |place: &str| money(number_at(card, place).unwrap_or_default());
        let given = [
            ("cost", amount("/monthlyModelCostUsd").into()),
            ("saving", amount("/estimatedMonthlySavingUsd").into()),
        ];
        let cost = cx.text_with("admin.models.learning.readinessCost", &given);
        let share =
            |place: &str| (number_at(card, place).unwrap_or_default() * 100.).round() as i64;
        let given = [
            ("current", share("/currentQuality").into()),
            ("est", share("/estimatedSpecialistQuality").into()),
        ];
        let quality = cx.text_with("admin.models.learning.readinessQuality", &given);
        let under = [
            SharedString::from(text_at(card, "/useId").to_owned()),
            samples,
            cost,
            quality,
            text_at(card, "/rationale").to_owned().into(),
        ];
        let back = vec![state(cx.text(recommended), tone, cx).into_any_element()];
        line(None, text_at(card, "/taskName").to_owned(), under, back, cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let title = cx.text("admin.models.learning.readinessTitle");
    let part = block(
        title,
        Some(cx.text("admin.models.learning.readinessLead")),
        vec![],
        cx,
    );
    if rows.is_empty() {
        let none = quiet(cx.text("admin.learning.noReadiness"), cx);
        return part.child(none).into_any_element();
    }
    part.child(lines(rows, cx)).into_any_element()
}
fn draw_erasures(erasures: &[Erasure], cx: &App) -> AnyElement {
    let part = block(
        cx.text("admin.models.learning.erasuresTitle"),
        None,
        vec![],
        cx,
    );
    if erasures.is_empty() {
        let none = quiet(cx.text("admin.models.learning.noErasures"), cx);
        return part.child(none).into_any_element();
    }
    let people = &Known::of(cx).people;
    let rows = erasures.iter().map(|erasure| {
        let person = people.get(&erasure.user_id);
        let name = person.map_or_else(|| erasure.user_id.clone(), |person| person.name.clone());
        let under = [
            SharedString::from(erasure.admin_notice.clone()),
            cx.long(erasure.created_at),
        ];
        line(None, name, under, vec![], cx).into_any_element()
    });
    part.child(lines(rows.collect(), cx)).into_any_element()
}

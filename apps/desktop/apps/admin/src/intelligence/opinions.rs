//! Learning data, Feedback: what people think of the answers they get, whom the organization asked for more, and the
//! bad answers that become cases a release is tried on.

use super::learning::{Learning, Read, department, too_few};
use crate::common::*;
use ows_api::copilot::{
    FeedbackCandidatesDecide, FeedbackCandidatesDecideInput, FeedbackRequestCreate,
    FeedbackRequestCreateInput, FeedbackRequestStop, FeedbackRequestStopInput,
    feedback_candidates_list::Candidate, feedback_request_list::Request,
    feedback_stats::Overall as Bucket,
};

type Page = Board<Learning>;
const TARGETS: [&str; 4] = ["feature", "task", "skill", "release_rollout"];
/// The states a candidate may be in.
const STATES: [&str; 3] = ["offered", "accepted", "dismissed"];
const DAY: f64 = 86_400_000.;

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    vec![
        draw_stats(read, cx),
        draw_requests(board, &read.requests, cx),
        draw_candidates(board, &read.candidates, cx),
    ]
}
fn share(bucket: &Bucket) -> String {
    super::percent(bucket.bad_rate.unwrap_or_default())
}
fn bad(bucket: &Bucket) -> i64 {
    bucket.bad_count.unwrap_or_default() + bucket.problem_count.unwrap_or_default()
}
fn reasons(bucket: &Bucket, cx: &App) -> String {
    let reasons = bucket.main_reasons.iter().map(|one| {
        let reason = cx.text(&format!("admin.workspace.feedback.reason.{}", one.reason));
        format!("{reason} ({})", one.count)
    });
    reasons.collect::<Vec<_>>().join(", ")
}
fn draw_stats(read: &Read, cx: &App) -> AnyElement {
    let (all, stats) = (&read.opinions.overall, &read.opinions);
    let title = cx.text("admin.models.feedback.statsTitle");
    let part = block(
        title,
        Some(cx.text("admin.models.feedback.statsLead")),
        vec![],
        cx,
    );
    if all.suppressed {
        let few = with(
            "admin.models.feedback.suppressed",
            "count",
            all.minimum_group_size.to_string(),
            cx,
        );
        let hidden = cx.text("admin.models.feedback.suppressedBreakdowns");
        return part
            .child(words(few))
            .child(quiet(hidden, cx))
            .into_any_element();
    }
    let one =
        |label: &str, value: String| figure(cx.text(label), value, None, cx).into_any_element();
    let good = all.good_count.unwrap_or_default().to_string();
    let mut part = part.child(figures(vec![
        one("admin.models.feedback.colGood", good),
        one("admin.models.feedback.colBad", bad(all).to_string()),
        one("admin.models.feedback.colBadRate", share(all)),
    ]));
    let reasons = reasons(all, cx);
    if !reasons.is_empty() {
        let label = cx.text("admin.models.feedback.colReasons");
        part = part.child(quiet(format!("{label}: {reasons}"), cx));
    }
    for (title, buckets) in [
        ("admin.models.feedback.byTask", &stats.by_task),
        ("admin.models.feedback.byRelease", &stats.by_release),
        ("admin.models.feedback.bySkill", &stats.by_skill),
        ("admin.models.feedback.byDepartment", &stats.by_department),
        (
            "admin.models.feedback.byRequest",
            &stats.by_feedback_request,
        ),
    ] {
        if !buckets.is_empty() {
            part = part.child(draw_buckets(title, buckets, cx));
        }
    }
    part.into_any_element()
}
fn draw_buckets(title: &str, buckets: &[Bucket], cx: &App) -> Div {
    let columns = [
        (title, None),
        ("admin.models.feedback.colGood", Some(70.)),
        ("admin.models.feedback.colBad", Some(70.)),
        ("admin.models.feedback.colBadRate", Some(70.)),
        ("admin.models.feedback.colReasons", None),
    ];
    let rows = buckets.iter().map(|bucket| {
        if bucket.suppressed {
            let few = too_few(bucket.minimum_group_size, cx);
            return vec![words(bucket.label.clone()), words(few)];
        }
        vec![
            words(bucket.label.clone()),
            words(bucket.good_count.unwrap_or_default().to_string()),
            words(bad(bucket).to_string()),
            words(share(bucket)),
            words(reasons(bucket, cx)),
        ]
    });
    table(heads(&columns, cx), rows.collect(), cx)
}
fn draw_requests(board: &Page, requests: &[Request], cx: &mut Context<Page>) -> AnyElement {
    let title = cx.text("admin.models.feedback.requestsTitle");
    let part = block(
        title,
        Some(cx.text("admin.models.feedback.requestsLead")),
        vec![],
        cx,
    );
    if requests.is_empty() {
        let none = quiet(cx.text("admin.models.feedback.noRequests"), cx);
        return part.child(none).into_any_element();
    }
    let rows = requests.iter().map(|request| {
        let departments = request.target_departments.iter();
        let mut whom: Vec<_> = departments.map(|id| department(Some(id), cx)).collect();
        whom.extend(request.target_groups.iter().map(|id| Known::group(id, cx)));
        let ends = cx.clock().date(request.ends_at as i64);
        let ends = format!("{} {ends}", cx.text("admin.models.feedback.endsOn"));
        let under = [
            SharedString::from(format!(
                "{} \u{b7} {}",
                request.asker_label,
                whom.join(", ")
            )),
            ends.into(),
            request.question_text.clone().unwrap_or_default().into(),
        ];
        let active = request.status == "active";
        let status = cx.text(&format!(
            "admin.models.feedback.requestStatus.{}",
            request.status
        ));
        let tone = if active { Tone::Good } else { Tone::Plain };
        let mut back = vec![state(status, tone, cx).into_any_element()];
        if active {
            let id = request.id.clone();
            let label = "admin.models.feedback.stopRequest";
            let name = format!("stop {id}");
            back.push(tool(
                name,
                "close",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let input = FeedbackRequestStopInput { id: id.clone() };
                    let said = "admin.models.feedback.requestStopped";
                    board.act(said, window, cx, move |api| {
                        api.call::<FeedbackRequestStop>(&input)
                    });
                },
            ));
        }
        line(None, request.target_label.clone(), under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn draw_candidates(board: &Page, candidates: &[Candidate], cx: &mut Context<Page>) -> AnyElement {
    let shown = board.sheet.shown;
    let tabs = STATES.map(|state| {
        let name = cx.text(&format!("admin.models.feedback.candidateState.{state}"));
        let button = Button::new(state).small().label(name);
        let button = if state == shown {
            button.primary()
        } else {
            button.ghost()
        };
        let button = button.on_click(cx.listener(move |board, _, _, cx| {
            board.sheet.shown = state;
            board.again(cx);
        }));
        button
            .named(format!("candidates {state}"))
            .into_any_element()
    });
    let title = cx.text("admin.models.feedback.candidatesTitle");
    let lead = cx.text("admin.models.feedback.candidatesLead");
    let part = block(title, Some(lead), tabs.into(), cx);
    if candidates.is_empty() {
        let none = quiet(cx.text("admin.models.feedback.noCandidates"), cx);
        return part.child(none).into_any_element();
    }
    let rows = candidates.iter().map(|candidate| {
        let reasons = candidate.reasons.iter();
        let reasons = reasons.map(|one| cx.text(&format!("admin.workspace.feedback.reason.{one}")));
        let title = reasons.collect::<Vec<_>>().join(", ");
        let title = if title.is_empty() {
            candidate.output_kind.clone()
        } else {
            title
        };
        let of = [
            &candidate.use_id,
            &candidate.model_id,
            &candidate.release_id,
        ];
        let of = of
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
        let under = [SharedString::from(candidate.note.clone()), of.into()];
        let mut back = Vec::new();
        if candidate.eval_candidate_state == "offered" {
            let id = candidate.feedback_id.clone();
            let label = "admin.models.feedback.acceptCandidate";
            let name = format!("accept {id}");
            back.push(tool(
                name,
                "check",
                label,
                board,
                cx,
                move |board, window, cx| {
                    accept(board, id.clone(), window, cx);
                },
            ));
            let id = candidate.feedback_id.clone();
            let label = "admin.models.feedback.dismissCandidate";
            let name = format!("dismiss {id}");
            back.push(tool(
                name,
                "close",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let input = FeedbackCandidatesDecideInput {
                        feedback_id: id.clone(),
                        decision: "dismiss".into(),
                        expected_guidance: None,
                    };
                    let said = "admin.models.feedback.candidateDismissed";
                    board.act(said, window, cx, move |api| {
                        api.call::<FeedbackCandidatesDecide>(&input)
                    });
                },
            ));
        }
        line(None, title, under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn accept(board: &mut Page, id: String, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        form.lines("guidance", "admin.models.feedback.guidanceLabel", "");
    });
    let label = "admin.models.feedback.acceptCandidate";
    let said = "admin.models.feedback.candidateAccepted";
    board.ask(
        asking(label, label, cx),
        form,
        said,
        window,
        cx,
        move |api, given| {
            api.call::<FeedbackCandidatesDecide>(&FeedbackCandidatesDecideInput {
                feedback_id: id.clone(),
                decision: "accept".into(),
                expected_guidance: given.some("guidance"),
            })
        },
    );
}
pub fn ask(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let targets = choices("admin.models.feedback.targetKind.", TARGETS, cx);
    let known = Known::of(cx);
    let (departments, groups) = (known.departments.clone(), known.groups.clone());
    let in_a_week = cx
        .clock()
        .now()
        .date()
        .saturating_add(jiff::Span::new().days(7));
    let ends = in_a_week.to_string();
    let form = Form::new(window, cx, |form| {
        let hint = |id: &str, form: &Making| form.app().text(id);
        let (asker, id, name, question) = (
            hint("admin.models.feedback.askerPlaceholder", form),
            hint("admin.models.feedback.targetIdPlaceholder", form),
            hint("admin.models.feedback.targetLabelPlaceholder", form),
            hint("admin.models.feedback.questionPlaceholder", form),
        );
        form.line("asker", "admin.models.feedback.askerLabel", "")
            .needed()
            .hint(asker)
            .one(
                "kind",
                "admin.models.feedback.targetKind",
                "feature",
                targets,
            )
            .line("id", "admin.models.feedback.targetId", "")
            .needed()
            .hint(id)
            .line("name", "admin.models.feedback.targetLabel", "")
            .needed()
            .hint(name)
            .ticks(
                "departments",
                "admin.models.feedback.targetDepartment",
                [],
                departments,
            )
            .ticks("groups", "admin.models.feedback.targetGroup", [], groups)
            .help("admin.models.feedback.audienceRequiredHint")
            .day("ends", "admin.models.feedback.endsOn", Some(&ends))
            .needed()
            .number("most", "admin.models.feedback.maxPerPerson", Some(3))
            .line("question", "admin.models.feedback.questionText", "")
            .hint(question);
    });
    let label = "admin.models.feedback.createRequest";
    let said = "admin.models.feedback.requestCreated";
    let whom = cx.text("admin.models.feedback.audienceRequiredHint");
    let zone = cx.clock().now().time_zone().clone();
    let ask = asking(label, label, cx).width(560.);
    board.ask(ask, form, said, window, cx, move |api, given| {
        let (departments, groups) = (given.many("departments"), given.many("groups"));
        if departments.is_empty() && groups.is_empty() {
            return Err(gone(whom.clone()));
        }
        // It ends with the day that was chosen, where the person is.
        let day = given.text("ends").parse::<jiff::civil::Date>().ok();
        let day = day.and_then(|day| {
            day.to_datetime(jiff::civil::Time::midnight())
                .to_zoned_datetime(zone.clone())
                .ok()
        });
        let begins = day.map(|day| day.timestamp().as_millisecond() as f64);
        api.call::<FeedbackRequestCreate>(&FeedbackRequestCreateInput {
            asker_label: given.text("asker"),
            target_kind: given.text("kind"),
            target_id: given.text("id"),
            target_label: given.text("name"),
            target_departments: Some(departments),
            target_groups: Some(groups),
            starts_at: None,
            ends_at: begins.unwrap_or_default() + DAY - 1.,
            max_per_person: Some(given.whole("most").unwrap_or(3).clamp(1, 50)),
            question_text: given.some("question"),
        })
    });
}

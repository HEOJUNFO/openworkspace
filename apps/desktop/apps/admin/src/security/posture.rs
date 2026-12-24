//! Security, Security posture: the workspace's rules looked at together, what is weak among them, and where each is
//! put right.

use crate::common::*;
use ows_api::admin::{
    SecurityPostureGet, SecurityPostureGetInput, SecurityPostureGetOutput,
    security_posture_get::Check,
};
use ows_ui::{pick::choice_button, workspace::open_link};

#[derive(Default)]
pub struct Posture {
    category: String,
    severity: String,
}
impl Made for Posture {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self::default()
    }
}
impl Sheet for Posture {
    type Read = SecurityPostureGetOutput;
    const FOLLOWS: &'static [&'static str] = &[admin!("setting.")];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        let some = |value: &String| Some(value.clone()).filter(|value| !value.is_empty());
        let input = SecurityPostureGetInput {
            category: some(&self.category),
            severity: some(&self.severity),
        };
        reading(move |api| api.call::<SecurityPostureGet>(&input))
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.posture.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.posture.lead"))
    }
    fn actions(_: &Board<Self>, _: &Self::Read, cx: &mut Context<Board<Self>>) -> Parts {
        vec![also(
            "evaluate",
            "admin.posture.refresh",
            cx,
            |board, _, cx| {
                board.again(cx);
            },
        )]
    }
    fn draw(
        board: &Board<Self>,
        report: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![draw_score(report, cx), draw_filters(&board.sheet, cx)];
        if report.checks.is_empty() {
            parts.push(lead("admin.posture.noMatches", cx));
        }
        parts.extend(report.checks.iter().map(|check| draw_check(check, cx)));
        Body::Parts(parts)
    }
}

fn draw_score(report: &SecurityPostureGetOutput, cx: &App) -> AnyElement {
    let summary = &report.summary;
    let grade = cx.text(&format!("admin.posture.grade.{}", report.grade));
    let at = when(Some(report.evaluated_at), cx).to_string();
    let at = with("admin.posture.evaluatedAt", "time", at, cx);
    let counts = [
        ("admin.posture.metricPassed", summary.passed),
        ("admin.posture.metricActionNeeded", summary.action_needed),
        ("admin.posture.metricHighRisk", summary.high_risk_open),
        ("admin.posture.metricMediumRisk", summary.medium_risk_open),
    ];
    let mut tiles = vec![figure(grade, report.score.to_string(), Some(at), cx).into_any_element()];
    tiles.extend(counts.map(|(label, count)| {
        figure(cx.text(label), count.to_string(), None, cx).into_any_element()
    }));
    figures(tiles).into_any_element()
}
fn draw_filters(posture: &Posture, cx: &mut Context<Board<Posture>>) -> AnyElement {
    let categories = [
        "authentication",
        "transport",
        "sharing",
        "mail",
        "governance",
        "directory",
    ];
    let categories = choices("admin.posture.category.", categories, cx);
    let severities = choices("admin.posture.severity.", ["high", "medium", "low"], cx);
    let every = |label: &str, of: Vec<Choice>, cx: &App| {
        let label = format!("{}: {}", cx.text(label), cx.text("admin.posture.all"));
        let mut every = vec![(String::new(), SharedString::from(label))];
        every.extend(of.into_iter().map(|choice| (choice.value, choice.name)));
        every
    };
    let (one, other) = (cx.weak_entity(), cx.weak_entity());
    let categories = every("admin.posture.filterCategory", categories, cx);
    let severities = every("admin.posture.filterSeverity", severities, cx);
    row()
        .gap(px(8.))
        .child(choice_button(
            "category",
            &posture.category,
            categories,
            move |category, _, cx| {
                let _ = one.update(cx, |board, cx| {
                    board.sheet.category = category;
                    board.again(cx);
                });
            },
        ))
        .child(choice_button(
            "severity",
            &posture.severity,
            severities,
            move |severity, _, cx| {
                let _ = other.update(cx, |board, cx| {
                    board.sheet.severity = severity;
                    board.again(cx);
                });
            },
        ))
        .into_any_element()
}
fn draw_check(check: &Check, cx: &App) -> AnyElement {
    let weak = check.status == "action_needed";
    let tone = match check.status.as_str() {
        "pass" => Tone::Good,
        "action_needed" if check.severity == "high" => Tone::Bad,
        "action_needed" => Tone::Look,
        _ => Tone::Plain,
    };
    let label = cx.text(if weak {
        "admin.posture.fixAction"
    } else {
        "admin.posture.reviewAction"
    });
    let name = format!("fix {}", check.id);
    let link = check.remediation_href.clone();
    let fix = Button::new(SharedString::from(name.clone()))
        .small()
        .outline()
        .label(label)
        .on_click(move |_, window, cx| open_link(&link, window, cx))
        .named(name);
    let chips = row()
        .flex_wrap()
        .gap(px(6.))
        .child(state(
            cx.text(&format!("admin.posture.status.{}", check.status)),
            tone,
            cx,
        ))
        .child(state(
            cx.text(&format!("admin.posture.severity.{}", check.severity)),
            Tone::Plain,
            cx,
        ))
        .child(state(
            cx.text(&format!("admin.posture.category.{}", check.category)),
            Tone::Plain,
            cx,
        ));
    let current = format!(
        "{} {}",
        cx.text("admin.posture.currentLabel"),
        check.current_value
    );
    block(
        check.title.clone(),
        Some(check.summary.clone().into()),
        vec![fix.into_any_element()],
        cx,
    )
    .child(chips)
    .children(weak.then(|| div().child(check.recommendation.clone())))
    .child(quiet(current, cx))
    .into_any_element()
}

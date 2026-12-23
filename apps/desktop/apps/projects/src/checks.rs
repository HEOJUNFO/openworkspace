//! What the project's check found: things that do not fit together, steps that are missing, reminders that are due.

use gpui::{
    AnyElement, Context, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::projects::{self as api, project_advisor_list::Finding};
use ows_client::Api;
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words, open,
    parts::{card, chip, column, failed, quiet, row, symbol, toast, toast_problem, waiting_rows},
};

use crate::{
    bits::{head, plain_chip},
    goal::{Goal, Record},
    sources::{EVENT, FILE, ROOM, TASK},
};

/// A finding as it is shown: reminders that are due stand together as one.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown {
    of: Finding,
    ids: Vec<String>,
}
const DUE: &str = "watch_triggered";

/// What needs a look first, and the rest.
fn sorted(findings: &[Finding]) -> (Vec<Shown>, Vec<Shown>) {
    let due = |one: &&Finding| one.status == "open" && one.kind == DUE;
    let reminders = findings.iter().filter(due).collect::<Vec<_>>();
    let (mut first, mut rest) = (vec![], vec![]);
    if let Some(one) = reminders.first() {
        let mut words: Vec<&str> = vec![];
        for reminder in &reminders {
            let said = reminder.summary.trim();
            if !said.is_empty() && !words.contains(&said) {
                words.push(said);
            }
        }
        let anchors = reminders.iter().flat_map(|one| one.anchors.clone());
        first.push(Shown {
            ids: reminders.iter().map(|one| one.id.clone()).collect(),
            of: Finding {
                severity: "high".into(),
                summary: words.join(" \u{b7} "),
                anchors: anchors.take(4).collect(),
                ..(*one).clone()
            },
        });
    }
    for one in findings.iter().filter(|one| !due(one)) {
        let shown = Shown {
            ids: vec![one.id.clone()],
            of: one.clone(),
        };
        let urgent =
            matches!(one.severity.as_str(), "high" | "warning") || one.source_path == "model";
        if one.status == "open" && urgent {
            first.push(shown);
        } else {
            rest.push(shown);
        }
    }
    (first, rest)
}

/// Where the thing opens that a finding points at.
pub fn place_of(kind: &str, id: &str) -> Option<Route> {
    match kind {
        FILE => Some(Route::of(["file", id])),
        TASK => Some(Route::of(["tasks", "item", id])),
        ROOM => Some(Route::of(["meet", id])),
        EVENT => Some(Route::of(["calendar", "event", id])),
        crate::sources::REQUEST => Some(Route::of(["approvals", id])),
        _ => None,
    }
}

pub struct Checks {
    goal: Entity<Goal>,
    findings: Loaded<Vec<Finding>>,
    others: bool,
    busy: bool,
    _heard: [Subscription; 2],
}
impl Checks {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = [
            cx.observe(&goal, |_, _, cx| cx.notify()),
            cx.follow(&["projects."], |this, cx| this.read(cx)),
        ];
        let mut checks = Self {
            goal,
            findings: Loaded::Waiting,
            others: false,
            busy: false,
            _heard: heard,
        };
        checks.read(cx);
        checks
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::ProjectAdvisorListInput {
            project_id: self.goal.read(cx).id.clone(),
            status: None,
        };
        cx.call::<api::ProjectAdvisorList>(input, |this, answer, _| {
            this.findings.take(answer.map(|answer| answer.findings));
        });
    }
    /// Has the project checked again, which may ask a model.
    fn run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = api::ProjectAdvisorRunInput {
            project_id: self.goal.read(cx).id.clone(),
        };
        cx.call_in::<api::ProjectAdvisorRun>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.findings = Loaded::Ready(answer.findings);
                    toast(cx.text("projects.workspace.advisorCompleted"), window, cx);
                    this.goal.update(cx, |goal, cx| goal.read(cx));
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
        cx.notify();
    }
    fn mark(
        &mut self,
        ids: Vec<String>,
        status: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        let id = self.goal.read(cx).id.clone();
        let mark = move |api: Api| {
            ids.iter().try_for_each(|finding| {
                let input = api::ProjectAdvisorUpdateInput {
                    project_id: id.clone(),
                    finding_id: finding.clone(),
                    status: status.into(),
                };
                api.call::<api::ProjectAdvisorUpdate>(&input).map(|_| ())
            })
        };
        cx.work_in(window, mark, |this, answer, window, cx| {
            this.busy = false;
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
            this.goal.update(cx, |goal, cx| goal.read(cx));
        });
        cx.notify();
    }
    fn draw_finding(&self, shown: &Shown, edits: bool, cx: &mut Context<Self>) -> AnyElement {
        let (paint, of) = (cx.paint(), &shown.of);
        let (ground, ink) = match of.severity.as_str() {
            "high" => (paint.error_container, paint.on_error_container),
            "warning" => (paint.warning_container, paint.on_warning_container),
            _ => (paint.surface_container_high, paint.on_surface_variant),
        };
        let severity = chip(
            cx.text(&format!("projects.workspace.severity.{}", of.severity)),
            ground,
            ink,
        );
        let model = (of.source_path == "model")
            .then(|| plain_chip(cx.text("projects.workspace.sourceAi"), cx));
        let kind = plain_chip(
            cx.text(&format!("projects.workspace.findingKind.{}", of.kind)),
            cx,
        );
        let state = (of.status != "open").then(|| {
            plain_chip(
                cx.text(&format!("projects.workspace.findingStatus.{}", of.status)),
                cx,
            )
        });
        let title = of.title.clone();
        let act =
            |name: &'static str, label: &str, status: &'static str, cx: &mut Context<Self>| {
                let ids = shown.ids.clone();
                Button::new(SharedString::from(format!("{name} {}", of.id)))
                    .ghost()
                    .small()
                    .label(cx.text(label))
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.mark(ids.clone(), status, window, cx);
                    }))
                    .named(format!("{name} {title}"))
            };
        let acts = (edits && of.status == "open").then(|| {
            row()
                .flex_none()
                .child(act(
                    "noted",
                    "projects.workspace.acknowledge",
                    "acknowledged",
                    cx,
                ))
                .child(act("solved", "projects.workspace.resolve", "resolved", cx))
        });
        let links = of.anchors.iter().enumerate().filter_map(|(at, anchor)| {
            let to = place_of(&anchor.resource.r#type, &anchor.resource.id)?;
            let label = format!(
                "{} #{}",
                cx.text("projects.workspace.openSourceLink"),
                at + 1
            );
            let button = Button::new(SharedString::from(format!("source {} {at}", of.id)))
                .outline()
                .xsmall()
                .icon(symbol("link").size(px(12.)))
                .label(label)
                .on_click(move |_, window, cx| open(to.clone(), window, cx));
            Some(button)
        });
        let links = links.collect::<Vec<_>>();
        column()
            .relative()
            .gap(px(6.))
            .py(px(10.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(
                row()
                    .items_start()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::MEDIUM)
                            .child(of.title.clone()),
                    )
                    .children(acts),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(severity)
                    .children(model)
                    .child(kind)
                    .children(state),
            )
            .child(div().child(of.summary.clone()))
            .child(row().flex_wrap().gap(px(6.)).children(links))
            .named(format!("finding {}", of.title))
            .into_any_element()
    }
}
impl Render for Checks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let edits = self
            .goal
            .read(cx)
            .ready()
            .is_some_and(|goal| goal.editable());
        let (first, rest) = sorted(self.findings.ready().map_or(&[][..], Vec::as_slice));
        let urgent = (!first.is_empty()).then(|| {
            let words = cx.text_with(
                "projects.workspace.focusCountBadge",
                &[("count", first.len().into())],
            );
            chip(words, paint.error_container, paint.on_error_container)
        });
        let run = edits.then(|| {
            Button::new("check-now")
                .outline()
                .small()
                .icon(symbol("refresh").size(px(16.)))
                .label(cx.text("projects.workspace.runAdvisorShort"))
                .loading(self.busy)
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.run(window, cx)))
                .named("check-now")
        });
        let title = cx.text("projects.workspace.advisorFocusHeading");
        let body = match &self.findings {
            Loaded::Waiting => waiting_rows(2),
            Loaded::Failed(error) => failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx),
            Loaded::Ready(all) if all.is_empty() => {
                quiet(cx.text("projects.workspace.advisorEmpty"), cx)
            }
            Loaded::Ready(_) => {
                let clear = first
                    .is_empty()
                    .then(|| quiet(cx.text("projects.workspace.advisorAllClear"), cx));
                let toggle = (!rest.is_empty()).then(|| {
                    let words = cx.text_with(
                        "projects.workspace.advisorOtherToggle",
                        &[("count", rest.len().into())],
                    );
                    let icon = if self.others {
                        "keyboard_arrow_down"
                    } else {
                        "chevron_right"
                    };
                    row().child(
                        Button::new("other-findings")
                            .ghost()
                            .small()
                            .icon(symbol(icon).size(px(16.)))
                            .label(words)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.others = !this.others;
                                cx.notify();
                            }))
                            .named("other-findings"),
                    )
                });
                let mut lines = first
                    .iter()
                    .map(|one| self.draw_finding(one, edits, cx))
                    .collect::<Vec<_>>();
                let others = if self.others { rest.as_slice() } else { &[] };
                let others = others
                    .iter()
                    .map(|one| self.draw_finding(one, edits, cx))
                    .collect::<Vec<_>>();
                lines.extend(toggle.map(IntoElement::into_any_element));
                lines.extend(others);
                column().children(clear).children(lines)
            }
        };
        card(cx)
            .relative()
            .p(px(16.))
            .gap(px(10.))
            .child(head(
                title,
                row().gap(px(6.)).children(urgent).children(run),
            ))
            .child(body)
            .named("checks")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reminders_that_are_due_stand_together_at_the_top() {
        let one = |id: &str, kind: &str, severity: &str, status: &str| Finding {
            id: id.into(),
            kind: kind.into(),
            severity: severity.into(),
            status: status.into(),
            summary: format!("About {id}"),
            ..Finding::default()
        };
        let (first, rest) = sorted(&[
            one("a", "missing_input", "info", "open"),
            one("b", DUE, "info", "open"),
            one("c", "policy_breach", "high", "open"),
            one("d", DUE, "info", "open"),
            one("e", "policy_breach", "high", "resolved"),
        ]);
        let ids = |shown: &[Shown]| shown.iter().map(|one| one.ids.concat()).collect::<Vec<_>>();
        assert_eq!(ids(&first), ["bd", "c"]);
        assert_eq!(first[0].of.summary, "About b \u{b7} About d");
        assert_eq!(ids(&rest), ["a", "e"]);
    }
}

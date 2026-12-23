//! What the agent proposes for the projects of its latest notice: times for their tasks, files made of them, and a
//! question about them. Nothing is in the calendar, in Drive or asked before the person says so.

use crate::{
    material::{material, time},
    notices::{Noticed, Notices, link, task},
    sources,
};
use gpui::{AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Styled, px};
use gpui_component::{Disableable, Sizable};
use ows_api::copilot::agent_conversation_get::{AgendaItem, Project};
use ows_ui::{
    Named, Words,
    board::press,
    parts::{column, heading, quiet, row, toast},
};
use serde_json::json;
use std::collections::HashSet;

/// The projects in the order their tasks should be done, those without a proposed time last. Each is there once, as the
/// last notice that names it has it.
pub fn ordered<'a>(
    projects: impl DoubleEndedIterator<Item = &'a Project>,
    agenda: &[AgendaItem],
) -> Vec<Project> {
    let mut seen = HashSet::new();
    let projects = projects.rev().filter(|project| seen.insert(&project.id));
    let mut projects: Vec<_> = projects.cloned().collect();
    projects.reverse();
    projects.sort_by_key(|project| {
        let place = agenda.iter().position(|slot| slot.project_id == project.id);
        place.unwrap_or(agenda.len())
    });
    projects
}

/// Leads to a question about projects, which the person looks over before they ask it.
pub fn review(
    words: &'static str,
    projects: Vec<Project>,
    cx: &mut Context<Notices>,
) -> AnyElement {
    let (question, named) = match &projects[..] {
        [one] => (
            "copilot.projectAlert.prompt",
            format!("review {}", one.title),
        ),
        _ => ("copilot.projectAlert.comparePrompt", "compare".to_owned()),
    };
    press("review", words, cx)
        .small()
        .on_click(cx.listener(move |_, _, _, cx| {
            let question = cx.text(question);
            cx.emit(Noticed::Ask(projects.clone(), question));
        }))
        .named(named)
        .into_any_element()
}

impl Notices {
    /// What can be done about all the projects the notices name, under the latest of them: times for their tasks, files made of them, a question.
    pub fn proposed(
        &self,
        projects: Vec<Project>,
        agenda: &[AgendaItem],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut parts = vec![];
        if !agenda.is_empty() {
            parts.push(self.agenda(agenda, cx));
        }
        if projects.iter().all(|project| project.steps.is_none()) {
            parts.extend(material(&projects, agenda, cx));
        }
        if (2..=sources::MOST).contains(&projects.len()) {
            let button = review("copilot.projectAlert.compare", projects, cx);
            parts.push(row().child(button).into_any_element());
        }
        parts
    }

    /// The times the agent suggests for tasks. Nothing is in the calendar before the person adds it.
    fn agenda(&self, agenda: &[AgendaItem], cx: &mut Context<Self>) -> AnyElement {
        let rows = agenda.iter().enumerate().map(|(at, slot)| {
            let when = time(slot, cx);
            let named = format!("schedule {}", slot.title);
            let add = slot.block.clone().map(|block| {
                let (slot, times) = (slot.clone(), when.clone());
                press("schedule", "copilot.projectAlert.schedule", cx)
                    .small()
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let input = json!({
                            "item": slot.task_id, "expectedVersion": slot.version,
                            "start": block.start, "end": block.end,
                            "timeZone": block.time_zone, "onlyIfFree": true,
                        });
                        let given = [("title", (&slot.title).into()), ("time", (&times).into())];
                        let said = cx.text_with("copilot.projectAlert.scheduled", &given);
                        this.act(
                            window,
                            cx,
                            move |api| api.call_value("todos.item.schedule", &input),
                            move |_, window, cx| toast(said, window, cx),
                        );
                    }))
                    .named(named)
            });
            row()
                .id(("slot", at))
                .gap(px(12.))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(link(
                            format!("slot-{at}"),
                            &slot.title,
                            task(&slot.task_id),
                            cx,
                        ))
                        .child(quiet(when, cx)),
                )
                .children(add)
        });
        let rows: Vec<_> = rows.collect();
        column()
            .gap(px(6.))
            .child(heading(cx.text("copilot.projectAlert.agenda")))
            .child(quiet(cx.text("copilot.projectAlert.preview"), cx))
            .children(rows)
            .into_any_element()
    }
}

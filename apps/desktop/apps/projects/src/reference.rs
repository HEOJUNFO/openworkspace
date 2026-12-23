//! What an earlier project had, as a list to prepare the next one by. It counts and names nothing: the people and
//! files of the earlier one stay its own.

use gpui::{App, Div, prelude::*, px};
use ows_api::projects::project_get::Project;
use ows_ui::{
    Paints, Words,
    parts::{column, quiet, row, symbol},
};

use crate::{goal::Record, sources::Kind};

/// The parts of the list, in the order the page has them.
pub const PARTS: [(&str, &str); 7] = [
    ("people", "group"),
    ("files", "description"),
    ("meetings", "videocam"),
    ("groups", "chat_bubble"),
    ("tasks", "check_circle"),
    ("approvals", "approval"),
    ("flows", "account_tree"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counts(pub [usize; 7]);
impl Counts {
    pub fn of(goal: &Project) -> Self {
        let mut people = goal
            .participants
            .iter()
            .map(|person| person.user_id.as_str())
            .chain([goal.owner_id.as_str()])
            .collect::<Vec<_>>();
        people.sort_unstable();
        people.dedup();
        Self([
            people.len(),
            goal.files().len(),
            goal.of(Kind::Meeting).len(),
            goal.of(Kind::Conversation).len(),
            goal.of(Kind::Task).len(),
            goal.requests().len(),
            goal.of(Kind::Flow).len(),
        ])
    }
}

pub fn checklist(counts: &Counts, cx: &App) -> Div {
    let paint = cx.paint();
    let lines = PARTS.iter().zip(counts.0).map(|((id, icon), count)| {
        row()
            .gap(px(10.))
            .py(px(4.))
            .child(symbol(icon).size(px(18.)))
            .child(cx.text(&format!("projects.panel.check.{id}")))
            .child(quiet(
                cx.text_with("projects.panel.precedent", &[("count", count.into())]),
                cx,
            ))
    });
    column()
        .p(px(12.))
        .rounded(px(8.))
        .bg(paint.surface_container)
        .children(lines)
        .child(quiet(cx.text("projects.panel.noCopy"), cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_api::projects::project_get::Participant;

    #[test]
    fn the_owner_is_counted_once() {
        let mut goal = Project {
            owner_id: "ada".into(),
            ..Project::default()
        };
        assert_eq!(Counts::of(&goal).0[0], 1);
        for id in ["ada", "grace"] {
            goal.participants.push(Participant {
                user_id: id.into(),
                ..Participant::default()
            });
        }
        assert_eq!(Counts::of(&goal).0[0], 2);
    }
}

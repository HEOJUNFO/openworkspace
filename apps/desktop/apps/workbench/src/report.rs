//! What the person's secretary is given to write a report from: what was let through and finished, with links, and
//! what is still open. Only what is certain stands among the results; the rest is there to be checked.

use crate::{
    activity::{Kind, State, moment},
    data::Row,
    history::said_of,
    metrics::Status,
    overview::Overview,
};
use gpui::SharedString;
use ows_ui::{When, Words, texts::grouped};
use std::collections::HashSet;

/// The most records of one sort in a draft.
const MOST: usize = 8;

/// `12`, or `200+` where there are more than were read.
pub fn counted(count: usize, more: bool) -> String {
    format!("{}{}", grouped(count as i64), if more { "+" } else { "" })
}

/// The things a draft is made of, in the order they stand.
#[derive(Default)]
pub struct Draft {
    lines: Vec<String>,
}
impl Draft {
    pub fn say(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }
    /// A part with its head, and how many of it were left out.
    pub fn list(
        &mut self,
        head: String,
        rows: &[String],
        left_out: impl FnOnce(usize) -> SharedString,
    ) {
        if rows.is_empty() {
            return;
        }
        self.say(head);
        self.lines.extend(rows.iter().take(MOST).cloned());
        if rows.len() > MOST {
            self.say(left_out(rows.len() - MOST));
        }
    }
    pub fn text(self) -> String {
        self.lines.join("\n")
    }
}

impl Overview {
    pub(crate) fn report(&self, kind: &str, cx: &gpui::App) -> String {
        let range = &self.range;
        let clock = cx.clock();
        let mut draft = Draft::default();
        draft.say(said_of([
            cx.text(&format!("workbench.report.{kind}")).to_string(),
            clock.dates(range.first(), range.last()),
        ]));
        draft.say(cx.text("workbench.instructions"));
        let projects = self.data.projects.ready().map_or(&[][..], |all| all);
        let line = |row: &Row| {
            let project = projects
                .iter()
                .find(|project| project.resources.contains(&row.resource));
            let day = row.at.filter(|at| range.has(*at));
            said_of([
                day.map_or_else(String::new, |at| clock.date(at)),
                project.map_or_else(String::new, |project| project.title.clone()),
                row.title.clone(),
                row.link.clone(),
                project.map_or_else(String::new, |project| project.link.clone()),
            ])
        };
        let omitted = |count: usize| cx.text_with("workbench.omitted", &[("count", count.into())]);

        let approved = self.data.approved.ready();
        let approved_rows: Vec<_> = approved
            .into_iter()
            .flat_map(|rows| rows.rows.iter().map(line))
            .collect();
        let more = approved.is_some_and(|rows| rows.more);
        draft.list(
            said_of([
                cx.text("workbench.report.approved").to_string(),
                counted(approved_rows.len(), more),
            ]),
            &approved_rows,
            |_| cx.text_with("workbench.report.limited", &[("count", MOST.into())]),
        );

        // That something was finished once says little where it was opened again since.
        let me = &ows_ui::Workspace::of(cx).me.user.id;
        let items = self.data.tasks.ready().map_or(&[][..], |items| items);
        let done = items.iter().filter(|item| {
            item.state == "done" && item.completed_by.as_ref().is_none_or(|by| by == me)
        });
        let mut done: Vec<_> = done
            .filter_map(|item| {
                let at = moment(item.completed_at.as_deref()?)?;
                range.has(at).then(|| Row {
                    title: item.title.clone(),
                    link: format!("#/tasks/item/{}", ows_ui::route::encode(&item.id)),
                    resource: format!("todos.item/{}", item.id),
                    at: Some(at),
                    ..Default::default()
                })
            })
            .collect();
        done.sort_by_key(|row| std::cmp::Reverse(row.at));
        let done: Vec<_> = done.iter().map(line).collect();
        draft.list(
            cx.text("workbench.report.completed").to_string(),
            &done,
            omitted,
        );
        if approved_rows.is_empty() && done.is_empty() {
            draft.say(cx.text("workbench.report.unconfirmed"));
        }

        let materials: HashSet<&str> = projects
            .iter()
            .flat_map(|project| project.deliverables.iter().map(String::as_str))
            .collect();
        let mut seen = HashSet::new();
        let files = self.worked.records.iter().filter(|record| {
            record.is(Kind::Drive)
                && materials.contains(record.resource.as_str())
                && seen.insert(record.resource.as_str())
        });
        let files: Vec<_> = files
            .map(|record| {
                line(&Row {
                    title: record.title.clone(),
                    link: record.link.clone(),
                    resource: record.resource.clone(),
                    at: Some(record.at),
                    ..Default::default()
                })
            })
            .collect();
        draft.list(
            cx.text("workbench.report.files").to_string(),
            &files,
            omitted,
        );

        let open = self
            .task_rows(cx)
            .into_iter()
            .filter(|(state, _)| *state != State::Done);
        let mut open: Vec<_> = open.map(|(_, row)| line(&row)).collect();
        for rows in [&self.data.approvals, &self.data.sent] {
            open.extend(
                rows.ready()
                    .into_iter()
                    .flat_map(|rows| rows.rows.iter().map(line)),
            );
        }
        draft.list(
            cx.text("workbench.report.pendingNow").to_string(),
            &open,
            omitted,
        );
        let missing: Vec<_> = self
            .kinds(cx)
            .into_iter()
            .filter(|kind| self.status(*kind) != Status::Ready)
            .map(|kind| {
                cx.text(&format!("workbench.feed.{}", kind.id()))
                    .to_string()
            })
            .collect();
        if !missing.is_empty() {
            draft.say(said_of([
                cx.text("workbench.incomplete").to_string(),
                missing.join(" \u{b7} "),
            ]));
        }
        draft.text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_says_how_much_is_missing() {
        let rows: Vec<_> = (0..10).map(|at| format!("row {at}")).collect();
        let mut draft = Draft::default();
        draft.say("Weekly report");
        draft.list("Nothing".into(), &[], |_| unreachable!());
        draft.list("Done".into(), &rows, |left| format!("{left} more").into());
        let text = draft.text();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 1 + 1 + 8 + 1);
        assert_eq!((lines[1], lines[2], lines[10]), ("Done", "row 0", "2 more"));
    }

    #[test]
    fn counts_say_whether_there_are_more() {
        assert_eq!(counted(3, false), "3");
        assert_eq!(counted(200, true), "200+");
    }
}

//! What ends a project or begins it again: archiving with a note, opening it anew, and deleting it for good.

use gpui::{App, AppContext, Entity, IntoElement, Window, div, prelude::*, px};
use gpui_component::{
    WindowExt,
    input::{Textarea, TextareaState},
};
use ows_api::projects as api;
use ows_ui::{
    Named, Paints, Route, Words, open,
    parts::{Ask, column, confirm, field, toast},
};

use crate::goal::Goal;

/// Asks for the last words of a project, and says what is still open in it.
pub fn archive(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let left = record.bindings.iter().filter(|binding| {
        let state = binding
            .task_schedule
            .as_ref()
            .map(|task| task.state.as_str());
        matches!(state, Some("open" | "pending"))
    });
    let (left, issues) = (left.count(), record.open_findings_count);
    let hint = cx.text("projects.head.archiveHint");
    let note = cx.new(|cx| {
        TextareaState::new(window, cx)
            .auto_grow(2, 6)
            .placeholder(hint)
    });
    let title = cx.text_with(
        "projects.head.archiveTitle",
        &[("name", record.title.clone().into())],
    );
    let (goal, shown) = (goal.clone(), note.clone());
    Ask::new(title, cx.text("projects.head.archiveConfirm"))
        .width(520.)
        .careful()
        .open(
            move |_, cx| {
                let counts = (left > 0 || issues > 0).then(|| {
                    let paint = cx.paint();
                    let words = cx.text_with(
                        "projects.head.archiveCounts",
                        &[("tasks", left.into()), ("issues", issues.into())],
                    );
                    div()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(paint.warning_container)
                        .text_color(paint.on_warning_container)
                        .child(words)
                });
                let words = div()
                    .relative()
                    .child(Textarea::new(&shown))
                    .named("archive-note");
                column()
                    .gap(px(14.))
                    .child(div().child(cx.text("projects.head.archiveBody")))
                    .children(counts)
                    .child(field(cx.text("projects.head.archiveNote"), words, cx))
                    .into_any_element()
            },
            move |window, cx| {
                let note = note
                    .read(cx)
                    .value()
                    .trim()
                    .chars()
                    .take(2000)
                    .collect::<String>();
                goal.update(cx, |goal, cx| {
                    let input = api::ProjectArchiveInput {
                        project_id: goal.id.clone(),
                        note: Some(note),
                    };
                    goal.change::<api::ProjectArchive>(input, window, cx, |_, _, window, cx| {
                        window.close_dialog(cx);
                        toast(cx.text("projects.workspace.archivedNotice"), window, cx);
                    });
                });
                false
            },
            window,
            cx,
        );
}

pub fn reopen(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    goal.update(cx, |goal, cx| {
        let input = api::ProjectReopenInput {
            project_id: goal.id.clone(),
            reason: None,
        };
        goal.change::<api::ProjectReopen>(input, window, cx, |_, _, window, cx| {
            toast(cx.text("projects.workspace.reopenedNotice"), window, cx);
        });
    });
}

pub fn remove(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let goal = goal.clone();
    let words = format!("{}\n{}", record.title, cx.text("projects.deleteNote"));
    confirm(
        cx.text("projects.delete"),
        words,
        cx.text("projects.delete"),
        true,
        move |window, cx| {
            let input = api::ProjectRemoveInput {
                project_id: record.id.clone(),
                expected_version: record.version,
            };
            goal.update(cx, |goal, cx| {
                goal.change::<api::ProjectRemove>(input, window, cx, |_, _, window, cx| {
                    open(Route::of(["projects"]), window, cx);
                });
            });
        },
        window,
        cx,
    );
}

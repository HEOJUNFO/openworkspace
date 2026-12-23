//! How a change that waits for the person is said: what it would do, counted by the workspace and not by a model.
//! The rules are `attentionFacts` of platform/client-core/src/attention.ts.

use crate::drawn::capability_title;
use gpui::{App, SharedString};
use ows_api::copilot::pendingchange_get::{ComputedFacts, Item as Change};
use ows_ui::Words;

/// What the workspace writes of a document in English, and the text for it.
const WRITTEN: [(&str, &str); 5] = [
    (
        "Formatting or metadata updated",
        "copilot.attention.document.format",
    ),
    (
        "Document formatting updated",
        "copilot.attention.document.docFormat",
    ),
    (
        "Presentation updated",
        "copilot.attention.document.presentation",
    ),
    ("Smart table updated", "copilot.attention.document.base"),
    (
        "No content changes detected",
        "copilot.attention.document.none",
    ),
];
const SAID: [(&str, &str); 6] = [
    (
        "Can be undone in one step after confirmation.",
        "copilot.attention.defaultText.undoConfirmed",
    ),
    (
        "This action cannot be undone.",
        "copilot.attention.defaultText.noUndo",
    ),
    (
        "Cannot be undone once approved.",
        "copilot.attention.defaultText.noUndoApproved",
    ),
    (
        "Cannot be undone once confirmed.",
        "copilot.attention.defaultText.noUndoConfirmed",
    ),
    (
        "Cannot be undone once confirmed",
        "copilot.attention.defaultText.noUndoConfirmed",
    ),
    (
        "Approve or decline this pending request.",
        "copilot.attention.defaultText.requestEffect",
    ),
];

fn counts(facts: &ComputedFacts) -> [(&'static str, &'static str, Option<i64>); 16] {
    [
        ("sheetsDeleted", "sheet removed", facts.sheets_deleted),
        ("sheetsAdded", "sheet added", facts.sheets_added),
        ("cellsChanged", "cell changed", facts.cells_changed),
        ("cellsAdded", "cell added", facts.cells_added),
        ("cellsRemoved", "cell removed", facts.cells_removed),
        ("formulasChanged", "formula changed", facts.formulas_changed),
        ("tablesDeleted", "table removed", facts.tables_deleted),
        (
            "paragraphsRemoved",
            "paragraph removed",
            facts.paragraphs_removed,
        ),
        ("paragraphsAdded", "paragraph added", facts.paragraphs_added),
        (
            "paragraphsChanged",
            "paragraph changed",
            facts.paragraphs_changed,
        ),
        ("slidesRemoved", "slide removed", facts.slides_removed),
        ("slidesAdded", "slide added", facts.slides_added),
        ("slidesChanged", "slide changed", facts.slides_changed),
        ("rowsRemoved", "row removed", facts.rows_removed),
        ("rowsAdded", "row added", facts.rows_added),
        ("rowsChanged", "row changed", facts.rows_changed),
    ]
}

/// A name of a capability in words, and any other text as it is.
pub fn named(text: &str, cx: &App) -> SharedString {
    let id = text.strip_prefix("Action: ").unwrap_or(text);
    let parts = id.split('.');
    let word = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    };
    if id.contains('.') && parts.into_iter().all(word) {
        capability_title(id, "", "", cx)
    } else {
        text.to_owned().into()
    }
}

/// What a change does, a line for each thing.
pub fn facts(facts: &ComputedFacts, cx: &App) -> Vec<SharedString> {
    let language = cx.language();
    let line = |line: &String| -> SharedString {
        let find = |list: &[(&str, &str)]| {
            let found = list.iter().find(|(written, _)| written == line);
            found.and_then(|(_, id)| language.text_if(id))
        };
        if facts.kind != "document" {
            return find(&SAID).unwrap_or_else(|| named(line, cx));
        }
        for (key, written, count) in counts(facts) {
            let count = count.unwrap_or_default();
            let (noun, verb) = written.split_once(' ').unwrap_or((written, ""));
            let plural = if count == 1 { "" } else { "s" };
            if count > 0 && *line == format!("{count} {noun}{plural} {verb}") {
                let id = format!("copilot.attention.document.{key}");
                return cx.text_with(&id, &[("count", count.into())]);
            }
        }
        let touched = [
            ("Sheets touched: ", "copilot.attention.document.sheets"),
            ("Tables touched: ", "copilot.attention.document.tables"),
        ];
        for (written, id) in touched {
            if let Some(names) = line.strip_prefix(written) {
                return cx.text_with(id, &[("names", names.into())]);
            }
        }
        if line.ends_with(" content updated") {
            return cx.text("copilot.attention.document.content");
        }
        find(&WRITTEN).unwrap_or_else(|| line.clone().into())
    };
    facts.summary_lines.iter().map(line).collect()
}

/// What a change is about: the action, or the name of the document where the summary says no more than who wrote it.
pub fn title(change: &Change, cx: &App) -> SharedString {
    if let Some(action) = &change.computed_facts.capability {
        return capability_title(action, "", &change.summary, cx);
    }
    summary(change, cx)
}
pub fn summary(change: &Change, cx: &App) -> SharedString {
    if let (Some(name), Some(author)) = (&change.target_label, &change.provenance.source_label)
        && change.worktree_id.is_some()
        && change.summary == format!("{author} updated {name}")
    {
        return name.clone().into();
    }
    named(&change.summary, cx)
}

/// Who proposed it, where the workspace wrote "Orbit · Ada's agent".
pub fn author(change: &Change, cx: &App) -> Option<SharedString> {
    let label = change.provenance.source_label.as_ref()?;
    let agent = label
        .strip_suffix("'s agent")
        .and_then(|label| label.split_once(" \u{b7} "));
    Some(match agent {
        Some((name, owner)) => {
            let given = [("name", name.into()), ("owner", owner.into())];
            cx.text_with("copilot.attention.agentAttribution", &given)
        }
        None => label.clone().into(),
    })
}

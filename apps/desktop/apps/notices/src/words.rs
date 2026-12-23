//! What an attention item says, in the person's language. The server writes most of it itself; what older ones and
//! programs carry are names of kinds, of capabilities, or a few sentences that are always the same. The page's rules
//! are `platform/client-core/src/attention.ts`.

use gpui::SharedString;
use ows_api::notifications::attention_list::{Facts, Item};
use ows_ui::{Language, Route};
use serde_json::Value;

pub const PENDING_CHANGE: &str = "copilot.pending_change";

/// Sentences the server and older records hold in English, and their texts.
const SENTENCES: [(&str, &str); 22] = [
    ("Action: drive.file.update", "updateFile"),
    ("Action: approvals.request.decide", "decideApproval"),
    ("Approve", "approve"),
    ("Decline", "decline"),
    ("Confirm", "confirm"),
    ("Discard", "discard"),
    ("Open request", "openRequest"),
    ("Mark completed", "markCompleted"),
    ("Compare changes", "compareChanges"),
    ("Open document", "openDocument"),
    ("Open decision", "openDecision"),
    ("Pending changes", "pendingChanges"),
    ("Approve or decline this pending request.", "requestEffect"),
    (
        "Can be undone in one step after confirmation.",
        "undoConfirmed",
    ),
    (
        "Use Undo if this confirmed change should be reverted.",
        "undoChange",
    ),
    ("This action cannot be undone.", "noUndo"),
    ("Cannot be undone once approved.", "noUndoApproved"),
    ("Cannot be undone once confirmed.", "noUndoConfirmed"),
    ("Cannot be undone once confirmed", "noUndoConfirmed"),
    (
        "Confirmed document changes can be undone in one step.",
        "undoDocument",
    ),
    (
        "Decided decisions can be reopened if conditions change.",
        "reopenDecision",
    ),
    (
        "Expired drafts cannot be restored; ask the agent to generate a fresh draft if needed.",
        "expiredDraft",
    ),
];

/// What changed in a document, as the server counts and writes it.
type Counted = (
    &'static str,
    &'static str,
    &'static str,
    fn(&Facts) -> Option<i64>,
);
const COUNTS: [Counted; 16] = [
    ("sheetsDeleted", "sheet", "removed", |it| it.sheets_deleted),
    ("sheetsAdded", "sheet", "added", |it| it.sheets_added),
    ("cellsChanged", "cell", "changed", |it| it.cells_changed),
    ("cellsAdded", "cell", "added", |it| it.cells_added),
    ("cellsRemoved", "cell", "removed", |it| it.cells_removed),
    ("formulasChanged", "formula", "changed", |it| {
        it.formulas_changed
    }),
    ("tablesDeleted", "table", "removed", |it| it.tables_deleted),
    ("paragraphsRemoved", "paragraph", "removed", |it| {
        it.paragraphs_removed
    }),
    ("paragraphsAdded", "paragraph", "added", |it| {
        it.paragraphs_added
    }),
    ("paragraphsChanged", "paragraph", "changed", |it| {
        it.paragraphs_changed
    }),
    ("slidesRemoved", "slide", "removed", |it| it.slides_removed),
    ("slidesAdded", "slide", "added", |it| it.slides_added),
    ("slidesChanged", "slide", "changed", |it| it.slides_changed),
    ("rowsRemoved", "row", "removed", |it| it.rows_removed),
    ("rowsAdded", "row", "added", |it| it.rows_added),
    ("rowsChanged", "row", "changed", |it| it.rows_changed),
];

/// Whether a text is nothing but the name of an action, `drive.file.update`.
fn is_name(text: &str) -> bool {
    text.contains('.')
        && text.split('.').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-'))
        })
}

/// What a capability does, for a person: its text, or what it says of itself.
pub fn capability(
    language: Language,
    id: &str,
    description: Option<&str>,
    input: Option<&Value>,
) -> SharedString {
    let base = id.split(':').next().unwrap_or(id);
    let folder = input.filter(|input| id == "drive.folder.create" && input.get("name").is_some());
    let variant = folder.map(|input| match input["project"] == true {
        true => format!("notices.capability.{id}.sharedDrive"),
        false => format!("notices.capability.{id}.folder"),
    });
    let own = [id, base].map(|id| format!("notices.capability.{id}"));
    if let Some(text) = variant
        .iter()
        .chain(&own)
        .find_map(|id| language.text_if(id))
    {
        return text;
    }
    match description.filter(|text| !text.is_empty() && *text != id && *text != base) {
        Some(description) => description.to_owned().into(),
        None => base.replace(['.', '_', '-'], " ").into(),
    }
}

/// A text that may be the name of an action.
fn plain(language: Language, text: &str) -> SharedString {
    let text = text.strip_prefix("workspace.capability.").unwrap_or(text);
    let named = is_name(text).then(|| language.text_if(&format!("notices.capability.{text}")));
    named.flatten().unwrap_or_else(|| text.to_owned().into())
}

/// One of the sentences that are always the same, or the text as it is.
pub fn sentence(language: Language, text: &str) -> SharedString {
    if let Some((_, id)) = SENTENCES.iter().find(|(known, _)| *known == text) {
        return language.text(&format!("notices.detail.defaultText.{id}"));
    }
    match text.strip_prefix("Action: ").filter(|name| is_name(name)) {
        Some(name) => capability(language, name, None, None),
        None => plain(language, text),
    }
}

/// The kind of an item, for a person.
pub fn kind(language: Language, id: &str, description: Option<&str>) -> SharedString {
    language
        .text_if(&format!("notices.detail.kindName.{id}"))
        .or_else(|| {
            description
                .filter(|text| !text.is_empty() && *text != id)
                .map(|text| text.to_owned().into())
        })
        .unwrap_or_else(|| language.text("notices.detail.notification"))
}

/// Where an item comes from: its kind, or the agent that writes to the person alone.
pub fn source(language: Language, item: &Item) -> SharedString {
    if item.personal_agent.is_some() && item.app == "copilot" && item.category == "message" {
        return language.text("notices.detail.privateAgent");
    }
    kind(language, &item.kind, None)
}

/// The app an item comes from. The shell names those that tell people anything.
pub fn app(language: Language, id: &str) -> SharedString {
    language
        .text_if(&format!("shell.told.{id}"))
        .or_else(|| language.text_if(&format!("notices.source.{id}")))
        .unwrap_or_else(|| id.to_owned().into())
}

/// What the server counted, line by line.
pub fn facts(language: Language, facts: &Facts) -> Vec<SharedString> {
    let touched = facts.sheets_touched.clone().unwrap_or_default().join(", ");
    let line = |line: &String| {
        if facts.kind != "document" {
            return sentence(language, line);
        }
        let id = |id: &str| format!("notices.detail.document.{id}");
        let counted = COUNTS.iter().find_map(|(key, noun, verb, count)| {
            let count = count(facts).filter(|count| *count != 0)?;
            let plural = if count == 1 { "" } else { "s" };
            (*line == format!("{count} {noun}{plural} {verb}")).then_some((key, count))
        });
        if let Some((key, count)) = counted {
            return language.text_with(&id(key), &[("count", count.into())]);
        }
        if !touched.is_empty() && *line == format!("Sheets touched: {touched}") {
            return language.text_with(&id("sheets"), &[("names", touched.as_str().into())]);
        }
        let base = facts.document_kind.as_deref() == Some("base");
        if let Some(names) = line.strip_prefix("Tables touched: ").filter(|_| base) {
            return language.text_with(&id("tables"), &[("names", names.into())]);
        }
        let known = match line.as_str() {
            "Formatting or metadata updated" => "format",
            "Document formatting updated" => "docFormat",
            "Presentation updated" => "presentation",
            "Smart table updated" => "base",
            "No content changes detected" => "none",
            line => match line.strip_suffix(" content updated") {
                Some(kind) if facts.document_kind.as_deref() == Some(kind) => "content",
                _ => return line.to_owned().into(),
            },
        };
        language.text(&id(known))
    };
    facts.summary_lines.iter().map(line).collect()
}
/// The same in one line.
pub fn facts_line(language: Language, of: &Facts) -> SharedString {
    facts(language, of)
        .iter()
        .map(SharedString::as_ref)
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
        .into()
}

/// A title, a body or a reason of an item.
pub fn text(language: Language, item: &Item, text: &str) -> SharedString {
    let document = item.facts.as_ref().filter(|facts| facts.kind == "document");
    if item.kind == PENDING_CHANGE && document.is_some() && item.account.as_deref() == Some(text) {
        // Office once wrote who changed what where the name of the file stands beside it.
        let links = &item.second_level_links;
        let name = links.iter().find(|link| link.kind == "document");
        let author = item
            .provenance
            .as_ref()
            .and_then(|from| from.source_label.as_ref());
        return match (name, author) {
            (Some(name), Some(author)) if text == format!("{author} updated {}", name.label) => {
                name.label.clone().into()
            }
            _ => text.to_owned().into(),
        };
    }
    if item.kind == text {
        return kind(language, text, None);
    }
    if let Some(facts) = &item.facts {
        if facts.capability.as_deref() == Some(text) {
            return capability(language, text, None, None);
        }
        if !facts.summary_lines.is_empty() && facts.summary_lines.join(" \u{b7} ") == text {
            return facts_line(language, facts);
        }
    }
    if text.starts_with("Action: ") {
        return sentence(language, text);
    }
    plain(language, text)
}
pub fn title(language: Language, item: &Item) -> SharedString {
    text(language, item, &item.title)
}

/// `Scout · Ada's agent` in the person's language.
pub fn attribution(language: Language, label: &str) -> SharedString {
    let parts = label
        .strip_suffix("'s agent")
        .and_then(|label| label.rsplit_once(" \u{b7} "));
    match parts {
        Some((name, owner)) => language.text_with(
            "notices.detail.agentAttribution",
            &[("name", name.into()), ("owner", owner.into())],
        ),
        None => label.to_owned().into(),
    }
}

/// Whether something still waits for the person.
pub fn waits(state: &str) -> bool {
    matches!(state, "new" | "presented" | "seen" | "snoozed")
}

/// A link an item may be followed by: a place of the workspace or a page of the web, and nothing a program could
/// hide in it.
pub fn safe(link: Option<&str>) -> Option<&str> {
    let link = link?.trim();
    let inside = link.starts_with('#')
        || (link.starts_with('/') && !link.starts_with("//") && !link.starts_with("/\\"));
    let outside = link.starts_with("https://") || link.starts_with("http://");
    ((inside || outside) && !link.chars().any(char::is_control)).then_some(link)
}

/// Where the changes an agent proposes in a document stand beside what is there. Older items lead to the document
/// itself, which shows nothing of them.
pub fn comparison(item: &Item) -> Option<String> {
    let document = item
        .facts
        .as_ref()
        .is_some_and(|facts| facts.kind == "document");
    let resource = item
        .resource
        .as_ref()
        .filter(|resource| resource.r#type == item.kind)?;
    if !waits(&item.state) || item.kind != PENDING_CHANGE || !document {
        return None;
    }
    let link = |kind: &str| {
        let links = &item.second_level_links;
        let link = links.iter().find(|link| link.kind == kind);
        link.map(|link| link.href.as_str())
    };
    let changes = safe(link("diff"))?;
    if Some(changes) != link("document") {
        return Some(changes.to_owned());
    }
    let route = Route::parse(changes, "").filter(|route| route.query.is_empty())?;
    match route.path.as_slice() {
        [first, file] if first == "file" => {
            let route = Route::of(["file", file]).with("compareChange", resource.id.clone());
            Some(format!("/{route}"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_api::notifications::attention_list::{Provenance, SecondLevelLink};
    use ows_api::notifications::notification_list::Resource;

    fn learn() {
        ows_ui::texts::add(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
        );
    }

    fn change() -> Item {
        let link = |kind: &str| SecondLevelLink {
            kind: kind.into(),
            label: "Budget".into(),
            href: "/#/file/f1".into(),
        };
        Item {
            kind: PENDING_CHANGE.into(),
            state: "new".into(),
            account: Some("Scout updated Budget".into()),
            resource: Some(Resource {
                r#type: PENDING_CHANGE.into(),
                id: "c1".into(),
            }),
            facts: Some(Facts {
                kind: "document".into(),
                cells_changed: Some(2),
                summary_lines: vec!["2 cells changed".into(), "Presentation updated".into()],
                ..Default::default()
            }),
            provenance: Some(Provenance {
                source_label: Some("Scout".into()),
                ..Default::default()
            }),
            second_level_links: vec![link("diff"), link("document")],
            ..Default::default()
        }
    }

    #[test]
    fn what_the_server_counted_is_said_in_words() {
        learn();
        let item = change();
        let said = facts_line(Language::Chinese, item.facts.as_ref().expect("facts"));
        assert_eq!(
            said,
            "\u{4fee}\u{6539}\u{4e86} 2 \u{4e2a}\u{5355}\u{5143}\u{683c} \u{b7} \u{66f4}\u{65b0}\u{4e86}\u{6f14}\u{793a}\u{6587}\u{7a3f}"
        );
        let joined = "2 cells changed \u{b7} Presentation updated";
        assert_eq!(
            text(Language::English, &item, joined),
            "2 cells changed \u{b7} Presentation updated"
        );
        assert_eq!(
            text(Language::English, &item, "Scout updated Budget"),
            "Budget"
        );
    }

    #[test]
    fn names_of_actions_are_said_in_words() {
        learn();
        let say = |text| sentence(Language::English, text).to_string();
        assert_eq!(say("Action: mail.message.send"), "Send an email");
        assert_eq!(say("Approve"), "Approve");
        assert_eq!(say("notes.txt"), "notes.txt");
        let label = |input| capability(Language::English, "drive.folder.create", None, input);
        let drive = serde_json::json!({ "name": "x", "project": true });
        assert_eq!(label(Some(&drive)), "Create a shared drive");
        assert_eq!(
            capability(Language::English, "crm.deal.close", None, None),
            "crm deal close"
        );
    }

    #[test]
    fn a_comparison_leads_to_the_change() {
        assert_eq!(
            comparison(&change()).as_deref(),
            Some("/#/file/f1?compareChange=c1")
        );
        let decided = Item {
            state: "decided".into(),
            ..change()
        };
        assert_eq!(comparison(&decided), None);
    }

    #[test]
    fn a_link_leads_nowhere_strange() {
        assert_eq!(safe(Some("/#/chat/a")), Some("/#/chat/a"));
        assert_eq!(
            safe(Some("https://example.com")),
            Some("https://example.com")
        );
        for link in [
            "//example.com",
            "/\\example.com",
            "javascript:x",
            "file:///x",
        ] {
            assert_eq!(safe(Some(link)), None, "{link}");
        }
    }
}

//! A piece of text the workspace's search found in one of its apps, and the way to exactly where it stands. Search and
//! every answer that names its sources give them, so the apps that show either share this. The addresses are those of
//! platform/core/src/anchors.ts.

use crate::{
    look::Paints,
    parts::{quiet, row, symbol},
    route::Route,
    when::When,
    workspace::{Words, open},
};
use gpui::{
    AnyElement, App, HighlightStyle, IntoElement, Role, SharedString, StyledText, div, prelude::*,
    px,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Passage {
    pub id: String,
    pub resource: Resource,
    /// Where in the resource: its `kind` says which other fields it has.
    pub anchor: Map<String, Value>,
    pub revision: String,
    pub text: String,
    /// Zero where nobody knows.
    pub updated_at: i64,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Resource {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub workspace: String,
}

/// The kind of resource a file of Drive is.
pub const FILE: &str = "drive.file";

/// An app's icon by the module a passage comes from.
const ICONS: [(&str, &str); 11] = [
    ("automation", "database"),
    ("calendar", "calendar_month"),
    ("chat", "chat"),
    ("contacts", "contacts"),
    ("drive", "hard_drive"),
    ("mail", "mail"),
    ("minutes", "notes"),
    ("projects", "account_tree"),
    ("sites", "web"),
    ("todos", "task_alt"),
    ("transcription", "videocam"),
];

impl Passage {
    /// The module it comes from: `drive` of `drive.file`.
    pub fn module(&self) -> &str {
        self.resource.kind.split('.').next().unwrap_or_default()
    }
    pub fn is_file(&self) -> bool {
        self.resource.kind == FILE
    }
    pub fn kind(&self) -> &str {
        self.say("kind").unwrap_or_default()
    }
    fn say(&self, name: &str) -> Option<&str> {
        self.anchor.get(name)?.as_str().filter(|it| !it.is_empty())
    }
    fn number(&self, name: &str) -> Option<i64> {
        self.anchor.get(name)?.as_i64()
    }

    /// Where it stands, or nothing where the workspace has no place for it.
    pub fn route(&self) -> Option<Route> {
        let mut route = match self.kind() {
            "minutes" | "source" => return Route::parse(self.say("href")?, ""),
            "message" => {
                let mut route = Route::of(["chat", "c", self.say("conversation")?]);
                if let Some(thread) = self.say("thread") {
                    route.path.extend(["t".to_owned(), thread.to_owned()]);
                }
                route
                    .path
                    .extend(["m".to_owned(), self.resource.id.clone()]);
                return Some(route);
            }
            "mailPart" => Route::of(["mail", "message", self.say("messageId")?])
                .with("mailbox", self.say("mailboxId").unwrap_or_default())
                .with("part", self.say("mimePart").unwrap_or_default())
                .with(
                    "offset",
                    self.number("startOffset").unwrap_or(0).to_string(),
                ),
            "transcriptSegment" => {
                let revision = self.say("transcriptRevision")?;
                Route::of(["meet", "transcript", &self.resource.id, revision])
                    .with("segment", self.say("segmentId")?)
                    .with("callId", self.say("callId")?)
                    .with("startMs", self.number("startMs")?.to_string())
                    .with("endMs", self.number("endMs")?.to_string())
                    .with("passage", &*self.id)
            }
            "calendarEvent" => {
                let day = self.say("occurrence").and_then(|at| at.get(..10));
                let route = match day {
                    Some(day) => Route::of(["calendar", "day", day]),
                    None => Route::of(["calendar"]),
                };
                let route = route
                    .with("event", self.say("eventId")?)
                    .with("calendar", self.say("calendarId")?);
                match self.say("occurrence") {
                    Some(at) => route.with("occurrence", at).with("start", at),
                    None => route,
                }
            }
            "task" => Route::of(["calendar", "tasks", "item", self.say("taskId")?])
                .with("list", self.say("listId")?),
            "decision" => return Some(Route::of(["projects", self.say("decisionId")?])),
            "outsideRecord" => Route::of(["flows", "external-ref"])
                .with("connection", self.say("connectionId")?)
                .with("record", self.say("recordId")?),
            _ if self.is_file() => {
                Route::of(["file", &self.resource.id]).with("passage", &*self.id)
            }
            _ => return None,
        };
        if (self.is_file() || self.kind() == "mailPart") && !self.revision.is_empty() {
            route = route.with("revision", &*self.revision);
        }
        Some(route)
    }

    /// The page of a PDF it is on, the first being 1.
    pub fn page(&self) -> Option<usize> {
        let page = self.number("page").filter(|_| self.kind() == "page")?;
        usize::try_from(page).ok()
    }

    /// Where in the resource, in words: a cell, a page, or the minute of a recording.
    pub fn position(&self, cx: &App) -> Option<SharedString> {
        let cell = |column: &str, row: &str| {
            let (column, row) = (self.number(column)?, self.number(row)?);
            Some(format!("{}{}", column_name(column), row + 1))
        };
        Some(match self.kind() {
            "cell" => cell("column", "row")?.into(),
            "range" => format!(
                "{}\u{2013}{}",
                cell("startColumn", "startRow")?,
                cell("endColumn", "endRow")?
            )
            .into(),
            "page" => cx.text_with(
                "ui.passage.page",
                &[("number", self.number("page")?.into())],
            ),
            "minutes" | "transcriptSegment" => {
                let seconds = self.number("startMs")? / 1000;
                format!("{}:{:02}", seconds / 60, seconds % 60).into()
            }
            _ => return None,
        })
    }

    /// Which app it comes from, in words.
    pub fn source(&self, cx: &App) -> SharedString {
        match self.resource.kind.as_str() {
            "projects.policy" => cx.text("ui.source.policies"),
            _ => source_name(self.module(), cx),
        }
    }
}

/// The name of an app that search looks in.
pub fn source_name(module: &str, cx: &App) -> SharedString {
    if ICONS.iter().any(|(known, _)| *known == module) {
        cx.text(&format!("ui.source.{module}"))
    } else {
        SharedString::from(module.to_owned())
    }
}
pub fn source_icon(module: &str) -> &'static str {
    ICONS
        .iter()
        .find(|(known, _)| *known == module)
        .map_or("article", |(_, icon)| icon)
}

/// The letters over a sheet's column: 0 is A, 26 is AA.
fn column_name(column: i64) -> String {
    let (mut name, mut rest) = (String::new(), column + 1);
    while rest > 0 {
        name.insert(0, char::from(b'A' + ((rest - 1) % 26) as u8));
        rest = (rest - 1) / 26;
    }
    name
}

/// Where the words of a search stand in a text, for marking them.
pub fn marks(text: &str, query: &str) -> Vec<std::ops::Range<usize>> {
    let lower = text.to_lowercase();
    // Where writing small changes the length of a letter, the places would not fit: nothing is marked.
    if lower.len() != text.len() {
        return vec![];
    }
    let mut found: Vec<_> = query
        .to_lowercase()
        .split_whitespace()
        .flat_map(|word| {
            let word = word.to_owned();
            lower
                .match_indices(&word)
                .map(|(at, word)| at..at + word.len())
                .collect::<Vec<_>>()
        })
        .filter(|range| text.is_char_boundary(range.start) && text.is_char_boundary(range.end))
        .collect();
    found.sort_by_key(|range| range.start);
    let mut out: Vec<std::ops::Range<usize>> = vec![];
    for range in found {
        match out.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => out.push(range),
        }
    }
    out
}

/// A text with the words of a search marked.
pub fn marked(text: impl Into<SharedString>, query: &str, cx: &App) -> impl IntoElement {
    let text = text.into();
    let style = HighlightStyle {
        background_color: Some(cx.paint().warning_container),
        ..Default::default()
    };
    let marks = marks(&text, query)
        .into_iter()
        .map(move |range| (range, style))
        .collect::<Vec<_>>();
    StyledText::new(text).with_highlights(marks)
}

/// A source as a line that opens where it stands: what it is called, which app it is from, when it changed, and the
/// text that was found. `number` is how the answer over it cites it.
pub fn source_line(
    passage: &Passage,
    name: Option<SharedString>,
    number: Option<usize>,
    query: &str,
    cx: &App,
) -> AnyElement {
    let paint = cx.paint();
    let text = passage.text.trim();
    let first = text.lines().next().unwrap_or_default().trim();
    let titled = name.is_none() && !first.is_empty() && first.chars().count() <= 120;
    let title = match name {
        Some(name) => name,
        None if titled => SharedString::from(first.to_owned()),
        None => passage.source(cx),
    };
    // What the title says already is not said again.
    let rest = if first == title.as_ref() {
        text[first.len()..].trim()
    } else {
        text
    };
    let shown: String = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    let route = passage.route();
    let about = [
        Some(passage.source(cx)),
        passage.position(cx),
        (passage.updated_at > 0).then(|| cx.short(passage.updated_at)),
    ];
    let about = about
        .into_iter()
        .flatten()
        .map(|part| part.to_string())
        .collect::<Vec<_>>()
        .join(" \u{00b7} ");
    div()
        .id(SharedString::from(format!("source {}", passage.id)))
        .role(Role::Link)
        .w_full()
        .p(px(8.))
        .rounded(px(8.))
        .when(route.is_some(), |line| {
            line.cursor_pointer()
                .hover(|line| line.bg(paint.surface_container))
        })
        .child(
            row()
                .gap(px(8.))
                .children(number.map(|number| quiet(format!("[{number}]"), cx).flex_none()))
                .child(symbol(source_icon(passage.module())).size(px(18.)))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(marked(title, query, cx)),
                )
                .child(quiet(about, cx).flex_none().text_size(px(12.))),
        )
        .when(!shown.is_empty(), |line| {
            line.child(
                div()
                    .pt(px(2.))
                    .pl(px(26.))
                    .text_size(px(13.))
                    .text_color(paint.on_surface_variant)
                    .line_clamp(3)
                    .child(marked(shown, query, cx)),
            )
        })
        .on_click(move |_, window, cx| {
            if let Some(route) = route.clone() {
                open(route, window, cx);
            }
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn passage(kind: &str, id: &str, anchor: Value) -> Passage {
        let passage = json!({
            "id": "p1", "resource": { "type": kind, "id": id }, "anchor": anchor, "revision": "3",
        });
        serde_json::from_value(passage).unwrap()
    }

    #[test]
    fn a_passage_leads_to_where_it_stands() {
        let route = |kind, id, anchor| passage(kind, id, anchor).route().map(|it| it.to_string());
        assert_eq!(
            route(
                "drive.file",
                "a",
                json!({ "kind": "cell", "row": 2, "column": 27 })
            ),
            Some("#/file/a?passage=p1&revision=3".into())
        );
        assert_eq!(
            route(
                "chat.message",
                "m",
                json!({ "kind": "message", "conversation": "c", "thread": "t" })
            ),
            Some("#/chat/c/c/t/t/m/m".into())
        );
        assert_eq!(
            route(
                "todos.item",
                "x",
                json!({ "kind": "task", "taskId": "x", "listId": "l" })
            ),
            Some("#/calendar/tasks/item/x?list=l".into())
        );
        assert_eq!(
            route(
                "minutes.summary",
                "x",
                json!({ "kind": "minutes", "href": "https://example.com" })
            ),
            None,
            "a source leads nowhere outside the workspace"
        );
    }

    #[test]
    fn columns_are_named_as_a_sheet_names_them() {
        assert_eq!(
            [0, 25, 26, 701, 702].map(column_name),
            ["A", "Z", "AA", "ZZ", "AAA"]
        );
    }

    #[test]
    fn the_words_of_a_search_are_marked_once() {
        assert_eq!(marks("Plan the planning", "plan PLANNING"), [0..4, 9..17]);
        assert!(marks("nothing", "").is_empty());
    }
}

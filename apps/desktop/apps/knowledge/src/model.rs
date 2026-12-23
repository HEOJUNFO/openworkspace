//! What the workspace answers about notebooks and searches, as far as this app draws it: `platform/core/src/knowledge.ts`.

use crate::cited::one_line;
use ows_api::{
    Capability,
    knowledge::{
        Answer as Ask, ExpertiseMine, ExpertiseSearch, NotebookAsk, NotebookGet, NotebookList,
        PassageGet, Search,
    },
};
use ows_client::{Api, CallError};
use ows_ui::{
    Answer,
    passage::{Passage, Resource},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// Calls a capability whose answer is read here, where only a part of it is drawn.
pub fn ask<T: DeserializeOwned>(api: &Api, id: &str, input: &Value) -> Answer<T> {
    let answer = api.call_value(id, input)?;
    serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))
}

/// A notebook as the list has it, and with its sources and notes once it is open.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Notebook {
    pub id: String,
    pub title: String,
    pub description: String,
    pub source_count: i64,
    pub note_count: i64,
    pub version: i64,
    pub sources: Vec<Source>,
    pub notes: Vec<Note>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    /// `resource` for something of the workspace, `note` for a text that was pasted.
    pub kind: String,
    pub title: String,
    pub resource: Option<Resource>,
    pub content: Option<String>,
    /// False where the person may no longer read it.
    pub readable: Option<bool>,
}
impl Source {
    pub fn is_readable(&self) -> bool {
        self.readable != Some(false)
    }
}
/// A briefing that was written from the sources.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub content: String,
    pub citations: Vec<Citation>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Citation {
    pub number: i64,
    pub source_title: String,
    pub href: Option<String>,
    pub excerpt: String,
}
/// An answer from the sources of a notebook.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Grounded {
    pub found: bool,
    pub answer: Option<String>,
    pub citations: Vec<Citation>,
    pub excluded_sources: i64,
}

#[derive(Deserialize)]
struct Notebooks {
    notebooks: Vec<Notebook>,
}
pub fn notebooks(api: &Api) -> Answer<Vec<Notebook>> {
    ask::<Notebooks>(api, NotebookList::ID, &json!({})).map(|all| all.notebooks)
}
pub fn notebook(api: &Api, id: &str) -> Answer<Notebook> {
    ask(api, NotebookGet::ID, &json!({ "id": id }))
}
pub fn ask_notebook(api: &Api, id: &str, question: &str, sources: &[String]) -> Answer<Grounded> {
    let input = json!({ "notebookId": id, "question": question, "sourceIds": sources });
    ask(api, NotebookAsk::ID, &input)
}

/// One page of what a search found.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Page {
    pub passages: Vec<Passage>,
    pub next_cursor: Option<String>,
    /// Apps that did not answer this time.
    pub unavailable_modules: Vec<String>,
}
pub fn search(api: &Api, input: &Value) -> Answer<Page> {
    ask(api, Search::ID, input)
}
/// An answer to the words of a search, from what it found.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Answered {
    pub found: bool,
    pub answer: Option<String>,
    pub sources: Vec<Passage>,
}
pub fn answer(api: &Api, input: &Value) -> Answer<Answered> {
    ask(api, Ask::ID, input)
}

/// What someone wrote or said that suggests them to colleagues who look for the subject.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Contribution {
    /// Names the entry when it is hidden or shown again.
    pub relation: String,
    pub subject: String,
    pub role: String,
    pub hidden: bool,
    pub person: Someone,
    pub source: From,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Someone {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct From {
    pub resource: Resource,
    pub passage: Option<Value>,
}
impl Contribution {
    /// The passage it comes from, for the way there. The workspace names its resource beside it.
    pub fn passage(&self) -> Passage {
        let anchor = self.source.passage.as_ref().map(|it| it["anchor"].clone());
        Passage {
            resource: self.source.resource.clone(),
            anchor: anchor
                .and_then(|anchor| serde_json::from_value(anchor).ok())
                .unwrap_or_default(),
            ..Passage::default()
        }
    }
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Contributions {
    pub enabled: bool,
    pub entries: Vec<Contribution>,
    pub next_cursor: Option<String>,
}
pub fn contributions(api: &Api, cursor: Option<&str>) -> Answer<Contributions> {
    let input = cursor.map_or(json!({}), |cursor| json!({ "cursor": cursor }));
    ask(api, ExpertiseMine::ID, &input).map(|page| with_subjects(api, page))
}
pub fn colleagues(api: &Api, about: &str) -> Answer<Contributions> {
    let found = ask(api, ExpertiseSearch::ID, &json!({ "query": about }))?;
    Ok(with_subjects(api, found))
}

/// What the workspace calls a source that has no name of its own.
const NAMELESS: [&str; 5] = ["Document", "Message", "Todo", "ActionItem", "Project"];

/// Names the sources without a name by what they say: that it is a to-do tells nobody what someone knows about.
fn with_subjects(api: &Api, mut page: Contributions) -> Contributions {
    for entry in &mut page.entries {
        let id = entry.source.passage.as_ref().map(|passage| &passage["id"]);
        let (true, Some(id)) = (NAMELESS.contains(&entry.subject.as_str()), id) else {
            continue;
        };
        // One that cannot be read any more keeps the word it has.
        let input = json!({ "id": id });
        if let Ok(passage) = ask::<Passage>(api, PassageGet::ID, &input) {
            entry.subject = one_line(&passage.text);
        }
    }
    page
}

/// Whether a capability that asks a model can be used now, and the workspace's reason where it cannot.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Ready {
    /// Nothing is known yet: nothing is offered, and nothing is said.
    #[default]
    Unknown,
    Yes,
    No(Option<String>),
}
impl Ready {
    pub fn ask(api: &Api, id: &str) -> Self {
        let path = format!("/workspace-api/capabilities?availability={id}");
        let known: Answer<Vec<Value>> = api.get(&path);
        let Ok(known) = known else {
            return Self::Unknown;
        };
        let state = known
            .iter()
            .find(|one| one["id"] == id)
            .map(|one| &one["availability"]);
        match state {
            Some(state) if state["state"] == "ready" => Self::Yes,
            Some(state) => Self::No(state["reason"].as_str().map(str::to_owned)),
            None => Self::No(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contribution_leads_to_the_message_it_was_said_in() {
        let entry: Contribution = serde_json::from_value(json!({
            "relation": "r1", "subject": "Solar roofs", "role": "author", "hidden": false,
            "person": { "id": "p1", "name": "Ada" },
            "source": {
                "resource": { "type": "chat.message", "id": "m1", "workspace": "w" },
                "origin": "author",
                "passage": { "id": "x", "anchor": { "kind": "message", "conversation": "c1" } },
            },
        }))
        .unwrap();
        let route = entry.passage().route().unwrap();
        assert_eq!(route.path, ["chat", "c", "c1", "m", "m1"]);
    }
}

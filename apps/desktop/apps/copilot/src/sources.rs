//! What a question may be limited to: the workspace's own sources, the accounts that are connected, and projects.
//! The assistant then searches there and nowhere else. The page's are modules/copilot/client/turn-sources.ts and
//! ProjectMentions.tsx.

use ows_api::{
    automation::{
        ConnectionOperations, ConnectionOperationsInput, ConnectorList, ConnectorListInput,
    },
    copilot::{
        run_start::{Mention, SourceSelectionItem},
        session_read::Turn,
    },
    knowledge::{SourceList, SourceListInput},
};
use ows_client::Api;
use ows_ui::{Answer, Language};
use serde::Deserialize;
use serde_json::json;

/// As many as one question is limited to.
pub const MOST: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A kind of thing in the workspace, such as `mail.message`.
    Workspace(String),
    /// An account of another service.
    Connection {
        connector: String,
        connection: String,
        authorization: Option<String>,
    },
    Project {
        id: String,
        /// Where it came along with a record that names it: since when it does.
        linked_since: Option<i64>,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub kind: Kind,
    pub name: String,
    /// Which account, or whose project.
    pub detail: String,
    pub icon: &'static str,
}

impl Source {
    pub fn is_project(&self) -> bool {
        matches!(self.kind, Kind::Project { .. })
    }
    pub fn title(&self) -> String {
        if self.detail.is_empty() || self.is_project() {
            self.name.clone()
        } else {
            format!("{} \u{b7} {}", self.name, self.detail)
        }
    }
    /// The word a project has in the question itself.
    pub fn mention(&self) -> String {
        format!("@{}", self.name)
    }

    /// The source as the workspace takes it. A project says where the question names it.
    pub fn selection(&self, prompt: &str) -> SourceSelectionItem {
        match &self.kind {
            Kind::Workspace(kind) => SourceSelectionItem {
                kind: "workspace".into(),
                r#type: Some(kind.clone()),
                ..Default::default()
            },
            Kind::Connection {
                connector,
                connection,
                authorization,
            } => SourceSelectionItem {
                kind: "connection".into(),
                connector: Some(connector.clone()),
                connection: Some(connection.clone()),
                authorization: authorization.clone(),
                ..Default::default()
            },
            Kind::Project { id, linked_since } => {
                let mention = self.mention();
                // The workspace counts as the page does, in units of UTF-16.
                let units = |text: &str| text.encode_utf16().count() as i64;
                let mentions = prompt.match_indices(&mention).map(|(at, word)| {
                    let start = units(&prompt[..at]);
                    let end = start + units(word);
                    Mention { start, end }
                });
                let mentions: Vec<_> = mentions.collect();
                SourceSelectionItem {
                    kind: "project".into(),
                    project_id: Some(id.clone()),
                    linked_since: *linked_since,
                    mentions: (!mentions.is_empty()).then_some(mentions),
                    ..Default::default()
                }
            }
        }
    }
}

/// How a kind of thing is called, its icon, and its place in the list. What only a project's own list offers has none.
fn known(kind: &str) -> Option<(&'static str, &'static str, usize)> {
    Some(match kind {
        "drive.file" => ("copilot.source.files", "folder", 0),
        "calendar.event" => ("copilot.source.calendar", "calendar_month", 1),
        "mail.message" => ("copilot.source.mail", "mail", 2),
        "chat.message" => ("copilot.source.chat", "forum", 3),
        "todos.item" => ("copilot.source.tasks", "task_alt", 4),
        "contacts.contact" => ("copilot.source.contacts", "contacts", 5),
        "projects.policy" => ("copilot.source.policies", "menu_book", 6),
        "minutes.summary" => ("copilot.source.minutes", "list_alt", 7),
        "transcription.transcript" => ("copilot.source.transcripts", "record_voice_over", 8),
        "sites.site" => ("copilot.source.sites", "web", 9),
        "automation.externalRef" => ("copilot.source.externalRecords", "open_in_new", 10),
        _ => return None,
    })
}
/// The name of a kind of thing, for what an answer cites.
pub fn name_of(kind: &str, language: Language) -> (String, &'static str) {
    let (id, icon, _) = known(kind).unwrap_or(("copilot.source.unnamed", "draft", 0));
    (language.text(id).to_string(), icon)
}

/// Reads what a question may be limited to. What cannot be read is left out: the question is asked without it.
pub fn read(api: &Api, language: Language) -> Answer<Vec<Source>> {
    let workspace = api.call::<SourceList>(&SourceListInput {})?;
    let mut own: Vec<_> = (workspace.sources.into_iter())
        .filter_map(|source| {
            let (id, icon, place) = known(&source.r#type)?;
            let name = language.text(id).to_string();
            let kind = Kind::Workspace(source.r#type);
            let detail = String::new();
            Some((
                place,
                Source {
                    kind,
                    name,
                    detail,
                    icon,
                },
            ))
        })
        .collect();
    own.sort_by_key(|(place, _)| *place);
    let mut all: Vec<_> = own.into_iter().map(|(_, source)| source).collect();
    all.extend(connections(api, language).unwrap_or_default());
    Ok(all)
}

fn connections(api: &Api, language: Language) -> Answer<Vec<Source>> {
    let input = ConnectionOperationsInput {
        for_question: Some(true),
    };
    let operations = api.call::<ConnectionOperations>(&input)?;
    if operations.is_empty() {
        return Ok(vec![]);
    }
    let offered = api
        .call::<ConnectorList>(&ConnectorListInput {})
        .map_or(vec![], |answer| answer.connectors);
    let mut found: Vec<Source> = vec![];
    for one in operations.into_iter().filter(|one| one.reads) {
        let connector = offered.iter().find(|offer| offer.id == one.connector);
        // An interface the organization declared itself is not in the list of connectors.
        if connector.is_none() && !one.connector.starts_with("api:") {
            continue;
        }
        let own = connector.and_then(|connector| connector.connection.as_ref());
        let own = own.filter(|own| own.id == one.connection);
        let shared = connector.and_then(|connector| {
            let mut shared = connector.organization.iter();
            shared.find(|shared| shared.id == one.connection)
        });
        let open = one.connection == one.connector;
        let connected = own.is_none_or(|own| own.state == "connected");
        let reachable = own.is_some() || shared.is_some() || open;
        if connector.is_some_and(|connector| !(connector.enabled && connected && reachable)) {
            continue;
        }
        let account = own.and_then(|own| own.account.clone());
        let detail = account
            .or_else(|| shared.map(|shared| shared.name.clone()))
            .unwrap_or_else(|| {
                let id = match one.kind.as_str() {
                    _ if open => "copilot.source.noAccount",
                    "personal" => "copilot.source.personalAccount",
                    _ => "copilot.source.organizationAccount",
                };
                language.text(id).to_string()
            });
        let source = Source {
            kind: Kind::Connection {
                connector: one.connector,
                connection: one.connection,
                authorization: one.authorization,
            },
            name: one.connector_name,
            detail,
            icon: "link",
        };
        // Each account once, however much of it can be read.
        if !found.contains(&source) {
            found.push(source);
        }
    }
    Ok(found)
}

#[derive(Deserialize)]
struct Project {
    id: String,
    title: String,
    owner: Option<String>,
}
#[derive(Deserialize)]
struct Projects {
    suggestions: Vec<Project>,
}

/// The projects a question was about. The next one stays with them until the person leaves them.
#[derive(Clone)]
pub struct Kept {
    pub run: String,
    pub projects: Vec<Source>,
}

pub fn kept(run: &Turn) -> Option<Kept> {
    let cited = |id: &Option<String>| {
        let mut cited = run.source_citations.iter().flatten();
        cited.find(|one| one.kind == "project" && one.project_id == *id)
    };
    let chosen = run.source_selection.iter().flatten();
    let projects = chosen.filter_map(|one| {
        let id = one.project_id.clone()?;
        // One that may no longer be read has no name.
        let name = cited(&one.project_id).and_then(|cited| cited.title.clone());
        Some(Source {
            kind: Kind::Project {
                id,
                linked_since: one.linked_since,
            },
            name: name.unwrap_or_default(),
            detail: String::new(),
            icon: "assignment",
        })
    });
    let projects: Vec<_> = projects.collect();
    (!projects.is_empty()).then(|| Kept {
        run: run.id.clone(),
        projects,
    })
}

/// The projects that fit a word, the person's own first.
pub fn projects(api: &Api, query: &str) -> Answer<Vec<Source>> {
    let input = json!({ "suggest": true, "query": query, "limit": 8 });
    let answer = api.call_value("projects.project.list", &input)?;
    let projects = serde_json::from_value::<Projects>(answer).map_or(vec![], |all| all.suggestions);
    let projects = projects.into_iter().map(|project| Source {
        kind: Kind::Project {
            id: project.id,
            linked_since: None,
        },
        name: project.title,
        detail: project.owner.unwrap_or_default(),
        icon: "assignment",
    });
    Ok(projects.collect())
}

/// A project by its id, for a question that begins in another app.
pub fn project(api: &Api, id: &str) -> Answer<Source> {
    let found = api.call_value("projects.project.get", &json!({ "projectId": id }))?;
    let name = found["title"].as_str().unwrap_or_default().to_owned();
    Ok(Source {
        kind: Kind::Project {
            id: id.to_owned(),
            linked_since: None,
        },
        name,
        detail: String::new(),
        icon: "assignment",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_says_where_the_question_names_it() {
        let source = Source {
            kind: Kind::Project {
                id: "p".into(),
                linked_since: None,
            },
            name: "Line 4".into(),
            detail: String::new(),
            icon: "assignment",
        };
        let selection = source.selection("\u{1f600} How is @Line 4?");
        let mentions = selection.mentions.unwrap();
        assert_eq!((mentions[0].start, mentions[0].end), (10, 17));
        assert_eq!(selection.project_id.as_deref(), Some("p"));
    }
}

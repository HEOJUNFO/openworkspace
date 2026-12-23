//! What the person had open before they came to Copilot, which a question can be about: a file, a project, a
//! conversation. It is offered by its name, and goes with a question only once the person takes it. The question then
//! says where the content is; Copilot reads it with the person's own rights.

use crate::attach::icon_of;
use ows_api::copilot::{
    ContextResolve, ContextResolveInput,
    run_start::{ContentRef, Context, Resource},
};
use ows_client::{Api, api::Answer};
use ows_ui::Route;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct OnScreen {
    /// The name it has, or the text id of what it is where it has none.
    pub name: Result<String, &'static str>,
    pub icon: &'static str,
    pub context: Context,
}

#[derive(Deserialize)]
struct Opened {
    name: String,
    kind: String,
    #[serde(rename = "mediaType")]
    media_type: Option<String>,
}

/// How a place is described: its module, which part of it, and what is read there.
struct Place {
    module: &'static str,
    provider: String,
    surface: String,
    resource: (&'static str, String),
    read: (&'static str, Value),
    icon: &'static str,
    word: &'static str,
}

fn file(id: &str, opened: &Opened) -> Place {
    let pdf = opened.media_type.as_deref() == Some("application/pdf");
    let read = match opened.kind.as_str() {
        "doc" | "smartdoc" => "office.doc.read",
        "sheet" => "office.sheet.read",
        "slide" => "office.slide.read",
        "board" => "office.board.read",
        "base" => "office.base.read",
        _ if pdf => "drive.pdf.read",
        _ => "drive.file.read",
    };
    let (module, _) = read.split_once('.').unwrap_or((read, ""));
    let (provider, surface) = match module {
        "office" => (format!("office.{}", opened.kind), opened.kind.clone()),
        _ if pdf => ("drive.pdf".to_owned(), "drive:pdf".to_owned()),
        _ => ("drive.file".to_owned(), "drive:file".to_owned()),
    };
    Place {
        module,
        provider,
        surface: format!("{surface}:{id}"),
        resource: ("drive.file", id.to_owned()),
        read: (read, json!({ "id": id })),
        icon: icon_of(&opened.name, &opened.kind),
        word: "copilot.context.resource",
    }
}

/// What a question can be about at an address, apart from files. A place that only lists things is none.
fn place(route: &Route) -> Option<Place> {
    let parts: Vec<_> = route.path.iter().map(String::as_str).collect();
    let place = match parts[..] {
        ["projects", "p", id] => Place {
            module: "projects",
            provider: "projects.project".into(),
            surface: route.to_string(),
            resource: ("projects.project", id.to_owned()),
            read: ("projects.project.get", json!({ "projectId": id })),
            icon: "assignment",
            word: "copilot.context.project",
        },
        ["mail", mailbox, _, message] => Place {
            module: "mail",
            provider: "mail.thread".into(),
            surface: "mail:conversation".into(),
            resource: ("mail.mailbox", mailbox.to_owned()),
            read: (
                "mail.thread.get",
                json!({ "mailbox": mailbox, "message": message }),
            ),
            icon: "mail",
            word: "copilot.context.mail",
        },
        ["chat", room, ..] if !LISTS.contains(&room) => Place {
            module: "chat",
            provider: "chat.conversation".into(),
            surface: "chat:conversation".into(),
            resource: ("chat.conversation", room.to_owned()),
            read: (
                "chat.message.list",
                json!({ "conversation": room, "forAssistant": true }),
            ),
            icon: "chat_bubble",
            word: "copilot.context.chat",
        },
        _ => return None,
    };
    Some(place)
}
/// The parts of Chat that are no conversation.
const LISTS: [&str; 8] = [
    "home", "mentions", "starred", "browse", "threads", "search", "app", "agent",
];

/// Whether a question can be about what is at an address, as far as the address says.
pub fn about(route: &Route) -> bool {
    matches!(&route.path[..], [first, _] if first == "file") || place(route).is_some()
}

/// Asks the workspace what is at an address, and whether the person may read it.
pub fn read(api: &Api, route: &Route, workspace: &str) -> Answer<Option<OnScreen>> {
    let mut named = None;
    let place = match &route.path[..] {
        [first, id] if first == "file" => {
            let opened = api.get::<Opened>(&format!("/workspace-api/files/{id}"))?;
            let place = file(id, &opened);
            named = Some(opened.name);
            place
        }
        _ => match place(route) {
            Some(place) => place,
            None => return Ok(None),
        },
    };
    let now = jiff::Timestamp::now().as_millisecond();
    let resource = Resource {
        workspace: workspace.to_owned(),
        r#type: place.resource.0.into(),
        id: place.resource.1,
        source: None,
    };
    let context = Context {
        schema_version: 1.,
        context_id: format!("desktop-{now}"),
        workspace_id: workspace.to_owned(),
        module_id: place.module.into(),
        surface_id: place.surface,
        resources: vec![resource.clone()],
        captured_at: now as f64,
        content_refs: Some(vec![ContentRef {
            resource,
            capability: place.read.0.into(),
            input: place.read.1,
            description: "what the person has open".into(),
        }]),
        provider_id: place.provider,
        ..Default::default()
    };
    let input = ContextResolveInput {
        context: context.clone(),
    };
    let resolved = api.call::<ContextResolve>(&input)?;
    let Some(main) = resolved.resources.into_iter().next() else {
        return Ok(None);
    };
    Ok(Some(OnScreen {
        name: named.or(main.name).ok_or(place.word),
        icon: place.icon,
        context,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_can_be_about_a_thing_and_not_about_a_list() {
        let at = |address: &str| about(&Route::parse(address, "").unwrap());
        assert!(at("#/file/a"));
        assert!(at("#/projects/p/a?section=progress"));
        assert!(at("#/chat/room"));
        assert!(at("#/mail/ada@example.com/inbox/m"));
        for list in ["#/drive", "#/chat/mentions", "#/projects", "#/mail/a/inbox"] {
            assert!(!at(list), "{list}");
        }
    }

    #[test]
    fn a_file_is_read_by_what_it_is() {
        let of = |kind: &str, media: Option<&str>| {
            let opened = Opened {
                name: "A".into(),
                kind: kind.into(),
                media_type: media.map(str::to_owned),
            };
            let place = file("x", &opened);
            (place.provider, place.surface, place.read.0)
        };
        let sheet = ("office.sheet".into(), "sheet:x".into(), "office.sheet.read");
        assert_eq!(of("sheet", None), sheet);
        let pdf = ("drive.pdf".into(), "drive:pdf:x".into(), "drive.pdf.read");
        assert_eq!(of("file", Some("application/pdf")), pdf);
        assert_eq!(of("file", None).2, "drive.file.read");
    }
}

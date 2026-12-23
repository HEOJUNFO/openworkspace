//! What the person answers for in each app, read as them.

use crate::{
    data::{each, listed, room_name, waiting_requests},
    file::{self, File},
};
use ows_api::{
    OrId, admin, approvals, automation, calendar, chat, identity, organization, projects,
};
use ows_client::Api;
use ows_ui::{Answer, route::encode};
use serde::Deserialize;

/// The apps that have something to answer for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Requests,
    Agents,
    Groups,
    Chat,
    Calendar,
    Drive,
    Approvals,
    Flows,
    Projects,
    Admin,
}
impl Source {
    pub const ALL: [Self; 10] = [
        Self::Requests,
        Self::Agents,
        Self::Groups,
        Self::Chat,
        Self::Calendar,
        Self::Drive,
        Self::Approvals,
        Self::Flows,
        Self::Projects,
        Self::Admin,
    ];
    /// The end of its text's id, its icon, its color, and the module that answers.
    pub fn face(self) -> (&'static str, &'static str, u32, &'static str) {
        match self {
            Self::Requests => ("requests", "verified_user", 0x2563eb, "authorization"),
            Self::Agents => ("agents", "smart_toy", 0x7c5cff, "identity"),
            Self::Groups => ("groups", "group", 0x7c5cff, "organization"),
            Self::Chat => ("chat", "forum", 0xec4899, "chat"),
            Self::Calendar => ("calendar", "calendar_month", 0x14b3a5, "calendar"),
            Self::Drive => ("drive", "folder_shared", 0x2563eb, "drive"),
            Self::Approvals => ("approvals", "assignment", 0x8b5cf6, "approvals"),
            Self::Flows => ("flows", "account_tree", 0x3f8f8b, "automation"),
            Self::Projects => ("projects", "folder", 0x7c5cff, "projects"),
            Self::Admin => ("admin", "admin_panel_settings", 0x2563eb, "admin"),
        }
    }
    pub fn id(self) -> &'static str {
        self.face().0
    }
}

/// One thing the person answers for, or one that waits for them.
#[derive(Clone, Debug, Default)]
pub struct Duty {
    pub title: String,
    pub link: String,
    /// What the person is to it, or what is to be done: the end of a text's id.
    pub role: &'static str,
    pub detail: String,
    pub count: i64,
}
#[derive(Clone, Debug, Default)]
pub struct Held {
    pub rows: Vec<Duty>,
    pub waiting: Vec<Duty>,
    /// There are more than were read.
    pub more: bool,
    /// Whether the person decides who answers for shared agents.
    pub hands_over: bool,
    pub admin: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Template {
    id: String,
    name: String,
    status: String,
    can_edit: bool,
}

/// What the person has of one app, read as them. That they see something gives them no duty.
pub fn read(source: Source, me: &str, api: &Api) -> Answer<Held> {
    let owner = |mine: bool, other: &'static str| if mine { "owner" } else { other };
    let mut held = Held::default();
    match source {
        Source::Requests => {
            let (requests, more) = waiting_requests(api)?;
            held.more = more;
            held.waiting = requests
                .into_iter()
                .map(|request| {
                    let name = request.resource.and_then(|resource| resource.name);
                    let name = name.filter(|name| !name.is_empty());
                    let asker = request.asker.name;
                    Duty {
                        detail: name.as_ref().map(|_| asker.clone()).unwrap_or_default(),
                        title: name.unwrap_or(asker),
                        link: format!("#/requests/{}", encode(&request.id)),
                        role: "review",
                        ..Default::default()
                    }
                })
                .collect();
        }
        Source::Agents => {
            let accounts = api
                .call::<identity::SharedagentList>(&Default::default())?
                .accounts;
            for agent in accounts {
                held.hands_over |= agent.can_manage;
                let duty = |role| Duty {
                    title: agent.name.clone(),
                    detail: agent.department_name.clone().unwrap_or_default(),
                    link: format!("#/agents/shared/{}", encode(&agent.id)),
                    role,
                    ..Default::default()
                };
                if !agent.responsible.active && agent.can_manage {
                    held.waiting.push(duty("handover"));
                }
                if agent.responsible.id == me {
                    held.rows.push(duty("owner"));
                } else if agent.state == "active" && agent.is_maintainer == Some(true) {
                    held.rows.push(duty("maintainer"));
                }
            }
        }
        Source::Groups => {
            let input = organization::GroupBrowseInput {
                filter: Some("my_groups".into()),
                ..Default::default()
            };
            for group in api.call::<organization::GroupBrowse>(&input)? {
                let role = match group.my_role.as_deref() {
                    Some("owner") => "owner",
                    Some("manager") => "manager",
                    _ => continue,
                };
                let link = format!("#/groups/{}", encode(&group.id));
                let duty = |role, place: &str, detail: String, count: i64| Duty {
                    title: group.name.clone(),
                    link: format!("{link}/{place}"),
                    role,
                    detail,
                    count,
                };
                let email = group.email.clone().unwrap_or_default();
                held.rows.push(duty(role, "settings", email, 0));
                let count = |count: Option<f64>| count.unwrap_or_default() as i64;
                let joins = count(group.pending_join_requests_count);
                if joins > 0 {
                    let waiting = duty("join", "members", String::new(), joins);
                    held.waiting.push(waiting);
                }
                let posts = count(group.pending_moderation_count);
                if posts > 0 {
                    let waiting = duty("moderate", "moderation", String::new(), posts);
                    held.waiting.push(waiting);
                }
            }
        }
        Source::Chat => {
            let rooms = api.call::<chat::ConversationList>(&Default::default())?;
            let rooms = rooms.into_iter().filter_map(OrId::whole).filter(|room| {
                matches!(room.kind.as_deref(), Some("group" | "space"))
                    && room.role.as_deref() == Some("manager")
            });
            held.rows = rooms
                .map(|room| {
                    let may = room.may.as_ref().and_then(|may| may.get("manageRoles"));
                    let may = may.is_some_and(|may| may.allowed);
                    Duty {
                        link: format!("#/chat/c/{}?manage=members", encode(&room.id)),
                        role: owner(may, "manager"),
                        title: room_name(room.name, room.people.unwrap_or_default(), me),
                        ..Default::default()
                    }
                })
                .collect();
        }
        Source::Calendar => {
            let calendars = api.call::<calendar::CalendarList>(&Default::default())?;
            let calendars = calendars.into_iter().filter(|one| {
                let shared = one.kind.as_deref() == Some("team")
                    || one.organization == "read"
                    || one.owner.id != me;
                !one.primary && one.access == "manage" && shared
            });
            held.rows = calendars
                .map(|one| Duty {
                    link: format!("#/calendar?manage={}", encode(&one.id)),
                    role: owner(one.owner.id == me, "manager"),
                    title: one.name,
                    ..Default::default()
                })
                .collect();
        }
        Source::Drive => {
            let files: Vec<File> = file::live(api.get("/workspace-api/files")?);
            let drives = files.into_iter().filter(|file| {
                file.kind == "project"
                    && file.drive_id.as_ref() == Some(&file.id)
                    && file.capabilities.can_manage_access
            });
            held.rows = drives
                .map(|file| Duty {
                    link: format!("{}?manage=members", file.link()),
                    role: "manager",
                    title: file.name,
                    ..Default::default()
                })
                .collect();
        }
        Source::Approvals => {
            let input = approvals::TemplateListInput {
                include_all: Some(true),
                ..Default::default()
            };
            let answer = api.call::<approvals::TemplateList>(&input)?;
            let templates: Vec<Template> = each(answer.templates);
            let templates = templates
                .into_iter()
                .filter(|one| one.can_edit && one.status != "archived");
            held.rows = templates
                .map(|one| Duty {
                    link: format!("#/approvals/templates?edit={}", encode(&one.id)),
                    role: "manager",
                    title: one.name,
                    ..Default::default()
                })
                .collect();
        }
        Source::Flows => {
            let input = automation::FlowListInput {
                format: Some("document".into()),
                ..Default::default()
            };
            let flows: Vec<automation::flow_list::FlowListOutputItem2> =
                listed(api.call::<automation::FlowList>(&input)?)?;
            let flows = flows.into_iter().filter(|flow| flow.can_edit == Some(true));
            held.rows = flows
                .map(|flow| Duty {
                    link: format!("#/flows/f/{}", encode(&flow.id)),
                    role: owner(flow.owner.id == me, "editor"),
                    title: flow.name,
                    ..Default::default()
                })
                .collect();
        }
        Source::Projects => {
            const MOST: i64 = 200;
            let input = projects::ProjectListInput {
                state: Some("active".into()),
                scope: Some("mine".into()),
                limit: Some(MOST),
                ..Default::default()
            };
            let goals = api.call::<projects::ProjectList>(&input)?.goals;
            held.more = goals.len() as i64 == MOST;
            let goals = goals
                .into_iter()
                .filter(|goal| goal.can_manage == Some(true));
            held.rows = goals
                .map(|goal| Duty {
                    link: format!("#/projects/p/{}", encode(&goal.id)),
                    role: owner(goal.owner_id == me, "manager"),
                    title: goal.title,
                    ..Default::default()
                })
                .collect();
        }
        Source::Admin => {
            let access = api.call::<admin::Me>(&Default::default())?;
            let may_assign = access.is_unrestricted_admin
                || access
                    .privileges
                    .iter()
                    .any(|one| matches!(one.as_str(), "admin.roles.manage" | "adminscopes.manage"));
            held.admin = access.has_any_admin_access.then(|| {
                if may_assign {
                    format!("#/admin/p/console.roles/person/{}", encode(me))
                } else {
                    "#/admin".to_owned()
                }
            });
        }
    }
    Ok(held)
}

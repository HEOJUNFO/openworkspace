//! What the whole console knows: who is here and what they may do, the organization's settings, and the names of its
//! departments and groups. It is read once for all pages and again when something changed.

use gpui::{App, AppContext, Context, Entity, Global, SharedString, Subscription};
use ows_api::{
    admin::{
        RoleAssignmentList, RoleAssignmentListInput, SettingList, SettingListInput,
        setting_list::Setting,
    },
    organization::{
        AdminscopeList, AdminscopeListInput, DepartmentList, DepartmentListInput, GroupList,
        GroupListInput,
    },
};
use ows_client::Api;
use ows_ui::{Calls, Loaded, Workspace, form::Choice, workspace::Organization};
use serde::Deserialize;
use std::{collections::BTreeSet, rc::Rc};

/// What `GET /workspace-api/session` says beyond who is signed in.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Session {
    pub enabled_suites: Vec<String>,
    pub models_configured: bool,
    pub workspaces: Vec<Organization>,
}

/// What someone who is no administrator of the organization was given: the privileges in all of it, and in a
/// department. Without grants the console is whole, or closed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grants {
    pub organization: BTreeSet<String>,
    pub department: BTreeSet<String>,
}
impl Grants {
    pub fn is_empty(&self) -> bool {
        self.organization.is_empty() && self.department.is_empty()
    }
}

pub struct Known {
    pub session: Loaded<Session>,
    pub grants: Grants,
    /// None where the person has no part in the settings.
    pub settings: Loaded<Rc<Vec<Setting>>>,
    pub departments: Vec<Choice>,
    pub groups: Vec<Choice>,
    _heard: Subscription,
}
struct Shared(Entity<Known>);
impl Global for Shared {}

impl Known {
    pub fn begin(cx: &mut App) -> Entity<Self> {
        let known = cx.new(|cx| {
            let mut known = Self {
                session: Loaded::Waiting,
                grants: Grants::default(),
                settings: Loaded::Waiting,
                departments: vec![],
                groups: vec![],
                _heard: cx.follow(
                    &[
                        "admin.",
                        "organization.",
                        "workspace.",
                        "models.",
                        "authorization.",
                    ],
                    Self::again,
                ),
            };
            known.again(cx);
            known
        });
        cx.set_global(Shared(known.clone()));
        known
    }
    pub fn of(cx: &App) -> &Self {
        cx.global::<Shared>().0.read(cx)
    }
    pub fn entity(cx: &App) -> Entity<Self> {
        cx.global::<Shared>().0.clone()
    }
    /// Reads everything again, after a change that is made here.
    pub fn refresh(cx: &mut App) {
        Self::entity(cx).update(cx, |known, cx| known.again(cx));
    }

    pub fn again(&mut self, cx: &mut Context<Self>) {
        let whole = Workspace::of(cx).me.administers();
        cx.work(
            move |api| {
                let grants = if whole {
                    Ok(Grants::default())
                } else {
                    granted(&api)
                };
                (api.get::<Session>("/workspace-api/session"), grants)
            },
            |known, (session, grants), _| {
                known.session.take(session);
                if let Ok(grants) = grants {
                    known.grants = grants;
                }
            },
        );
        let organization = SettingListInput {
            scope: "organization".into(),
            department_id: None,
            group_id: None,
        };
        cx.call::<SettingList>(organization, |known, answer, _| {
            known.settings.take(answer.map(Rc::new));
        });
        cx.work(
            |api| {
                let departments = api.call::<DepartmentList>(&DepartmentListInput::default());
                let groups = api.call::<GroupList>(&GroupListInput::default());
                (departments, groups)
            },
            |known, (departments, groups), _| {
                if let Ok(answer) = departments {
                    known.departments = answer
                        .departments
                        .into_iter()
                        .filter(|department| department.state == "active")
                        .map(|department| {
                            let name = department.display_path.unwrap_or(department.name);
                            Choice::from((department.id, name))
                        })
                        .collect();
                }
                if let Ok(groups) = groups {
                    known.groups = groups
                        .into_iter()
                        .map(|group| Choice::from((group.id, group.name)))
                        .collect();
                }
            },
        );
    }

    /// The whole console, as the organization's administrators have it.
    pub fn is_whole(cx: &App) -> bool {
        Workspace::of(cx).me.administers()
    }
    /// Whether they run the deployment, and not only the organization.
    pub fn is_deployment(cx: &App) -> bool {
        let me = &Workspace::of(cx).me;
        me.scopes.iter().any(|scope| scope == "admin")
    }
    /// Whether they hold a privilege, in the organization or in some department.
    pub fn may(privilege: &str, cx: &App) -> bool {
        let grants = &Self::of(cx).grants;
        Self::is_whole(cx)
            || grants.organization.contains(privilege)
            || grants.department.contains(privilege)
    }
    /// The organization a change is meant for, so that one sent after switching is refused.
    pub fn organization(cx: &App) -> Option<String> {
        let organization = Workspace::of(cx).me.workspace.as_ref();
        organization.map(|organization| organization.id.clone())
    }
    pub fn organization_name(cx: &App) -> SharedString {
        let organization = Workspace::of(cx).me.workspace.as_ref();
        organization
            .map(|organization| organization.name.clone())
            .unwrap_or_default()
            .into()
    }
    pub fn department(id: &str, cx: &App) -> SharedString {
        name_of(id, &Self::of(cx).departments)
    }
    pub fn group(id: &str, cx: &App) -> SharedString {
        name_of(id, &Self::of(cx).groups)
    }
    pub fn setting<'a>(key: &str, cx: &'a App) -> Option<&'a Setting> {
        let settings = Self::of(cx).settings.ready()?;
        settings.iter().find(|setting| setting.key == key)
    }
}

fn name_of(id: &str, choices: &[Choice]) -> SharedString {
    choices
        .iter()
        .find(|choice| choice.value == id)
        .map_or_else(|| id.to_owned().into(), |choice| choice.name.clone())
}

/// What the person's admin roles give, from both places that hold them.
fn granted(api: &Api) -> ows_client::api::Answer<Grants> {
    let mut grants = Grants::default();
    let scopes = api.call::<AdminscopeList>(&AdminscopeListInput {
        mine: Some(true),
        ..Default::default()
    })?;
    for scope in scopes.scopes {
        grants.department.extend(scope.privileges);
    }
    let roles = api.call::<RoleAssignmentList>(&RoleAssignmentListInput {
        mine: Some(true),
        ..Default::default()
    })?;
    for role in roles.assignments {
        let privileges = role.effective_privileges.unwrap_or_default();
        if role.scope_kind == "department" {
            grants.department.extend(privileges);
        } else {
            grants.organization.extend(privileges);
        }
    }
    Ok(grants)
}

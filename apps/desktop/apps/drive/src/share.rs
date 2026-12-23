//! Who has a file: the page's Share dialog, `platform/client-core/src/sharing/ShareDialog.tsx`. Everything in it goes
//! through the workspace, which decides, and what it refuses is said in its words.

use crate::{
    Drive,
    catalog::Catalog,
    file::File,
    form::{Offer, hint, panel, problem, select, tick},
};
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
};
use ows_api::{
    Capability,
    drive::{AccessGet, AccessGrant, AccessRevoke, AccessSettingsUpdate},
    organization::{
        AudienceList, AudienceListInput, GroupList, GroupListInput, MemberList, MemberListInput,
        RoleList, RoleListInput, audience_list::Audience, role_list::Role,
    },
};
use ows_client::{Api, CallError};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{column, heading, icon_button, menu_item, quiet, row, symbol, waiting},
    pick::{Chosen, People, Someone},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc};

const ROLES: [&str; 4] = ["viewer", "commenter", "editor", "manager"];
/// Kinds of subjects that are neither a person nor a group.
const AUDIENCE: &str = "organization.audience";
const ROLE: &str = "organization.role";

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Subject {
    pub kind: String,
    pub id: Option<String>,
}
impl Subject {
    fn new(kind: &str, id: impl Into<String>) -> Self {
        Self {
            kind: kind.to_owned(),
            id: Some(id.into()),
        }
    }
    fn input(&self) -> Value {
        match &self.id {
            Some(id) => json!({ "kind": self.kind, "id": id }),
            None => json!({ "kind": self.kind }),
        }
    }
    /// What a menu calls it.
    fn value(&self) -> String {
        match &self.id {
            Some(id) => format!("{}:{id}", self.kind),
            None => self.kind.clone(),
        }
    }
    fn id(&self) -> &str {
        self.id.as_deref().unwrap_or_default()
    }
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Grant {
    pub subject: Subject,
    pub role: String,
    /// The folder the role comes from.
    pub inherited: Option<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Choice {
    value: String,
    available: bool,
    excluded_by: Option<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Locked {
    reason: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Setting {
    key: String,
    value: String,
    from: String,
    #[serde(rename = "where")]
    folder: Option<String>,
    version: i64,
    choices: Vec<Choice>,
    locked: Option<Locked>,
    by_administrator: Option<bool>,
}
/// The capability's description leaves out what a setting may be set to, which the answer has.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Access {
    pub owner: String,
    pub grants: Vec<Grant>,
    settings: Vec<Setting>,
}

/// How far a role reaches, against another.
fn rank(role: &str) -> usize {
    ROLES.iter().position(|one| *one == role).unwrap_or(0)
}

impl Access {
    pub fn read(api: &Api, file: &str) -> Answer<Self> {
        Self::answer(api, AccessGet::ID, json!({ "id": file }))
    }
    fn answer(api: &Api, id: &str, input: Value) -> Answer<Self> {
        serde_json::from_value(api.call_value(id, &input)?)
            .map_err(|error| CallError::Unreadable(error.to_string()))
    }

    /// One line for each subject: its own role where it has one, and otherwise the one from a folder.
    pub fn lines(&self) -> Vec<Grant> {
        let mut lines: Vec<Grant> = vec![];
        for inherited in [false, true] {
            for grant in &self.grants {
                if grant.inherited.is_some() == inherited
                    && !lines.iter().any(|line| line.subject == grant.subject)
                {
                    lines.push(grant.clone());
                }
            }
        }
        lines
    }
    /// What everyone with the link may do, where they may anything.
    fn general(&self) -> Option<Grant> {
        let lines = self.lines();
        let of = |kind: &str| lines.iter().find(|line| line.subject.kind == kind).cloned();
        of("members").or_else(|| of(AUDIENCE))
    }
    fn setting(&self, key: &str) -> Option<&Setting> {
        self.settings.iter().find(|setting| setting.key == key)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    People,
    Adding,
    Settings,
}

pub struct Share {
    file: File,
    catalog: Arc<Catalog>,
    access: Loaded<Access>,
    /// Why the person may not see who has the file. The rest of the dialog still works.
    hidden: Option<SharedString>,
    view: View,
    people: Entity<People>,
    role: String,
    notify: bool,
    audiences: Vec<Audience>,
    roles: Vec<Role>,
    names: HashMap<String, Someone>,
    guidance: Option<SharedString>,
    failure: Option<SharedString>,
    busy: bool,
    _heard: [Subscription; 2],
}

impl Share {
    fn new(file: File, catalog: Arc<Catalog>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("drive.share.addPeopleAndGroups");
        let people = cx.new(|cx| {
            People::new(placeholder, window, cx)
                .finds(
                    &["person", "group", "label"],
                    &[
                        "directory",
                        "group",
                        "label",
                        "contact",
                        "other",
                        "external",
                    ],
                )
                .patient()
        });
        let heard = cx.subscribe_in(&people, window, |this, people, _: &Chosen, _, cx| {
            this.chosen(&people.clone(), cx);
        });
        let mut this = Self {
            file,
            catalog,
            access: Loaded::Waiting,
            hidden: None,
            view: View::People,
            people,
            role: "editor".into(),
            notify: true,
            audiences: vec![],
            roles: vec![],
            names: HashMap::new(),
            guidance: None,
            failure: None,
            busy: false,
            _heard: [
                heard,
                cx.follow(&["files.", "drive.", "authorization."], Self::read),
            ],
        };
        if !this.offered().contains(&"editor") {
            this.role = this.offered().last().unwrap_or(&"viewer").to_string();
        }
        this.read(cx);
        // A guest does not see the directory: then these answer nothing, and nothing of them is offered.
        cx.read::<AudienceList>("", AudienceListInput {}, |this, answer, _| {
            this.audiences = answer.unwrap_or_default();
        });
        let roles = RoleListInput::default();
        cx.read::<RoleList>("", roles, |this, answer, _| {
            this.roles = answer.map(|answer| answer.roles).unwrap_or_default();
        });
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let id = self.file.id.clone();
        cx.work(
            move |api| Access::read(&api, &id),
            |this, answer, cx| {
                this.take(answer, cx);
            },
        );
    }

    fn take(&mut self, answer: Answer<Access>, cx: &mut Context<Self>) {
        self.busy = false;
        match &answer {
            Err(CallError::Refused(refused)) if refused.code == "forbidden" => {
                self.hidden = Some(refused.message.clone().into());
                return;
            }
            Err(error) if self.access.ready().is_some() => self.failure = Some(cx.problem(error)),
            Err(_) => {}
            Ok(access) => {
                self.hidden = None;
                let mut without = vec![access.owner.clone()];
                without.extend(
                    access
                        .grants
                        .iter()
                        .filter(|grant| grant.inherited.is_none())
                        .filter_map(|grant| grant.subject.id.clone()),
                );
                let unknown: Vec<String> = without
                    .iter()
                    .chain(
                        access
                            .grants
                            .iter()
                            .filter_map(|grant| grant.subject.id.as_ref()),
                    )
                    .filter(|id| !self.names.contains_key(*id))
                    .cloned()
                    .collect();
                self.people
                    .update(cx, |people, _| people.leave_out(without));
                self.name(unknown, cx);
            }
        }
        self.access.take(answer);
        cx.notify();
    }

    /// Asks who these are. People and groups are told apart by where they are found.
    fn name(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        let input = MemberListInput {
            ids: Some(ids),
            ..Default::default()
        };
        cx.call::<MemberList>(input, |this, answer, _| {
            for member in answer.unwrap_or_default() {
                let one = Someone {
                    email: member.email,
                    picture: member.picture,
                    ..Someone::person(&member.user_id, member.name)
                };
                this.names.insert(member.user_id, one);
            }
        });
        cx.read::<GroupList>("", GroupListInput {}, |this, answer, _| {
            for group in answer.unwrap_or_default() {
                let one = Someone {
                    kind: "group".into(),
                    id: group.id.clone(),
                    name: group.name,
                    email: group.email,
                    ..Default::default()
                };
                this.names.insert(group.id, one);
            }
        });
    }

    /// The roles the person may give: up to their own.
    fn offered(&self) -> Vec<&'static str> {
        let mine = rank(self.file.role.as_deref().unwrap_or("manager"));
        ROLES
            .into_iter()
            .filter(|role| rank(role) <= mine)
            .collect()
    }
    fn offers(&self, held: &str, cx: &Context<Self>) -> Vec<Offer> {
        let mut roles = self.offered();
        if !roles.contains(&held)
            && let Some(held) = ROLES.into_iter().find(|role| *role == held)
        {
            roles.push(held);
        }
        roles
            .into_iter()
            .map(|role| Offer::new(role, cx.text(&format!("drive.role.{role}"))))
            .collect()
    }

    /// Someone was chosen in the field. A contact who is no member has to be invited first; a label stands for its
    /// members.
    fn chosen(&mut self, people: &Entity<People>, cx: &mut Context<Self>) {
        self.guidance = None;
        let mut chosen = people.read(cx).chosen().to_vec();
        let Some(at) = chosen
            .iter()
            .position(|one| one.kind == "label" || (one.kind == "person" && from_outside(one)))
        else {
            self.view = if chosen.is_empty() {
                View::People
            } else {
                View::Adding
            };
            return cx.notify();
        };
        let one = chosen.remove(at);
        people.update(cx, |people, cx| people.set(chosen, cx));
        let (ids, email) = (one.members.clone(), one.email.clone().unwrap_or_default());
        if one.kind == "label" && ids.is_empty() {
            return;
        }
        let input = MemberListInput {
            query: ids.is_empty().then(|| email.clone()),
            ids: (!ids.is_empty()).then_some(ids.clone()),
            ..Default::default()
        };
        let people = people.clone();
        cx.call::<MemberList>(input, move |this, answer, cx| {
            let members: Vec<Someone> = answer
                .unwrap_or_default()
                .into_iter()
                .filter(|member| {
                    !ids.is_empty()
                        || member
                            .email
                            .as_ref()
                            .is_some_and(|address| address.eq_ignore_ascii_case(&email))
                })
                .map(|member| Someone {
                    email: member.email,
                    picture: member.picture,
                    ..Someone::person(member.user_id, member.name)
                })
                .collect();
            if members.is_empty() {
                let given = [("name", (&one.name).into()), ("email", (&email).into())];
                this.guidance = Some(cx.text_with("drive.share.inviteAsGuestFirst", &given));
            } else {
                let mut chosen = people.read(cx).chosen().to_vec();
                for member in members {
                    if !chosen.iter().any(|one| one.id == member.id) {
                        chosen.push(member);
                    }
                }
                people.update(cx, |people, cx| people.set(chosen, cx));
                this.view = View::Adding;
            }
        });
        cx.notify();
    }

    /// Changes who has the file, and shows the list as it is after.
    fn act(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&Api) -> Answer<Access> + Send + 'static,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.busy = true;
        self.failure = None;
        cx.notify();
        cx.work_in(
            window,
            move |api| change(&api),
            move |this, answer, window, cx| match answer {
                Ok(access) => {
                    this.take(Ok(access), cx);
                    then(this, window, cx);
                }
                Err(error) => {
                    this.busy = false;
                    this.failure = Some(cx.problem(&error));
                }
            },
        );
    }

    fn grant(
        &mut self,
        subject: Subject,
        role: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = json!({ "id": self.file.id, "subject": subject.input(), "role": role });
        self.act(
            window,
            cx,
            move |api| Access::answer(api, AccessGrant::ID, input),
            |_, _, _| {},
        );
    }

    fn revoke(&mut self, subject: Subject, window: &mut Window, cx: &mut Context<Self>) {
        let me = Workspace::of(cx).me.user.id.clone();
        // Who takes their own access away has nothing left to see here.
        let leaves = subject.kind == "user" && subject.id() == me;
        let input = json!({ "id": self.file.id, "subject": subject.input() });
        self.act(
            window,
            cx,
            move |api| Access::answer(api, AccessRevoke::ID, input),
            move |_, window, cx| {
                if leaves {
                    window.close_dialog(cx);
                }
            },
        );
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.people.read(cx).chosen().to_vec();
        if chosen.is_empty() {
            return;
        }
        let (file, role, notify) = (self.file.id.clone(), self.role.clone(), self.notify);
        self.act(
            window,
            cx,
            move |api| {
                let mut access = Access::default();
                for one in &chosen {
                    let kind = if one.kind == "person" {
                        "user"
                    } else {
                        &one.kind
                    };
                    let mut input = json!({
                        "id": file, "subject": { "kind": kind, "id": one.id }, "role": role,
                    });
                    if kind == "user" {
                        input["notify"] = notify.into();
                    }
                    access = Access::answer(api, AccessGrant::ID, input)?;
                }
                Ok(access)
            },
            |this, window, cx| {
                this.people
                    .update(cx, |people, cx| people.clear(window, cx));
                this.view = View::People;
            },
        );
    }

    /// Opens or closes the file to everyone with the link.
    fn open_to(&mut self, value: String, window: &mut Window, cx: &mut Context<Self>) {
        let general = self.access.ready().and_then(Access::general);
        let file = self.file.id.clone();
        let role = general
            .as_ref()
            .map_or("viewer".to_owned(), |grant| grant.role.clone());
        let subject = match value.split_once(':') {
            Some((kind, id)) => Some(Subject::new(kind, id)),
            None if value == "members" => Some(Subject {
                kind: value,
                id: None,
            }),
            None => None,
        };
        self.act(
            window,
            cx,
            move |api| {
                if let Some(general) = general.filter(|grant| grant.inherited.is_none()) {
                    let input = json!({ "id": file, "subject": general.subject.input() });
                    Access::answer(api, AccessRevoke::ID, input)?;
                }
                match subject {
                    Some(subject) => {
                        let input = json!({ "id": file, "subject": subject.input(), "role": role });
                        Access::answer(api, AccessGrant::ID, input)
                    }
                    None => Access::read(api, &file),
                }
            },
            |_, _, _| {},
        );
    }

    /// Sets settings of the file, one after the other: each needs the version the one before it left.
    fn set(
        &mut self,
        changes: Vec<(&'static str, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut access) = self.access.ready().cloned() else {
            return;
        };
        let file = self.file.id.clone();
        self.act(
            window,
            cx,
            move |api| {
                for (key, value) in changes {
                    let Some(setting) = access.setting(key) else {
                        continue;
                    };
                    if setting.value == value {
                        continue;
                    }
                    let input = json!({
                        "id": file, "key": key, "value": value, "expectedVersion": setting.version,
                    });
                    access = Access::answer(api, AccessSettingsUpdate::ID, input)?;
                }
                Ok(access)
            },
            |_, _, _| {},
        );
    }

    fn organization(&self, cx: &Context<Self>) -> SharedString {
        Workspace::of(cx).me.workspace.as_ref().map_or_else(
            || cx.text("drive.share.yourOrganization"),
            |workspace| workspace.name.clone().into(),
        )
    }

    fn folder_name(&self, id: &str, cx: &Context<Self>) -> SharedString {
        self.catalog.get(id).map_or_else(
            || cx.text("drive.share.aFolder"),
            |folder| folder.name.clone().into(),
        )
    }

    /// Who a subject is, with their picture.
    fn who(
        &self,
        subject: &Subject,
        cx: &Context<Self>,
    ) -> (SharedString, Option<SharedString>, AnyElement) {
        let round = |icon: &str| {
            row()
                .size(px(32.))
                .flex_none()
                .justify_center()
                .rounded_full()
                .bg(cx.paint().surface_container_high)
                .child(symbol(icon).size(px(18.)))
                .into_any_element()
        };
        match subject.kind.as_str() {
            "user" | "group" => match self.names.get(subject.id()) {
                Some(one) => (
                    one.name.clone().into(),
                    one.email.clone().map(Into::into),
                    one.face(32., cx),
                ),
                None if subject.kind == "user" => {
                    let one = Someone::person(subject.id(), subject.id());
                    (subject.id().to_owned().into(), None, one.face(32., cx))
                }
                None => (subject.id().to_owned().into(), None, round("group")),
            },
            ROLE => {
                let name = self.roles.iter().find(|role| role.id == subject.id());
                (
                    name.map_or(subject.id().to_owned(), |role| role.name.clone())
                        .into(),
                    Some(cx.text("drive.share.organizationRole")),
                    round("admin_panel_settings"),
                )
            }
            // People another app keeps together, such as those of a conversation.
            _ => (cx.text("drive.share.moduleSubject"), None, round("forum")),
        }
    }

    fn draw_people(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let _ = window;
        let mut out = column().gap(px(4.));
        out = out.child(section(cx.text("drive.share.peopleWithAccess")));
        if let Some(hidden) = &self.hidden {
            return out
                .child(quiet(hidden.clone(), cx))
                .child(self.draw_foot(cx))
                .into_any_element();
        }
        let access = match &self.access {
            Loaded::Ready(access) => access,
            Loaded::Waiting => return out.child(waiting(cx)).into_any_element(),
            Loaded::Failed(error) => {
                return out.child(problem(cx.problem(error), cx)).into_any_element();
            }
        };
        if self.file.drive_id.is_some() {
            out = out.child(hint(cx.text("drive.share.projectAccessRemains"), cx));
        }
        let me = Workspace::of(cx).me.user.id.clone();
        let may_manage = self.file.capabilities.can_manage_access;
        let you = |own: bool, cx: &Context<Self>| {
            own.then(|| quiet(cx.text("drive.share.you"), cx).flex_none())
        };
        // The owner first: a person, or the shared drive.
        let owner = Subject::new("user", &access.owner);
        let (name, email, face) = if self.file.drive_id.is_some() {
            let name = if self.file.owner.name.is_empty() {
                cx.text("drive.share.teamDrive")
            } else {
                self.file.owner.name.clone().into()
            };
            let (icon, color) = crate::file::look("drive");
            let face = row()
                .size(px(32.))
                .justify_center()
                .child(symbol(icon).size(px(22.)).text_color(color));
            (name, None, face.into_any_element())
        } else {
            self.who(&owner, cx)
        };
        out = out.child(line(
            face,
            name,
            you(self.file.drive_id.is_none() && access.owner == me, cx),
            email,
            None,
            quiet(cx.text("drive.role.owner"), cx).into_any_element(),
            cx,
        ));
        for grant in access.lines() {
            if ["members", AUDIENCE].contains(&grant.subject.kind.as_str()) {
                continue;
            }
            let (name, email, face) = self.who(&grant.subject, cx);
            let own = grant.subject.kind == "user" && grant.subject.id() == me;
            let from = grant.inherited.as_ref().map(|id| {
                let folder = self.folder_name(id, cx);
                cx.text_with(
                    "drive.share.fromFolder",
                    &[("name", folder.as_str().into())],
                )
            });
            let end = if from.is_some() || !(may_manage || own) {
                quiet(cx.text(&format!("drive.role.{}", grant.role)), cx).into_any_element()
            } else {
                let mut offers = self.offers(&grant.role, cx);
                offers.push(Offer::new(
                    "remove",
                    cx.text(if self.file.drive_id.is_some() {
                        "drive.share.removeDirectAccess"
                    } else {
                        "drive.share.removeAccess"
                    }),
                ));
                let (view, subject) = (cx.entity(), grant.subject.clone());
                select(
                    format!("role {name}"),
                    &grant.role,
                    offers,
                    self.busy,
                    move |role, window, cx| {
                        let subject = subject.clone();
                        view.update(cx, |this, cx| {
                            if role == "remove" {
                                this.revoke(subject, window, cx);
                            } else {
                                this.grant(subject, role, window, cx);
                            }
                        });
                    },
                )
                .into_any_element()
            };
            out = out.child(line(face, name, you(own, cx), email, from, end, cx));
        }
        out.child(section(cx.text("drive.share.generalAccess")).mt(px(12.)))
            .child(self.draw_general(access, cx))
            .child(self.draw_foot(cx))
            .into_any_element()
    }

    fn draw_general(&self, access: &Access, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let general = access.general();
        let audience = |id: &str| {
            let name = self
                .audiences
                .iter()
                .find(|audience| audience.id == id)
                .map_or(id, |audience| &audience.name);
            cx.text_with("drive.share.anyoneInAudience", &[("name", name.into())])
        };
        let value = general
            .as_ref()
            .map_or("restricted".to_owned(), |grant| grant.subject.value());
        let mut offers = vec![
            Offer::new("restricted", cx.text("drive.share.restricted")),
            Offer::new("members", self.organization(cx)),
        ];
        for one in &self.audiences {
            offers.push(Offer::new(
                format!("{AUDIENCE}:{}", one.id),
                audience(&one.id),
            ));
        }
        if !offers.iter().any(|offer| offer.value == value)
            && let Some(grant) = &general
        {
            offers.push(Offer::new(value.clone(), audience(grant.subject.id())));
        }
        let inherited = general
            .as_ref()
            .and_then(|grant| grant.inherited.as_deref())
            .map(|id| {
                let folder = self.folder_name(id, cx);
                cx.text_with(
                    "drive.share.fromFolder",
                    &[("name", folder.as_str().into())],
                )
            });
        let file = &self.file.capabilities;
        let may_open = inherited.is_none() && (file.can_share || file.can_manage_access);
        let view = cx.entity();
        let what = if may_open {
            select(
                "general",
                &value,
                offers,
                self.busy,
                move |value, window, cx| {
                    view.update(cx, |this, cx| this.open_to(value, window, cx));
                },
            )
            .into_any_element()
        } else {
            let text = offers
                .into_iter()
                .find(|offer| offer.value == value)
                .map(|offer| offer.text)
                .unwrap_or_default();
            div().child(text).into_any_element()
        };
        let lead = match &general {
            Some(grant) => cx.text(&format!("drive.share.anyoneInOrganization.{}", grant.role)),
            None => cx.text("drive.share.onlyPeopleWithAccess"),
        };
        let role = general.map(|grant| {
            if !may_open || !file.can_manage_access {
                return quiet(cx.text(&format!("drive.role.{}", grant.role)), cx)
                    .into_any_element();
            }
            let view = cx.entity();
            let subject = grant.subject.clone();
            select(
                "general-role",
                &grant.role,
                self.offers(&grant.role, cx),
                self.busy,
                move |role, window, cx| {
                    let subject = subject.clone();
                    view.update(cx, |this, cx| this.grant(subject, role, window, cx));
                },
            )
            .into_any_element()
        });
        row()
            .py(px(4.))
            .gap(px(12.))
            .child(
                row()
                    .size(px(32.))
                    .flex_none()
                    .justify_center()
                    .rounded_full()
                    .bg(if value == "restricted" {
                        paint.surface_container_high
                    } else {
                        paint.success_container
                    })
                    .child(
                        symbol(if value == "restricted" {
                            "lock"
                        } else {
                            "group"
                        })
                        .size(px(18.)),
                    ),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(row().child(what))
                    .child(hint(lead, cx))
                    .children(inherited.map(|from| hint(from, cx))),
            )
            .children(role)
            .into_any_element()
    }

    fn draw_foot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let link = format!("{}/d/{}", Workspace::of(cx).api.address(), self.file.id);
        row()
            .mt(px(12.))
            .justify_between()
            .child(
                Button::new("copy-link")
                    .outline()
                    .icon(symbol("link"))
                    .label(cx.text("drive.copyLink"))
                    .on_click(move |_, window, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(link.clone()));
                        let said = cx.text("drive.linkCopied");
                        ows_ui::parts::toast(said, window, cx);
                    })
                    .named("copy-link"),
            )
            .child(
                Button::new("done")
                    .primary()
                    .label(cx.text("drive.share.done"))
                    .on_click(|_, window, cx| window.close_dialog(cx))
                    .named("done"),
            )
    }

    fn draw_adding(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let to_people = self
            .people
            .read(cx)
            .chosen()
            .iter()
            .any(|one| one.kind == "person");
        let ticked = view.clone();
        column()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(8.))
                    .child(quiet(cx.text("drive.share.roleForNew"), cx))
                    .child(select(
                        "new-role",
                        &self.role,
                        self.offers(&self.role, cx),
                        self.busy,
                        move |role, _, cx| {
                            view.update(cx, |this, cx| {
                                this.role = role;
                                cx.notify();
                            });
                        },
                    )),
            )
            .children(
                (to_people && Workspace::of(cx).has("notifications")).then(|| {
                    tick(
                        "notify",
                        cx.text("drive.share.notifyPeople"),
                        self.notify,
                        false,
                        move |on, _, cx| {
                            ticked.update(cx, |this, cx| {
                                this.notify = on;
                                cx.notify();
                            });
                        },
                    )
                }),
            )
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("cancel")
                            .outline()
                            .label(cx.text("ui.cancel"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.people
                                    .update(cx, |people, cx| people.clear(window, cx));
                                this.view = View::People;
                                cx.notify();
                            }))
                            .named("cancel"),
                    )
                    .child(
                        Button::new("send")
                            .primary()
                            .label(cx.text("drive.share"))
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
                            .named("send"),
                    ),
            )
            .into_any_element()
    }

    fn draw_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(access) = self.access.ready() else {
            return div().into_any_element();
        };
        let may = self.file.capabilities.can_manage_access && !self.busy;
        let view = cx.entity();
        let set = |changes: fn(bool) -> Vec<(&'static str, String)>| {
            let view = view.clone();
            move |on: bool, window: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |this, cx| this.set(changes(on), window, cx));
            }
        };
        let locked = |setting: Option<&Setting>| {
            setting
                .and_then(|setting| setting.locked.as_ref())
                .map(|locked| {
                    let given = [("reason", (&locked.reason).into())];
                    hint(cx.text_with("drive.share.locked", &given), cx)
                })
                .or_else(|| {
                    setting
                        .is_some_and(|setting| setting.by_administrator == Some(true))
                        .then(|| hint(cx.text("drive.share.setByAdministrator"), cx))
                })
        };
        let invite = access.setting("collaborators.invite");
        // Two settings govern taking a copy out: copying the content, and taking the file out. One box sets both.
        let out = [access.setting("take_out"), access.setting("copy")];
        let reach = |role: &str| {
            out.iter()
                .all(|one| one.is_some_and(|one| rank(role) >= rank(&one.value)))
        };
        let may_be = |role: &str| {
            out.iter().all(|one| {
                one.is_some_and(|one| {
                    one.locked.is_none()
                        && one
                            .choices
                            .iter()
                            .any(|choice| choice.value == role && choice.available)
                })
            })
        };
        let (editors, viewers) = (reach("editor"), reach("viewer"));
        let limited = out.iter().flatten().any(|setting| setting.from == "drive");
        let mut list = column()
            .gap(px(8.))
            .child(section(cx.text("drive.share.access")))
            .child(tick(
                "editors-share",
                cx.text("drive.share.editorsCanShare"),
                invite.is_some_and(|invite| rank(&invite.value) <= rank("editor")),
                !may || invite.is_none_or(|invite| invite.locked.is_some()),
                set(|on| {
                    let role = if on { "editor" } else { "manager" };
                    vec![("collaborators.invite", role.to_owned())]
                }),
            ))
            .children(locked(invite))
            .child(section(cx.text("drive.share.whoCanDownload")).mt(px(8.)))
            .child(tick(
                "editors-out",
                cx.text("drive.share.editors"),
                editors,
                !may || !may_be(if editors { "manager" } else { "editor" }),
                set(|on| both(if on { "editor" } else { "manager" })),
            ))
            .child(tick(
                "viewers-out",
                cx.text("drive.share.commentersAndViewers"),
                viewers,
                !may || !editors || !may_be(if viewers { "editor" } else { "viewer" }),
                set(|on| both(if on { "viewer" } else { "editor" })),
            ))
            .children(limited.then(|| hint(cx.text("drive.share.limitedByDrive"), cx)))
            .children(locked(out.iter().flatten().copied().find(|setting| {
                setting.locked.is_some() || setting.by_administrator == Some(true)
            })))
            .child(section(cx.text("drive.share.moreSettings")).mt(px(8.)));
        for (key, text) in [
            ("collaborators.view", "drive.share.setting.view"),
            ("comment", "drive.share.setting.comment"),
        ] {
            let Some(setting) = access.setting(key) else {
                continue;
            };
            let offers = setting
                .choices
                .iter()
                .map(|choice| {
                    let mut text = cx
                        .text(&format!("drive.share.atLeast.{}", choice.value))
                        .to_string();
                    if let Some(by) = &choice.excluded_by {
                        let why = cx.text(&format!("drive.share.excludedBy.{by}"));
                        text = format!("{text} ({why})");
                    }
                    Offer::new(&choice.value, text).allowed(choice.available)
                })
                .collect();
            let from = match setting.from.as_str() {
                "folder" => {
                    let folder =
                        self.folder_name(setting.folder.as_deref().unwrap_or_default(), cx);
                    let given = [("name", folder.as_str().into())];
                    Some(cx.text_with("drive.share.limitedByFolder", &given))
                }
                "policy" => Some(cx.text("drive.share.limitedByPolicy")),
                _ => None,
            };
            let view = view.clone();
            list = list.child(
                row()
                    .gap(px(12.))
                    .child(
                        column()
                            .flex_1()
                            .child(cx.text(text))
                            .children(from.map(|from| hint(from, cx)))
                            .children(locked(Some(setting))),
                    )
                    .child(select(
                        key,
                        &setting.value,
                        offers,
                        !may || setting.locked.is_some(),
                        move |value, window, cx| {
                            view.update(cx, |this, cx| this.set(vec![(key, value)], window, cx));
                        },
                    )),
            );
        }
        if !self.file.capabilities.can_manage_access {
            list = list.child(hint(cx.text("drive.share.onlyManagersChangeSettings"), cx));
        }
        list.into_any_element()
    }
}

/// Both settings that govern taking a copy out.
fn both(role: &str) -> Vec<(&'static str, String)> {
    vec![("take_out", role.to_owned()), ("copy", role.to_owned())]
}
fn from_outside(one: &Someone) -> bool {
    ["contact", "other", "external"].contains(&one.source.as_str())
}
fn section(text: SharedString) -> gpui::Div {
    heading(text).text_size(px(14.))
}

/// One who has the file: a picture, a name with what is under it, and the role.
fn line(
    face: AnyElement,
    name: SharedString,
    you: Option<gpui::Div>,
    email: Option<SharedString>,
    from: Option<SharedString>,
    end: AnyElement,
    cx: &Context<Share>,
) -> impl IntoElement {
    let known = format!("has {name}");
    row()
        .relative()
        .gap(px(12.))
        .py(px(4.))
        .child(face)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(
                    row()
                        .gap(px(6.))
                        .child(div().truncate().child(name))
                        .children(you),
                )
                .children(email.map(|email| hint(email, cx).truncate()))
                .children(from.map(|from| hint(from, cx).truncate())),
        )
        .child(end)
        .named(known)
}

impl Render for Share {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let may_share = self.file.capabilities.can_share;
        let view = cx.entity();
        let (roles, people) = (self.roles.clone(), self.people.clone());
        let head = match self.view {
            View::Settings => row().child(
                icon_button("back", "arrow_back", cx.text("drive.back"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.view = View::People;
                        cx.notify();
                    }))
                    .named("back"),
            ),
            _ if !may_share => row()
                .justify_between()
                .child(quiet(cx.text("drive.share.cannotAddPeople"), cx))
                .child(self.settings_button(cx)),
            _ => row()
                .items_start()
                .gap(px(4.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(self.people.clone())
                        .named("add-people"),
                )
                .children((!roles.is_empty()).then(|| {
                    div()
                        .relative()
                        .child(
                            icon_button(
                                "add-role",
                                "admin_panel_settings",
                                cx.text("drive.share.addRole"),
                            )
                            .dropdown_menu(move |menu, _, _| {
                                roles.iter().fold(menu, |menu, role| {
                                    let (people, view) = (people.clone(), view.clone());
                                    let one = Someone {
                                        kind: ROLE.into(),
                                        id: role.id.clone(),
                                        name: role.name.clone(),
                                        ..Default::default()
                                    };
                                    let name = format!("choose {}", role.name);
                                    menu.item(menu_item(name, "", role.name.clone()).on_click(
                                        move |_, _, cx| {
                                            people.update(cx, |people, cx| {
                                                let mut chosen = people.chosen().to_vec();
                                                chosen.retain(|other| other.id != one.id);
                                                chosen.push(one.clone());
                                                people.set(chosen, cx);
                                            });
                                            view.update(cx, |this, cx| {
                                                this.view = View::Adding;
                                                cx.notify();
                                            });
                                        },
                                    ))
                                })
                            }),
                        )
                        .named("add-role")
                }))
                .children((self.view == View::People).then(|| self.settings_button(cx))),
        };
        column()
            .gap(px(12.))
            // The list of who is found hangs under the field, over what is below it.
            .min_h(px(320.))
            .children(self.failure.clone().map(|failure| problem(failure, cx)))
            .children(self.guidance.clone().map(|guidance| {
                div()
                    .relative()
                    .child(quiet(guidance, cx))
                    .named("guidance")
            }))
            .child(head)
            .child(match self.view {
                View::People => self.draw_people(window, cx),
                View::Adding => self.draw_adding(cx),
                View::Settings => self.draw_settings(cx),
            })
    }
}

impl Share {
    fn settings_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        icon_button(
            "share-settings",
            "settings",
            cx.text("drive.share.settings"),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.view = View::Settings;
            cx.notify();
        }))
        .named("share-settings")
    }
}

impl Drive {
    pub fn share(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let Some(catalog) = self.catalog.ready().cloned() else {
            return;
        };
        let file = file.clone();
        let name = file.name.clone();
        let share = cx.new(|cx| Share::new(file, catalog, window, cx));
        let shown = share.clone();
        panel(
            move |cx| {
                let given = [("name", (&name).into())];
                cx.text_with(
                    if shown.read(cx).view == View::Settings {
                        "drive.share.settingsFor"
                    } else {
                        "drive.share.shareName"
                    },
                    &given,
                )
            },
            560.,
            share,
            window,
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_role_of_its_own_stands_before_one_from_a_folder() {
        let access: Access = serde_json::from_str(
            r#"{"owner":"o","grants":[
                {"subject":{"kind":"user","id":"a"},"role":"viewer","inherited":"f"},
                {"subject":{"kind":"members"},"role":"viewer"},
                {"subject":{"kind":"user","id":"a"},"role":"editor"}],
              "settings":[{"key":"copy","value":"viewer","from":"default","version":3,
                "choices":[{"value":"viewer","available":true}]}]}"#,
        )
        .unwrap();
        let lines = access.lines();
        assert_eq!(lines.len(), 2);
        assert!(lines[1].role == "editor" && lines[1].inherited.is_none());
        assert_eq!(access.general().unwrap().subject.value(), "members");
        assert_eq!(access.setting("copy").unwrap().version, 3);
        assert_eq!(Subject::new("user", "a").value(), "user:a");
    }
}

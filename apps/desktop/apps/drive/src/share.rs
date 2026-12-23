//! Who has a file: the page's Share dialog, `platform/client-core/src/sharing/ShareDialog.tsx`. Everything in it goes
//! through the workspace, which decides, and what it refuses is said in its words.

mod adding;
mod general;
mod people;
mod settings;

use crate::{
    Drive,
    access::{AUDIENCE, Access, ROLES, Subject, rank},
    catalog::Catalog,
    file::File,
    place::Place,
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
    drive::{AccessGrant, AccessRevoke, AccessSettingsUpdate},
    organization::{
        AudienceList, AudienceListInput, GroupList, GroupListInput, MemberList, MemberListInput,
        RoleList, RoleListInput, audience_list::Audience, role_list::Role,
    },
};
use ows_client::{Api, CallError};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Words, Workspace,
    fields::{Offer, hint, panel, problem, select, tick},
    parts::{column, heading, icon_button, menu_item, quiet, row, symbol, waiting},
    pick::{Chosen, People, Someone, group_name},
};
use serde_json::json;
use std::{collections::HashMap, sync::Arc};

/// A kind of subjects that is neither a person nor a group.
const ROLE: &str = "organization.role";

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
        cx.read::<GroupList>("", GroupListInput {}, |this, answer, cx| {
            for group in answer.unwrap_or_default() {
                let one = Someone {
                    kind: "group".into(),
                    id: group.id.clone(),
                    name: group_name(&group.id, &group.name, cx),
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
}

fn from_outside(one: &Someone) -> bool {
    ["contact", "other", "external"].contains(&one.source.as_str())
}
fn section(text: SharedString) -> gpui::Div {
    heading(text).text_size(px(14.))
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

impl Drive {
    /// Goes to where a file lies, and shows who has it. Who has a shared drive are its members, and what was thrown
    /// away is shared with nobody new.
    pub fn share_where_it_lies(
        &mut self,
        file: &File,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let thrown_away = self.files().is_some_and(|files| files.in_trash(&file.id));
        let place = if thrown_away {
            Place::Trash
        } else {
            self.place_of(file)
        };
        self.show(place, window, cx);
        self.wanted = Some(file.id.clone());
        self.arrange(cx);
        if thrown_away {
            self.say("drive.share.restoreFirst", window, cx);
        } else if file.is_drive() {
            self.manage(file, window, cx);
        } else {
            self.share(file, window, cx);
        }
    }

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

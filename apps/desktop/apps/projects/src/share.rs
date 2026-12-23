//! Who may open the project, and as what. Access for everyone and for a manager is asked about before it is given, and
//! so is taking it away.

use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Context, Entity, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::{
    Value,
    projects::{self as api, project_share_list::Grant},
};
use ows_client::api::Answer;
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words, Workspace,
    parts::{
        Ask, chip, column, confirm, failed, quiet, row, symbol, toast, toast_problem, waiting_rows,
    },
    people::person,
    pick::{Chosen, People, choice_button},
};
use serde_json::json;

use crate::goal::{Goal, Record, ShareGrant, ShareRevoke, name_of, role_text};

const DEPARTMENT: &str = "organization.department";
/// Whom access can be given to, with the texts of the tabs.
const WHOM: [(&str, &str); 4] = [
    ("user", "projects.workspace.shareTabUser"),
    ("group", "projects.workspace.shareTabGroup"),
    (DEPARTMENT, "projects.workspace.shareTabDepartment"),
    ("members", "projects.workspace.members"),
];
const ROLES: [(&str, &str); 4] = [
    ("viewer", "projects.workspace.shareRoleViewer"),
    ("commenter", "projects.workspace.shareRoleCommenter"),
    ("editor", "projects.workspace.shareRoleEditor"),
    ("manager", "projects.workspace.shareManager"),
];

struct Share {
    goal: Entity<Goal>,
    grants: Loaded<Vec<Grant>>,
    whom: &'static str,
    people: Entity<People>,
    /// Groups and departments, by id and name.
    groups: Vec<(String, SharedString)>,
    departments: Vec<(String, SharedString)>,
    chosen: String,
    role: &'static str,
    busy: bool,
    _heard: [Subscription; 2],
}

pub fn open(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let share = cx.new(|cx| Share::new(goal.clone(), window, cx));
    Ask::new(
        cx.text("projects.workspace.shareHeading"),
        cx.text("projects.workspace.done"),
    )
    .width(620.)
    .closes()
    .open(
        move |_, _| share.clone().into_any_element(),
        |_, _| true,
        window,
        cx,
    );
}

/// Puts the address of the project on the clipboard, for whoever may open it.
pub fn copy_link(id: &str, window: &mut Window, cx: &mut App) {
    let route = Route::of(["projects", "p", id]);
    let link = format!("{}/{route}", Workspace::of(cx).api.address());
    cx.write_to_clipboard(ClipboardItem::new_string(link));
    toast(cx.text("projects.workspace.shareLinkCopied"), window, cx);
}

fn named(answer: Answer<Value>, at: &str, name: &str) -> Vec<(String, SharedString)> {
    let all = answer.unwrap_or_default();
    let all = all.pointer(at).and_then(Value::as_array).cloned();
    let mut all = all
        .unwrap_or_default()
        .iter()
        .filter_map(|one| {
            let id = one["id"].as_str()?.to_owned();
            // The path of a department begins with a slash, which says nothing to a reader.
            let name = one[name].as_str().or(one["name"].as_str())?;
            Some((
                id,
                SharedString::from(name.trim_start_matches('/').to_owned()),
            ))
        })
        .collect::<Vec<_>>();
    all.sort_by(|a, b| a.1.cmp(&b.1));
    all
}

impl Share {
    fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("projects.team.find");
        let people = cx.new(|cx| People::new(hint, window, cx).one().patient());
        let heard = [
            cx.observe(&goal, |_, _, cx| cx.notify()),
            cx.subscribe(&people, |_, _, _: &Chosen, cx| cx.notify()),
        ];
        let read = |api: ows_client::Api| {
            let groups = api.call_value("organization.group.list", &json!({}));
            let input = json!({ "includeArchived": false });
            let departments = api.call_value("organization.department.list", &input);
            (
                named(groups, "", "name"),
                named(departments, "/departments", "displayPath"),
            )
        };
        cx.work(read, |this, (groups, departments), _| {
            (this.groups, this.departments) = (groups, departments);
        });
        let mut share = Self {
            goal,
            grants: Loaded::Waiting,
            whom: "user",
            people,
            groups: vec![],
            departments: vec![],
            chosen: String::new(),
            role: "viewer",
            busy: false,
            _heard: heard,
        };
        share.read(cx);
        share
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::ProjectShareListInput {
            project_id: self.goal.read(cx).id.clone(),
        };
        cx.call::<api::ProjectShareList>(input, |this, answer, _| {
            this.grants.take(answer.map(|answer| answer.grants));
        });
    }
    fn name(&self, grant: &Grant, cx: &App) -> SharedString {
        let id = grant.subject.id.as_deref().unwrap_or_default();
        let known = |all: &[(String, SharedString)]| {
            all.iter().find(|one| one.0 == id).map(|one| one.1.clone())
        };
        let found = match grant.subject.kind.as_str() {
            "members" => return cx.text("projects.workspace.members"),
            "group" => known(&self.groups),
            _ => known(&self.departments),
        };
        let label = grant.label.clone().unwrap_or_else(|| id.to_owned());
        found.unwrap_or_else(|| label.into())
    }

    fn change(
        &mut self,
        subject: Value,
        role: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.goal.read(cx).id.clone();
        self.busy = true;
        let mut input = json!({ "projectId": id, "subject": subject });
        match role {
            Some(role) => {
                input["role"] = role.into();
                cx.call_in::<ShareGrant>(window, input, |this, answer, window, cx| {
                    this.changed(answer.map(|answer| answer.grants), window, cx);
                });
            }
            None => cx.call_in::<ShareRevoke>(window, input, |this, answer, window, cx| {
                this.changed(answer.map(|answer| answer.grants), window, cx);
            }),
        }
        cx.notify();
    }
    fn changed(&mut self, answer: Answer<Vec<Grant>>, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = false;
        match answer {
            Ok(grants) => {
                self.grants = Loaded::Ready(grants);
                self.people
                    .update(cx, |people, cx| people.clear(window, cx));
                (self.chosen, self.role) = (String::new(), "viewer");
                toast(cx.text("projects.workspace.shareUpdatedNotice"), window, cx);
                self.goal.update(cx, |goal, cx| goal.read(cx));
            }
            Err(error) => toast_problem(&error, window, cx),
        }
    }
    fn give(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((subject, name)) = self.subject(cx) else {
            return;
        };
        let role = if self.whom == "members" {
            "viewer"
        } else {
            self.role
        };
        let (title, lead) = match (self.whom, role) {
            ("members", _) => ("projects.head.shareAll", "projects.workspace.allNotice"),
            (_, "manager") => ("projects.head.grant", "projects.head.confirmManager"),
            _ => return self.change(subject, Some(role), window, cx),
        };
        let view = cx.entity();
        let words = format!("{name}\n{}", cx.text(lead));
        confirm(
            cx.text(title),
            words,
            cx.text(title),
            false,
            move |window, cx| {
                view.update(cx, |this, cx| {
                    this.change(subject.clone(), Some(role), window, cx);
                });
            },
            window,
            cx,
        );
    }
    /// Who is chosen, and how they are called.
    fn subject(&self, cx: &App) -> Option<(Value, SharedString)> {
        let all = match self.whom {
            "members" => {
                let words = cx.text("projects.workspace.members");
                return Some((json!({ "kind": "members" }), words));
            }
            "user" => {
                let one = self.people.read(cx).chosen().first()?;
                let subject = json!({ "kind": "user", "id": one.id });
                return Some((subject, one.name.clone().into()));
            }
            "group" => &self.groups,
            _ => &self.departments,
        };
        let (id, name) = all.iter().find(|one| one.0 == self.chosen)?;
        Some((json!({ "kind": self.whom, "id": id }), name.clone()))
    }
    fn take_away(&mut self, grant: Grant, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name(&grant, cx);
        let view = cx.entity();
        let subject = json!(grant.subject);
        confirm(
            cx.text("projects.head.remove"),
            format!("{name}\n{}", cx.text("projects.head.revoke")),
            cx.text("projects.head.remove"),
            true,
            move |window, cx| {
                view.update(cx, |this, cx| {
                    this.change(subject.clone(), None, window, cx);
                });
            },
            window,
            cx,
        );
    }

    fn draw_give(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs = WHOM.map(|(whom, label)| {
            Button::new(whom)
                .small()
                .ghost()
                .selected(self.whom == whom)
                .label(cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    (this.whom, this.chosen, this.role) = (whom, String::new(), "viewer");
                    cx.notify();
                }))
                .named(format!("share with {whom}"))
        });
        let open_to_all = self
            .grants
            .ready()
            .is_some_and(|all| all.iter().any(|grant| grant.subject.kind == "members"));
        let this = cx.entity().downgrade();
        let who = match self.whom {
            "members" => {
                let words = if open_to_all {
                    "projects.head.already"
                } else {
                    "projects.workspace.allNotice"
                };
                quiet(cx.text(words), cx)
                    .flex_1()
                    .min_w_0()
                    .into_any_element()
            }
            "user" => div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(self.people.clone())
                .named("share-person")
                .into_any_element(),
            whom => {
                let (all, none) = if whom == "group" {
                    (&self.groups, "projects.workspace.shareSelectGroup")
                } else {
                    (
                        &self.departments,
                        "projects.workspace.shareSelectDepartment",
                    )
                };
                let mut choices = vec![(String::new(), cx.text(none))];
                choices.extend(all.iter().cloned());
                let this = this.clone();
                let choose =
                    choice_button("share-chosen", &self.chosen, choices, move |id, _, cx| {
                        let _ = this.update(cx, |this, cx| {
                            this.chosen = id;
                            cx.notify();
                        });
                    });
                row().flex_1().min_w_0().child(choose).into_any_element()
            }
        };
        let role = (self.whom != "members").then(|| {
            let choices = ROLES.map(|(role, label)| (role, cx.text(label))).to_vec();
            choice_button("share-role", &self.role, choices, move |role, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.role = role;
                    cx.notify();
                });
            })
        });
        let asks = self.whom == "members" || self.role == "manager";
        let none = self.subject(cx).is_none() || (self.whom == "members" && open_to_all);
        let give = Button::new("give-access")
            .outline()
            .label(cx.text(if asks {
                "projects.head.next"
            } else {
                "projects.workspace.addParticipantSubmit"
            }))
            .disabled(self.busy || none)
            .on_click(cx.listener(|this, _, window, cx| this.give(window, cx)))
            .named("give-access");
        column()
            .gap(px(10.))
            .child(row().gap(px(4.)).children(tabs))
            .child(
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(who)
                    .children(role)
                    .child(give),
            )
            .into_any_element()
    }
    fn draw_grant(
        &self,
        at: usize,
        grant: &Grant,
        manages: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let name = self.name(grant, cx);
        let id = grant.subject.id.clone().unwrap_or_default();
        let face = match grant.subject.kind.as_str() {
            "user" => person(&id, name.clone(), None, 26., cx).into_any_element(),
            DEPARTMENT => symbol("account_tree").size(px(20.)).into_any_element(),
            _ => symbol("group").size(px(20.)).into_any_element(),
        };
        let role = ROLES.iter().find(|role| role.0 == grant.role);
        let gone = grant.clone();
        let remove = manages.then(|| {
            Button::new(("take-access", at))
                .ghost()
                .small()
                .label(cx.text("projects.workspace.removeParticipant"))
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.take_away(gone.clone(), window, cx);
                }))
                .named(format!("take access {name}"))
        });
        row()
            .h(px(40.))
            .gap(px(10.))
            .child(row().w(px(28.)).justify_center().child(face))
            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
            .children(role.map(|role| {
                chip(
                    cx.text(role.1),
                    paint.primary_container,
                    paint.on_primary_container,
                )
            }))
            .children(remove)
            .into_any_element()
    }
}

impl Render for Share {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let paint = cx.paint();
        let manages = goal.manages();
        let team = goal.participants.iter().map(|one| {
            let name = name_of(one);
            row()
                .h(px(36.))
                .gap(px(10.))
                .child(row().w(px(28.)).justify_center().child(person(
                    &one.user_id,
                    name.clone(),
                    None,
                    24.,
                    cx,
                )))
                .child(div().flex_1().min_w_0().truncate().child(name))
                .child(chip(
                    role_text(&one.role, cx),
                    paint.surface_container_high,
                    paint.on_surface_variant,
                ))
        });
        let title = |text: &str| div().font_weight(FontWeight::BOLD).child(cx.text(text));
        let team = column()
            .child(title("projects.head.memberList"))
            .children(team.collect::<Vec<_>>());
        let shared = match &self.grants {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(grants) if grants.is_empty() => div().into_any_element(),
            Loaded::Ready(grants) => {
                let head = title("projects.workspace.shareGroupsHeading");
                let lines = grants
                    .iter()
                    .enumerate()
                    .map(|(at, grant)| self.draw_grant(at, grant, manages, cx))
                    .collect::<Vec<_>>();
                column().child(head).children(lines).into_any_element()
            }
        };
        let id = goal.id.clone();
        let copy = Button::new("copy-link")
            .ghost()
            .small()
            .icon(symbol("link").size(px(16.)))
            .label(cx.text("projects.workspace.shareCopyLink"))
            .on_click(move |_, window, cx| copy_link(&id, window, cx))
            .named("copy-link");
        column()
            .gap(px(14.))
            .child(quiet(cx.text("projects.workspace.shareLead"), cx))
            .children(manages.then(|| self.draw_give(cx)))
            .child(
                column()
                    .id("who has access")
                    .max_h(px(340.))
                    .overflow_y_scroll()
                    .gap(px(14.))
                    .child(shared)
                    .child(team),
            )
            .child(row().child(copy))
    }
}

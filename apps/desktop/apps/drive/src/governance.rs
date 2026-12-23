//! The rules of a shared drive: which department owns it, who has it without being asked, who decides about access, and
//! how files are published into it. The page's form of the same in `TeamDrive.tsx`.

use crate::{
    Drive,
    details::section,
    form::{Offer, hint, problem, select, tick},
    members::ROLES,
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::{
    Capability,
    drive::{
        DriveGovernanceGet, DriveGovernanceGetInput, DriveGovernanceUpdate, LabelDefinitionList,
        LabelDefinitionListInput, label_definition_list::Definition,
    },
    organization::{
        DepartmentList, DepartmentListInput, MemberList, MemberListInput,
        department_list::Department,
    },
};
use ows_ui::{
    Calls, Loaded, Named, Words,
    parts::{column, field, icon_button, row},
    people::person,
    pick::{Chosen, People},
};
use serde_json::{Value, json};
use std::collections::HashMap;

/// Who approves, as the workspace names it, and the text that says so.
const SOURCES: [(&str, &str); 4] = [
    ("drive_managers", "drive.approver.managers"),
    ("department_heads", "drive.approver.heads"),
    ("designated", "drive.approver.designated"),
    ("org_admins", "drive.approver.administrators"),
];
const AUDIENCES: [&str; 3] = ["none", "members", "departments"];
/// The most approvals a drive can ask for: `MAX_REQUIRED_APPROVALS` of the page.
const MOST_APPROVALS: i64 = 20;

/// Which of the two rules a field belongs to.
#[derive(Clone, Copy, PartialEq)]
enum Rule {
    Access,
    Publish,
}
impl Rule {
    fn key(self) -> &'static str {
        match self {
            Self::Access => "accessApproval",
            Self::Publish => "publishApproval",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Access => "access",
            Self::Publish => "publish",
        }
    }
}

pub struct Governance {
    id: String,
    drive: Entity<Drive>,
    /// The rules as the workspace writes them: what is not shown here goes back as it came.
    rules: Loaded<Value>,
    pub version: i64,
    departments: Vec<Department>,
    labels: Vec<Definition>,
    names: HashMap<String, String>,
    pickers: Option<[Entity<People>; 2]>,
    busy: bool,
    said: Option<SharedString>,
    problem: Option<SharedString>,
    _heard: Vec<Subscription>,
}

/// The rules were saved, and with them the version of the drive's settings went up.
pub struct Saved;
impl gpui::EventEmitter<Saved> for Governance {}

impl Governance {
    pub fn new(id: String, drive: Entity<Drive>, cx: &mut Context<Self>) -> Self {
        cx.read::<DepartmentList>("", DepartmentListInput::default(), |this, answer, _| {
            if let Ok(all) = answer {
                this.departments = all.departments;
            }
        });
        let input = LabelDefinitionListInput {
            include_archived: None,
        };
        cx.read::<LabelDefinitionList>("", input, |this, answer, _| {
            if let Ok(all) = answer {
                this.labels = all;
                this.labels.retain(|one| one.state == "active");
            }
        });
        cx.read::<MemberList>("", MemberListInput::default(), |this, answer, _| {
            for one in answer.unwrap_or_default() {
                this.names.insert(one.user_id, one.name);
            }
        });
        let mut this = Self {
            id,
            drive,
            rules: Loaded::Waiting,
            version: 0,
            departments: vec![],
            labels: vec![],
            names: HashMap::new(),
            pickers: None,
            busy: false,
            said: None,
            problem: None,
            _heard: vec![],
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = DriveGovernanceGetInput {
            id: self.id.clone(),
        };
        cx.call::<DriveGovernanceGet>(input, |this, answer, _| {
            let answer = answer.map(|known| {
                this.version = known.settings_version;
                serde_json::to_value(known.governance).unwrap_or_default()
            });
            this.rules.take(answer);
        });
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(rules) = self.rules.ready().cloned() else {
            return;
        };
        (self.busy, self.said, self.problem) = (true, None, None);
        let input = json!({
            "id": self.id, "governance": without_nothing(rules), "expectedVersion": self.version,
        });
        cx.work(
            move |api| api.call_value(DriveGovernanceUpdate::ID, &input),
            |this, answer, cx| {
                this.busy = false;
                match answer {
                    Ok(drive) => {
                        this.version = drive["settingsVersion"].as_i64().unwrap_or(this.version);
                        cx.emit(Saved);
                        this.said = Some(cx.text("drive.teamDrives.governance.saved"));
                        this.drive.update(cx, |drive, cx| drive.read(cx));
                    }
                    Err(error) => {
                        this.problem = Some(cx.problem(&error));
                        if error.code() == "conflict" {
                            this.read(cx);
                        }
                    }
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Changes one of the rules, by where it stands: `/accessApproval/requiredApprovals`.
    fn set(&mut self, at: &str, value: Value, cx: &mut Context<Self>) {
        self.said = None;
        if let Some(rules) = self.rules.ready_mut() {
            let (over, key) = at.rsplit_once('/').unwrap_or(("", at));
            if let Some(Value::Object(over)) = rules.pointer_mut(over) {
                over.insert(key.to_owned(), value);
            }
        }
        cx.notify();
    }
    fn text<'a>(rules: &'a Value, at: &str) -> &'a str {
        rules
            .pointer(at)
            .and_then(Value::as_str)
            .unwrap_or_default()
    }
    fn list(rules: &Value, at: &str) -> Vec<String> {
        let all = rules.pointer(at).and_then(Value::as_array);
        all.into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_owned))
            .collect()
    }

    /// A menu that sets one rule. An empty value stands for none.
    fn menu(
        &self,
        name: String,
        at: String,
        value: &str,
        offers: Vec<Offer>,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = cx.entity();
        row().child(select(
            name,
            value,
            offers,
            self.busy,
            move |value, _, cx| {
                let value = if value.is_empty() {
                    Value::Null
                } else {
                    Value::from(value)
                };
                view.update(cx, |this, cx| this.set(&at, value, cx));
            },
        ))
    }
    fn tick(
        &self,
        name: &'static str,
        at: &'static str,
        text: &str,
        rules: &Value,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let view = cx.entity();
        let on = rules.pointer(at) == Some(&Value::Bool(true));
        tick(name, cx.text(text), on, self.busy, move |on, _, cx| {
            view.update(cx, |this, cx| this.set(at, Value::from(on), cx));
        })
    }
    fn departments(&self, none: &str, cx: &App) -> Vec<Offer> {
        let mut offers = vec![Offer::new("", cx.text(none))];
        offers.extend(self.departments.iter().map(|one| {
            let name = one.display_path.clone().unwrap_or_else(|| one.name.clone());
            Offer::new(&*one.id, name)
        }));
        offers
    }

    fn draw_audience(&self, rules: &Value, cx: &mut Context<Self>) -> Div {
        let audience = Self::text(rules, "/defaultAudience");
        let role = Self::text(rules, "/defaultAudienceRole").to_owned();
        let offers = AUDIENCES
            .map(|one| {
                let text = cx.text(&format!("drive.teamDrives.governance.audience.{one}"));
                Offer::new(one, text)
            })
            .to_vec();
        let chosen = Self::list(rules, "/defaultDepartmentIds");
        let departments = (audience == "departments").then(|| {
            let part = column().gap(px(6.));
            if self.departments.is_empty() {
                return part.child(hint(
                    cx.text("drive.teamDrives.governance.noDepartments"),
                    cx,
                ));
            }
            part.children(self.departments.iter().map(|one| {
                let (id, view) = (one.id.clone(), cx.entity());
                let on = chosen.contains(&id);
                let chosen = chosen.clone();
                let name = one.display_path.clone().unwrap_or_else(|| one.name.clone());
                gpui_component::checkbox::Checkbox::new(SharedString::from(id.clone()))
                    .label(name)
                    .checked(on)
                    .disabled(self.busy)
                    .on_click(move |on, _, cx| {
                        let mut chosen = chosen.clone();
                        chosen.retain(|one| *one != id);
                        if *on {
                            chosen.push(id.clone());
                        }
                        view.update(cx, |this, cx| {
                            this.set("/defaultDepartmentIds", Value::from(chosen), cx);
                        });
                    })
            }))
        });
        // Whoever has the drive without being asked is never its manager.
        let roles = ROLES[..4]
            .iter()
            .map(|role| Offer::new(*role, cx.text(&format!("drive.role.{role}"))))
            .collect();
        let kind = self.menu(
            "audience".into(),
            "/defaultAudience".into(),
            audience,
            offers,
            cx,
        );
        let has_role = audience != "none";
        column()
            .gap(px(12.))
            .child(field(
                cx.text("drive.teamDrives.governance.defaultAudience"),
                kind,
                cx,
            ))
            .children(departments)
            .when(has_role, |part| {
                let role = self.menu(
                    "audience-role".into(),
                    "/defaultAudienceRole".into(),
                    &role,
                    roles,
                    cx,
                );
                part.child(field(
                    cx.text("drive.teamDrives.governance.defaultRole"),
                    role,
                    cx,
                ))
            })
    }

    /// Who approves, and how many of them: the same for access and for publishing.
    fn draw_approvers(&self, rule: Rule, rules: &Value, cx: &mut Context<Self>) -> Div {
        let (key, name) = (rule.key(), rule.name());
        let source = Self::text(rules, &format!("/{key}/approverSource")).to_owned();
        let offers = SOURCES
            .map(|(source, text)| Offer::new(source, cx.text(text)))
            .to_vec();
        let sources = self.menu(
            format!("{name}-source"),
            format!("/{key}/approverSource"),
            &source,
            offers,
            cx,
        );
        let required = rules
            .pointer(&format!("/{key}/requiredApprovals"))
            .and_then(Value::as_i64)
            .unwrap_or(1);
        let step = |by: i64, icon: &str, id: &str, cx: &mut Context<Self>| {
            let at = format!("/{key}/requiredApprovals");
            let next = required + by;
            icon_button(
                SharedString::from(format!("{name}-{id}")),
                icon,
                cx.text("drive.teamDrives.governance.requiredApprovals"),
            )
            .disabled(self.busy || !(1..=MOST_APPROVALS).contains(&next))
            .on_click(cx.listener(move |this, _, _, cx| this.set(&at, Value::from(next), cx)))
            .named(format!("{name}-{id}"))
        };
        let (fewer, more) = (
            step(-1, "keyboard_arrow_down", "fewer", cx),
            step(1, "keyboard_arrow_up", "more", cx),
        );
        let (say_source, say_count) = match rule {
            Rule::Access => (
                "drive.teamDrives.governance.approverSource",
                "drive.teamDrives.governance.accessQuorumHint",
            ),
            Rule::Publish => (
                "drive.teamDrives.governance.publishApproverSource",
                "drive.teamDrives.governance.publishQuorumHint",
            ),
        };
        let department = (source == "department_heads").then(|| {
            let at = format!("/{key}/departmentId");
            let chosen = Self::text(rules, &at).to_owned();
            let offers = self.departments("drive.teamDrives.governance.useOwnerDepartment", cx);
            let menu = self.menu(format!("{name}-department"), at, &chosen, offers, cx);
            field(
                cx.text("drive.teamDrives.governance.approverDepartment"),
                menu,
                cx,
            )
        });
        let designated = (source == "designated").then(|| self.draw_designated(rule, rules, cx));
        column()
            .gap(px(12.))
            .child(field(cx.text(say_source), sources, cx))
            .children(department)
            .children(designated)
            .child(field(
                cx.text("drive.teamDrives.governance.requiredApprovals"),
                row()
                    .gap(px(8.))
                    .child(fewer)
                    .child(div().child(required.to_string()))
                    .child(more),
                cx,
            ))
            .child(hint(
                cx.text_with(say_count, &[("count", required.into())]),
                cx,
            ))
    }

    fn draw_designated(&self, rule: Rule, rules: &Value, cx: &mut Context<Self>) -> Div {
        let at = format!("/{}/approverUserIds", rule.key());
        let chosen = Self::list(rules, &at);
        let lines: Vec<AnyElement> = chosen
            .iter()
            .map(|id| {
                let name = self.names.get(id).cloned().unwrap_or_else(|| id.clone());
                let (at, left): (_, Vec<String>) = (
                    at.clone(),
                    chosen.iter().filter(|one| *one != id).cloned().collect(),
                );
                let say = cx.text_with(
                    "drive.teamDrives.governance.removeApprover",
                    &[("name", (&name).into())],
                );
                row()
                    .gap(px(8.))
                    .child(person(id, name.clone(), None, 20., cx))
                    .child(div().flex_1().child(name))
                    .child(
                        icon_button(SharedString::from(format!("drop {id}")), "close", say)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set(&at, Value::from(left.clone()), cx);
                            })),
                    )
                    .into_any_element()
            })
            .collect();
        let picker = self
            .pickers
            .as_ref()
            .map(|pickers| pickers[usize::from(rule == Rule::Publish)].clone());
        column()
            .gap(px(6.))
            .child(div().child(cx.text("drive.teamDrives.governance.designatedApprovers")))
            .children(lines)
            .children(picker.map(|picker| {
                div()
                    .relative()
                    .child(picker)
                    .named(format!("{}-designated", rule.name()))
            }))
    }

    fn picker(
        &mut self,
        rule: Rule,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<People> {
        let say = cx.text("drive.teamDrives.governance.addApproverPlaceholder");
        let picker = cx.new(|cx| {
            People::new(say, window, cx)
                .finds(&["person"], &["directory"])
                .patient()
                .one()
        });
        let heard = cx.subscribe_in(
            &picker,
            window,
            move |this, picker, _: &Chosen, window, cx| {
                let Some(one) = picker.read(cx).chosen().first().cloned() else {
                    return;
                };
                picker.update(cx, |picker, cx| picker.clear(window, cx));
                this.names.insert(one.id.clone(), one.name);
                let at = format!("/{}/approverUserIds", rule.key());
                let mut chosen = this
                    .rules
                    .ready()
                    .map(|rules| Self::list(rules, &at))
                    .unwrap_or_default();
                if !chosen.contains(&one.id) {
                    chosen.push(one.id);
                    this.set(&at, Value::from(chosen), cx);
                }
            },
        );
        self._heard.push(heard);
        picker
    }
}

/// The rules without what is not set: the workspace takes an absent rule for none.
fn without_nothing(value: Value) -> Value {
    match value {
        Value::Object(all) => all
            .into_iter()
            .filter(|(key, value)| !value.is_null() || key.ends_with("Id"))
            .map(|(key, value)| (key, without_nothing(value)))
            .collect(),
        value => value,
    }
}

impl Render for Governance {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pickers.is_none() {
            self.pickers = Some([
                self.picker(Rule::Access, window, cx),
                self.picker(Rule::Publish, window, cx),
            ]);
        }
        let title = section(cx.text("drive.teamDrives.governance.title"), cx).gap(px(12.));
        let rules = match &self.rules {
            Loaded::Waiting => return title,
            Loaded::Failed(error) => return title.child(problem(cx.problem(error), cx)),
            Loaded::Ready(rules) => rules.clone(),
        };
        let owner = Self::text(&rules, "/ownerDepartmentId").to_owned();
        let offers = self.departments("drive.teamDrives.governance.ownerDeptNone", cx);
        let owner = self.menu(
            "owner-department".into(),
            "/ownerDepartmentId".into(),
            &owner,
            offers,
            cx,
        );
        let publishes = rules.pointer("/publishApproval/enabled") == Some(&Value::Bool(true));
        let label = Self::text(&rules, "/publishApproval/defaultLabelId").to_owned();
        let mut labels = vec![Offer::new(
            "",
            cx.text("drive.teamDrives.governance.defaultLabelNone"),
        )];
        labels.extend(
            self.labels
                .iter()
                .map(|one| Offer::new(&*one.id, one.name.clone())),
        );
        let label = self.menu(
            "publish-label".into(),
            "/publishApproval/defaultLabelId".into(),
            &label,
            labels,
            cx,
        );
        title
            .child(field(
                cx.text("drive.teamDrives.governance.ownerDepartment"),
                owner,
                cx,
            ))
            .child(self.draw_audience(&rules, cx))
            .child(
                section(cx.text("drive.teamDrives.governance.accessHeading"), cx)
                    .gap(px(12.))
                    .child(self.draw_approvers(Rule::Access, &rules, cx))
                    .child(self.tick(
                        "cross-department",
                        "/accessApproval/allowCrossDepartmentRequests",
                        "drive.teamDrives.governance.allowCrossDepartment",
                        &rules,
                        cx,
                    ))
                    .child(self.tick(
                        "cross-organization",
                        "/accessApproval/allowCrossOrganizationRequests",
                        "drive.teamDrives.governance.allowCrossOrganization",
                        &rules,
                        cx,
                    ))
                    .child(hint(
                        cx.text("drive.teamDrives.governance.crossOrgGuestsHint"),
                        cx,
                    )),
            )
            .child(
                section(cx.text("drive.teamDrives.governance.publishHeading"), cx)
                    .gap(px(12.))
                    .child(self.tick(
                        "publish-enabled",
                        "/publishApproval/enabled",
                        "drive.teamDrives.governance.publishEnabled",
                        &rules,
                        cx,
                    ))
                    .when(publishes, |part| {
                        part.child(self.draw_approvers(Rule::Publish, &rules, cx))
                            .child(field(
                                cx.text("drive.teamDrives.governance.defaultLabel"),
                                label,
                                cx,
                            ))
                            .child(self.tick(
                                "lock-on-publish",
                                "/publishApproval/lockOnPublish",
                                "drive.teamDrives.governance.lockOnPublish",
                                &rules,
                                cx,
                            ))
                    }),
            )
            .children(self.said.clone().map(|said| hint(said, cx)))
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .child(
                row().child(
                    Button::new("save-rules")
                        .primary()
                        .small()
                        .label(cx.text("drive.teamDrives.governance.save"))
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
                        .named("save-rules"),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_set_is_left_out_but_a_department_that_was_taken_away() {
        let rules = json!({
            "ownerDepartmentId": null, "note": null,
            "accessApproval": { "departmentId": "a", "requiredApprovals": 2, "more": null },
        });
        let sent = without_nothing(rules);
        assert_eq!(
            sent,
            json!({
                "ownerDepartmentId": null,
                "accessApproval": { "departmentId": "a", "requiredApprovals": 2 },
            })
        );
    }
}

//! Asks others to approve a file: who, in which order, until when, and with what beside it. The page's
//! `FileApprovalModal.tsx`. Who of them cannot open the file is asked about first, as before anything is sent.

use crate::{
    Drive,
    file::File,
    form::{Offer, hint, panel, problem, select, tick},
    lacking::{Check, Lacking},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerState},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
};
use jiff::ToSpan;
use ows_api::{
    Capability,
    approvals::CategoryList,
    drive::{
        AccessGrant, ApprovalRequest, ApprovalRequestInput, PolicyApprovalsGet,
        PolicyApprovalsGetInput, approval_request::Approver, file_access_check::Recipient,
    },
    organization::{
        DepartmentList, DepartmentListInput, GroupList, GroupListInput,
        department_list::Department, group_list::Group,
    },
};
use ows_client::CallError;
use ows_ui::{
    Calls, Named, Paints, When, Words, Workspace,
    parts::{column, confirm, field, icon_button, quiet, row, symbol, toast},
    people::person,
    pick::{Chosen, People},
};
use serde::Deserialize;
use serde_json::json;

const KINDS: [&str; 5] = ["user", "group", "manager", "department_head", "external"];
/// How many files a search for something to attach shows.
const FOUND: usize = 6;

/// The capability's description leaves out what it answers.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Category {
    id: String,
    name: String,
    enabled: bool,
}

struct Approving {
    drive: Entity<Drive>,
    file: File,
    kind: String,
    people: Entity<People>,
    groups: Vec<Group>,
    group: String,
    departments: Vec<Department>,
    department: String,
    everyone: bool,
    email: Entity<InputState>,
    name: Entity<InputState>,
    may_ask_outside: bool,
    approvers: Vec<(Approver, SharedString)>,
    in_order: bool,
    due: Entity<DatePickerState>,
    categories: Vec<Category>,
    category: String,
    message: Entity<TextareaState>,
    looked_for: Entity<InputState>,
    attached: Vec<File>,
    lock: bool,
    busy: bool,
    problem: Option<SharedString>,
    /// Who cannot open what is sent, while the person is asked about it.
    lacking: Option<Lacking>,
    _heard: Vec<Subscription>,
}

impl Drive {
    pub fn ask_for_approval(&self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let (drive, file) = (cx.entity(), file.clone());
        let view = cx.new(|cx| Approving::new(drive, file, window, cx));
        panel(
            |cx| cx.text("drive.approvals.requestTitle"),
            520.,
            view,
            window,
            cx,
        );
    }
}

impl Approving {
    fn new(drive: Entity<Drive>, file: File, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let me = Workspace::of(cx).me.user.id.clone();
        let say = |id: &str, cx: &mut Context<Self>| cx.text(id);
        let words = say("drive.approvals.selectPersonPlaceholder", cx);
        let people = cx.new(|cx| {
            People::new(words, window, cx)
                .finds(&["person"], &["directory"])
                .without([me])
                .patient()
                .one()
        });
        let words = say("drive.approvals.externalEmailPlaceholder", cx);
        let email = cx.new(|cx| InputState::new(window, cx).placeholder(words));
        let words = say("drive.approvals.externalNamePlaceholder", cx);
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(words));
        let words = say("drive.approvals.messagePlaceholder", cx);
        let message = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(words)
        });
        let words = say("drive.approvals.findFile", cx);
        let looked_for = cx.new(|cx| InputState::new(window, cx).placeholder(words));
        let heard = vec![
            cx.subscribe_in(&people, window, |this, people, _: &Chosen, window, cx| {
                let Some(one) = people.read(cx).chosen().first().cloned() else {
                    return;
                };
                let approver = Approver {
                    kind: "user".to_owned(),
                    user_id: Some(one.id),
                    ..Default::default()
                };
                this.approvers.push((approver, one.name.into()));
                let known: Vec<String> = this
                    .approvers
                    .iter()
                    .filter_map(|(approver, _)| approver.user_id.clone())
                    .collect();
                people.update(cx, |people, cx| {
                    people.clear(window, cx);
                    people.leave_out(known);
                });
                this.problem = None;
                cx.notify();
            }),
            cx.subscribe(&looked_for, |_, _, _: &InputEvent, cx| cx.notify()),
        ];
        let due = cx.new(|cx| DatePickerState::new(window, cx));
        cx.read::<GroupList>("", GroupListInput::default(), |this, answer, _| {
            if let Ok(groups) = answer {
                this.groups = groups;
                this.groups.retain(|group| group.policy_only != Some(true));
            }
        });
        cx.read::<DepartmentList>("", DepartmentListInput::default(), |this, answer, _| {
            if let Ok(all) = answer {
                this.departments = all.departments;
            }
        });
        cx.read::<PolicyApprovalsGet>("", PolicyApprovalsGetInput {}, |this, answer, _| {
            this.may_ask_outside = answer.is_ok_and(|policy| policy.allow_external_approvers);
        });
        if Workspace::of(cx).has("approvals") {
            cx.work(
                |api| api.call_value(CategoryList::ID, &json!({})),
                |this, answer, cx| match answer {
                    Ok(answer) => {
                        let all: Vec<Category> =
                            serde_json::from_value(answer["categories"].clone())
                                .unwrap_or_default();
                        this.categories = all.into_iter().filter(|one| one.enabled).collect();
                    }
                    Err(_) => {
                        this.problem = Some(cx.text("drive.approvals.categoriesUnavailable"));
                    }
                },
            );
        }
        Self {
            drive,
            file,
            kind: "user".to_owned(),
            people,
            groups: vec![],
            group: String::new(),
            departments: vec![],
            department: String::new(),
            everyone: false,
            email,
            name,
            may_ask_outside: false,
            approvers: vec![],
            in_order: false,
            due,
            categories: vec![],
            category: String::new(),
            message,
            looked_for,
            attached: vec![],
            lock: false,
            busy: false,
            problem: None,
            lacking: None,
            _heard: heard,
        }
    }

    /// Adds who was described with the fields: a group, a manager, the head of a department, someone outside.
    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.problem = None;
        let mut approver = Approver {
            kind: self.kind.clone(),
            ..Default::default()
        };
        let everyone = self.everyone.then_some(true);
        let label = match self.kind.as_str() {
            "group" => {
                let Some(group) = self.groups.iter().find(|group| group.id == self.group) else {
                    self.problem = Some(cx.text("drive.approvals.errorSelectGroup"));
                    return cx.notify();
                };
                (approver.group_id, approver.require_all) = (Some(group.id.clone()), everyone);
                match everyone {
                    Some(_) => {
                        format!("{} ({})", group.name, cx.text("drive.approvals.allMembers"))
                    }
                    None => group.name.clone(),
                }
                .into()
            }
            "manager" => {
                approver.level = Some(1);
                cx.text("drive.approvals.target.manager")
            }
            "department_head" => {
                approver.require_all = everyone;
                match self
                    .departments
                    .iter()
                    .find(|one| one.id == self.department)
                {
                    Some(one) => {
                        approver.department_id = Some(one.id.clone());
                        let name = one.name.as_str();
                        cx.text_with("drive.approvals.deptHeadNamed", &[("name", name.into())])
                    }
                    None => cx.text("drive.approvals.deptHeadOwn"),
                }
            }
            _ => {
                let email = self.email.read(cx).value().trim().to_owned();
                let name = self.name.read(cx).value().trim().to_owned();
                if !is_address(&email) {
                    self.problem = Some(cx.text("drive.approvals.errorExternalEmail"));
                    return cx.notify();
                }
                for field in [&self.email, &self.name] {
                    field.update(cx, |field, cx| field.set_value("", window, cx));
                }
                let label = if name.is_empty() {
                    email.clone()
                } else {
                    format!("{name} ({email})")
                };
                approver.email = Some(email);
                approver.name = (!name.is_empty()).then_some(name);
                label.into()
            }
        };
        self.approvers.push((approver, label));
        (self.group, self.department, self.everyone) = Default::default();
        cx.notify();
    }

    fn move_approver(&mut self, at: usize, by: isize, cx: &mut Context<Self>) {
        let to = at.saturating_add_signed(by);
        if to < self.approvers.len() {
            self.approvers.swap(at, to);
            cx.notify();
        }
    }

    /// Whether something would be lost by leaving.
    fn has_begun(&self, cx: &App) -> bool {
        !self.approvers.is_empty()
            || !self.attached.is_empty()
            || !self.message.read(cx).value().trim().is_empty()
            || !self.category.is_empty()
            || self.lock
            || self.due.read(cx).date().start().is_some()
    }
    fn leave(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_begun(cx) {
            return window.close_dialog(cx);
        }
        confirm(
            cx.text("drive.review.discard"),
            self.file.name.clone(),
            cx.text("drive.review.discardAction"),
            true,
            // The question closes itself; the form under it goes with it.
            |window, cx| window.close_all_dialogs(cx),
            window,
            cx,
        );
    }

    /// Asks first who cannot open what is sent, and sends where nobody is.
    fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let recipients: Vec<Recipient> = self
            .approvers
            .iter()
            .filter_map(|(approver, _)| {
                let id = approver.user_id.clone().or(approver.group_id.clone())?;
                let kind = approver.kind.clone();
                Some(Recipient { id, kind })
            })
            .collect();
        if recipients.is_empty() {
            return self.send(window, cx);
        }
        let mut files = vec![self.file.id.clone()];
        files.extend(self.attached.iter().map(|file| file.id.clone()));
        (self.busy, self.problem) = (true, None);
        cx.work_in(
            window,
            move |api| Check::ask(&api, files, recipients),
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(mut check) => {
                        check.name(|id| {
                            this.approvers.iter().find_map(|(approver, name)| {
                                [&approver.user_id, &approver.group_id]
                                    .into_iter()
                                    .any(|one| one.as_deref() == Some(id))
                                    .then(|| name.to_string())
                            })
                        });
                        if check.is_lacking() {
                            this.lacking = Some(Lacking::new(check));
                        } else {
                            this.send(window, cx);
                        }
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Gives those who cannot open the files the role that was chosen, where it was, and sends.
    fn go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(grants) = self.lacking.as_ref().map(Lacking::grants) else {
            return;
        };
        self.busy = true;
        cx.work_in(
            window,
            move |api| {
                grants
                    .iter()
                    .try_for_each(|grant| api.call_value(AccessGrant::ID, grant).map(drop))
            },
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(()) => {
                        this.lacking = None;
                        this.send(window, cx);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let some = |text: String| (!text.is_empty()).then_some(text);
        // Until the end of the day, where the person is.
        let due = self.due.read(cx).date().start().and_then(|day| {
            let zone = cx.clock().now().time_zone().clone();
            let next = day.checked_add(1.day()).ok()?;
            let next = next.to_zoned_datetime(zone).ok()?;
            Some((next.timestamp().as_millisecond() - 1) as f64)
        });
        let input = ApprovalRequestInput {
            file_id: self.file.id.clone(),
            approvers: self.approvers.iter().map(|(one, _)| one.clone()).collect(),
            mode: Some(
                if self.in_order {
                    "sequential"
                } else {
                    "parallel"
                }
                .to_owned(),
            ),
            message: some(self.message.read(cx).value().trim().to_owned()),
            due_at: due,
            lock_on_request: Some(self.lock),
            category_id: some(self.category.clone()),
            attachment_ids: (!self.attached.is_empty())
                .then(|| self.attached.iter().map(|file| file.id.clone()).collect()),
            related_request_ids: None,
        };
        self.busy = true;
        cx.call_in::<ApprovalRequest>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => {
                    window.close_dialog(cx);
                    toast(cx.text("drive.approvals.requestedNotice"), window, cx);
                    this.drive.update(cx, |drive, cx| drive.read(cx));
                }
                Err(error) => this.problem = Some(refusal(&error, cx)),
            }
            cx.notify();
        });
        cx.notify();
    }

    fn draw_who(&self, cx: &mut Context<Self>) -> Div {
        let view = cx.entity();
        let offers = KINDS
            .into_iter()
            .filter(|kind| *kind != "department_head" || !self.departments.is_empty())
            .map(|kind| {
                let text = match kind {
                    "department_head" => "drive.approvals.target.departmentHead".to_owned(),
                    kind => format!("drive.approvals.target.{kind}"),
                };
                Offer::new(kind, cx.text(&text)).allowed(kind != "external" || self.may_ask_outside)
            })
            .collect();
        let chosen = view.clone();
        let kinds = select(
            "approver-kind",
            &self.kind,
            offers,
            self.busy,
            move |kind, _, cx| {
                chosen.update(cx, |this, cx| {
                    (this.kind, this.everyone, this.problem) = (kind, false, None);
                    cx.notify();
                });
            },
        );
        let field: Option<AnyElement> = match self.kind.as_str() {
            "user" => Some(
                div()
                    .relative()
                    .flex_1()
                    .child(self.people.clone())
                    .named("approver")
                    .into_any_element(),
            ),
            "group" => {
                let mut offers = vec![Offer::new(
                    "",
                    cx.text("drive.approvals.selectGroupPlaceholder"),
                )];
                // Of a department's two groups the one with everything below it stands for both.
                offers.extend(
                    self.groups
                        .iter()
                        .filter(|group| {
                            group.kind.as_deref() != Some("department")
                                || group.include_descendants == Some(true)
                        })
                        .map(|group| Offer::new(&*group.id, group.name.clone())),
                );
                let view = view.clone();
                Some(
                    select(
                        "approver-group",
                        &self.group,
                        offers,
                        self.busy,
                        move |id, _, cx| {
                            view.update(cx, |this, cx| {
                                this.group = id;
                                cx.notify();
                            });
                        },
                    )
                    .into_any_element(),
                )
            }
            "department_head" => {
                let mut offers = vec![Offer::new("", cx.text("drive.approvals.deptHeadOwn"))];
                offers.extend(self.departments.iter().map(|one| {
                    let name = one.display_path.clone().unwrap_or(one.name.clone());
                    Offer::new(&*one.id, name)
                }));
                let view = view.clone();
                Some(
                    select(
                        "approver-department",
                        &self.department,
                        offers,
                        self.busy,
                        move |id, _, cx| {
                            view.update(cx, |this, cx| {
                                this.department = id;
                                cx.notify();
                            });
                        },
                    )
                    .into_any_element(),
                )
            }
            "external" => Some(
                row()
                    .flex_1()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.email).small())
                            .named("approver-email"),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.name).small())
                            .named("approver-name"),
                    )
                    .into_any_element(),
            ),
            _ => None,
        };
        let add = (self.kind != "user").then(|| {
            Button::new("add-approver")
                .outline()
                .small()
                .icon(symbol("add"))
                .label(cx.text("drive.approvals.add"))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))
                .named("add-approver")
        });
        let several = matches!(self.kind.as_str(), "group" | "department_head").then(|| {
            tick(
                "require-all",
                cx.text("drive.approvals.requireAll"),
                self.everyone,
                self.busy,
                move |on, _, cx| {
                    view.update(cx, |this, cx| {
                        this.everyone = on;
                        cx.notify();
                    });
                },
            )
        });
        column()
            .gap(px(8.))
            .child(quiet(cx.text("drive.approvals.addApprovers"), cx))
            .child(row().gap(px(8.)).child(kinds).children(field).children(add))
            .children(several)
            .when(!self.may_ask_outside, |part| {
                part.child(hint(cx.text("drive.approvals.externalDisabledHint"), cx))
            })
            .children(
                (0..self.approvers.len())
                    .map(|at| self.draw_approver(at, cx))
                    .collect::<Vec<_>>(),
            )
    }

    fn draw_approver(&self, at: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (approver, label) = &self.approvers[at];
        let last = at + 1 == self.approvers.len();
        let arrow = |name: &str, icon: &str, text: &str, by: isize, cx: &mut Context<Self>| {
            icon_button(
                SharedString::from(format!("{name} {at}")),
                icon,
                cx.text(text),
            )
            .disabled(if by < 0 { at == 0 } else { last })
            .on_click(cx.listener(move |this, _, _, cx| this.move_approver(at, by, cx)))
            .named(format!("{name} {at}"))
        };
        let up = self
            .in_order
            .then(|| arrow("earlier", "arrow_upward", "drive.approvals.moveUp", -1, cx));
        let down = self
            .in_order
            .then(|| arrow("later", "arrow_downward", "drive.approvals.moveDown", 1, cx));
        row()
            .relative()
            .gap(px(8.))
            .child(quiet(format!("{}", at + 1), cx).w(px(16.)))
            .child(match &approver.user_id {
                Some(id) => person(id, label.clone(), None, 20., cx).into_any_element(),
                None => symbol(match approver.kind.as_str() {
                    "external" => "mail",
                    "group" => "group",
                    _ => "person",
                })
                .size(px(18.))
                .into_any_element(),
            })
            .child(div().flex_1().min_w_0().truncate().child(label.clone()))
            .children(up)
            .children(down)
            .child(
                icon_button(
                    SharedString::from(format!("drop {at}")),
                    "close",
                    cx.text("drive.approvals.removeApprover"),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.approvers.remove(at);
                    cx.notify();
                }))
                .named(format!("drop approver {at}")),
            )
            .named(format!("approver {label}"))
    }

    /// Files that go with the request: looked for by their names among the person's own.
    fn draw_attached(&self, cx: &mut Context<Self>) -> Div {
        let asked = self.looked_for.read(cx).value().trim().to_lowercase();
        let drive = self.drive.read(cx);
        let found: Vec<File> = drive
            .files()
            .filter(|_| !asked.is_empty())
            .into_iter()
            .flat_map(|files| files.kept())
            .filter(|file| {
                !file.is_folder()
                    && file.id != self.file.id
                    && file.name.to_lowercase().contains(&asked)
                    && !self.attached.iter().any(|one| one.id == file.id)
            })
            .take(FOUND)
            .cloned()
            .collect();
        let paint = cx.paint();
        column()
            .gap(px(6.))
            .child(quiet(cx.text("drive.approvals.attachments"), cx))
            .children(self.attached.iter().map(|file| {
                let id = file.id.clone();
                let (icon, color) = file.icon();
                row()
                    .gap(px(8.))
                    .child(symbol(icon).size(px(18.)).text_color(color))
                    .child(div().flex_1().min_w_0().truncate().child(file.name.clone()))
                    .child(
                        icon_button(
                            SharedString::from(format!("detach {id}")),
                            "close",
                            cx.text("drive.labels.remove"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.attached.retain(|file| file.id != id);
                            cx.notify();
                        }))
                        .named(format!("detach {}", file.name)),
                    )
            }))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.looked_for).small().disabled(self.busy))
                    .named("attach"),
            )
            .children(found.into_iter().map(|file| {
                let (icon, color) = file.icon();
                let name = file.name.clone();
                row()
                    .id(SharedString::from(format!("attach {}", file.id)))
                    .relative()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|row| row.bg(paint.surface_container))
                    .child(symbol(icon).size(px(18.)).text_color(color))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.attached.push(file.clone());
                        this.looked_for
                            .update(cx, |field, cx| field.set_value("", window, cx));
                        cx.notify();
                    }))
                    .named(format!("attach {name}"))
            }))
    }
}

/// Whether something can be an address of mail. The workspace checks it for good.
fn is_address(text: &str) -> bool {
    let Some((name, place)) = text.split_once('@') else {
        return false;
    };
    !name.is_empty()
        && !text.contains(char::is_whitespace)
        && !place.contains('@')
        && place
            .rsplit_once('.')
            .is_some_and(|(place, end)| !place.is_empty() && !end.is_empty())
}

/// Why a request was refused, where the workspace says so with a word instead of a sentence.
fn refusal(error: &CallError, cx: &App) -> SharedString {
    let reason = match error {
        CallError::Refused(refused) => refused.detail["reason"].as_str(),
        _ => None,
    };
    cx.text(match reason {
        Some("no_manager") => "drive.approvals.noManager",
        Some("no_department_head") => "drive.approvals.noHead",
        Some("empty_group") => "drive.approvals.emptyGroup",
        Some("member_email") => "drive.approvals.memberEmail",
        Some("external_approvers_disabled") => "drive.approvals.externalDisabledHint",
        Some("approval_requests_disabled") => "drive.approvals.requestDisabled",
        _ => return cx.problem(error),
    })
}

impl Render for Approving {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let foot = |cx: &mut Context<Self>, back: AnyElement, on: AnyElement| {
            column()
                .gap(px(12.))
                .children(self.problem.clone().map(|text| problem(text, cx)))
                .child(row().gap(px(8.)).justify_end().child(back).child(on))
        };
        let view = cx.entity();
        if let Some(lacking) = &self.lacking {
            let back = Button::new("cancel")
                .outline()
                .label(cx.text("drive.approvals.cancel"))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.lacking = None;
                    cx.notify();
                }))
                .named("cancel");
            let on = Button::new("send")
                .primary()
                .label(lacking.action(cx))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)))
                .named("send");
            let body = lacking.draw(
                self.busy,
                move |change, cx| {
                    view.update(cx, |this, cx| {
                        if let Some(lacking) = &mut this.lacking {
                            change(lacking);
                        }
                        cx.notify();
                    });
                },
                cx,
            );
            return column().gap(px(16.)).child(body).child(foot(
                cx,
                back.into_any_element(),
                on.into_any_element(),
            ));
        }
        let orders = ["parallel", "sequential"]
            .map(|mode| Offer::new(mode, cx.text(&format!("drive.approvals.mode.{mode}"))))
            .to_vec();
        let ordered = view.clone();
        let order = select(
            "order",
            if self.in_order {
                "sequential"
            } else {
                "parallel"
            },
            orders,
            self.busy,
            move |mode, _, cx| {
                ordered.update(cx, |this, cx| {
                    this.in_order = mode == "sequential";
                    cx.notify();
                });
            },
        );
        let sorted = view.clone();
        let category = (!self.categories.is_empty()).then(|| {
            let mut offers = vec![Offer::new("", cx.text("drive.approvals.unclassified"))];
            offers.extend(
                self.categories
                    .iter()
                    .map(|one| Offer::new(&*one.id, one.name.clone())),
            );
            field(
                cx.text("drive.approvals.category"),
                row().child(select(
                    "category",
                    &self.category,
                    offers,
                    self.busy,
                    move |id, _, cx| {
                        sorted.update(cx, |this, cx| {
                            this.category = id;
                            cx.notify();
                        });
                    },
                )),
                cx,
            )
        });
        let locked = view;
        let back = Button::new("cancel")
            .outline()
            .label(cx.text("drive.approvals.cancel"))
            .disabled(self.busy)
            .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx)))
            .named("cancel");
        let on = Button::new("send")
            .primary()
            .label(cx.text("drive.approvals.sendRequest"))
            .disabled(self.busy || self.approvers.is_empty())
            .on_click(cx.listener(|this, _, window, cx| this.check(window, cx)))
            .named("send");
        column()
            .gap(px(16.))
            .child(quiet(self.file.name.clone(), cx))
            .child(self.draw_who(cx))
            .children(category)
            .child(
                row()
                    .items_start()
                    .gap(px(16.))
                    .child(field(
                        cx.text("drive.approvals.order"),
                        row().child(order),
                        cx,
                    ))
                    .child(
                        field(
                            cx.text("drive.approvals.dueDate"),
                            div().relative().named("due").child(
                                DatePicker::new(&self.due)
                                    .small()
                                    .cleanable(true)
                                    .disabled(self.busy),
                            ),
                            cx,
                        )
                        .flex_1(),
                    ),
            )
            .child(field(
                cx.text("drive.approvals.message"),
                div()
                    .relative()
                    .child(Textarea::new(&self.message))
                    .named("message"),
                cx,
            ))
            .child(self.draw_attached(cx))
            .child(tick(
                "lock-on-request",
                cx.text("drive.approvals.lockOnRequest"),
                self.lock,
                self.busy,
                move |on, _, cx| {
                    locked.update(cx, |this, cx| {
                        this.lock = on;
                        cx.notify();
                    });
                },
            ))
            .child(foot(cx, back.into_any_element(), on.into_any_element()))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_can_be_an_address() {
        for good in ["a@b.co", "first.last@mail.example.com"] {
            assert!(super::is_address(good), "{good}");
        }
        for bad in ["", "a", "a@b", "@b.co", "a b@c.co", "a@b@c.co", "a@.co"] {
            assert!(!super::is_address(bad), "{bad}");
        }
    }
}

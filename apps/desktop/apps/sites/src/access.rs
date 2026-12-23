//! Who sees and changes a site: its draft, which is a file and is shared as one, and the published site, which has
//! viewers and publishers of its own.

use crate::{detail::Detail, place};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_api::{
    contacts::{AddressbookResolve, AddressbookResolveInput},
    sites::{ProjectUpdate, ProjectUpdateInput, project_get::Project},
};
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Loaded, Named, Words, Workspace,
    parts::{column, failed, quiet, row, symbol, toast_problem, waiting_rows},
    pick::{People, Someone},
};
use serde_json::{Value, json};
use std::collections::HashMap;

/// The people and groups that are kept by id only.
#[derive(Clone, Default)]
pub struct Names(HashMap<String, Someone>);

impl Names {
    /// Reads them from the address book into where `of` says the view keeps them.
    pub fn read<V: 'static>(
        ids: Vec<String>,
        cx: &mut Context<V>,
        of: impl FnOnce(&mut V) -> &mut Names + 'static,
    ) {
        if ids.is_empty() {
            return;
        }
        let input = AddressbookResolveInput {
            ids: Some(ids),
            ..Default::default()
        };
        cx.call::<AddressbookResolve>(input, |view, answer, cx| {
            let entries = answer.map(|answer| answer.entries).unwrap_or_default();
            let names = of(view);
            for entry in entries {
                let one = Someone {
                    kind: entry.kind,
                    id: entry.id.clone(),
                    name: entry.name,
                    email: entry.email,
                    picture: entry.picture,
                    ..Default::default()
                };
                names.0.insert(entry.id, one);
            }
            cx.notify();
        });
    }
}

/// The icon and the name of a subject: a person, a group, or everyone in the organization.
pub fn name_of(
    kind: &str,
    id: Option<&str>,
    names: &Names,
    cx: &App,
) -> (&'static str, SharedString) {
    if kind == "members" {
        return ("domain", organization(cx));
    }
    let icon = if kind == "group" { "group" } else { "person" };
    let known = id.and_then(|id| names.0.get(id));
    (
        icon,
        known.map_or("\u{2026}".into(), |one| one.name.clone().into()),
    )
}
fn organization(cx: &App) -> SharedString {
    let organization = &Workspace::of(cx).me.workspace;
    match organization {
        Some(organization) => organization.name.clone().into(),
        None => cx.text("sites.organization"),
    }
}

/// What is shared: the draft or the published site.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Draft,
    Published,
}
impl Part {
    fn name(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
        }
    }
    /// The roles somebody can be given, the first of them to begin with.
    fn roles(self) -> &'static [&'static str] {
        match self {
            Self::Draft => &["editor", "manager"],
            Self::Published => &["viewer", "editor"],
        }
    }
    fn capability(self, act: &str) -> String {
        match self {
            Self::Draft => format!("drive.access.{act}"),
            Self::Published => format!("sites.access.{act}"),
        }
    }
    fn of(self, site: &str) -> Value {
        match self {
            Self::Draft => json!({ "id": site }),
            Self::Published => json!({ "site": site }),
        }
    }
}

/// Who has a role. Drive and Sites answer it alike.
#[derive(Clone, Default)]
struct List {
    owner: String,
    /// Kind, id and role of each, without what a folder above gives.
    grants: Vec<(String, Option<String>, String)>,
}
impl List {
    fn of(answer: &Value) -> Self {
        let grants = answer["grants"].as_array().into_iter().flatten();
        let text = |value: &Value| value.as_str().map(str::to_owned);
        Self {
            owner: text(&answer["owner"]).unwrap_or_default(),
            grants: grants
                .filter(|grant| grant["inherited"].is_null())
                .filter_map(|grant| {
                    let subject = &grant["subject"];
                    let kind = text(&subject["kind"])?;
                    Some((kind, text(&subject["id"]), text(&grant["role"])?))
                })
                .collect(),
        }
    }
    /// Whether the whole organization is in it.
    fn is_open(&self) -> bool {
        self.grants.iter().any(|(kind, ..)| kind == "members")
    }
}

/// Whether the whole organization sees the published site, or nothing where that is not for the caller to know.
pub(crate) fn is_open(api: &Api, site: &str) -> Option<bool> {
    let part = Part::Published;
    let access = api.call_value(&part.capability("get"), &part.of(site));
    access.ok().map(|access| List::of(&access).is_open())
}

struct Access {
    detail: Entity<Detail>,
    project: Project,
    lists: Loaded<(List, List)>,
    names: Names,
    editors: Entity<People>,
    viewers: Entity<People>,
    busy: bool,
}

pub fn open(detail: Entity<Detail>, project: Project, window: &mut Window, cx: &mut App) {
    let title = cx.text_with("sites.shareNamed", &[("name", (&project.name).into())]);
    let view = cx.new(|cx| Access::new(detail, project, window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog.w(px(560.)).title(title.clone()).child(view.clone())
    });
}

impl Access {
    fn new(
        detail: Entity<Detail>,
        project: Project,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let both = |field: People| field.finds(&["person", "group"], &["directory", "group"]);
        let (say_editors, say_viewers) = (cx.text("sites.addEditors"), cx.text("sites.addViewers"));
        let editors = cx.new(|cx| both(People::new(say_editors, window, cx)));
        let viewers = cx.new(|cx| both(People::new(say_viewers, window, cx)));
        cx.observe(&editors, |_, _, cx| cx.notify()).detach();
        cx.observe(&viewers, |_, _, cx| cx.notify()).detach();
        let mut this = Self {
            detail,
            project,
            lists: Loaded::Waiting,
            names: Names::default(),
            editors,
            viewers,
            busy: false,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let site = self.project.id.clone();
        cx.work(
            move |api| -> Answer<(List, List)> {
                let list = |part: Part| {
                    let answer = api.call_value(&part.capability("get"), &part.of(&site));
                    answer.map(|answer| List::of(&answer))
                };
                Ok((list(Part::Draft)?, list(Part::Published)?))
            },
            |this: &mut Self, answer, cx| {
                this.lists.take(answer);
                let ids: Vec<_> = this
                    .lists
                    .ready()
                    .into_iter()
                    .flat_map(|(draft, published)| [draft, published])
                    .flat_map(|list| {
                        let named = list.grants.iter().filter_map(|(_, id, _)| id.clone());
                        named.chain([list.owner.clone()])
                    })
                    .collect();
                Names::read(ids, cx, |this| &mut this.names);
            },
        );
    }

    /// Does one change or several in a row, and shows who has access then.
    fn act(
        &mut self,
        act: impl FnOnce(&Api) -> Answer<()> + Send + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        cx.notify();
        let handle = window.window_handle();
        cx.work(
            move |api| act(&api),
            move |this: &mut Self, answer, cx| {
                this.busy = false;
                this.read(cx);
                this.detail.update(cx, |detail, cx| detail.read(cx));
                if let Err(error) = answer {
                    cx.defer(move |cx| {
                        let _ =
                            handle.update(cx, |_, window, cx| toast_problem(&error, window, cx));
                    });
                }
            },
        );
    }

    fn grant(
        &mut self,
        part: Part,
        subjects: Vec<Value>,
        role: &'static str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let site = self.project.id.clone();
        let act = move |api: &Api| {
            for subject in subjects {
                let mut input = part.of(&site);
                input["subject"] = subject;
                input["role"] = role.into();
                api.call_value(&part.capability("grant"), &input)?;
            }
            Ok(())
        };
        self.act(act, window, cx);
    }

    fn revoke(&mut self, part: Part, subject: Value, window: &Window, cx: &mut Context<Self>) {
        let site = self.project.id.clone();
        let act = move |api: &Api| {
            let mut input = part.of(&site);
            input["subject"] = subject;
            api.call_value(&part.capability("revoke"), &input)
                .map(|_| ())
        };
        self.act(act, window, cx);
    }

    /// Who opens the published site without being named: nobody, the organization, or everyone on the web.
    fn open_to(&mut self, whom: &'static str, window: &Window, cx: &mut Context<Self>) {
        let site = self.project.id.clone();
        let was_public = self.project.public_access == Some(true);
        let was_open = self
            .lists
            .ready()
            .is_some_and(|(_, published)| published.is_open());
        self.project.public_access = Some(whom == "public");
        let act = move |api: &Api| {
            let public = |on: bool| {
                api.call::<ProjectUpdate>(&ProjectUpdateInput {
                    site: site.clone(),
                    public_access: Some(on),
                    ..Default::default()
                })
                .map(|_| ())
            };
            let members =
                json!({ "site": site, "subject": { "kind": "members" }, "role": "viewer" });
            if whom == "public" {
                return public(true);
            }
            if was_public {
                public(false)?;
            }
            if whom == "members" {
                api.call_value(&Part::Published.capability("grant"), &members)?;
            } else if was_open {
                let input = json!({ "site": site, "subject": { "kind": "members" } });
                api.call_value(&Part::Published.capability("revoke"), &input)?;
            }
            Ok(())
        };
        self.act(act, window, cx);
    }

    fn let_editors_publish(&mut self, window: &Window, cx: &mut Context<Self>) {
        let on = !self.project.editors_publish;
        self.project.editors_publish = on;
        let input = ProjectUpdateInput {
            site: self.project.id.clone(),
            editors_publish: Some(on),
            ..Default::default()
        };
        let act = move |api: &Api| api.call::<ProjectUpdate>(&input).map(|_| ());
        self.act(act, window, cx);
    }

    fn may_change(&self, part: Part) -> bool {
        let access = &self.project.access;
        !self.busy
            && match part {
                Part::Draft => access.can_manage,
                Part::Published => access.can_share,
            }
    }

    fn draw_part(&self, part: Part, list: &List, cx: &mut Context<Self>) -> Div {
        let field = match part {
            Part::Draft => &self.editors,
            Part::Published => &self.viewers,
        };
        let may = self.may_change(part);
        let chosen = !field.read(cx).chosen().is_empty();
        let add = field.clone();
        let adding = may.then(|| {
            row()
                .items_start()
                .gap(px(8.))
                .child(place(format!("add-{}", part.name()), field.clone()).flex_1())
                .child(
                    Button::new(SharedString::from(format!("send-{}", part.name())))
                        .primary()
                        .label(cx.text("sites.send"))
                        .disabled(!chosen)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let subjects = add.read(cx).chosen().iter().map(|one| {
                                let kind = if one.kind == "group" { "group" } else { "user" };
                                json!({ "kind": kind, "id": one.id })
                            });
                            let subjects = subjects.collect();
                            add.update(cx, |field, cx| field.clear(window, cx));
                            this.grant(part, subjects, part.roles()[0], window, cx);
                        }))
                        .named(format!("send {}", part.name())),
                )
        });
        let owner = row()
            .gap(px(8.))
            .child(symbol("person").size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(name_of("user", Some(&list.owner), &self.names, cx).1),
            )
            .child(quiet(cx.text("sites.role.owner"), cx));
        let people: Vec<_> = list
            .grants
            .iter()
            .filter(|(kind, ..)| kind != "members")
            .map(|(kind, id, role)| {
                let (icon, name) = name_of(kind, id.as_deref(), &self.names, cx);
                let subject = json!({ "kind": kind, "id": id });
                row()
                    .gap(px(8.))
                    .child(symbol(icon).size(px(18.)))
                    .child(div().flex_1().truncate().child(name.clone()))
                    .child(self.draw_role(part, subject, role, &name, cx))
            })
            .collect();
        column()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text(&format!("sites.part.{}", part.name()))),
            )
            .child(self.draw_general(part, list, cx))
            .children(adding)
            .child(owner)
            .children(people)
    }

    fn draw_role(
        &self,
        part: Part,
        subject: Value,
        role: &str,
        name: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = cx.text(&format!("sites.role.{role}"));
        if !self.may_change(part) || !self.project.access.can_manage {
            return quiet(label, cx).into_any_element();
        }
        let (this, role) = (cx.entity(), role.to_owned());
        let id = format!("role {} {name}", part.name());
        let button = Button::new(SharedString::from(id.clone()))
            .ghost()
            .small()
            .label(label)
            .icon(symbol("keyboard_arrow_down").size(px(16.)))
            .dropdown_menu(move |mut menu, _, cx| {
                for choice in part.roles() {
                    let (this, subject) = (this.clone(), subject.clone());
                    let item = PopupMenuItem::new(cx.text(&format!("sites.role.{choice}")));
                    let item = item.checked(role == *choice);
                    menu = menu.item(item.on_click(move |_, window, cx| {
                        this.update(cx, |this, cx| {
                            this.grant(part, vec![subject.clone()], choice, window, cx);
                        });
                    }));
                }
                let (this, subject) = (this.clone(), subject.clone());
                menu.separator()
                    .item(PopupMenuItem::new(cx.text("sites.removeAccess")).on_click(
                        move |_, window, cx| {
                            this.update(cx, |this, cx| {
                                this.revoke(part, subject.clone(), window, cx);
                            });
                        },
                    ))
            });
        place(id, button).into_any_element()
    }

    /// Who has access without being named.
    fn draw_general(&self, part: Part, list: &List, cx: &mut Context<Self>) -> Div {
        let public = part == Part::Published && self.project.public_access == Some(true);
        let at = if public {
            "public"
        } else if list.is_open() {
            "members"
        } else {
            "restricted"
        };
        let choices: &[&str] = match part {
            Part::Draft => &["restricted", "members"],
            Part::Published if self.project.access.can_manage => {
                &["restricted", "members", "public"]
            }
            Part::Published => &["restricted", "members"],
        };
        let icon = match at {
            "public" => "public",
            "members" => "domain",
            _ => "lock",
        };
        let say = move |whom: &str, cx: &App| match whom {
            "members" => organization(cx),
            _ => cx.text(&format!("sites.general.{whom}")),
        };
        let name = format!("general {}", part.name());
        let this = cx.entity();
        let button = Button::new(SharedString::from(name.clone()))
            .outline()
            .small()
            .label(say(at, cx))
            .icon(symbol("keyboard_arrow_down").size(px(16.)))
            .disabled(!self.may_change(part))
            .dropdown_menu(move |mut menu, _, cx| {
                for &whom in choices {
                    let this = this.clone();
                    let item = PopupMenuItem::new(say(whom, cx)).checked(whom == at);
                    menu = menu.item(item.on_click(move |_, window, cx| {
                        this.update(cx, |this, cx| {
                            let members = json!({ "kind": "members" });
                            match (part, whom) {
                                (Part::Published, _) => this.open_to(whom, window, cx),
                                (_, "members") => {
                                    this.grant(part, vec![members], "editor", window, cx);
                                }
                                _ => this.revoke(part, members, window, cx),
                            }
                        });
                    }));
                }
                menu
            });
        row()
            .gap(px(8.))
            .child(symbol(icon).size(px(18.)))
            .child(place(name, button))
            .child(
                quiet(cx.text(&format!("sites.lead.{}.{at}", part.name())), cx)
                    .flex_1()
                    .min_w_0()
                    .whitespace_normal(),
            )
    }
}

impl Render for Access {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = column().gap(px(20.)).named("access-dialog");
        let (draft, published) = match &self.lists {
            Loaded::Waiting => return body.child(waiting_rows(6)),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.lists = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                return body.child(failed(error, retry, cx));
            }
            Loaded::Ready(lists) => lists.clone(),
        };
        let editors = Checkbox::new("editors-publish")
            .label(cx.text("sites.editorsPublish"))
            .checked(self.project.editors_publish)
            .disabled(self.busy || !self.project.access.can_manage)
            .on_click(cx.listener(|this, _, window, cx| this.let_editors_publish(window, cx)));
        body.child(
            column()
                .id("lists")
                .max_h(px(440.))
                .gap(px(20.))
                .overflow_y_scroll()
                .child(self.draw_part(Part::Published, &published, cx))
                .child(self.draw_part(Part::Draft, &draft, cx))
                .child(place("editors-publish", editors)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_leaves_out_what_a_folder_gives() {
        let answer = json!({ "owner": "u1", "grants": [
            { "subject": { "kind": "user", "id": "u2" }, "role": "editor" },
            { "subject": { "kind": "group", "id": "g1" }, "role": "viewer", "inherited": "f1" },
            { "subject": { "kind": "members" }, "role": "viewer" },
        ] });
        let list = List::of(&answer);
        assert_eq!(list.owner, "u1");
        assert_eq!(list.grants.len(), 2);
        assert!(list.is_open());
        assert!(!List::of(&json!({ "owner": "u1", "grants": [] })).is_open());
    }
}

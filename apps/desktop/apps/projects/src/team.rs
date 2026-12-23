//! Who takes part in the project and as what, and the groups and chats that go with it.

mod joining;

use crate::{
    bits::{head, line, plain_chip, small},
    goal::{self, Goal, Record, me, name_of, role_text},
    groups, link,
    sources::{GROUP, Kind},
};
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use joining::{begin, join};
use ows_api::{
    Value,
    projects::{
        self as api,
        project_get::{Binding, Participant, Project},
    },
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words,
    parts::{Ask, card, column, confirm, field, quiet, row, symbol},
    people::person,
    pick::{Chosen, People, Someone, choice_button},
};
use serde_json::json;
use std::sync::Arc;

const ROLES: [&str; 3] = ["contributor", "decider", "observer"];
const EVERY: [&str; 4] = ["each", "digest", "abridged", "none"];

/// A group as the list of groups has it.
#[derive(Clone, Debug, Default)]
struct Group {
    id: String,
    name: String,
    email: Option<String>,
    members: i64,
}
fn group(value: &Value) -> Option<Group> {
    Some(Group {
        id: value["id"].as_str()?.to_owned(),
        name: value["name"].as_str()?.to_owned(),
        email: value["email"].as_str().map(str::to_owned),
        members: value["memberCount"].as_i64().unwrap_or_default(),
    })
}

pub struct Team {
    goal: Entity<Goal>,
    groups: Loaded<Vec<Group>>,
    /// The linked groups the list was last read for: a new one is not in it yet.
    known: Vec<String>,
    _heard: [Subscription; 2],
}
impl Team {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = [
            cx.observe(&goal, |this, goal, cx| {
                let linked = goal.read(cx).ready().map(|goal| {
                    let groups = goal.bindings.iter();
                    let groups = groups.filter(|one| one.resource.r#type == GROUP);
                    groups.map(|one| one.resource.id.clone()).collect()
                });
                if let Some(linked) = linked.filter(|linked| *linked != this.known) {
                    this.known = linked;
                    this.read(cx);
                }
                cx.notify();
            }),
            cx.follow(&["organization.group."], |this, cx| this.read(cx)),
        ];
        let mut team = Self {
            goal,
            groups: Loaded::Waiting,
            known: vec![],
            _heard: heard,
        };
        team.read(cx);
        team
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.work(
            |api| groups::browse(&api),
            |this, answer, _| {
                this.groups
                    .take(answer.map(|all| all.iter().filter_map(group).collect()));
            },
        );
    }

    fn draw_person(
        &self,
        goal: &Arc<Project>,
        one: &Participant,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = name_of(one);
        let mut under = column();
        if let Some(email) = one.email.as_ref().filter(|email| **email != name) {
            under = under.child(small(email.clone(), false, cx));
        }
        if let Some(duty) = one.responsibility.as_ref().filter(|duty| !duty.is_empty()) {
            under = under.child(quiet(duty.clone(), cx));
        }
        let manages = goal.manages() && goal.active();
        let mine = me(cx);
        let edit = manages.then(|| {
            let (goal, one) = (self.goal.clone(), one.clone());
            Button::new(SharedString::from(format!("edit {}", one.user_id)))
                .ghost()
                .small()
                .label(cx.text("projects.team.edit"))
                .on_click(move |_, window, cx| member(&goal, Some(one.clone()), window, cx))
                .named(format!("edit {name}"))
        });
        let hands = (manages && goal.owner_id == mine && one.user_id != mine).then(|| {
            let (goal, one) = (self.goal.clone(), one.clone());
            Button::new(SharedString::from(format!("transfer {}", one.user_id)))
                .ghost()
                .small()
                .label(cx.text("projects.team.transfer"))
                .on_click(move |_, window, cx| transfer(&goal, &one, window, cx))
                .named(format!("transfer {name}"))
        });
        line(
            format!("person {name}"),
            person(&one.user_id, name.clone(), None, 32., cx),
            name,
            Some(under.into_any_element()),
            Some(
                row()
                    .gap(px(6.))
                    .child(plain_chip(role_text(&one.role, cx), cx))
                    .children(edit)
                    .children(hands)
                    .into_any_element(),
            ),
            None,
            cx,
        )
    }
    fn draw_group(&self, binding: &Binding, manages: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = binding.resource.id.clone();
        let chat = binding.resource.r#type != GROUP;
        let (name, words, email) = if chat {
            let rows = self.goal.read(cx).all();
            let row = rows.iter().find(|row| row.binding.id == binding.id);
            let name = row.and_then(|row| row.item.as_ref().map(|item| item.title.clone()));
            (name, None, None)
        } else {
            let all = self.groups.ready();
            let group = all
                .and_then(|all| all.iter().find(|group| group.id == id))
                .cloned();
            let words = group.as_ref().map(|group| {
                cx.text_with("projects.team.members", &[("count", group.members.into())])
            });
            let email = group.as_ref().and_then(|group| group.email.clone());
            (group.map(|group| group.name), words, email)
        };
        let to = name.is_some().then(|| {
            if chat {
                Route::of(["chat", "c", id.as_str()])
            } else {
                Route::of(["groups", id.as_str()])
            }
        });
        let title = name.unwrap_or_else(|| cx.text("projects.team.restricted").to_string());
        let mut under = words.map(|words| words.to_string()).unwrap_or_default();
        if let Some(email) = email {
            under = format!("{under} \u{b7} {email}");
        }
        let unlink = manages.then(|| {
            let (goal, binding) = (self.goal.clone(), binding.clone());
            Button::new(SharedString::from(format!("unlink {}", binding.id)))
                .ghost()
                .small()
                .label(cx.text("projects.unlink"))
                .disabled(self.goal.read(cx).busy)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    goal.update(cx, |goal, cx| goal.unlink(&binding, window, cx));
                })
                .named(format!("unlink {title}"))
                .into_any_element()
        });
        line(
            format!("group {title}"),
            symbol(if chat { "forum" } else { "group" }).size(px(20.)),
            title,
            (!under.is_empty()).then(|| small(under, false, cx).into_any_element()),
            unlink,
            to,
            cx,
        )
    }
}
impl Render for Team {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let manages = goal.manages() && goal.active();
        let button = |id: &'static str, icon: &str, label: &str, cx: &App| {
            Button::new(id)
                .outline()
                .small()
                .icon(symbol(icon).size(px(16.)))
                .label(cx.text(label))
        };
        let add = manages.then(|| {
            let shown = self.goal.clone();
            button("add-person", "person_add", "projects.team.add", cx)
                .on_click(move |_, window, cx| member(&shown, None, window, cx))
                .named("add-person")
        });
        let people = goal
            .participants
            .iter()
            .map(|one| self.draw_person(&goal, one, cx))
            .collect::<Vec<_>>();
        let people = card(cx)
            .p(px(16.))
            .gap(px(6.))
            .child(head(cx.text("projects.team.title"), row().children(add)))
            .children(people);
        let links = goal.bindings.iter().filter(|binding| {
            binding.resource.r#type == GROUP || Kind::of(binding) == Some(Kind::Conversation)
        });
        let links = links
            .map(|one| self.draw_group(one, manages, cx))
            .collect::<Vec<_>>();
        let known = self.groups.ready().is_some();
        if !known && links.is_empty() {
            return column().child(people);
        }
        let acts = manages.then(|| {
            let (goal, chat, group) = (self.goal.clone(), self.goal.clone(), self.goal.clone());
            let all = self.groups.ready().cloned().unwrap_or_default();
            row()
                .gap(px(6.))
                .child(
                    button("link-chat", "forum", "projects.panel.add.conversation", cx)
                        .on_click(move |_, window, cx| {
                            link::open(&chat, Kind::Conversation, window, cx)
                        })
                        .named("link-chat"),
                )
                .child(
                    button("link-group", "link", "projects.team.link", cx)
                        .disabled(!known)
                        .on_click(move |_, window, cx| join(&goal, &all, window, cx))
                        .named("link-group"),
                )
                .child(
                    button("make-group", "group_add", "projects.team.create", cx)
                        .disabled(!known)
                        .on_click(move |_, window, cx| begin(&group, window, cx))
                        .named("make-group"),
                )
        });
        let groups = card(cx)
            .p(px(16.))
            .gap(px(6.))
            .child(head(cx.text("projects.team.groups"), row().children(acts)))
            .child(quiet(cx.text("projects.team.independent"), cx))
            .children(links);
        column().gap(px(16.)).child(people).child(groups)
    }
}

/// Adds someone, or changes what they do here. The server takes the whole list, so it is read again right before.
struct Member {
    goal: Entity<Goal>,
    of: Option<Participant>,
    people: Entity<People>,
    role: String,
    duty: Entity<TextareaState>,
    busy: bool,
    _heard: Subscription,
}
fn member(goal: &Entity<Goal>, of: Option<Participant>, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let title = if of.is_some() {
        "projects.team.edit"
    } else {
        "projects.team.add"
    };
    let member = cx.new(|cx| {
        let hint = cx.text("projects.team.find");
        let known = record.participants.iter().map(|one| one.user_id.clone());
        let known = known.collect::<Vec<_>>();
        let people = cx.new(|cx| People::new(hint, window, cx).one().patient().without(known));
        let duty = of.as_ref().and_then(|one| one.responsibility.clone());
        let duty = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .default_value(duty.unwrap_or_default())
        });
        Member {
            goal: goal.clone(),
            role: of
                .as_ref()
                .map_or("contributor".into(), |one| one.role.clone()),
            of,
            _heard: cx.subscribe(&people, |_: &mut Member, _, _: &Chosen, cx| cx.notify()),
            people,
            duty,
            busy: false,
        }
    });
    let shown = member.clone();
    Ask::new(cx.text(title), cx.text("projects.save"))
        .width(520.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                member.update(cx, |member, cx| member.save(false, window, cx));
                false
            },
            window,
            cx,
        );
}
impl Member {
    fn save(&mut self, gone: bool, window: &mut Window, cx: &mut Context<Self>) {
        let someone = self.people.read(cx).chosen().first().cloned();
        let who = self
            .of
            .as_ref()
            .map(|one| one.user_id.clone())
            .or(someone.map(|one: Someone| one.id));
        let Some(who) = who.filter(|_| !self.busy) else {
            return;
        };
        self.busy = true;
        cx.notify();
        let id = self.goal.read(cx).id.clone();
        let one = json!({
            "userId": who, "role": self.role,
            "responsibility": self.duty.read(cx).value().trim().chars().take(500).collect::<String>(),
        });
        let work = move |api: ows_client::Api| {
            let now = crate::sources::record(&api, &id)?;
            let mut all = now
                .participants
                .iter()
                .filter(|known| known.user_id != who)
                .map(|known| {
                    let mut one = json!({ "userId": known.user_id, "role": known.role });
                    if let Some(duty) = &known.responsibility {
                        one["responsibility"] = duty.clone().into();
                    }
                    one
                })
                .collect::<Vec<_>>();
            if !gone {
                all.push(one);
            }
            api.call::<goal::People>(&json!({ "projectId": id, "participants": all }))
                .map(|_| ())
        };
        cx.work_in(window, work, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(()) => window.close_dialog(cx),
                Err(error) => ows_ui::parts::toast_problem(&error, window, cx),
            }
            this.goal.update(cx, |goal, cx| goal.read(cx));
            cx.notify();
        });
    }
}
impl Render for Member {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owns = self.of.as_ref().is_some_and(|one| one.role == "owner");
        let who = match &self.of {
            Some(one) => row()
                .gap(px(10.))
                .child(person(&one.user_id, name_of(one), None, 32., cx))
                .child(div().font_weight(FontWeight::MEDIUM).child(name_of(one)))
                .into_any_element(),
            None => div()
                .relative()
                .child(self.people.clone())
                .named("find-person")
                .into_any_element(),
        };
        let this = cx.entity().downgrade();
        let role = (!owns).then(|| {
            let choices = ROLES
                .map(|role| (role.to_owned(), role_text(role, cx)))
                .to_vec();
            let choose = choice_button("person-role", &self.role, choices, move |role, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.role = role;
                    cx.notify();
                });
            });
            field(cx.text("projects.team.role"), row().child(choose), cx)
        });
        let remove = (self.of.is_some() && !owns).then(|| {
            row().child(
                Button::new("remove-person")
                    .ghost()
                    .small()
                    .icon(symbol("person_remove").size(px(16.)))
                    .label(cx.text("projects.team.remove"))
                    .text_color(cx.paint().error)
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, window, cx| this.save(true, window, cx)))
                    .named("remove-person"),
            )
        });
        let duty = div()
            .relative()
            .child(Textarea::new(&self.duty).disabled(self.busy))
            .named("person-duty");
        column()
            .gap(px(14.))
            .child(who)
            .children(role)
            .child(quiet(cx.text("projects.team.visibility"), cx))
            .child(field(cx.text("projects.team.note"), duty, cx))
            .children(remove)
    }
}

fn transfer(goal: &Entity<Goal>, to: &Participant, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let words = cx.text_with(
        "projects.team.confirmTransfer",
        &[
            ("name", name_of(to).into()),
            ("title", record.title.clone().into()),
        ],
    );
    let input = api::ProjectTransferInput {
        project_id: record.id.clone(),
        new_owner_id: to.user_id.clone(),
        expected_version: record.version,
    };
    let goal = goal.clone();
    confirm(
        cx.text("projects.team.transfer"),
        words,
        cx.text("projects.team.transfer"),
        true,
        move |window, cx| {
            goal.update(cx, |goal, cx| {
                goal.change::<api::ProjectTransfer>(input.clone(), window, cx, |_, _, _, _| {});
            });
        },
        window,
        cx,
    );
}

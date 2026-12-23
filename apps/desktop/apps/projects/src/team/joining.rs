//! Whole groups of the organization in a project, and one made from its people.

use super::{EVERY, Group};
use crate::{
    form::{say, written},
    goal::Goal,
    groups::{self, Options},
    sources::GROUP,
};
use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use gpui_component::{Disableable, WindowExt, checkbox::Checkbox, input::InputState};
use ows_ui::{
    Calls, Words, Workspace,
    parts::{Ask, column, field, pointed, quiet, row, toast},
    pick::choice_button,
};

/// Links a group that is there already.
struct Join {
    all: Vec<(String, SharedString)>,
    chosen: String,
}
pub(super) fn join(goal: &Entity<Goal>, groups: &[Group], window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let linked = |id: &str| {
        record
            .bindings
            .iter()
            .any(|one| one.resource.r#type == GROUP && one.resource.id == id)
    };
    let mut all = groups
        .iter()
        .filter(|group| !linked(&group.id))
        .map(|group| {
            let email = group.email.as_ref().map(|email| format!(" \u{b7} {email}"));
            let label = format!("{}{}", group.name, email.unwrap_or_default());
            (group.id.clone(), SharedString::from(label))
        })
        .collect::<Vec<_>>();
    let none = if all.is_empty() {
        "projects.team.noGroups"
    } else {
        "projects.team.choose"
    };
    all.insert(0, (String::new(), cx.text(none)));
    let join = cx.new(|_| Join {
        all,
        chosen: String::new(),
    });
    let (goal, shown) = (goal.clone(), join.clone());
    Ask::new(cx.text("projects.team.link"), cx.text("projects.team.link"))
        .width(480.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                let id = join.read(cx).chosen.clone();
                if !id.is_empty() {
                    goal.update(cx, |goal, cx| {
                        goal.link(GROUP, "chat_space", &id, window, cx, |_, window, cx| {
                            window.close_dialog(cx);
                        });
                    });
                }
                false
            },
            window,
            cx,
        );
}
impl Render for Join {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        let choose = choice_button(
            "group-chosen",
            &self.chosen,
            self.all.clone(),
            move |id, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.chosen = id;
                    cx.notify();
                });
            },
        );
        column()
            .gap(px(12.))
            .child(row().child(choose))
            .child(quiet(cx.text("projects.team.independent"), cx))
    }
}

/// Makes a group of everyone who takes part, with a chat and an address if they are wanted.
struct Begin {
    goal: Entity<Goal>,
    name: Entity<InputState>,
    address: Entity<InputState>,
    count: usize,
    chat: bool,
    mail: bool,
    every: &'static str,
    notify: bool,
    busy: bool,
}
pub(super) fn begin(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let Some(record) = goal.read(cx).ready() else {
        return;
    };
    let has_chat = Workspace::of(cx).has("chat");
    let begin = cx.new(|cx| {
        let name = record.title.chars().take(160).collect::<String>();
        let hint = cx.text("projects.team.auto");
        Begin {
            goal: goal.clone(),
            name: cx.new(|cx| InputState::new(window, cx).default_value(name)),
            address: cx.new(|cx| InputState::new(window, cx).placeholder(hint)),
            count: record.participants.len(),
            chat: has_chat,
            mail: false,
            every: "each",
            notify: false,
            busy: false,
        }
    });
    let shown = begin.clone();
    Ask::new(
        cx.text("projects.team.create"),
        cx.text("projects.team.create"),
    )
    .width(540.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            begin.update(cx, |begin, cx| begin.make(window, cx));
            false
        },
        window,
        cx,
    );
}
impl Begin {
    fn make(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        let Some(record) = self
            .goal
            .read(cx)
            .ready()
            .filter(|_| !self.busy && !name.is_empty())
        else {
            return;
        };
        let options = Options {
            welcome: cx
                .text_with("projects.team.welcome", &[("name", name.clone().into())])
                .to_string(),
            name: name.clone(),
            chat: self.chat,
            mail: self.mail,
            address: self.address.read(cx).value().trim().to_owned(),
            every: self.every,
            notify: self.notify,
        };
        self.busy = true;
        cx.notify();
        cx.work_in(
            window,
            move |api| groups::create(&api, &record, &options),
            move |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(()) => {
                        window.close_dialog(cx);
                        toast(name.clone(), window, cx);
                    }
                    Err(missed) => {
                        // The group is there when a later step failed, so there is nothing to try again here.
                        if matches!(missed, groups::Failure::After(_)) {
                            window.close_dialog(cx);
                        }
                        say(&missed, &name, window, cx);
                    }
                }
                this.goal.update(cx, |goal, cx| goal.read(cx));
                cx.notify();
            },
        );
    }
}
impl Render for Begin {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tick = |id: &'static str,
                    on: bool,
                    label: &str,
                    set: fn(&mut Self, bool),
                    cx: &mut Context<Self>| {
            let tick = Checkbox::new(id)
                .label(cx.text(label))
                .checked(on)
                .disabled(self.busy)
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    set(this, *on);
                    cx.notify();
                }));
            pointed(tick, id)
        };
        let chat = Workspace::of(cx).has("chat").then(|| {
            tick(
                "group-chat",
                self.chat,
                "projects.team.chat",
                |this, on| this.chat = on,
                cx,
            )
        });
        let mail = tick(
            "group-mail",
            self.mail,
            "projects.team.mail",
            |this, on| this.mail = on,
            cx,
        );
        let this = cx.entity().downgrade();
        let more = self.mail.then(|| {
            let choices = EVERY.map(|every| (every, cx.text(&format!("projects.team.{every}"))));
            let choose = choice_button(
                "group-every",
                &self.every,
                choices.to_vec(),
                move |every, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.every = every;
                        cx.notify();
                    });
                },
            );
            let welcome = self.notify.then(|| {
                let name = self.name.read(cx).value();
                quiet(
                    cx.text_with("projects.team.welcome", &[("name", name.into())]),
                    cx,
                )
            });
            column()
                .gap(px(12.))
                .pl(px(24.))
                .child(field(
                    cx.text("projects.team.address"),
                    written(&self.address, "group-address", self.busy, cx),
                    cx,
                ))
                .child(field(
                    cx.text("projects.team.subscription"),
                    row().child(choose),
                    cx,
                ))
                .child(tick(
                    "group-notify",
                    self.notify,
                    "projects.team.notify",
                    |this, on| this.notify = on,
                    cx,
                ))
                .children(welcome)
        });
        let initial = cx.text_with("projects.team.initial", &[("count", self.count.into())]);
        column()
            .gap(px(14.))
            .child(field(
                cx.text("projects.team.name"),
                written(&self.name, "group-name", self.busy, cx),
                cx,
            ))
            .child(quiet(initial, cx))
            .children(chat)
            .child(mail)
            .children(more)
    }
}

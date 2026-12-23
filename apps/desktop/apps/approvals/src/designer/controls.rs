//! The controls a design is written with, each at its place in the design.

use super::{Designer, Kind};
use crate::{
    edit::{self, ids, text},
    starters,
};
use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Sizable,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{icon_button, pointed, row},
    pick::{Chosen, People, Someone, choice_button},
};

impl Designer {
    /// What a place says in the person's language, where its words are those of a starter.
    fn shown(&self, path: &str, kind: Kind, cx: &Context<Self>) -> String {
        let raw = kind.write(self.design.pointer(path));
        let part = match path {
            "/name" | "/description" => path[1..].to_owned(),
            _ if path.ends_with("/label") => {
                let owner = path.trim_end_matches("/label");
                let id = text(&self.design, &format!("{owner}/id"));
                match path.contains("/chainSpec") {
                    true => format!("node.{id}"),
                    false if path.contains("/options/") => return raw,
                    false => format!("field.{id}"),
                }
            }
            _ => return raw,
        };
        starters::say(&self.slug, &part, &raw, cx)
    }
    /// The field that writes to a place of the design.
    pub fn line(
        &mut self,
        path: &str,
        kind: Kind,
        hint: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = match self.lines.get(path) {
            Some((state, _)) => state.clone(),
            None => {
                let shown = self.shown(path, kind, cx);
                let state = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint.into())
                        .default_value(shown)
                });
                let to = path.to_owned();
                let heard = cx.subscribe(
                    &state,
                    move |this: &mut Self, state, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            let value = kind.read(&state.read(cx).value());
                            this.type_in(&to, value, cx);
                        }
                    },
                );
                self.lines.insert(path.to_owned(), (state.clone(), heard));
                state
            }
        };
        div()
            .relative()
            .child(Input::new(&state).small())
            .named(format!("at {path}"))
    }
    /// The field that writes people to a place of the design.
    pub fn people(
        &mut self,
        path: &str,
        hint: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let people = match self.people.get(path) {
            Some((people, _, _)) => people.clone(),
            None => {
                let ids = ids(&self.design, path);
                self.about
                    .update(cx, |about, cx| about.learn(ids.clone(), cx));
                let about = self.about.read(cx);
                let nameless = ids.iter().any(|id| about.person(id).is_none());
                let chosen = ids.iter().map(|id| {
                    let name = about
                        .person(id)
                        .cloned()
                        .unwrap_or_else(|| "\u{2026}".into());
                    Someone::person(id.clone(), name)
                });
                let chosen: Vec<_> = chosen.collect();
                let people = cx.new(|cx| People::new(hint, window, cx).patient().having(chosen));
                let to = path.to_owned();
                let heard =
                    cx.subscribe(&people, move |this: &mut Self, people, _: &Chosen, cx| {
                        let ids = people.read(cx).ids();
                        this.type_in(&to, Some(ids.into()), cx);
                    });
                self.people
                    .insert(path.to_owned(), (people.clone(), nameless, heard));
                people
            }
        };
        div().relative().child(people).named(format!("at {path}"))
    }
    /// A button with choices, and what a choice does.
    pub fn choice(
        &self,
        name: impl Into<SharedString>,
        value: &str,
        choices: Vec<(String, SharedString)>,
        act: impl Fn(&mut Self, String, &mut Context<Self>) + Clone + 'static,
        cx: &Context<Self>,
    ) -> Div {
        let this = cx.entity();
        row().child(choice_button(
            name,
            &value.to_owned(),
            choices,
            move |chosen, _, cx| this.update(cx, |this, cx| act(this, chosen, cx)),
        ))
    }
    /// The same for a place of the design that holds one of a few words.
    pub fn word(&self, path: &str, value: &str, words: &[(&str, &str)], cx: &Context<Self>) -> Div {
        let choices = words
            .iter()
            .map(|(word, id)| (word.to_string(), cx.text(id)))
            .collect();
        let to = path.to_owned();
        self.choice(
            format!("at {path}"),
            value,
            choices,
            move |this, chosen, cx| this.put(&to, chosen, cx),
            cx,
        )
    }
    pub fn tick(
        &self,
        path: &str,
        label: impl Into<SharedString>,
        on: bool,
        cx: &Context<Self>,
    ) -> Div {
        let (to, id) = (path.to_owned(), SharedString::from(path.to_owned()));
        let tick = Checkbox::new(id)
            .label(label.into())
            .checked(on)
            .on_click(cx.listener(move |this, on: &bool, _, cx| this.put(&to, *on, cx)));
        pointed(tick, format!("at {path}"))
    }
}

impl Designer {
    /// Several departments, roles or groups at a place, each with a way to take it off, and a button for more.
    pub fn several(
        &self,
        path: &str,
        all: &[(String, SharedString)],
        add: SharedString,
        cx: &Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let ids = ids(&self.design, path);
        let chips = ids.iter().enumerate().map(|(at, id)| {
            let name = all
                .iter()
                .find(|(known, _)| known == id)
                .map_or_else(|| SharedString::from(id.clone()), |(_, name)| name.clone());
            let to = path.to_owned();
            row()
                .gap(px(4.))
                .pl(px(10.))
                .rounded_full()
                .bg(paint.surface_container_high)
                .child(name.clone())
                .child(
                    icon_button(
                        SharedString::from(format!("off {path} {at}")),
                        "close",
                        cx.text("approvals.action.remove"),
                    )
                    .xsmall()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change(cx, |design| drop(edit::list_mut(design, &to).remove(at)))
                    })),
                )
        });
        let chips: Vec<_> = chips.collect();
        let rest = all.iter().filter(|(id, _)| !ids.contains(id)).cloned();
        let choices = std::iter::once((String::new(), add)).chain(rest).collect();
        let to = path.to_owned();
        let more = self.choice(
            format!("at {path}"),
            "",
            choices,
            move |this, chosen, cx| {
                if !chosen.is_empty() {
                    this.change(cx, |design| edit::list_mut(design, &to).push(chosen.into()));
                }
            },
            cx,
        );
        row().flex_wrap().gap(px(6.)).children(chips).child(more)
    }
    pub fn departments(&self, cx: &Context<Self>) -> Vec<(String, SharedString)> {
        let all = self.about.read(cx).departments.iter();
        all.map(|one| (one.id.clone(), one.path().to_owned().into()))
            .collect()
    }
}

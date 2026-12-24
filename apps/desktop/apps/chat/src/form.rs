//! A dialog that asks for several things at once: words, people, choices and switches. It stays open until the
//! workspace took what was entered, so that a refusal costs nobody their input.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, px,
};
use gpui_component::{
    Disableable, WindowExt, calendar,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerState},
    input::{Input, InputState, Textarea, TextareaState},
};
use jiff::civil::Date;
use ows_api::Capability;
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Named, Paints, Words,
    parts::{Ask, column, field, quiet},
    pick::{People, Someone, choice_button},
};
use serde_json::json;
use std::collections::HashSet;

enum Kind {
    Line(Entity<InputState>),
    Lines(Entity<TextareaState>),
    Day(Entity<DatePickerState>),
    Switch {
        on: bool,
        lead: Option<SharedString>,
        /// Why it cannot be changed.
        why: Option<SharedString>,
    },
    People(Entity<People>),
    Choice(String, Vec<(String, SharedString)>),
    /// Several of a few: each with its id, its name, whether it stays, and whether it is chosen.
    Checks(Vec<Check>),
    Note,
}
struct Check {
    id: String,
    name: SharedString,
    fixed: bool,
    on: bool,
}
type Shown = Box<dyn Fn(&Form, &App) -> bool>;
struct Piece {
    name: &'static str,
    label: SharedString,
    kind: Kind,
    shown: Option<Shown>,
}

pub struct Form {
    pieces: Vec<Piece>,
    problem: Option<SharedString>,
    busy: bool,
    _typing: Vec<Subscription>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            pieces: vec![],
            problem: None,
            busy: false,
            _typing: vec![],
        }
    }
    fn with(mut self, name: &'static str, label: SharedString, kind: Kind) -> Self {
        self.pieces.push(Piece {
            name,
            label,
            kind,
            shown: None,
        });
        self
    }
    pub fn line(
        self,
        name: &'static str,
        label: SharedString,
        value: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let value = value.to_owned();
        let state = cx.new(|cx| InputState::new(window, cx).default_value(value));
        self.with(name, label, Kind::Line(state))
    }
    pub fn lines(
        self,
        name: &'static str,
        label: SharedString,
        value: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let value = value.to_owned();
        let state = cx.new(|cx| {
            let state = TextareaState::new(window, cx);
            state.auto_grow(2, 8).default_value(value)
        });
        self.with(name, label, Kind::Lines(state))
    }
    pub fn day(
        self,
        name: &'static str,
        label: SharedString,
        value: Option<Date>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let state = cx.new(|cx| DatePickerState::new(window, cx));
        state.update(cx, |state, cx| {
            state.set_date(calendar::Date::Single(value), window, cx);
        });
        self.with(name, label, Kind::Day(state))
    }
    pub fn switch(
        self,
        name: &'static str,
        label: SharedString,
        on: bool,
        lead: Option<SharedString>,
        why: Option<SharedString>,
    ) -> Self {
        self.with(name, label, Kind::Switch { on, lead, why })
    }
    pub fn people(self, name: &'static str, label: SharedString, people: Entity<People>) -> Self {
        self.with(name, label, Kind::People(people))
    }
    pub fn choice(
        self,
        name: &'static str,
        label: SharedString,
        value: &str,
        choices: Vec<(String, SharedString)>,
    ) -> Self {
        self.with(name, label, Kind::Choice(value.to_owned(), choices))
    }
    /// Everyone is chosen to begin with, and the ones that are fixed stay so.
    pub fn checks(
        self,
        name: &'static str,
        label: SharedString,
        all: Vec<(String, SharedString, bool)>,
    ) -> Self {
        let all = all.into_iter().map(|(id, name, fixed)| Check {
            id,
            name,
            fixed,
            on: true,
        });
        self.with(name, label, Kind::Checks(all.collect()))
    }
    /// What stands in the last field until something is written.
    pub fn hint(self, words: SharedString, window: &mut Window, cx: &mut App) -> Self {
        match self.pieces.last().map(|piece| &piece.kind) {
            Some(Kind::Line(state)) => {
                state.update(cx, |state, cx| state.set_placeholder(words, window, cx));
            }
            Some(Kind::Lines(state)) => {
                state.update(cx, |state, cx| state.set_placeholder(words, window, cx));
            }
            _ => {}
        }
        self
    }
    pub fn note(self, words: SharedString) -> Self {
        self.with("note", words, Kind::Note)
    }
    /// The last piece is there only while this holds.
    pub fn only_if(mut self, shown: impl Fn(&Self, &App) -> bool + 'static) -> Self {
        if let Some(piece) = self.pieces.last_mut() {
            piece.shown = Some(Box::new(shown));
        }
        self
    }

    fn piece(&self, name: &str) -> &Kind {
        let piece = self.pieces.iter().find(|piece| piece.name == name);
        &piece.expect("the form has what it is asked for").kind
    }
    pub fn text(&self, name: &str, cx: &App) -> String {
        match self.piece(name) {
            Kind::Line(state) => state.read(cx).value().trim().to_owned(),
            Kind::Lines(state) => state.read(cx).value().trim().to_owned(),
            Kind::Choice(value, _) => value.clone(),
            _ => String::new(),
        }
    }
    pub fn number(&self, name: &str, cx: &App) -> Option<i64> {
        self.text(name, cx).parse().ok()
    }
    /// The day that was chosen, as `2026-12-24`.
    pub fn date(&self, name: &str, cx: &App) -> Option<String> {
        match self.piece(name) {
            Kind::Day(state) => match state.read(cx).date() {
                calendar::Date::Single(day) => day.map(|day| day.to_string()),
                calendar::Date::Range(..) => None,
            },
            _ => None,
        }
    }
    pub fn is(&self, name: &str) -> bool {
        matches!(self.piece(name), Kind::Switch { on: true, .. })
    }
    pub fn chosen(&self, name: &str, cx: &App) -> Vec<Someone> {
        match self.piece(name) {
            Kind::People(people) => people.read(cx).chosen().to_vec(),
            _ => vec![],
        }
    }
    pub fn checked(&self, name: &str) -> Vec<String> {
        match self.piece(name) {
            Kind::Checks(all) => {
                let on = all.iter().filter(|one| one.on);
                on.map(|one| one.id.clone()).collect()
            }
            _ => vec![],
        }
    }
    pub fn refuse(&mut self, why: SharedString, cx: &mut Context<Self>) {
        self.problem = Some(why);
        cx.notify();
    }

    /// Sends what was entered. The dialog closes once the workspace took it, and says why where it did not.
    pub fn send<C: Capability>(
        &mut self,
        input: C::Input,
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(C::Output, &mut Window, &mut App) + 'static,
    ) {
        self.run(window, cx, move |api| api.call::<C>(&input), then);
    }

    /// Does something with what was entered that takes several steps, off the screen's thread. The dialog closes once it
    /// is done, and says why where it is not.
    pub fn run<T: Send + 'static>(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(Api) -> Answer<T> + Send + 'static,
        then: impl FnOnce(T, &mut Window, &mut App) + 'static,
    ) {
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        self.problem = None;
        cx.work_in(window, work, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    window.close_dialog(cx);
                    then(answer, window, cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }

    /// Puts the members of each chosen group in its place, and goes on with everyone's ids.
    pub fn expand(
        &mut self,
        chosen: Vec<Someone>,
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Vec<String>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if chosen.iter().all(|one| one.kind != "group") {
            let ids = chosen.into_iter().map(|one| one.id).collect();
            cx.defer_in(window, move |this, window, cx| then(this, ids, window, cx));
            return;
        }
        cx.work_in(
            window,
            move |api| members(&api, &chosen),
            move |this, ids, window, cx| match ids {
                Ok(ids) => then(this, ids, window, cx),
                Err(error) => this.refuse(cx.problem(&error), cx),
            },
        );
    }

    /// Opens the dialog. `submit` reads the form and sends it.
    pub fn open(
        self,
        title: SharedString,
        action: SharedString,
        submit: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let lines = self.pieces.iter().filter_map(|piece| match &piece.kind {
            Kind::Line(state) => Some(state.clone()),
            _ => None,
        });
        let lines: Vec<_> = lines.collect();
        let first = lines.first().cloned();
        let form = cx.new(|_| self);
        form.update(cx, |form, cx| {
            // What is typed may bring another piece into sight.
            let redraw = |line| cx.observe(line, |_: &mut Self, _, cx| cx.notify());
            form._typing = lines.iter().map(redraw).collect();
        });
        let shown = form.clone();
        Ask::new(title, action).open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                form.update(cx, |form, cx| submit(form, window, cx));
                false
            },
            window,
            cx,
        );
        if let Some(first) = first {
            first.update(cx, |first, cx| first.focus(window, cx));
        }
    }

    fn draw(&self, piece: &Piece, cx: &mut Context<Self>) -> AnyElement {
        let name = piece.name;
        let label = piece.label.clone();
        match &piece.kind {
            Kind::Line(state) => {
                let line = div().relative().child(Input::new(state)).named(name);
                field(label, line, cx).into_any_element()
            }
            Kind::Lines(state) => {
                let lines = Textarea::new(state).min_h(px(56.));
                let lines = div().relative().child(lines).named(name);
                field(label, lines, cx).into_any_element()
            }
            Kind::Day(state) => {
                let day = DatePicker::new(state).cleanable(true);
                let day = div().relative().w(px(220.)).child(day).named(name);
                field(label, day, cx).into_any_element()
            }
            Kind::People(people) => {
                let people = div().relative().child(people.clone()).named(name);
                field(label, people, cx).into_any_element()
            }
            Kind::Choice(value, choices) => {
                let view = cx.entity();
                let button = choice_button(name, value, choices.clone(), move |value, _, cx| {
                    view.update(cx, |this, cx| {
                        let mut pieces = this.pieces.iter_mut();
                        let piece = pieces.find(|piece| piece.name == name);
                        if let Some(Kind::Choice(kept, _)) = piece.map(|piece| &mut piece.kind) {
                            *kept = value;
                        }
                        cx.notify();
                    });
                });
                field(label, div().flex().child(button), cx).into_any_element()
            }
            Kind::Switch { on, lead, why } => {
                let lead = why.clone().or_else(|| lead.clone());
                let check = Checkbox::new(name)
                    .label(label)
                    .checked(*on)
                    .disabled(why.is_some())
                    .on_click(cx.listener(move |this, now: &bool, _, cx| {
                        let mut pieces = this.pieces.iter_mut();
                        let piece = pieces.find(|piece| piece.name == name);
                        if let Some(Kind::Switch { on, .. }) = piece.map(|piece| &mut piece.kind) {
                            *on = *now;
                        }
                        cx.notify();
                    }));
                column()
                    .child(div().relative().child(check).named(name))
                    .children(lead.map(|lead| quiet(lead, cx).pl(px(24.))))
                    .into_any_element()
            }
            Kind::Checks(all) => {
                let all = all.iter().enumerate().map(|(at, one)| {
                    let check = Checkbox::new((name, at))
                        .label(one.name.clone())
                        .checked(one.on)
                        .disabled(one.fixed)
                        .on_click(cx.listener(move |this, now: &bool, _, cx| {
                            let mut pieces = this.pieces.iter_mut();
                            let piece = pieces.find(|piece| piece.name == name);
                            if let Some(Kind::Checks(all)) = piece.map(|piece| &mut piece.kind) {
                                all[at].on = *now;
                            }
                            cx.notify();
                        }));
                    let place = div().relative().child(check);
                    place.named(format!("check {}", one.name))
                });
                let all: Vec<_> = all.collect();
                field(label, column().gap(px(6.)).children(all), cx).into_any_element()
            }
            Kind::Note => {
                let words = quiet(label, cx).relative();
                words.named(name).into_any_element()
            }
        }
    }
}

/// The people chosen, with the members of each group that is among them, everyone once.
fn members(api: &Api, chosen: &[Someone]) -> Answer<Vec<String>> {
    let mut ids: Vec<String> = vec![];
    for one in chosen {
        if one.kind != "group" {
            ids.push(one.id.clone());
            continue;
        }
        let input = json!({ "id": one.id });
        let found = api.call_value("organization.group.members.expanded", &input)?;
        let members = found["members"].as_array().into_iter().flatten();
        ids.extend(members.filter_map(|one| Some(one["userId"].as_str()?.to_owned())));
    }
    let mut seen = HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    Ok(ids)
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let shown = |piece: &&Piece| piece.shown.as_ref().is_none_or(|shown| shown(self, cx));
        let pieces: Vec<_> = self.pieces.iter().filter(shown).collect();
        let pieces: Vec<_> = pieces
            .into_iter()
            .map(|piece| self.draw(piece, cx))
            .collect();
        let problem = self.problem.clone().map(|problem| {
            let words = div().relative().text_color(paint.error).child(problem);
            words.font_weight(FontWeight::MEDIUM).named("form-problem")
        });
        column()
            .gap(px(14.))
            .children(pieces)
            .children(problem)
            .children(self.busy.then(|| quiet(cx.text("chat.saving"), cx)))
    }
}

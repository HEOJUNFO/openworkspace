//! A form: fields by their names, what was filled in, and the dialog that sends it. The dialog stays open until the
//! workspace took what was sent, and says why where it did not.

use crate::{
    look::Paints,
    parts::{Ask, Named, column, quiet, row, symbol},
    pick::{People, Someone, choice_button},
    work,
    workspace::{Calls, Words, Workspace},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, Role,
    SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    button::Button,
    calendar::Date as Chosen,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerState},
    input::{Input, InputState, Textarea, TextareaState},
    radio::Radio,
    scroll::ScrollableElement,
    spinner::Spinner,
    switch::Switch,
};
use ows_client::{Api, api::Answer};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

/// From how many choices on a list of ticks can be searched.
const MANY: usize = 12;

/// Something that can be chosen: its value, its name, and a word on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub value: String,
    pub name: SharedString,
    pub lead: Option<SharedString>,
}
impl<V: Into<String>, N: Into<SharedString>> From<(V, N)> for Choice {
    fn from((value, name): (V, N)) -> Self {
        Self {
            value: value.into(),
            name: name.into(),
            lead: None,
        }
    }
}
impl Choice {
    pub fn with(mut self, lead: impl Into<SharedString>) -> Self {
        self.lead = Some(lead.into()).filter(|lead: &SharedString| !lead.is_empty());
        self
    }
}
/// Choices whose names are the texts `<prefix><value>`: the prefix ends with its dot.
pub fn choices<const N: usize>(prefix: &str, values: [&str; N], cx: &App) -> Vec<Choice> {
    values
        .map(|value| Choice::from((value, cx.text(&format!("{prefix}{value}")))))
        .into()
}

enum Kind {
    Line(Entity<InputState>, bool),
    Lines(Entity<TextareaState>),
    One(String, Vec<Choice>),
    /// The same with every choice in sight, for those that need a word.
    Open(String, Vec<Choice>),
    Yes(bool),
    Ticks(Ticks),
    People(Entity<People>),
    Day(Entity<DatePickerState>),
    File(Option<PathBuf>),
    /// Words between the fields: a heading, or a paragraph.
    Heading,
    Note,
    /// A button that asks the workspace about what is filled in so far, and what it said.
    Check(Check, Option<SharedString>),
}
/// Things to tick, with a search where they are many.
struct Ticks {
    chosen: BTreeSet<String>,
    choices: Vec<Choice>,
    search: Entity<InputState>,
    /// Only one of them can be chosen.
    one: bool,
}
type Check = Rc<dyn Fn(Given, usize, &mut Context<Form>)>;
struct Field {
    name: &'static str,
    label: SharedString,
    help: Option<SharedString>,
    needed: bool,
    lacking: bool,
    kind: Kind,
    /// Shown only while another field holds one of these.
    when: Option<(&'static str, &'static [&'static str])>,
}

/// What was filled in, by the names of the fields. A field that is not shown is not there.
#[derive(Clone, Debug, Default)]
pub struct Given(BTreeMap<&'static str, Filled>);
#[derive(Clone, Debug)]
enum Filled {
    Words(String),
    Many(Vec<String>),
    People(Vec<Someone>),
    File(PathBuf),
}
impl Given {
    pub fn text(&self, name: &str) -> String {
        match self.0.get(name) {
            Some(Filled::Words(words)) => words.clone(),
            _ => String::new(),
        }
    }
    /// None where nothing was filled in.
    pub fn some(&self, name: &str) -> Option<String> {
        Some(self.text(name)).filter(|text| !text.is_empty())
    }
    pub fn whole(&self, name: &str) -> Option<i64> {
        self.text(name).parse().ok()
    }
    pub fn number(&self, name: &str) -> Option<f64> {
        self.text(name).parse().ok()
    }
    pub fn yes(&self, name: &str) -> bool {
        self.text(name) == "true"
    }
    pub fn many(&self, name: &str) -> Vec<String> {
        match self.0.get(name) {
            Some(Filled::Many(many)) => many.clone(),
            Some(Filled::People(people)) => people.iter().map(|one| one.id.clone()).collect(),
            _ => vec![],
        }
    }
    /// Words set apart by commas, semicolons or lines, as addresses and domains are written.
    pub fn apart(&self, name: &str) -> Vec<String> {
        self.text(name)
            .split([',', ';', '\n', '\u{ff0c}', '\u{ff1b}'])
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    }
    pub fn people(&self, name: &str) -> Vec<Someone> {
        match self.0.get(name) {
            Some(Filled::People(people)) => people.clone(),
            _ => vec![],
        }
    }
    /// The one person a field for one person holds.
    pub fn person(&self, name: &str) -> Option<String> {
        self.many(name).into_iter().next()
    }
    pub fn file(&self, name: &str) -> Option<PathBuf> {
        match self.0.get(name) {
            Some(Filled::File(path)) => Some(path.clone()),
            _ => None,
        }
    }
}

pub struct Form {
    fields: Vec<Field>,
    problem: Option<SharedString>,
    busy: bool,
}

/// A form while it is made: each call adds a field, and `needed`, `help` and `when` speak of the last one.
pub struct Making<'a, 'b> {
    form: Form,
    window: &'a mut Window,
    cx: &'a mut Context<'b, Form>,
}
impl Making<'_, '_> {
    fn add(&mut self, name: &'static str, label: &str, kind: Kind) -> &mut Self {
        let label = if label.is_empty() {
            SharedString::default()
        } else {
            self.cx.text(label)
        };
        self.form.fields.push(Field {
            name,
            label,
            help: None,
            needed: false,
            lacking: false,
            kind,
            when: None,
        });
        self
    }
    fn last(&mut self) -> &mut Field {
        self.form.fields.last_mut().expect("a field was added")
    }
    fn state(&mut self, value: &str, hidden: bool) -> Entity<InputState> {
        let window = &mut *self.window;
        self.cx.new(|cx| {
            InputState::new(window, cx)
                .masked(hidden)
                .default_value(value.to_owned())
        })
    }

    pub fn line(&mut self, name: &'static str, label: &str, value: &str) -> &mut Self {
        let state = self.state(value, false);
        self.add(name, label, Kind::Line(state, false))
    }
    pub fn secret(&mut self, name: &'static str, label: &str) -> &mut Self {
        let state = self.state("", true);
        self.add(name, label, Kind::Line(state, true))
    }
    pub fn number(
        &mut self,
        name: &'static str,
        label: &str,
        value: Option<impl ToString>,
    ) -> &mut Self {
        let value = value.map(|value| value.to_string()).unwrap_or_default();
        self.line(name, label, &value)
    }
    pub fn lines(&mut self, name: &'static str, label: &str, value: &str) -> &mut Self {
        let window = &mut *self.window;
        let state = self.cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 10)
                .default_value(value.to_owned())
        });
        self.add(name, label, Kind::Lines(state))
    }
    pub fn one(
        &mut self,
        name: &'static str,
        label: &str,
        value: &str,
        choices: Vec<Choice>,
    ) -> &mut Self {
        self.add(name, label, Kind::One(value.to_owned(), choices))
    }
    /// One of a few, with all of them in sight.
    pub fn open(
        &mut self,
        name: &'static str,
        label: &str,
        value: &str,
        choices: Vec<Choice>,
    ) -> &mut Self {
        self.add(name, label, Kind::Open(value.to_owned(), choices))
    }
    pub fn yes(&mut self, name: &'static str, label: &str, value: bool) -> &mut Self {
        self.add(name, label, Kind::Yes(value))
    }
    pub fn ticks(
        &mut self,
        name: &'static str,
        label: &str,
        chosen: impl IntoIterator<Item = String>,
        choices: Vec<Choice>,
    ) -> &mut Self {
        let placeholder = self.cx.text("ui.search");
        let window = &mut *self.window;
        let search = self
            .cx
            .new(|cx| InputState::new(window, cx).placeholder(placeholder));
        self.cx.observe(&search, |_, _, cx| cx.notify()).detach();
        self.add(
            name,
            label,
            Kind::Ticks(Ticks {
                chosen: chosen.into_iter().collect(),
                choices,
                search,
                one: false,
            }),
        )
    }
    /// One of many, that is searched for. The one that is set stands first where a person would have to look for it.
    pub fn pick(
        &mut self,
        name: &'static str,
        label: &str,
        value: &str,
        mut choices: Vec<Choice>,
    ) -> &mut Self {
        if choices.len() > MANY {
            choices.sort_by_key(|choice| choice.value != value);
        }
        // An empty value is a choice too where the list has it, such as the whole organization among its departments.
        let known = choices.iter().any(|choice| choice.value == value);
        let chosen = (known || !value.is_empty()).then(|| value.to_owned());
        self.ticks(name, label, chosen, choices);
        if let Kind::Ticks(ticks) = &mut self.last().kind {
            ticks.one = true;
        }
        self
    }
    /// A button that asks the workspace about what is filled in so far, such as whether a connection works. `say`
    /// puts the answer in words, that stand under the button.
    pub fn check<T: Send + 'static>(
        &mut self,
        name: &'static str,
        label: &str,
        work: impl Fn(&Api, &Given) -> Answer<T> + Send + Sync + 'static,
        say: impl Fn(T, &App) -> SharedString + 'static,
    ) -> &mut Self {
        let (work, say) = (Arc::new(work), Rc::new(say));
        let check: Check = Rc::new(move |given, at, cx| {
            let (work, say) = (work.clone(), say.clone());
            cx.work(
                move |api| work(&api, &given),
                move |form: &mut Form, answer, cx| {
                    let said = match answer {
                        Ok(answer) => say(answer, cx),
                        Err(error) => cx.problem(&error),
                    };
                    form.busy = false;
                    if let Kind::Check(_, shown) = &mut form.fields[at].kind {
                        *shown = Some(said);
                    }
                },
            );
        });
        self.add(name, label, Kind::Check(check, None))
    }
    /// A field for people. `make` says whom it finds and how many it takes.
    pub fn people(
        &mut self,
        name: &'static str,
        label: &str,
        make: impl FnOnce(People) -> People,
    ) -> &mut Self {
        let placeholder = self.cx.text("ui.findPeople");
        let window = &mut *self.window;
        let people = self
            .cx
            .new(|cx| make(People::new(placeholder, window, cx).patient()));
        self.add(name, label, Kind::People(people))
    }
    /// A day, as `2027-01-31`.
    pub fn day(&mut self, name: &'static str, label: &str, value: Option<&str>) -> &mut Self {
        let window = &mut *self.window;
        let day = value.and_then(|value| value.parse::<jiff::civil::Date>().ok());
        let state = self.cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx);
            if let Some(day) = day {
                state.set_date(day, window, cx);
            }
            state
        });
        self.add(name, label, Kind::Day(state))
    }
    pub fn file(&mut self, name: &'static str, label: &str) -> &mut Self {
        self.add(name, label, Kind::File(None))
    }
    pub fn heading(&mut self, label: &str) -> &mut Self {
        self.add("", label, Kind::Heading)
    }
    pub fn note(&mut self, label: &str) -> &mut Self {
        self.add("", label, Kind::Note)
    }
    /// A note whose words are at hand already.
    pub fn note_of(&mut self, words: impl Into<SharedString>) -> &mut Self {
        self.add("", "", Kind::Note);
        self.last().label = words.into();
        self
    }

    /// The name of the last field, where it is no text of the client: what an organization calls it.
    pub fn called(&mut self, label: impl Into<SharedString>) -> &mut Self {
        self.last().label = label.into();
        self
    }
    pub fn needed(&mut self) -> &mut Self {
        self.last().needed = true;
        self
    }
    pub fn help(&mut self, text: &str) -> &mut Self {
        let help = self.cx.text(text);
        self.last().help = Some(help);
        self
    }
    /// Words that stand in the field while it is empty.
    pub fn hint(&mut self, hint: impl Into<SharedString>) -> &mut Self {
        let hint = hint.into();
        let state = match &self.last().kind {
            Kind::Line(state, _) => Ok(state.clone()),
            Kind::Lines(state) => Err(state.clone()),
            _ => return self,
        };
        let window = &mut *self.window;
        match state {
            Ok(line) => line.update(self.cx, |line, cx| line.set_placeholder(hint, window, cx)),
            Err(lines) => lines.update(self.cx, |lines, cx| {
                lines.set_placeholder(hint, window, cx);
            }),
        }
        self
    }
    /// Shows the field only while another one holds one of `values`. A switch holds `true` or `false`.
    pub fn when(&mut self, field: &'static str, values: &'static [&'static str]) -> &mut Self {
        self.last().when = Some((field, values));
        self
    }
    /// The person's words and the workspace, for what a form is made from.
    pub fn app(&self) -> &App {
        self.cx
    }
}

impl Form {
    pub fn new(
        window: &mut Window,
        cx: &mut App,
        make: impl FnOnce(&mut Making<'_, '_>),
    ) -> Entity<Self> {
        cx.new(|cx| {
            let mut making = Making {
                form: Self {
                    fields: vec![],
                    problem: None,
                    busy: false,
                },
                window,
                cx,
            };
            make(&mut making);
            making.form
        })
    }

    /// What a field holds, as `when` compares it.
    fn holds(&self, name: &str, cx: &App) -> String {
        let field = self.fields.iter().find(|field| field.name == name);
        match field.map(|field| &field.kind) {
            Some(Kind::Line(state, _)) => state.read(cx).value().trim().to_owned(),
            Some(Kind::Lines(state)) => state.read(cx).value().trim().to_owned(),
            Some(Kind::One(value, _) | Kind::Open(value, _)) => value.clone(),
            Some(Kind::Yes(value)) => value.to_string(),
            Some(Kind::Ticks(ticks)) if ticks.one => {
                ticks.chosen.first().cloned().unwrap_or_default()
            }
            Some(Kind::Day(state)) => match state.read(cx).date() {
                Chosen::Single(Some(day)) => day.to_string(),
                _ => String::new(),
            },
            _ => String::new(),
        }
    }
    fn shown(&self, field: &Field, cx: &App) -> bool {
        field.when.is_none_or(|(name, values)| {
            values.contains(&self.holds(name, cx).as_str())
                && self
                    .fields
                    .iter()
                    .find(|other| other.name == name)
                    .is_none_or(|other| self.shown(other, cx))
        })
    }

    /// What was filled in, or none where something is lacking: then the field says so.
    pub fn given(&mut self, cx: &mut Context<Self>) -> Option<Given> {
        let mut given = Given::default();
        let mut lacking = vec![];
        for field in &self.fields {
            let holds = !matches!(field.kind, Kind::Heading | Kind::Note | Kind::Check(..));
            if !holds || !self.shown(field, cx) {
                continue;
            }
            let filled = match &field.kind {
                Kind::Ticks(ticks) if !ticks.one => {
                    Filled::Many(ticks.chosen.iter().cloned().collect())
                }
                Kind::People(people) => Filled::People(people.read(cx).chosen().to_vec()),
                Kind::File(Some(path)) => Filled::File(path.clone()),
                // A secret is taken as it was typed: a space may belong to it.
                Kind::Line(state, true) => Filled::Words(state.read(cx).value().to_string()),
                _ => Filled::Words(self.holds(field.name, cx)),
            };
            let empty = match &filled {
                Filled::Words(words) => words.is_empty(),
                Filled::Many(many) => many.is_empty(),
                Filled::People(people) => people.is_empty(),
                Filled::File(_) => false,
            };
            if field.needed && empty {
                lacking.push(field.name);
            }
            given.0.insert(field.name, filled);
        }
        for field in &mut self.fields {
            field.lacking = !field.name.is_empty() && lacking.contains(&field.name);
        }
        cx.notify();
        lacking.is_empty().then_some(given)
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }
    pub fn begin(&mut self, cx: &mut Context<Self>) {
        (self.busy, self.problem) = (true, None);
        cx.notify();
    }
    /// Says why the workspace did not take it.
    pub fn refuse(&mut self, problem: Option<SharedString>, cx: &mut Context<Self>) {
        (self.busy, self.problem) = (false, problem);
        cx.notify();
    }

    fn draw_field(&self, at: usize, cx: &mut Context<Self>) -> Div {
        let field = &self.fields[at];
        let (name, label) = (field.name, field.label.clone());
        let control = match &field.kind {
            Kind::Heading => {
                return div().pt(px(6.)).font_weight(FontWeight::BOLD).child(label);
            }
            Kind::Note => {
                return div().text_color(cx.paint().on_surface_variant).child(label);
            }
            Kind::Check(check, said) => {
                let check = check.clone();
                return column()
                    .gap(px(6.))
                    .child(
                        row().child(
                            Button::new(name)
                                .label(label)
                                .loading(self.busy)
                                .on_click(cx.listener(move |form, _, _, cx| {
                                    if form.busy {
                                        return;
                                    }
                                    if let Some(given) = form.given(cx) {
                                        form.busy = true;
                                        check(given, at, cx);
                                    }
                                }))
                                .named(name),
                        ),
                    )
                    .children(
                        said.clone()
                            .map(|said| div().relative().child(said).named(format!("{name} said"))),
                    );
            }
            Kind::Yes(on) => {
                let switch = Switch::new(name)
                    .checked(*on)
                    .accessibility_label(label.clone())
                    .on_click(cx.listener(move |form, on: &bool, _, cx| {
                        form.fields[at].kind = Kind::Yes(*on);
                        cx.notify();
                    }));
                return row()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(label)
                            .children(field.help.clone().map(|help| quiet(help, cx))),
                    )
                    .child(div().relative().child(switch).named(name));
            }
            Kind::Line(state, hidden) => {
                let input = Input::new(state).aria_label(label.clone());
                let input = if *hidden { input.mask_toggle() } else { input };
                div().relative().child(input).named(name).into_any_element()
            }
            Kind::Lines(state) => div()
                .relative()
                .child(Textarea::new(state).aria_label(label.clone()))
                .named(name)
                .into_any_element(),
            Kind::One(value, choices) => {
                let form = cx.entity();
                let named = choices.iter();
                let named = named.map(|choice| (choice.value.clone(), choice.name.clone()));
                row()
                    .child(choice_button(
                        name,
                        value,
                        named.collect(),
                        move |chosen, _, cx| {
                            form.update(cx, |form, cx| {
                                if let Kind::One(value, _) = &mut form.fields[at].kind {
                                    *value = chosen;
                                }
                                cx.notify();
                            });
                        },
                    ))
                    .into_any_element()
            }
            Kind::Open(value, choices) => self.draw_open(at, value, choices, cx),
            Kind::Ticks(ticks) => self.draw_ticks(at, ticks, cx),
            Kind::People(people) => div()
                .relative()
                .child(people.clone())
                .named(name)
                .into_any_element(),
            Kind::Day(state) => div()
                .relative()
                .child(DatePicker::new(state).cleanable(true))
                .named(name)
                .into_any_element(),
            Kind::File(path) => {
                let chosen = path.as_ref().and_then(|path| path.file_name());
                let chosen = chosen.map(|name| name.to_string_lossy().into_owned());
                row()
                    .gap(px(10.))
                    .child(
                        Button::new(name)
                            .icon(symbol("upload"))
                            .label(cx.text("ui.chooseFile"))
                            .on_click(cx.listener(move |_, _, window, cx| {
                                crate::files::choose(
                                    false,
                                    window,
                                    cx,
                                    move |form, paths, _, cx| {
                                        form.fields[at].kind = Kind::File(paths.into_iter().next());
                                        cx.notify();
                                    },
                                );
                            }))
                            .named(name),
                    )
                    .children(chosen.map(|name| div().min_w_0().truncate().child(name)))
                    .into_any_element()
            }
        };
        let ink = cx.paint().error;
        column()
            .gap(px(5.))
            .child(
                row()
                    .gap(px(3.))
                    .child(quiet(label, cx))
                    .children(field.needed.then(|| quiet("*", cx))),
            )
            .child(control)
            .children(field.help.clone().map(|help| quiet(help, cx)))
            .children(field.lacking.then(|| {
                div()
                    .relative()
                    .text_size(px(12.))
                    .text_color(ink)
                    .child(cx.text("ui.needed"))
                    .named(format!("lacking {name}"))
            }))
    }

    fn draw_open(
        &self,
        at: usize,
        value: &str,
        choices: &[Choice],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let name = self.fields[at].name;
        column()
            .gap(px(6.))
            .children(choices.iter().enumerate().map(|(nth, choice)| {
                let chosen = choice.value == value;
                let taken = choice.value.clone();
                row()
                    .id((name, nth))
                    .role(Role::RadioButton)
                    .aria_label(choice.name.clone())
                    .relative()
                    .items_start()
                    .gap(px(10.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .border_1()
                    .cursor_pointer()
                    .border_color(if chosen {
                        paint.primary
                    } else {
                        paint.outline_variant
                    })
                    .child(
                        symbol(if chosen {
                            "check_circle"
                        } else {
                            "radio_button_unchecked"
                        })
                        .size(px(18.))
                        .text_color(if chosen {
                            paint.primary
                        } else {
                            paint.on_surface_variant
                        }),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(choice.name.clone())
                            .children(choice.lead.clone().map(|lead| quiet(lead, cx))),
                    )
                    .on_click(cx.listener(move |form, _, _, cx| {
                        if let Kind::Open(value, _) = &mut form.fields[at].kind {
                            *value = taken.clone();
                        }
                        cx.notify();
                    }))
                    .named(format!("{name} {}", choice.value))
            }))
            .into_any_element()
    }

    fn draw_ticks(&self, at: usize, ticks: &Ticks, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let name = self.fields[at].name;
        let words = ticks.search.read(cx).value().trim().to_lowercase();
        let fits = |choice: &&Choice| {
            words.is_empty()
                || choice.name.to_lowercase().contains(&words)
                || choice.value.to_lowercase().contains(&words)
        };
        let rows: Vec<_> = ticks
            .choices
            .iter()
            .filter(fits)
            .map(|choice| {
                let value = choice.value.clone();
                let id = SharedString::from(format!("{name} {value}"));
                let chosen = ticks.chosen.contains(&value);
                let change = cx.listener(move |form: &mut Self, on: &bool, _, cx| {
                    if let Kind::Ticks(ticks) = &mut form.fields[at].kind {
                        if ticks.one {
                            ticks.chosen = BTreeSet::from([value.clone()]);
                        } else if *on {
                            ticks.chosen.insert(value.clone());
                        } else {
                            ticks.chosen.remove(&value);
                        }
                    }
                    cx.notify();
                });
                // All of the row takes the press, also its second line. A round mark says that choosing one gives up
                // the other.
                let lead = choice.lead.clone().map(|lead| quiet(lead, cx));
                let mark = if ticks.one {
                    let mark = Radio::new(id.clone()).checked(chosen).w_full();
                    let mark = mark.label(choice.name.clone()).on_change(change);
                    mark.children(lead).into_any_element()
                } else {
                    let mark = Checkbox::new(id.clone()).checked(chosen).w_full();
                    let mark = mark.label(choice.name.clone()).on_change(change);
                    mark.children(lead).into_any_element()
                };
                column()
                    .relative()
                    .flex_none()
                    .py(px(5.))
                    .child(mark)
                    .named(id)
            })
            .collect();
        let none = rows.is_empty();
        column()
            .gap(px(6.))
            .children((ticks.choices.len() > MANY).then(|| {
                row()
                    .gap(px(10.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&ticks.search).prefix(symbol("search").size(px(16.))))
                            .named(format!("search {name}")),
                    )
                    .children((!ticks.one).then(|| {
                        let count = ticks.chosen.len();
                        quiet(cx.text_with("ui.chosen", &[("count", count.into())]), cx).flex_none()
                    }))
            }))
            .child(
                div()
                    .border_1()
                    .border_color(paint.outline_variant)
                    .rounded(px(8.))
                    .px(px(10.))
                    .py(px(4.))
                    .child(
                        column()
                            .id(name)
                            .role(Role::Group)
                            .max_h(px(220.))
                            .overflow_y_scroll()
                            .children(rows)
                            .children(none.then(|| quiet(cx.text("ui.nothingFound"), cx))),
                    ),
            )
            .into_any_element()
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown: Vec<_> = (0..self.fields.len())
            .filter(|at| self.shown(&self.fields[*at], cx))
            .collect();
        let fields: Vec<_> = shown
            .into_iter()
            .map(|at| self.draw_field(at, cx))
            .collect();
        let paint = cx.paint();
        column()
            .w_full()
            .gap(px(14.))
            .children(fields)
            .children(self.busy.then(|| row().child(Spinner::new())))
            .children(self.problem.clone().map(|problem| {
                row()
                    .relative()
                    .items_start()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(paint.error_container)
                    .text_color(paint.on_error_container)
                    .child(symbol("error").size(px(18.)))
                    .child(div().flex_1().min_w_0().child(problem))
                    .named("problem")
            }))
    }
}

/// Opens a dialog with a form. `work` sends what was filled in, off the main thread; where the workspace takes it the
/// dialog closes and `then` goes on with the answer, and where it does not the form says why and stays.
pub fn ask<T: Send + 'static>(
    ask: Ask,
    form: Entity<Form>,
    work: impl Fn(&Api, &Given) -> Answer<T> + Send + Sync + 'static,
    then: impl Fn(T, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (work, then, shown) = (Arc::new(work), Rc::new(then), form.clone());
    let most = window.viewport_size().height - px(220.);
    ask.open(
        move |_, _| {
            div()
                .max_h(most)
                .overflow_y_scrollbar()
                .child(div().pb(px(2.)).pr(px(2.)).child(shown.clone()))
                .into_any_element()
        },
        move |window, cx| {
            if form.read(cx).is_busy() {
                return false;
            }
            let Some(given) = form.update(cx, |form, cx| form.given(cx)) else {
                return false;
            };
            form.update(cx, |form, cx| form.begin(cx));
            let api = Workspace::of(cx).api.clone();
            let (work, then, form) = (work.clone(), then.clone(), form.clone());
            let answer = work::aside(move || work(&api, &given));
            window
                .spawn(cx, async move |cx| {
                    let answer = answer.await;
                    let _ = cx.update(|window, cx| match answer {
                        Ok(Ok(answer)) => {
                            window.close_dialog(cx);
                            then(answer, window, cx);
                        }
                        Ok(Err(error)) => {
                            let problem = cx.problem(&error);
                            form.update(cx, |form, cx| form.refuse(Some(problem), cx));
                        }
                        Err(_) => {
                            let problem = cx.text("ui.error.other");
                            form.update(cx, |form, cx| form.refuse(Some(problem), cx));
                        }
                    });
                })
                .detach();
            false
        },
        window,
        cx,
    );
}

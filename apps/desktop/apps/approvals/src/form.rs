//! A form that is filled in: a field for every type a template can ask for, section by section where it has several.
//! The answers are the truth, and the controls write into them. What is wrong with an answer the server says.

use crate::{
    about::About,
    lines::{Lines, draw_grid},
    model::{Answers, Choice, Field, FieldError, Schema, Section},
    starters, way,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::Button,
    calendar::Date as Picked,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState, TextareaState},
    radio::Radio,
    rating::Rating,
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    drive::ask_files,
    formatted::Writing,
    money::number,
    parts::{chip, column, icon_button, quiet, row, symbol},
    pick::{Chosen, People, Someone, choice_button},
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// Said when an answer changed.
pub struct Changed;

/// What an answer is written with, where that has a state of its own.
enum Control {
    Line(Entity<InputState>),
    Text(Entity<Writing>),
    Day(Entity<DatePickerState>),
    Who(Entity<People>),
    Lines(Entity<Lines>),
}

pub struct Form {
    schema: Schema,
    fields: Vec<Field>,
    sections: Vec<Section>,
    /// The template it comes from, by which its choices are translated.
    slug: String,
    about: Entity<About>,
    answers: Answers,
    controls: BTreeMap<String, Control>,
    /// The sections that were gone through, the open one last.
    way: Vec<usize>,
    /// What the server adds up, such as the total of rows.
    computed: Answers,
    errors: Vec<FieldError>,
    /// The fields whose errors are shown: those that were left, or all once the form was to be sent.
    left: BTreeSet<String>,
    strict: bool,
    pub disabled: bool,
    heard: Vec<Subscription>,
}
impl EventEmitter<Changed> for Form {}

/// Whether a field is written on one line.
fn is_line(kind: &str) -> bool {
    matches!(
        kind,
        "short_answer" | "short_text" | "text" | "number" | "currency" | "email" | "phone" | "time"
    )
}

impl Form {
    pub fn new(
        schema: Schema,
        slug: &str,
        answers: Option<Answers>,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let fields = schema.fields();
        let mut sections = schema.sections.clone();
        sections.sort_by(|a, b| a.order.total_cmp(&b.order));
        let answers = answers.unwrap_or_else(|| way::begun(&fields));
        let mut this = Self {
            schema,
            fields,
            sections,
            slug: slug.to_owned(),
            about,
            answers,
            controls: BTreeMap::new(),
            way: vec![0],
            computed: Answers::new(),
            errors: vec![],
            left: BTreeSet::new(),
            strict: false,
            disabled: false,
            heard: vec![],
        };
        for field in this.fields.clone() {
            this.make_control(&field, window, cx);
        }
        this
    }

    fn make_control(&mut self, field: &Field, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.answers.get(&field.id).cloned().unwrap_or(Value::Null);
        let id = field.id.clone();
        let hint = field.placeholder.clone().unwrap_or_default();
        let kind = field.r#type.as_str();
        let control = match kind {
            "paragraph" => {
                let text = value.as_str().unwrap_or_default().to_owned();
                let state = cx.new(|cx| {
                    TextareaState::new(window, cx)
                        .auto_grow(3, 12)
                        .placeholder(hint)
                        .default_value(text)
                });
                let writes = {
                    let state = state.clone();
                    move |this: &mut Self, cx: &mut Context<Self>| {
                        let text = state.read(cx).value().to_string();
                        this.set(&id, text.into(), cx);
                    }
                };
                self.hear(&state, field, writes, window, cx);
                let name = format!("field {}", field.label);
                Control::Text(cx.new(|_| Writing::new(name, state)))
            }
            "date" => {
                let state = cx.new(|cx| DatePickerState::new(window, cx));
                if let Some(date) = value.as_str().and_then(|date| date.parse().ok()) {
                    state.update(cx, |state, cx| {
                        state.set_date(Picked::Single(Some(date)), window, cx)
                    });
                }
                self.heard.push(cx.subscribe(
                    &state,
                    move |this, _, event: &DatePickerEvent, cx| {
                        let DatePickerEvent::Change(value) = event;
                        let date = value.start().map(|start| start.date().to_string());
                        this.left.insert(id.clone());
                        this.set(&id, date.unwrap_or_default().into(), cx);
                    },
                ));
                Control::Day(state)
            }
            "person" => {
                let hint = if hint.is_empty() {
                    cx.text("approvals.form.pickPerson").to_string()
                } else {
                    hint
                };
                let chosen = value.as_str().filter(|id| !id.is_empty()).map(|id| {
                    let name = self.about.read(cx).person(id).cloned();
                    Someone::person(id, name.unwrap_or_else(|| id.to_owned()))
                });
                let people = cx.new(|cx| {
                    People::new(hint, window, cx)
                        .one()
                        .having(chosen.into_iter().collect())
                });
                self.heard
                    .push(cx.subscribe(&people, move |this, people, _: &Chosen, cx| {
                        let chosen = people.read(cx).ids().pop();
                        this.left.insert(id.clone());
                        this.set(&id, chosen.unwrap_or_default().into(), cx);
                    }));
                Control::Who(people)
            }
            "line_items" => {
                let lines = cx.new(|cx| Lines::new(field.clone(), value, window, cx));
                self.heard
                    .push(cx.subscribe(&lines, move |this, lines, _: &Changed, cx| {
                        let value = lines.read(cx).answer(cx);
                        this.set(&id, value, cx);
                    }));
                Control::Lines(lines)
            }
            // The words of a choice that is none of those offered.
            "multiple_choice" | "dropdown" | "single_select" | "checkboxes" | "multi_select"
                if field.allow_other =>
            {
                let other = self.other(field);
                let hint = cx.text("approvals.form.otherPlaceholder");
                let state = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint)
                        .default_value(other.unwrap_or_default())
                });
                let (typed, field_of) = (state.clone(), field.clone());
                let writes = move |this: &mut Self, cx: &mut Context<Self>| {
                    let words = typed.read(cx).value().trim().to_owned();
                    this.set_other(&field_of, Some(words), cx);
                };
                self.hear_line(&state, field, writes, window, cx);
                Control::Line(state)
            }
            kind if is_line(kind) => {
                let text = match &value {
                    Value::String(text) => text.clone(),
                    Value::Number(given) => {
                        number(given.as_f64().unwrap_or_default(), 6).replace(',', "")
                    }
                    other => other["amount"]
                        .as_f64()
                        .map(|amount| number(amount, 2).replace(',', ""))
                        .unwrap_or_default(),
                };
                let hint = match kind {
                    "time" if hint.is_empty() => "09:30".to_owned(),
                    "number" | "currency" if hint.is_empty() => "0".to_owned(),
                    _ => hint,
                };
                let state = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint)
                        .default_value(text)
                });
                let (typed, kind) = (state.clone(), kind.to_owned());
                let writes = move |this: &mut Self, cx: &mut Context<Self>| {
                    let text = typed.read(cx).value().to_string();
                    this.set(&id, read_line(&kind, &text), cx);
                };
                self.hear_line(&state, field, writes, window, cx);
                Control::Line(state)
            }
            _ => return,
        };
        self.controls.insert(field.id.clone(), control);
    }
    fn hear_line(
        &mut self,
        state: &Entity<InputState>,
        field: &Field,
        writes: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let id = field.id.clone();
        self.heard.push(
            cx.subscribe_in(state, window, move |this, _, event, _, cx| match event {
                InputEvent::Change => writes(this, cx),
                InputEvent::Blur => this.leave(&id, cx),
                _ => {}
            }),
        );
    }
    fn hear(
        &mut self,
        state: &Entity<TextareaState>,
        field: &Field,
        writes: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let id = field.id.clone();
        self.heard.push(
            cx.subscribe_in(state, window, move |this, _, event, _, cx| match event {
                InputEvent::Change => writes(this, cx),
                InputEvent::Blur => this.leave(&id, cx),
                _ => {}
            }),
        );
    }
    fn leave(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.left.insert(id.to_owned()) {
            cx.notify();
        }
    }

    fn set(&mut self, id: &str, value: Value, cx: &mut Context<Self>) {
        if self.answers.get(id) == Some(&value) {
            return;
        }
        self.answers.insert(id.to_owned(), value);
        cx.emit(Changed);
        cx.notify();
    }
    /// Everything that was answered, for a draft.
    pub fn answers(&self) -> &Answers {
        &self.answers
    }
    /// What is sent: without the answers in sections that are passed over.
    pub fn said(&self) -> Answers {
        way::said(&self.sections, &self.fields, &self.answers)
    }
    /// What the server found out about the answers.
    pub fn checked(&mut self, computed: Answers, errors: Vec<FieldError>, cx: &mut Context<Self>) {
        (self.computed, self.errors) = (computed, errors);
        for field in &self.fields {
            if let Some(Control::Lines(lines)) = self.controls.get(&field.id) {
                let total = self
                    .computed
                    .get(&field.id)
                    .and_then(|answer| answer["total"].as_f64());
                let total =
                    total.or_else(|| self.computed.get(field.total_field_id.as_ref()?)?.as_f64());
                let currency = self
                    .schema
                    .currency_field_id
                    .as_ref()
                    .and_then(|id| self.answers.get(id)?.as_str());
                let currency = field
                    .line_item_currency
                    .as_deref()
                    .or(currency)
                    .or(self.schema.default_currency.as_deref());
                let currency = currency.map(str::to_owned);
                lines
                    .clone()
                    .update(cx, |lines, cx| lines.add_up(total, currency, cx));
            }
        }
        cx.notify();
    }
    /// Shows every error, and opens the first section that has one. Whether there is any.
    pub fn insist(&mut self, cx: &mut Context<Self>) -> bool {
        self.strict = true;
        let way = way::walked(&self.sections, &self.fields, &self.answers);
        let wrong = way.iter().position(|at| {
            self.fields_of(*at)
                .iter()
                .any(|field| self.is_wrong(&field.id))
        });
        if let Some(at) = wrong {
            self.way = way[..=at].to_vec();
        }
        cx.notify();
        !self.errors.is_empty()
    }
    fn is_wrong(&self, id: &str) -> bool {
        self.errors.iter().any(|error| error.field_id == id)
    }
    /// The fields of a section in their order, or all of a form that has no sections.
    fn fields_of(&self, at: usize) -> Vec<Field> {
        if self.sections.len() < 2 {
            return self.fields.clone();
        }
        let section = &self.sections[at];
        let fields = self
            .fields
            .iter()
            .filter(|field| way::is_in(field, section, &self.sections));
        let mut fields: Vec<_> = fields.cloned().collect();
        fields.sort_by(|a, b| a.order.unwrap_or(0.).total_cmp(&b.order.unwrap_or(0.)));
        fields
    }
    fn go_on(&mut self, cx: &mut Context<Self>) {
        let at = self.way.last().copied().unwrap_or_default();
        let fields = self.fields_of(at);
        self.left
            .extend(fields.iter().map(|field| field.id.clone()));
        if !fields.iter().any(|field| self.is_wrong(&field.id))
            && let Some(next) = way::after(at, &self.sections, &self.fields, &self.answers)
        {
            self.way.push(next);
        }
        cx.notify();
    }

    fn is_choice(&self, field: &Field, words: &str) -> bool {
        field.options.iter().any(|choice| choice.label == words)
    }
    /// The words of an answer that is none of the choices.
    fn other(&self, field: &Field) -> Option<String> {
        let fits = |words: &&str| !words.is_empty() && !self.is_choice(field, words);
        match self.answers.get(&field.id)? {
            Value::String(words) => Some(words.as_str()).filter(fits).map(str::to_owned),
            Value::Array(all) => all
                .iter()
                .filter_map(Value::as_str)
                .find(fits)
                .map(str::to_owned),
            _ => None,
        }
    }
    /// Sets the words of a choice of one's own, or takes that choice away.
    fn set_other(&mut self, field: &Field, words: Option<String>, cx: &mut Context<Self>) {
        let several = matches!(field.r#type.as_str(), "checkboxes" | "multi_select");
        let value = if several {
            let known = self
                .answers
                .get(&field.id)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let known = known
                .into_iter()
                .filter(|one| one.as_str().is_some_and(|one| self.is_choice(field, one)));
            known
                .chain(words.filter(|words| !words.is_empty()).map(Value::from))
                .collect::<Vec<_>>()
                .into()
        } else {
            words.unwrap_or_default().into()
        };
        self.set(&field.id, value, cx);
    }
    fn choose_other(&mut self, field: &Field, on: bool, cx: &mut Context<Self>) {
        let typed = match self.controls.get(&field.id) {
            Some(Control::Line(state)) => state.read(cx).value().trim().to_owned(),
            _ => String::new(),
        };
        let words = if typed.is_empty() {
            cx.text("approvals.form.otherOption").to_string()
        } else {
            typed
        };
        self.set_other(field, on.then_some(words), cx);
    }

    fn attach(&mut self, field: &Field, window: &mut Window, cx: &mut Context<Self>) {
        let id = field.id.clone();
        let there = files_of(self.answers.get(&id))
            .iter()
            .filter_map(|file| Some(file["driveFileId"].as_str()?.to_owned()))
            .collect();
        let most = field.validation.max_files.unwrap_or(5);
        ask_files(
            cx.text("approvals.materials.attach"),
            most > 1,
            &[],
            there,
            window,
            cx,
            move |this: &mut Self, chosen, _, cx| {
                let mut files = files_of(this.answers.get(&id));
                files.extend(chosen.into_iter().map(|file| {
                    json!({ "uploadId": file.id, "driveFileId": file.id, "fileName": file.name,
                    "mediaType": "application/octet-stream", "sizeBytes": 0 })
                }));
                files.truncate(most);
                this.set(&id, files.into(), cx);
            },
        );
    }

    fn draw_answer(&self, field: &Field, cx: &mut Context<Self>) -> AnyElement {
        let off = self.disabled || field.read_only;
        let value = self.answers.get(&field.id).unwrap_or(&Value::Null).clone();
        let name = format!("field {}", field.label);
        match (field.r#type.as_str(), self.controls.get(&field.id)) {
            ("multiple_choice", _) => self.draw_choices(field, &value, off, cx),
            ("dropdown" | "single_select", _) => self.draw_list(field, &value, off, cx),
            ("checkboxes" | "multi_select", _) => self.draw_boxes(field, &value, off, cx),
            ("linear_scale", _) => self.draw_scale(field, &value, off, cx),
            ("rating", _) => {
                let most = field
                    .rating_max
                    .or(field.validation.max.map(|most| most as i64))
                    .unwrap_or(5);
                let given = value.as_f64().unwrap_or_default() as usize;
                let id = field.id.clone();
                let stars = Rating::new(SharedString::from(name.clone()))
                    .value(given)
                    .max(most.max(1) as usize)
                    .disabled(off)
                    .on_click(cx.listener(move |this, given: &usize, _, cx| {
                        this.set(&id, (*given).into(), cx)
                    }));
                row().relative().child(stars).named(name).into_any_element()
            }
            ("multiple_choice_grid" | "checkbox_grid", _) => {
                let this = cx.entity();
                let id = field.id.clone();
                draw_grid(
                    field,
                    &value,
                    off,
                    move |value, cx| this.update(cx, |this, cx| this.set(&id, value, cx)),
                    cx,
                )
            }
            ("department", _) => self.draw_departments(field, &value, off, cx),
            ("file" | "file_upload", _) => self.draw_files(field, off, cx),
            ("checkbox", _) => {
                let id = field.id.clone();
                let tick = Checkbox::new(SharedString::from(name.clone()))
                    .checked(value.as_bool().unwrap_or_default())
                    .disabled(off)
                    .label(self.label(field))
                    .on_click(
                        cx.listener(move |this, on: &bool, _, cx| this.set(&id, (*on).into(), cx)),
                    );
                row().relative().child(tick).named(name).into_any_element()
            }
            (_, Some(Control::Line(state))) => {
                // What is added up out of rows is no answer of its own.
                let sum = self
                    .is_sum(field)
                    .then(|| self.computed.get(&field.id).and_then(Value::as_f64))
                    .flatten();
                if self.is_sum(field) {
                    let text = sum.map_or_else(|| "\u{2014}".to_owned(), |sum| number(sum, 2));
                    return div()
                        .font_weight(FontWeight::BOLD)
                        .child(text)
                        .into_any_element();
                }
                let input = Input::new(state).disabled(off);
                let short = matches!(
                    field.r#type.as_str(),
                    "number" | "currency" | "time" | "phone"
                );
                div()
                    .relative()
                    .when(short, |line| line.max_w(px(240.)))
                    .child(input)
                    .named(name)
                    .into_any_element()
            }
            (_, Some(Control::Text(writing))) => writing.clone().into_any_element(),
            (_, Some(Control::Day(state))) => row()
                .relative()
                .w(px(220.))
                .child(
                    DatePicker::new(state)
                        .cleanable(!field.required)
                        .disabled(off)
                        .placeholder(cx.text("approvals.form.pickDate")),
                )
                .named(name)
                .into_any_element(),
            (_, Some(Control::Who(people))) => div()
                .relative()
                .child(people.clone())
                .named(name)
                .into_any_element(),
            (_, Some(Control::Lines(lines))) => lines.clone().into_any_element(),
            (kind, None) => quiet(
                cx.text_with("approvals.form.unknown", &[("type", kind.into())]),
                cx,
            )
            .into_any_element(),
        }
    }
    fn is_sum(&self, field: &Field) -> bool {
        self.fields.iter().any(|other| {
            other.r#type == "line_items" && other.total_field_id.as_deref() == Some(&field.id)
        })
    }
    fn label(&self, field: &Field) -> String {
        let currency = field
            .currency()
            .filter(|_| field.r#type == "currency")
            .map(|code| format!(" ({code})"));
        format!(
            "{}{}{}",
            field.label,
            currency.unwrap_or_default(),
            if field.required { " *" } else { "" }
        )
    }
    fn say(&self, field: &Field, choice: &Choice, cx: &Context<Self>) -> SharedString {
        starters::choice(&self.slug, &field.id, &choice.label, cx).into()
    }

    /// The field for words of one's own, beside the choice that opens it.
    fn draw_other(&self, field: &Field, off: bool) -> Option<Div> {
        let Some(Control::Line(state)) = self.controls.get(&field.id) else {
            return None;
        };
        Some(
            div()
                .relative()
                .w(px(260.))
                .child(Input::new(state).small().disabled(off))
                .named(format!("other {}", field.label)),
        )
    }
    fn draw_choices(
        &self,
        field: &Field,
        value: &Value,
        off: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let said = value.as_str().unwrap_or_default();
        let choices = field.options.iter().map(|choice| {
            let (id, label) = (field.id.clone(), choice.label.clone());
            let name = format!("{}: {}", field.label, choice.label);
            let radio = Radio::new(SharedString::from(name.clone()))
                .label(self.say(field, choice, cx))
                .checked(said == choice.label)
                .disabled(off)
                .on_click(cx.listener(move |this, _: &bool, _, cx| {
                    this.set(&id, label.clone().into(), cx)
                }));
            row().relative().child(radio).named(name).into_any_element()
        });
        let choices: Vec<_> = choices.collect();
        let other = field.allow_other.then(|| {
            let chosen = field.clone();
            let radio = Radio::new(SharedString::from(format!("{} other", field.id)))
                .label(cx.text("approvals.form.otherOption"))
                .checked(self.other(field).is_some())
                .disabled(off)
                .on_click(
                    cx.listener(move |this, _: &bool, _, cx| this.choose_other(&chosen, true, cx)),
                );
            row()
                .gap(px(10.))
                .child(radio)
                .children(self.draw_other(field, off))
        });
        column()
            .gap(px(8.))
            .children(choices)
            .children(other)
            .into_any_element()
    }
    fn draw_boxes(
        &self,
        field: &Field,
        value: &Value,
        off: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let said: Vec<String> = value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|one| Some(one.as_str()?.to_owned()))
            .collect();
        let boxes = field.options.iter().map(|choice| {
            let (id, label, said) = (field.id.clone(), choice.label.clone(), said.clone());
            let name = format!("{}: {}", field.label, choice.label);
            let tick = Checkbox::new(SharedString::from(name.clone()))
                .label(self.say(field, choice, cx))
                .checked(said.contains(&choice.label))
                .disabled(off)
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    let mut next: Vec<_> =
                        said.iter().filter(|one| **one != label).cloned().collect();
                    if *on {
                        next.push(label.clone());
                    }
                    this.set(&id, next.into(), cx);
                }));
            row().relative().child(tick).named(name).into_any_element()
        });
        let boxes: Vec<_> = boxes.collect();
        let other = field.allow_other.then(|| {
            let chosen = field.clone();
            let tick = Checkbox::new(SharedString::from(format!("{} other", field.id)))
                .label(cx.text("approvals.form.otherOption"))
                .checked(self.other(field).is_some())
                .disabled(off)
                .on_click(
                    cx.listener(move |this, on: &bool, _, cx| this.choose_other(&chosen, *on, cx)),
                );
            row()
                .gap(px(10.))
                .child(tick)
                .children(self.draw_other(field, off))
        });
        column()
            .gap(px(8.))
            .children(boxes)
            .children(other)
            .into_any_element()
    }
    fn draw_list(
        &self,
        field: &Field,
        value: &Value,
        off: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let said = value.as_str().unwrap_or_default().to_owned();
        let own = self.other(field).is_some();
        if off {
            return div()
                .child(starters::choice(&self.slug, &field.id, &said, cx))
                .into_any_element();
        }
        // What is chosen: none, one of the choices, or words of one's own.
        let mut choices: Vec<(Option<String>, SharedString)> = vec![];
        if !field.required || field.r#type == "dropdown" {
            choices.push((Some(String::new()), cx.text("approvals.form.selectOption")));
        }
        choices.extend(
            field
                .options
                .iter()
                .map(|choice| (Some(choice.label.clone()), self.say(field, choice, cx))),
        );
        if field.allow_other {
            choices.push((None, cx.text("approvals.form.otherOption")));
        }
        let chosen = (!own).then_some(said);
        let (this, of) = (cx.entity(), field.clone());
        let button = choice_button(
            format!("field {}", field.label),
            &chosen,
            choices,
            move |chosen, _, cx| {
                this.update(cx, |this, cx| {
                    this.left.insert(of.id.clone());
                    match chosen {
                        Some(label) => this.set(&of.id, label.into(), cx),
                        None => this.choose_other(&of, true, cx),
                    }
                });
            },
        );
        column()
            .items_start()
            .gap(px(8.))
            .child(button)
            .children(own.then(|| self.draw_other(field, off)).flatten())
            .into_any_element()
    }
    fn draw_departments(
        &self,
        field: &Field,
        value: &Value,
        off: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let said = value.as_str().unwrap_or_default().to_owned();
        let about = self.about.read(cx);
        if off {
            return div()
                .child(about.department(&said).unwrap_or(said))
                .into_any_element();
        }
        let none = field
            .placeholder
            .clone()
            .map_or_else(|| cx.text("approvals.form.selectDepartment"), Into::into);
        let mut choices = vec![(String::new(), none)];
        choices.extend(about.departments.iter().map(|one| {
            let path = one.display_path.as_ref().unwrap_or(&one.name);
            (one.id.clone(), SharedString::from(path.clone()))
        }));
        let (this, id) = (cx.entity(), field.id.clone());
        let button = choice_button(
            format!("field {}", field.label),
            &said,
            choices,
            move |chosen, _, cx| {
                this.update(cx, |this, cx| this.set(&id, chosen.into(), cx));
            },
        );
        row().child(button).into_any_element()
    }
    fn draw_scale(
        &self,
        field: &Field,
        value: &Value,
        off: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let least = field
            .scale_min
            .or(field.validation.min.map(|least| least as i64))
            .unwrap_or(1);
        let most = field
            .scale_max
            .or(field.validation.max.map(|most| most as i64))
            .unwrap_or(5);
        let said = value.as_f64();
        let steps = (least..=most.max(least)).map(|step| {
            let id = field.id.clone();
            Button::new(("scale", (step - least) as usize))
                .outline()
                .small()
                .w(px(34.))
                .label(step.to_string())
                .selected(said == Some(step as f64))
                .disabled(off)
                .on_click(cx.listener(move |this, _, _, cx| this.set(&id, step.into(), cx)))
                .named(format!("{}: {step}", field.label))
        });
        let steps: Vec<_> = steps.collect();
        row()
            .flex_wrap()
            .gap(px(6.))
            .children(field.scale_min_label.clone().map(|label| quiet(label, cx)))
            .children(steps)
            .children(field.scale_max_label.clone().map(|label| quiet(label, cx)))
            .into_any_element()
    }
    fn draw_files(&self, field: &Field, off: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let files = files_of(self.answers.get(&field.id));
        let most = field.validation.max_files.unwrap_or(5);
        let full = files.len() >= most;
        let lines = files.iter().enumerate().map(|(at, file)| {
            let name = file["fileName"].as_str().unwrap_or_default().to_owned();
            let (id, files) = (field.id.clone(), files.clone());
            let label = cx.text_with(
                "approvals.materials.remove",
                &[("name", name.as_str().into())],
            );
            row()
                .gap(px(8.))
                .h(px(32.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(paint.surface_container)
                .child(symbol("draft").size(px(16.)))
                .child(div().flex_1().min_w_0().truncate().child(name))
                .child(
                    icon_button(("take-file", at), "close", label)
                        .xsmall()
                        .disabled(off)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut files = files.clone();
                            files.remove(at);
                            this.set(&id, files.into(), cx);
                        })),
                )
        });
        let lines: Vec<_> = lines.collect();
        let of = field.clone();
        let add = Button::new(SharedString::from(format!("attach {}", field.id)))
            .outline()
            .small()
            .icon(symbol("attach_file"))
            .label(cx.text("approvals.materials.attach"))
            .disabled(off || full)
            .on_click(cx.listener(move |this, _, window, cx| this.attach(&of, window, cx)))
            .named(format!("field {}", field.label));
        column()
            .gap(px(6.))
            .children(lines)
            .child(row().child(add))
            .into_any_element()
    }

    fn draw_field(&self, field: &Field, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let shown = self.strict || self.left.contains(&field.id);
        let errors = self
            .errors
            .iter()
            .filter(|error| shown && error.field_id == field.id);
        let errors: Vec<_> = errors
            .map(|error| {
                div()
                    .text_size(px(12.))
                    .text_color(paint.error)
                    .child(error.message.clone())
            })
            .collect();
        let label = (field.r#type != "checkbox").then(|| {
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(self.label(field))
        });
        column()
            .gap(px(6.))
            .children(label)
            .child(self.draw_answer(field, cx))
            .children(field.description.clone().map(|text| quiet(text, cx)))
            .children(errors)
    }
}

/// What one line of text answers. A number that cannot be read stays as it was written, for the server to say so.
fn read_line(kind: &str, text: &str) -> Value {
    let text = text.trim_start();
    match kind {
        "number" | "currency" => {
            let plain = text.trim().replace(',', "");
            match plain.parse::<f64>() {
                Ok(value) if value.is_finite() => json!(value),
                _ => plain.into(),
            }
        }
        "time" => {
            let parts = text.trim().split_once(':');
            let read = parts.and_then(|(hour, minute)| {
                Some((hour.parse::<u8>().ok()?, minute.parse::<u8>().ok()?))
            });
            match read {
                Some((hour, minute)) if hour < 24 && minute < 60 && text.trim().len() >= 4 => {
                    format!("{hour:02}:{minute:02}").into()
                }
                _ => text.trim().into(),
            }
        }
        _ => text.into(),
    }
}

/// The files of an answer. An older template keeps the id of one file alone.
fn files_of(value: Option<&Value>) -> Vec<Value> {
    match value {
        Some(Value::Array(files)) => files.clone(),
        Some(Value::String(id)) if !id.is_empty() => {
            vec![json!({ "uploadId": id, "driveFileId": id, "fileName": id,
            "mediaType": "application/octet-stream", "sizeBytes": 0 })]
        }
        _ => vec![],
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let at = self.way.last().copied().unwrap_or_default();
        let fields = self.fields_of(at);
        let drawn: Vec<_> = fields
            .iter()
            .map(|field| self.draw_field(field, cx))
            .collect();
        let form = column().gap(px(18.));
        if self.sections.len() < 2 {
            return form.children(drawn);
        }
        let section = &self.sections[at];
        let title = if section.title.is_empty() {
            cx.text_with(
                "approvals.form.sectionFallback",
                &[("num", (at + 1).into())],
            )
        } else {
            section.title.clone().into()
        };
        let progress = cx.text_with(
            "approvals.form.sectionProgress",
            &[
                ("current", (at + 1).into()),
                ("total", self.sections.len().into()),
            ],
        );
        let head = row()
            .gap(px(12.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().font_weight(FontWeight::BOLD).child(title))
                    .children(section.description.clone().map(|text| quiet(text, cx))),
            )
            .child(chip(
                progress,
                paint.surface_container_high,
                paint.on_surface_variant,
            ));
        let elsewhere = self.strict
            && self
                .errors
                .iter()
                .any(|error| !fields.iter().any(|field| field.id == error.field_id));
        let back = (self.way.len() > 1).then(|| {
            Button::new("section-before")
                .outline()
                .icon(symbol("chevron_left"))
                .label(cx.text("approvals.form.previousSection"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.way.pop();
                    cx.notify();
                }))
                .named("section-before")
        });
        let more = way::after(at, &self.sections, &self.fields, &self.answers).is_some();
        let next = more.then(|| {
            Button::new("section-after")
                .outline()
                .label(cx.text("approvals.form.nextSection"))
                .on_click(cx.listener(|this, _, _, cx| this.go_on(cx)))
                .named("section-after")
        });
        form.child(head)
            .children(drawn)
            .children(elsewhere.then(|| {
                div()
                    .text_color(paint.error)
                    .child(cx.text("approvals.preview.otherSection"))
            }))
            .child(
                row()
                    .justify_between()
                    .child(div().children(back))
                    .children(next),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_read_as_what_the_field_holds() {
        assert_eq!(read_line("currency", "4,200.50"), json!(4200.5));
        assert_eq!(read_line("number", "12a"), json!("12a"));
        assert_eq!(read_line("number", ""), json!(""));
        assert_eq!(read_line("time", "9:30"), json!("09:30"));
        assert_eq!(
            read_line("time", "9:3"),
            json!("9:3"),
            "still being written"
        );
        assert_eq!(read_line("time", "25:00"), json!("25:00"));
        assert_eq!(read_line("short_answer", "a "), json!("a "));
    }
}

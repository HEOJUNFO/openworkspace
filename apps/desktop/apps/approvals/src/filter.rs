//! What narrows the list of requests down: where they come from, their state, who takes part, their category,
//! department and template, and when they were sent.

use crate::{about::About, model::Category};
use gpui::{
    AppContext, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString, Styled,
    Subscription, Window, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    calendar::Date as Picked,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
};
use jiff::civil::Date;
use ows_api::approvals as api;
use ows_ui::{
    Named, When, Words,
    parts::{column, field, row},
    pick::{Chosen, People, choice_button},
};

pub const KINDS: [&str; 6] = ["template", "file", "flow", "access", "agent", "definition"];
pub const STATES: [&str; 6] = [
    "pending",
    "returned",
    "approved",
    "declined",
    "withdrawn",
    "expired",
];

/// Said when something was chosen.
pub struct Narrowed;

pub struct Filter {
    about: Entity<About>,
    kind: Option<&'static str>,
    state: Option<&'static str>,
    template: Option<String>,
    category: Option<String>,
    department: Option<String>,
    /// Whether a category that was merged into another still stands alone.
    original: bool,
    /// For numbers, which are counted by neither person nor kinds of their own.
    counts: bool,
    person: Entity<People>,
    from: Entity<DatePickerState>,
    to: Entity<DatePickerState>,
    _heard: [Subscription; 3],
}
impl EventEmitter<Narrowed> for Filter {}

impl Filter {
    pub fn new(about: Entity<About>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("approvals.filter.personPlaceholder");
        let person = cx.new(|cx| People::new(hint, window, cx).one());
        let from = cx.new(|cx| DatePickerState::new(window, cx));
        let to = cx.new(|cx| DatePickerState::new(window, cx));
        let heard = [
            cx.subscribe(&person, |_, _, _: &Chosen, cx| cx.emit(Narrowed)),
            cx.subscribe(&from, |_, _, _: &DatePickerEvent, cx| cx.emit(Narrowed)),
            cx.subscribe(&to, |_, _, _: &DatePickerEvent, cx| cx.emit(Narrowed)),
        ];
        Self {
            about,
            kind: None,
            state: None,
            template: None,
            category: None,
            department: None,
            original: false,
            counts: false,
            person,
            from,
            to,
            _heard: heard,
        }
    }

    /// The filter of the analytics, which count the requests of templates and files.
    pub fn counting(about: Entity<About>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            counts: true,
            ..Self::new(about, window, cx)
        }
    }

    fn date(&self, field: &Entity<DatePickerState>, cx: &Context<Self>) -> Option<Date> {
        field.read(cx).date().start()
    }
    /// What it asks of the server. A day begins and ends where the person is.
    pub fn input(&self, cx: &mut Context<Self>) -> api::HubListInput {
        let zone = cx.clock().zone.clone();
        let begin = |date: Date| {
            Some(
                date.at(0, 0, 0, 0)
                    .to_zoned_datetime(zone.clone())
                    .ok()?
                    .timestamp()
                    .as_millisecond(),
            )
        };
        let to = self
            .date(&self.to, cx)
            .and_then(|date| date.tomorrow().ok());
        api::HubListInput {
            kind: self.kind.map(str::to_owned),
            state: self.state.map(str::to_owned),
            template_id: self.template.clone(),
            category_id: self.category.clone(),
            department_id: self.department.clone(),
            original: Some(self.original),
            person_id: self.person.read(cx).ids().pop(),
            date_from: self.date(&self.from, cx).and_then(begin),
            date_to: to.and_then(begin).map(|end| end - 1),
            ..Default::default()
        }
    }
    /// The same for a report.
    pub fn counted(&self, cx: &mut Context<Self>) -> api::report_save::Filter {
        let input = self.input(cx);
        api::report_save::Filter {
            category_id: input.category_id,
            original: input.original.filter(|original| *original),
            department_id: input.department_id,
            template_id: input.template_id,
            kind: input.kind,
            state: input.state,
            date_from: input.date_from,
            date_to: input.date_to,
        }
    }
    pub fn count(&self, cx: &mut Context<Self>) -> usize {
        let dates = [&self.from, &self.to].map(|date| self.date(date, cx).is_some());
        let words = [
            self.kind.is_some(),
            self.state.is_some(),
            self.template.is_some(),
        ];
        let places = [
            self.category.is_some(),
            self.department.is_some(),
            self.original,
        ];
        let person = [!self.person.read(cx).chosen().is_empty()];
        let all = [&dates[..], &words, &places, &person].concat();
        all.into_iter().filter(|on| *on).count()
    }
    /// Shows what a report's line counted.
    pub fn set(
        &mut self,
        filter: api::report_save::Filter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let known = |all: &[&'static str], word: Option<String>| {
            all.iter()
                .copied()
                .find(|one| Some(*one) == word.as_deref())
        };
        self.kind = known(&KINDS, filter.kind);
        self.state = known(&STATES, filter.state);
        self.template = filter.template_id;
        self.category = filter.category_id;
        self.department = filter.department_id;
        self.original = filter.original.unwrap_or_default();
        self.person
            .update(cx, |person, cx| person.clear(window, cx));
        for (field, ms) in [(&self.from, filter.date_from), (&self.to, filter.date_to)] {
            let date = ms.map(|ms| cx.clock().at(ms).date());
            field.clone().update(cx, |field, cx| {
                field.set_date(Picked::Single(date), window, cx)
            });
        }
        cx.emit(Narrowed);
        cx.notify();
    }
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set(api::report_save::Filter::default(), window, cx);
    }

    fn draw_choice<T: Clone + PartialEq + 'static>(
        &self,
        id: &'static str,
        label: &str,
        value: &Option<T>,
        choices: Vec<(T, SharedString)>,
        chosen: fn(&mut Self, Option<T>),
        cx: &mut Context<Self>,
    ) -> Div {
        let this = cx.entity();
        let mut all = vec![(None, cx.text("approvals.filter.all"))];
        all.extend(
            choices
                .into_iter()
                .map(|(value, label)| (Some(value), label)),
        );
        let button = choice_button(id, value, all, move |value, _, cx| {
            this.update(cx, |this, cx| {
                chosen(this, value);
                cx.emit(Narrowed);
                cx.notify();
            });
        });
        field(cx.text(label), button, cx)
    }
}

impl Render for Filter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kinds = if self.counts { &KINDS[..2] } else { &KINDS };
        let kinds = kinds
            .iter()
            .map(|kind| (*kind, cx.text(&format!("approvals.subject.{kind}"))));
        let kinds: Vec<_> = kinds.collect();
        let states = STATES.map(|state| (state, cx.text(&format!("approvals.status.{state}"))));
        let about = self.about.read(cx);
        let templates = about
            .templates
            .ready()
            .into_iter()
            .flat_map(|all| &all.templates);
        let templates: Vec<_> = templates
            .map(|one| (one.id.clone(), SharedString::from(one.title(cx))))
            .collect();
        let merged = about
            .categories()
            .iter()
            .any(|one| one.merged_into.is_some());
        let shown = |one: &&Category| self.original || one.merged_into.is_none();
        let mut categories: Vec<_> = about
            .categories()
            .iter()
            .filter(shown)
            .map(|one| (one.id.clone(), SharedString::from(&one.name)))
            .collect();
        categories.push((String::new(), cx.text("approvals.unclassified")));
        let departments = about
            .catalog
            .ready()
            .into_iter()
            .flat_map(|all| &all.departments);
        let mut departments: Vec<_> = departments
            .map(|one| {
                (
                    one.id.clone(),
                    SharedString::from(one.name.trim_start_matches('/').to_owned()),
                )
            })
            .collect();
        departments.push((String::new(), cx.text("approvals.noDepartment")));
        let (kind, state) = (self.kind, self.state);
        let grouping = merged.then(|| {
            let this = cx.entity();
            let choices = vec![
                (false, cx.text("approvals.combined")),
                (true, cx.text("approvals.original")),
            ];
            let button = choice_button(
                "filter-grouping",
                &self.original,
                choices,
                move |original, _, cx| {
                    this.update(cx, |this, cx| {
                        this.original = original;
                        cx.emit(Narrowed);
                        cx.notify();
                    });
                },
            );
            field(cx.text("approvals.grouping"), button, cx)
        });
        let date = |name: &'static str,
                    label: &str,
                    state: &Entity<DatePickerState>,
                    cx: &mut Context<Self>| {
            let picker = DatePicker::new(state)
                .cleanable(true)
                .placeholder(cx.text("approvals.filter.anyDay"));
            field(
                cx.text(label),
                row().relative().w(px(170.)).child(picker).named(name),
                cx,
            )
        };
        let some = self.count(cx) > 0;
        column()
            .gap(px(10.))
            .child(
                row()
                    .flex_wrap()
                    .items_start()
                    .gap(px(10.))
                    .child(self.draw_choice(
                        "filter-kind",
                        "approvals.filter.kind",
                        &kind,
                        kinds,
                        |this, kind| this.kind = kind,
                        cx,
                    ))
                    .child(self.draw_choice(
                        "filter-state",
                        "approvals.filter.state",
                        &state,
                        states.into(),
                        |this, state| this.state = state,
                        cx,
                    ))
                    .child(self.draw_choice(
                        "filter-template",
                        "approvals.filter.template",
                        &self.template,
                        templates,
                        |this, id| this.template = id,
                        cx,
                    ))
                    .child(self.draw_choice(
                        "filter-category",
                        "approvals.classification",
                        &self.category,
                        categories,
                        |this, id| this.category = id,
                        cx,
                    ))
                    .child(self.draw_choice(
                        "filter-department",
                        "approvals.department",
                        &self.department,
                        departments,
                        |this, id| this.department = id,
                        cx,
                    ))
                    .children(grouping)
                    .child(date("filter-from", "approvals.filter.from", &self.from, cx))
                    .child(date("filter-to", "approvals.filter.to", &self.to, cx)),
            )
            .children((!self.counts).then(|| {
                let person = gpui::div().flex_1().child(self.person.clone());
                field(
                    cx.text("approvals.filter.person"),
                    row().relative().child(person).named("filter-person"),
                    cx,
                )
            }))
            .children(some.then(|| {
                row().child(
                    Button::new("clear-filters")
                        .ghost()
                        .label(cx.text("approvals.filter.clear"))
                        .on_click(cx.listener(|this, _, window, cx| this.clear(window, cx)))
                        .named("clear-filters"),
                )
            }))
    }
}

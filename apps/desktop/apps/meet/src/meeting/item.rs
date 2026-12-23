//! One item of an agenda, and the form that records what came of it.

use super::agenda::AgendaPane;
use crate::page::names::{Names, chip as person_chip};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement,
    Render, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::Button,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
};
use jiff::civil::Date;
use ows_api::meet::{
    AgendaDecideInput,
    agenda_get::{Action, Decision, Item},
};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{card, chip, column, field, quiet, row, symbol},
    pick::{People, Someone, choice_button},
};

/// A day as the capabilities write it, as the reader reads it.
pub fn day_text(day: &str, cx: &App) -> gpui::SharedString {
    match day.parse::<Date>() {
        Ok(date) => cx.clock().date_of(date).into(),
        Err(_) => day.to_owned().into(),
    }
}

impl AgendaPane {
    pub(super) fn draw_item(
        &self,
        item: &Item,
        names: &Entity<Names>,
        changes: Option<Div>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let current = item.status == "current";
        let minutes = [("count", item.minutes.into())];
        let owner = item
            .owner
            .as_ref()
            .map(|owner| person_chip(names, owner, cx).into_any_element())
            .or_else(|| {
                let name = item.owner_name.as_ref()?;
                let name = [("name", name.into())];
                Some(quiet(cx.text_with("meet.agenda.owner", &name), cx).into_any_element())
            });
        let (ground, ink) = if current {
            (paint.primary_container, paint.on_primary_container)
        } else {
            (paint.surface_container_high, paint.on_surface_variant)
        };
        let decided = item.decisions.iter().map(|one| draw_decision(one, cx));
        let acted = item.actions.iter().map(|one| draw_action(one, names, cx));
        let came: Vec<_> = decided.chain(acted).collect();
        let known = item.clone();
        let records = self.host.then(|| {
            div().flex().child(
                Button::new("record")
                    .small()
                    .outline()
                    .label(cx.text("meet.agenda.outcomePlaceholder"))
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.record(&known, window, cx)),
                    )
                    .named(format!("record {}", item.title)),
            )
        });
        card(cx)
            .id(gpui::SharedString::from(item.id.clone()))
            .relative()
            .p(px(12.))
            .gap(px(8.))
            .when(current, |card| card.border_color(paint.primary))
            .child(
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::MEDIUM)
                            .child(item.title.clone()),
                    )
                    .children(changes),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(chip(
                        cx.text(&format!("meet.agenda.status.{}", item.status)),
                        ground,
                        ink,
                    ))
                    .child(quiet(cx.text_with("meet.agenda.minutes", &minutes), cx))
                    .children(owner),
            )
            .children(item.notes.clone().map(|notes| quiet(notes, cx)))
            .children(came)
            .children(records)
            .named(format!("item {}", item.title))
            .into_any_element()
    }
}

fn draw_came(icon: &str, text: &str, about: Vec<AnyElement>, confirmed: bool, cx: &App) -> Div {
    let paint = cx.paint();
    let confirmed = confirmed.then(|| {
        row()
            .gap(px(4.))
            .text_size(px(12.))
            .text_color(paint.primary)
            .child(symbol("check").size(px(14.)))
            .child(cx.text("meet.agenda.confirmed"))
    });
    row()
        .items_start()
        .gap(px(8.))
        .child(
            symbol(icon)
                .size(px(18.))
                .flex_none()
                .text_color(paint.primary),
        )
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(3.))
                .child(text.to_owned())
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(10.))
                        .children(about)
                        .children(confirmed),
                ),
        )
}

fn draw_decision(decision: &Decision, cx: &App) -> Div {
    let kind = quiet(cx.text("meet.agenda.kind.decision"), cx).into_any_element();
    draw_came(
        "check_circle",
        &decision.text,
        vec![kind],
        decision.confirmed,
        cx,
    )
}

fn draw_action(action: &Action, names: &Entity<Names>, cx: &App) -> Div {
    let owner = match (&action.owner, &action.owner_name) {
        (Some(owner), _) => person_chip(names, owner, cx).into_any_element(),
        (None, Some(name)) => quiet(name.clone(), cx).into_any_element(),
        _ => quiet(cx.text("meet.agenda.ownerOpen"), cx).into_any_element(),
    };
    let due = match &action.due_date {
        Some(day) => day_text(day, cx),
        None => cx.text("meet.agenda.dateOpen"),
    };
    let about = vec![owner, quiet(due, cx).into_any_element()];
    draw_came("task_alt", &action.text, about, action.confirmed, cx)
}

/// What came of an item: a decision, or something to do with who does it and until when.
pub struct Outcome {
    kind: String,
    text: Entity<InputState>,
    owner: Entity<People>,
    due: Entity<DatePickerState>,
    day: Option<Date>,
    confirmed: bool,
    /// The form was sent without text.
    unsaid: bool,
    _subscriptions: Vec<Subscription>,
}

impl Outcome {
    pub fn new(owner: Option<Someone>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (hint, who) = (
            cx.text("meet.agenda.outcomePlaceholder"),
            cx.text("meet.agenda.ownerOpen"),
        );
        let text = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let owner = cx.new(|cx| {
            People::new(who, window, cx)
                .one()
                .having(owner.into_iter().collect())
        });
        let due = cx.new(|cx| DatePickerState::new(window, cx));
        let subscriptions = vec![
            cx.subscribe(&due, |this, _, event, _| {
                let DatePickerEvent::Change(value) = event;
                this.day = value.start().map(|start| start.date());
            }),
            cx.subscribe(&text, |this, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.unsaid = false;
                    cx.notify();
                }
            }),
        ];
        text.update(cx, |text, cx| text.focus(window, cx));
        Self {
            kind: "decision".into(),
            text,
            owner,
            due,
            day: None,
            confirmed: false,
            unsaid: false,
            _subscriptions: subscriptions,
        }
    }

    /// What was written, once there is something.
    pub fn said(&mut self, cx: &mut Context<Self>) -> Option<AgendaDecideInput> {
        let text = self.text.read(cx).value().trim().to_owned();
        if text.is_empty() {
            self.unsaid = true;
            cx.notify();
            return None;
        }
        let acts = self.kind == "action";
        let owner = self.owner.read(cx).ids().pop();
        Some(AgendaDecideInput {
            kind: self.kind.clone(),
            text: Some(text),
            owner: owner.filter(|_| acts),
            due_date: self.day.filter(|_| acts).map(|day| day.to_string()),
            confirmed: Some(self.confirmed),
            ..Default::default()
        })
    }
}

impl Render for Outcome {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let kinds = ["decision", "action"].map(|kind| {
            let label = cx.text(&format!("meet.agenda.kind.{kind}"));
            (kind.to_owned(), label)
        });
        let acts = (self.kind == "action").then(|| {
            column()
                .gap(px(12.))
                .child(field(
                    cx.text("meet.detail.itemOwner"),
                    div()
                        .relative()
                        .child(self.owner.clone())
                        .named("outcome-owner"),
                    cx,
                ))
                .child(field(
                    cx.text("meet.agenda.dueDateLabel"),
                    div()
                        .relative()
                        .child(DatePicker::new(&self.due))
                        .named("outcome-due"),
                    cx,
                ))
        });
        let unsaid = self
            .unsaid
            .then(|| crate::page::parts::trouble(cx.text("meet.detail.unsaid"), cx));
        column()
            .gap(px(12.))
            .child(field(
                cx.text("meet.agenda.outcomeKind"),
                div().flex().child(choice_button(
                    "outcome-kind",
                    &self.kind,
                    kinds.into(),
                    move |kind, _, cx| {
                        this.update(cx, |this, cx| {
                            this.kind = kind;
                            cx.notify();
                        });
                    },
                )),
                cx,
            ))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.text))
                    .named("outcome-text"),
            )
            .children(unsaid)
            .children(acts)
            .child(
                div().relative().named("outcome-confirmed").child(
                    Checkbox::new("confirmed")
                        .checked(self.confirmed)
                        .label(cx.text("meet.agenda.confirmed"))
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.confirmed = *on;
                            cx.notify();
                        })),
                ),
            )
    }
}

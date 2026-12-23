//! Answers that are tables: rows of items that add up, and grids of choices.

use crate::{
    answers::{first_columns, rows},
    form::Changed,
    model::{Column, Field},
    way::takes_total,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::Button,
    calendar::Date as Picked,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
    radio::Radio,
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    money::{money, number},
    parts::{column, icon_button, quiet, row, symbol},
};
use serde_json::{Map, json};

enum Cell {
    Line(Entity<InputState>),
    Day(Entity<DatePickerState>),
}

/// The rows of a field, and a field for each of their cells.
pub struct Lines {
    field: Field,
    columns: Vec<Column>,
    rows: Vec<Vec<(Cell, Subscription)>>,
    /// Whether the answer carries its total.
    whole: bool,
    total: Option<f64>,
    currency: Option<String>,
}
impl EventEmitter<Changed> for Lines {}

fn is_number(column: &Column) -> bool {
    matches!(column.r#type.as_str(), "number" | "currency")
}

impl Lines {
    pub fn new(field: Field, value: Value, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let columns = match field.columns() {
            [] => first_columns(cx),
            columns => columns.to_vec(),
        };
        let whole = value.is_object() || takes_total(&field);
        let mut this = Self {
            field,
            columns,
            rows: vec![],
            whole,
            total: None,
            currency: None,
        };
        for row in rows(&value) {
            this.add(row, window, cx);
        }
        this
    }

    fn add(&mut self, values: &Value, window: &mut Window, cx: &mut Context<Self>) {
        let cells = self.columns.clone().into_iter().map(|column| {
            let value = &values[&column.id];
            if column.r#type == "date" {
                let day = cx.new(|cx| DatePickerState::new(window, cx));
                if let Some(date) = value.as_str().and_then(|date| date.parse().ok()) {
                    day.update(cx, |day, cx| {
                        day.set_date(Picked::Single(Some(date)), window, cx)
                    });
                }
                let heard = cx.subscribe(&day, |_, _, _: &DatePickerEvent, cx| cx.emit(Changed));
                return (Cell::Day(day), heard);
            }
            let text = match value {
                Value::String(text) => text.clone(),
                // An empty row begins with noughts nobody wants to delete first.
                Value::Number(given) if given.as_f64() != Some(0.) => {
                    number(given.as_f64().unwrap_or_default(), 6).replace(',', "")
                }
                _ => String::new(),
            };
            let hint = if is_number(&column) { "0" } else { "" };
            let line = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(text)
            });
            let heard = cx.subscribe(&line, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.emit(Changed);
                }
            });
            (Cell::Line(line), heard)
        });
        let cells = cells.collect();
        self.rows.push(cells);
        cx.notify();
    }

    pub fn answer(&self, cx: &App) -> Value {
        let read = |(cell, column): (&(Cell, Subscription), &Column)| {
            let value = match &cell.0 {
                Cell::Day(day) => day
                    .read(cx)
                    .date()
                    .start()
                    .map(|day| day.to_string())
                    .unwrap_or_default()
                    .into(),
                Cell::Line(line) => {
                    let text = line.read(cx).value().trim().to_owned();
                    match (is_number(column), text.replace(',', "").parse::<f64>()) {
                        (true, Ok(value)) => json!(value),
                        (true, Err(_)) if text.is_empty() => 0.into(),
                        _ => text.into(),
                    }
                }
            };
            (column.id.clone(), value)
        };
        let rows = self
            .rows
            .iter()
            .map(|cells| Value::Object(cells.iter().zip(&self.columns).map(read).collect()));
        let rows: Vec<_> = rows.collect();
        if !self.whole {
            return rows.into();
        }
        let mut answer = json!({ "rows": rows, "total": 0 });
        if let Some(currency) = &self.field.line_item_currency {
            answer["currency"] = currency.clone().into();
        }
        answer
    }

    /// Shows what the server added up.
    pub fn add_up(&mut self, total: Option<f64>, currency: Option<String>, cx: &mut Context<Self>) {
        (self.total, self.currency) = (total, currency);
        cx.notify();
    }
}

impl Render for Lines {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let head = self.columns.iter().map(|column| {
            div()
                .flex_1()
                .min_w_0()
                .px(px(4.))
                .text_size(px(12.))
                .text_color(paint.on_surface_variant)
                .child(column.label.clone())
        });
        let head = (!self.rows.is_empty()).then(|| {
            row()
                .gap(px(6.))
                .children(head)
                .child(div().w(px(28.)).flex_none())
        });
        let rows = self.rows.iter().enumerate().map(|(at, cells)| {
            let cells = cells.iter().zip(&self.columns).map(|((cell, _), column)| {
                let name = format!("cell {} {}", column.label, at + 1);
                let shown = match cell {
                    Cell::Line(line) => Input::new(line).small().into_any_element(),
                    Cell::Day(day) => DatePicker::new(day).small().into_any_element(),
                };
                div().relative().flex_1().min_w_0().child(shown).named(name)
            });
            let remove = icon_button(
                ("remove-row", at),
                "delete",
                cx.text("approvals.form.removeLineItem"),
            )
            .small()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.rows.remove(at);
                cx.emit(Changed);
                cx.notify();
            }))
            .named(format!("remove-row {}", at + 1));
            row().gap(px(6.)).children(cells).child(remove)
        });
        let rows: Vec<_> = rows.collect();
        let none = rows
            .is_empty()
            .then(|| quiet(cx.text("approvals.form.noLineItems"), cx));
        let total = self.total.map(|total| {
            let sum = money(total, self.currency.as_deref(), cx);
            div().font_weight(FontWeight::MEDIUM).child(cx.text_with(
                "approvals.preview.total",
                &[("amount", sum.as_ref().into())],
            ))
        });
        let add = Button::new("add-row")
            .outline()
            .small()
            .icon(symbol("add"))
            .label(cx.text("approvals.form.addLineItem"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.add(&Value::Null, window, cx);
                cx.emit(Changed);
            }))
            .named(format!("add-row {}", self.field.label));
        column()
            .gap(px(6.))
            .children(head)
            .children(rows)
            .children(none)
            .child(row().justify_between().child(add).children(total))
    }
}

/// A grid of choices: one in each line, or any number of them.
pub fn draw_grid(
    field: &Field,
    value: &Value,
    off: bool,
    change: impl Fn(Value, &mut App) + Clone + 'static,
    cx: &App,
) -> AnyElement {
    let paint = cx.paint();
    let several = field.r#type == "checkbox_grid";
    let known = value.as_object().cloned().unwrap_or_default();
    let head = field.grid_columns.iter().map(|one| {
        div()
            .flex_1()
            .flex()
            .justify_center()
            .text_size(px(12.))
            .text_color(paint.on_surface_variant)
            .child(one.label.clone())
    });
    let head = row()
        .gap(px(6.))
        .child(div().w(px(160.)).flex_none())
        .children(head);
    let lines = field.grid_rows.iter().map(|line| {
        let cells = field.grid_columns.iter().map(|choice| {
            let said = known.get(&line.label);
            let there: Vec<Value> = said.and_then(Value::as_array).cloned().unwrap_or_default();
            let on = if several {
                there.iter().any(|one| *one == choice.label)
            } else {
                said == Some(&Value::from(choice.label.clone()))
            };
            let name = format!("{}: {} {}", field.label, line.label, choice.label);
            let label = format!("{} \u{b7} {}", line.label, choice.label);
            let (known, change) = (known.clone(), change.clone());
            let (line, word) = (line.label.clone(), choice.label.clone());
            let act = move |on: &bool, _: &mut Window, cx: &mut App| {
                let mut next: Map<String, Value> = known.clone();
                let value = if several {
                    let mut there: Vec<_> =
                        there.iter().filter(|one| **one != word).cloned().collect();
                    if *on {
                        there.push(word.clone().into());
                    }
                    there.into()
                } else {
                    word.clone().into()
                };
                next.insert(line.clone(), value);
                change(next.into(), cx);
            };
            let id = SharedString::from(name.clone());
            let mark = if several {
                Checkbox::new(id)
                    .accessibility_label(label)
                    .checked(on)
                    .disabled(off)
                    .on_click(act)
                    .into_any_element()
            } else {
                Radio::new(id)
                    .accessibility_label(label)
                    .checked(on)
                    .disabled(off)
                    .on_click(act)
                    .into_any_element()
            };
            div()
                .relative()
                .flex_1()
                .flex()
                .justify_center()
                .child(mark)
                .named(name)
        });
        row()
            .gap(px(6.))
            .py(px(6.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(div().w(px(160.)).flex_none().child(line.label.clone()))
            .children(cells)
    });
    column().children([head]).children(lines).into_any_element()
}

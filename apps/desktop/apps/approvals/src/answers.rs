//! What a request says: the answers to its form, as they are read. Amounts, dates, people and departments are written
//! out; rows and grids are tables; files open in Drive.

use crate::{
    about::About,
    model::{Answers, Column, Field, Request, Schema},
    starters,
};
use gpui::{AnyElement, App, Div, FontWeight, SharedString, div, prelude::*, px};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Route, When, Words,
    drive::file_line,
    formatted::formatted,
    money::{money, number},
    open,
    parts::{column, quiet, row},
    people::person,
};

const NOTHING: &str = "\u{2014}";

/// The people whose names the answers need.
pub fn people(request: &Request) -> Vec<String> {
    let schema = request.form_schema.clone().unwrap_or_default();
    let asked = schema
        .fields()
        .into_iter()
        .filter(|field| field.r#type == "person");
    let answered = asked.filter_map(|field| {
        request
            .form_values
            .get(&field.id)?
            .as_str()
            .map(str::to_owned)
    });
    let cover = request
        .leave_cover
        .iter()
        .map(|cover| cover.delegate_user_id.clone());
    answered.chain(cover).collect()
}

pub fn draw(request: &Request, about: Option<&About>, cx: &App) -> Div {
    let Some(schema) = &request.form_schema else {
        // A request of a kind that is gone: what was said is still there, by the names of its fields.
        let lines = request.form_values.iter().map(|(name, value)| {
            let said = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            line(name.clone(), div().child(said), cx)
        });
        return column().gap(px(12.)).children(lines);
    };
    let reader = Reader {
        schema,
        answers: &request.form_values,
        request,
        about,
    };
    let lines = schema.fields().into_iter().map(|field| {
        let value = request.form_values.get(&field.id).unwrap_or(&Value::Null);
        line(field.label.clone(), reader.draw(&field, value, cx), cx)
    });
    column().gap(px(14.)).children(lines)
}

fn line(label: impl Into<SharedString>, value: impl IntoElement, cx: &App) -> Div {
    column().gap(px(3.)).child(quiet(label, cx)).child(value)
}

/// A date or a time as the person reads it. What is neither stays as it is.
pub fn local(kind: &str, value: &str, cx: &App) -> String {
    let date = (kind == "date").then(|| value.parse().ok()).flatten();
    let time = (kind == "time").then(|| value.parse().ok()).flatten();
    match (date, time) {
        (Some(date), _) => cx.clock().date_of(date),
        (_, Some(time)) => cx.clock().time_as(time),
        _ => value.to_owned(),
    }
}

/// The columns of rows whose template names none.
pub fn first_columns(cx: &App) -> Vec<Column> {
    let named = [
        ("description", "text", "lineDescription"),
        ("quantity", "number", "lineQty"),
        ("unitPrice", "currency", "lineUnitPrice"),
    ];
    let column = |(id, kind, label): (&str, &str, &str)| Column {
        id: id.into(),
        label: cx.text(&format!("approvals.form.{label}")).to_string(),
        r#type: kind.into(),
        required: true,
    };
    named.map(column).into()
}

/// The rows of a table's answer, however it was saved.
pub fn rows(value: &Value) -> &[Value] {
    let rows = value.as_array().or_else(|| value["rows"].as_array());
    rows.map_or(&[], Vec::as_slice)
}

/// A table with a line under its head. Columns that hold numbers stand on the right.
pub fn table(head: &[(String, bool)], rows: Vec<Vec<AnyElement>>, cx: &App) -> Div {
    let paint = cx.paint();
    let cell = |right: bool| {
        div()
            .flex_1()
            .min_w(px(70.))
            .px(px(10.))
            .py(px(7.))
            .when(right, |cell| cell.flex().justify_end())
    };
    let titles = head.iter().map(|(title, right)| {
        cell(*right)
            .font_weight(FontWeight::MEDIUM)
            .child(title.clone())
    });
    let last = rows.len().saturating_sub(1);
    let body = rows.into_iter().enumerate().map(|(at, cells)| {
        let cells = cells
            .into_iter()
            .zip(head)
            .map(|(value, (_, right))| cell(*right).child(value));
        row()
            .items_start()
            .when(at < last, |line| {
                line.border_b_1().border_color(paint.outline_variant)
            })
            .children(cells)
    });
    column()
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(8.))
        .overflow_hidden()
        .text_size(px(13.))
        .child(row().bg(paint.surface_container).children(titles))
        .children(body)
}

struct Reader<'a> {
    schema: &'a Schema,
    answers: &'a Answers,
    request: &'a Request,
    about: Option<&'a About>,
}
impl Reader<'_> {
    /// The currency of the form where a field names none of its own.
    fn currency(&self) -> Option<&str> {
        let chosen = self.schema.currency_field_id.as_ref();
        let chosen = chosen.and_then(|id| self.answers.get(id)?.as_str());
        chosen
            .filter(|code| !code.is_empty())
            .or(self.schema.default_currency.as_deref())
    }

    fn draw(&self, field: &Field, value: &Value, cx: &App) -> AnyElement {
        let kind = field.r#type.as_str();
        match (kind, value) {
            (_, Value::Null) => div().child(NOTHING).into_any_element(),
            (_, Value::String(text)) if text.is_empty() => div().child(NOTHING).into_any_element(),
            ("paragraph", Value::String(text)) if reference(text).is_none() => {
                formatted(text, cx).into_any_element()
            }
            ("person", Value::String(id)) => self.draw_person(id, cx),
            ("department", Value::String(id)) => {
                let known = self.about.and_then(|about| about.department(id));
                div()
                    .child(known.unwrap_or_else(|| id.clone()))
                    .into_any_element()
            }
            ("file" | "file_upload", _) => self.draw_files(value, cx),
            ("line_items", _) => self.draw_rows(field, value, cx),
            ("rating", Value::Number(given)) => {
                let most = field
                    .rating_max
                    .or(field.validation.max.map(|most| most as i64))
                    .unwrap_or(5);
                div().child(format!("{given} / {most}")).into_any_element()
            }
            (_, Value::String(text)) => match reference(text) {
                Some(id) => self.draw_reference(id, cx),
                None => {
                    let text = match kind {
                        "single_select" | "dropdown" | "multiple_choice" => {
                            starters::choice(&self.request.template_slug, &field.id, text, cx)
                        }
                        _ => local(kind, text, cx),
                    };
                    div().child(text).into_any_element()
                }
            },
            (_, Value::Bool(yes)) => div()
                .child(cx.text(if *yes {
                    "approvals.yes"
                } else {
                    "approvals.no"
                }))
                .into_any_element(),
            (_, Value::Number(given)) => {
                let given = given.as_f64().unwrap_or_default();
                let text = if kind == "currency" {
                    money(given, field.currency().or(self.currency()), cx)
                } else {
                    number(given, 6).into()
                };
                div().child(text).into_any_element()
            }
            (_, Value::Array(all)) => {
                let words = all
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|word| starters::choice(&self.request.template_slug, &field.id, word, cx));
                let words: Vec<_> = words.collect();
                let text = if words.is_empty() {
                    NOTHING.to_owned()
                } else {
                    words.join(", ")
                };
                div().child(text).into_any_element()
            }
            (_, Value::Object(parts)) => {
                if let Some(amount) = value["amount"].as_f64() {
                    let currency = value["currency"].as_str().or(self.currency());
                    return div().child(money(amount, currency, cx)).into_any_element();
                }
                let said = |value: &Value| match value {
                    Value::Array(all) => all
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", "),
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                };
                // A grid keeps the order of its lines, which the answer does not have.
                let lines = field.grid_rows.iter().map(|line| line.label.clone());
                let lines: Vec<_> = if field.grid_rows.is_empty() {
                    parts.keys().cloned().collect()
                } else {
                    lines.collect()
                };
                let lines = lines.into_iter().filter_map(|name| {
                    let words = said(parts.get(&name)?);
                    Some(
                        row()
                            .gap(px(8.))
                            .child(quiet(name, cx))
                            .child(div().child(words)),
                    )
                });
                column().gap(px(3.)).children(lines).into_any_element()
            }
        }
    }

    fn draw_person(&self, id: &str, cx: &App) -> AnyElement {
        let name = self.about.and_then(|about| about.person(id)).cloned();
        let name = name.unwrap_or_else(|| id.to_owned());
        row()
            .gap(px(6.))
            .child(person(id, name.clone(), None, 22., cx))
            .child(name)
            .into_any_element()
    }
    /// A link to another request says no more than that: opening it asks whether this person may read it.
    fn draw_reference(&self, id: &str, cx: &App) -> AnyElement {
        let route = Route::of(["approvals", id]);
        row()
            .child(
                file_line(
                    "reference",
                    "approval",
                    cx.text("approvals.detail.openReference"),
                    cx,
                )
                .on_click(move |_, window, cx| open(route.clone(), window, cx)),
            )
            .into_any_element()
    }
    fn draw_files(&self, value: &Value, cx: &App) -> AnyElement {
        let file = |value: &Value| {
            let id = value["driveFileId"].as_str().or(value.as_str())?.to_owned();
            let name = value["fileName"].as_str().map(str::to_owned);
            Some((id, name))
        };
        let files: Vec<_> = match value {
            Value::Array(all) => all.iter().filter_map(file).collect(),
            one => file(one).into_iter().collect(),
        };
        let lines = files.into_iter().enumerate().map(|(at, (id, name))| {
            let mut route = Route::of(["file", &id]);
            let mut label = name.unwrap_or_else(|| cx.text("approvals.detail.file").to_string());
            if let Some(version) = self.request.field_file_versions.get(&id) {
                route = route
                    .with("viewSnapshot", "1")
                    .with("docVersion", version.to_string());
                let badge =
                    cx.text_with("approvals.versionBadge", &[("version", (*version).into())]);
                label = format!("{label} \u{b7} {badge}");
            }
            row().child(
                file_line(("answer-file", at), "draft", label, cx)
                    .on_click(move |_, window, cx| open(route.clone(), window, cx)),
            )
        });
        column().gap(px(4.)).children(lines).into_any_element()
    }
    fn draw_rows(&self, field: &Field, value: &Value, cx: &App) -> AnyElement {
        let columns = match field.columns() {
            [] => first_columns(cx),
            columns => columns.to_vec(),
        };
        let currency = value["currency"]
            .as_str()
            .or(field.line_item_currency.as_deref())
            .or(self.currency());
        let numeric = |column: &Column| matches!(column.r#type.as_str(), "number" | "currency");
        let cell = |row: &Value, column: &Column| {
            let text: SharedString = match &row[&column.id] {
                Value::Number(given) if column.r#type == "currency" => {
                    money(given.as_f64().unwrap_or_default(), currency, cx)
                }
                Value::Number(given) => number(given.as_f64().unwrap_or_default(), 6).into(),
                Value::String(text) => local(&column.r#type, text, cx).into(),
                _ => "".into(),
            };
            div().child(text).into_any_element()
        };
        let lines: Vec<Vec<_>> = rows(value)
            .iter()
            .map(|row| columns.iter().map(|column| cell(row, column)).collect())
            .collect();
        if lines.is_empty() {
            return div().child(NOTHING).into_any_element();
        }
        let head: Vec<_> = columns
            .iter()
            .map(|column| (column.label.clone(), numeric(column)))
            .collect();
        let total = value["total"].as_f64().map(|total| {
            row()
                .justify_end()
                .px(px(10.))
                .font_weight(FontWeight::BOLD)
                .child(money(total, currency, cx))
        });
        column()
            .gap(px(6.))
            .child(table(&head, lines, cx))
            .children(total)
            .relative()
            .named(format!("rows {}", field.label))
            .into_any_element()
    }
}

/// The request a text answer points to: `#/approvals/` and an id, and nothing else.
fn reference(text: &str) -> Option<&str> {
    let id = text.strip_prefix("#/approvals/")?;
    let fits = id.len() == 36
        && id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-');
    fits.then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_is_a_link_and_nothing_else() {
        let id = "a9f3590f-2193-455c-9972-c72e3b21bf58";
        assert_eq!(reference(&format!("#/approvals/{id}")), Some(id));
        assert_eq!(reference(&format!("See #/approvals/{id}")), None);
        assert_eq!(reference("#/approvals/templates"), None);
    }
    #[test]
    fn rows_in_either_shape() {
        let bare = serde_json::json!([{ "a": 1 }]);
        let whole = serde_json::json!({ "rows": [{ "a": 1 }, { "a": 2 }], "total": 3 });
        assert_eq!(
            (
                rows(&bare).len(),
                rows(&whole).len(),
                rows(&Value::Null).len()
            ),
            (1, 2, 0)
        );
    }
}

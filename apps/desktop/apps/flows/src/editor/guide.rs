//! What the fields inside a value mean, for one who writes the value by hand.

use super::{Editor, fields::hint};
use crate::words;
use gpui::{Context, Div, div, prelude::*, px};
use ows_ui::{
    Paints, Words,
    parts::{column, row},
};
use serde_json::Value;

impl Editor {
    pub(super) fn record_help(
        &self,
        at: &str,
        path: Option<&str>,
        any: &Value,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let fields = any["properties"].as_object()?;
        let said: Vec<_> = fields
            .iter()
            .filter_map(|(key, field)| Some((key, field["description"].as_str()?)))
            .collect();
        if said.is_empty() {
            return None;
        }
        let name = format!("help {at}");
        let (head, open) = self.disclosure(&name, cx.text("flows.panel.fieldHelp"), cx);
        let lines = said.into_iter().filter(|_| open).map(|(key, own)| {
            let path = path.map(|path| format!("{path}.entry.{key}"));
            let label = words::label(path.as_deref(), key, cx);
            let text = words::of_input(path.as_deref(), "hint", own, cx);
            hint(format!("{label}: {text}"), cx)
        });
        let lines: Vec<_> = lines.collect();
        Some(column().gap(px(4.)).child(head).children(lines))
    }

    /// What the fields inside a JSON value are, for one who writes it by hand.
    pub(super) fn guide(
        &self,
        at: &str,
        path: Option<&str>,
        schema: &Value,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let path = path?;
        let variants = schema.get("anyOf").or(schema.get("oneOf"));
        if schema.get("items").is_none() && variants.is_none() {
            return None;
        }
        let mut entries = vec![];
        collect(schema, "", &mut entries);
        if entries.is_empty() {
            return None;
        }
        let name = format!("guide {at}");
        let (head, open) = self.disclosure(&name, cx.text("flows.panel.fieldGuide"), cx);
        let paint = cx.paint();
        let lines: Vec<_> = entries
            .into_iter()
            .filter(|_| open)
            .map(|(key, field)| {
                let path = format!("{path}.{key}");
                let last = key.rsplit('.').next().unwrap_or(&key);
                let label = words::of_input(Some(&path), "label", last, cx);
                let choices = words::choices(field).or_else(|| words::choices(&field["items"]));
                let choices = choices.map(|choices| {
                    let names = choices
                        .iter()
                        .map(|one| words::option(Some(&path), one, cx));
                    let names: Vec<_> = names.map(String::from).collect();
                    hint(names.join(" \u{b7} "), cx)
                });
                let said = hints_of(field, Some(&path))
                    .into_iter()
                    .map(|(part, own, path)| {
                        hint(words::of_input(path.as_deref(), part, &own, cx), cx)
                    });
                let said: Vec<_> = said.collect();
                column()
                    .gap(px(2.))
                    .child(
                        row().gap(px(6.)).text_size(px(12.)).child(label).child(
                            div()
                                .font_family("Menlo")
                                .text_color(paint.on_surface_variant)
                                .child(key.replace("item.", "")),
                        ),
                    )
                    .children(said)
                    .children(choices)
            })
            .collect();
        Some(column().gap(px(8.)).child(head).children(lines))
    }
}

/// What a schema says of a value, of its items and of theirs: which part of the words it is, and the English of it.
pub fn hints_of(schema: &Value, path: Option<&str>) -> Vec<(&'static str, String, Option<String>)> {
    let own = |schema: &Value| schema["description"].as_str().map(str::to_owned);
    let variants = schema["anyOf"].as_array().or(schema["oneOf"].as_array());
    let of_variant = || variants?.iter().find_map(own);
    let path = path.map(str::to_owned);
    let mut hints = vec![];
    if let Some(text) = own(schema).or_else(of_variant) {
        hints.push(("hint", text, path.clone()));
    }
    if let Some(text) = own(&schema["items"]) {
        hints.push(("itemHint", text, path.clone()));
    }
    if let Some(text) = own(&schema["items"]["items"]) {
        hints.push(("itemHint", text, path.map(|path| format!("{path}.item"))));
    }
    hints
}

/// The named fields inside a schema, with the path to each, through lists and through the shapes it may take.
fn collect<'a>(schema: &'a Value, before: &str, found: &mut Vec<(String, &'a Value)>) {
    let list = |key: &str| schema[key].as_array().into_iter().flatten();
    let shapes: Vec<_> = list("anyOf").chain(list("oneOf")).collect();
    let named = |schema: &'a Value| schema["properties"].as_object().into_iter().flatten();
    let named = named(schema).chain(shapes.iter().flat_map(|shape| named(shape)));
    for (key, field) in named {
        let name = format!("{before}{key}");
        if found.iter().any(|(known, _)| *known == name) {
            continue;
        }
        found.push((name.clone(), field));
        collect(field, &format!("{name}."), found);
    }
    for shape in std::iter::once(schema).chain(shapes) {
        if shape["items"].is_object() {
            collect(&shape["items"], &format!("{before}item."), found);
        }
    }
}

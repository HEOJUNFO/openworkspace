//! The words of the templates the workspace comes with. A copy of one keeps the English it was made in, so what still
//! is the original text is shown in the person's language. `texts/starters.json` holds the pairs, English and Chinese,
//! as `platform/core/src/approval-starters.zh-CN.ts` has them.

use crate::model::{Starter, Template};
use gpui::App;
use ows_api::Value;
use ows_ui::{Language, Words};
use std::{collections::HashMap, sync::LazyLock};

type Labels = HashMap<String, HashMap<String, (String, String)>>;
static LABELS: LazyLock<Labels> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../texts/starters.json"))
        .expect("the starters' words are JSON")
});

/// What a part of a starter says to this person. Changed words stay as they are.
pub fn say(slug: &str, part: &str, original: &str, cx: &App) -> String {
    if cx.language() == Language::Chinese {
        translated(slug, part, original)
    } else {
        original.to_owned()
    }
}

fn translated(slug: &str, part: &str, original: &str) -> String {
    let pair = |part: &str| LABELS.get(slug)?.get(part);
    let pairs = [pair(&format!("{part}.legacy")), pair(part)];
    let found = pairs
        .into_iter()
        .flatten()
        .find(|(english, _)| english == original);
    found.map_or(original, |(_, chinese)| chinese).to_owned()
}

/// A choice of a field. What is saved, and what a route compares, stays the original.
pub fn choice(slug: &str, field: &str, original: &str, cx: &App) -> String {
    if cx.language() != Language::Chinese {
        return original.to_owned();
    }
    translated_choice(slug, field, original)
}

fn translated_choice(slug: &str, field: &str, original: &str) -> String {
    let Some(labels) = LABELS.get(slug) else {
        return original.to_owned();
    };
    let choices = (0..).map_while(|at| labels.get(&format!("field.{field}.option.{at}")));
    let mut choices = choices.filter(|(english, _)| english == original);
    let found = choices.next();
    found.map_or(original, |(_, chinese)| chinese).to_owned()
}

impl Template {
    pub fn title(&self, cx: &App) -> String {
        say(&self.slug, "name", &self.name, cx)
    }
    pub fn about(&self, cx: &App) -> String {
        say(&self.slug, "description", &self.description, cx)
    }
    /// The form as this person reads it.
    pub fn form(&self, cx: &App) -> Value {
        let mut form = self.form_schema.clone();
        if cx.language() == Language::Chinese {
            translate_form(&self.slug, &mut form, false);
        }
        form
    }
}
impl Starter {
    pub fn title(&self, cx: &App) -> &str {
        self.says(&self.name, &self.name_zh, cx)
    }
    pub fn about(&self, cx: &App) -> &str {
        self.says(&self.description, &self.description_zh, cx)
    }
    fn says<'a>(&self, english: &'a str, chinese: &'a str, cx: &App) -> &'a str {
        if cx.language() == Language::Chinese {
            chinese
        } else {
            english
        }
    }
    /// The starter in the language of whoever begins with it: a new template is written in its author's language.
    pub fn localized(&self, cx: &App) -> Self {
        let mut starter = self.clone();
        if cx.language() == Language::Chinese {
            starter.name = self.name_zh.clone();
            starter.description = self.description_zh.clone();
            translate_form(&self.slug, &mut starter.form_schema, true);
            translate_nodes(&self.slug, &mut starter.chain_spec["nodes"]);
        }
        starter
    }
}

fn change(slug: &str, part: &str, text: &mut Value) {
    if let Some(original) = text.as_str() {
        *text = translated(slug, part, original).into();
    }
}

fn translate_form(slug: &str, form: &mut Value, choices: bool) {
    for field in form["fields"].as_array_mut().into_iter().flatten() {
        let id = field["id"].as_str().unwrap_or_default().to_owned();
        change(slug, &format!("field.{id}"), &mut field["label"]);
        for part in ["placeholder", "description"] {
            if let Some(text) = field.get_mut(part) {
                change(slug, &format!("field.{id}.{part}"), text);
            }
        }
        if let Some(columns) = field.get_mut("columns").and_then(Value::as_array_mut) {
            for column in columns {
                let name = column["id"].as_str().unwrap_or_default().to_owned();
                change(
                    slug,
                    &format!("field.{id}.column.{name}"),
                    &mut column["label"],
                );
            }
        }
        if choices && let Some(options) = field.get_mut("options").and_then(Value::as_array_mut) {
            for option in options {
                if let Some(original) = option.as_str() {
                    *option = translated_choice(slug, &id, original).into();
                }
            }
        }
    }
}

fn translate_nodes(slug: &str, nodes: &mut Value) {
    for node in nodes.as_array_mut().into_iter().flatten() {
        let id = node["id"].as_str().unwrap_or_default().to_owned();
        if let Some(label) = node.get_mut("label") {
            change(slug, &format!("node.{id}"), label);
        }
        if node["kind"] != "branch" {
            continue;
        }
        for branch in node["branches"].as_array_mut().into_iter().flatten() {
            let id = branch["id"].as_str().unwrap_or_default().to_owned();
            change(slug, &format!("branch.{id}"), &mut branch["label"]);
            translate_nodes(slug, &mut branch["steps"]);
        }
        translate_nodes(slug, &mut node["defaultSteps"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_still_the_original_is_translated() {
        assert_ne!(
            translated("simple-leave", "field.startDate", "Start date"),
            "Start date"
        );
        assert_eq!(
            translated("simple-leave", "field.startDate", "First day"),
            "First day"
        );
        assert_eq!(translated("no-starter", "name", "Name"), "Name");
        let choice = translated_choice("medical-supply-requisition", "urgency", "Emergency");
        assert_ne!(choice, "Emergency");
    }
}

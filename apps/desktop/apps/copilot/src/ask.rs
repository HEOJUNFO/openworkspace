//! What a run wants to do and may not without the person: what, with which words and to whom, and what it means. No
//! button is chosen beforehand and Enter agrees to nothing.

use crate::{
    drawn::{capability_title, strong},
    talk::Talk,
};
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::copilot::run_read::Ask;
use ows_ui::{
    Named, Paints, Words, open_link,
    parts::{column, quiet, row, symbol},
};
use serde_json::Value;

/// What a call is given, as lines to read: the words of the workspace's own ids say nothing to a person, so only what
/// is written for people is here. Lists and what is inside others is joined.
pub fn lines(input: &Value) -> Vec<(String, String)> {
    fn text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(value) => Some(value.to_string()),
            Value::Array(all) => {
                let all: Vec<_> = all.iter().filter_map(text).collect();
                (!all.is_empty()).then(|| all.join(", "))
            }
            Value::Object(fields) => {
                let fields: Vec<_> = fields.values().filter_map(text).collect();
                (!fields.is_empty()).then(|| fields.join(" \u{b7} "))
            }
            _ => None,
        }
    }
    let Value::Object(fields) = input else {
        return vec![];
    };
    let words = |name: &str| {
        let mut out = String::new();
        for letter in name.chars() {
            if letter.is_uppercase() {
                out.push(' ');
                out.extend(letter.to_lowercase());
            } else {
                out.push(if letter == '_' { ' ' } else { letter });
            }
        }
        out
    };
    let mut lines: Vec<_> = (fields.iter())
        .filter_map(|(name, value)| Some((words(name), text(value)?)))
        .filter(|(_, value)| !is_id(value))
        .collect();
    for (_, text) in &mut lines {
        if text.chars().count() > 600 {
            *text = text.chars().take(600).chain(['\u{2026}']).collect();
        }
    }
    lines.truncate(12);
    lines
}

/// Whether a value is an id of the workspace: a few letters, and a UUID.
fn is_id(value: &str) -> bool {
    let mut parts = value.rsplitn(6, '-').take(5);
    let lengths = [12, 4, 4, 4, 8];
    !value.contains(' ')
        && lengths.iter().all(|length| {
            let part = parts.next().unwrap_or_default();
            part.len() == *length && part.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

/// What the call means for others, in a sentence.
fn meaning(capability: &str, effect: &str) -> &'static str {
    match (capability, effect) {
        (_, "destructive") => "copilot.ask.destructive",
        ("organization.invitation.create", _) => "copilot.ask.invitation",
        (_, "write") => "copilot.ask.write",
        _ => "copilot.ask.external",
    }
}

/// The lines of what a call is given.
pub fn given(input: &Value, cx: &App) -> Option<AnyElement> {
    let lines = lines(input);
    let paint = cx.paint();
    (!lines.is_empty()).then(|| {
        column()
            .gap(px(4.))
            .p(px(10.))
            .rounded(px(6.))
            .bg(paint.surface_container)
            .text_size(px(13.))
            .children(lines.into_iter().map(|(name, value)| {
                row()
                    .items_start()
                    .gap(px(10.))
                    .child(quiet(name, cx).w(px(130.)).flex_none().pt(px(1.)))
                    .child(div().flex_1().min_w_0().child(value))
            }))
            .into_any_element()
    })
}

impl Talk {
    /// What the workspace itself says of the call and of the rule that asks, for whoever wants to know exactly.
    fn details(&self, ask: &Ask, cx: &mut Context<Self>) -> AnyElement {
        let open = self.open.contains(&ask.id);
        let id = ask.id.clone();
        let head = row()
            .id("ask-details")
            .relative()
            .gap(px(4.))
            .cursor_pointer()
            .child(symbol(if open {
                "keyboard_arrow_down"
            } else {
                "chevron_right"
            }))
            .child(quiet(cx.text("copilot.source.details"), cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.open.remove(&id) {
                    this.open.insert(id.clone());
                }
                cx.notify();
            }))
            .named("ask-details");
        let ids = ask.input.iter().filter_map(Value::as_object).flatten();
        let ids = ids.map(|(name, value)| match value {
            Value::String(text) => format!("{name}: {text}"),
            value => format!("{name}: {value}"),
        });
        let lines = [ask.question.clone(), ask.capability.clone()];
        column()
            .gap(px(4.))
            .child(head)
            .when(open, |details| {
                details.children(lines.into_iter().chain(ids).map(|line| quiet(line, cx)))
            })
            .into_any_element()
    }

    pub fn ask(&self, ask: &Ask, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let what = capability_title(&ask.capability, "", &ask.question, cx);
        let going = self.deciding.contains(&ask.id);
        let ask_destroys = ask.effect == "destructive";
        // `None` is the wish to change something first.
        let button =
            |id: &'static str, words: &str, allow: Option<bool>, cx: &mut Context<Self>| {
                let ask = ask.id.clone();
                let press = cx.listener(move |this, _, window, cx| match allow {
                    Some(allow) => this.decide(ask.clone(), allow, window, cx),
                    None => {
                        this.changing = Some(ask.clone());
                        cx.notify();
                        this.composer.update(cx, |one, cx| one.focus(window, cx));
                    }
                });
                let button = Button::new(id).label(cx.text(words)).disabled(going);
                let danger = allow == Some(true) && ask_destroys;
                let button = if danger {
                    button.danger()
                } else {
                    button.outline()
                };
                button.on_click(press).named(id)
            };
        let link = ask.link.clone();
        let link = link.unwrap_or_else(|| format!("#/requests/{}", ask.id));
        column()
            .relative()
            .gap(px(10.))
            .p(px(16.))
            .border_1()
            .border_color(paint.warning)
            .rounded(px(10.))
            .child(
                row()
                    .gap(px(8.))
                    .child(symbol("approval").size(px(18.)).text_color(paint.warning))
                    .child(strong(cx.text("copilot.ask.title"))),
            )
            .child(div().text_size(px(15.)).child(what))
            .children(ask.input.as_ref().and_then(|input| given(input, cx)))
            .child(quiet(cx.text(meaning(&ask.capability, &ask.effect)), cx))
            .child(self.details(ask, cx))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(button("deny", "copilot.ask.deny", Some(false), cx))
                    .child(button("change", "copilot.ask.change", None, cx))
                    .child(button("allow", "copilot.ask.allow", Some(true), cx))
                    .child(
                        Button::new("ask-open")
                            .link()
                            .label(cx.text("copilot.ask.open"))
                            .on_click(move |_, window, cx| open_link(&link, window, cx))
                            .named("ask-open"),
                    ),
            )
            .child(quiet(cx.text("copilot.ask.elsewhere"), cx))
            .named("ask")
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::lines;
    use serde_json::json;

    #[test]
    fn what_a_call_is_given_is_read_as_lines() {
        let given = json!({"to": ["ada@example.com", "lin@example.com"], "sendAt": 5, "note": "", "body": {"text": "Hi"}});
        assert!(super::is_id("l-e31977e8-1ca8-4776-8526-c8889b650440"));
        assert!(!super::is_id("Plans 2026-04-05"));
        let mut lines = lines(&given);
        lines.sort();
        let expected = [
            ("body", "Hi"),
            ("send at", "5"),
            ("to", "ada@example.com, lin@example.com"),
        ];
        assert_eq!(
            lines,
            expected.map(|(name, value)| (name.into(), value.into()))
        );
    }
}

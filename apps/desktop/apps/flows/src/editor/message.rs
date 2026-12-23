//! The step that sends a message. Whom it reaches and what it says are kept here until its author has seen them for
//! every destination; only then are they the step's.

use super::{
    Editor, Fact,
    fields::{hint, labeled, of_reference, wrong},
    text::{Kind, Line},
};
use crate::{
    model::{
        expression::{Part, Piece, Reference, is_expression, pieces},
        schedule,
    },
    words,
};
use gpui::{Context, Div, FontWeight, Role, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{avatar, column, icon_button, row, symbol},
};
use serde_json::{Value, json};
use std::collections::HashMap;

const PREVIEW: &str = "chat.flowmessage.preview";
const SEARCH: &str = "chat.recipient.search";
/// The search field's text, which the definition has no place for.
const QUERY: &str = "recipient";

pub struct Draft {
    /// The inputs of the step, and what they said when this began.
    at: String,
    saved: Value,
    recipients: Vec<Value>,
    text: Value,
    example: Value,
    names: HashMap<String, SharedString>,
    /// Whether the flow is its owner's alone. A shared one names its recipients.
    personal: bool,
    preview: Option<(Value, Value)>,
    problem: Option<SharedString>,
    busy: bool,
}

/// The id of a recipient: the person's own account is a target, everyone else an id.
fn id(recipient: &Value) -> &str {
    let key = if recipient["kind"] == "me" {
        "target"
    } else {
        "id"
    };
    recipient[key].as_str().unwrap_or_default()
}

/// A value with its variables taken from the example: `input` is what the flow starts with, and `steps` what the
/// steps before gave.
fn resolved(value: &Value, example: &Value) -> Option<Value> {
    let read = |reference: &Reference| {
        let whole = match reference.variable.as_str() {
            "workflow" => json!({ "input": example["input"] }),
            "context" => example["steps"].clone(),
            name => example[name].clone(),
        };
        let mut found = &whole;
        for part in &reference.path {
            found = match part {
                Part::Name(name) => found.get(name)?,
                Part::At(at) => found.get(at)?,
            };
        }
        Some(found.clone())
    };
    let pieces = pieces(value)?;
    if let [Piece::Variable(only)] = &pieces[..] {
        return read(only);
    }
    let mut text = String::new();
    for piece in &pieces {
        match piece {
            Piece::Words(words) => text.push_str(words),
            Piece::Variable(reference) => match read(reference)? {
                Value::String(words) => text.push_str(&words),
                other => text.push_str(&other.to_string()),
            },
        }
    }
    Some(text.into())
}

impl Draft {
    fn selection(&self) -> Value {
        json!([self.recipients, self.text, self.example])
    }
    fn is_open(&self) -> bool {
        let text = self.text.as_str().is_some_and(is_expression);
        text || self.recipients.iter().any(|one| is_expression(id(one)))
    }
}

impl Editor {
    /// The conversation a message flow starts in, which its answers may go back to.
    fn from(&self) -> Option<String> {
        let event = schedule::event(&self.definition)?;
        if !matches!(event, "chat.message.created" | "chat.forwardrule.message") {
            return None;
        }
        let from = self.at("/schedule/on/one/with/data/conversation");
        from.as_str().map(str::to_owned)
    }

    fn previewed(&self, recipients: &Value, text: &str) -> Value {
        let mut ask = json!({ "flow": self.id, "recipients": recipients, "text": text });
        if let Some(from) = self.from() {
            ask["from"] = from.into();
        }
        ask
    }

    /// Begins with what the step says, and asks for the names of its recipients. That sends nothing.
    fn begin_message(&mut self, base: &str, cx: &mut Context<Self>) {
        let saved = self.at(base);
        let recipients = saved["recipients"].as_array().cloned().unwrap_or_default();
        let text = match &saved["text"] {
            Value::Null => "".into(),
            text => text.clone(),
        };
        let fixed = recipients.iter().filter(|one| !is_expression(id(one)));
        let ask = self.previewed(&fixed.cloned().collect::<Vec<_>>().into(), "");
        self.message = Some(Draft {
            at: base.to_owned(),
            saved,
            recipients,
            text,
            example: json!({ "input": {}, "steps": {} }),
            names: HashMap::new(),
            personal: false,
            preview: None,
            problem: None,
            busy: false,
        });
        cx.work(
            move |api| api.call_value(PREVIEW, &ask),
            |this, answer, cx| {
                let (Some(draft), Ok(answer)) = (&mut this.message, answer) else {
                    return;
                };
                draft.personal = answer["personal"] == true;
                for one in answer["destinations"].as_array().into_iter().flatten() {
                    let name = one["name"].as_str().unwrap_or_default().to_owned();
                    draft
                        .names
                        .insert(one["recipient"].to_string(), name.into());
                }
                cx.notify();
            },
        );
    }

    fn add_recipient(&mut self, one: Value, name: Option<String>, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.message else {
            return;
        };
        if let Some(name) = name {
            draft.names.insert(one.to_string(), name.into());
        }
        if !draft.recipients.contains(&one) {
            draft.recipients.push(one);
        }
        self.manual.remove(QUERY);
        cx.notify();
    }

    fn preview_message(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = &self.message else { return };
        let words = resolved(&draft.text, &draft.example);
        let words = words.as_ref().and_then(Value::as_str);
        let words = words
            .filter(|words| !words.trim().is_empty())
            .map(str::to_owned);
        let recipients = draft.recipients.iter().map(|one| {
            if one["kind"] == "me" {
                return Some(one.clone());
            }
            let id = resolved(&one["id"], &draft.example)?;
            id.is_string()
                .then(|| json!({ "kind": one["kind"], "id": id }))
        });
        let recipients: Option<Vec<Value>> = recipients.collect();
        let ask = words
            .zip(recipients)
            .map(|(words, recipients)| self.previewed(&recipients.into(), &words));
        let unready = cx.text("flows.chatMessage.exampleError");
        let Some(draft) = &mut self.message else {
            return;
        };
        draft.preview = None;
        draft.problem = None;
        let Some(ask) = ask else {
            draft.problem = Some(unready);
            return cx.notify();
        };
        draft.busy = true;
        let selection = draft.selection();
        cx.work(
            move |api| api.call_value(PREVIEW, &ask),
            move |this, answer, cx| {
                let problem = answer.as_ref().err().map(|error| cx.problem(error));
                let Some(draft) = &mut this.message else {
                    return;
                };
                draft.busy = false;
                draft.problem = problem;
                if let Ok(answer) = answer {
                    draft.personal = answer["personal"] == true;
                    draft.preview = Some((selection, answer));
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    pub(super) fn chat_send(
        &mut self,
        base: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let saved = self.at(base);
        let known = self.message.as_ref();
        if !known.is_some_and(|draft| draft.at == base && draft.saved == saved) {
            self.begin_message(base, cx);
        }
        let Some(draft) = &self.message else {
            return div();
        };
        let editable = self.is_editable();
        let (text, open) = (draft.text.clone(), draft.is_open());
        let example = draft.example.clone();
        let (busy, none) = (draft.busy, draft.recipients.is_empty());
        let problem = draft.problem.clone();
        let selection = draft.selection();
        let preview = draft.preview.as_ref();
        let preview = preview
            .filter(|(of, _)| *of == selection)
            .map(|(_, it)| it.clone());
        let recipients = self.recipients(window, cx);
        let words = json!({ "type": "string" });
        let said = self.words_of(
            "message-text",
            text,
            &words,
            None,
            |this, value, cx| {
                if let Some(draft) = &mut this.message {
                    draft.text = value.unwrap_or_else(|| "".into());
                }
                cx.notify();
            },
            window,
            cx,
        );
        let member = self.variable("member", &words, true, cx, |this, one, _, cx| {
            let one = json!({ "kind": "member", "id": of_reference(&one) });
            this.add_recipient(one, None, cx);
        });
        let member =
            member.map(|member| labeled(cx.text("flows.chatMessage.memberField"), member, cx));
        let example = open.then(|| {
            let typed = self.typed(
                Line::new("message-example", Kind::Json, example),
                |this, value, cx| {
                    if let (Some(draft), Some(value)) = (&mut this.message, value) {
                        draft.example = value;
                    }
                    cx.notify();
                },
                window,
                cx,
            );
            labeled(cx.text("flows.chatMessage.example"), typed, cx)
        });
        let ask = Button::new("preview-message")
            .outline()
            .loading(busy)
            .disabled(busy || none)
            .label(cx.text("flows.chatMessage.preview"))
            .on_click(cx.listener(|this, _, _, cx| this.preview_message(cx)));
        let shown = preview.map(|preview| self.preview_card(&preview, cx));
        column()
            .w_full()
            .gap(px(16.))
            .child(labeled(
                cx.text("flows.chatMessage.recipients"),
                recipients,
                cx,
            ))
            .children(member)
            .child(labeled(cx.text("flows.chatMessage.text"), said, cx))
            .children(example)
            .children(editable.then(|| row().child(ask.named("preview-message"))))
            .children(problem.map(|problem| wrong(problem, cx)))
            .children(shown)
    }

    /// Those chosen, and a field that finds others by the start of their name.
    fn recipients(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(draft) = &self.message else {
            return div();
        };
        let paint = cx.paint();
        let editable = self.is_editable();
        let (chosen, shared) = (draft.recipients.clone(), !draft.personal);
        let named = chosen.iter().map(|one| {
            let known = draft.names.get(&one.to_string()).cloned();
            let written = id(one);
            let name = known.unwrap_or_else(|| match pieces(&written.into()).as_deref() {
                Some([Piece::Variable(reference)]) => words::chip(reference, cx),
                _ if one["kind"] == "me" => cx.text("workspace.recipients.me"),
                _ => written.to_owned().into(),
            });
            (one.clone(), name)
        });
        let named: Vec<(Value, SharedString)> = named.collect();
        let mut form = column().w_full().gap(px(8.));
        let mut chips = row().flex_wrap().gap(px(6.));
        for (at, (one, name)) in named.into_iter().enumerate() {
            let words = [("name", name.clone().into())];
            let label = cx.text_with("workspace.recipients.remove", &words);
            let drop = icon_button(SharedString::from(format!("without {at}")), "close", label);
            let drop = drop.on_click(cx.listener(move |this, _, _, cx| {
                if let Some(draft) = &mut this.message {
                    draft.recipients.retain(|other| *other != one);
                }
                cx.notify();
            }));
            chips = chips.child(
                row()
                    .gap(px(4.))
                    .pl(px(10.))
                    .rounded(px(14.))
                    .bg(paint.secondary_container)
                    .text_color(paint.on_secondary_container)
                    .child(name)
                    .children(editable.then_some(drop)),
            );
        }
        form = form.child(chips);
        if !editable {
            return form;
        }
        let query = self.manual.get(QUERY).cloned().unwrap_or_default();
        let line = Line::new(QUERY, Kind::Plain, query.clone().into())
            .hint(cx.text("workspace.recipients.inside"));
        form = form.child(self.plain(line, window, cx, |this, text, cx| {
            this.manual.insert(QUERY.to_owned(), text);
            cx.notify();
        }));
        if query.trim().is_empty() {
            return form;
        }
        let mut ask = json!({
            "query": query.trim(),
            "purpose": "flow",
            "limit": 8,
            "meName": cx.text("workspace.recipients.me").to_string(),
        });
        if shared {
            ask["shared"] = true.into();
        }
        if let Some(from) = self.from() {
            ask["from"] = from.into();
        }
        let found = match self.fact(SEARCH, ask, cx) {
            Fact::Waiting => return form.child(hint(cx.text("flows.loading"), cx)),
            Fact::Failed => {
                return form.child(wrong(cx.text("workspace.recipients.failed"), cx));
            }
            Fact::Ready(found) => found,
        };
        let results = found["results"].as_array().into_iter().flatten();
        let results = results.filter(|one| one["unavailable"].is_null());
        let results = results.map(|one| {
            let name = one["name"].as_str().unwrap_or_default().to_owned();
            let detail = one["detail"].as_str().unwrap_or_default().to_owned();
            let kind = one["kind"].as_str().unwrap_or_default().to_owned();
            let mut next = json!({ "kind": kind });
            if let Some(id) = one["id"].as_str() {
                next[if kind == "me" { "target" } else { "id" }] = id.into();
            }
            (next, name, detail)
        });
        let results: Vec<_> = results
            .filter(|(next, _, _)| !chosen.contains(next))
            .collect();
        if results.is_empty() {
            return form.child(hint(cx.text("workspace.recipients.none"), cx));
        }
        let mut list = column()
            .w_full()
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .overflow_hidden();
        for (next, name, detail) in results {
            let id = SharedString::from(format!("recipient {name}"));
            let of_person = matches!(
                next["kind"].as_str(),
                Some("member" | "me" | "outsidePerson")
            );
            let mark = match of_person {
                true => avatar(name.clone(), None::<String>, 24.).into_any_element(),
                false => symbol("group").size(px(20.)).into_any_element(),
            };
            let given = name.clone();
            let line = row()
                .id(id.clone())
                .role(Role::Button)
                .aria_label(id.clone())
                .relative()
                .gap(px(10.))
                .px(px(10.))
                .py(px(6.))
                .cursor_pointer()
                .hover(|line| line.bg(paint.surface_hover))
                .child(mark)
                .child(
                    column()
                        .min_w_0()
                        .child(div().truncate().child(name))
                        .child(hint(detail, cx)),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.add_recipient(next.clone(), Some(given.clone()), cx);
                }))
                .named(id);
            list = list.child(line);
        }
        form.child(list)
    }

    /// The message as each destination gets it, and the button that makes it the step's.
    fn preview_card(&mut self, preview: &Value, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let destinations = preview["destinations"].as_array().cloned();
        let destinations = destinations.unwrap_or_default();
        let ready =
            !destinations.is_empty() && destinations.iter().all(|one| one["reason"].is_null());
        let lines = destinations.iter().map(|one| {
            let text = match one["reason"].as_str() {
                Some("sharedFlow") => cx.text("flows.chatMessage.shared"),
                Some(_) => cx.text("flows.chatMessage.unavailable"),
                None => one["text"].as_str().unwrap_or_default().to_owned().into(),
            };
            let name = one["name"].as_str().unwrap_or_default().to_owned();
            column()
                .gap(px(2.))
                .child(div().font_weight(FontWeight::MEDIUM).child(name))
                .child(div().child(text))
        });
        let lines: Vec<Div> = lines.collect();
        let apply = Button::new("apply-message")
            .primary()
            .disabled(!ready)
            .label(cx.text("flows.chatMessage.apply"))
            .on_click(cx.listener(|this, _, _, cx| {
                let Some(draft) = &mut this.message else {
                    return;
                };
                let next = json!({ "recipients": draft.recipients, "text": draft.text });
                draft.saved = next.clone();
                let at = draft.at.clone();
                this.put(&at, Some(next), cx);
            }));
        column()
            .w_full()
            .gap(px(12.))
            .p(px(12.))
            .rounded(px(10.))
            .bg(paint.surface_container)
            .children(lines)
            .child(row().child(apply.named("apply-message")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_read_with_the_values_of_the_example() {
        let example = json!({ "input": { "who": "Ada" }, "steps": { "find": { "count": 3 } } });
        let read = |text: &str| resolved(&text.into(), &example);
        assert_eq!(read("Hello"), Some("Hello".into()));
        assert_eq!(read("${ $context.find.count }"), Some(3.into()));
        let both = "${ \"\\($workflow.input.who) found \\($context.find.count)\" }";
        assert_eq!(read(both), Some("Ada found 3".into()));
        assert_eq!(read("${ $context.other.count }"), None);
    }
}

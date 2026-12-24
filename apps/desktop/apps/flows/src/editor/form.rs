//! What the panels are made of, whatever stands in them: a label over its control, hints and problems, a choice, a line
//! that folds, and the two ways a value is read.

use super::Editor;
use crate::{
    choose::{Offer, choose},
    model::expression::{Reference, body, is_expression},
};
use gpui::{App, Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, quiet, row, symbol},
    pick::choice_button,
};
use serde_json::Value;
use std::rc::Rc;

/// More choices than this are searched in a dialog.
const IN_A_MENU: usize = 12;

/// A label over a control, as every field of the panel has it.
pub fn labeled(label: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    column()
        .w_full()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(cx.paint().on_surface)
                .child(label.into()),
        )
        .child(control)
}
pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    quiet(text.into(), cx).w_full().text_size(px(12.))
}
pub fn wrong(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .text_size(px(12.))
        .text_color(cx.paint().error)
        .child(text.into())
}
/// A plain button in the flow of a form.
pub fn link(
    name: impl Into<SharedString>,
    icon: &'static str,
    label: impl Into<SharedString>,
) -> Button {
    Button::new(name.into())
        .ghost()
        .small()
        .icon(symbol(icon).size(px(16.)))
        .label(label.into())
}

/// The variable a value is, where it is nothing else.
pub fn reference(value: &Value) -> Option<Reference> {
    let text = value.as_str().filter(|text| is_expression(text))?;
    Reference::read(body(text))
}
pub fn of_reference(reference: &Reference) -> Value {
    crate::model::expression::written(&reference.written()).into()
}
/// The items of a list, or none yet. Nothing where the value is something else.
pub fn listed(value: &Value) -> Option<Vec<Value>> {
    match value {
        Value::Null => Some(vec![]),
        Value::Array(items) => Some(items.clone()),
        _ => None,
    }
}

impl Editor {
    /// The first error the checks found in a place of the definition.
    pub(super) fn problem_at(&self, pointer: &str, cx: &App) -> Option<Div> {
        let inside = format!("{pointer}/");
        let found = self.findings.iter().flatten().find(|finding| {
            finding.error && (finding.pointer == pointer || finding.pointer.starts_with(&inside))
        })?;
        Some(wrong(format!("{} {}", found.message, found.fix), cx).named("problem"))
    }

    /// A choice among a few in a menu, or among many in a dialog that is searched.
    pub(super) fn select(
        &self,
        name: impl Into<SharedString>,
        options: Vec<(String, SharedString)>,
        current: &str,
        cx: &mut Context<Self>,
        chosen: impl Fn(&mut Self, String, &mut Window, &mut Context<Self>) + 'static,
    ) -> Div {
        let name = name.into();
        let label = options
            .iter()
            .find(|(value, _)| value == current)
            .map_or_else(|| cx.text("flows.panel.choose"), |(_, label)| label.clone());
        if !self.is_editable() {
            return div().child(label);
        }
        let view = cx.entity();
        let chosen = Rc::new(chosen);
        let chosen = move |value: String, window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| chosen(this, value, window, cx));
        };
        if options.len() <= IN_A_MENU {
            let known = options.iter().any(|(value, _)| value == current);
            let mut options = options;
            if !known {
                options.insert(0, (current.to_owned(), label.clone()));
            }
            // Nothing to choose from: there is nothing, or it is still being read.
            if options.len() < 2 && label == cx.text("flows.panel.choose") {
                let empty = Button::new(name).outline().disabled(true).label(label);
                return div().child(empty.dropdown_caret(true));
            }
            return div().child(choice_button(name, &current.to_owned(), options, chosen));
        }
        let offers = options;
        div()
            .relative()
            .max_w_full()
            .child(
                Button::new(name.clone())
                    .outline()
                    .max_w_full()
                    .label(label)
                    .dropdown_caret(true)
                    .on_click(move |_, window, cx| {
                        let offers = offers
                            .iter()
                            .map(|(value, label)| Offer::new(value, label.clone()))
                            .collect();
                        let title = cx.text("flows.panel.choose");
                        let hint = cx.text("flows.choose.search");
                        choose(title, hint, offers, chosen.clone(), window, cx);
                    }),
            )
            .named(name)
    }

    /// A line that opens and closes what stands under it.
    pub(super) fn disclosure(
        &self,
        name: &str,
        label: SharedString,
        cx: &mut Context<Self>,
    ) -> (Div, bool) {
        let open = self.manual.contains_key(name);
        let id = SharedString::from(name.to_owned());
        let icon = if open {
            "keyboard_arrow_up"
        } else {
            "keyboard_arrow_down"
        };
        let key = name.to_owned();
        let button = link(id.clone(), icon, label).on_click(cx.listener(move |this, _, _, cx| {
            if this.manual.remove(&key).is_none() {
                this.manual.insert(key.clone(), String::new());
            }
            cx.notify();
        }));
        (row().child(button.named(id)), open)
    }
}

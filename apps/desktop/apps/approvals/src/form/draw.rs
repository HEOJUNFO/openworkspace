//! The answer to each kind of field, as it is asked for.

use super::{Control, Form, files_of};
use crate::{lines::draw_grid, model::Field, starters};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable, button::Button, checkbox::Checkbox, date_picker::DatePicker,
    input::Input, radio::Radio, rating::Rating,
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    money::number,
    parts::{column, icon_button, pointed, quiet, row, symbol},
    pick::choice_button,
};

impl Form {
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
                pointed(stars, name).into_any_element()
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
                pointed(tick, name).into_any_element()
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
}

impl Form {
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
            pointed(radio, name).into_any_element()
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
            pointed(tick, name).into_any_element()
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
        choices.extend(
            about
                .departments
                .iter()
                .map(|one| (one.id.clone(), SharedString::from(one.path().to_owned()))),
        );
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

    pub(super) fn draw_field(&self, field: &Field, cx: &mut Context<Self>) -> Div {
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

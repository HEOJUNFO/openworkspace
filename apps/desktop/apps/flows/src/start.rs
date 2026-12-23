//! What a flow asks for before it runs.

use crate::{
    draw::typed,
    flow::{Flow, Plain},
};
use gpui::{
    App, Context, Div, Entity, Render, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::input::InputState;
use ows_api::automation::FlowRun;
use ows_ui::{
    Calls, Paints, Route, Words, open,
    parts::{Ask, column, field, quiet},
    pick::choice_button,
};
use serde_json::{Map, Value, json};

/// Asks for the values a flow wants and runs it, or runs it at once where it wants none.
pub fn run(flow: &Flow, window: &mut Window, cx: &mut App) {
    let schema = flow
        .definition
        .pointer("/input/schema/document")
        .cloned()
        .unwrap_or_default();
    let fields = Fields::new(&schema, window, cx);
    let id = flow.id.clone();
    let form = cx.new(|_| Starting {
        id,
        fields,
        busy: false,
        problem: None,
    });
    let title = cx.text_with("flows.mine.run", &[("name", (&flow.name).into())]);
    let shown = form.clone();
    Ask::new(title, cx.text("flows.mine.runNow")).open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
            false
        },
        window,
        cx,
    );
}

/// The values a flow that a person starts asks for.
pub struct Fields(Vec<Asked>);
struct Asked {
    name: String,
    kind: String,
    hint: Option<String>,
    required: bool,
    input: Entity<InputState>,
}
impl Asked {
    fn control(&self, cx: &App) -> Div {
        let name = format!("value {}", self.name);
        if self.kind != "boolean" {
            return typed(&name, &self.input);
        }
        let options = vec![
            (SharedString::default(), "\u{2014}".into()),
            ("true".into(), cx.text("flows.panel.yes")),
            ("false".into(), cx.text("flows.panel.no")),
        ];
        let input = self.input.clone();
        let chosen = move |value: SharedString, window: &mut Window, cx: &mut App| {
            input.update(cx, |input, cx| input.set_value(value, window, cx));
            window.refresh();
        };
        let current = self.input.read(cx).value();
        div().child(choice_button(
            SharedString::from(name),
            &current,
            options,
            chosen,
        ))
    }
}
impl Fields {
    pub fn new(schema: &Value, window: &mut Window, cx: &mut App) -> Self {
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        let fields = schema["properties"].as_object().into_iter().flatten();
        Self(
            fields
                .map(|(name, field)| Asked {
                    name: name.clone(),
                    kind: field["type"].as_str().unwrap_or("string").to_owned(),
                    hint: field["description"].as_str().map(str::to_owned),
                    required: required.iter().any(|one| one == name),
                    input: cx.new(|cx| InputState::new(window, cx)),
                })
                .collect(),
        )
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Draws the view again as the values change.
    pub fn follow<V: 'static>(&self, cx: &mut Context<V>) -> Vec<Subscription> {
        let inputs = self.0.iter();
        inputs
            .map(|asked| cx.observe(&asked.input, |_, _, cx| cx.notify()))
            .collect()
    }
    pub fn values(&self, cx: &App) -> Value {
        let mut values = Map::new();
        for field in &self.0 {
            let text = field.input.read(cx).value().trim().to_owned();
            if text.is_empty() {
                continue;
            }
            let value = match field.kind.as_str() {
                "number" | "integer" => serde_json::from_str::<serde_json::Number>(&text)
                    .map_or(Value::String(text), Value::Number),
                "boolean" => Value::Bool(text == "true"),
                _ => Value::String(text),
            };
            values.insert(field.name.clone(), value);
        }
        Value::Object(values)
    }
    pub fn draw(&self, cx: &App) -> Div {
        column().gap(px(12.)).children(self.0.iter().map(|asked| {
            let mark = if asked.required { " *" } else { "" };
            field(
                format!("{}{mark}", asked.name),
                column()
                    .gap(px(4.))
                    .children(
                        asked
                            .hint
                            .clone()
                            .map(|hint| quiet(hint, cx).text_size(px(12.))),
                    )
                    .child(asked.control(cx)),
                cx,
            )
        }))
    }
}

struct Starting {
    id: String,
    fields: Fields,
    busy: bool,
    problem: Option<SharedString>,
}
impl Starting {
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let input = json!({ "id": self.id, "mode": "live", "input": self.fields.values(cx) });
        cx.call_in::<Plain<FlowRun>>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(started) => {
                    gpui_component::WindowExt::close_dialog(window, cx);
                    let run = started["run"].as_str().unwrap_or_default();
                    open(Route::of(["flows", "r", run]), window, cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }
}
impl Render for Starting {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        column()
            .gap(px(12.))
            .child(self.fields.draw(cx))
            .when(self.fields.is_empty(), |form| {
                form.child(cx.text("flows.starter.manualLine"))
            })
            .children(
                self.problem
                    .clone()
                    .map(|problem| div().text_color(paint.error).child(problem)),
            )
    }
}

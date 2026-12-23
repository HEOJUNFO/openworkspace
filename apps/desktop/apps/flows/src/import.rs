//! A flow made from an Open Workflow document: a file that is chosen, or its content.

use crate::{draw::typed, flow::Plain};
use gpui::{App, Context, Entity, Render, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    WindowExt,
    button::Button,
    input::{InputState, Textarea, TextareaState},
};
use ows_api::automation::FlowImport;
use ows_ui::{
    Calls, Named, Paints, Route, Words, open,
    parts::{Ask, column, field, quiet, row, symbol},
};
use serde_json::json;

/// What an import asks for: a file or its content, and a name.
struct Import {
    content: Entity<TextareaState>,
    name: Entity<InputState>,
    file: Option<SharedString>,
    problem: Option<SharedString>,
    busy: bool,
}
impl Render for Import {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        column()
            .gap(px(12.))
            .child(quiet(cx.text("flows.import.lead"), cx))
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        Button::new("import-file")
                            .outline()
                            .icon(symbol("attach_file"))
                            .label(cx.text("flows.import.file"))
                            .on_click(cx.listener(|_, _, window, cx| {
                                ows_ui::files::choose(false, window, cx, Self::read);
                            }))
                            .named("import-file"),
                    )
                    .children(self.file.clone().map(|file| div().truncate().child(file))),
            )
            .child(field(
                cx.text("flows.import.content"),
                div()
                    .relative()
                    .child(Textarea::new(&self.content))
                    .named("import-content"),
                cx,
            ))
            .child(field(
                cx.text("flows.import.name"),
                typed("import-name", &self.name),
                cx,
            ))
            .children(
                self.problem
                    .clone()
                    .map(|problem| div().text_color(paint.error).child(problem)),
            )
    }
}
impl Import {
    fn read(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let name = path.file_name().unwrap_or_default();
                self.file = Some(name.to_string_lossy().into_owned().into());
                self.problem = None;
                self.content
                    .update(cx, |content, cx| content.set_value(text, window, cx));
            }
            Err(error) => self.problem = Some(error.to_string().into()),
        }
        cx.notify();
    }
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let content = self.content.read(cx).value().to_string();
        if content.trim().is_empty() || self.busy {
            return;
        }
        self.busy = true;
        let mut input = json!({ "content": content, "format": "auto" });
        let name = self.name.read(cx).value().trim().to_owned();
        if !name.is_empty() {
            input["name"] = name.into();
        }
        cx.call_in::<Plain<FlowImport>>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    window.close_dialog(cx);
                    let id = answer["flow"]["id"].as_str().unwrap_or_default();
                    open(Route::of(["flows", "f", id]), window, cx);
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }
}
pub fn ask(window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| {
        let (content, name) = (
            cx.text("flows.import.contentPlaceholder"),
            cx.text("flows.import.namePlaceholder"),
        );
        Import {
            content: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .placeholder(content)
                    .auto_grow(6, 12)
            }),
            name: cx.new(|cx| InputState::new(window, cx).placeholder(name)),
            file: None,
            problem: None,
            busy: false,
        }
    });
    let shown = form.clone();
    Ask::new(
        cx.text("flows.import.title"),
        cx.text("flows.import.submit"),
    )
    .width(600.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
            false
        },
        window,
        cx,
    );
}

//! What stands beside the chart about the flow as a whole: its versions, what the agent decided about it, and the
//! document it can be taken away as.

use super::{
    Editor,
    fields::{hint, wrong},
};
use crate::{
    draw::{code, pill},
    flow,
};
use gpui::{
    App, AppContext, ClipboardItem, Context, Div, Entity, FontWeight, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::automation::{
    FlowExport, FlowExportInput, FlowRevisionList, FlowRevisionListInput, JudgmentList,
    flow_export::Flow as Document, flow_revision_list::Revision,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, files,
    parts::{chip, column, failed, quiet, row, symbol, toast, waiting_rows},
};
use serde_json::{Value, json};

/// Every version that was saved. The one that is on runs until another is turned on.
pub struct Versions {
    flow: String,
    known: Loaded<Vec<Revision>>,
    _changed: [Subscription; 2],
}
impl Versions {
    pub fn new(flow: &str, cx: &mut Context<Self>) -> Self {
        let changed = [
            cx.follow(&["automation.flow."], Self::read),
            flow::follow(Some(flow.to_owned()), Self::read, cx),
        ];
        let mut this = Self {
            flow: flow.to_owned(),
            known: Loaded::Waiting,
            _changed: changed,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = FlowRevisionListInput {
            id: self.flow.clone(),
        };
        cx.call::<FlowRevisionList>(input, |this, answer, cx| {
            this.known.take(answer);
            cx.notify();
        });
    }
}
impl Render for Versions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let clock = cx.clock();
        let title = cx.text("flows.editor.versions");
        let panel = column()
            .w_full()
            .gap(px(12.))
            .p(px(16.))
            .child(super::step::heading("history", title, cx))
            .child(quiet(cx.text("flows.versions.lead"), cx));
        let known = match &self.known {
            Loaded::Waiting => return panel.child(waiting_rows(4)),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                return panel.child(failed(error, again, cx));
            }
            Loaded::Ready(known) => known,
        };
        // The newest is the draft: every change makes one.
        let draft = known.iter().map(|one| one.revision).max();
        let rows = known.iter().map(|one| {
            let mark = |id: &str, good: bool| {
                let (ground, ink) = match good {
                    true => (paint.success_container, paint.on_success_container),
                    false => (paint.surface_container_high, paint.on_surface_variant),
                };
                chip(cx.text(id), ground, ink)
            };
            row()
                .w_full()
                .flex_wrap()
                .gap(px(8.))
                .py(px(8.))
                .border_b_1()
                .border_color(paint.outline_variant)
                .child(clock.long(one.saved_at as i64))
                .children(one.by.as_ref().map(|by| quiet(by.name.clone(), cx)))
                .child(div().flex_1())
                .children(one.active.then(|| mark("flows.versions.runs", true)))
                .children(
                    (Some(one.revision) == draft).then(|| mark("flows.versions.draft", false)),
                )
                .children(
                    (one.verified && !one.active).then(|| mark("flows.versions.verified", false)),
                )
        });
        panel.children(rows)
    }
}

impl Editor {
    /// What the owner's agent decided each time it looked, and why.
    pub(super) fn judgments(&mut self, cx: &mut Context<Self>) -> Div {
        use ows_api::Capability;
        let ask = json!({ "flow": self.id });
        let known = self.fact(JudgmentList::ID, ask, cx).ready();
        let known = known.as_ref().and_then(|known| known.as_array());
        let clock = cx.clock();
        let mut list = column()
            .w_full()
            .gap(px(10.))
            .px(px(16.))
            .pb(px(24.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text("flows.judgments.title")),
            );
        let none = known.is_none_or(Vec::is_empty);
        for one in known.into_iter().flatten() {
            let decision = one["decision"].as_str().unwrap_or("skipped");
            let decision = cx.text(&format!("flows.judgments.decision.{decision}"));
            let at = clock.long(one["at"].as_i64().unwrap_or_default());
            let reasons = one["reasons"].as_str().filter(|text| !text.is_empty());
            let planned = one["startAt"].as_i64().map(|at| {
                let words = [("at", clock.long(at).into())];
                hint(cx.text_with("flows.judgments.startAt", &words), cx)
            });
            let read = one["sources"].as_array().map_or(0, Vec::len);
            let read = (read > 0).then(|| {
                let words = [("count", read.into())];
                hint(cx.text_with("flows.judgments.sources", &words), cx)
            });
            list = list.child(
                column()
                    .gap(px(2.))
                    .child(div().child(format!("{decision} \u{b7} {at}")))
                    .children(reasons.map(|text| hint(text.to_owned(), cx)))
                    .children(planned)
                    .children(read),
            );
        }
        list.when(none, |list| {
            list.child(quiet(cx.text("flows.judgments.none"), cx))
        })
    }
}

/// The flow as an Open Workflow document, to copy or save.
struct Export {
    flow: String,
    name: String,
    revision: i64,
    format: &'static str,
    document: Loaded<Document>,
}
impl Export {
    fn read(&mut self, cx: &mut Context<Self>) {
        self.document = Loaded::Waiting;
        let format = self.format;
        let input = FlowExportInput {
            id: self.flow.clone(),
            revision: Some(self.revision),
            format: Some(format.to_owned()),
        };
        cx.call::<FlowExport>(input, move |this, answer, cx| {
            if this.format == format {
                this.document.take(answer);
                cx.notify();
            }
        });
        cx.notify();
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document.ready() else {
            return;
        };
        let content = document.content.clone();
        let name = format!("{}.{}", slug(&self.name), self.format);
        files::place(&name, window, cx, move |_, path, window, cx| {
            let write = move |_| std::fs::write(&path, content);
            cx.work_in(window, write, |_, answer, window, cx| match answer {
                Ok(()) => {
                    window.close_dialog(cx);
                    toast(cx.text("flows.export.saved"), window, cx);
                }
                Err(error) => toast(error.to_string(), window, cx),
            });
        });
    }
}

/// A name for the file as the page makes it.
fn slug(name: &str) -> String {
    let mut slug = String::new();
    for letter in name.to_lowercase().chars() {
        if letter.is_ascii_alphanumeric() {
            slug.push(letter);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    match slug.trim_end_matches('-') {
        "" => "flow".to_owned(),
        slug => slug.to_owned(),
    }
}

pub fn export(flow: &str, name: &str, revision: i64, window: &mut Window, cx: &mut App) {
    let view: Entity<Export> = cx.new(|cx| {
        let mut view = Export {
            flow: flow.to_owned(),
            name: name.to_owned(),
            revision,
            format: "yaml",
            document: Loaded::Waiting,
        };
        view.read(cx);
        view
    });
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .w(px(680.))
            .title(cx.text("flows.export.title"))
            .child(view.clone())
    });
}

impl Render for Export {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let formats = [("yaml", "flows.export.yaml"), ("json", "flows.export.json")];
        let formats = formats.map(|(format, label)| {
            pill(format, cx.text(label), self.format == format, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.format = format;
                    this.read(cx);
                },
            ))
        });
        let document = self.document.ready();
        let content = document.map(|document| document.content.clone());
        let shown = match &self.document {
            Loaded::Waiting => waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => wrong(cx.problem(error), cx).into_any_element(),
            Loaded::Ready(document) => div()
                .id("document")
                .h(px(360.))
                .overflow_y_scroll()
                .child(code(document.content.clone(), cx))
                .into_any_element(),
        };
        let ready = content.is_some();
        let copy = Button::new("copy-document")
            .outline()
            .icon(symbol("content_copy"))
            .disabled(!ready)
            .label(cx.text("flows.export.copy"))
            .on_click(move |_, window, cx| {
                let content = content.clone().unwrap_or_default();
                cx.write_to_clipboard(ClipboardItem::new_string(content));
                toast(cx.text("flows.export.copied"), window, cx);
            });
        let save = Button::new("save-document")
            .primary()
            .icon(symbol("download"))
            .disabled(!ready)
            .label(cx.text("flows.export.download"))
            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)));
        column()
            .w_full()
            .gap(px(12.))
            .child(quiet(cx.text("flows.export.lead"), cx))
            .child(row().gap(px(6.)).children(formats))
            .child(shown)
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(copy.named("copy-document"))
                    .child(save.named("save-document")),
            )
    }
}

/// What changed in the columns of the data a step reads, in words.
pub fn drift(schema: &Value, cx: &App) -> Option<(String, SharedString)> {
    let drift = schema.get("drift").filter(|drift| drift.is_object())?;
    let listed = |key: &str| {
        let names = drift[key].as_array().into_iter().flatten();
        names
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let types = drift["typeChanges"].as_array().into_iter().flatten();
    let types = types.map(|one| {
        let text = |key: &str| one[key].as_str().unwrap_or_default().to_owned();
        format!(
            "{}: {}\u{2192}{}",
            text("column"),
            text("expected"),
            text("actual")
        )
    });
    let types = types.collect::<Vec<_>>().join(", ");
    let said = [
        ("flows.datasync.driftMissing", listed("missing")),
        ("flows.datasync.driftAdded", listed("added")),
        ("flows.datasync.driftTypes", types),
    ];
    let said = said
        .into_iter()
        .filter(|(_, cols)| !cols.is_empty())
        .map(|(id, cols)| cx.text_with(id, &[("cols", cols.into())]).to_string());
    let step = schema["stepKey"].as_str()?.to_owned();
    Some((step, said.collect::<Vec<_>>().join(" ").into()))
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn a_document_is_named_after_its_flow() {
        assert_eq!(slug("Review: the Q3 budget!"), "review-the-q3-budget");
        assert_eq!(slug("\u{5ba1}\u{6279}"), "flow");
    }
}

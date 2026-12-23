//! What a person says about an answer of a model that is not right: what is wrong with it, if they like, and a few
//! words. The page's `AiReportProblemItem.tsx`. Ask with `usable(report::SUBMIT, …)` whether it can be told at all.

use crate::{
    parts::{Ask, Named, column, icon_button, row, toast, toast_problem},
    workspace::{Calls, Words},
};
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use serde_json::json;

pub const SUBMIT: &str = "copilot.feedback.submit";
/// The longest note the workspace takes: `FEEDBACK_NOTE_MAX_LENGTH` of `platform/core/src/ai-feedback.ts`.
const LONGEST: usize = 2000;
const REASONS: [(&str, &str); 7] = [
    ("inaccurate", "ui.report.inaccurate"),
    ("out_of_date", "ui.report.outOfDate"),
    ("missing_sources", "ui.report.missingSources"),
    ("not_what_i_asked", "ui.report.notWhatIAsked"),
    ("unsafe_or_inappropriate", "ui.report.unsafe"),
    ("tone_or_style", "ui.report.tone"),
    ("other", "ui.report.other"),
];

struct Report {
    /// The answer it is about, by an id of the app's own, and what kind of answer it is.
    output: String,
    kind: &'static str,
    reasons: Vec<&'static str>,
    note: Entity<InputState>,
}

impl Report {
    fn send(&self, window: &mut Window, cx: &mut Context<Self>) {
        let note = self.note.read(cx).value();
        let note: String = note.trim().chars().take(LONGEST).collect();
        let mut input = json!({
            "outputId": self.output, "outputKind": self.kind, "level": 0, "channel": "page",
            "verdict": "problem", "reasons": self.reasons,
        });
        if !note.is_empty() {
            input["note"] = note.into();
        }
        cx.work_in(
            window,
            move |api| api.call_value(SUBMIT, &input),
            |_, answer, window, cx| match answer {
                Ok(_) => toast(cx.text("ui.report.thanks"), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }
}

impl Render for Report {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reasons = REASONS.map(|(reason, text)| {
            let chosen = self.reasons.contains(&reason);
            let button = Button::new(reason).small().label(cx.text(text));
            (if chosen {
                button.primary()
            } else {
                button.outline()
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if chosen {
                    this.reasons.retain(|one| *one != reason);
                } else {
                    this.reasons.push(reason);
                }
                cx.notify();
            }))
            .named(format!("wrong {reason}"))
        });
        column()
            .gap(px(12.))
            .child(cx.text("ui.report.what"))
            .child(row().flex_wrap().gap(px(6.)).children(reasons))
            .child(row().relative().child(Input::new(&self.note)).named("note"))
    }
}

/// The button beside an answer that asks what is wrong with it.
pub fn report_button(
    output: String,
    kind: &'static str,
    cx: &gpui::App,
) -> impl IntoElement + use<> {
    let title: SharedString = cx.text("ui.report");
    // Several answers may stand on one screen: buttons of one id would take each other's clicks.
    let id = SharedString::from(format!("report {output}"));
    icon_button(id, "flag", title.clone())
        .small()
        .on_click(move |_, window, cx| {
            let says = cx.text("ui.report.note");
            let report = cx.new(|cx| Report {
                output: output.clone(),
                kind,
                reasons: vec![],
                note: cx.new(|cx| InputState::new(window, cx).placeholder(says)),
            });
            let shown = report.clone();
            Ask::new(title.clone(), cx.text("ui.report.send")).open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| {
                    report.update(cx, |report, cx| report.send(window, cx));
                    true
                },
                window,
                cx,
            );
        })
        .named("report")
}

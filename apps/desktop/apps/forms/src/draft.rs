//! A form out of a description: a model drafts it, the person looks at it and takes it, or asks again.

use crate::{Forms, named_button, place};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    Styled, Window, div, px,
};
use gpui_component::{
    checkbox::Checkbox,
    input::{Textarea, TextareaState},
    scroll::ScrollableElement,
};
use ows_api::forms::{AiDraft, AiDraftInput, FormCreateInput};
use ows_ui::{
    Calls, Loaded, Named, Words,
    parts::{Ask, column, failed, quiet, row, symbol, waiting_rows},
};
use serde_json::{Value, json};

struct Draft {
    prompt: Entity<TextareaState>,
    quiz: bool,
    /// Nothing yet, or what the model answered.
    drafted: Option<Loaded<Value>>,
    turn: usize,
}

impl Forms {
    pub(crate) fn draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialog = cx.new(|cx| Draft::new(window, cx));
        let (shown, this) = (dialog.clone(), cx.entity());
        Ask::new(cx.text("forms.draftTitle"), cx.text("forms.create"))
            .width(600.)
            .open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| {
                    // Before there is a draft, the button and Enter ask for one.
                    let Some(input) = dialog.read(cx).form() else {
                        dialog.update(cx, |dialog, cx| dialog.ask(window, cx));
                        return false;
                    };
                    this.update(cx, |this, cx| this.make(input, window, cx));
                    true
                },
                window,
                cx,
            );
    }
}

impl Draft {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("forms.describe");
        Self {
            prompt: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(3, 6)
                    .placeholder(placeholder)
            }),
            quiz: false,
            drafted: None,
            turn: 0,
        }
    }

    fn ask(&mut self, window: &Window, cx: &mut Context<Self>) {
        let prompt = self.prompt.read(cx).value().trim().to_owned();
        if prompt.is_empty() || matches!(self.drafted, Some(Loaded::Waiting)) {
            return;
        }
        self.drafted = Some(Loaded::Waiting);
        self.turn += 1;
        let turn = self.turn;
        let input = AiDraftInput {
            prompt,
            quiz: Some(self.quiz),
            ..Default::default()
        };
        cx.call_in::<AiDraft>(window, input, move |this, answer, _, cx| {
            if this.turn == turn {
                let mut drafted = Loaded::Waiting;
                drafted.take(answer.map(|answer| answer.draft));
                this.drafted = Some(drafted);
                cx.notify();
            }
        });
        cx.notify();
    }

    fn form(&self) -> Option<FormCreateInput> {
        made_of(self.drafted.as_ref()?.ready()?)
    }

    fn draw_draft(&self, draft: &Value, cx: &App) -> AnyElement {
        let text = |of: &Value, key: &str| of[key].as_str().unwrap_or_default().to_owned();
        let questions = draft["questions"].as_array().cloned().unwrap_or_default();
        let lines = questions.into_iter().enumerate().map(|(at, question)| {
            let options = question["options"].as_array().cloned().unwrap_or_default();
            let options: Vec<_> = options.iter().map(|one| text(one, "label")).collect();
            column()
                .py(px(6.))
                .child(div().child(format!("{}. {}", at + 1, text(&question, "title"))))
                .children((!options.is_empty()).then(|| quiet(options.join(" \u{b7} "), cx)))
        });
        div()
            .h(px(260.))
            .child(
                column()
                    .size_full()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(text(draft, "title")),
                    )
                    .child(quiet(text(draft, "description"), cx))
                    .children(lines),
            )
            .named("drafted")
            .into_any_element()
    }
}

/// What makes the drafted form, with a draft's quiz graded only after someone looked at it.
fn made_of(draft: &Value) -> Option<FormCreateInput> {
    let part = |key: &str| draft[key].clone();
    Some(FormCreateInput {
        title: draft["title"].as_str()?.to_owned(),
        description: draft["description"].as_str().map(str::to_owned),
        questions: Some(serde_json::from_value(part("questions")).ok()?),
        sections: serde_json::from_value(part("sections")).ok()?,
        from_ai_draft: Some(true),
        quiz_config: (draft["isQuiz"] == true)
            .then(|| json!({ "enabled": true, "releaseMode": "after_review" })),
        ..Default::default()
    })
}

impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let drafted = match &self.drafted {
            None => None,
            Some(Loaded::Waiting) => Some(waiting_rows(5).into_any_element()),
            Some(Loaded::Failed(error)) => {
                let retry = cx.listener(|this, _, window, cx| this.ask(window, cx));
                Some(failed(error, retry, cx).into_any_element())
            }
            Some(Loaded::Ready(draft)) => Some(self.draw_draft(draft, cx)),
        };
        let again = self
            .drafted
            .as_ref()
            .is_some_and(|drafted| drafted.ready().is_some());
        let label = if again {
            "forms.draftAgain"
        } else {
            "forms.generate"
        };
        column()
            .gap(px(12.))
            .child(place("prompt", Textarea::new(&self.prompt)))
            .child(
                row()
                    .justify_between()
                    .child(
                        Checkbox::new("quiz")
                            .label(cx.text("forms.asQuiz"))
                            .checked(self.quiz)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.quiz = !this.quiz;
                                cx.notify();
                            }))
                            .named("quiz"),
                    )
                    .child(
                        named_button("generate", "wand_stars", cx.text(label))
                            .on_click(cx.listener(|this, _, window, cx| this.ask(window, cx)))
                            .named("generate"),
                    ),
            )
            .children(drafted)
            .child(
                row()
                    .gap(px(6.))
                    .child(symbol("fact_check").size(px(16.)))
                    .child(quiet(cx.text("forms.checkDraft"), cx)),
            )
            .named("draft-dialog")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_becomes_a_form() {
        let draft = json!({
            "title": "Workshop", "description": "How was it?", "isQuiz": true,
            "sections": [{ "id": "s1", "title": "One", "order": 0, "nextAction": {} }],
            "questions": [{
                "id": "q1", "sectionId": "s1", "order": 0, "type": "rating", "title": "Overall",
                "required": true,
            }],
        });
        let made = made_of(&draft).expect("a whole draft");
        assert_eq!(made.title, "Workshop");
        assert_eq!(made.questions.map(|all| all.len()), Some(1));
        assert_eq!(
            made.quiz_config.map(|quiz| quiz["enabled"] == true),
            Some(true)
        );
        assert!(made_of(&json!({ "title": "Half" })).is_none());
    }
}

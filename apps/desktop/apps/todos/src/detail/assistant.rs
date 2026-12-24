//! What the person's own agent does for a to-do: it drafts a document, which the person then reviews. The page's is
//! `modules/calendar/client/TaskAssistant.tsx`.

use super::Detail;
use gpui::{Context, Div, Window, prelude::*, px};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use ows_api::todos::{ItemDelegate, ItemDelegateInput, ItemReview, ItemReviewInput};
use ows_ui::{
    Calls, Named, Route, Words, open,
    parts::{Ask, column, quiet, row, symbol},
};

impl Detail {
    /// Asks the person's own agent for a draft, or for a change to the one it made.
    fn ask_draft(&mut self, revise: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (title, action, hint) = if revise {
            ("todos.revise", "todos.revise", "todos.feedback")
        } else {
            ("todos.draft", "todos.askDraft", "todos.instruction")
        };
        let hint = cx.text(hint);
        let words = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(hint)
        });
        let (shown, this) = (words.clone(), cx.entity());
        Ask::new(cx.text(title), cx.text(action)).open(
            move |_, _| Textarea::new(&shown).into_any_element(),
            move |window, cx| {
                let words = words.read(cx).value().trim().to_owned();
                if revise && words.is_empty() {
                    return false;
                }
                this.update(cx, |this, cx| {
                    if revise {
                        return this.review("revise", Some(words), window, cx);
                    }
                    let input = ItemDelegateInput {
                        item: this.item.id.clone(),
                        expected_version: this.item.version,
                        instruction: (!words.is_empty()).then_some(words),
                    };
                    cx.call_in::<ItemDelegate>(window, input, |this, answer, window, cx| {
                        this.took(answer, None, window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }
    fn review(
        &mut self,
        decision: &str,
        feedback: Option<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let input = ItemReviewInput {
            item: self.item.id.clone(),
            expected_version: self.item.version,
            decision: decision.into(),
            feedback,
        };
        cx.call_in::<ItemReview>(window, input, |this, answer, window, cx| {
            this.took(answer, None, window, cx);
        });
    }

    pub(super) fn draw_draft(&self, cx: &mut Context<Self>) -> Option<Div> {
        let Some(work) = &self.item.agent_work else {
            return (self.item.can_delegate == Some(true) && self.may_edit()).then(|| {
                row().child(
                    Button::new("draft")
                        .icon(symbol("smart_toy"))
                        .label(cx.text("todos.draft"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_draft(false, window, cx);
                        }))
                        .named("draft"),
                )
            });
        };
        let known = ["queued", "working", "in_review", "accepted", "failed"];
        let state = known.iter().find(|state| **state == work.state)?;
        let file = work.file.clone().map(|file| {
            Button::new("open-draft")
                .label(cx.text("todos.openDraft"))
                .on_click(move |_, window, cx| open(Route::of(["file", &file]), window, cx))
                .named("open-draft")
        });
        let review = (work.state == "in_review").then(|| {
            row()
                .gap(px(8.))
                .child(
                    Button::new("revise")
                        .label(cx.text("todos.revise"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_draft(true, window, cx);
                        }))
                        .named("revise"),
                )
                .child(
                    Button::new("accept")
                        .primary()
                        .label(cx.text("todos.accept"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.review("accept", None, window, cx);
                        }))
                        .named("accept"),
                )
        });
        Some(
            column()
                .gap(px(8.))
                .child(
                    row()
                        .gap(px(6.))
                        .child(symbol("smart_toy").size(px(18.)))
                        .child(cx.text(&format!("todos.work.{state}"))),
                )
                .children(work.error.clone().map(|error| quiet(error, cx)))
                .children(file.map(|file| row().child(file)))
                .children(review),
        )
    }
}

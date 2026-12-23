//! Everything about one attention item: what is to be decided and why, what it rests on, what would happen, where it
//! comes from, and what became of it. The page's is `platform/client-core/src/AttentionDetailPanel.tsx`.

mod facts;

use crate::{
    act::{self, LATER},
    notice,
    words::{sentence, title, waits},
};
use facts::section;
use gpui::{
    AnyElement, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, FontWeight,
    IntoElement, KeyDownEvent, Render, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
    scroll::ScrollableElement,
};
use ows_api::notifications::{
    AttentionAct, AttentionActInput, AttentionDismiss, AttentionDismissInput, AttentionGet,
    AttentionGetInput, AttentionGetOutput, AttentionOpen, AttentionOpenInput, AttentionSnooze,
    AttentionSnoozeInput, attention_list::Item,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{column, failed, icon_button, quiet, row, symbol, toast, waiting_rows},
    pick::{Chosen, People},
};

/// What is asked for beside the buttons.
#[derive(Clone, Copy, PartialEq)]
enum Asked {
    Nothing,
    Changes,
    Later,
    HandOver,
}

pub struct Detail {
    id: String,
    shown: Loaded<AttentionGetOutput>,
    asked: Asked,
    busy: bool,
    problem: Option<SharedString>,
    /// What should be changed, and the word that goes with a hand-over.
    changes: Entity<TextareaState>,
    note: Entity<TextareaState>,
    to: Entity<People>,
    focus: FocusHandle,
    _heard: [Subscription; 2],
}
/// Said when the details are to go: they were closed, or what was to be done is done.
pub struct Closed;
impl EventEmitter<Closed> for Detail {}
impl Focusable for Detail {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Detail {
    pub fn new(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = |hint: &str, window: &mut Window, cx: &mut Context<Self>| {
            let hint = cx.text(hint);
            cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 5)
                    .placeholder(hint)
            })
        };
        let changes = words("notices.detail.askChangesPlaceholder", window, cx);
        let note = words("notices.detail.handOverNotePlaceholder", window, cx);
        let me = Workspace::of(cx).me.user.id.clone();
        let hint = cx.text("notices.detail.handOverUserPlaceholder");
        let to = cx.new(|cx| {
            People::new(hint, window, cx)
                .finds(&["person"], &["directory"])
                .one()
                .without([me])
        });
        let heard = [
            cx.follow(&["notifications."], Self::read),
            cx.subscribe(&to, |_, _, _: &Chosen, cx| cx.notify()),
        ];
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // That it was opened is what lets it be decided where it must be read first.
        let input = AttentionOpenInput { id: id.clone() };
        cx.call::<AttentionOpen>(input, |this, _, cx| this.read(cx));
        Self {
            id,
            shown: Loaded::Waiting,
            asked: Asked::Nothing,
            busy: false,
            problem: None,
            changes,
            note,
            to,
            focus,
            _heard: heard,
        }
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = AttentionGetInput {
            id: self.id.clone(),
        };
        cx.read::<AttentionGet>("", input, |this, answer, _| this.shown.take(answer));
    }

    /// Something is being done with it; the answer closes the details, or says why it did not work.
    fn send<C: ows_api::Capability>(
        &mut self,
        input: C::Input,
        done: impl FnOnce(&C::Output, &mut Window, &mut gpui::App) + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        (self.busy, self.problem) = (true, None);
        cx.call_in::<C>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    done(&answer, window, cx);
                    cx.emit(Closed);
                }
                Err(error) => {
                    this.problem = Some(cx.problem(&error));
                    this.read(cx);
                }
            }
            cx.notify();
        });
        cx.notify();
    }
    fn act(&self, action: &str) -> AttentionActInput {
        AttentionActInput {
            id: self.id.clone(),
            action_id: action.into(),
            via: "panel".into(),
            ..Default::default()
        }
    }
    fn send_changes(&mut self, window: &Window, cx: &mut Context<Self>) {
        let note = self.changes.read(cx).value().trim().to_owned();
        if note.is_empty() {
            return;
        }
        let input = AttentionActInput {
            note: Some(note),
            ..self.act("ask_changes")
        };
        let said = cx.text("notices.detail.changesRequested");
        let done = |_: &_, window: &mut Window, cx: &mut gpui::App| toast(said, window, cx);
        self.send::<AttentionAct>(input, done, window, cx);
    }
    fn hand_over(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(person) = self.to.read(cx).ids().first().cloned() else {
            return;
        };
        let note = self.note.read(cx).value().trim().to_owned();
        let input = AttentionActInput {
            delegate_user_id: Some(person),
            note: (!note.is_empty()).then_some(note),
            ..self.act("hand_over")
        };
        let said = cx.text("notices.detail.handedOver");
        let done = |_: &_, window: &mut Window, cx: &mut gpui::App| toast(said, window, cx);
        self.send::<AttentionAct>(input, done, window, cx);
    }
    fn ask(&mut self, what: Asked, window: &mut Window, cx: &mut Context<Self>) {
        self.asked = if self.asked == what {
            Asked::Nothing
        } else {
            what
        };
        match self.asked {
            Asked::Changes => self.changes.focus_handle(cx).focus(window, cx),
            Asked::HandOver => self.to.focus_handle(cx).focus(window, cx),
            _ => self.focus.focus(window, cx),
        }
        cx.notify();
    }
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key != "escape" {
            return;
        }
        // What is asked goes first, then the details.
        if self.asked == Asked::Nothing {
            cx.emit(Closed);
        } else {
            self.ask(self.asked, window, cx);
        }
        cx.stop_propagation();
    }

    fn actions(&self, item: &Item, cx: &mut Context<Self>) -> Option<Div> {
        let language = cx.language();
        let open_yet = waits(&item.state);
        let secretary = Workspace::of(cx).has("copilot");
        if !open_yet && !secretary {
            return None;
        }
        let toggle = |name: &'static str, label: &str, what: Asked, cx: &mut Context<Self>| {
            Button::new(name)
                .outline()
                .small()
                .label(cx.text(label))
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| this.ask(what, window, cx)))
                .named(name)
        };
        let mut buttons: Vec<AnyElement> = vec![];
        if open_yet {
            for action in &item.actions {
                let (item, taken) = (item.clone(), action.clone());
                let button = Button::new(SharedString::from(format!("action {}", action.id)))
                    .small()
                    .label(sentence(language, &action.label))
                    .disabled(self.busy);
                let button = if action.primary == Some(true) {
                    button.primary()
                } else {
                    button.outline()
                };
                buttons.push(
                    button
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let (before, action) = (item.clone(), taken.clone());
                            let input = this.act(&action.id);
                            this.send::<AttentionAct>(
                                input,
                                move |answer, window, cx| {
                                    let after = Item {
                                        can_undo: answer.item.can_undo,
                                        ..before
                                    };
                                    act::done(&after, &action, window, cx);
                                },
                                window,
                                cx,
                            );
                        }))
                        .named(format!("action {}", action.id))
                        .into_any_element(),
                );
            }
            if item.decision {
                let label = "notices.detail.askChanges";
                buttons.push(toggle("ask-changes", label, Asked::Changes, cx).into_any_element());
            }
            let label = "notices.detail.later";
            buttons.push(toggle("later", label, Asked::Later, cx).into_any_element());
            let label = "notices.detail.handOver";
            buttons.push(toggle("hand-over", label, Asked::HandOver, cx).into_any_element());
            let id = self.id.clone();
            buttons.push(
                Button::new("dismiss")
                    .outline()
                    .small()
                    .label(cx.text("notices.detail.dismiss"))
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let input = AttentionDismissInput { id: id.clone() };
                        let id = id.clone();
                        let done = |_: &_, window: &mut Window, cx: &mut gpui::App| {
                            act::dismissed(id, window, cx);
                        };
                        this.send::<AttentionDismiss>(input, done, window, cx);
                    }))
                    .named("dismiss-notice")
                    .into_any_element(),
            );
        }
        if secretary {
            let given = [("title", title(language, item).as_ref().into())];
            let prompt = cx.text_with("notices.detail.askSecretaryPrompt", &given);
            buttons.push(
                Button::new("secretary")
                    .outline()
                    .small()
                    .icon(symbol("smart_toy"))
                    .label(cx.text("notices.detail.askSecretary"))
                    .on_click(move |_, window, cx| {
                        let route = Route::of(["copilot"]).with("prompt", prompt.to_string());
                        open(route, window, cx);
                    })
                    .named("secretary")
                    .into_any_element(),
            );
        }
        Some(
            section("sectionActions", cx)
                .child(row().flex_wrap().gap(px(8.)).children(buttons))
                .children(open_yet.then(|| self.draw_asked(cx)).flatten()),
        )
    }
    fn draw_asked(&self, cx: &mut Context<Self>) -> Option<Div> {
        let send = |name: &'static str, label: &str, ready: bool, cx: &gpui::App| {
            Button::new(name)
                .primary()
                .small()
                .label(cx.text(label))
                .disabled(self.busy || !ready)
                .named(name)
        };
        let words = |state: &Entity<TextareaState>, name: &'static str| {
            div().relative().child(Textarea::new(state)).named(name)
        };
        let body = match self.asked {
            Asked::Nothing => return None,
            Asked::Later => row()
                .gap(px(8.))
                .children(LATER.map(|(name, label, after)| {
                    let id = self.id.clone();
                    Button::new(name)
                        .outline()
                        .small()
                        .label(cx.text(label))
                        .disabled(self.busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let now = cx.clock().now().timestamp().as_millisecond();
                            let input = AttentionSnoozeInput {
                                id: id.clone(),
                                until: now + after,
                            };
                            let said = cx.text("notices.detail.snoozed");
                            let done = |_: &_, window: &mut Window, cx: &mut gpui::App| {
                                toast(said, window, cx);
                            };
                            this.send::<AttentionSnooze>(input, done, window, cx);
                        }))
                        .named(name)
                })),
            Asked::Changes => {
                let ready = !self.changes.read(cx).value().trim().is_empty();
                column()
                    .gap(px(8.))
                    .child(words(&self.changes, "changes"))
                    .child(row().justify_end().child(
                        send("send-changes", "notices.detail.sendChanges", ready, cx).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.send_changes(window, cx);
                            }),
                        ),
                    ))
            }
            Asked::HandOver => {
                let ready = !self.to.read(cx).ids().is_empty();
                column()
                    .gap(px(8.))
                    .child(quiet(cx.text("notices.detail.handOverPickerLabel"), cx))
                    .child(
                        div()
                            .relative()
                            .child(self.to.clone())
                            .named("hand-over-to"),
                    )
                    .child(words(&self.note, "hand-over-note"))
                    .child(
                        row().justify_end().child(
                            send(
                                "confirm-hand-over",
                                "notices.detail.confirmHandOver",
                                ready,
                                cx,
                            )
                            .on_click(
                                cx.listener(|this, _, window, cx| this.hand_over(window, cx)),
                            ),
                        ),
                    )
            }
        };
        Some(body.pt(px(4.)))
    }
}

pub fn warning(text: impl Into<SharedString>, cx: &gpui::App) -> Div {
    let paint = cx.paint();
    row()
        .items_start()
        .gap(px(8.))
        .p(px(8.))
        .rounded(px(8.))
        .bg(paint.warning_container)
        .text_color(paint.on_warning_container)
        .child(symbol("warning").flex_none().size(px(18.)))
        .child(div().flex_1().min_w_0().child(text.into()))
}

impl Render for Detail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let content = match &self.shown {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(shown) => {
                let AttentionGetOutput { item, history } = shown.clone();
                column()
                    .gap(px(16.))
                    .p(px(20.))
                    .child(self.summary(&item, cx))
                    .children(self.problem.clone().map(|problem| {
                        div()
                            .relative()
                            .text_color(cx.paint().error)
                            .child(problem)
                            .named("problem")
                    }))
                    .children(self.actions(&item, cx))
                    .children(self.account(&item, cx))
                    .children(self.evidence(&item, cx))
                    .children(self.effect(&item, cx))
                    .children(self.origin(&item, cx))
                    .children(self.links(&item, cx))
                    .child(self.history(&history, cx))
                    .into_any_element()
            }
        };
        let item = self.shown.ready().map(|shown| &shown.item);
        let marks = item.map(|item| {
            row()
                .gap(px(6.))
                .children(notice::level(item, cx))
                .children(notice::behalf(item, cx))
        });
        column()
            .relative()
            .size_full()
            .bg(paint.surface)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(
                row()
                    .flex_none()
                    .h(px(52.))
                    .px(px(16.))
                    .gap(px(10.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text("notices.detail.detailsTitle")),
                    )
                    .children(marks)
                    .child(div().flex_1())
                    .child(
                        icon_button("close-details", "close", cx.text("notices.close"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Closed)))
                            .named("close-details"),
                    ),
            )
            .child(
                div()
                    .id("details")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(content),
            )
            .named("details")
    }
}

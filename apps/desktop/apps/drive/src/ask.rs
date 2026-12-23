//! What stands where an address leads to something the person cannot open: it does not say whether there is something,
//! and lets them ask for it. The page's `AskForAccess.tsx`.

use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use ows_api::drive::{AccessRequest, AccessRequestInput, access_request::Access as Request};
use ows_ui::{
    Calls, Named, Route, Words,
    fields::{Offer, problem, select},
    open,
    parts::{column, field, heading, quiet, row, symbol},
    people::person,
};

/// The longest message the workspace takes.
const LONGEST: usize = 500;

pub struct Asking {
    pub id: String,
    /// The names of the texts that say what stands here and why.
    lead: [&'static str; 2],
    role: String,
    message: Entity<InputState>,
    busy: bool,
    asked: Option<Request>,
    problem: Option<SharedString>,
}

impl Asking {
    pub fn new(
        id: String,
        lead: [&'static str; 2],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id,
            lead,
            role: "viewer".to_owned(),
            message: cx.new(|cx| InputState::new(window, cx)),
            busy: false,
            asked: None,
            problem: None,
        }
    }
    fn ask(&mut self, cx: &mut Context<Self>) {
        let message = self.message.read(cx).value();
        let message: String = message.trim().chars().take(LONGEST).collect();
        let input = AccessRequestInput {
            id: self.id.clone(),
            role: Some(self.role.clone()),
            message: (!message.is_empty()).then_some(message),
            target_workspace: None,
        };
        (self.busy, self.problem) = (true, None);
        cx.call::<AccessRequest>(input, |this, answer, cx| {
            this.busy = false;
            match answer {
                Ok(asked) => this.asked = Some(asked),
                Err(error) => {
                    this.problem = Some(cx.text(match error.code() {
                        "not_found" => "drive.askAccess.nothing",
                        "conflict" => "drive.askAccess.already",
                        _ => "drive.askAccess.failed",
                    }));
                }
            }
        });
        cx.notify();
    }
}

impl Render for Asking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = column().size_full().items_center().justify_center();
        let [title, hint] = self.lead;
        let part = column()
            .w(px(420.))
            .gap(px(16.))
            .child(symbol("lock").size(px(32.)))
            .child(heading(cx.text(title)));
        if let Some(asked) = &self.asked {
            let required = asked.required_approvals.unwrap_or(1);
            let votes = asked.approvals.clone().unwrap_or_default();
            let id = asked.id.clone();
            return frame.child(
                part.child(
                    div()
                        .relative()
                        .child(cx.text("drive.askAccess.asked"))
                        .named("asked"),
                )
                .when(required > 1, |part| {
                    part.child(quiet(
                        cx.text_with(
                            "drive.askAccess.quorumProgress",
                            &[
                                ("approved", votes.len().into()),
                                ("required", required.into()),
                            ],
                        ),
                        cx,
                    ))
                    .children(votes.into_iter().map(|vote| {
                        row()
                            .gap(px(6.))
                            .child(person(&vote.id, vote.name.clone(), None, 20., cx))
                            .child(vote.name)
                    }))
                })
                .child(
                    row().child(
                        Button::new("see-request")
                            .outline()
                            .label(cx.text("drive.askAccess.follow"))
                            .on_click(move |_, window, cx| {
                                open(Route::of(["requests", &id]), window, cx);
                            })
                            .named("see-request"),
                    ),
                ),
            );
        }
        let view = cx.entity();
        let offers = ["viewer", "commenter", "editor"]
            .map(|role| Offer::new(role, cx.text(&format!("drive.askAccess.role.{role}"))))
            .to_vec();
        let role = select(
            "ask-role",
            &self.role,
            offers,
            self.busy,
            move |role, _, cx| {
                view.update(cx, |this, cx| {
                    this.role = role;
                    cx.notify();
                });
            },
        );
        frame.child(
            part.child(quiet(cx.text(hint), cx))
                .child(field(
                    cx.text("drive.askAccess.role"),
                    row().child(role),
                    cx,
                ))
                .child(field(
                    cx.text("drive.askAccess.message"),
                    div()
                        .relative()
                        .child(Input::new(&self.message))
                        .named("ask-message"),
                    cx,
                ))
                .children(self.problem.clone().map(|text| problem(text, cx)))
                .child(
                    row().child(
                        Button::new("ask")
                            .primary()
                            .label(cx.text("drive.askAccess.ask"))
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
                            .named("ask"),
                    ),
                ),
        )
    }
}

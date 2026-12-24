//! What an agent does for someone who asked it here: how far it is, what it asks back, and its answer.

use crate::{timeline::Timeline, wire::Post};
use gpui::{
    AnyElement, Context, Entity, FontWeight, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use ows_api::chat;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{column, failed, quiet, row, symbol, toast_problem, waiting},
};
use serde::Deserialize;
use serde_json::{Value, json};

/// A task as its page reads it. Only who asked for it gets the questions.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Task {
    state: String,
    author: Option<String>,
    #[serde(default)]
    can_cancel: bool,
    #[serde(default)]
    read: Vec<Read>,
    answer: Option<String>,
    question: Option<String>,
    ask: Option<Asked>,
    reason: Option<String>,
    wait_reason: Option<String>,
    grant_url: Option<String>,
}
#[derive(Clone, Deserialize)]
struct Read {
    #[serde(rename = "type")]
    kind: String,
    id: String,
}
#[derive(Clone, Deserialize)]
struct Asked {
    id: String,
    question: String,
}

struct Run {
    id: String,
    task: Loaded<Task>,
    line: Entity<TextareaState>,
    stops: bool,
    busy: bool,
    _follows: Subscription,
}

/// Opens what an agent does, or did.
pub fn open_run(id: &str, window: &mut Window, cx: &mut gpui::App) {
    let title = cx.text("chat.task.details");
    let id = id.to_owned();
    let run = cx.new(|cx| Run::new(id, window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        dialog.w(px(560.)).title(title.clone()).child(run.clone())
    });
}

/// How a task stands, in words, with a mark that moves while the agent works.
fn state_of(state: &str, cx: &gpui::App) -> AnyElement {
    let paint = cx.paint();
    let icon = match state {
        "completed" => "check_circle",
        "failed" => "error",
        "cancelled" => "block",
        "waiting_for_input" => "help",
        _ => "progress_activity",
    };
    let color = match state {
        "failed" => paint.error,
        "completed" => paint.primary,
        _ => paint.on_surface_variant,
    };
    row()
        .gap(px(6.))
        .text_color(color)
        .child(symbol(icon).size(px(18.)))
        .child(cx.text(&format!("chat.task.{state}")))
        .into_any_element()
}

impl Run {
    fn new(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("chat.task.yourAnswer");
        let line = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(hint)
        });
        let follows = cx.follow(
            &[
                "chat.message.",
                "automation.mentiontask.",
                "workspace.task.",
            ],
            Self::read,
        );
        let mut this = Self {
            id,
            task: Loaded::Waiting,
            line,
            stops: false,
            busy: false,
            _follows: follows,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = json!({ "id": self.id });
        cx.work(
            move |api| {
                let task = api.call_value("automation.mentiontask.get", &input)?;
                Ok(serde_json::from_value::<Task>(task))
            },
            |this, answer, cx| {
                match answer {
                    Ok(Ok(task)) => this.task = Loaded::Ready(task),
                    Ok(Err(_)) => {}
                    Err(error) => this.task = Loaded::Failed(error),
                }
                cx.notify();
            },
        );
    }
    fn answer(&mut self, mut reply: Value, window: &Window, cx: &mut Context<Self>) {
        reply["id"] = self.id.clone().into();
        self.busy = true;
        cx.work_in(
            window,
            move |api| api.call_value("automation.mentiontask.answer", &reply),
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(_) => this
                        .line
                        .update(cx, |line, cx| line.set_value("", window, cx)),
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
        cx.notify();
    }
}

impl Render for Run {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let task = match &self.task {
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                return failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                    .into_any_element();
            }
            Loaded::Ready(task) => task.clone(),
        };
        let part = |title: &str, body: AnyElement| {
            let title = div().font_weight(FontWeight::MEDIUM).child(cx.text(title));
            column().gap(px(4.)).child(title).child(body)
        };
        let own = task.author.as_deref() == Some(&*Workspace::of(cx).me.user.id);
        let runs = matches!(
            task.state.as_str(),
            "queued" | "running" | "waiting_for_input"
        );
        let read = task
            .read
            .iter()
            .map(|one| quiet(format!("{} \u{b7} {}", one.id, one.kind), cx));
        let read = (!task.read.is_empty()).then(|| column().children(read).into_any_element());
        let read = read.map(|read| part("chat.task.read", read));
        let told = task.answer.clone().map(|answer| {
            let answer = div().relative().child(answer).named("task-answer");
            part("chat.task.answer", answer.into_any_element())
        });
        let waits = task.state == "waiting_for_input";
        let question = task
            .ask
            .as_ref()
            .map(|ask| ask.question.clone())
            .or(task.question.clone());
        let question = question
            .filter(|_| waits)
            .map(|words| part("chat.task.question", div().child(words).into_any_element()));
        let grant = task.grant_url.clone().filter(|_| own).map(|url| {
            let review = Button::new("review-access")
                .outline()
                .label(cx.text("chat.task.reviewAccess"))
                .on_click(move |_, window, cx| ows_ui::open_link(&url, window, cx))
                .named("review-access");
            column()
                .gap(px(6.))
                .child(cx.text("chat.task.grantNeeded"))
                .child(row().child(review))
        });
        let replies = own && waits && task.wait_reason.as_deref() == Some("input");
        let reply = replies.then(|| match &task.ask {
            Some(ask) => {
                let decide =
                    |allow: bool, name: &'static str, label: &str, cx: &mut Context<Self>| {
                        let ask = ask.id.clone();
                        let button = Button::new(name).label(cx.text(label)).disabled(self.busy);
                        let button = if allow {
                            button.primary()
                        } else {
                            button.outline()
                        };
                        button
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.answer(json!({ "ask": ask, "allow": allow }), window, cx);
                            }))
                            .named(name)
                    };
                let allow = decide(true, "allow-task", "chat.task.allow", cx);
                let decline = decide(false, "decline-task", "chat.task.decline", cx);
                row()
                    .gap(px(8.))
                    .child(allow)
                    .child(decline)
                    .into_any_element()
            }
            None => {
                let send = Button::new("answer-task")
                    .primary()
                    .label(cx.text("chat.task.sendAnswer"))
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        let words = this.line.read(cx).value().trim().to_owned();
                        if !words.is_empty() {
                            this.answer(json!({ "answer": words }), window, cx);
                        }
                    }))
                    .named("answer-task");
                column()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .child(Textarea::new(&self.line))
                            .named("task-reply"),
                    )
                    .child(row().justify_end().child(send))
                    .into_any_element()
            }
        });
        let stop = (runs && own && task.can_cancel).then(|| {
            let label = if self.stops {
                "chat.task.cancelRequested"
            } else {
                "chat.task.cancel"
            };
            Button::new("cancel-task")
                .outline()
                .small()
                .label(cx.text(label))
                .disabled(self.stops)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.stops = true;
                    let input = json!({ "id": this.id });
                    cx.work_in(
                        window,
                        move |api| api.call_value("workspace.task.cancel", &input),
                        |this, answer: Answer<Value>, window, cx| {
                            if let Err(error) = answer {
                                this.stops = false;
                                toast_problem(&error, window, cx);
                            }
                            this.read(cx);
                        },
                    );
                    cx.notify();
                }))
                .named("cancel-task")
        });
        column()
            .relative()
            .gap(px(14.))
            .child(
                row()
                    .justify_between()
                    .child(state_of(&task.state, cx))
                    .children(stop),
            )
            .children(task.reason.clone().map(|reason| quiet(reason, cx)))
            .children(grant)
            .children(read)
            .children(told)
            .children(question)
            .children(reply)
            .named("task-details")
            .into_any_element()
    }
}

impl Timeline {
    /// The state of a task under the message that asked for it.
    pub fn run(
        &self,
        post: &Post,
        task: &chat::message_get::Task,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let me = &Workspace::of(cx).me.user.id;
        let runs = matches!(
            task.state.as_str(),
            "queued" | "running" | "waiting_for_input"
        );
        let asked = self.busy.contains(&task.task);
        let (id, shown) = (task.task.clone(), task.task.clone());
        let label = if task.state == "completed" {
            "chat.task.viewAnswer"
        } else {
            "chat.task.open"
        };
        let there = Button::new(SharedString::from(format!("task {id}")))
            .link()
            .small()
            .label(cx.text(label))
            .on_click(move |_, window, cx| open_run(&shown, window, cx))
            .named("open-task");
        let stop = (runs && task.can_cancel && task.requester == *me).then(|| {
            let label = if asked {
                "chat.task.cancelRequested"
            } else {
                "chat.task.cancel"
            };
            Button::new(SharedString::from(format!("stop {id}")))
                .ghost()
                .small()
                .label(cx.text(label))
                .disabled(asked)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.busy.insert(id.clone());
                    let (input, id) = (json!({ "id": id }), id.clone());
                    cx.work_in(
                        window,
                        move |api| api.call_value("workspace.task.cancel", &input),
                        move |this, answer: Answer<Value>, window, cx| {
                            if let Err(error) = answer {
                                this.busy.remove(&id);
                                toast_problem(&error, window, cx);
                            }
                            cx.notify();
                        },
                    );
                    cx.notify();
                }))
                .named("stop-task")
        });
        let kept = task.kept.as_ref().filter(|_| task.state == "completed");
        let kept = kept.map(|why| quiet(cx.text(&format!("chat.task.kept.{why}")), cx));
        let line = row()
            .relative()
            .gap(px(8.))
            .child(state_of(&task.state, cx))
            .child(there)
            .children(stop);
        column()
            .child(line.named(format!("task-state {}", post.id)))
            .children(kept)
            .into_any_element()
    }
}

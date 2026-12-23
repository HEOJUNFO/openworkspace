//! One request: what it asks for, its way, its discussion, and what this person may do about it.

mod asks;
mod draw;

use crate::{
    about::About,
    answers, decide,
    materials::Materials,
    model::{Request, RequestComment, RequestGet, RequestSummarize, Summary},
    paper::{self, Paper},
};
use gpui::{
    App, Context, Entity, EventEmitter, ScrollHandle, SharedString, Subscription, Window,
    prelude::*, px,
};
use gpui_component::input::{InputEvent, InputState};
use ows_api::approvals as api;
use ows_ui::{
    Answer, CallError, Calls, Loaded, Words,
    money::money,
    parts::{toast, toast_problem},
};

pub enum Said {
    Close,
    /// Something changed that lists show.
    Changed,
    /// This person decided, said with the words given, and what waits next may follow.
    Decided(String, SharedString),
}

pub struct RequestView {
    about: Entity<About>,
    id: String,
    request: Loaded<Request>,
    materials: Option<Entity<Materials>>,
    summary: Option<Summary>,
    comment: Entity<InputState>,
    /// The words a decision begins with, taken from the summary.
    note: String,
    /// The request written anew, after it was returned.
    paper: Option<(Entity<Paper>, Subscription)>,
    busy: bool,
    thinking: bool,
    scroll: ScrollHandle,
    _heard: [Subscription; 2],
}
impl EventEmitter<Said> for RequestView {}

impl RequestView {
    pub fn new(
        id: String,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("approvals.detail.commentPlaceholder");
        let comment = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = [
            cx.follow(&["approvals."], Self::read),
            cx.subscribe_in(&comment, window, |this, _, event, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.post(window, cx);
                }
            }),
        ];
        cx.observe(&about, |_, _, cx| cx.notify()).detach();
        let mut this = Self {
            about,
            id,
            request: Loaded::Waiting,
            materials: None,
            summary: None,
            comment,
            note: String::new(),
            paper: None,
            busy: false,
            thinking: false,
            scroll: ScrollHandle::new(),
            _heard: heard,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::RequestGetInput {
            id: self.id.clone(),
        };
        let name = self.id.clone();
        cx.read::<RequestGet>(&name, input, |this, answer, cx| match answer {
            Ok(request) => this.show(request, cx),
            // What this person may not read any more is not left on the screen.
            Err(error) if matches!(&error, CallError::Refused(refused) if matches!(refused.code.as_str(), "not_found" | "forbidden")) => {
                this.request = Loaded::Failed(error);
            }
            Err(error) => this.request.take(Err(error)),
        });
    }
    fn show(&mut self, request: Request, cx: &mut Context<Self>) {
        let known = self.request.ready();
        let same = known.is_some_and(|known| {
            known.attachments == request.attachments
                && known.related_request_ids == request.related_request_ids
        });
        if !same {
            let (files, requests) = (
                request.attachments.clone(),
                request.related_request_ids.clone(),
            );
            let some = !files.is_empty() || !requests.is_empty();
            self.materials =
                some.then(|| cx.new(|cx| Materials::new(files, requests, false, None, cx)));
        }
        let people = answers::people(&request);
        self.about.update(cx, |about, cx| about.learn(people, cx));
        self.request = Loaded::Ready(request);
        cx.notify();
    }

    fn step(&self) -> Option<String> {
        let steps = &self.request.ready()?.steps;
        steps
            .iter()
            .find(|step| step.status == "active")
            .map(|step| step.id.clone())
    }

    /// Shows what an act left behind, and says so.
    fn took(
        &mut self,
        answer: Answer<Request>,
        done: &str,
        decided: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = false;
        match answer {
            Ok(request) => {
                self.summary = None;
                self.note.clear();
                self.show(request, cx);
                let done = cx.text(done);
                if decided {
                    cx.emit(Said::Decided(self.id.clone(), done));
                } else {
                    toast(done, window, cx);
                    cx.emit(Said::Changed);
                }
            }
            Err(error) if decide::moved_on(&error) => {
                self.read(cx);
                toast(cx.text("approvals.notice.changed"), window, cx);
                cx.emit(Said::Changed);
            }
            Err(error) => toast_problem(&error, window, cx),
        }
        cx.notify();
    }

    fn post(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let body = self.comment.read(cx).value().trim().to_owned();
        if body.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        let input = api::RequestCommentInput {
            id: self.id.clone(),
            body,
        };
        cx.call_in::<RequestComment>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(comment) => {
                    this.comment
                        .update(cx, |field, cx| field.set_value("", window, cx));
                    if let Some(request) = this.request.ready_mut()
                        && !request.comments.iter().any(|known| known.id == comment.id)
                    {
                        request.comments.push(comment);
                    }
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }

    fn summarize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.thinking = true;
        cx.notify();
        let input = api::RequestSummarizeInput {
            id: self.id.clone(),
            draft_comment: Some(true),
        };
        cx.call_in::<RequestSummarize>(window, input, |this, answer, window, cx| {
            this.thinking = false;
            match answer {
                Ok(summary) => {
                    this.summary = Some(summary);
                    this.scroll.set_offset(gpui::point(px(0.), px(0.)));
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }

    /// Opens the request to be written anew and sent again.
    fn write_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(request) = self.request.ready().cloned() else {
            return;
        };
        let about = self.about.clone();
        let paper = cx.new(|cx| Paper::again(request, about, window, cx));
        let heard = cx.subscribe_in(&paper, window, |this, _, said, window, cx| match said {
            paper::Said::Sent(request) => {
                this.paper = None;
                this.took(
                    Ok(request.as_ref().clone()),
                    "approvals.notice.resubmitted",
                    false,
                    window,
                    cx,
                );
            }
            paper::Said::Left => {
                this.paper = None;
                cx.notify();
            }
        });
        self.paper = Some((paper, heard));
        cx.notify();
    }
}

/// The amount a request asks for, written out.
pub fn sum_of(request: &Request, cx: &App) -> Option<SharedString> {
    let (sum, currency) = request.form_schema.as_ref()?.amount(&request.form_values)?;
    Some(money(sum, currency.as_deref(), cx))
}

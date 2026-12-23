//! One request: what it asks for, its way, its discussion, and what this person may do about it.

mod asks;

use crate::{
    about::About,
    answers, chain, decide,
    inbox::state_chip,
    materials::Materials,
    model::{Request, RequestComment, RequestGet, RequestSummarize, Summary},
    paper::{self, Paper},
};
use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render,
    ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    menu::DropdownMenu,
};
use ows_api::approvals as api;
use ows_ui::{
    Answer, CallError, Calls, Loaded, Named, Paints, When, Words,
    money::money,
    parts::{
        banner, card, chip, column, empty, failed, field, heading, icon_button, main_head,
        menu_item, quiet, row, symbol, toast, toast_problem, waiting,
    },
    people::person,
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

    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let request = self.request.ready();
        let title = request
            .map(|request| request.title.clone())
            .unwrap_or_default();
        let menu = request.map(|request| {
            let (view, request) = (cx.entity(), request.clone());
            div().relative().named("request-menu").child(
                icon_button(
                    "request-menu",
                    "more_vert",
                    cx.text("approvals.action.more"),
                )
                .dropdown_menu(move |menu, _, cx| {
                    let act = |act: fn(&mut Self, &mut Window, &mut Context<Self>)| {
                        let view = view.clone();
                        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                            view.update(cx, |this, cx| act(this, window, cx))
                        }
                    };
                    let mut menu = menu.item(
                        menu_item(
                            "summarize",
                            "wand_stars",
                            cx.text("approvals.action.summarize"),
                        )
                        .on_click(act(Self::summarize)),
                    );
                    if request.can_add_approver {
                        menu = menu.item(
                            menu_item(
                                "add-approver",
                                "person_add",
                                cx.text("approvals.action.addApprover"),
                            )
                            .on_click(act(Self::ask_approver)),
                        );
                    }
                    if request.status == "pending" {
                        menu = menu.item(
                            menu_item(
                                "remind",
                                "notifications",
                                cx.text("approvals.action.remind"),
                            )
                            .on_click(act(Self::ask_remind)),
                        );
                    }
                    if request.can_withdraw {
                        menu = menu.item(
                            menu_item("withdraw", "undo", cx.text("approvals.action.withdraw"))
                                .on_click(act(Self::ask_withdraw)),
                        );
                    }
                    menu
                }),
            )
        });
        main_head(cx)
            .child(div().flex_1().min_w_0().child(heading(title)))
            .children(menu)
            .child(
                icon_button("close-request", "close", cx.text("approvals.action.close"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Close)))
                    .named("close-request"),
            )
    }

    fn draw_facts(&self, request: &Request, cx: &App) -> Div {
        let paint = cx.paint();
        let plain = |words: SharedString| {
            chip(
                words,
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        };
        let category = request
            .classification
            .as_ref()
            .map(|one| SharedString::from(&one.name));
        let category = category.unwrap_or_else(|| cx.text("approvals.unclassified"));
        let sum = sum_of(request, cx);
        let version = request.template_version.map(|version| {
            plain(cx.text_with("approvals.versionBadge", &[("version", version.into())]))
        });
        let again = (request.resubmission_count > 0).then(|| {
            plain(cx.text_with(
                "approvals.detail.resubmittedCount",
                &[("count", request.resubmission_count.into())],
            ))
        });
        column()
            .gap(px(10.))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .child(request.title.clone()),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(state_chip(&request.status, cx))
                    .child(plain(category))
                    .children(version)
                    .children(again),
            )
            .child(
                row()
                    .gap(px(8.))
                    .child(person(
                        &request.requester_id,
                        request.requester_name.clone(),
                        None,
                        28.,
                        cx,
                    ))
                    .child(
                        column()
                            .min_w_0()
                            .child(request.requester_name.clone())
                            .child(quiet(
                                [
                                    request.template_name.clone().unwrap_or_default(),
                                    cx.clock().long(request.created_at),
                                ]
                                .join(" \u{b7} "),
                                cx,
                            )),
                    )
                    .child(div().flex_1())
                    .children(sum.map(|sum| {
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .child(sum)
                    })),
            )
    }

    fn draw_summary(&self, summary: &Summary, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let points = |label: &str, points: &[String], cx: &App| {
            (!points.is_empty()).then(|| {
                let lines = points.iter().map(|point| {
                    row()
                        .items_start()
                        .gap(px(6.))
                        .child("\u{2022}")
                        .child(div().min_w_0().flex_1().child(point.clone()))
                });
                column()
                    .gap(px(2.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(cx.text(label)))
                    .children(lines)
            })
        };
        let decides = self
            .request
            .ready()
            .is_some_and(|request| request.can_decide);
        let suggested = summary.suggested_comment.clone().map(|words| {
            let taken = self.note == words;
            let button = decides.then(|| {
                let words = words.clone();
                Button::new("use-comment")
                    .outline()
                    .small()
                    .disabled(taken)
                    .label(cx.text(if taken {
                        "approvals.secretary.used"
                    } else {
                        "approvals.secretary.useComment"
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.note = words.clone();
                        cx.notify();
                    }))
                    .named("use-comment")
            });
            row()
                .gap(px(8.))
                .child(div().flex_1().min_w_0().child(quiet(words, cx)))
                .children(button)
        });
        card(cx)
            .p(px(14.))
            .gap(px(10.))
            .child(
                row()
                    .gap(px(8.))
                    .child(symbol("wand_stars").size(px(18.)))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("approvals.secretary.title")),
                    )
                    .child(chip(
                        cx.text("approvals.aiDisclosure.badge"),
                        paint.surface_container_high,
                        paint.on_surface_variant,
                    ))
                    .child(div().flex_1())
                    .child(
                        icon_button("close-summary", "close", cx.text("approvals.action.close"))
                            .xsmall()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.summary = None;
                                cx.notify();
                            }))
                            .named("close-summary"),
                    ),
            )
            .child(div().child(summary.summary.clone()))
            .children(points("approvals.secretary.risks", &summary.risks, cx))
            .children(points(
                "approvals.secretary.checks",
                &summary.policy_checks,
                cx,
            ))
            .children(suggested)
            .child(quiet(summary.decision_notice.clone(), cx))
            .relative()
            .named("summary")
    }

    fn draw_request(&self, request: &Request, cx: &mut Context<Self>) -> AnyElement {
        let section = |label: &str, body: AnyElement, cx: &App| {
            column()
                .gap(px(12.))
                .pt(px(16.))
                .border_t_1()
                .border_color(cx.paint().outline_variant)
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::BOLD)
                        .child(cx.text(label)),
                )
                .child(body)
        };
        let about = self.about.read(cx);
        let cover = request.leave_cover.as_ref().map(|cover| {
            let name = about
                .person(&cover.delegate_user_id)
                .cloned()
                .unwrap_or_default();
            field(
                cx.text("approvals.cover.title"),
                row().child(chain::someone(&cover.delegate_user_id, &name, None, cx)),
                cx,
            )
        });
        let copied = (!request.copy_to.is_empty()).then(|| {
            let people = request
                .copy_to
                .iter()
                .map(|one| chain::someone(&one.user_id, &one.name, None, cx));
            field(
                cx.text("approvals.preview.copyToList"),
                row().flex_wrap().gap(px(6.)).children(people),
                cx,
            )
        });
        let form = column()
            .gap(px(14.))
            .children(cover)
            .child(answers::draw(request, Some(about), cx))
            .children(self.materials.clone())
            .children(copied)
            .into_any_element();
        let route = chain::draw(request, cx).into_any_element();
        let talk = if request.comments.is_empty() {
            quiet(cx.text("approvals.detail.noComments"), cx)
        } else {
            column().gap(px(14.)).children(
                request
                    .comments
                    .iter()
                    .map(|comment| chain::draw_comment(comment, cx)),
            )
        };
        let write = request.can_comment.then(|| {
            row()
                .gap(px(8.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .child(Input::new(&self.comment))
                        .named("comment"),
                )
                .child(
                    icon_button("post", "send", cx.text("approvals.action.postComment"))
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, window, cx| this.post(window, cx)))
                        .named("post"),
                )
        });
        let summary = self
            .summary
            .as_ref()
            .map(|summary| self.draw_summary(summary, cx));
        div()
            .id("request")
            .size_full()
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .child(
                column()
                    .max_w(px(820.))
                    .mx_auto()
                    .gap(px(16.))
                    .p(px(20.))
                    .child(self.draw_facts(request, cx))
                    .children(self.thinking.then(|| waiting(cx).h(px(60.))))
                    .children(summary)
                    .child(section("approvals.detail.formHeading", form, cx))
                    .child(section("approvals.detail.chainHeading", route, cx))
                    .child(section(
                        "approvals.detail.discussion",
                        column()
                            .gap(px(14.))
                            .child(talk)
                            .children(write)
                            .into_any_element(),
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// The bar with what this person may do. None of it is the first thing Enter does.
    fn draw_acts(&self, request: &Request, cx: &mut Context<Self>) -> Option<Div> {
        let act = |id: &'static str,
                   icon: &str,
                   label: &str,
                   act: fn(&mut Self, &mut Window, &mut Context<Self>),
                   cx: &mut Context<Self>| {
            Button::new(id)
                .outline()
                .icon(symbol(icon))
                .label(cx.text(label))
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| act(this, window, cx)))
        };
        let mut acts: Vec<AnyElement> = vec![];
        if request.can_decide {
            let approve = act(
                "approve",
                "check",
                "approvals.action.approve",
                |this, window, cx| this.ask_decision(true, window, cx),
                cx,
            );
            acts.push(
                approve
                    .primary()
                    .loading(self.busy)
                    .named("approve")
                    .into_any_element(),
            );
            let decline = act(
                "decline",
                "close",
                "approvals.action.decline",
                |this, window, cx| this.ask_decision(false, window, cx),
                cx,
            );
            acts.push(decline.named("decline").into_any_element());
        }
        if request.can_return {
            let back = act(
                "return",
                "undo",
                "approvals.action.return",
                Self::ask_return,
                cx,
            );
            acts.push(back.named("return").into_any_element());
        }
        if request.can_resubmit {
            acts.push(
                act(
                    "write-again",
                    "edit",
                    "approvals.action.editResubmit",
                    Self::write_again,
                    cx,
                )
                .primary()
                .named("write-again")
                .into_any_element(),
            );
        }
        (!acts.is_empty()).then(|| {
            // Messages come up in the right corner. What decides stands on the left, where none of them covers it.
            row()
                .flex_none()
                .flex_wrap()
                .gap(px(8.))
                .px(px(16.))
                .py(px(10.))
                .border_t_1()
                .border_color(cx.paint().outline_variant)
                .children(acts)
        })
    }
}

impl Render for RequestView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = column().size_full();
        if let Some((paper, _)) = &self.paper {
            return page.child(paper.clone());
        }
        let page = page.child(self.draw_head(cx));
        match &self.request {
            Loaded::Waiting => page.child(waiting(cx)),
            Loaded::Failed(CallError::Refused(refused))
                if matches!(refused.code.as_str(), "not_found" | "forbidden") =>
            {
                page.child(empty(
                    "lock",
                    cx.text("approvals.gone.title"),
                    Some(refused.message.clone().into()),
                    cx,
                ))
            }
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.request = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                page.child(failed(error, again, cx))
            }
            Loaded::Ready(request) => page
                .children(
                    (request.status == "returned" && request.can_resubmit)
                        .then(|| banner("undo", cx.text("approvals.returned.lead"), cx)),
                )
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(self.draw_request(request, cx))
                        .named(format!("open {}", request.title)),
                )
                .children(self.draw_acts(request, cx)),
        }
    }
}

/// The amount a request asks for, written out.
pub fn sum_of(request: &Request, cx: &App) -> Option<SharedString> {
    let (sum, currency) = request.form_schema.as_ref()?.amount(&request.form_values)?;
    Some(money(sum, currency.as_deref(), cx))
}

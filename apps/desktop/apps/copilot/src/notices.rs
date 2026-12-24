//! What the agent told the person of its own accord: each notice with what it is about and what can be done at once.

use crate::{
    proposed::{ordered, review},
    rating::Rating,
    reviewed::delivered,
    steps::{Source, steps},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement,
    SharedString, Styled, Window, div, prelude::*, px,
};
use gpui_component::{Disableable, Sizable, button::ButtonVariants};
use ows_api::copilot::{
    AgentConversationGetOutput, AgentFollowupReply, AgentFollowupReplyInput, AgentHighlightCreate,
    AgentHighlightCreateInput, AgentHighlightHide, AgentHighlightHideInput, AgentHighlightReply,
    AgentHighlightReplyInput, MeetingprepExpand, MeetingprepExpandInput,
    agent_conversation_get::{Followup, Item, MeetingRecap, Minutes, Notice, Project},
};
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Named, Paints, Route, When, Words,
    board::press,
    cards::{copied, tell},
    form::{Choice, Form, ask},
    open,
    parts::{Ask, card, column, quiet, row, symbol, toast_problem},
    workspace::open_link,
};
use std::collections::HashMap;

/// How many are shown before the person asks for the earlier ones.
const FIRST: usize = 3;
const HOUR: i64 = 60 * 60_000;
const FORMATS: [&str; 4] = ["todo", "doc", "sheet", "slide"];

pub struct Notices {
    pub all: Vec<Notice>,
    /// The delivery a notification led to, while the person looks at that alone.
    pub asked: Option<String>,
    whole: bool,
    pub busy: bool,
    /// What the person thinks of each notice, by its id.
    rated: HashMap<String, Entity<Rating>>,
}

pub enum Noticed {
    /// A notice was answered: the conversation is read again.
    Answered,
    /// The person wants to ask about projects: a question for them to look over, with the projects it is about.
    Ask(Vec<Project>, SharedString),
}
impl gpui::EventEmitter<Noticed> for Notices {}

pub fn task(id: &str) -> Route {
    Route::of(["calendar", "tasks", "item", id])
}

/// A word that opens a place.
pub fn link(
    id: impl Into<SharedString>,
    words: impl Into<SharedString>,
    to: Route,
    cx: &App,
) -> AnyElement {
    let words = words.into();
    div()
        .id(id.into())
        .relative()
        .cursor_pointer()
        .text_color(cx.paint().primary)
        .hover(|link| link.underline())
        .child(words.clone())
        .on_click(move |_, window, cx| open(to.clone(), window, cx))
        .named(format!("open {words}"))
        .into_any_element()
}

fn points(title: Option<&str>, points: &[String], cx: &App) -> Option<AnyElement> {
    if points.is_empty() {
        return None;
    }
    let points = points.iter().map(|point| {
        row()
            .items_start()
            .gap(px(8.))
            .child("\u{2022}")
            .child(div().flex_1().min_w_0().child(SharedString::from(point)))
    });
    let points: Vec<_> = points.collect();
    let title = title.map(|title| quiet(cx.text(title), cx));
    let points = column().gap(px(4.)).children(title).children(points);
    Some(points.into_any_element())
}

impl Notices {
    pub fn new() -> Self {
        Self {
            all: vec![],
            asked: None,
            whole: false,
            busy: false,
            rated: HashMap::new(),
        }
    }

    fn rating(&mut self, notice: &Notice, cx: &mut Context<Self>) -> Entity<Rating> {
        let kind = match notice.minutes.is_some() || notice.meeting_recap.is_some() {
            true => "meeting_minutes",
            false => "proactive_message",
        };
        let id = notice.id.clone();
        let rating = self.rated.entry(id.clone());
        let rating = rating.or_insert_with(|| cx.new(|_| Rating::new(id, kind)));
        rating.clone()
    }

    pub fn act<T: Send + 'static>(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Api) -> Answer<T> + Send + 'static,
        then: impl FnOnce(T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.busy = true;
        cx.notify();
        cx.work_in(
            window,
            move |api| work(&api),
            move |this, answer: Answer<T>, window, cx| {
                this.busy = false;
                match answer {
                    Ok(answer) => then(answer, window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                cx.emit(Noticed::Answered);
            },
        );
    }

    /// `named`: all the projects told of, for the last notice that names some. What it proposes holds; earlier
    /// proposals are out of date.
    fn draw(
        &mut self,
        notice: &Notice,
        at: usize,
        named: Option<&[Project]>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let icon = match notice {
            one if one.highlight.is_some() || one.request.is_some() => "notifications",
            one if one.todo.is_some() || one.projects.is_some() => "checklist",
            one if one.report.is_some() => "description",
            one if one.followup.is_some() => "mail",
            one if one.minutes.is_some()
                || one.meeting_recap.is_some()
                || one.preparation.is_some() =>
            {
                "calendar_today"
            }
            _ => "check_circle",
        };
        let head = row()
            .gap(px(8.))
            .child(symbol(icon).size(px(18.)).text_color(paint.primary))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .child(SharedString::from(&notice.title)),
            )
            .child(quiet(cx.clock().short(notice.at), cx).flex_none());
        let mut parts: Vec<AnyElement> = vec![];
        if let Some(todo) = &notice.todo {
            parts.push(link("todo", &todo.title, task(&todo.id), cx));
            parts.push(steps(Source::todo(&notice.title, todo), cx));
        }
        let agenda = notice.agenda.as_deref().unwrap_or_default();
        for project in ordered(notice.projects.iter().flatten(), agenda) {
            parts.push(self.project(&project, cx));
            let steps = steps(Source::project(&project, cx), cx);
            let review = review("copilot.projectAlert.review", vec![project.clone()], cx);
            let line = row()
                .id(SharedString::from(&project.id))
                .flex_wrap()
                .gap(px(8.))
                .child(steps)
                .child(review);
            parts.push(line.into_any_element());
        }
        if let Some(named) = named {
            let projects = ordered(named.iter(), agenda);
            parts.extend(self.proposed(projects, agenda, cx));
        }
        if let Some(report) = &notice.report {
            let file = Route::of(["file", &report.id]);
            parts.push(link("report", &report.name, file, cx));
        }
        if notice.highlight.is_some() {
            parts.push(self.highlight(notice, cx));
        }
        if let Some(mail) = &notice.followup {
            parts.push(self.followup(&notice.id, mail, cx));
        }
        if let Some(preparation) = &notice.preparation {
            let points = preparation.points.iter().enumerate().map(|(at, point)| {
                let to = point.route.clone();
                div()
                    .id(("point", at))
                    .cursor_pointer()
                    .hover(|point| point.underline())
                    .child(format!("\u{2022} {}", point.text))
                    .on_click(move |_, window, cx| open_link(&to, window, cx))
            });
            parts.push(column().gap(px(4.)).children(points).into_any_element());
            let words = match preparation.file.is_some() {
                true => "copilot.private.openPreparation",
                false => "copilot.private.expandPreparation",
            };
            let prepared = preparation.clone();
            let button = press("open-preparation", words, cx)
                .small()
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let open_file = |file: &str, window: &mut Window, cx: &mut Context<Self>| {
                        open(Route::of(["file", file]), window, cx);
                    };
                    if let Some(file) = &prepared.file {
                        return open_file(file, window, cx);
                    }
                    let input = MeetingprepExpandInput {
                        event: prepared.event.clone(),
                        recurrence_id: prepared.recurrence_id.clone(),
                        start: prepared.start.clone(),
                    };
                    this.act(
                        window,
                        cx,
                        move |api| api.call::<MeetingprepExpand>(&input),
                        move |made, window, cx| open_file(&made.file, window, cx),
                    );
                }));
            parts.push(row().child(button).into_any_element());
        }
        if let Some(minutes) = &notice.minutes {
            parts.extend(minuted(minutes, cx));
            parts.push(steps(Source::minutes(&notice.title, minutes), cx));
        }
        if let Some(recap) = &notice.meeting_recap {
            parts.extend(recapped(recap, cx));
            parts.push(steps(Source::recap(&notice.title, recap), cx));
        }
        if let Some(request) = &notice.request {
            let to = Route::of(["requests", request]);
            let button = press("open-request", "copilot.work.openRequest", cx)
                .small()
                .on_click(move |_, window, cx| open(to.clone(), window, cx));
            parts.push(row().child(button).into_any_element());
        }
        let name = SharedString::from(format!("notice {}", notice.kind));
        card(cx)
            .id(("notice", at))
            .relative()
            .w_full()
            .p(px(14.))
            .gap(px(10.))
            .child(head)
            .children(parts)
            .child(self.rating(notice, cx))
            .named(name)
            .into_any_element()
    }

    fn project(&self, project: &Project, cx: &App) -> AnyElement {
        let to = Route::of(["projects", "p", &project.id]).with("section", "progress");
        let items = project.items.iter().map(|item| risk(item, cx));
        let still = (project.follow_up == Some(true))
            .then(|| quiet(cx.text("copilot.projectAlert.stillOpen"), cx));
        column()
            .gap(px(4.))
            .child(link(
                format!("project-{}", project.id),
                &project.title,
                to,
                cx,
            ))
            .children(still)
            .children(items.collect::<Vec<_>>())
            .children(project.routine.as_ref().map(|task| {
                let given = [("task", task.into())];
                quiet(cx.text_with("copilot.next.routine", &given), cx)
            }))
            .into_any_element()
    }

    fn highlight(&self, notice: &Notice, cx: &mut Context<Self>) -> AnyElement {
        let items = notice
            .highlight
            .iter()
            .flatten()
            .enumerate()
            .map(|(at, item)| {
                let to = format!("#{}", item.route);
                row()
                    .id(("highlight", at))
                    .items_start()
                    .gap(px(8.))
                    .cursor_pointer()
                    .child(
                        div()
                            .flex_none()
                            .text_color(cx.paint().primary)
                            .child(SharedString::from(&item.author)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(SharedString::from(&item.excerpt)),
                    )
                    .on_click(move |_, window, cx| open_link(&to, window, cx))
            });
        let items: Vec<_> = items.collect();
        let mut actions = vec![];
        if let Some(revision) = &notice.highlight_revision {
            let made = notice.highlight_outputs.iter().flatten().map(|made| {
                let to = match made.format.as_str() {
                    "todo" => task(&made.id),
                    _ => Route::of(["file", &made.id]),
                };
                let words = cx.text(&format!("copilot.highlight.{}", made.format));
                link(format!("made-{}", made.id), words, to, cx)
            });
            actions.extend(made);
            let (id, kept) = (notice.id.clone(), revision.clone());
            let create = press("create-from", "copilot.highlight.create", cx)
                .small()
                .disabled(self.busy)
                .on_click(cx.listener(move |_, _, window, cx| {
                    create(id.clone(), kept.clone(), window, cx);
                }));
            let (id, kept) = (notice.id.clone(), revision.clone());
            let reply = press("draft-reply", "copilot.own.draftReply", cx)
                .small()
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let input = AgentHighlightReplyInput {
                        id: id.clone(),
                        revision: kept.clone(),
                    };
                    this.act(
                        window,
                        cx,
                        move |api| api.call::<AgentHighlightReply>(&input),
                        |draft, window, cx| {
                            let text = SharedString::from(draft.text);
                            let title = cx.text("copilot.followup.reply");
                            let body = move |_: &mut Window, cx: &mut App| {
                                copied("reply", text.clone(), cx).into_any_element()
                            };
                            tell(title, 520., body, window, cx);
                        },
                    );
                }));
            actions.extend([create.into_any_element(), reply.into_any_element()]);
        }
        let hide = |name: &'static str, text: &str, later: bool, cx: &mut Context<Self>| {
            let id = notice.id.clone();
            press(name, text, cx)
                .small()
                .ghost()
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let now = cx.clock().now().timestamp().as_millisecond();
                    let input = AgentHighlightHideInput {
                        id: id.clone(),
                        until: if later { now + HOUR } else { 0 },
                    };
                    this.act(
                        window,
                        cx,
                        move |api| api.call::<AgentHighlightHide>(&input),
                        |_, _, _| {},
                    );
                }))
                .into_any_element()
        };
        actions.push(hide("snooze", "copilot.highlight.snooze", true, cx));
        actions.push(hide("dismiss", "copilot.highlight.dismiss", false, cx));
        column()
            .gap(px(8.))
            .children(items)
            .child(row().flex_wrap().gap(px(8.)).children(actions))
            .into_any_element()
    }

    /// A mail that waits for an answer. The draft becomes a request: nothing is sent from here.
    fn followup(&self, notice: &str, mail: &Followup, cx: &mut Context<Self>) -> AnyElement {
        let to = Route::of(["mail", &mail.mailbox, "all", &mail.message]);
        let subject = match mail.subject.as_str() {
            "" => cx.text("copilot.followup.thread"),
            subject => subject.to_owned().into(),
        };
        let answer = (!mail.recipients.is_empty()).then(|| {
            let (notice, mail) = (notice.to_owned(), mail.clone());
            press("review-reply", "copilot.followup.review", cx)
                .small()
                .disabled(self.busy)
                .on_click(cx.listener(move |_, _, window, cx| {
                    propose(notice.clone(), &mail, window, cx);
                }))
        });
        column()
            .gap(px(6.))
            .child(link("mail", subject, to, cx))
            .child(quiet(SharedString::from(&mail.excerpt), cx))
            .child(row().gap(px(12.)).children(answer).child(link(
                "follow-task",
                cx.text("copilot.followup.task"),
                task(&mail.item),
                cx,
            )))
            .into_any_element()
    }
}

fn risk(item: &Item, cx: &App) -> AnyElement {
    let date = item.date.parse::<jiff::civil::Date>();
    let date = date.map_or_else(|_| item.date.clone(), |date| cx.clock().date_of(date));
    let given = [("title", (&item.title).into()), ("date", date.into())];
    let words = cx.text_with(&format!("copilot.projectAlert.{}", item.kind), &given);
    let words = match &item.task_id {
        Some(id) => link(format!("risk-{id}"), words, task(id), cx),
        None => div().child(words).into_any_element(),
    };
    let (next, why) = match item {
        Item {
            overlap_with: Some(next),
            ..
        } => (Some(next), "otherBlock"),
        Item {
            prerequisite: Some(next),
            ..
        } => (Some(next), "prerequisite"),
        item => (item.open_task.as_ref(), "openTask"),
    };
    let next = next.map(|next| {
        column()
            .child(quiet(cx.text(&format!("copilot.projectAlert.{why}")), cx))
            .child(link(
                format!("next-{}", next.id),
                &next.title,
                task(&next.id),
                cx,
            ))
    });
    column()
        .gap(px(2.))
        .child(words)
        .children(next)
        .into_any_element()
}

fn minuted(minutes: &Minutes, cx: &App) -> Vec<AnyElement> {
    let mut parts: Vec<_> = points(None, &minutes.points, cx).into_iter().collect();
    let questions = minutes.questions.as_deref().unwrap_or_default();
    parts.extend(points(
        Some("copilot.private.recapQuestions"),
        questions,
        cx,
    ));
    if let Some(file) = &minutes.file {
        let words = cx.text("copilot.private.recapOpenMinutes");
        parts.push(link("minutes", words, Route::of(["file", file]), cx));
    }
    parts
}

fn recapped(recap: &MeetingRecap, cx: &App) -> Vec<AnyElement> {
    let decisions = Some("copilot.private.recapDecisions");
    let mut parts: Vec<_> = points(decisions, &recap.decisions, cx)
        .into_iter()
        .collect();
    if !recap.actions.is_empty() {
        let actions = recap.actions.iter().enumerate().map(|(at, action)| {
            let words = match &action.due_date {
                Some(due) => format!("{} \u{00b7} {due}", action.title),
                None => action.title.clone(),
            };
            match &action.todo {
                Some(id) => link(format!("action-{at}"), words, task(id), cx),
                None => div().child(words).into_any_element(),
            }
        });
        let actions: Vec<_> = actions.collect();
        let title = quiet(cx.text("copilot.private.recapActions"), cx);
        parts.push(
            column()
                .gap(px(4.))
                .child(title)
                .children(actions)
                .into_any_element(),
        );
    }
    let questions = recap.open_questions.as_deref().unwrap_or_default();
    parts.extend(points(
        Some("copilot.private.recapQuestions"),
        questions,
        cx,
    ));
    let to = recap.link.clone();
    let open = press("open-minutes", "copilot.private.recapOpenMinutes", cx)
        .small()
        .on_click(move |_, window, cx| open_link(&to, window, cx));
    parts.push(row().child(open).into_any_element());
    parts
}

/// Asks what to make of the messages, makes it and opens it.
fn create(id: String, revision: String, window: &mut Window, cx: &mut Context<Notices>) {
    let form = Form::new(window, cx, |form| {
        let formats = FORMATS.map(|format| {
            let name = form.app().text(&format!("copilot.highlight.{format}"));
            Choice::from((format, name))
        });
        form.open(
            "format",
            "copilot.highlight.output",
            FORMATS[0],
            formats.into(),
        );
    });
    let words = Ask::new(
        cx.text("copilot.highlight.output"),
        cx.text("copilot.highlight.create"),
    );
    let view = cx.entity();
    ask(
        words,
        form,
        move |api, given| {
            // A task is what is made without a word about it.
            let format = given.some("format").filter(|format| format != FORMATS[0]);
            api.call::<AgentHighlightCreate>(&AgentHighlightCreateInput {
                id: id.clone(),
                revision: revision.clone(),
                format,
            })
        },
        move |made, window, cx| {
            view.update(cx, |_, cx| cx.emit(Noticed::Answered));
            let to = match made.format.as_str() {
                "todo" => task(&made.id),
                _ => Route::of(["file", &made.id]),
            };
            open(to, window, cx);
        },
        window,
        cx,
    );
}

fn propose(notice: String, mail: &Followup, window: &mut Window, cx: &mut Context<Notices>) {
    let recipients = mail.recipients.clone();
    let form = Form::new(window, cx, |form| {
        let to = [("recipients", recipients.join(", ").into())];
        let to = form.app().text_with("copilot.followup.to", &to);
        form.note_of(to);
        let draft = mail.reply.clone().unwrap_or_default();
        form.lines("text", "copilot.followup.reply", &draft)
            .needed();
    });
    let words = Ask::new(
        cx.text("copilot.followup.reply"),
        cx.text("copilot.followup.review"),
    )
    .width(560.);
    ask(
        words,
        form,
        move |api, given| {
            api.call::<AgentFollowupReply>(&AgentFollowupReplyInput {
                notice: notice.clone(),
                text: given.text("text"),
                recipients: recipients.clone(),
            })
        },
        |made, window, cx| open(Route::of(["requests", &made.request]), window, cx),
        window,
        cx,
    );
}

impl Notices {
    pub fn take(&mut self, conversation: &AgentConversationGetOutput) {
        self.all.clone_from(&conversation.notices);
        self.all.sort_by_key(|notice| notice.at);
    }
}

impl gpui::Render for Notices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let asked = self.asked.as_ref();
        let asked = asked.map(|reference| delivered(&self.all, reference));
        let hidden = match self.whole || asked.is_some() {
            true => 0,
            false => self.all.len().saturating_sub(FIRST),
        };
        let earlier = (hidden > 0).then(|| {
            let words = cx.text_with("copilot.own.earlier", &[("count", hidden.into())]);
            row().justify_center().child(
                press("earlier-notices", "copilot.own.earlier", cx)
                    .small()
                    .ghost()
                    .label(words)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.whole = true;
                        cx.notify();
                    })),
            )
        });
        let history = asked.is_some().then(|| {
            let button = press("history", "copilot.reminder.history", cx)
                .small()
                .ghost()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.asked = None;
                    cx.notify();
                }));
            row().justify_center().child(button)
        });
        let nothing = asked.as_ref().is_some_and(Vec::is_empty);
        let nothing = nothing.then(|| {
            let words = quiet(cx.text("copilot.reminder.caughtUp"), cx);
            row().justify_center().child(words).named("caught-up")
        });
        let told = asked.as_ref().unwrap_or(&self.all).iter();
        let named = told.filter_map(|notice| notice.projects.as_ref());
        let named: Vec<_> = named.flatten().cloned().collect();
        let shown = asked.unwrap_or_else(|| self.all[hidden..].to_vec());
        let projects =
            |notice: &Notice| notice.projects.as_ref().is_some_and(|all| !all.is_empty());
        let latest = shown.iter().rposition(projects);
        let shown = shown.iter().enumerate();
        let shown = shown.map(|(at, one)| {
            let named = (latest == Some(at)).then_some(&named[..]);
            self.draw(one, at, named, cx)
        });
        let shown: Vec<_> = shown.collect();
        column()
            .w_full()
            .gap(px(12.))
            .py(px(12.))
            .children(earlier)
            .children(nothing)
            .children(shown)
            .children(history)
    }
}

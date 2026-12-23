//! What the person can prepare from something their agent told them. Each step is a form filled in from what the notice
//! says; it makes one private thing once the person confirms it, and shares, sends or publishes nothing.

use crate::{
    notices::Notices,
    scheduled::{cron, times, zone_here},
};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use gpui_component::{Sizable, button::Button, menu::DropdownMenu};
use ows_api::copilot::{
    ScheduleCreate, ScheduleCreateInput,
    agent_conversation_get::{MeetingRecap, Minutes, Project, Todo},
};
use ows_client::{Api, api::Answer};
use ows_ui::{
    Calls, Named, Route, When, Words,
    form::{Choice, Form, Given, ask, choices},
    open,
    parts::{Ask, icon_button, menu_item, quiet, row, toast_note, toast_problem},
};
use serde_json::{Value, json};

/// Each step with its icon. Those that need the calendar, a conversation or an approval's own form are the page's.
const STEPS: [(&str, &str); 8] = [
    ("task", "checklist"),
    ("mail", "mail"),
    ("report", "description"),
    ("contract", "description"),
    ("form", "assignment"),
    ("project", "folder"),
    ("flow", "bolt"),
    ("site", "web"),
];

/// What a notice is about, as far as a step needs it.
#[derive(Clone, Default)]
pub struct Source {
    topic: String,
    focus: String,
    facts: Vec<String>,
    /// What the report proposes to do next.
    follow: Vec<String>,
    routine: Option<String>,
    project: Option<String>,
    /// The step the agent would take first, where it has one in mind.
    first: Option<&'static str>,
}

fn step(name: &str) -> Option<&'static str> {
    let step = STEPS.iter().find(|(step, _)| *step == name);
    step.map(|(step, _)| *step)
}

impl Source {
    pub fn project(project: &Project, cx: &App) -> Self {
        let focus = project.items.first().map(|item| {
            let before = item.prerequisite.as_ref().or(item.open_task.as_ref());
            before.map_or(item.title.clone(), |task| task.title.clone())
        });
        let focus = focus.unwrap_or(project.title.clone());
        let facts = project.items.iter().map(|item| {
            let date = item.date.parse::<jiff::civil::Date>();
            let date = date.map_or(item.date.clone(), |date| cx.clock().date_of(date));
            let given = [("title", (&item.title).into()), ("date", date.into())];
            let id = format!("copilot.projectAlert.{}", item.kind);
            cx.text_with(&id, &given).to_string()
        });
        let mut follow = vec![];
        for item in &project.items {
            let mut say = |id: &str, other: &Option<Todo>, names: [&'static str; 2]| {
                if let Some(other) = other {
                    let given = [
                        (names[0], (&other.title).into()),
                        (names[1], (&item.title).into()),
                    ];
                    follow.push(cx.text_with(id, &given).to_string());
                }
            };
            let before = &item.prerequisite;
            say("copilot.next.reportDependency", before, ["before", "after"]);
            let open = &item.open_task;
            say("copilot.next.reportGate", open, ["task", "milestone"]);
            let clash = &item.overlap_with;
            say("copilot.next.reportClash", clash, ["other", "task"]);
        }
        let suggested = project
            .steps
            .as_ref()
            .map(|steps| steps.iter().find_map(|name| step(name)));
        let usual = match (&project.routine, project.items.is_empty()) {
            (Some(_), _) => Some("flow"),
            (None, false) => Some("report"),
            (None, true) => None,
        };
        Self {
            topic: project.title.clone(),
            focus,
            facts: facts.collect(),
            follow,
            routine: project.routine.clone(),
            project: Some(project.id.clone()),
            first: suggested.unwrap_or(usual),
        }
    }
    pub fn minutes(title: &str, minutes: &Minutes) -> Self {
        let some = |list: &Option<Vec<String>>| list.clone().unwrap_or_default();
        let (proposed, unassigned) = (some(&minutes.proposed), some(&minutes.unassigned));
        let (questions, apart) = (some(&minutes.questions), some(&minutes.disagreements));
        let todos = minutes
            .todos
            .iter()
            .flatten()
            .map(|todo| todo.title.clone());
        let first = if !proposed.is_empty() || !unassigned.is_empty() {
            Some("task")
        } else {
            (!questions.is_empty()).then_some("form")
        };
        let of = [&proposed, &unassigned, &apart, &questions, &minutes.points];
        let focus = of.into_iter().find_map(|list| list.first().cloned());
        let facts = [
            some(&minutes.topics),
            minutes.points.clone(),
            apart,
            questions,
        ];
        let facts = facts.into_iter().chain([proposed, unassigned]).flatten();
        Self {
            topic: title.to_owned(),
            focus: focus.unwrap_or(title.to_owned()),
            facts: facts.chain(todos).collect(),
            first,
            ..Self::default()
        }
    }
    pub fn recap(title: &str, recap: &MeetingRecap) -> Self {
        let questions = recap.open_questions.clone().unwrap_or_default();
        let actions = recap.actions.iter().map(|action| action.title.clone());
        let focus = actions.clone().chain(questions.clone()).next();
        let first = if recap.actions.iter().any(|action| action.todo.is_none()) {
            Some("task")
        } else {
            (!questions.is_empty()).then_some("form")
        };
        let topic = recap.title.clone().unwrap_or(title.to_owned());
        Self {
            focus: focus.unwrap_or(topic.clone()),
            topic,
            facts: [recap.decisions.clone(), questions]
                .into_iter()
                .flatten()
                .chain(actions)
                .collect(),
            first,
            ..Self::default()
        }
    }
    pub fn todo(title: &str, todo: &Todo) -> Self {
        Self {
            topic: title.to_owned(),
            focus: todo.title.clone(),
            facts: vec![todo.title.clone()],
            ..Self::default()
        }
    }

    fn title(&self, step: &str, cx: &App) -> SharedString {
        let focus = ("focus", (&self.focus).into());
        let topic = ("topic", (&self.topic).into());
        match step {
            "task" => cx.text_with("copilot.next.follow", &[focus]),
            "flow" => {
                let focus = self.routine.as_ref().unwrap_or(&self.focus);
                cx.text_with("copilot.next.flowTitle", &[("focus", focus.into())])
            }
            "report" => cx.text_with("copilot.next.progress", &[topic]),
            "mail" => cx.text_with("copilot.next.mailTitle", &[topic, focus]),
            step => {
                let action = cx.text(&format!("copilot.next.{step}")).to_string();
                cx.text_with("copilot.next.title", &[topic, ("action", action.into())])
            }
        }
    }
    fn draft(&self, step: &str, cx: &App) -> String {
        let focus = match (step, &self.routine) {
            ("flow", Some(routine)) => routine,
            _ => &self.focus,
        };
        let given = [("focus", focus.into()), ("topic", (&self.topic).into())];
        let written = |id| cx.text_with(id, &given).to_string();
        match step {
            "mail" => written("copilot.next.message"),
            "flow" => written("copilot.next.instruction"),
            "contract" => written("copilot.next.outline"),
            "form" => written("copilot.next.questions"),
            "report" => {
                let mut lines = vec![cx.text("copilot.next.reportStatus").to_string()];
                lines.extend(self.facts.iter().cloned());
                lines.extend([
                    String::new(),
                    cx.text("copilot.next.reportFollow").to_string(),
                ]);
                match self.follow.is_empty() {
                    true => lines.push(written("copilot.next.reportFirst")),
                    false => lines.extend(self.follow.iter().cloned()),
                }
                lines.join("\n")
            }
            _ => self.facts.join("\n"),
        }
    }
}

/// The step that comes first as a button, and all of them in a menu.
pub fn steps(source: Source, cx: &mut Context<Notices>) -> AnyElement {
    let topic = source.topic.clone();
    let first = source.first.map(|step| {
        let source = source.clone();
        let action = cx.text(&format!("copilot.next.draft.{step}")).to_string();
        Button::new("next-step")
            .small()
            .outline()
            .label(cx.text_with("copilot.next.review", &[("action", action.into())]))
            .on_click(cx.listener(move |_, _, window, cx| begin(step, &source, window, cx)))
            .named(format!("next {step} {topic}"))
    });
    let words = first.is_none();
    let words = words.then(|| quiet(cx.text("copilot.next.recommended"), cx));
    let more = icon_button("more-steps", "more_horiz", cx.text("copilot.next.more"));
    let view = cx.entity();
    let more = more.dropdown_menu(move |menu, _, cx| {
        STEPS.iter().fold(menu, |menu, (step, icon)| {
            let (source, view) = (source.clone(), view.clone());
            let words = cx.text(&format!("copilot.next.{step}"));
            let entry = menu_item(format!("step {step}"), icon, words);
            menu.item(entry.on_click(move |_, window, cx| {
                view.update(cx, |_, cx| begin(step, &source, window, cx));
            }))
        })
    });
    row()
        .gap(px(8.))
        .children(first)
        .children(words)
        .child(div().relative().child(more).named(format!("steps {topic}")))
        .into_any_element()
}

fn begin(step: &'static str, source: &Source, window: &mut Window, cx: &mut Context<Notices>) {
    if step != "mail" {
        return prepare(step, source, vec![], window, cx);
    }
    // A mail is kept as a draft, which takes a mailbox that keeps some.
    let source = source.clone();
    cx.work_in(
        window,
        |api| api.call_value("mail.mailbox.list", &json!({})),
        move |_, answer: Answer<Value>, window, cx| match answer {
            Ok(answer) => {
                let boxes = drafting(&answer);
                match boxes.is_empty() {
                    true => toast_note(cx.text("copilot.next.needsMailbox"), window, cx),
                    false => prepare(step, &source, boxes, window, cx),
                }
            }
            Err(error) => toast_problem(&error, window, cx),
        },
    );
}

/// The addresses the person sends from whose mailbox keeps drafts.
fn drafting(answer: &Value) -> Vec<String> {
    let boxes = answer["mailboxes"].as_array().into_iter().flatten();
    let boxes = boxes.filter(|one| {
        let mut able = one["abilities"].as_array().into_iter().flatten();
        let drafts = |able: &Value| able["ability"] == "drafts" && able["available"] == true;
        one["rights"]["sendAs"] == true && able.any(drafts)
    });
    let boxes = boxes.filter_map(|one| one["address"].as_str());
    boxes.map(str::to_owned).collect()
}

fn prepare(
    step: &'static str,
    source: &Source,
    boxes: Vec<String>,
    window: &mut Window,
    cx: &mut App,
) {
    let (title, text) = (source.title(step, cx), source.draft(step, cx));
    let zone = zone_here(cx);
    let form = Form::new(window, cx, |form| {
        form.line("title", "copilot.next.subject", &title).needed();
        if step == "mail" {
            let first = boxes[0].clone();
            let boxes = boxes
                .into_iter()
                .map(|one| Choice::from((one.clone(), one)));
            form.open("mailbox", "copilot.next.from", &first, boxes.collect());
            form.line("to", "copilot.next.to", "").needed();
        }
        if step == "flow" {
            let app = form.app();
            let times = times("09:00", app);
            let presets = ["weekdays", "daily"];
            let presets = choices("copilot.scheduled.preset.", presets, app);
            let recurrence = "copilot.scheduled.recurrence";
            form.one("recurrence", recurrence, "weekdays", presets);
            form.one("time", "copilot.scheduled.time", "09:00", times);
        }
        form.lines("text", "copilot.next.preview", &text).needed();
        form.note(&format!("copilot.next.hint.{step}"));
    });
    let words = Ask::new(
        cx.text(&format!("copilot.next.{step}")),
        cx.text(&format!("copilot.next.confirm.{step}")),
    )
    .width(560.);
    let project = source.project.clone();
    let scope = project.as_ref().map(|id| {
        let given = [("id", id.into())];
        cx.text_with("copilot.next.scope", &given).to_string()
    });
    ask(
        words,
        form,
        move |api, given| make(api, step, given, scope.clone(), &zone),
        move |to: Route, window, cx| open(to, window, cx),
        window,
        cx,
    );
}

/// Makes what a step prepares, and answers with where it stands.
fn make(api: &Api, step: &str, given: &Given, scope: Option<String>, zone: &str) -> Answer<Route> {
    let (title, text) = (given.text("title"), given.text("text"));
    let lines = || text.lines().map(str::trim).filter(|line| !line.is_empty());
    let made = |id: &str, input: Value| -> Answer<String> {
        let made = api.call_value(id, &input)?;
        Ok(made["id"].as_str().unwrap_or_default().to_owned())
    };
    Ok(match step {
        "task" => {
            let input = json!({ "title": title, "notes": text });
            let id = made("todos.item.create", input)?;
            Route::of(["calendar", "tasks", "item", &id])
        }
        "report" | "contract" => {
            let kind = if step == "report" { "smartdoc" } else { "doc" };
            let input = json!({ "kind": kind, "name": title, "text": text });
            Route::of(["file", &made("office.document.create", input)?])
        }
        "form" => {
            let questions = lines().enumerate().map(|(order, title)| {
                json!({
                    "id": format!("q{}", order + 1), "title": title, "order": order,
                    "type": "short_answer", "sectionId": "sec-1", "required": false,
                })
            });
            let questions: Vec<_> = questions.collect();
            let input = json!({ "title": title, "questions": questions });
            Route::of(["forms", &made("forms.form.create", input)?])
        }
        "project" => {
            let input = json!({ "title": title, "summary": text });
            Route::of(["projects", "p", &made("projects.project.create", input)?])
        }
        "site" => {
            let page = cards(&title, lines());
            let files = json!([{ "path": "index.html", "content": page }]);
            let input = json!({ "name": title, "files": files });
            Route::of(["sites", &made("sites.project.create", input)?])
        }
        "mail" => {
            let mailbox = given.text("mailbox");
            let input = json!({
                "mailbox": mailbox, "to": [given.text("to")], "cc": [], "bcc": [],
                "subject": title, "text": text, "attachments": [], "keep": [],
            });
            api.call_value("mail.draft.save", &input)?;
            Route::of(["mail", &mailbox, "drafts"])
        }
        // A flow stays off until the person has looked at it and turns it on.
        _ => {
            let tools = scope.iter().map(|_| "projects.project.get".to_owned());
            let action = api.call::<ScheduleCreate>(&ScheduleCreateInput {
                name: title,
                tools: Some(tools.collect()),
                prompt: scope
                    .iter()
                    .cloned()
                    .chain([text])
                    .collect::<Vec<_>>()
                    .join("\n"),
                cron: cron(given),
                time_zone: Some(zone.to_owned()),
                enabled: Some(false),
                ..Default::default()
            })?;
            Route::of(["flows", "f", &action.id])
        }
    })
}

/// A page with one card a line. The words stand in it as they are, never as markup.
fn cards<'a>(title: &str, lines: impl Iterator<Item = &'a str>) -> String {
    let plain = |text: &str| {
        let text = text.replace('&', "&amp;");
        text.replace('<', "&lt;").replace('>', "&gt;")
    };
    let title = plain(title);
    let cards = lines.map(|line| format!("<article><p>{}</p></article>", plain(line)));
    let cards: String = cards.collect();
    format!(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"viewport\" \
         content=\"width=device-width,initial-scale=1\"><title>{title}</title><style>\
         body{{font:1rem/1.6 system-ui;max-width:64rem;margin:3rem auto;padding:0 1rem;\
         overflow-wrap:anywhere}}main{{display:grid;gap:1rem;\
         grid-template-columns:repeat(auto-fit,minmax(min(16rem,100%),1fr))}}\
         article{{border:1px solid currentColor;border-radius:1rem;padding:1rem}}</style>\
         <h1>{title}</h1><main>{cards}</main>"
    )
}

#[cfg(test)]
mod tests {
    use super::cards;

    #[test]
    fn words_never_become_markup() {
        let page = cards("A & B", ["<script>alert(1)</script>"].into_iter());
        assert!(page.contains("<h1>A &amp; B</h1>"));
        assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!page.contains("<script>"));
    }
}

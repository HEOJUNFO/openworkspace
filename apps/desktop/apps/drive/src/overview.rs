//! An answer to a search out of the files, messages and appointments it finds, with its sources. A model is asked only
//! when the person asks for it, and only about what they chose. The page's `SearchSources.tsx`.

use crate::Drive;
use gpui::{Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::Button,
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_api::{
    Capability,
    knowledge::{Answer as Ask, Search, SourceList},
};
use ows_client::{Api, CallError};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{column, icon_button, menu_item, quiet, row, symbol},
    passage::{Passage, source_icon, source_line, source_name},
    report::{SUBMIT, report_button},
};
use serde_json::{Value, json};

/// The apps an answer can draw on. Drive always does.
const APPS: [&str; 4] = ["drive", "mail", "chat", "calendar"];
/// Those the person left out, among the choices of the client.
const LEFT_OUT: &str = "apps left out of drive overviews";
/// The most sources one answer has.
const SOURCES: usize = 12;

struct Answered {
    found: bool,
    text: String,
    sources: Vec<Passage>,
}

pub struct Overview {
    drive: Entity<Drive>,
    question: String,
    available: Vec<String>,
    left_out: Vec<String>,
    /// A model is there that can answer.
    usable: bool,
    /// Whether a problem with an answer can be told.
    reports: bool,
    answer: Option<Loaded<Answered>>,
}

impl Overview {
    pub fn new(drive: Entity<Drive>, question: String, cx: &mut Context<Self>) -> Self {
        cx.usable(Ask::ID, |this, usable, cx| {
            this.usable = usable;
            cx.notify();
        });
        cx.usable(SUBMIT, |this, usable, _| this.reports = usable);
        cx.work(
            |api| api.call_value(SourceList::ID, &json!({})),
            |this, answer, cx| {
                let sources = answer.map(|answer| answer["sources"].clone());
                let sources: Vec<Value> = sources
                    .ok()
                    .and_then(|sources| serde_json::from_value(sources).ok())
                    .unwrap_or_default();
                this.available = APPS
                    .into_iter()
                    .filter(|app| sources.iter().any(|source| source["module"] == *app))
                    .map(str::to_owned)
                    .collect();
                cx.notify();
            },
        );
        Self {
            drive,
            question,
            available: vec![],
            left_out: Workspace::of(cx).store.choice(LEFT_OUT).unwrap_or_default(),
            usable: false,
            reports: false,
            answer: None,
        }
    }
    /// Another search is another question: its answer is not this one's.
    pub fn tell(&mut self, question: String, cx: &mut Context<Self>) {
        if self.question != question {
            (self.question, self.answer) = (question, None);
            cx.notify();
        }
    }
    fn chosen(&self) -> Vec<String> {
        self.available
            .iter()
            .filter(|app| !self.left_out.contains(app))
            .cloned()
            .collect()
    }
    fn toggle(&mut self, app: &str, cx: &mut Context<Self>) {
        if self.left_out.iter().any(|one| one == app) {
            self.left_out.retain(|one| one != app);
        } else {
            self.left_out.push(app.to_owned());
        }
        Workspace::of(cx).store.choose(LEFT_OUT, &self.left_out);
        cx.notify();
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        let (question, apps) = (self.question.clone(), self.chosen());
        let asked = question.clone();
        self.answer = Some(Loaded::Waiting);
        cx.work(
            move |api| answer(&api, &asked, &apps),
            move |this, answer, cx| {
                if this.question == question {
                    let mut loaded = Loaded::Waiting;
                    loaded.take(answer);
                    this.answer = Some(loaded);
                    cx.notify();
                }
            },
        );
        cx.notify();
    }
}

fn answer(api: &Api, question: &str, apps: &[String]) -> Result<Answered, CallError> {
    let mut evidence = vec![];
    for app in apps {
        let input = json!({
            "query": question, "module": app, "ranking": "keyword",
            "limit": SOURCES / apps.len(),
        });
        let found = api.call_value(Search::ID, &input)?;
        let found: Vec<Passage> =
            serde_json::from_value(found["passages"].clone()).unwrap_or_default();
        evidence.extend(
            found
                .iter()
                .map(|passage| json!({ "id": passage.id, "revision": passage.revision })),
        );
    }
    let mut answered = Answered {
        found: false,
        text: String::new(),
        sources: vec![],
    };
    // Without anything found there is nothing to ask about: an open question would search everywhere.
    if !evidence.is_empty() {
        let input = json!({ "question": question, "evidence": evidence, "limit": SOURCES });
        let answer = api.call_value(Ask::ID, &input)?;
        answered.found = answer["found"] == true;
        answered.text = answer["answer"].as_str().unwrap_or_default().to_owned();
        answered.sources = serde_json::from_value(answer["sources"].clone()).unwrap_or_default();
    }
    Ok(answered)
}

impl Render for Overview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let part = column();
        if !self.usable || self.question.is_empty() || !self.available.iter().any(|a| a == "drive")
        {
            return part;
        }
        let busy = matches!(self.answer, Some(Loaded::Waiting));
        let (view, available, left_out) =
            (cx.entity(), self.available.clone(), self.left_out.clone());
        let text = cx.text(if busy {
            "drive.answering"
        } else {
            "drive.find.overview"
        });
        let head = row()
            .gap(px(4.))
            .child(
                Button::new("overview")
                    .outline()
                    .small()
                    .icon(symbol("wand_stars"))
                    .label(text)
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
                    .named("overview"),
            )
            .child(
                div()
                    .relative()
                    .child(
                        icon_button(
                            "overview-sources",
                            "tune",
                            cx.text("drive.find.sourcesHint"),
                        )
                        .small()
                        .dropdown_menu(move |menu, _, cx| {
                            let hint = PopupMenuItem::label(cx.text("drive.find.sourcesHint"));
                            available.iter().fold(menu.item(hint), |menu, app| {
                                let on = !left_out.contains(app);
                                let icon = if on { "check" } else { source_icon(app) };
                                let (view, chosen) = (view.clone(), app.clone());
                                menu.item(
                                    menu_item(format!("draw-on {app}"), icon, source_name(app, cx))
                                        .disabled(app == "drive")
                                        .on_click(move |_, _, cx| {
                                            view.update(cx, |this, cx| this.toggle(&chosen, cx));
                                        }),
                                )
                            })
                        }),
                    )
                    .named("overview-sources"),
            );
        let body = match &self.answer {
            None | Some(Loaded::Waiting) => None,
            Some(Loaded::Failed(error)) => {
                Some(column().child(ows_ui::fields::problem(cx.problem(error), cx)))
            }
            Some(Loaded::Ready(answer)) => {
                let files = self.drive.read(cx).files();
                let sources: Vec<_> = answer
                    .sources
                    .iter()
                    .enumerate()
                    .map(|(at, passage)| {
                        let name = files
                            .filter(|_| passage.is_file())
                            .and_then(|files| files.get(&passage.resource.id))
                            .map(|file| SharedString::from(file.name.clone()));
                        source_line(passage, name, Some(at + 1), &self.question, cx)
                    })
                    .collect();
                // As the page has it: the words as they came, without their marks drawn or their numbers linked.
                let text = if answer.found {
                    SharedString::from(answer.text.clone())
                } else {
                    cx.text("drive.noAnswer")
                };
                Some(
                    column()
                        .gap(px(8.))
                        .p(px(12.))
                        .rounded(px(10.))
                        .bg(paint.surface_container)
                        .child(
                            row()
                                .items_start()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .relative()
                                        .flex_1()
                                        .min_w_0()
                                        .child(text)
                                        .named("answer"),
                                )
                                .children((answer.found && self.reports).then(|| {
                                    let about: String =
                                        self.question.trim().chars().take(120).collect();
                                    report_button(
                                        format!("search-answer:{about}"),
                                        "search_result",
                                        cx,
                                    )
                                })),
                        )
                        .when(answer.found, |card| {
                            card.child(quiet(cx.text("drive.search.source"), cx))
                                .children(sources)
                        }),
                )
            }
        };
        part.flex_none()
            .gap(px(8.))
            .px(px(16.))
            .py(px(6.))
            .child(head)
            .children(body)
    }
}

//! Search in what the workspace holds: passages with the place they stand at, names of files, and an answer from what
//! was found where the person asks for one.

use crate::{
    said::{named_passage, place_row},
    sources::name_of,
};
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Task, Window, div, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
    spinner::Spinner,
};
use ows_api::{
    copilot::run_read::Passage,
    drive::{FileSearch, FileSearchInput, file_search::File},
    knowledge::{SourceList, SourceListInput},
};
use ows_client::api::CallError;
use ows_ui::{
    Calls, Loaded, Named, Page, Route, When, Words,
    markdown::markdown,
    parts::{card, column, empty, failed, heading, main_head, quiet, row, symbol, waiting_rows},
    pick::choice_button,
    route::encode,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};

const FIELDS: [&str; 6] = [
    "body",
    "formula",
    "chart",
    "namedRange",
    "comment",
    "record",
];
const DATES: [(&str, &str); 4] = [
    ("any", "copilot.find.anyTime"),
    ("today", "copilot.find.today"),
    ("week", "copilot.find.past7Days"),
    ("month", "copilot.find.past30Days"),
];

/// What the search is narrowed to. Empty for all.
#[derive(Clone, Default, PartialEq)]
struct Filters {
    source: String,
    field: String,
    date: String,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Found {
    passages: Vec<Passage>,
    next_cursor: Option<String>,
    unavailable_modules: Option<Vec<String>>,
    /// The names of the files the passages are from. The search tells their ids.
    #[serde(skip)]
    names: HashMap<String, String>,
}
impl Found {
    fn name(&self, passage: &Passage) -> Option<&str> {
        let name = self.names.get(&passage.resource.id)?;
        Some(name.as_str())
    }
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Answered {
    found: bool,
    answer: Option<String>,
    sources: Vec<Passage>,
}

pub struct Search {
    query: Entity<InputState>,
    person: Entity<InputState>,
    /// The kinds of sources the workspace has, by their type.
    sources: Vec<String>,
    filters: Filters,
    found: Option<Loaded<Found>>,
    names: Vec<File>,
    more: bool,
    answer: Option<Loaded<Answered>>,
    /// Raised by whatever asks for something else: an answer to an older question is out of date.
    turn: usize,
    soon: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl Search {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = |hint: &str, window: &mut Window, cx: &mut Context<Self>| {
            let hint = cx.text(hint);
            cx.new(|cx| InputState::new(window, cx).placeholder(hint))
        };
        let query = field("copilot.find.query", window, cx);
        let person = field("copilot.find.person", window, cx);
        let heard = [&query, &person].map(|field| {
            cx.subscribe(field, |this, _, event, cx| match event {
                InputEvent::Change => this.search_soon(cx),
                InputEvent::PressEnter { .. } => this.search(cx),
                _ => (),
            })
        });
        cx.call::<SourceList>(SourceListInput::default(), |this, answer, cx| {
            if let Ok(list) = answer {
                this.sources = list.sources.into_iter().map(|one| one.r#type).collect();
                this.sources.dedup();
                cx.notify();
            }
        });
        Self {
            query,
            person,
            sources: vec![],
            filters: Filters::default(),
            found: None,
            names: vec![],
            more: false,
            answer: None,
            turn: 0,
            soon: Task::ready(()),
            _subscriptions: heard.into(),
        }
    }

    fn words(&self, cx: &gpui::App) -> String {
        self.query.read(cx).value().trim().to_owned()
    }

    /// Waits until the person stopped typing.
    fn search_soon(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.soon = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            _ = this.update(cx, Self::search);
        });
    }

    fn asked(&self, cx: &gpui::App) -> Value {
        let person = self.person.read(cx).value().trim().to_owned();
        let mut asked = json!({ "query": self.words(cx), "ranking": "keyword", "limit": 12 });
        let mut add = |name: &str, value: &str| {
            if !value.is_empty() {
                asked[name] = value.into();
            }
        };
        add("type", &self.filters.source);
        add("field", &self.filters.field);
        add("person", &person);
        let days = match self.filters.date.as_str() {
            "today" => 0,
            "week" => 6,
            "month" => 29,
            _ => return asked,
        };
        let today = cx.clock().now().start_of_day().ok();
        let from = today.and_then(|day| day.checked_sub(jiff::Span::new().days(days)).ok());
        if let Some(from) = from {
            asked["from"] = from.timestamp().as_millisecond().into();
        }
        asked
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.soon = Task::ready(());
        self.answer = None;
        self.names.clear();
        let words = self.words(cx);
        if words.is_empty() {
            self.found = None;
            return cx.notify();
        }
        self.found = Some(Loaded::Waiting);
        self.fetch(None, cx);
        let plain = self.filters == Filters::default() && self.person.read(cx).value().is_empty();
        if plain {
            let turn = self.turn;
            let input = FileSearchInput {
                query: Some(words),
                limit: Some(5),
                ..Default::default()
            };
            cx.call::<FileSearch>(input, move |this, answer, _| {
                if let (true, Ok(answer)) = (this.turn == turn, answer) {
                    this.names = answer.files;
                }
            });
        }
        cx.notify();
    }

    fn fetch(&mut self, cursor: Option<String>, cx: &mut Context<Self>) {
        let turn = self.turn;
        let mut input = self.asked(cx);
        let goes_on = cursor.is_some();
        if let Some(cursor) = cursor {
            input["cursor"] = cursor.into();
        }
        self.more = goes_on;
        cx.work(
            move |api| {
                let mut found = read::<Found>(api.call_value("knowledge.search", &input)?)?;
                for passage in &found.passages {
                    let (kind, id) = (&passage.resource.r#type, &passage.resource.id);
                    if kind == "drive.file" && !found.names.contains_key(id) {
                        let file = api.get::<File>(&format!("/workspace-api/files/{}", encode(id)));
                        found
                            .names
                            .extend(file.ok().map(|file| (id.clone(), file.name)));
                    }
                }
                Ok(found)
            },
            move |this, answer, _| {
                if this.turn != turn {
                    return;
                }
                this.more = false;
                match (this.found.as_mut().and_then(Loaded::ready_mut), answer) {
                    (Some(found), Ok(more)) if goes_on => {
                        found.passages.extend(more.passages);
                        found.next_cursor = more.next_cursor;
                        found.names.extend(more.names);
                    }
                    (_, answer) => {
                        this.found = Some(match answer {
                            Ok(found) => Loaded::Ready(found),
                            Err(error) => Loaded::Failed(error),
                        })
                    }
                }
            },
        );
    }

    /// An answer from the passages that were found, and from nothing else.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let Some(found) = self.found.as_ref().and_then(Loaded::ready) else {
            return;
        };
        let evidence = found.passages.iter().take(12);
        let evidence = evidence.map(|one| json!({ "id": one.id, "revision": one.revision }));
        let evidence: Vec<_> = evidence.collect();
        let mut input = self.asked(cx);
        input["question"] = input["query"].take();
        input["evidence"] = evidence.into();
        if let Some(input) = input.as_object_mut() {
            input.remove("query");
        }
        let turn = self.turn;
        self.answer = Some(Loaded::Waiting);
        cx.work(
            move |api| read::<Answered>(api.call_value("knowledge.answer", &input)?),
            move |this, answer, _| {
                if this.turn == turn {
                    this.answer = Some(match answer {
                        Ok(answer) => Loaded::Ready(answer),
                        Err(error) => Loaded::Failed(error),
                    });
                }
            },
        );
        cx.notify();
    }

    fn narrow(&mut self, change: impl FnOnce(&mut Filters), cx: &mut Context<Self>) {
        change(&mut self.filters);
        self.search(cx);
    }

    fn filters(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let language = cx.language();
        let sources = self.sources.iter();
        let sources = sources.map(|kind| (kind.clone(), name_of(kind, language).0.into()));
        let all = (String::new(), cx.text("copilot.find.allSources"));
        let sources = std::iter::once(all).chain(sources).collect();
        let any = (String::new(), cx.text("copilot.find.all"));
        let fields = FIELDS.map(|field| {
            (
                field.to_owned(),
                cx.text(&format!("copilot.find.fields.{field}")),
            )
        });
        let fields = std::iter::once(any).chain(fields).collect();
        let dates = DATES.map(|(date, id)| (date.to_owned(), cx.text(id)));
        let date = match self.filters.date.as_str() {
            "" => "any".to_owned(),
            date => date.to_owned(),
        };
        let view = cx.entity();
        let of = |set: fn(&mut Filters, String)| {
            let view = view.clone();
            move |chosen: String, _: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |this, cx| {
                    this.narrow(|filters| set(filters, chosen), cx);
                });
            }
        };
        let source = of(|filters, chosen| filters.source = chosen);
        let field = of(|filters, chosen| filters.field = chosen);
        let when = of(|filters, chosen| filters.date = chosen);
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(choice_button(
                "source",
                &self.filters.source,
                sources,
                source,
            ))
            .child(choice_button(
                "field-kind",
                &self.filters.field,
                fields,
                field,
            ))
            .child(choice_button("date", &date, dates.into(), when))
            .child(
                div()
                    .relative()
                    .w(px(200.))
                    .child(Input::new(&self.person).cleanable(true))
                    .named("person"),
            )
    }

    fn results(
        &self,
        found: &Found,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut parts = vec![];
        if let Some(answer) = &self.answer {
            parts.push(self.answered(answer, window, cx));
        }
        if let Some(missing) = found
            .unavailable_modules
            .as_ref()
            .filter(|list| !list.is_empty())
        {
            let given = [("sources", missing.join(", ").into())];
            let partial = cx.text_with("copilot.find.partial", &given);
            parts.push(quiet(partial, cx).into_any_element());
        }
        if !self.names.is_empty() {
            let names = self.names.iter().map(|file| {
                let link = Some(format!("#/file/{}", encode(&file.id)));
                let when = cx.clock().short(file.modified_at as i64);
                place_row(
                    &file.name,
                    crate::attach::icon_of(&file.name, &file.kind),
                    when,
                    link,
                    cx,
                )
            });
            let names: Vec<_> = names.collect();
            let title = heading(cx.text("copilot.find.names"));
            parts.push(
                column()
                    .gap(px(6.))
                    .child(title)
                    .children(names)
                    .into_any_element(),
            );
        }
        if !found.passages.is_empty() {
            let ask = Button::new("ask-found")
                .outline()
                .small()
                .icon(symbol("smart_toy"))
                .label(cx.text("copilot.find.answer"))
                .disabled(matches!(self.answer, Some(Loaded::Waiting)))
                .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
                .named("ask-found");
            let passages = found.passages.iter().map(|one| {
                let name = found.name(one);
                // Under a file's name stands the passage. Without a name the passage's first line is the title.
                let text = match name {
                    Some(name) => Some(one.text.clone()).filter(|text| text != name),
                    None => rest(&one.text),
                };
                let text =
                    text.map(|text| quiet(text, cx).line_clamp(2).text_ellipsis().px(px(38.)));
                column()
                    .gap(px(2.))
                    .child(named_passage(one, name, cx))
                    .children(text)
            });
            let passages: Vec<_> = passages.collect();
            let more = found.next_cursor.clone().map(|cursor| {
                Button::new("more-found")
                    .ghost()
                    .label(cx.text("copilot.find.more"))
                    .loading(self.more)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.fetch(Some(cursor.clone()), cx);
                    }))
                    .named("more-found")
            });
            let title = heading(cx.text("copilot.find.sources"));
            let head = row().justify_between().child(title).child(ask);
            parts.push(
                column()
                    .gap(px(8.))
                    .child(head)
                    .children(passages)
                    .child(row().children(more))
                    .into_any_element(),
            );
        }
        if found.passages.is_empty() && self.names.is_empty() {
            let title = cx.text("copilot.find.empty");
            let lead = cx.text("copilot.find.tryAgain");
            parts.push(empty("search", title, Some(lead), cx).into_any_element());
        }
        parts
    }

    fn answered(
        &self,
        answer: &Loaded<Answered>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = match answer {
            Loaded::Waiting => row()
                .gap(px(8.))
                .child(Spinner::new().small())
                .child(quiet(cx.text("copilot.find.answering"), cx))
                .into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.ask(cx)), cx).into_any_element()
            }
            Loaded::Ready(answer) => {
                let words = answer.answer.clone().filter(|_| answer.found);
                let words: SharedString = match words {
                    Some(words) => words.into(),
                    None => cx.text("copilot.find.noAnswer"),
                };
                let sources = answer.sources.iter();
                let sources = sources.map(|one| {
                    let found = self.found.as_ref().and_then(Loaded::ready);
                    named_passage(one, found.and_then(|found| found.name(one)), cx)
                });
                let sources: Vec<_> = sources.collect();
                column()
                    .relative()
                    .gap(px(8.))
                    .child(markdown("found-answer", words, cx))
                    .children(sources)
                    .named("found-answer")
                    .into_any_element()
            }
        };
        card(cx).p(px(14.)).child(body).into_any_element()
    }
}

/// What a passage says after its first line, which is its title.
fn rest(text: &str) -> Option<String> {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let first = lines.next()?;
    let rest = lines.collect::<Vec<_>>().join(" ");
    if !rest.is_empty() {
        return Some(rest);
    }
    let end: String = first.chars().skip(120).collect();
    (!end.is_empty()).then_some(end)
}

fn read<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, CallError> {
    serde_json::from_value(value).map_err(|error| CallError::Unreadable(error.to_string()))
}

impl Page for Search {
    fn go(&mut self, _: &Route, window: &mut Window, cx: &mut Context<Self>) {
        self.query.update(cx, |query, cx| query.focus(window, cx));
    }
}

impl Render for Search {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.found {
            None => vec![quiet(cx.text("copilot.find.start"), cx).into_any_element()],
            Some(Loaded::Waiting) => vec![waiting_rows(6).into_any_element()],
            Some(Loaded::Failed(error)) => {
                let again = cx.listener(|this, _, _, cx| this.search(cx));
                vec![failed(error, again, cx).into_any_element()]
            }
            Some(Loaded::Ready(found)) => self.results(found, window, cx),
        };
        let field = Input::new(&self.query)
            .prefix(symbol("search").size(px(18.)))
            .cleanable(true);
        column()
            .size_full()
            .child(main_head(cx).child(heading(cx.text("copilot.search.title"))))
            .child(
                div().flex_1().min_h_0().overflow_y_scrollbar().child(
                    column()
                        .w_full()
                        .max_w(px(860.))
                        .p(px(16.))
                        .gap(px(16.))
                        .child(div().relative().child(field).named("search-words"))
                        .child(self.filters(cx))
                        .children(body),
                ),
            )
    }
}

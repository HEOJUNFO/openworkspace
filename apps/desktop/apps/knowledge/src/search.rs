//! A search through everything of the workspace the person can read, over all apps at once: files by their names, and
//! what stands in files, messages, mails, meetings and to-dos, each with the way to its place. A model can answer from
//! what was found. The page's `UnifiedSearch` in `platform/client-core/src/knowledge.tsx`.

use crate::model::{self, Answered, Page, Ready};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, Focusable, IntoElement, Render, Role,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use jiff::{ToSpan, civil::Date, tz::TimeZone};
use ows_api::{
    Capability,
    drive::{FileSearch, FileSearchInput},
    knowledge::{Answer as Ask, SourceList, SourceListInput},
};
use ows_client::CallError;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, When, Words,
    fields::{Days, Offer, select},
    open,
    parts::{banner, column, empty, failed, heading, quiet, row, symbol, waiting_rows},
    passage::{FILE, Passage, marked, source_icon, source_line, source_name},
    pick::{Chosen, People},
    report::{SUBMIT, report_button},
};
use serde_json::{Value, json};
use std::time::Duration;

/// While one types, a search waits this long for the next letter, as on the page.
const PAUSE: Duration = Duration::from_millis(250);
/// The sources of one page, and the most an answer is drawn from.
const PAGE: usize = 12;
/// How many files are named at first, and how many more each time.
const NAMES: (usize, usize) = (5, 12);
const DATES: [&str; 5] = ["any", "today", "week", "month", "custom"];
/// The parts of a document that can be searched alone.
const FIELDS: [&str; 6] = [
    "body",
    "formula",
    "chart",
    "namedRange",
    "comment",
    "record",
];

#[derive(Clone, Debug, PartialEq)]
struct Filters {
    /// The type of resource, `chat.message`, or empty for all.
    source: String,
    field: String,
    date: String,
}
impl Default for Filters {
    fn default() -> Self {
        Self {
            source: String::new(),
            field: String::new(),
            date: "any".to_owned(),
        }
    }
}

struct NamedFile {
    id: String,
    name: String,
    changed: i64,
}
struct Results {
    /// What was asked, which an answer and the next page ask again.
    request: Value,
    files: Vec<NamedFile>,
    page: Page,
}

pub struct Search {
    field: Entity<InputState>,
    filters: Filters,
    days: Days,
    person: Entity<People>,
    /// Every type that can be searched, with the module it belongs to.
    sources: Vec<(String, String)>,
    more_filters: bool,
    results: Option<Loaded<Results>>,
    names: usize,
    reading_more: bool,
    answer: Option<Loaded<Answered>>,
    can_answer: Ready,
    /// Whether a problem with what is found can be told.
    reports: bool,
    /// Raised by every search: what an older one answers is dropped.
    turn: usize,
    _subscriptions: Vec<Subscription>,
}

/// The first and the last moment of a named span of days, the last one not counted.
fn moments(
    date: &str,
    days: (Option<Date>, Option<Date>),
    today: Date,
    zone: &TimeZone,
) -> (Option<i64>, Option<i64>) {
    let (first, last) = match date {
        "today" => (Some(today), Some(today)),
        "week" => (today.checked_sub(6.days()).ok(), Some(today)),
        "month" => (today.checked_sub(29.days()).ok(), Some(today)),
        "custom" => days,
        _ => (None, None),
    };
    let start = |day: Date| {
        let start = zone.to_timestamp(day.at(0, 0, 0, 0)).ok()?;
        Some(start.as_millisecond())
    };
    (
        first.and_then(start),
        last.and_then(|day| day.tomorrow().ok()).and_then(start),
    )
}

impl Search {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("knowledge.search.query");
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let someone = cx.text("knowledge.search.person");
        let person = cx.new(|cx| {
            People::new(someone, window, cx)
                .finds(&["person"], &["directory"])
                .one()
        });
        let _subscriptions = vec![
            cx.subscribe_in(&field, window, |this, _, event, window, cx| match event {
                InputEvent::Change => this.typed(cx),
                InputEvent::PressEnter { .. } => this.enter(window, cx),
                _ => {}
            }),
            cx.subscribe(&person, |this, _, _: &Chosen, cx| this.search(cx)),
        ];
        cx.read::<SourceList>("", SourceListInput {}, |this: &mut Self, answer, _| {
            if let Ok(all) = answer {
                let pair = |one: ows_api::knowledge::source_list::Source| (one.r#type, one.module);
                this.sources = all.sources.into_iter().map(pair).collect();
            }
        });
        cx.work(
            |api| Ready::ask(&api, Ask::ID),
            |this, ready, cx| {
                this.can_answer = ready;
                cx.notify();
            },
        );
        cx.usable(SUBMIT, |this, usable, _| this.reports = usable);
        Self {
            field,
            filters: Filters::default(),
            days: Days::new(None, None, window, cx),
            person,
            sources: vec![],
            more_filters: false,
            results: None,
            names: NAMES.0,
            reading_more: false,
            answer: None,
            can_answer: Ready::Unknown,
            reports: false,
            turn: 0,
            _subscriptions,
        }
    }

    /// What is typed in the field.
    pub fn line(&self, cx: &App) -> String {
        self.field.read(cx).value().trim().to_owned()
    }

    /// Looks for the words of an address, and leaves what was found before where it has none.
    pub fn show(&mut self, line: String, window: &mut Window, cx: &mut Context<Self>) {
        self.field.focus_handle(cx).focus(window, cx);
        if !line.is_empty() && line != self.line(cx) {
            self.field
                .update(cx, |field, cx| field.set_value(line, window, cx));
            self.search(cx);
        }
    }

    /// Puts what is searched into the address, so that the arrows of the bar lead back to it.
    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let line = self.line(cx);
        self.search(cx);
        if !line.is_empty() {
            open(crate::place::Place::Search(line).route(), window, cx);
        }
    }

    fn typed(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.search(cx);
                }
            });
        })
        .detach();
    }

    fn request(&self, cx: &App) -> Value {
        let clock = cx.clock();
        let (from, to) = moments(
            &self.filters.date,
            self.days.read(cx),
            clock.now().date(),
            &clock.zone,
        );
        let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        let person = self.person.read(cx).ids().into_iter().next();
        let mut request = json!({
            "query": self.line(cx), "ranking": "keyword", "limit": PAGE,
            "type": some(&self.filters.source), "field": some(&self.filters.field),
            "person": person, "from": from, "to": to,
        });
        // The workspace takes a filter that is not there, and none that is null.
        if let Some(request) = request.as_object_mut() {
            request.retain(|_, value| !value.is_null());
        }
        request
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        (self.answer, self.reading_more, self.names) = (None, false, NAMES.0);
        let request = self.request(cx);
        if request["query"] == "" || !self.days.are_in_order(cx) {
            self.results = None;
            return cx.notify();
        }
        // Files are found by their names where nothing asks for more than a name can say.
        let is_plain = self.filters.source.is_empty() || self.filters.source == FILE;
        let is_plain = is_plain
            && ["field", "person", "from", "to"]
                .iter()
                .all(|name| request.get(name).is_none());
        if !matches!(self.results, Some(Loaded::Ready(_))) {
            self.results = Some(Loaded::Waiting);
        }
        let turn = self.turn;
        cx.work(
            move |api| {
                let page = model::search(&api, &request)?;
                let mut files = vec![];
                if is_plain {
                    let input = FileSearchInput {
                        query: request["query"].as_str().map(str::to_owned),
                        ..Default::default()
                    };
                    let found = api.call::<FileSearch>(&input)?.files;
                    files = found
                        .into_iter()
                        .map(|file| NamedFile {
                            id: file.id,
                            name: file.name,
                            changed: file.modified_at as i64,
                        })
                        .collect();
                }
                Ok(Results {
                    request,
                    files,
                    page,
                })
            },
            move |this, answer: Answer<Results>, cx| {
                if this.turn == turn {
                    let results = this.results.get_or_insert(Loaded::Waiting);
                    if answer.is_err() {
                        *results = Loaded::Waiting;
                    }
                    results.take(answer);
                    cx.notify();
                }
            },
        );
        cx.notify();
    }

    fn read_more(&mut self, cx: &mut Context<Self>) {
        let Some(Loaded::Ready(results)) = &self.results else {
            return;
        };
        let (mut request, turn) = (results.request.clone(), self.turn);
        request["cursor"] = json!(results.page.next_cursor);
        self.reading_more = true;
        cx.work(
            move |api| model::search(&api, &request),
            move |this, answer, cx| {
                if this.turn != turn {
                    return;
                }
                this.reading_more = false;
                if let (Some(Loaded::Ready(results)), Ok(page)) = (&mut this.results, answer) {
                    results.page.next_cursor = page.next_cursor;
                    results.page.passages.extend(page.passages);
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Lets a model answer the words that were searched, from the first sources alone.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let Some(Loaded::Ready(results)) = &self.results else {
            return;
        };
        let evidence: Vec<_> = results
            .page
            .passages
            .iter()
            .take(PAGE)
            .map(|passage| json!({ "id": passage.id, "revision": passage.revision }))
            .collect();
        let mut request = results.request.clone();
        if let Some(request) = request.as_object_mut() {
            let question = request.remove("query").unwrap_or_default();
            request.insert("question".to_owned(), question);
            request.insert("evidence".to_owned(), Value::Array(evidence));
        }
        let turn = self.turn;
        self.answer = Some(Loaded::Waiting);
        cx.work(
            move |api| model::answer(&api, &request),
            move |this, answer, cx| {
                if this.turn != turn {
                    return;
                }
                let outdated = matches!(&answer, Err(CallError::Refused(error))
                    if ["precondition_failed", "not_found", "forbidden"].contains(&error.code.as_str()));
                if outdated {
                    // A source changed since it was found, or is no longer the person's to read.
                    this.search(cx);
                }
                let mut loaded = Loaded::Waiting;
                loaded.take(answer);
                this.answer = Some(loaded);
                cx.notify();
            },
        );
        cx.notify();
    }

    fn alter(&mut self, change: impl FnOnce(&mut Filters), cx: &mut Context<Self>) {
        change(&mut self.filters);
        self.search(cx);
    }
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filters = Filters::default();
        self.days = Days::new(None, None, window, cx);
        self.person
            .update(cx, |person, cx| person.clear(window, cx));
        self.search(cx);
    }
    fn is_filtered(&self, cx: &App) -> bool {
        self.filters != Filters::default() || !self.person.read(cx).chosen().is_empty()
    }

    fn draw_sources(&self, cx: &mut Context<Self>) -> AnyElement {
        let chip = |kind: &str, icon: &str, text: SharedString, cx: &mut Context<Self>| {
            let (on, chosen) = (self.filters.source == kind, kind.to_owned());
            let name = if kind.is_empty() { "all" } else { kind };
            Button::new(SharedString::from(format!("source {name}")))
                .small()
                .map(|chip| if on { chip.primary() } else { chip.outline() })
                .icon(symbol(icon))
                .label(text)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let chosen = chosen.clone();
                    this.alter(|filters| filters.source = chosen, cx);
                }))
                .named(format!("source {name}"))
                .into_any_element()
        };
        let mut chips = vec![chip("", "apps", cx.text("knowledge.search.allSources"), cx)];
        for (kind, module) in &self.sources {
            let passage = Passage {
                resource: ows_ui::passage::Resource {
                    kind: kind.clone(),
                    ..Default::default()
                },
                ..Default::default()
            };
            chips.push(chip(kind, source_icon(module), passage.source(cx), cx));
        }
        row()
            .flex_wrap()
            .gap(px(6.))
            .children(chips)
            .into_any_element()
    }

    fn draw_filters(&self, cx: &mut Context<Self>) -> AnyElement {
        let offers = |values: &[&str], text: fn(&str) -> String, cx: &App| -> Vec<Offer> {
            values
                .iter()
                .map(|value| Offer::new(*value, cx.text(&text(value))))
                .collect()
        };
        let dates = offers(&DATES, |date| format!("knowledge.date.{date}"), cx);
        let mut fields = vec![Offer::new("", cx.text("knowledge.search.all"))];
        fields.extend(offers(
            &FIELDS,
            |field| format!("knowledge.search.fields.{field}"),
            cx,
        ));
        let (dated, fielded) = (cx.entity(), cx.entity());
        let custom = self.filters.date == "custom";
        column()
            .gap(px(8.))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(select(
                        "date",
                        &self.filters.date,
                        dates,
                        false,
                        move |date, _, cx| {
                            dated.update(cx, |this, cx| {
                                this.alter(|filters| filters.date = date, cx);
                            });
                        },
                    ))
                    .child(select(
                        "field",
                        &self.filters.field,
                        fields,
                        false,
                        move |field, _, cx| {
                            fielded.update(cx, |this, cx| {
                                this.alter(|filters| filters.field = field, cx);
                            });
                        },
                    ))
                    .child(
                        div()
                            .relative()
                            .w(px(260.))
                            .child(self.person.clone())
                            .named("person"),
                    )
                    .children(self.is_filtered(cx).then(|| {
                        Button::new("clear-filters")
                            .ghost()
                            .small()
                            .label(cx.text("knowledge.search.clearFilters"))
                            .on_click(cx.listener(|this, _, window, cx| this.clear(window, cx)))
                            .named("clear-filters")
                    })),
            )
            .children(custom.then(|| {
                row()
                    .items_end()
                    .gap(px(8.))
                    .child(div().w(px(360.)).child(self.days.draw(cx)))
                    .child(
                        Button::new("apply-days")
                            .outline()
                            .small()
                            .label(cx.text("knowledge.search.run"))
                            .on_click(cx.listener(|this, _, _, cx| this.search(cx)))
                            .named("apply-days"),
                    )
            }))
            .into_any_element()
    }

    fn draw_files(&self, results: &Results, cx: &mut Context<Self>) -> Option<AnyElement> {
        // A file whose text was found stands among the sources, with its place in it.
        let inside = |file: &&NamedFile| {
            !results.page.passages.iter().any(|passage| {
                passage.is_file() && passage.resource.id == file.id && passage.text != file.name
            })
        };
        let files: Vec<_> = results.files.iter().filter(inside).collect();
        if files.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let words = results.request["query"].as_str().unwrap_or_default();
        let lines: Vec<_> = files
            .iter()
            .take(self.names)
            .map(|file| {
                let route = Route::of(["file", &file.id]);
                row()
                    .id(SharedString::from(format!("file {}", file.id)))
                    .role(Role::Link)
                    .relative()
                    .gap(px(8.))
                    .p(px(8.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|line| line.bg(paint.surface_container))
                    .child(symbol("draft").size(px(18.)))
                    .child(div().flex_1().min_w_0().truncate().child(marked(
                        file.name.clone(),
                        words,
                        cx,
                    )))
                    .child(quiet(cx.short(file.changed), cx))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named(format!("file {}", file.name))
            })
            .collect();
        let more = files.len() > self.names;
        Some(
            column()
                .child(self.draw_title("knowledge.search.names", files.len(), false, cx))
                .children(lines)
                .children(more.then(|| {
                    Button::new("more-names")
                        .ghost()
                        .small()
                        .label(cx.text("knowledge.search.moreNames"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.names += NAMES.1;
                            cx.notify();
                        }))
                        .named("more-names")
                }))
                .into_any_element(),
        )
    }

    fn draw_title(&self, text: &str, count: usize, more: bool, cx: &App) -> gpui::Div {
        let count = format!("{count}{}", if more { "+" } else { "" });
        row()
            .gap(px(8.))
            .py(px(6.))
            .child(heading(cx.text(text)).text_size(px(15.)))
            .child(quiet(count, cx))
    }

    fn draw_report(&self, about: &str, words: &str, cx: &App) -> Option<AnyElement> {
        let words: String = words.chars().take(120).collect();
        let output = format!("{about}:{words}");
        self.reports
            .then(|| report_button(output, "search_result", cx).into_any_element())
    }

    fn draw_answer(&self, results: &Results, cx: &mut Context<Self>) -> Option<AnyElement> {
        let paint = cx.paint();
        let words = results.request["query"].as_str().unwrap_or_default();
        let content = match self.answer.as_ref()? {
            Loaded::Waiting => quiet(cx.text("knowledge.search.answering"), cx).into_any_element(),
            Loaded::Failed(error) => {
                ows_ui::fields::problem(cx.problem(error), cx).into_any_element()
            }
            Loaded::Ready(answer) => {
                match &answer.answer {
                    Some(text) if answer.found => column()
                        .gap(px(8.))
                        // As the page has it: the words as they came.
                        .child(
                            row()
                                .items_start()
                                .gap(px(8.))
                                .child(div().flex_1().min_w_0().child(text.clone()))
                                .children(self.draw_report("search-answer", words, cx)),
                        )
                        .child(quiet(cx.text("knowledge.search.sources"), cx))
                        .children(answer.sources.iter().enumerate().map(|(at, passage)| {
                            source_line(passage, None, Some(at + 1), words, cx)
                        }))
                        .into_any_element(),
                    _ => quiet(cx.text("knowledge.search.noAnswer"), cx).into_any_element(),
                }
            }
        };
        Some(
            div()
                .relative()
                .p(px(12.))
                .rounded(px(10.))
                .bg(paint.surface_container)
                .child(content)
                .named("answer")
                .into_any_element(),
        )
    }

    fn draw_results(&self, results: &Results, cx: &mut Context<Self>) -> AnyElement {
        let page = &results.page;
        let words = results.request["query"].as_str().unwrap_or_default();
        let files = self.draw_files(results, cx);
        if files.is_none() && page.passages.is_empty() && page.next_cursor.is_none() {
            return empty(
                "search",
                cx.text("knowledge.search.empty"),
                Some(cx.text("knowledge.search.tryAgain")),
                cx,
            )
            .named("empty")
            .into_any_element();
        }
        let missing: Vec<_> = page
            .unavailable_modules
            .iter()
            .map(|module| source_name(module, cx).to_string())
            .collect();
        let missing = (!missing.is_empty()).then(|| {
            let missing = missing.join(", ");
            let text = cx.text_with("knowledge.search.partial", &[("sources", missing.into())]);
            banner("info", text, cx)
        });
        let asking = matches!(self.answer, Some(Loaded::Waiting));
        let ask = (self.can_answer == Ready::Yes && !page.passages.is_empty()).then(|| {
            Button::new("ask")
                .outline()
                .small()
                .icon(symbol("wand_stars"))
                .label(cx.text("knowledge.answer"))
                .disabled(asking)
                .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
                .named("ask")
        });
        let has_more = page.next_cursor.is_some();
        let sources = (!page.passages.is_empty() || has_more).then(|| {
            let count = page.passages.len();
            column()
                .child(
                    self.draw_title("knowledge.search.sources", count, has_more, cx)
                        .children(
                            (count > 0)
                                .then(|| self.draw_report("search", words, cx))
                                .flatten(),
                        )
                        .child(div().flex_1())
                        .children(ask),
                )
                .children(self.draw_answer(results, cx))
                .children(page.passages.iter().enumerate().map(|(at, passage)| {
                    let name = results
                        .files
                        .iter()
                        .find(|file| passage.is_file() && file.id == passage.resource.id)
                        .map(|file| file.name.clone().into());
                    div()
                        .relative()
                        .child(source_line(passage, name, None, words, cx))
                        .named(format!("result {}", at + 1))
                }))
                .children(has_more.then(|| {
                    Button::new("more-sources")
                        .ghost()
                        .small()
                        .label(cx.text("knowledge.search.more"))
                        .disabled(self.reading_more)
                        .on_click(cx.listener(|this, _, _, cx| this.read_more(cx)))
                        .named("more-sources")
                }))
        });
        column()
            .gap(px(12.))
            .children(missing)
            .children(files)
            .children(sources)
            .into_any_element()
    }
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let results = match &self.results {
            None => empty(
                "search",
                cx.text("knowledge.searchAll"),
                Some(cx.text("knowledge.hint")),
                cx,
            )
            .into_any_element(),
            Some(Loaded::Waiting) => waiting_rows(5).into_any_element(),
            Some(Loaded::Failed(error)) => {
                failed(error, cx.listener(|this, _, _, cx| this.search(cx)), cx).into_any_element()
            }
            Some(Loaded::Ready(results)) => self.draw_results(results, cx),
        };
        let in_files = (!self.line(cx).is_empty()).then(|| {
            Button::new("in-drive")
                .ghost()
                .small()
                .icon(symbol("hard_drive"))
                .label(cx.text("knowledge.inDrive"))
                .on_click(cx.listener(|this, _, window, cx| {
                    let line = this.line(cx);
                    open(Route::of(["search"]).with("q", line), window, cx);
                }))
                .named("in-drive")
        });
        column()
            .size_full()
            .child(
                column()
                    .flex_none()
                    .gap(px(10.))
                    .p(px(16.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .relative()
                                    .child(
                                        Input::new(&self.field)
                                            .prefix(symbol("search").size(px(18.)))
                                            .cleanable(true),
                                    )
                                    .named("find"),
                            )
                            .child(
                                Button::new("more-filters")
                                    .outline()
                                    .icon(symbol("tune"))
                                    .label(cx.text("knowledge.search.filters"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.more_filters = !this.more_filters;
                                        cx.notify();
                                    }))
                                    .named("more-filters"),
                            ),
                    )
                    .child(self.draw_sources(cx))
                    .children(
                        (self.more_filters || self.is_filtered(cx)).then(|| self.draw_filters(cx)),
                    )
                    .children(in_files.map(|button| row().child(button))),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .p(px(16.))
                        .child(results),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_days_end_with_today() {
        let zone = TimeZone::UTC;
        let today = Date::constant(2026, 3, 10);
        let day = |year, month, day| {
            let date = Date::constant(year, month, day);
            let start = TimeZone::UTC.to_timestamp(date.at(0, 0, 0, 0)).unwrap();
            Some(start.as_millisecond())
        };
        let none = (None, None);
        assert_eq!(moments("any", none, today, &zone), (None, None));
        assert_eq!(
            moments("week", none, today, &zone),
            (day(2026, 3, 4), day(2026, 3, 11))
        );
        let own = (Some(Date::constant(2026, 1, 1)), None);
        assert_eq!(
            moments("custom", own, today, &zone),
            (day(2026, 1, 1), None)
        );
    }
}

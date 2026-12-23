//! Reporting, Audit and investigation: every change and every refusal, found by who, what, when and how, each
//! record beside the list, and all of them as a file.

use super::{event, filter};
use crate::common::*;
use ows_api::admin::{AuditExport, AuditList, AuditListInput, audit_list::Audit as Record};
use std::sync::{Arc, Mutex};

pub struct Audit {
    list: Entity<Records<Record>>,
    /// What is searched by, shared with the list, which asks the server by it.
    now: Arc<Mutex<AuditListInput>>,
}

const PAGE: i64 = 50;

impl Made for Audit {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let now = Arc::new(Mutex::new(AuditListInput::default()));
        let asked = now.clone();
        let opened = on(cx, |board: &mut Board<Self>, record: Record, window, cx| {
            let id = record.id.clone();
            board
                .sheet
                .list
                .update(cx, |list, cx| list.mark(Some(id.clone()), cx));
            let audit = cx.weak_entity();
            board.beside::<Event>(id, window, cx, |_, _| Event { record, audit });
        });
        let families = filter::families(cx);
        let list = cx.new(|cx| {
            Records::<Record>::new(
                |record| record.id.clone(),
                move |api, query| {
                    let mut input = asked.lock().map(|now| now.clone()).unwrap_or_default();
                    input.query = query.words();
                    input.family = query.get("family");
                    input.before = query.after.clone();
                    input.limit = Some(PAGE);
                    let rows = api.call::<AuditList>(&input)?;
                    let full = rows.len() as i64 == PAGE;
                    let next = rows.last().map(|last| last.id.clone()).filter(|_| full);
                    Ok(Batch { rows, next })
                },
                window,
                cx,
            )
            .column("admin.audit.who", event::actor)
            .drawn(|record, cx| two(event::actor(record, cx), event::acted_text(record, cx), cx))
            .column("admin.audit.capability", |record, _| {
                record.capability.clone().into()
            })
            .drawn(|record, cx| two(record.capability.clone(), event::about(record), cx))
            .column("admin.audit.outcome", |record, cx| {
                cx.text(&format!("admin.outcome.{}", record.outcome))
            })
            .drawn(event::outcome)
            .wide(120.)
            .column("admin.audit.through", event::channel)
            .wide(130.)
            .column("admin.audit.when", |record, cx| when(Some(record.at), cx))
            .wide(170.)
            .asked("admin.audit.searchHint", window, cx)
            .filtered("family", families)
            .opens(move |record, window, cx| opened(record.clone(), window, cx))
            .says("history", "admin.audit.none", None)
        });
        Self { list, now }
    }
}

impl Audit {
    fn set(board: &mut Board<Self>, input: AuditListInput, cx: &mut Context<Board<Self>>) {
        if let Ok(mut now) = board.sheet.now.lock() {
            *now = input;
        }
        board.sheet.list.update(cx, |list, cx| list.again(cx));
        cx.notify();
    }
    fn now(board: &Board<Self>, cx: &App) -> AuditListInput {
        let mut now = board
            .sheet
            .now
            .lock()
            .map(|now| now.clone())
            .unwrap_or_default();
        let query = board.sheet.list.read(cx).query();
        now.query = query.words();
        now.family = query.get("family");
        now
    }
    fn export(
        board: &mut Board<Self>,
        format: &'static str,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) {
        // The export takes the same filters as the list, and a format.
        let filter = serde_json::to_value(Self::now(board, cx));
        let work = move |api: &Api| {
            let mut input = filter.unwrap_or_default();
            input["format"] = format.into();
            let file = api.call_value(<AuditExport as ows_api::Capability>::ID, &input)?;
            let content = file["content"].as_str().unwrap_or_default().to_owned();
            Ok((file["name"].as_str().unwrap_or("audit").to_owned(), content))
        };
        board.act_then(window, cx, work, |_, (name, content), window, cx| {
            files::keep(&name, content.into_bytes(), window, cx);
        });
    }
}

impl Sheet for Audit {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.audit.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.audit.copiesLeft"))
    }
    fn width(&self) -> f32 {
        1200.
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![
            also(
                "export-json",
                "admin.audit.exportJson",
                cx,
                |board, window, cx| {
                    Self::export(board, "json", window, cx);
                },
            ),
            also(
                "export-csv",
                "admin.audit.exportCsv",
                cx,
                |board, window, cx| {
                    Self::export(board, "csv", window, cx);
                },
            ),
            first(
                "filters",
                "admin.audit.moreFilters",
                cx,
                |board, window, cx| {
                    let now = Self::now(board, cx);
                    let family = now.family.clone().unwrap_or_default();
                    let form = filter::form(&now, &family, window, cx);
                    let zone = cx.clock().now().time_zone().clone();
                    let ask = asking("admin.audit.moreFilters", "admin.audit.apply", cx);
                    let work =
                        move |_: &Api, given: &Given| Ok(filter::given(given, &family, &zone));
                    board.ask_then(ask, form, window, cx, work, |board, input, _, cx| {
                        Self::set(board, input, cx);
                    });
                },
            ),
        ]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let chips = filter::chips(&Self::now(board, cx), cx);
        let mut above: Parts = vec![];
        if !chips.is_empty() {
            let clear = press("clear", "admin.audit.clearAdvanced", cx)
                .ghost()
                .small()
                .on_click(cx.listener(|board, _, _, cx| {
                    Self::set(board, AuditListInput::default(), cx);
                }));
            let chips = chips.into_iter().enumerate().map(|(at, (words, off))| {
                Button::new(("filter", at))
                    .outline()
                    .small()
                    .label(words)
                    .child(symbol("close"))
                    .on_click(cx.listener(move |board, _, _, cx| {
                        let mut now = Self::now(board, cx);
                        off(&mut now);
                        Self::set(board, now, cx);
                    }))
            });
            above.push(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(chips)
                    .child(clear)
                    .into_any_element(),
            );
        }
        filling(above, board.sheet.list.clone())
    }
    /// A link from another page names what it is about.
    fn went(board: &mut Board<Self>, _: &mut Window, cx: &mut Context<Board<Self>>) {
        let asked = filter::of(&board.at);
        if asked == AuditListInput::default() {
            return;
        }
        if let Some(family) = asked.family.clone() {
            let list = &board.sheet.list;
            list.update(cx, |list, cx| list.filter("family", family, cx));
        }
        Self::set(board, asked, cx);
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

/// A record, beside the list, and what else belongs to the same person, thing or piece of work.
struct Event {
    record: Record,
    audit: gpui::WeakEntity<Board<Audit>>,
}
impl Sheet for Event {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.record.capability.clone().into()
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let record = &board.sheet.record;
        let follow =
            |id: &'static str, label: &str, input: AuditListInput, cx: &Context<Board<Self>>| {
                also(id, label, cx, move |board: &mut Board<Self>, _, cx| {
                    let input = input.clone();
                    let audit = board.sheet.audit.clone();
                    let _ = audit.update(cx, |audit, cx| Audit::set(audit, input, cx));
                })
            };
        let operation = record.operation.as_ref();
        let resource = operation.and_then(|operation| operation.resource.as_ref());
        let resource = resource.map(|resource| resource.id.clone());
        let mut related: Parts = vec![];
        if let Some(id) = &record.actor.id {
            let input = AuditListInput {
                actor: Some(id.clone()),
                ..Default::default()
            };
            related.push(follow("same-actor", "admin.audit.filterActor", input, cx));
        }
        if let Some(id) = resource {
            let input = AuditListInput {
                resource: Some(id),
                ..Default::default()
            };
            related.push(follow(
                "same-resource",
                "admin.audit.filterResource",
                input,
                cx,
            ));
        }
        if let Some(id) = &record.task {
            let input = AuditListInput {
                task: Some(id.clone()),
                ..Default::default()
            };
            related.push(follow("same-task", "admin.audit.filterTask", input, cx));
        }
        if let Some(id) = &record.operation_id {
            let input = AuditListInput {
                operation: Some(id.clone()),
                ..Default::default()
            };
            related.push(follow(
                "same-operation",
                "admin.audit.filterOperation",
                input,
                cx,
            ));
        }
        Body::Parts(vec![
            facts(event::details(record, cx), cx).into_any_element(),
            row()
                .flex_wrap()
                .gap(px(8.))
                .children(related)
                .into_any_element(),
        ])
    }
}

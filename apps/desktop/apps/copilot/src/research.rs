//! Reports on a question, put together from everything the person may read, with where each part is from.

use crate::tools::cited;
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Window, div, prelude::*,
};
use gpui_component::Disableable;
use ows_api::copilot::{
    ResearchCreate, ResearchCreateInput, ResearchList, ResearchListInput, research_list::Report,
};
use ows_ui::{
    Named, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press_first, reading},
    cards::{block, front, line, lines},
    form::Form,
    markdown::markdown,
    open,
    parts::{Ask, Parts, empty, quiet},
};

const LIMIT: i64 = 20;

pub struct Research;

impl Sheet for Research {
    type Read = Vec<Report>;
    const FOLLOWS: &'static [&'static str] = &["copilot.research."];

    fn read(&self, _: &Route, _: &App) -> Reading<Vec<Report>> {
        reading(|api| {
            let input = ResearchListInput { limit: Some(LIMIT) };
            Ok(api.call::<ResearchList>(&input)?.reports)
        })
    }
    fn title(&self, _: Option<&Vec<Report>>, cx: &App) -> SharedString {
        cx.text("copilot.bp29.research.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.bp29.research.subtitle"))
    }
    fn actions(board: &Board<Self>, _: &Vec<Report>, cx: &mut Context<Board<Self>>) -> Parts {
        let new = press_first("new-report", "copilot.own.newReport", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| create(board, window, cx)));
        vec![new.into_any_element()]
    }

    fn draw(
        _: &Board<Self>,
        read: &Vec<Report>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        if read.is_empty() {
            let none = cx.text("copilot.own.noReports");
            return Body::Parts(vec![empty("search", none, None, cx).into_any_element()]);
        }
        let rows = read.iter().map(|report| {
            let name = SharedString::from(format!("report {}", report.title));
            let when = quiet(cx.clock().short(report.created_at as i64), cx);
            let shown = report.clone();
            let icon = Some(front("description", cx));
            let under = [SharedString::from(&report.query)];
            div()
                .id(SharedString::from(&report.id))
                .relative()
                .w_full()
                .cursor_pointer()
                .child(line(
                    icon,
                    &report.title,
                    under,
                    vec![when.into_any_element()],
                    cx,
                ))
                .on_click(cx.listener(move |board, _, window, cx| {
                    show(board, shown.clone(), window, cx);
                }))
                .named(name)
                .into_any_element()
        });
        let rows = lines(rows.collect(), cx);
        let list = block(cx.text("copilot.bp29.research.history"), None, vec![], cx).child(rows);
        Body::Parts(vec![list.into_any_element()])
    }
}

fn show(
    board: &mut Board<Research>,
    report: Report,
    window: &mut Window,
    cx: &mut Context<Board<Research>>,
) {
    board.beside(report.id.clone(), window, cx, |_, _| Written { report });
}

fn create(board: &mut Board<Research>, window: &mut Window, cx: &mut Context<Board<Research>>) {
    let form = Form::new(window, cx, |form| {
        let hint = form.app().text("copilot.bp29.research.queryPlaceholder");
        form.lines("query", "copilot.bp29.research.query", "")
            .needed()
            .hint(hint);
        form.yes(
            "connectors",
            "copilot.bp29.research.includeConnectors",
            true,
        );
        form.yes("export", "copilot.bp29.research.exportToDoc", false);
        form.note("copilot.own.takesTime");
    });
    let ask = Ask::new(
        cx.text("copilot.own.newReport"),
        cx.text("copilot.bp29.research.run"),
    )
    .width(560.);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        |api, given| {
            api.call::<ResearchCreate>(&ResearchCreateInput {
                query: given.text("query"),
                include_connectors: Some(given.yes("connectors")),
                export_to_doc: Some(given.yes("export")),
                ..Default::default()
            })
        },
        |board, made, window, cx| show(board, made.report, window, cx),
    );
}

/// One report.
struct Written {
    report: Report,
}

impl Sheet for Written {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        ows_ui::board::nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.report.title.clone().into()
    }
    fn actions(board: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        let file = board.sheet.report.exported_file_id.clone();
        let file = file.map(|id| {
            press_first("open-report", "copilot.bp29.research.openDoc", cx)
                .on_click(move |_, window, cx| open(Route::of(["file", &id]), window, cx))
                .into_any_element()
        });
        file.into_iter().collect()
    }

    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let report = &board.sheet.report;
        let mut parts: Vec<AnyElement> = vec![
            quiet(&report.query, cx).into_any_element(),
            markdown("report-summary", report.summary.clone(), cx).into_any_element(),
        ];
        parts.extend(report.sections.iter().enumerate().map(|(at, section)| {
            let id = SharedString::from(format!("report-section-{at}"));
            block(&section.heading, None, vec![], cx)
                .child(markdown(id, section.body.clone(), cx))
                .into_any_element()
        }));
        let sources = report.citations.iter().map(|one| {
            let flagged = one.injection_flagged == Some(true);
            let source = one.connection_name.as_ref().unwrap_or(&one.source);
            (
                one.title.clone(),
                source.clone(),
                one.excerpt.clone(),
                flagged,
            )
        });
        parts.extend(cited(sources, cx));
        Body::Parts(parts)
    }
}

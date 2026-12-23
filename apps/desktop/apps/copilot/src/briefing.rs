//! The day in a few words: what the calendar, the tasks, the mail and the files hold. It is spoken in the browser.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use gpui_component::Disableable;
use ows_api::copilot::{
    BriefingDaily, BriefingDailyInput, BriefingList, BriefingListInput,
    briefing_list::Briefing as Brief,
};
use ows_ui::{
    Named, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, front, line, lines, note},
    markdown::markdown,
    parts::{Parts, card, empty},
    workspace::open_in_browser,
};

pub struct Briefing;

impl Sheet for Briefing {
    type Read = Option<Brief>;
    const FOLLOWS: &'static [&'static str] = &["copilot.briefing."];

    fn read(&self, _: &Route, _: &App) -> Reading<Option<Brief>> {
        reading(|api| {
            let input = BriefingListInput { limit: Some(1) };
            Ok(api
                .call::<BriefingList>(&input)?
                .briefings
                .into_iter()
                .next())
        })
    }
    fn title(&self, _: Option<&Option<Brief>>, cx: &App) -> SharedString {
        cx.text("copilot.bp29.mode.briefing")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.bp29.briefing.subtitle"))
    }
    fn actions(board: &Board<Self>, read: &Option<Brief>, cx: &mut Context<Board<Self>>) -> Parts {
        let mut actions = vec![];
        if read.as_ref().is_some_and(|brief| brief.spoken) {
            let listen = press("listen", "copilot.own.listen", cx).on_click(|_, _, cx| {
                open_in_browser(&Route::of(["copilot", "briefing"]), cx);
            });
            actions.push(listen.into_any_element());
        }
        let refresh = read.is_some();
        let label = if refresh { "refresh" } else { "generate" };
        let make = press_first(
            "make-briefing",
            &format!("copilot.bp29.briefing.{label}"),
            cx,
        )
        .loading(board.busy)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let input = BriefingDailyInput {
                refresh: Some(refresh),
                ..Default::default()
            };
            board.act("", window, cx, move |api| api.call::<BriefingDaily>(&input));
        }));
        actions.push(make.into_any_element());
        actions
    }

    fn draw(
        _: &Board<Self>,
        read: &Option<Brief>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Some(brief) = read else {
            let none = cx.text("copilot.bp29.briefing.empty");
            return Body::Parts(vec![empty("schedule", none, None, cx).into_any_element()]);
        };
        let day = brief.day.parse::<jiff::civil::Date>();
        let day = day.map_or_else(|_| brief.day.clone(), |day| cx.clock().day_of(day));
        let day = cx.text_with("copilot.bp29.briefing.forDay", &[("day", day.into())]);
        let summary = card(cx)
            .relative()
            .p(px(14.))
            .child(markdown("briefing", brief.summary.clone(), cx))
            .named("briefing");
        let mut parts: Vec<AnyElement> = vec![
            block(day, None, vec![], cx)
                .child(summary)
                .into_any_element(),
        ];
        let silent = brief.speech_unavailable_reason.as_ref();
        parts.extend(silent.filter(|_| !brief.spoken).map(|reason| {
            let given = [("reason", reason.into())];
            let text = cx.text_with("copilot.bp29.briefing.speechUnavailable", &given);
            note("info", text, Tone::Plain, cx).into_any_element()
        }));
        if !brief.highlights.is_empty() {
            let rows = brief.highlights.iter().map(|one| {
                let icon = match one.app.as_str() {
                    "calendar" => "calendar_today",
                    "todos" | "tasks" => "checklist",
                    "mail" => "mail",
                    _ => "description",
                };
                let under = Some(SharedString::from(&one.detail));
                let under = under.filter(|text| !text.is_empty());
                line(Some(front(icon, cx)), &one.title, under, vec![], cx).into_any_element()
            });
            let rows = lines(rows.collect(), cx);
            let title = cx.text("copilot.bp29.briefing.highlights");
            parts.push(
                block(title, None, vec![], cx)
                    .child(rows)
                    .into_any_element(),
            );
        }
        let script = div().child(SharedString::from(&brief.script));
        let title = cx.text("copilot.bp29.briefing.script");
        parts.push(
            block(title, None, vec![], cx)
                .child(script)
                .into_any_element(),
        );
        Body::Parts(parts)
    }
}

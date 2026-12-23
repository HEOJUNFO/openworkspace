//! Making one permission smaller: fewer acts, an earlier end, or asking before each use. To allow more, the app asks.

use crate::{access::Access, phrase};
use gpui::{Context, SharedString, Window};
use jiff::{Timestamp, civil::Date};
use ows_api::identity::{AppGrantNarrow, AppGrantNarrowInput, agent_list::Item};
use ows_ui::{
    When, Words,
    board::Board,
    form::{Choice, Form},
    parts::Ask,
};

pub fn ask(
    board: &mut Board<Access>,
    item: Item,
    phrase: SharedString,
    window: &mut Window,
    cx: &mut Context<Board<Access>>,
) {
    let zone = cx.clock().now().time_zone().clone();
    let end = item.expires_at.and_then(|end| {
        let end = Timestamp::from_millisecond(end).ok()?;
        Some(end.to_zoned_datetime(zone.clone()).date().to_string())
    });
    let form = Form::new(window, cx, |form| {
        form.note_of(phrase).note("agents.narrowLead");
        if item.acts.len() > 1 {
            let acts = item.acts.iter();
            let acts = acts.map(|act| {
                let said = phrase::act(act, "", form.app()).trim().to_owned();
                Choice::from((&**act, said))
            });
            let acts = acts.collect();
            form.ticks("acts", "agents.narrowActs", item.acts.clone(), acts);
        }
        form.day("end", "agents.narrowEnd", end.as_deref());
        if !item.confirm {
            form.yes("ask", "agents.narrowConfirm", false);
        }
    });
    let title = cx.text("agents.narrowTitle");
    let ask = Ask::new(title, cx.text("agents.save")).width(520.);
    board.ask(
        ask,
        form,
        "agents.own.narrowed",
        window,
        cx,
        move |api, given| {
            let acts = given.many("acts");
            let fewer = !acts.is_empty() && acts.len() < item.acts.len();
            // The end of the chosen day, and never later than the permission already ends.
            let day = given.some("end").and_then(|day| day.parse::<Date>().ok());
            let day =
                day.and_then(|day| day.at(23, 59, 59, 0).to_zoned_datetime(zone.clone()).ok());
            let day = day.map(|day| day.timestamp().as_millisecond());
            let day = match (day, item.expires_at) {
                (Some(day), Some(end)) => Some(day.min(end)),
                (day, _) => day,
            };
            api.call::<AppGrantNarrow>(&AppGrantNarrowInput {
                id: item.id.clone(),
                acts: fewer.then_some(acts),
                expires_at: day.filter(|day| Some(*day) != item.expires_at),
                confirm: given.yes("ask").then_some(true),
            })
        },
    );
}

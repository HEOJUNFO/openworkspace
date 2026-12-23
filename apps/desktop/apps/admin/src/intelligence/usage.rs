//! AI models, Usage: every call of a model, whose it was and what it cost.

use super::{dollars, page::Intelligence};
use crate::common::*;
use ows_api::models::{UsageList, UsageListInput, usage_list::Usage};

const OUTCOMES: [&str; 6] = [
    "done",
    "failed",
    "rate_limited",
    "timeout",
    "waited",
    "cancelled",
];
pub const METERS: [&str; 7] = [
    "conversation",
    "onItsOwn",
    "meetingHost",
    "spaceAgent",
    "organizationAgent",
    "service",
    "replay",
];
const PAGE: usize = 50;

fn who_called(call: &Usage) -> String {
    let name = call.actor.get("name").and_then(Value::as_str);
    name.unwrap_or_default().to_owned()
}
fn tokens(call: &Usage, cx: &App) -> SharedString {
    let written =
        |count: Option<i64>| count.map_or_else(|| "\u{2014}".to_owned(), ows_ui::texts::grouped);
    let given = [
        ("input", written(call.input_tokens).into()),
        ("output", written(call.output_tokens).into()),
    ];
    cx.text_with("admin.models.usage.tokensValue", &given)
}
fn cost(call: &Usage) -> SharedString {
    call.cost_micros
        .map_or_else(|| "\u{2014}".to_owned(), dollars)
        .into()
}

pub fn list(window: &mut Window, cx: &mut Context<Board<Intelligence>>) -> Entity<Records<Usage>> {
    let outcomes = choices("admin.models.outcome.", OUTCOMES, cx);
    let meters = choices("admin.models.meter.", METERS, cx);
    let outcomes = all_and("admin.models.usage.every", outcomes, cx);
    let meters = all_and("admin.models.usage.everyMeter", meters, cx);
    cx.new(|cx| {
        Records::<Usage>::new(
            |call| call.id.clone(),
            |api, query| {
                // The next page begins after the last call that was read: its moment, and its id among that moment's.
                let after = query
                    .after
                    .as_deref()
                    .and_then(|after| after.split_once('/'));
                let rows = api.call::<UsageList>(&UsageListInput {
                    outcome: query.get("outcome"),
                    meter: query.get("meter"),
                    before: after.and_then(|(at, _)| at.parse().ok()),
                    before_id: after.map(|(_, id)| id.to_owned()),
                    limit: Some(PAGE as i64),
                    ..Default::default()
                })?;
                let last = rows.last().filter(|_| rows.len() == PAGE);
                let next = last.map(|last| format!("{}/{}", last.at, last.id));
                Ok(Batch { rows, next })
            },
            window,
            cx,
        )
        .column("admin.models.usage.when", |call, cx| {
            cx.long(call.at as i64)
        })
        .wide(150.)
        .column("admin.models.uses.use", |call, _| call.r#use.clone().into())
        .drawn(|call, cx| {
            let attempt = call.attempt.to_string();
            let again = with("admin.models.usage.fallback", "count", attempt, cx);
            let again = if call.attempt > 0 { again } else { "".into() };
            two(call.r#use.clone(), again, cx)
        })
        .column("admin.models.usage.who", |call, _| who_called(call).into())
        .wide(130.)
        .column("admin.models.usage.meter", |call, cx| {
            cx.text(&format!("admin.models.meter.{}", call.meter))
        })
        .drawn(|call, cx| {
            let meter = cx.text(&format!("admin.models.meter.{}", call.meter));
            let app = call.app.as_ref().map(|app| app.name.clone());
            let app = app.map(|app| with("admin.models.usage.through", "app", app, cx));
            two(meter, app.unwrap_or_default(), cx)
        })
        .wide(170.)
        .column("admin.models.models.model", |call, _| {
            call.model.clone().into()
        })
        .drawn(|call, cx| {
            let connection = call.connection_name.as_ref().unwrap_or(&call.connection);
            two(call.model.clone(), connection.clone(), cx)
        })
        .wide(150.)
        .column("admin.models.usage.tokens", tokens)
        .wide(110.)
        .column("admin.models.usage.cost", |call, _| cost(call))
        .wide(80.)
        .column("admin.models.usage.time", |call, cx| {
            let seconds = format!("{:.1}", call.duration_ms as f64 / 1000.);
            with("admin.models.usage.seconds", "seconds", seconds, cx)
        })
        .wide(70.)
        .column("admin.models.usage.outcome", |call, cx| {
            cx.text(&format!("admin.models.outcome.{}", call.outcome))
        })
        .drawn(|call, cx| {
            let tone = if call.outcome == "done" {
                Tone::Good
            } else {
                Tone::Bad
            };
            chip_in(
                cx.text(&format!("admin.models.outcome.{}", call.outcome)),
                tone,
                cx,
            )
        })
        .wide(110.)
        .filtered("outcome", outcomes)
        .filtered("meter", meters)
        .opens(|call, window, cx| {
            let Some(detail) = call.detail.clone() else {
                return;
            };
            let title = call.r#use.clone();
            tell(title, 560., move |_, _| words(detail.clone()), window, cx);
        })
        .says("smart_toy", "admin.models.usage.none", None)
        .saves("model-usage")
    })
}

//! How the agent works on its own: whether it does, in which hours, how often it looks, and what that costs.

use crate::rules::{BACKGROUND, Groups, groups, name, rule, rules};
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, SharedString, Window};
use gpui_component::Disableable;
use ows_api::copilot::{
    AgentStatus, AgentStatusInput, AgentStatusOutput, WakeGet, WakeGetInput, WakeGetOutput,
    WakePreview, WakePreviewInput, WakeSet, WakeSetInput, policy_get::Policy,
};
use ows_ui::{
    Route, Words,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{Tone, block, meter},
    form::Form,
    open,
    parts::{Ask, quiet},
};

/// The longest time between two looks: a day.
const LONGEST: i64 = 1440;

pub struct Background;

pub struct Working {
    rules: Vec<Policy>,
    groups: Groups,
    status: AgentStatusOutput,
    wake: Option<WakeGetOutput>,
}

/// The shortest time the person may choose. Their own choice hides the schedule above it: then the server says no.
fn shortest(wake: &WakeGetOutput) -> Option<i64> {
    match (wake.min_source.as_str(), wake.source.as_str()) {
        ("default", "user") => None,
        ("default", _) => Some(wake.effective_minutes),
        _ => Some(wake.min_minutes),
    }
}

fn source(wake: &WakeGetOutput, cx: &App) -> SharedString {
    cx.text(match wake.source.as_str() {
        "default" => "copilot.profile.source.default",
        "user" => "copilot.profile.source.person",
        "organization" => "copilot.profile.source.organization",
        "department" => "copilot.adminControls.cadence.scopeDepartment",
        "group" => "copilot.adminControls.scope.group",
        _ => "copilot.profile.source.deployment",
    })
}

impl Sheet for Background {
    type Read = Working;
    const FOLLOWS: &'static [&'static str] = &["copilot."];

    fn read(&self, _: &Route, _: &App) -> Reading<Working> {
        reading(|api| {
            Ok(Working {
                rules: rules(api)?,
                groups: groups(api),
                status: api.call::<AgentStatus>(&AgentStatusInput::default())?,
                wake: api.call::<WakeGet>(&WakeGetInput::default()).ok(),
            })
        })
    }
    fn title(&self, _: Option<&Working>, cx: &App) -> SharedString {
        cx.text("copilot.work.title")
    }

    fn draw(
        board: &Board<Self>,
        read: &Working,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let status = &read.status;
        let given = [("name", (&status.agent.name).into())];
        let lead = cx.text_with("copilot.work.preferencesLead", &given);
        let on = read.rules.iter().find(|one| name(one) == BACKGROUND);
        let on = on.map(|one| rule(one, &read.groups, cx));
        let title = cx.text("copilot.work.title");
        let mut parts = vec![
            block(title, Some(lead), vec![], cx)
                .children(on)
                .into_any_element(),
            hours(status, cx),
        ];
        parts.extend(read.wake.as_ref().map(|wake| cadence(board, wake, cx)));
        let budget = &status.budget;
        let used = [("used", budget.used.into()), ("limit", budget.limit.into())];
        let share = budget.used as f64 / budget.limit.max(1) as f64;
        let tone = if share < 0.8 { Tone::Good } else { Tone::Look };
        let used = cx.text_with("copilot.work.budgetUsed", &used);
        parts.push(
            block(cx.text("copilot.work.budget"), Some(used), vec![], cx)
                .child(meter(share, tone, cx))
                .into_any_element(),
        );
        Body::Parts(parts)
    }
}

fn hours(status: &AgentStatusOutput, cx: &App) -> AnyElement {
    let hours = &status.hours;
    let spans = hours.hours.iter().filter_map(|span| {
        Some(format!(
            "{}\u{2013}{}",
            span.start.as_ref()?,
            span.end.as_ref()?
        ))
    });
    let given = [
        ("hours", spans.collect::<Vec<_>>().join(", ").into()),
        ("zone", (&hours.time_zone).into()),
    ];
    let own = hours.source == "calendar";
    let which = if own { "hoursCalendar" } else { "hoursDefault" };
    let text = cx.text_with(&format!("copilot.work.{which}"), &given);
    let calendar = press("set-hours", "copilot.work.hoursOpen", cx)
        .on_click(|_, window, cx| open(Route::of(["calendar"]), window, cx));
    let title = cx.text("copilot.work.settingsTitle");
    block(title, None, vec![calendar.into_any_element()], cx)
        .child(quiet(text, cx))
        .into_any_element()
}

fn set(
    board: &mut Board<Background>,
    wake_minutes: Option<i64>,
    expected_version: i64,
    window: &mut Window,
    cx: &mut Context<Board<Background>>,
) {
    let input = WakeSetInput {
        wake_minutes,
        expected_version,
    };
    board.act("copilot.work.cadenceSaved", window, cx, move |api| {
        api.call::<WakeSet>(&input)
    });
}

fn cadence(
    board: &Board<Background>,
    wake: &WakeGetOutput,
    cx: &mut Context<Board<Background>>,
) -> AnyElement {
    let source = source(wake, cx);
    let lead = match shortest(wake) {
        Some(least) => {
            let given = [("min", least.into()), ("source", source.to_string().into())];
            cx.text_with("copilot.work.cadenceFloor", &given)
        }
        None => source,
    };
    let minutes = wake.own_minutes.unwrap_or(wake.effective_minutes);
    let version = wake.own_version;
    let locked = wake.locked.as_ref().map(|locked| {
        let given = [("reason", (&locked.reason).into())];
        quiet(cx.text_with("copilot.profile.locked", &given), cx)
    });
    let mut actions = vec![];
    if wake.locked.is_none() {
        if wake.own_minutes.is_some() {
            let reset = press("reset-cadence", "copilot.work.cadenceReset", cx)
                .disabled(board.busy)
                .on_click(cx.listener(move |board, _, window, cx| {
                    set(board, None, version, window, cx);
                }));
            actions.push(reset.into_any_element());
        }
        let least = shortest(wake).unwrap_or(1);
        let change = press("change-cadence", "copilot.work.cadenceChange", cx)
            .disabled(board.busy || least > LONGEST)
            .on_click(cx.listener(move |board, _, window, cx| {
                change(board, minutes, least, version, window, cx);
            }));
        actions.push(change.into_any_element());
    }
    let every = [("count", minutes.into())];
    let every = cx.text_with("copilot.work.cadenceEvery", &every);
    block(
        cx.text("copilot.work.cadenceTitle"),
        Some(lead),
        actions,
        cx,
    )
    .child(gpui::div().child(every))
    .children(locked)
    .into_any_element()
}

/// Asks for the minutes, and says beforehand what they cost.
fn change(
    board: &mut Board<Background>,
    minutes: i64,
    least: i64,
    version: i64,
    window: &mut Window,
    cx: &mut Context<Board<Background>>,
) {
    let form = Form::new(window, cx, |form| {
        let range = [("min", least.into())];
        let range = form.app().text_with("copilot.work.cadenceRange", &range);
        form.number(
            "minutes",
            "copilot.work.cadenceInterval",
            Some(minutes as f64),
        )
        .needed();
        form.note_of(range);
        form.check(
            "cost",
            "copilot.work.cadenceCost",
            |api, given| {
                api.call::<WakePreview>(&WakePreviewInput {
                    scope: Some("person".into()),
                    wake_minutes: given.whole("minutes").unwrap_or_default(),
                    ..Default::default()
                })
            },
            |preview, cx| {
                let spend = format!("${:.2}", preview.estimated_monthly_spend_usd);
                let given = [
                    ("wakes", preview.total_wakes_per_month.into()),
                    ("spend", spend.into()),
                ];
                cx.text_with("copilot.work.cadencePreview", &given)
            },
        );
    });
    let ask = Ask::new(
        cx.text("copilot.work.cadenceTitle"),
        cx.text("copilot.profile.save"),
    );
    board.ask(
        ask,
        form,
        "copilot.work.cadenceSaved",
        window,
        cx,
        move |api, given| {
            api.call::<WakeSet>(&WakeSetInput {
                wake_minutes: given.whole("minutes"),
                expected_version: version,
            })
        },
    );
}

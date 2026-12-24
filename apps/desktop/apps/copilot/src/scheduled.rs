//! What the assistant does again and again: the actions the person planned, the brief before a meeting, and the daily
//! report to a colleague.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, px,
};
use gpui_component::{Disableable, button::ButtonVariants, switch::Switch};
use jiff::civil::Time;
use ows_api::{
    automation::{
        FlowDelete, FlowDeleteInput, FlowTurnoff, FlowTurnoffInput, FlowTurnon, FlowTurnonInput,
        SchedulePreview, SchedulePreviewInput, SchedulePreviewOutput,
    },
    copilot::{
        DailyreportConfirm, DailyreportConfirmInput, DailyreportGet, DailyreportGetInput,
        DailyreportGetOutput, DailyreportRevoke, DailyreportRevokeInput, MeetingprepConfigure,
        MeetingprepConfigureInput, MeetingprepFormat, MeetingprepFormatInput, MeetingprepSettings,
        MeetingprepSettingsInput, MeetingprepSettingsOutput, ScheduleCreate, ScheduleCreateInput,
        ScheduleList, ScheduleListInput, ScheduleListOutput, schedule_list::Action,
    },
};
use ows_ui::{
    Named, Route, When, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, front, line, lines, note, state},
    form::{Choice, Form, Given, choices},
    open,
    parts::{Ask, column, confirm, quiet, row, toast},
    pick::Someone,
};
use std::sync::Arc;

pub struct Scheduled;

pub struct Planned {
    list: ScheduleListOutput,
    /// None where the workspace does not offer them, such as to a guest.
    meetings: Option<MeetingprepSettingsOutput>,
    report: Option<DailyreportGetOutput>,
}

const TOOLS: [(&str, &str); 4] = [
    ("drive", "drive.file.list"),
    ("chat", "chat.message.list"),
    ("calendar", "calendar.event.list"),
    ("todos", "todos.item.list"),
];

/// The rule of cron a preset stands for.
pub fn cron(given: &Given) -> String {
    let time = given.text("time");
    let (hour, minute) = time.split_once(':').unwrap_or(("9", "0"));
    let number = |text: &str| text.parse::<u8>().unwrap_or_default();
    let (hour, minute) = (number(hour), number(minute));
    match given.text("recurrence").as_str() {
        "custom" => given.text("cron"),
        "daily" => format!("{minute} {hour} * * *"),
        "weekly" => format!("{minute} {hour} * * {}", given.text("weekday")),
        "monthly" => format!("{minute} {hour} {} * *", given.text("day")),
        _ => format!("{minute} {hour} * * 1-5"),
    }
}

/// A rule as a person says it, where it is one of the presets.
fn rhythm(rule: &str, cx: &App) -> String {
    let parts: Vec<_> = rule.split(' ').collect();
    let [minute, hour, day, "*", weekday] = parts[..] else {
        return rule.into();
    };
    let time = format!("{hour}:{minute}");
    let Ok(time) = jiff::fmt::strtime::parse("%H:%M", time).and_then(|time| time.to_time()) else {
        return rule.into();
    };
    let named = |id: &str| cx.text(&format!("copilot.scheduled.{id}")).to_string();
    let number = |text: &str| text.parse::<u8>().is_ok();
    let when = match (day, weekday) {
        ("*", "*") => named("preset.daily"),
        ("*", "1-5") => named("preset.weekdays"),
        ("*", day) if number(day) => named(&format!("day.{day}")),
        (day, "*") if number(day) => format!("{} {day}", named("dayOfMonth")),
        _ => return rule.into(),
    };
    format!("{when} {}", cx.clock().time_as(time))
}

/// Every half hour of the day, and the time that is set where it is another.
pub fn times(set: &str, cx: &App) -> Vec<Choice> {
    let clock = cx.clock();
    let mut times: Vec<_> = (0..48i8)
        .map(|half| Time::constant(half / 2, half % 2 * 30, 0, 0))
        .collect();
    if let Ok(set) = set.parse::<Time>()
        && !times.contains(&set)
    {
        times.push(set);
        times.sort();
    }
    let choice = |time: Time| (time.strftime("%H:%M").to_string(), clock.time_as(time));
    times.into_iter().map(|time| choice(time).into()).collect()
}
/// The time zones there are, the one that is set first.
pub fn zones(set: &str) -> Vec<Choice> {
    let zones = jiff::tz::db().available().map(|zone| zone.to_string());
    let others = zones.filter(|zone| zone != set);
    let zones = std::iter::once(set.to_owned()).chain(others);
    zones.map(|zone| (zone.clone(), zone).into()).collect()
}
pub fn zone_here(cx: &App) -> String {
    let now = cx.clock().now();
    now.time_zone().iana_name().unwrap_or("UTC").to_owned()
}

/// A time as the calendar says it, in the time zone it is meant in: `2027-01-04T09:00`.
fn local(text: &str, cx: &App) -> String {
    let time = text.parse::<jiff::civil::DateTime>();
    time.map_or(text.to_owned(), |time| {
        let clock = cx.clock();
        format!(
            "{} {}",
            clock.day_of(time.date()),
            clock.time_as(time.time())
        )
    })
}

fn runs(preview: SchedulePreviewOutput, cx: &App) -> SharedString {
    let runs = preview.occurrences.iter().take(3).map(|run| {
        let shown = run.shown_as.as_ref().unwrap_or(&run.occurrence);
        if run.at.is_some() {
            return local(shown, cx);
        }
        let given = [("time", local(&run.occurrence, cx).into())];
        cx.text_with("copilot.scheduled.skipped", &given).into()
    });
    let runs: Vec<String> = runs.collect();
    let title = cx.text("copilot.scheduled.preview");
    format!("{title} ({})\n{}", preview.time_zone, runs.join("\n")).into()
}

fn asked(given: &Given) -> ScheduleCreateInput {
    ScheduleCreateInput {
        name: given.text("name"),
        prompt: given.text("prompt"),
        cron: cron(given),
        time_zone: given.some("zone"),
        dst: Some(ows_api::copilot::schedule_create::Dst {
            skipped: given.text("skipped"),
            repeated: given.text("repeated"),
        }),
        expired: given.some("expired"),
        tools: Some(given.many("tools")),
        enabled: Some(true),
    }
}

impl Sheet for Scheduled {
    type Read = Planned;
    const FOLLOWS: &'static [&'static str] = &["automation.flow.", "automation.run.", "copilot."];

    fn read(&self, _: &Route, _: &App) -> Reading<Planned> {
        reading(|api| {
            Ok(Planned {
                list: api.call::<ScheduleList>(&ScheduleListInput::default())?,
                meetings: api
                    .call::<MeetingprepSettings>(&MeetingprepSettingsInput::default())
                    .ok(),
                report: api
                    .call::<DailyreportGet>(&DailyreportGetInput::default())
                    .ok(),
            })
        })
    }
    fn title(&self, _: Option<&Planned>, cx: &App) -> SharedString {
        cx.text("copilot.scheduled.title")
    }

    fn draw(
        board: &Board<Self>,
        read: &Planned,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![actions(board, &read.list, cx)];
        parts.extend(read.meetings.as_ref().map(|one| meetings(board, one, cx)));
        parts.extend(read.report.as_ref().map(|one| report(board, one, cx)));
        Body::Parts(parts)
    }
}

fn actions(
    board: &Board<Scheduled>,
    list: &ScheduleListOutput,
    cx: &mut Context<Board<Scheduled>>,
) -> AnyElement {
    let ready = list.availability.state == "ready";
    let full = list.active_count >= list.limit;
    let new = press_first("new-schedule", "copilot.scheduled.new", cx)
        .disabled(!ready || full || board.busy)
        .on_click(cx.listener(|board, _, window, cx| plan(board, window, cx)));
    let quota = [
        ("active", list.active_count.into()),
        ("limit", list.limit.into()),
    ];
    let quota = state(
        cx.text_with("copilot.scheduled.quota", &quota),
        Tone::Plain,
        cx,
    );
    let blocked = (!ready).then(|| {
        let why = list.availability.reason.clone().map(SharedString::from);
        let why = why.unwrap_or_else(|| cx.text("copilot.scheduled.unavailable"));
        note("info", why, Tone::Look, cx)
    });
    let limit = (ready && full).then(|| {
        let given = [("limit", list.limit.into())];
        quiet(cx.text_with("copilot.scheduled.limitReached", &given), cx)
    });
    let rows = list
        .actions
        .iter()
        .map(|action| planned(board, action, ready && !full, cx));
    let rows: Vec<_> = rows.collect();
    let none = (ready && rows.is_empty()).then(|| quiet(cx.text("copilot.scheduled.empty"), cx));
    block(
        cx.text("copilot.scheduled.title"),
        Some(cx.text("copilot.scheduled.lead")),
        vec![quota.into_any_element(), new.into_any_element()],
        cx,
    )
    .children(blocked)
    .children(limit)
    .children(none)
    .child(lines(rows, cx))
    .into_any_element()
}

fn planned(
    board: &Board<Scheduled>,
    action: &Action,
    may_begin: bool,
    cx: &mut Context<Board<Scheduled>>,
) -> AnyElement {
    let rule = [&action.cron, &action.every, &action.after];
    let rule = rule
        .into_iter()
        .flatten()
        .next()
        .cloned()
        .unwrap_or_default();
    let zone = action.time_zone.clone().unwrap_or("UTC".into());
    let given = [("rule", rhythm(&rule, cx).into()), ("zone", zone.into())];
    let mut when = cx.text_with("copilot.scheduled.rule", &given).to_string();
    if let Some(next) = action.next.as_ref().filter(|_| action.enabled) {
        let given = [("local", local(&next.occurrence, cx).into())];
        let next = cx.text_with("copilot.scheduled.nextRun", &given);
        when = format!("{when} \u{b7} {next}");
    }
    let paused = action.paused.as_ref().map(|paused| {
        cx.text_with(
            "copilot.scheduled.paused",
            &[("reason", (&paused.reason).into())],
        )
    });
    let (id, on) = (action.id.clone(), action.enabled);
    let revision = action.active_revision.unwrap_or(action.draft_revision);
    let label = if on { "pause" } else { "resume" };
    let toggle = press("toggle-schedule", &format!("copilot.scheduled.{label}"), cx)
        .disabled(board.busy || !on && !may_begin)
        .on_click(cx.listener(move |board, _, window, cx| {
            let id = id.clone();
            board.act("", window, cx, move |api| {
                if on {
                    let input = FlowTurnoffInput { id };
                    return api.call::<FlowTurnoff>(&input).map(drop);
                }
                let input = FlowTurnonInput {
                    id,
                    revision,
                    ..Default::default()
                };
                api.call::<FlowTurnon>(&input).map(drop)
            });
        }))
        .named(format!("toggle {}", action.name));
    let (id, name) = (action.id.clone(), action.name.clone());
    let delete = press("delete-schedule", "copilot.scheduled.delete", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let id = id.clone();
            let words = (
                cx.text_with("copilot.scheduled.deleteNamed", &[("name", (&name).into())]),
                cx.text("copilot.scheduled.deleteLead"),
                cx.text("copilot.scheduled.delete"),
            );
            board.sure(words, true, "", window, cx, move |api| {
                api.call::<FlowDelete>(&FlowDeleteInput { id: id.clone() })
            });
        }))
        .named(format!("delete {}", action.name));
    let flow = Route::of(["flows", "f", &action.id]);
    let flow = press("open-flow", "copilot.scheduled.openFlow", cx)
        .ghost()
        .on_click(move |_, window, cx| open(flow.clone(), window, cx));
    let last = action.last_run.as_ref().map(|run| {
        let place = Route::of(["flows", "r", &run.id]);
        let given = [
            ("state", (&run.state).into()),
            ("when", cx.clock().short(run.at as i64).into()),
        ];
        press("last-run", "copilot.scheduled.lastRun", cx)
            .label(cx.text_with("copilot.scheduled.lastRun", &given))
            .ghost()
            .on_click(move |_, window, cx| open(place.clone(), window, cx))
    });
    let stands = if on {
        ("on", Tone::Good)
    } else {
        ("off", Tone::Plain)
    };
    let stands = state(
        cx.text(&format!("copilot.scheduled.{}", stands.0)),
        stands.1,
        cx,
    );
    let under = [
        Some(action.prompt.clone().into()),
        Some(when.into()),
        paused,
    ];
    column()
        .relative()
        .child(line(
            Some(front("schedule", cx)),
            action.name.clone(),
            under.into_iter().flatten(),
            vec![stands.into_any_element()],
            cx,
        ))
        .child(
            row()
                .flex_wrap()
                .pl(px(44.))
                .pb(px(8.))
                .gap(px(8.))
                .child(toggle)
                .child(delete)
                .child(flow)
                .children(last),
        )
        .named(format!("schedule {}", action.name))
        .into_any_element()
}

/// Asks for a new action.
fn plan(board: &mut Board<Scheduled>, window: &mut Window, cx: &mut Context<Board<Scheduled>>) {
    let form = Form::new(window, cx, |form| {
        let words = form.app().language();
        let app = form.app();
        let (times, zone) = (times("09:00", app), zone_here(app));
        let presets = choices(
            "copilot.scheduled.preset.",
            ["daily", "weekdays", "weekly", "monthly", "custom"],
            app,
        );
        let week = ["1", "2", "3", "4", "5", "6", "0"];
        let week = choices("copilot.scheduled.day.", week, app);
        let skipped = choices(
            "copilot.scheduled.dstSkipped.",
            ["skip", "shiftForward"],
            app,
        );
        let repeated = choices("copilot.scheduled.dstRepeated.", ["earlier", "later"], app);
        let expired = choices("copilot.scheduled.expired.", ["cancel", "keep"], app);
        let tools = TOOLS.map(|(name, tool)| {
            Choice::from((tool, words.text(&format!("copilot.scheduled.tool.{name}"))))
        });
        let days = (1..=28).map(|day| (day.to_string(), day.to_string()).into());
        form.line("name", "copilot.scheduled.name", "")
            .needed()
            .hint(words.text("copilot.scheduled.namePlaceholder"));
        form.lines("prompt", "copilot.scheduled.prompt", "")
            .needed()
            .hint(words.text("copilot.scheduled.promptPlaceholder"));
        form.one(
            "recurrence",
            "copilot.scheduled.recurrence",
            "weekdays",
            presets,
        );
        form.one("weekday", "copilot.scheduled.weekday", "1", week)
            .when("recurrence", &["weekly"]);
        form.one("day", "copilot.scheduled.dayOfMonth", "1", days.collect())
            .when("recurrence", &["monthly"]);
        form.line("cron", "copilot.scheduled.cron", "0 9 * * 1-5")
            .needed()
            .when("recurrence", &["custom"]);
        form.one("time", "copilot.scheduled.time", "09:00", times)
            .when("recurrence", &["daily", "weekdays", "weekly", "monthly"]);
        form.check(
            "preview",
            "copilot.scheduled.preview",
            |api, given| {
                api.call::<SchedulePreview>(&SchedulePreviewInput {
                    cron: cron(given),
                    time_zone: given.some("zone"),
                    dst: Some(ows_api::automation::schedule_preview::Dst {
                        skipped: given.text("skipped"),
                        repeated: given.text("repeated"),
                    }),
                    count: Some(3),
                    ..Default::default()
                })
            },
            runs,
        );
        form.ticks("tools", "copilot.scheduled.tools", [], tools.into());
        form.heading("copilot.scheduled.advanced");
        form.pick("zone", "copilot.scheduled.timeZone", &zone, zones(&zone));
        form.one("skipped", "copilot.scheduled.dstSkipped", "skip", skipped);
        form.one(
            "repeated",
            "copilot.scheduled.dstRepeated",
            "earlier",
            repeated,
        );
        form.one("expired", "copilot.scheduled.expired", "cancel", expired);
    });
    let ask = Ask::new(
        cx.text("copilot.scheduled.formTitle"),
        cx.text("copilot.scheduled.create"),
    );
    board.ask(ask.width(560.), form, "", window, cx, |api, given| {
        api.call::<ScheduleCreate>(&asked(given))
    });
}

fn meetings(
    board: &Board<Scheduled>,
    setting: &MeetingprepSettingsOutput,
    cx: &mut Context<Board<Scheduled>>,
) -> AnyElement {
    let version = setting.version;
    let prepare = Switch::new("prepare")
        .checked(setting.enabled)
        .disabled(board.busy || !setting.allowed && !setting.enabled)
        .accessibility_label(cx.text("copilot.work.prepareMeetings"))
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            let input = MeetingprepConfigureInput {
                enabled: *on,
                expected_version: version,
            };
            board.act("", window, cx, move |api| {
                api.call::<MeetingprepConfigure>(&input)
            });
        }));
    let version = setting.format_version;
    let light = Switch::new("light")
        .checked(setting.lightweight)
        .disabled(board.busy || !setting.allowed)
        .accessibility_label(cx.text("copilot.work.lightPreparation"))
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            let input = MeetingprepFormatInput {
                lightweight: *on,
                expected_version: version,
            };
            board.act("", window, cx, move |api| {
                api.call::<MeetingprepFormat>(&input)
            });
        }));
    let light = setting.enabled.then(|| {
        setting_row(
            "copilot.work.lightPreparation",
            light.into_any_element(),
            "light",
            cx,
        )
    });
    let off = (!setting.allowed).then(|| cx.text("copilot.work.preparationDisabled"));
    let prepare = prepare.into_any_element();
    block(cx.text("copilot.work.meetingTitle"), off, vec![], cx)
        .child(setting_row(
            "copilot.work.prepareMeetings",
            prepare,
            "prepare",
            cx,
        ))
        .children(light)
        .into_any_element()
}

/// What a switch is for, and the switch.
pub fn setting_row(text: &str, switch: AnyElement, name: &str, cx: &App) -> gpui::Div {
    row()
        .w_full()
        .gap(px(16.))
        .child(gpui::div().flex_1().min_w_0().child(cx.text(text)))
        .child(
            gpui::div()
                .relative()
                .flex_none()
                .child(switch)
                .named(name.to_owned()),
        )
}

fn report(
    board: &Board<Scheduled>,
    report: &DailyreportGetOutput,
    cx: &mut Context<Board<Scheduled>>,
) -> AnyElement {
    let lead = report.rule.as_ref().map_or_else(
        || cx.text("copilot.daily.lead"),
        |rule| {
            let given = [
                ("person", (&rule.recipient_name).into()),
                ("source", source(&rule.source, cx).to_string().into()),
                (
                    "frequency",
                    frequency(rule.frequency.as_deref(), cx).to_string().into(),
                ),
                ("time", (&rule.time).into()),
                ("zone", (&rule.time_zone).into()),
                ("date", (&rule.through).into()),
            ];
            let summary = cx.text_with("copilot.daily.summary", &given);
            if report.expired == Some(true) {
                let expired = cx.text("copilot.daily.expired");
                return format!("{expired} {summary}").into();
            }
            summary
        },
    );
    let version = report.version;
    let mut buttons = vec![];
    if report.rule.is_some() {
        let stop = press("stop-report", "copilot.daily.stop", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = DailyreportRevokeInput {
                    expected_version: version,
                };
                board.act("", window, cx, move |api| {
                    api.call::<DailyreportRevoke>(&input)
                });
            }));
        buttons.push(stop.into_any_element());
    }
    let label = if report.rule.is_some() { "edit" } else { "set" };
    let current = report.clone();
    let set = press("set-report", &format!("copilot.daily.{label}"), cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |_, _, window, cx| edit_report(&current, window, cx)));
    buttons.push(set.into_any_element());
    block(cx.text("copilot.daily.title"), Some(lead), buttons, cx).into_any_element()
}

fn source(source: &str, cx: &App) -> SharedString {
    cx.text(if source == "calendar" {
        "copilot.daily.calendar"
    } else {
        "copilot.daily.completedTasks"
    })
}
fn frequency(frequency: Option<&str>, cx: &App) -> SharedString {
    cx.text(if frequency == Some("workingDays") {
        "copilot.daily.workingDays"
    } else {
        "copilot.daily.everyDay"
    })
}

/// Asks what is reported to whom, says it whole, and sends nothing before the person agreed to that.
fn edit_report(
    current: &DailyreportGetOutput,
    window: &mut Window,
    cx: &mut Context<Board<Scheduled>>,
) {
    let (rule, version) = (current.rule.clone(), current.version);
    let form = Form::new(window, cx, |form| {
        let app = form.app();
        let time = rule.as_ref().map_or("18:00", |rule| &rule.time).to_owned();
        let zone = rule.as_ref().map(|rule| rule.time_zone.clone());
        let zone = zone.unwrap_or_else(|| zone_here(app));
        let (times, sources) = (times(&time, app), ["completedTasks", "calendar"]);
        let sources = sources.map(|one| Choice::from((one, source(one, app))));
        let often = ["daily", "workingDays"];
        let often = often.map(|one| Choice::from((one, frequency(Some(one), app))));
        let of = rule
            .as_ref()
            .map_or("completedTasks", |rule| &rule.source)
            .to_owned();
        let rhythm = rule.as_ref().and_then(|rule| rule.frequency.clone());
        let through = rule.as_ref().map(|rule| rule.through.clone());
        let to = rule.as_ref().map(|rule| Someone {
            kind: "person".into(),
            id: rule.recipient.clone(),
            name: rule.recipient_name.clone(),
            ..Default::default()
        });
        form.note("copilot.daily.disclosure");
        form.people("to", "copilot.daily.recipient", |people| {
            people
                .finds(&["person"], &["directory"])
                .one()
                .having(to.into_iter().collect())
        })
        .needed();
        form.one("source", "copilot.daily.source", &of, sources.into());
        let rhythm = rhythm.unwrap_or("daily".into());
        form.one(
            "frequency",
            "copilot.daily.frequency",
            &rhythm,
            often.into(),
        );
        form.one("time", "copilot.daily.time", &time, times);
        form.day("through", "copilot.daily.through", through.as_deref())
            .needed();
        form.pick("zone", "copilot.daily.zone", &zone, zones(&zone));
    });
    let ask = Ask::new(
        cx.text("copilot.daily.title"),
        cx.text("copilot.daily.review"),
    );
    let board = cx.entity();
    let then = move |given: Given, window: &mut Window, cx: &mut App| {
        let to = given.people("to").into_iter().next();
        let name = to.map(|to| to.name).unwrap_or_default();
        let said = [
            ("person", (&name).into()),
            (
                "source",
                source(&given.text("source"), cx).to_string().into(),
            ),
            (
                "frequency",
                frequency(given.some("frequency").as_deref(), cx)
                    .to_string()
                    .into(),
            ),
            ("time", given.text("time").into()),
            ("zone", given.text("zone").into()),
            ("date", given.text("through").into()),
        ];
        let input = Arc::new(DailyreportConfirmInput {
            recipient: given.person("to").unwrap_or_default(),
            source: given.text("source"),
            time: given.text("time"),
            time_zone: given.text("zone"),
            through: given.text("through"),
            frequency: given.some("frequency"),
            expected_version: version,
        });
        let board = board.clone();
        confirm(
            cx.text("copilot.daily.review"),
            cx.text_with("copilot.daily.summary", &said),
            cx.text("copilot.daily.confirm"),
            false,
            move |window, cx| {
                let input = input.clone();
                board.update(cx, |board, cx| {
                    let sent = move |api: &ows_client::Api| api.call::<DailyreportConfirm>(&input);
                    board.act_then(window, cx, sent, |_, _, window, cx| {
                        toast(cx.text("copilot.daily.saved"), window, cx);
                    });
                });
            },
            window,
            cx,
        );
    };
    ows_ui::form::ask(ask, form, |_, given| Ok(given.clone()), then, window, cx);
}

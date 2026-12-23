//! Reporting, Reports: how the workspace is used over time, app by app, and by whom, with a way into the audit.

use crate::common::*;
use ows_api::admin::{
    ReportActivity, ReportActivityInput, ReportApps, ReportAppsInput, ReportAppsOutput,
    ReportTrends, ReportTrendsInput, ReportTrendsOutput,
    report_activity::Row,
    report_trends::{Sery, Totals},
};
use ows_ui::{cards::bars, pick::choice_button};

pub struct Reports {
    days: i64,
    metric: &'static str,
    activity: Entity<Records<Row>>,
}

const METRICS: [&str; 11] = [
    "totalEvents",
    "activeUsers",
    "filesCreated",
    "filesShared",
    "filesDownloaded",
    "meetingsHeld",
    "messagesSent",
    "signIns",
    "failedSignIns",
    "aiRuns",
    "adminActions",
];
fn of_day(day: &Sery, metric: &str) -> i64 {
    match metric {
        "activeUsers" => day.active_users,
        "filesCreated" => day.files_created,
        "filesShared" => day.files_shared,
        "filesDownloaded" => day.files_downloaded,
        "meetingsHeld" => day.meetings_held,
        "messagesSent" => day.messages_sent,
        "signIns" => day.sign_ins,
        "failedSignIns" => day.failed_sign_ins,
        "aiRuns" => day.ai_runs,
        "adminActions" => day.admin_actions,
        _ => day.total_events,
    }
}
fn of_all(all: &Totals, metric: &str) -> i64 {
    match metric {
        "activeUsers" => all.active_users,
        "filesCreated" => all.files_created,
        "filesShared" => all.files_shared,
        "filesDownloaded" => all.files_downloaded,
        "meetingsHeld" => all.meetings_held,
        "messagesSent" => all.messages_sent,
        "signIns" => all.sign_ins,
        "failedSignIns" => all.failed_sign_ins,
        "aiRuns" => all.ai_runs,
        "adminActions" => all.admin_actions,
        _ => all.total_events,
    }
}
fn metric_name(metric: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.reports.metric.{metric}"))
}
fn app_name(app: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.reports.app.{app}"))
}

/// The audit, looked at by one thing.
pub fn investigate(name: &'static str, value: String, window: &mut Window, cx: &mut App) {
    let route = Route::of(["admin", "p", "console.audit"]).with(name, value);
    open(route, window, cx);
}

impl Made for Reports {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let roles = ["all", "admins", "members"]
            .map(|role| Choice::from((role, cx.text(&format!("admin.reports.role.{role}")))));
        let [all, administrators, members] = roles.map(|role| (role.value, role.name));
        let roles = vec![(String::new(), all.1), administrators, members];
        let days = [7, 14, 30, 90].map(|days| {
            let name = cx.text(&format!("admin.reports.days{days}"));
            (days.to_string(), name)
        });
        let activity = cx.new(|cx| {
            Records::<Row>::new(
                |row| row.actor_id.clone(),
                |api, query| {
                    let input = ReportActivityInput {
                        days: Some(
                            query
                                .get("days")
                                .and_then(|days| days.parse().ok())
                                .unwrap_or(7),
                        ),
                        role: Some(query.get("role").unwrap_or_else(|| "all".into())),
                        kind: query.words(),
                        limit: Some(500),
                        ..Default::default()
                    };
                    Ok(api.call::<ReportActivity>(&input)?.rows.into())
                },
                window,
                cx,
            )
            .column("admin.reports.col.actor", |row, _| {
                row.actor_name.clone().into()
            })
            .drawn(|row, cx| who(&row.actor_id, &row.actor_name, None, None, cx))
            .column("admin.reports.col.role", |row, cx| {
                cx.text(&format!("admin.reports.role.{}", row.role))
            })
            .wide(120.)
            .column("admin.reports.col.actions", |row, _| {
                row.total_actions.to_string().into()
            })
            .by(|row| row.total_actions as f64)
            .wide(90.)
            .column("admin.reports.col.refused", |row, _| {
                row.refused_actions.to_string().into()
            })
            .by(|row| row.refused_actions as f64)
            .wide(90.)
            .column("admin.reports.metric.adminActions", |row, _| {
                row.admin_actions.to_string().into()
            })
            .by(|row| row.admin_actions as f64)
            .wide(110.)
            .column("admin.reports.col.appsUsed", |row, cx| {
                let apps = row
                    .apps_used
                    .iter()
                    .map(|app| app_name(app, cx).to_string());
                apps.collect::<Vec<_>>().join(", ").into()
            })
            .column("admin.reports.col.lastActivity", |row, cx| {
                when(Some(row.last_active_at), cx)
            })
            .by(|row| row.last_active_at)
            .wide(160.)
            .asked("admin.reports.kindHint", window, cx)
            .filtered("days", days.into())
            .filtered("role", roles)
            .opens(|row, window, cx| investigate("actor", row.actor_id.clone(), window, cx))
            .saves("member-activity.csv")
            .says("monitoring", "admin.reports.activityNone", None)
        });
        Self {
            days: 7,
            metric: "totalEvents",
            activity,
        }
    }
}

pub enum Report {
    Trends(Box<ReportTrendsOutput>),
    Apps(Box<ReportAppsOutput>),
    Activity,
}
impl Sheet for Reports {
    type Read = Report;

    fn read(&self, at: &Route, _: &App) -> Reading<Report> {
        let days = Some(self.days);
        let tab = at.part(0).unwrap_or_default().to_owned();
        reading(move |api| {
            Ok(match tab.as_str() {
                "activity" => Report::Activity,
                "apps" => Report::Apps(Box::new(api.call::<ReportApps>(&ReportAppsInput {
                    days,
                    ..Default::default()
                })?)),
                _ => Report::Trends(Box::new(api.call::<ReportTrends>(&ReportTrendsInput {
                    days,
                    ..Default::default()
                })?)),
            })
        })
    }
    fn title(&self, _: Option<&Report>, cx: &App) -> SharedString {
        cx.text("admin.reports.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.reports.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, _: &Report) -> Vec<(&'static str, &'static str)> {
        vec![
            ("trends", "admin.reports.tab.trends"),
            ("apps", "admin.reports.tab.apps"),
            ("activity", "admin.reports.tab.activity"),
        ]
    }
    fn actions(board: &Board<Self>, read: &Report, cx: &mut Context<Board<Self>>) -> Parts {
        if matches!(read, Report::Activity) {
            return vec![];
        }
        let view = cx.weak_entity();
        let days =
            [7, 14, 30, 90].map(|days| (days, cx.text(&format!("admin.reports.days{days}"))));
        let period = choice_button(
            "days",
            &board.sheet.days,
            days.into(),
            move |days, _, cx| {
                let _ = view.update(cx, |board, cx| {
                    board.sheet.days = days;
                    board.again(cx);
                });
            },
        );
        vec![period.into_any_element()]
    }
    fn draw(
        board: &Board<Self>,
        read: &Report,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match read {
            Report::Activity => filling(vec![], board.sheet.activity.clone()),
            Report::Trends(report) => Body::Parts(draw_trends(report, board.sheet.metric, cx)),
            Report::Apps(report) => Body::Parts(draw_apps(report, cx)),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.activity.update(cx, |list, cx| list.again(cx));
    }
}

/// Too few people for a report: it would say what one of them does.
fn private(least: Option<i64>, cx: &App) -> AnyElement {
    let words = match least {
        Some(least) => cx.text_with("admin.reports.threshold", &[("count", least.into())]),
        None => cx.text("admin.reports.private"),
    };
    note("lock", words, Tone::Plain, cx).into_any_element()
}
fn draw_trends(
    report: &ReportTrendsOutput,
    metric: &'static str,
    cx: &mut Context<Board<Reports>>,
) -> Parts {
    let (Some(totals), Some(days)) = (&report.totals, &report.series) else {
        return vec![private(report.minimum_group_size, cx)];
    };
    let tiles = METRICS.map(|metric| {
        let value = of_all(totals, metric).to_string();
        figure(metric_name(metric, cx), value, None, cx).into_any_element()
    });
    let view = cx.weak_entity();
    let metrics = METRICS.map(|metric| (metric, metric_name(metric, cx)));
    let choose = choice_button("metric", &metric, metrics.into(), move |metric, _, cx| {
        let _ = view.update(cx, |board, cx| {
            board.sheet.metric = metric;
            cx.notify();
        });
    });
    let values = days.iter().map(|day| {
        let name = day.date.get(5..).unwrap_or(&day.date).to_owned();
        (SharedString::from(name), of_day(day, metric) as f64)
    });
    let chart = bars(metric_name(metric, cx), values.collect(), 220., cx);
    let shown = [
        "totalEvents",
        "activeUsers",
        "filesCreated",
        "filesDownloaded",
        "signIns",
        "failedSignIns",
        "adminActions",
    ];
    let mut titles = vec![(cx.text("admin.reports.col.date"), None)];
    titles.extend(shown.map(|metric| (metric_name(metric, cx), Some(105.))));
    let rows = days.iter().rev().map(|day| {
        let mut parts = vec![words(day.date.clone())];
        parts.extend(shown.map(|metric| words(of_day(day, metric).to_string())));
        parts
    });
    let title = cx.text("admin.reports.dailyHeading");
    vec![
        figures(tiles.into()).into_any_element(),
        block(title, None, vec![choose.into_any_element()], cx)
            .child(chart)
            .into_any_element(),
        table(titles, rows.collect(), cx).into_any_element(),
    ]
}
fn draw_apps(report: &ReportAppsOutput, cx: &mut Context<Board<Reports>>) -> Parts {
    let Some(apps) = &report.apps else {
        return vec![private(report.minimum_group_size, cx)];
    };
    let said = [
        ("active", report.active_members.unwrap_or(0).into()),
        ("total", report.total_members.into()),
    ];
    let titles = vec![
        (cx.text("admin.reports.col.app"), None),
        (cx.text("admin.reports.metric.activeUsers"), Some(110.)),
        (cx.text("admin.reports.col.adoption"), Some(180.)),
        (cx.text("admin.reports.col.actions"), Some(90.)),
        (cx.text("admin.reports.col.refused"), Some(90.)),
        (cx.text("admin.reports.col.lastActivity"), Some(170.)),
        ("".into(), Some(110.)),
    ];
    let rows = apps.iter().map(|app| {
        let share = format!("{}%", (app.adoption_rate * 100.).round());
        let kind = format!("{}.", app.app);
        let name = format!("investigate {}", app.app);
        let look = Button::new(SharedString::from(name.clone()))
            .ghost()
            .small()
            .label(cx.text("admin.reports.investigate"))
            .on_click(move |_, window, cx| investigate("kind", kind.clone(), window, cx))
            .named(name);
        vec![
            words(app_name(&app.app, cx)),
            words(app.active_users.to_string()),
            column()
                .w(px(150.))
                .gap(px(4.))
                .child(share)
                .child(meter(app.adoption_rate, Tone::Plain, cx))
                .into_any_element(),
            words(app.total_actions.to_string()),
            words(app.refused_actions.to_string()),
            words(when(app.last_activity_at, cx)),
            look.into_any_element(),
        ]
    });
    let rows = rows.collect();
    vec![
        quiet(cx.text_with("admin.reports.appsSummary", &said), cx).into_any_element(),
        table(titles, rows, cx).into_any_element(),
    ]
}

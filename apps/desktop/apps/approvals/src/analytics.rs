//! How much was asked, how long it took and where it waits, for whoever may see the numbers. Every line leads to the
//! requests it counts, and the numbers go into a file for a spreadsheet.

mod draw;

use crate::{
    about::About,
    filter::{Filter, Narrowed},
    model::{Measure, Preset, Report, ReportGet, ReportSave},
};
use Group::*;
use gpui::{
    AnyElement, App, Context, Entity, EventEmitter, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
};
use ows_api::approvals as api;
use ows_ui::{
    Calls, Loaded, Named, When, Words, files,
    money::number,
    parts::{
        Ask, column, confirm, failed, field, heading, main_head, quiet, row, symbol, toast_problem,
        waiting_rows,
    },
    pick::choice_button,
};

/// Asks for the list of the requests a line counted.
pub struct Requests(pub api::report_save::Filter);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Categories,
    Departments,
    Templates,
    Stages,
    Trend,
}
const GROUPS: [(Group, &str); 5] = [
    (Categories, "approvals.report.categories"),
    (Departments, "approvals.report.departments"),
    (Templates, "approvals.report.templates"),
    (Stages, "approvals.report.stages"),
    (Trend, "approvals.report.trend"),
];
const FREQUENCIES: [(&str, &str); 3] = [
    ("off", "approvals.report.off"),
    ("weekly", "approvals.report.weekly"),
    ("monthly", "approvals.report.monthly"),
];

impl Report {
    fn group(&self, group: Group) -> &[Measure] {
        match group {
            Categories => &self.categories,
            Departments => &self.departments,
            Templates => &self.templates,
            Stages => &self.stages,
            Trend => &self.trend,
        }
    }
}

pub struct Analytics {
    filter: Entity<Filter>,
    open: bool,
    group: Group,
    report: Loaded<Report>,
    preset: String,
    /// The report a link asks for, until it was read.
    wanted: Option<String>,
    turn: usize,
    busy: bool,
    _heard: [Subscription; 2],
}
impl EventEmitter<Requests> for Analytics {}

/// The name of a line; what was removed or never given has none.
fn label(row: &Measure, group: Group, cx: &App) -> SharedString {
    let none = match group {
        Categories => "approvals.unclassified",
        Templates => "approvals.report.removed",
        _ => "approvals.noDepartment",
    };
    match group {
        Trend => row.id.parse().map_or_else(
            |_| row.name.clone().into(),
            |date| cx.clock().date_of(date).into(),
        ),
        _ if row.name.is_empty() => cx.text(none),
        _ => row.name.trim_start_matches('/').to_owned().into(),
    }
}
fn average(row: &Measure, cx: &App) -> SharedString {
    if row.completed == 0 {
        return "\u{2014}".into();
    }
    let minutes = row.duration / row.completed as f64 / 60_000.;
    match minutes {
        _ if minutes < 1. => cx.text("approvals.report.less"),
        _ if minutes < 60. => cx.text_with(
            "approvals.report.minutes",
            &[("count", number(minutes, 0).into())],
        ),
        _ => cx.text_with(
            "approvals.report.hours",
            &[("count", number(minutes / 60., 1).into())],
        ),
    }
}
/// Whether two filters count the same.
fn is_same(one: &api::report_save::Filter, other: &api::report_save::Filter) -> bool {
    let whole = |filter: &api::report_save::Filter| api::report_save::Filter {
        original: filter.original.filter(|original| *original),
        ..filter.clone()
    };
    whole(one) == whole(other)
}
fn ratio(part: i64, whole: i64) -> String {
    let share = if whole == 0 {
        0.
    } else {
        part as f64 / whole as f64
    };
    format!("{}%", number(share * 100., 1))
}

impl Analytics {
    pub fn new(
        wanted: Option<String>,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let filter = cx.new(|cx| Filter::counting(about, window, cx));
        let heard = [
            cx.subscribe_in(&filter, window, |this, filter, _: &Narrowed, _, cx| {
                // Another filter is no longer the saved report.
                let filter = filter.update(cx, |filter, cx| filter.counted(cx));
                if !this
                    .saved()
                    .is_some_and(|saved| is_same(&saved.filter, &filter))
                {
                    this.preset.clear();
                }
                this.read(cx);
            }),
            cx.follow(&["approvals.", "drive.approval"], |this, cx| this.read(cx)),
        ];
        let mut this = Self {
            filter,
            open: false,
            group: Categories,
            report: Loaded::Waiting,
            preset: String::new(),
            wanted,
            turn: 0,
            busy: false,
            _heard: heard,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.busy = true;
        let turn = self.turn;
        let filter = self.filter.update(cx, |filter, cx| filter.counted(cx));
        let input = api::ReportGetInput {
            category_id: filter.category_id,
            original: filter.original,
            department_id: filter.department_id,
            template_id: filter.template_id,
            kind: filter.kind,
            state: filter.state,
            date_from: filter.date_from,
            date_to: filter.date_to,
        };
        cx.call::<ReportGet>(input, move |this, answer, cx| {
            if this.turn != turn {
                return;
            }
            this.busy = false;
            this.report = match answer {
                Ok(report) => Loaded::Ready(report),
                Err(error) => Loaded::Failed(error),
            };
            cx.notify();
        });
        cx.notify();
    }
    fn take(&mut self, preset: Preset, window: &mut Window, cx: &mut Context<Self>) {
        self.preset = preset.id;
        self.filter
            .update(cx, |filter, cx| filter.set(preset.filter, window, cx));
    }
    /// The saved report that is shown.
    fn saved(&self) -> Option<&Preset> {
        self.report
            .ready()?
            .presets
            .iter()
            .find(|one| one.id == self.preset)
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let fields = cx.new(|cx| Fields {
            name: cx.new(|cx| InputState::new(window, cx)),
            frequency: "off".into(),
        });
        fields
            .read(cx)
            .name
            .clone()
            .update(cx, |name, cx| name.focus(window, cx));
        let (view, drawn) = (cx.entity(), fields.clone());
        Ask::new(
            cx.text("approvals.report.save"),
            cx.text("approvals.action.save"),
        )
        .width(460.)
        .open(
            move |_, _| drawn.clone().into_any_element(),
            move |window, cx| {
                let fields = fields.read(cx);
                let (name, frequency) = (
                    fields.name.read(cx).value().trim().to_owned(),
                    fields.frequency.clone(),
                );
                if name.is_empty() {
                    return false;
                }
                view.update(cx, |this, cx| {
                    let filter = this.filter.update(cx, |filter, cx| filter.counted(cx));
                    let input = api::ReportSaveInput {
                        name: Some(name),
                        frequency: Some(frequency),
                        filter: Some(filter),
                        ..Default::default()
                    };
                    this.keep(input, window, cx);
                });
                true
            },
            window,
            cx,
        );
    }
    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(preset) = self.saved() else { return };
        let (view, id) = (cx.entity(), preset.id.clone());
        confirm(
            cx.text("approvals.report.remove"),
            cx.text_with(
                "approvals.report.confirm",
                &[("name", preset.name.as_str().into())],
            ),
            cx.text("approvals.action.remove"),
            true,
            move |window, cx| {
                let input = api::ReportSaveInput {
                    remove: Some(id.clone()),
                    ..Default::default()
                };
                view.update(cx, |this, cx| this.keep(input, window, cx));
            },
            window,
            cx,
        );
    }
    fn keep(&mut self, input: api::ReportSaveInput, window: &mut Window, cx: &mut Context<Self>) {
        let Some(revision) = self.report.ready().map(|report| report.revision) else {
            return;
        };
        let removes = input.remove.is_some();
        let input = api::ReportSaveInput { revision, ..input };
        cx.call_in::<ReportSave>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(saved) => {
                    this.preset = if removes { String::new() } else { saved.id };
                    this.read(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }

    /// Writes everything that is counted into a file a spreadsheet reads.
    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(report) = self.report.ready() else {
            return;
        };
        let head = [
            "group",
            "name",
            "total",
            "pending",
            "overdue",
            "completed",
            "returned",
            "avgMinutes",
        ];
        let head = head.map(|word| cx.text(&format!("approvals.report.{word}")).to_string());
        let mut lines = vec![head.to_vec()];
        for (group, name) in GROUPS {
            lines.extend(report.group(group).iter().map(|row| {
                let minutes = (row.completed > 0).then(|| {
                    number(row.duration / row.completed as f64 / 60_000., 2).replace(',', "")
                });
                let label = if group == Trend {
                    row.id.clone()
                } else {
                    label(row, group, cx).to_string()
                };
                let numbers = [
                    row.total,
                    row.pending,
                    row.overdue,
                    row.completed,
                    row.returned,
                ]
                .map(|count| count.to_string());
                [
                    vec![cx.text(name).to_string(), label],
                    numbers.to_vec(),
                    vec![minutes.unwrap_or_default()],
                ]
                .concat()
            }));
        }
        let day = |ms: i64| cx.clock().at(ms).date().to_string();
        let name = format!(
            "approvals-{}-{}.csv",
            day(report.date_from),
            day(report.date_to)
        );
        let text = write_lines(&lines);
        files::place(&name, window, cx, move |_: &mut Self, path, window, cx| {
            if let Err(error) = std::fs::write(&path, text) {
                ows_ui::parts::toast(error.to_string(), window, cx);
            }
        });
    }

    fn follow_line(&mut self, row: &Measure, cx: &mut Context<Self>) {
        let Some(report) = self.report.ready() else {
            return;
        };
        let (from, to) = (report.date_from, report.date_to);
        let known = self.filter.update(cx, |filter, cx| filter.counted(cx));
        let mut filter = api::report_save::Filter {
            date_from: Some(from),
            date_to: Some(to),
            ..known
        };
        let id = Some(row.id.clone());
        match self.group {
            Categories => filter.category_id = id,
            Departments => filter.department_id = id,
            Templates => filter.template_id = id,
            Trend => {
                let zone = cx.clock().zone.clone();
                let day = row.id.parse::<jiff::civil::Date>().ok();
                let begin = |day: jiff::civil::Date| {
                    Some(
                        day.at(0, 0, 0, 0)
                            .to_zoned_datetime(zone.clone())
                            .ok()?
                            .timestamp()
                            .as_millisecond(),
                    )
                };
                filter.date_from = day.and_then(begin);
                filter.date_to = day
                    .and_then(|day| day.tomorrow().ok())
                    .and_then(begin)
                    .map(|end| end - 1);
            }
            Stages => return,
        }
        cx.emit(Requests(filter));
    }
}

/// The name of a report that is saved, and how often its numbers are sent.
struct Fields {
    name: Entity<InputState>,
    frequency: String,
}
impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let choices = FREQUENCIES
            .map(|(id, word)| (id.to_owned(), cx.text(word)))
            .into();
        let often = choice_button(
            "frequency",
            &self.frequency,
            choices,
            move |chosen, _, cx| {
                this.update(cx, |this, cx| {
                    this.frequency = chosen;
                    cx.notify();
                });
            },
        );
        let name = div()
            .relative()
            .child(Input::new(&self.name))
            .named("report-name");
        column()
            .gap(px(14.))
            .child(field(cx.text("approvals.report.title"), name, cx))
            .child(field(
                cx.text("approvals.report.digest"),
                row().child(often),
                cx,
            ))
            .child(quiet(cx.text("approvals.report.private"), cx))
    }
}

/// Lines of a file a spreadsheet reads. A cell that would be taken for a formula is marked as text.
fn write_lines(lines: &[Vec<String>]) -> String {
    let cell = |text: &String| {
        let formula = text.trim_start().starts_with(['=', '+', '@', '-'])
            || text.starts_with(['\t', '\r', '\n']);
        format!(
            "\"{}{}\"",
            if formula { "'" } else { "" },
            text.replace('"', "\"\"")
        )
    };
    let lines = lines
        .iter()
        .map(|line| line.iter().map(cell).collect::<Vec<_>>().join(","));
    // The mark at the beginning says that it is UTF-8.
    format!("\u{feff}{}", lines.collect::<Vec<_>>().join("\r\n"))
}

impl Render for Analytics {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let there = self.report.ready().is_some();
        if let Some(wanted) = self.wanted.take_if(|_| there) {
            let presets = self
                .report
                .ready()
                .into_iter()
                .flat_map(|report| &report.presets);
            let preset = presets.into_iter().find(|one| one.id == wanted).cloned();
            if let Some(preset) = preset {
                self.take(preset, window, cx);
            }
        }
        // The report is taken out while it is drawn, for what draws it asks the page as well.
        let report = std::mem::replace(&mut self.report, Loaded::Waiting);
        let body: AnyElement = match &report {
            Loaded::Waiting => waiting_rows(8).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(report) => self.draw_report(report, cx).into_any_element(),
        };
        self.report = report;
        let page = column()
            .max_w(px(1000.))
            .mx_auto()
            .gap(px(14.))
            .p(px(20.))
            .pb(px(88.))
            .child(quiet(cx.text("approvals.report.lead"), cx))
            .child(body);
        let export = Button::new("export")
            .outline()
            .icon(symbol("download"))
            .label(cx.text("approvals.report.export"))
            .disabled(!there)
            .on_click(cx.listener(|this, _, window, cx| this.export(window, cx)))
            .named("export");
        let save = Button::new("save-report")
            .primary()
            .label(cx.text("approvals.report.save"))
            .disabled(!there)
            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
            .named("save-report");
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(
                        div()
                            .flex_1()
                            .child(heading(cx.text("approvals.analytics"))),
                    )
                    .child(export)
                    .child(save),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().overflow_y_scrollbar().child(page))
                    .named("analytics-page"),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_is_never_a_formula() {
        let lines = [vec![
            "=1+1".to_owned(),
            "a \"b\"".into(),
            "-3".into(),
            "12".into(),
        ]];
        assert_eq!(
            write_lines(&lines),
            "\u{feff}\"'=1+1\",\"a \"\"b\"\"\",\"'-3\",\"12\""
        );
    }

    #[test]
    fn a_share_of_nothing_is_nothing() {
        assert_eq!(ratio(0, 0), "0%");
        assert_eq!(ratio(1, 3), "33.3%");
    }
}

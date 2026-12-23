//! Who was there: for the host, once tracking was on for the call.

use super::files::save_text;
use crate::page::parts::{section, switch_line, trouble};
use gpui::{
    Context, Div, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px,
};
use gpui_component::{Sizable, button::Button};
use ows_api::meet::{
    AttendanceExport, AttendanceExportInput, AttendanceGet, AttendanceGetInput,
    AttendanceGetOutput, AttendanceSet, AttendanceSetInput, attendance_get::Attendee,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{chip, column, quiet, row, symbol, toast_problem, waiting_rows},
    people::person,
    when::length,
};

pub struct Attendance {
    meeting: String,
    call: String,
    live: bool,
    report: Loaded<AttendanceGetOutput>,
    _followed: Subscription,
}

impl Attendance {
    pub fn new(meeting: String, call: String, live: bool, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            meeting,
            call,
            live,
            report: Loaded::Waiting,
            _followed: cx.follow(&["rtc.call.", "meet.attendance."], Self::read),
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = AttendanceGetInput {
            meeting: self.meeting.clone(),
            call: self.call.clone(),
        };
        cx.read::<AttendanceGet>(&self.call.clone(), input, |this, answer, _| {
            this.report.take(answer)
        });
    }

    /// Turns tracking on or off while the call runs.
    fn track(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(report) = self.report.ready() else {
            return;
        };
        let input = AttendanceSetInput {
            meeting: self.meeting.clone(),
            call: self.call.clone(),
            enabled,
            expected_version: report.version,
        };
        cx.call_in::<AttendanceSet>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
    }

    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = AttendanceExportInput {
            meeting: self.meeting.clone(),
            call: self.call.clone(),
        };
        cx.call_in::<AttendanceExport>(window, input, |_, answer, window, cx| match answer {
            Ok(answer) => save_text("meeting-attendance.csv", answer.csv, window, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn draw_attendee(&self, one: &Attendee, agent: bool, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let clock = cx.clock();
        let (joined, left) = (
            clock.time(one.first_joined_at),
            clock.time(one.last_left_at),
        );
        let mark = agent.then(|| {
            chip(
                cx.text("meet.hosting.mark"),
                paint.tertiary_container,
                paint.on_surface,
            )
        });
        row()
            .relative()
            .gap(px(8.))
            .py(px(4.))
            .child(person(&one.user, one.name.clone(), None, 26., cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(div().min_w_0().truncate().child(one.name.clone()))
                            .children(mark),
                    )
                    .child(quiet(format!("{joined} – {left}"), cx)),
            )
            .child(quiet(length(one.duration_ms / 1000), cx))
            .named(format!("attendee {}", one.name))
    }

    fn draw_report(&self, report: &AttendanceGetOutput, cx: &mut Context<Self>) -> Div {
        let tracks = self.live.then(|| {
            switch_line(
                "track",
                cx.text("meet.attendance.track"),
                None,
                report.enabled,
                cx.listener(|this, on: &bool, window, cx| this.track(*on, window, cx)),
                cx,
            )
        });
        if report.state != "ready" {
            let state = cx.text(&format!("meet.attendance.{}", report.state));
            return column()
                .relative()
                .gap(px(8.))
                .children(tracks)
                .child(quiet(state, cx))
                .named("attendance-state");
        }
        let people = report.attendees.iter();
        let people: Vec<_> = people
            .map(|one| self.draw_attendee(one, false, cx))
            .collect();
        let agents = report.agents.iter().flatten();
        let agents: Vec<_> = agents
            .map(|one| self.draw_attendee(one, true, cx))
            .collect();
        column()
            .gap(px(2.))
            .children(tracks)
            .children(people)
            .children(agents)
            .child(
                div().pt(px(6.)).flex().child(
                    Button::new("attendance-csv")
                        .small()
                        .outline()
                        .icon(symbol("download").size(px(16.)))
                        .label(cx.text("meet.attendance.export"))
                        .on_click(cx.listener(|this, _, window, cx| this.export(window, cx)))
                        .named("attendance-csv"),
                ),
            )
    }
}

impl Render for Attendance {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.report {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => trouble(cx.problem(error), cx),
            Loaded::Ready(report) => self.draw_report(&report.clone(), cx).into_any_element(),
        };
        column()
            .gap(px(8.))
            .child(section(cx.text("meet.attendance.reports")))
            .child(body)
    }
}

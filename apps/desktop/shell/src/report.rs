//! After the client ended unexpectedly, the next start shows what it wrote down and asks what becomes of it (decision
//! 0138, item 10). The person reads all of it first, and nothing leaves the computer unless they say so.

use gpui::{ClipboardItem, Context, Entity, Render, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use ows_api::identity::{DesktopReport, DesktopReportInput};
use ows_computer::reports::Report;
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{column, quiet, row, symbol, toast, toast_problem},
};
use url::Url;

use crate::computer::MONO;

const ISSUES: &str = "https://github.com/dream-num/openworkspace/issues/new";
/// What an address may hold of the report. The rest is on the clipboard.
const LONGEST: usize = 4_000;

struct Ask {
    report: Report,
    sending: bool,
}

/// Shows the report of the last run.
pub fn ask(report: Report, window: &mut Window, cx: &mut gpui::App) {
    let view: Entity<Ask> = cx.new(|_| Ask {
        report,
        sending: false,
    });
    let title = cx.text("shell.report");
    window.open_dialog(cx, move |dialog, _, _| {
        dialog.w(px(680.)).title(title.clone()).child(view.clone())
    });
}

impl Ask {
    fn send(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.sending = true;
        cx.notify();
        let input = DesktopReportInput {
            system: ows_client::SYSTEM.to_owned(),
            version: ows_client::VERSION.to_owned(),
            report: self.report.text.clone(),
        };
        cx.call_in::<DesktopReport>(window, input, |this, answer, window, cx| {
            this.sending = false;
            match answer {
                Ok(_) => {
                    toast(cx.text("shell.report.sent"), window, cx);
                    this.end(window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
    }

    fn publish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.report.text.clone()));
        cx.open_url(&issue(&self.report.text));
        self.end(window, cx);
    }

    fn end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.report.forget();
        window.close_dialog(cx);
    }
}

/// The form of a new issue, filled in. The person reads it again there, and sends it or not.
fn issue(report: &str) -> String {
    let reason = report.lines().nth(3).unwrap_or("The desktop client ended");
    let title: String = format!("Desktop: {reason}").chars().take(120).collect();
    let part = &report[..report.floor_char_boundary(LONGEST)];
    let mut address = Url::parse(ISSUES).expect("an address");
    address
        .query_pairs_mut()
        .append_pair("title", &title)
        .append_pair(
            "body",
            &format!("What I was doing:\n\n```text\n{part}\n```\n"),
        );
    address.into()
}

impl Render for Ask {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let connected = Workspace::try_of(cx).is_some();
        let text = self.report.text.clone();
        let lines = text.lines().map(|line| div().child(line.to_owned()));
        column()
            .gap(px(14.))
            .child(cx.text("shell.report.lead"))
            .child(
                div()
                    .id("report")
                    .h(px(240.))
                    .p(px(12.))
                    .rounded(px(8.))
                    .bg(paint.surface_container)
                    .font_family(MONO)
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .overflow_y_scrollbar()
                    .children(lines),
            )
            .child(quiet(cx.text("shell.report.public"), cx))
            .child(
                row()
                    .relative()
                    .gap(px(8.))
                    .child(
                        Button::new("drop")
                            .outline()
                            .label(cx.text("shell.report.drop"))
                            .on_click(cx.listener(|this, _, window, cx| this.end(window, cx)))
                            .named("report drop"),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("publish")
                            .outline()
                            .icon(symbol("open_in_new"))
                            .label(cx.text("shell.report.publish"))
                            .on_click(cx.listener(|this, _, window, cx| this.publish(window, cx)))
                            .named("report publish"),
                    )
                    .children(connected.then(|| {
                        Button::new("send")
                            .primary()
                            .loading(self.sending)
                            .disabled(self.sending)
                            .label(cx.text("shell.report.send"))
                            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
                            .named("report send")
                    })),
            )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_issue_names_the_reason_and_stays_short() {
        let report = format!(
            "Open Workspace 1.0\nThread main\npanicked at a.rs:1:2:\nthe & reason\n\n{}",
            "x".repeat(9_000)
        );
        let address = super::issue(&report);
        assert!(
            address.contains("title=Desktop%3A+the+%26+reason&"),
            "{address}"
        );
        assert!(address.len() < 5_000);
    }
}

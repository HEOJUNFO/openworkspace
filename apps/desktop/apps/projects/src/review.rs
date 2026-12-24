//! Looking back: what the project came to in numbers, what the team learned, and the documents that say so.

use gpui::{
    App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use ows_api::projects::{
    self as api, project_report_generate::Report, project_report_list::Report as Report2,
};
use ows_ui::{
    Calls, Loaded, Named, Off, Route, Words, open, open_link,
    parts::{Ask, card, column, failed, field, quiet, row, symbol, toast_problem, waiting_rows},
};
use serde_json::json;

use crate::{
    bits::head,
    goal::{Goal, Record, ReportGenerate},
    overview::draw_report,
    reference::Counts,
    report::ask_models,
    sources::FILE,
};

pub struct Review {
    goal: Entity<Goal>,
    notes: Entity<TextareaState>,
    reports: Loaded<Vec<Report2>>,
    models: bool,
    busy: bool,
    made: Option<Report>,
    _heard: [Subscription; 2],
}
impl Review {
    pub fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("projects.panel.notesHint");
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 10)
                .placeholder(hint)
        });
        let heard = [
            cx.observe(&goal, |_, _, cx| cx.notify()),
            cx.follow(&["projects."], |this, cx| this.read(cx)),
        ];
        ask_models(cx, |this: &mut Self, set_up| this.models = set_up);
        let mut review = Self {
            goal,
            notes,
            reports: Loaded::Waiting,
            models: false,
            busy: false,
            made: None,
            _heard: heard,
        };
        review.read(cx);
        review
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::ProjectReportListInput {
            project_id: self.goal.read(cx).id.clone(),
        };
        cx.call::<api::ProjectReportList>(input, |this, answer, _| {
            this.reports.take(answer.map(|answer| answer.reports));
        });
    }
    fn write(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let notes = self.notes.read(cx).value();
        let notes = notes.trim().chars().take(1500).collect::<String>();
        self.busy = true;
        let input = json!({
            "projectId": self.goal.read(cx).id, "format": "doc", "purpose": "retrospective",
            "useModel": self.models, "reviewNotes": notes,
        });
        cx.call_in::<ReportGenerate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(report) => {
                    // The notes stay where no model could use them, so that they can be tried again.
                    if !fell_back(&report) {
                        this.notes
                            .update(cx, |notes, cx| notes.set_value("", window, cx));
                    }
                    this.made = Some(report);
                    this.read(cx);
                    this.goal.update(cx, |goal, cx| goal.read(cx));
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
        cx.notify();
    }
}

/// Whether the model gave nothing and the project's records alone made it.
fn fell_back(report: &Report) -> bool {
    report.model_fallback.unwrap_or(false)
}

/// Sharing a review shares its document alone. Who reads it is chosen in Drive.
fn share(report: &Report2, window: &mut Window, cx: &mut App) {
    let (title, link) = (
        SharedString::from(report.title.clone()),
        report.href.clone(),
    );
    let file = report.resource.id.clone();
    Ask::new(
        cx.text("projects.review.shareTitle"),
        cx.text("projects.review.audience"),
    )
    .width(520.)
    .open(
        move |_, cx| {
            let link = link.clone();
            column()
                .gap(px(12.))
                .child(
                    row().child(
                        Button::new("read-review")
                            .icon(symbol("description").size(px(16.)))
                            .label(title.clone())
                            .on_click(move |_, window, cx| {
                                window.close_dialog(cx);
                                open_link(&link, window, cx);
                            }),
                    ),
                )
                .child(div().child(cx.text("projects.review.check")))
                .child(quiet(cx.text("projects.review.access"), cx))
                .into_any_element()
        },
        move |window, cx| {
            open(Route::of(["drive", "share", file.as_str()]), window, cx);
            true
        },
        window,
        cx,
    );
}

impl Render for Review {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let counts = Counts::of(&goal).0;
        let totals = [
            ("tasks", counts[4]),
            ("files", counts[1]),
            ("meetings", counts[2]),
            ("approvals", counts[5]),
            ("findings", goal.open_findings_count as usize),
        ];
        let totals = totals.map(|(name, count)| {
            card(cx)
                .flex_1()
                .p(px(12.))
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::BOLD)
                        .child(count.to_string()),
                )
                .child(quiet(cx.text(&format!("projects.retro.totals.{name}")), cx))
        });
        let note = goal
            .archive_snapshot
            .as_ref()
            .and_then(|kept| kept["note"].as_str());
        let note = note.filter(|note| !note.is_empty()).map(|note| {
            div().child(cx.text_with(
                "projects.panel.archiveNote",
                &[("note", note.to_owned().into())],
            ))
        });
        let keeps = goal.keeps().map(|held| {
            let words = if held {
                "projects.head.protected"
            } else {
                "projects.head.retention"
            };
            quiet(cx.text(words), cx)
        });
        let write = goal.editable().then(|| {
            let hint = if self.models {
                "projects.retro.help"
            } else {
                "projects.head.reviewTemplate"
            };
            let notes = div()
                .relative()
                .child(Textarea::new(&self.notes).off(self.busy, cx))
                .named("review-notes");
            let refused = self.made.as_ref().is_some_and(fell_back);
            let label = if self.busy {
                "projects.retro.generating"
            } else if self.models && refused {
                "projects.head.retry"
            } else {
                "projects.panel.generate"
            };
            card(cx)
                .p(px(16.))
                .gap(px(10.))
                .child(field(cx.text("projects.panel.notes"), notes, cx))
                .children(keeps)
                .child(
                    row()
                        .gap(px(12.))
                        .child(
                            Button::new("write-review")
                                .primary()
                                .label(cx.text(label))
                                .loading(self.busy)
                                .disabled(self.busy)
                                .on_click(cx.listener(|this, _, window, cx| this.write(window, cx)))
                                .named("write-review"),
                        )
                        .child(quiet(cx.text(hint), cx)),
                )
        });
        let made = self.made.as_ref().map(|report| {
            let (name, words) = if fell_back(report) {
                ("review-fallback", "projects.head.fallback")
            } else if report.generated_by_kind == "model" {
                ("review-made", "projects.head.aiResult")
            } else {
                ("review-made", "projects.head.templateResult")
            };
            let link = report.href.clone();
            row()
                .relative()
                .gap(px(10.))
                .child(symbol("check_circle").size(px(18.)))
                .child(div().min_w_0().child(cx.text(words)))
                .child(
                    Button::new("open-draft")
                        .small()
                        .label(cx.text("projects.panel.openDraft"))
                        .on_click(move |_, window, cx| open_link(&link, window, cx)),
                )
                .named(name)
        });
        let edits = goal.editable();
        let reports = match &self.reports {
            Loaded::Waiting => waiting_rows(2),
            Loaded::Failed(error) => failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx),
            Loaded::Ready(all) if all.is_empty() => quiet(cx.text("projects.panel.noReports"), cx),
            Loaded::Ready(all) => column().children(
                all.iter()
                    .map(|report| {
                        let one = report.clone();
                        let shares =
                            edits && report.format == "doc" && report.resource.r#type == FILE;
                        let share = shares.then(|| {
                            Button::new(SharedString::from(format!("share {}", report.id)))
                                .ghost()
                                .small()
                                .label(cx.text("projects.review.share"))
                                .on_click(move |_, window, cx| share(&one, window, cx))
                                .named(format!("share {}", report.title))
                        });
                        let by = match report.generated_by_kind.as_str() {
                            "secretary" => None,
                            "model" => Some("projects.retro.ai"),
                            _ => Some("projects.retro.template"),
                        };
                        row()
                            .gap(px(8.))
                            .child(div().flex_1().min_w_0().child(draw_report(report, cx)))
                            .children(by.map(|by| quiet(cx.text(by), cx)))
                            .children(share)
                    })
                    .collect::<Vec<_>>(),
            ),
        };
        let count = self.reports.ready().map_or(0, Vec::len);
        let title = format!("{} \u{b7} {count}", cx.text("projects.panel.reports"));
        column()
            .gap(px(16.))
            .child(
                column()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("projects.head.reviewQuestion")),
                    )
                    .child(quiet(cx.text("projects.head.reviewLead"), cx)),
            )
            .child(row().gap(px(12.)).children(totals))
            .children(note)
            .children(write)
            .children(made)
            .child(
                card(cx)
                    .p(px(16.))
                    .gap(px(8.))
                    .child(head(title, div()))
                    .child(reports),
            )
    }
}

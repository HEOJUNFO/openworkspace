//! A report on the project: a document, slides or a page, which nobody sees before its author shares it.

use gpui::{
    App, AppContext, Context, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::InputState,
};
use ows_api::{Value, projects::project_report_generate::Report};
use ows_ui::{
    Calls, Named, Paints, Words, open_link,
    parts::{Ask, Pressed, column, field, pointed, quiet, row, symbol, toast_problem},
};
use serde_json::json;

use crate::{
    form::written,
    goal::{Goal, Record, ReportGenerate},
};

const FORMATS: [(&str, &str, &str, &str); 3] = [
    (
        "smartdoc",
        "description",
        "projects.workspace.generateSmartDoc",
        "projects.head.docHint",
    ),
    (
        "slide",
        "slideshow",
        "projects.workspace.generateSlide",
        "projects.head.slideHint",
    ),
    (
        "site",
        "web",
        "projects.workspace.generateSite",
        "projects.head.siteHint",
    ),
];
pub fn format_icon(format: &str) -> &'static str {
    match format {
        "slide" => "slideshow",
        "site" => "web",
        _ => "description",
    }
}

struct Draft {
    goal: Entity<Goal>,
    format: &'static str,
    audience: Entity<InputState>,
    prompt: Entity<InputState>,
    /// Whether the organization has a model, which is read when the dialog opens.
    models: bool,
    assists: bool,
    busy: bool,
    made: Option<Report>,
}

pub fn open(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let draft = cx.new(|cx| Draft::new(goal.clone(), window, cx));
    let shown = draft.clone();
    Ask::new(
        cx.text("projects.workspace.reportsHeading"),
        cx.text("projects.head.generate"),
    )
    .width(600.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            draft.update(cx, |draft, cx| draft.make(window, cx));
            false
        },
        window,
        cx,
    );
}

/// Whether the organization has set up a model, told to a view once it is known.
pub fn ask_models<V: 'static>(cx: &mut Context<V>, then: impl FnOnce(&mut V, bool) + 'static) {
    cx.work(
        |api| api.get::<Value>("/workspace-api/session"),
        |this, answer, _| {
            let set_up = answer.is_ok_and(|session| session["modelsConfigured"] == true);
            then(this, set_up);
        },
    );
}

impl Draft {
    fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut line = |hint: &str, cx: &mut Context<Self>| {
            let hint = cx.text(hint);
            cx.new(|cx| InputState::new(window, cx).placeholder(hint))
        };
        let audience = line("projects.workspace.reportAudiencePlaceholder", cx);
        let prompt = line("projects.workspace.reportPromptPlaceholder", cx);
        ask_models(cx, |this: &mut Self, set_up| this.models = set_up);
        Self {
            goal,
            format: "smartdoc",
            audience,
            prompt,
            models: false,
            assists: true,
            busy: false,
            made: None,
        }
    }
    fn make(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let read = |line: &Entity<InputState>, most: usize| {
            let text = line.read(cx).value();
            text.trim().chars().take(most).collect::<String>()
        };
        let (audience, prompt) = (read(&self.audience, 200), read(&self.prompt, 2000));
        let with_model = self.models && self.assists;
        let mut input = json!({
            "projectId": self.goal.read(cx).id, "purpose": "progress", "format": self.format,
            "useModel": with_model,
        });
        if !audience.is_empty() {
            input["audience"] = audience.into();
        }
        if with_model && !prompt.is_empty() {
            input["prompt"] = prompt.into();
        }
        self.busy = true;
        cx.notify();
        cx.call_in::<ReportGenerate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(report) => {
                    let again = this.made.replace(report).is_some();
                    this.goal.update(cx, |goal, cx| goal.read(cx));
                    if again {
                        return cx.notify();
                    }
                    // Nothing is left to ask: what was made has a dialog with one button.
                    let made = cx.entity();
                    window.close_dialog(cx);
                    window.defer(cx, move |window, cx| {
                        let title = cx.text("projects.workspace.reportsHeading");
                        Ask::new(title, cx.text("projects.workspace.done"))
                            .width(560.)
                            .closes()
                            .open(
                                move |_, _| made.clone().into_any_element(),
                                |_, _| true,
                                window,
                                cx,
                            );
                    });
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }
    /// Says that a report is being written, which takes a model a while.
    fn draw_making(&self, cx: &App) -> Option<gpui::Div> {
        self.busy
            .then(|| quiet(cx.text("projects.workspace.generating"), cx))
    }
    fn draw_made(&self, report: &Report, cx: &mut Context<Self>) -> gpui::Div {
        let paint = cx.paint();
        let fell_back = report.model_fallback.unwrap_or(false);
        let (title, lead) = if fell_back {
            ("projects.head.fallbackTitle", "projects.head.fallback")
        } else if report.generated_by_kind == "model" {
            (
                "projects.workspace.reportGeneratedNotice",
                "projects.head.aiResult",
            )
        } else {
            (
                "projects.workspace.reportGeneratedNotice",
                "projects.head.templateResult",
            )
        };
        let link = report.href.clone();
        let see = Button::new("open-report")
            .outline()
            .icon(symbol(format_icon(&report.format)).size(px(16.)))
            .label(cx.text("projects.head.open"))
            .disabled(self.busy)
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                open_link(&link, window, cx);
            })
            .named("open-report");
        let again = fell_back.then(|| {
            Button::new("retry-report")
                .ghost()
                .label(cx.text("projects.head.retry"))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.make(window, cx)))
                .named("retry-report")
        });
        column()
            .relative()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(8.))
                    .text_color(paint.success)
                    .child(symbol("check_circle").size(px(20.)))
                    .child(div().font_weight(FontWeight::BOLD).child(cx.text(title))),
            )
            .child(div().child(report.title.clone()))
            .child(quiet(cx.text(lead), cx))
            .child(row().gap(px(8.)).child(see).children(again))
            .children(self.draw_making(cx))
            .named("report-made")
    }
}
impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(report) = self.made.clone() {
            return self.draw_made(&report, cx);
        }
        let paint = cx.paint();
        let formats = FORMATS.map(|(format, icon, label, hint)| {
            let on = self.format == format;
            column()
                .id(format)
                .relative()
                .flex_1()
                .gap(px(4.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(if on {
                    paint.primary
                } else {
                    paint.outline_variant
                })
                .when(on, |card| {
                    card.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                })
                .pressed(paint.focus_ring)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.format = format;
                    cx.notify();
                }))
                .child(symbol(icon).size(px(20.)))
                .child(div().font_weight(FontWeight::MEDIUM).child(cx.text(label)))
                .child(div().text_size(px(12.)).child(cx.text(hint)))
                .named(format!("format {format}"))
        });
        let assist = if self.models {
            let tick = Checkbox::new("assist")
                .label(cx.text("projects.head.manual"))
                .checked(self.assists)
                .disabled(self.busy)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.assists = *on;
                    cx.notify();
                }));
            pointed(tick, "report-assist")
        } else {
            quiet(cx.text("projects.head.template"), cx)
        };
        let prompt = (self.models && self.assists).then(|| {
            field(
                cx.text("projects.workspace.reportPromptLabel"),
                written(&self.prompt, "report-prompt", self.busy),
                cx,
            )
        });
        let keeps = self.goal.read(cx).ready().and_then(|goal| goal.keeps());
        let keeps = keeps.map(|held| {
            let words = if held {
                "projects.head.protected"
            } else {
                "projects.head.retention"
            };
            quiet(cx.text(words), cx)
        });
        column()
            .gap(px(14.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(cx.text("projects.head.progressQuestion")),
            )
            .child(quiet(cx.text("projects.workspace.reportsLead"), cx))
            .child(row().items_stretch().gap(px(10.)).children(formats))
            .child(field(
                cx.text("projects.workspace.reportAudienceLabel"),
                written(&self.audience, "report-audience", self.busy),
                cx,
            ))
            .child(assist)
            .children(prompt)
            .children(keeps)
            .child(quiet(cx.text("projects.head.private"), cx))
            .children(self.draw_making(cx))
    }
}

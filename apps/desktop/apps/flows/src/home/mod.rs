//! Where flows begin: a box to describe one in words, an empty one, one from a file, and the templates by what they
//! are for. A described flow is a proposal a model wrote; it is saved off, and runs only once a person turned it on.

mod templates;

use crate::{
    draw::{marks, page, pill},
    flow::{self, Plain},
    import,
};
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Enter, InputEvent, InputState, Textarea, TextareaState},
};
use ows_api::automation::{FlowDraft, TemplateList};
use ows_ui::{
    CallError, Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{card, column, icon_button, quiet, row, symbol, toast_problem, waiting_rows},
};
use serde_json::{Value, json};
use templates::{Approval, Template, topic_name};

const NEEDS: [&str; 9] = [
    "history", "effects", "source", "target", "state", "action", "schedule", "binding", "starter",
];

pub struct Discover {
    answer: Loaded<Value>,
    templates: Vec<Template>,
    approvals: Vec<Approval>,
    description: Entity<TextareaState>,
    search: Entity<InputState>,
    topic: Option<&'static str>,
    featured: usize,
    /// What is being made now: a template by its id, or the described flow as `draft`.
    making: Option<String>,
    /// Why the description did not become a flow.
    problem: Option<SharedString>,
    /// The template whose steps are shown.
    unfolded: Option<String>,
    _typed: [Subscription; 2],
}

impl Discover {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("flows.describe.placeholder");
        let description = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(placeholder)
                .auto_grow(2, 8)
        });
        let placeholder = cx.text("flows.templates.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let typed = [
            cx.subscribe(&description, |this, _, event, cx| {
                if let InputEvent::Change = event {
                    this.problem = None;
                    cx.notify();
                }
            }),
            cx.subscribe(&search, |_, _, event, cx| {
                if let InputEvent::Change = event {
                    cx.notify();
                }
            }),
        ];
        let mut this = Self {
            answer: Loaded::Waiting,
            templates: vec![],
            approvals: vec![],
            description,
            search,
            topic: None,
            featured: 0,
            making: None,
            problem: None,
            unfolded: None,
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<Plain<TemplateList>>("", json!({}), |this, answer, cx| {
            if let Ok(answer) = &answer {
                let templates = answer["templates"].as_array().into_iter().flatten();
                this.templates = templates.map(|one| Template::read(one, cx)).collect();
            }
            this.answer.take(answer);
        });
        if Workspace::of(cx).has("approvals") {
            cx.work(
                |api| api.call_value("approvals.template.starters", &json!({})),
                |this, answer, cx| {
                    let answer = answer.unwrap_or_default();
                    let starters = answer["starters"].as_array().into_iter().flatten();
                    this.approvals = starters.map(|one| Approval::read(one, cx)).collect();
                    cx.notify();
                },
            );
        }
    }

    /// Whether a model can write a flow here: `ready`, or why not.
    fn drafting(&self) -> &str {
        let answer = self.answer.ready();
        answer
            .and_then(|answer| answer["drafting"]["state"].as_str())
            .unwrap_or_default()
    }
    fn describe(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.description.read(cx).value().trim().to_owned();
        if words.is_empty() || self.making.is_some() || self.drafting() != "ready" {
            return;
        }
        self.making = Some("draft".into());
        self.problem = None;
        cx.notify();
        let input = json!({ "description": words });
        cx.call_in::<Plain<FlowDraft>>(window, input, |this, answer, window, cx| match answer {
            Ok(draft) => {
                let name = draft["name"].as_str().unwrap_or_default();
                flow::create(
                    &draft["definition"],
                    name,
                    window,
                    cx,
                    |this: &mut Self, error, _, cx| {
                        this.refused(&error, cx);
                    },
                );
            }
            Err(error) => this.refused(&error, cx),
        });
    }
    fn refused(&mut self, error: &CallError, cx: &mut Context<Self>) {
        self.making = None;
        let needs = match error {
            CallError::Refused(refused) => refused.detail["draftNeeds"].as_str(),
            _ => None,
        };
        let needs = needs.filter(|needs| NEEDS.contains(needs));
        self.problem = Some(cx.text(&match (needs, error.code()) {
            (Some(needs), _) => format!("flows.describe.{needs}"),
            (_, "not_enabled") => "flows.describe.disabled".to_owned(),
            (_, "not_configured") => "flows.describe.unavailable".to_owned(),
            (_, "rate_limited" | "unavailable") => "flows.describe.busy".to_owned(),
            (_, "forbidden") => "flows.describe.forbidden".to_owned(),
            _ => "flows.describe.failed".to_owned(),
        }));
        cx.notify();
    }

    fn start(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let template = self.templates.iter().find(|one| one.id == id).cloned();
        let Some((definition, template)) =
            template.and_then(|template| Some((template.definition.clone()?, template)))
        else {
            return;
        };
        if self.making.is_some() {
            return;
        }
        self.making = Some(id.to_owned());
        cx.notify();
        flow::create(
            &definition,
            &template.name,
            window,
            cx,
            |this: &mut Self, error, window, cx| {
                this.making = None;
                toast_problem(&error, window, cx);
                cx.notify();
            },
        );
    }

    fn box_(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let state = self.drafting();
        let words = !self.description.read(cx).value().trim().is_empty();
        let refused = match state {
            "ready" => None,
            "" if matches!(self.answer, Loaded::Waiting) => {
                words.then_some("flows.describe.checking")
            }
            "not_enabled" => Some("flows.describe.disabled"),
            _ => Some("flows.describe.unavailable"),
        };
        if let Some(refused) = refused.filter(|_| !words) {
            return column().child(quiet(cx.text(refused), cx));
        }
        let making = self.making.as_deref() == Some("draft");
        let examples = ["summary", "meeting", "schedule"].map(|example| {
            let text = cx.text(&format!("flows.example.{example}"));
            let label = cx.text(&format!("flows.example.{example}Label"));
            pill(format!("example {example}"), label, false, cx).on_click(cx.listener(
                move |this, _, window, cx| {
                    let text = text.clone();
                    this.description.update(cx, |description, cx| {
                        description.set_value(text, window, cx)
                    });
                    window.focus(&gpui::Focusable::focus_handle(&this.description, cx), cx);
                    cx.notify();
                },
            ))
        });
        card(cx).p(px(16.)).child(
            column()
                .gap(px(10.))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child(cx.text("flows.describe.title")),
                )
                .child(
                    div()
                        .relative()
                        .on_action(cx.listener(|this, action: &Enter, window, cx| {
                            if action.secondary {
                                this.describe(window, cx);
                                cx.stop_propagation();
                            }
                        }))
                        .child(Textarea::new(&self.description).disabled(making))
                        .named("description"),
                )
                .children(self.problem.clone().map(|problem| {
                    row()
                        .items_start()
                        .gap(px(8.))
                        .text_color(paint.error)
                        .child(symbol("error").size(px(18.)))
                        .child(div().min_w_0().child(problem))
                }))
                .child(
                    row()
                        .gap(px(12.))
                        .child(
                            quiet(cx.text(refused.unwrap_or("flows.describe.note")), cx)
                                .flex_1()
                                .min_w_0(),
                        )
                        .child(
                            Button::new("describe")
                                .primary()
                                .icon(symbol("wand_stars"))
                                .loading(making)
                                .disabled(!words || state != "ready")
                                .label(cx.text(if making {
                                    "flows.describe.creating"
                                } else {
                                    "flows.describe.create"
                                }))
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.describe(window, cx)),
                                )
                                .named("describe"),
                        ),
                )
                .when(!words, |box_| {
                    box_.child(row().gap(px(8.)).flex_wrap().children(examples))
                }),
        )
    }

    fn star(&self, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let ready: Vec<_> = self
            .templates
            .iter()
            .filter(|one| one.definition.is_some())
            .collect();
        let all = if ready.is_empty() {
            self.templates.iter().collect()
        } else {
            ready
        };
        let template = *all.get(self.featured % all.len().max(1))?;
        let id = template.id.clone();
        let many = all.len();
        // The one that is offered because something waits for the person says why, and what it would look at.
        let is_for_you = template.id == "business-review";
        let label = if is_for_you {
            cx.text("flows.studio.personalReview")
        } else {
            topic_name(template.topics()[0], cx)
        };
        let lead = if is_for_you {
            cx.text("flows.studio.reviewReason")
        } else {
            template.lead.clone()
        };
        let steps = is_for_you.then(|| {
            let line = |icon, text: SharedString| {
                let icon = symbol(icon).size(px(16.));
                row().gap(px(6.)).child(icon).child(text)
            };
            let when = template.steps.first().cloned().unwrap_or_default();
            column()
                .gap(px(4.))
                .child(line("schedule", when))
                .child(line("search", cx.text("flows.studio.reviewCheck")))
                .child(line("check", cx.text("flows.studio.reviewTask")))
                .child(line("pause_circle", cx.text("flows.studio.inactive")))
        });
        let arrows = [
            (
                "previous",
                "chevron_left",
                "flows.studio.previous",
                many - 1,
            ),
            ("next", "chevron_right", "flows.studio.next", 1),
        ];
        let arrows = arrows.map(|(name, icon, label, by)| {
            icon_button(name, icon, cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.featured = (this.featured + by) % many;
                    cx.notify();
                }))
                .named(name)
        });
        let arrows = row().children(arrows);
        Some(
            row()
                .relative()
                .gap(px(20.))
                .p(px(20.))
                .rounded(px(16.))
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .child(
                            row()
                                .gap(px(6.))
                                .text_size(px(12.))
                                .child(
                                    symbol(if is_for_you { "wand_stars" } else { "star" })
                                        .size(px(16.)),
                                )
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(20.))
                                .font_weight(FontWeight::BOLD)
                                .child(template.name.clone()),
                        )
                        .child(lead)
                        .children(steps)
                        .children(
                            template
                                .definition
                                .is_none()
                                .then(|| self.lacks(template, cx)),
                        )
                        .child(
                            row().mt(px(8.)).gap(px(12.)).child(
                                Button::new("use-featured")
                                    .primary()
                                    .disabled(template.definition.is_none())
                                    .loading(self.making.as_ref() == Some(&id))
                                    .label(cx.text("flows.templates.use"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.start(&id, window, cx);
                                    }))
                                    .named("use-featured"),
                            ),
                        ),
                )
                .children(
                    template
                        .definition
                        .as_ref()
                        .map(|definition| marks(definition, 5, cx)),
                )
                .when(many > 1, |star| star.child(arrows)),
        )
    }
}

impl Render for Discover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let failed = match &self.answer {
            Loaded::Failed(_) => Some(
                row()
                    .gap(px(12.))
                    .text_color(paint.error)
                    .child(cx.text("flows.templates.failed"))
                    .child(
                        Button::new("retry")
                            .outline()
                            .label(cx.text("flows.templates.retry"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.answer = Loaded::Waiting;
                                this.read(cx);
                                cx.notify();
                            }))
                            .named("retry"),
                    ),
            ),
            _ => None,
        };
        let waits = matches!(self.answer, Loaded::Waiting);
        page(
            column()
                .gap(px(20.))
                .child(
                    div()
                        .text_size(px(26.))
                        .font_weight(FontWeight::BOLD)
                        .child(cx.text("flows.studio.hero")),
                )
                .child(self.box_(cx))
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            Button::new("scratch")
                                .outline()
                                .icon(symbol("add"))
                                .label(cx.text("flows.discover.scratch"))
                                .on_click(cx.listener(|_, _, window, cx| from_nothing(window, cx)))
                                .named("scratch"),
                        )
                        .child(
                            Button::new("import")
                                .outline()
                                .icon(symbol("upload"))
                                .label(cx.text("flows.import.button"))
                                .on_click(cx.listener(|_, _, window, cx| import::ask(window, cx)))
                                .named("import"),
                        ),
                )
                .children(failed)
                .children(self.star(cx))
                .child(self.templates(cx))
                .when(waits, |page| page.child(waiting_rows(6))),
        )
    }
}

pub fn from_nothing<V: 'static>(window: &mut Window, cx: &mut Context<V>) {
    let title = cx.text("flows.discover.untitled");
    flow::create(
        &flow::empty(&title),
        &title,
        window,
        cx,
        |_: &mut V, error, window, cx| {
            toast_problem(&error, window, cx);
        },
    );
}

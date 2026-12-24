//! What helps before a template is published: a trial run that sends nothing, a look at what will change, and
//! suggestions from the assistant.

use crate::{
    about::About,
    designer::Designer,
    edit::{list, text},
    form::{self, Form},
    model::{Named as Entry, Review, Schema, TemplateGenerate, TemplateReview, TemplateSimulate},
    outline, preview,
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::Button,
    input::{InputEvent, Textarea, TextareaState},
};
use ows_api::Value;
use ows_ui::{
    Answer, Calls, Named, Paints, Words,
    parts::{Ask, chip, column, field, quiet, row, symbol, waiting},
    pick::{Chosen, People},
};
use serde_json::{Map, json};
use std::rc::Rc;

/// The names behind the ids in a route.
#[derive(Clone)]
pub struct Names {
    pub about: Entity<About>,
    pub departments: Vec<(String, SharedString)>,
    pub roles: Vec<Entry>,
    pub groups: Vec<Entry>,
}

/// What the server found out about a design, or why it could not.
fn draw_findings(review: &Review, cx: &App) -> Div {
    let paint = cx.paint();
    let asked = !review.questions.is_empty();
    let issues = review.issues.iter().filter(|_| !asked).map(|issue| {
        let line = div().child(issue.message.clone());
        if issue.severity == "error" {
            line.text_color(paint.error)
        } else {
            line.text_color(paint.on_surface_variant)
        }
    });
    let head =
        (!asked && !review.issues.is_empty()).then(|| strong(cx.text("approvals.author.needs")));
    column()
        .gap(px(6.))
        .children(
            review
                .questions
                .iter()
                .map(|question| div().child(question.clone())),
        )
        .children(head)
        .children(issues)
}
fn strong(words: impl Into<SharedString>) -> Div {
    div().font_weight(FontWeight::MEDIUM).child(words.into())
}
/// Whether something has to be put right first. A trial may name another requester, so that one does not count there.
fn is_blocked(review: &Review, trial: bool) -> bool {
    let stops = |issue: &crate::model::Issue| {
        issue.severity == "error" && !(trial && issue.code == "requester")
    };
    review.issues.iter().any(stops) || !review.questions.is_empty()
}
/// What the parts that changed are called, and the route as it will be.
fn draw_design(review: &Review, names: &Names, cx: &App) -> Div {
    let paint = cx.paint();
    let parts = review.changes.iter().map(|part| {
        chip(
            cx.text(&format!("approvals.author.section.{part}")),
            paint.surface_container_high,
            paint.on_surface_variant,
        )
    });
    let changed = (!review.changes.is_empty()).then(|| {
        row()
            .flex_wrap()
            .gap(px(6.))
            .child(strong(cx.text("approvals.author.changed")))
            .children(parts)
    });
    let rules = crate::designer::rules(&review.design.special_cases);
    let hours = |name: &str| {
        rules["timeouts"][name]
            .as_f64()
            .unwrap_or_default()
            .to_string()
    };
    let late = cx.text_with(
        "approvals.author.schedule",
        &[
            ("reminder", hours("remindAfterHours").as_str().into()),
            ("escalation", hours("escalateAfterHours").as_str().into()),
        ],
    );
    let away = if rules["awayDelegate"]["enabled"] == true {
        "approvals.author.awayOn"
    } else {
        "approvals.author.awayOff"
    };
    let fields = Schema::of(&review.design.form_schema).fields();
    let fields = fields.iter().map(|field| {
        chip(
            field.label.clone(),
            paint.surface_container_high,
            paint.on_surface_variant,
        )
    });
    column()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(review.design.name.clone()),
        )
        .children(changed)
        .child(outline::draw(
            list(&review.design.chain_spec, "/nodes"),
            list(&review.design.form_schema, "/fields"),
            names,
            cx,
        ))
        .child(
            column()
                .gap(px(6.))
                .child(strong(cx.text("approvals.designer.formFields")))
                .child(row().flex_wrap().gap(px(6.)).children(fields)),
        )
        .child(quiet(late, cx))
        .child(quiet(cx.text(away), cx))
}
fn problem(error: &Option<SharedString>, cx: &App) -> Option<Div> {
    error.clone().map(|words| {
        div()
            .relative()
            .text_color(cx.paint().error)
            .child(words)
            .named("problem")
    })
}
/// The body of one of these dialogs, which scrolls when it is long.
fn body(id: &'static str, view: impl IntoElement) -> AnyElement {
    div()
        .id(id)
        .relative()
        .max_h(px(520.))
        .overflow_y_scroll()
        .child(view)
        .named(id)
        .into_any_element()
}

/// A look at what publishing changes, before it does.
struct Look {
    names: Names,
    review: Option<Review>,
    error: Option<SharedString>,
}
impl Render for Look {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let review = self.review.as_ref().map(|review| {
            let version = match review.active_version {
                0 => cx.text("approvals.author.unpublished"),
                version => cx.text_with("approvals.author.version", &[("version", version.into())]),
            };
            let design = review
                .questions
                .is_empty()
                .then(|| draw_design(review, &self.names, cx));
            column()
                .gap(px(14.))
                .child(draw_findings(review, cx))
                .children(design)
                .child(quiet(version, cx))
        });
        let wait = (self.review.is_none() && self.error.is_none()).then(|| waiting(cx));
        column()
            .gap(px(10.))
            .children(wait)
            .children(problem(&self.error, cx))
            .children(review)
    }
}

/// Shows what publishing a design changes, and publishes when the person says so. `then` is given what was reviewed.
pub fn review(
    input: Value,
    names: Names,
    window: &mut Window,
    cx: &mut App,
    then: impl Fn(&Review, &mut Window, &mut App) + 'static,
) {
    let look = cx.new(|cx| {
        cx.call::<TemplateReview>(input, |this: &mut Look, answer, cx| {
            match answer {
                Ok(review) => this.review = Some(review),
                Err(error) => this.error = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        Look {
            names,
            review: None,
            error: None,
        }
    });
    let (shown, found) = (look.clone(), look.clone());
    Ask::new(
        cx.text("approvals.author.review"),
        cx.text("approvals.author.publish"),
    )
    .width(640.)
    .careful()
    .ready(move |cx| {
        let review = &found.read(cx).review;
        review
            .as_ref()
            .is_some_and(|review| !is_blocked(review, false))
    })
    .open(
        move |_, _| body("review", shown.clone()),
        move |window, cx| {
            let Some(review) = look
                .read(cx)
                .review
                .clone()
                .filter(|review| !is_blocked(review, false))
            else {
                return false;
            };
            then(&review, window, cx);
            true
        },
        window,
        cx,
    );
}

/// A trial run: the form is filled in as somebody would, and the server says who would decide. Nothing is sent.
struct Trial {
    input: Value,
    names: Names,
    form: Entity<Form>,
    requester: Entity<People>,
    checked: Option<Review>,
    ran: bool,
    busy: bool,
    error: Option<SharedString>,
    _heard: [Subscription; 2],
}
impl Trial {
    fn new(
        input: Value,
        slug: &str,
        names: Names,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let schema = Schema::of(&input["design"]["formSchema"]);
        let form = cx.new(|cx| Form::new(schema, slug, None, names.about.clone(), window, cx));
        let me = cx.text("approvals.author.me");
        let requester = cx.new(|cx| People::new(me, window, cx).one().patient());
        let heard = [
            cx.subscribe(&form, |this: &mut Self, _, _: &form::Changed, cx| {
                this.forget(cx)
            }),
            cx.subscribe(&requester, |this: &mut Self, _, _: &Chosen, cx| {
                this.forget(cx)
            }),
        ];
        cx.call::<TemplateReview>(input.clone(), |this, answer, cx| {
            this.took(answer, false, cx)
        });
        Self {
            input,
            names,
            form,
            requester,
            checked: None,
            ran: false,
            busy: true,
            error: None,
            _heard: heard,
        }
    }
    /// What was found holds only for what was tried.
    fn forget(&mut self, cx: &mut Context<Self>) {
        self.ran = false;
        cx.notify();
    }
    fn took(&mut self, answer: Answer<Review>, ran: bool, cx: &mut Context<Self>) {
        self.busy = false;
        match answer {
            Ok(review) => {
                if let Some(preview) = review.previews.first().filter(|_| ran) {
                    let (computed, errors) = (
                        preview.computed_values.clone(),
                        preview.field_errors.clone(),
                    );
                    self.form.update(cx, |form, cx| {
                        form.checked(computed, errors, cx);
                        form.insist(cx);
                    });
                }
                (self.checked, self.ran, self.error) = (Some(review), ran, None);
            }
            Err(error) => self.error = Some(cx.problem(&error)),
        }
        cx.notify();
    }
    fn is_ready(&self) -> bool {
        let checked = self.checked.as_ref();
        !self.busy && checked.is_some_and(|review| !is_blocked(review, true))
    }
    fn run(&mut self, cx: &mut Context<Self>) {
        if !self.is_ready() {
            return;
        }
        let mut input = self.input.clone();
        input["samples"] = json!([self.form.read(cx).said()]);
        if let Some(who) = self.requester.read(cx).ids().into_iter().next() {
            input["requesterId"] = who.into();
        }
        self.busy = true;
        cx.notify();
        cx.call::<TemplateSimulate>(input, |this, answer, cx| this.took(answer, true, cx));
    }
    /// Values the route turns on, to try with one click.
    fn draw_samples(&self, review: &Review, cx: &mut Context<Self>) -> Option<Div> {
        if review.samples.is_empty() {
            return None;
        }
        let fields = list(&self.input["design"]["formSchema"], "/fields");
        let samples = review
            .samples
            .iter()
            .filter_map(|sample| sample.iter().next())
            .enumerate()
            .map(|(at, (id, value))| {
                let label = fields
                    .iter()
                    .find(|field| text(field, "/id") == id)
                    .map_or(id.as_str(), |field| text(field, "/label"));
                let words = value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned);
                let on = self.form.read(cx).answers().get(id) == Some(value);
                let (id, value) = (id.clone(), value.clone());
                Button::new(("sample", at))
                    .small()
                    .selected(on)
                    .label(format!("{label} \u{b7} {words}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut answers = this.form.read(cx).answers().clone();
                        answers.insert(id.clone(), value.clone());
                        let schema = Schema::of(&this.input["design"]["formSchema"]);
                        let about = this.names.about.clone();
                        this.form =
                            cx.new(|cx| Form::new(schema, "", Some(answers), about, window, cx));
                        this._heard[0] = cx
                            .subscribe(&this.form, |this: &mut Self, _, _: &form::Changed, cx| {
                                this.forget(cx)
                            });
                        this.forget(cx);
                    }))
                    .named(format!("sample {}", at + 1))
            });
        let samples: Vec<_> = samples.collect();
        Some(field(
            cx.text("approvals.author.examples"),
            row().flex_wrap().gap(px(6.)).children(samples),
            cx,
        ))
    }
}
impl Render for Trial {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let review = self.checked.clone();
        let samples = review
            .as_ref()
            .and_then(|review| self.draw_samples(review, cx));
        let findings = review
            .as_ref()
            .filter(|_| !self.ran)
            .map(|review| draw_findings(review, cx));
        let result = review
            .as_ref()
            .filter(|_| self.ran)
            .and_then(|review| review.previews.first())
            .map(|found| {
                let title = if found.blocking_errors.is_empty() {
                    "approvals.author.route"
                } else {
                    "approvals.author.needs"
                };
                column()
                    .gap(px(8.))
                    .child(strong(cx.text(title)))
                    .child(preview::draw(found, cx))
                    .relative()
                    .named("trial-result")
            });
        column()
            .gap(px(14.))
            .child(quiet(cx.text("approvals.author.testHelp"), cx))
            .children(problem(&self.error, cx))
            .children(findings)
            .children(result)
            .child(field(
                cx.text("approvals.author.as"),
                div()
                    .relative()
                    .child(self.requester.clone())
                    .named("trial-requester"),
                cx,
            ))
            .children(samples)
            .child(self.form.clone())
            .children(self.busy.then(|| waiting(cx)))
    }
}
pub fn simulate(designer: &Designer, window: &mut Window, cx: &mut Context<Designer>) {
    let (input, slug, names) = (designer.input(), designer.slug.clone(), designer.names(cx));
    let trial = cx.new(|cx| Trial::new(input, &slug, names, window, cx));
    let (shown, asked) = (trial.clone(), trial.clone());
    Ask::new(
        cx.text("approvals.author.simulation"),
        cx.text("approvals.author.run"),
    )
    .width(680.)
    .ready(move |cx| asked.read(cx).is_ready())
    .open(
        move |_, _| body("trial", shown.clone()),
        move |_, cx| {
            trial.update(cx, |trial, cx| trial.run(cx));
            false
        },
        window,
        cx,
    );
}

/// Asks the assistant for a design. What it answers is looked at before it is taken.
struct Assistant {
    input: Value,
    names: Names,
    goal: Entity<TextareaState>,
    review: Option<Review>,
    busy: bool,
    error: Option<SharedString>,
    _heard: Subscription,
}
impl Assistant {
    fn ask(&mut self, cx: &mut Context<Self>) {
        let goal = self.goal.read(cx).value().trim().to_owned();
        if goal.is_empty() || self.busy {
            return;
        }
        let mut input = self.input.clone();
        input["goal"] = goal.into();
        (self.busy, self.review, self.error) = (true, None, None);
        cx.notify();
        cx.call::<TemplateGenerate>(input, |this, answer, cx| {
            this.busy = false;
            match answer {
                Ok(review) => this.review = Some(review),
                Err(error) => this.error = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }
    fn design(&self) -> Option<Value> {
        let review = self.review.as_ref()?;
        let whole = !is_blocked(review, false) && !review.changes.is_empty();
        whole.then(|| json!(review.design))
    }
}
impl Render for Assistant {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = self.goal.read(cx).value().trim().is_empty();
        let generate = Button::new("generate")
            .icon(symbol("wand_stars"))
            .label(cx.text("approvals.author.generate"))
            .disabled(empty || self.busy)
            .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
            .named("generate");
        let review = self.review.as_ref().map(|review| {
            let same = (review.questions.is_empty() && review.changes.is_empty())
                .then(|| quiet(cx.text("approvals.author.empty"), cx));
            let design = review
                .questions
                .is_empty()
                .then(|| draw_design(review, &self.names, cx));
            column()
                .relative()
                .gap(px(12.))
                .child(draw_findings(review, cx))
                .children(same)
                .children(design)
                .named("proposal")
        });
        let goal = div()
            .relative()
            .child(Textarea::new(&self.goal))
            .named("goal");
        column()
            .gap(px(12.))
            .child(field(cx.text("approvals.author.goal"), goal, cx))
            .child(quiet(cx.text("approvals.author.notice"), cx))
            .child(row().child(generate))
            .children(self.busy.then(|| waiting(cx)))
            .children(problem(&self.error, cx))
            .children(review)
    }
}
pub fn assist(designer: &Designer, window: &mut Window, cx: &mut Context<Designer>) {
    let (input, names) = (designer.input(), designer.names(cx));
    let hint = cx.text("approvals.author.prompt");
    let assistant = cx.new(|cx| {
        let goal = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(hint)
        });
        goal.update(cx, |goal, cx| goal.focus(window, cx));
        let heard = cx.subscribe(&goal, |this: &mut Assistant, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                (this.review, this.error) = (None, None);
                cx.notify();
            }
        });
        Assistant {
            input,
            names,
            goal,
            review: None,
            busy: false,
            error: None,
            _heard: heard,
        }
    });
    let (view, shown, asked) = (cx.entity(), assistant.clone(), assistant.clone());
    let take = Rc::new(move |cx: &mut App| {
        let design = assistant.read(cx).design()?;
        view.update(cx, |designer, cx| designer.take(&design, cx));
        Some(())
    });
    Ask::new(
        cx.text("approvals.author.assistant"),
        cx.text("approvals.author.apply"),
    )
    .width(640.)
    .ready(move |cx| asked.read(cx).design().is_some())
    .open(
        move |_, _| body("assist", shown.clone()),
        move |_, cx| take(cx).is_some(),
        window,
        cx,
    );
}

/// The empty design a stored draft is reviewed with: only what names it.
pub fn stored(id: &str, revision: i64) -> Value {
    let mut input = Map::new();
    input.insert("id".into(), id.into());
    input.insert("expectedRevision".into(), revision.into());
    input.into()
}

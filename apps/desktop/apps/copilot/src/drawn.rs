//! How a turn looks: the person's words on the right, and under them what the assistant did and answered.

use crate::{
    answer::{self, Piece},
    attach::icon_of,
    said,
    talk::{Rated, Talk},
    turn::Part,
};
use gpui::{
    AnyElement, ClipboardItem, Context, FontWeight, IntoElement, ParentElement, SharedString,
    Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    spinner::Spinner,
};
use ows_api::copilot::{
    FeedbackDelete, FeedbackDeleteInput, FeedbackSubmit, FeedbackSubmitInput, run_read::Step,
};
use ows_ui::{
    Calls, Named, Paints, Route, Words,
    markdown::markdown,
    open,
    parts::{banner, column, icon_button, quiet, row, symbol, toast, toast_problem},
    workspace::open_in_browser,
};

/// How wide the conversation is at most: longer lines are hard to read.
pub const WIDTH: f32 = 780.;
const REASONS: [&str; 7] = [
    "inaccurate",
    "out_of_date",
    "missing_sources",
    "not_what_i_asked",
    "unsafe_or_inappropriate",
    "tone_or_style",
    "other",
];

/// What a step does, in the words of the page.
fn step_title(step: &Step, variant: &str, scoped: bool, cx: &gpui::App) -> SharedString {
    let own = match step.capability.as_str() {
        "office.document.create" => "copilot.step.createOffice",
        "office.document.export" => "copilot.step.exportOffice",
        "office.doc.read" => "copilot.step.readDoc",
        "office.doc.write" => "copilot.step.writeDoc",
        "office.sheet.read" => "copilot.step.readSheet",
        "office.sheet.write" => "copilot.step.writeSheet",
        "office.slide.read" => "copilot.step.readSlides",
        "office.slide.change" => "copilot.step.changeSlides",
        "office.slide.add" => "copilot.step.addSlides",
        "workspace.task.get" => "copilot.step.checkTask",
        "sites.part.read" => "copilot.sitePart.read",
        "sites.part.replace" => "copilot.sitePart.replace",
        "automation.connection.read" if scoped => "copilot.source.read",
        "knowledge.passage.search" if scoped => "copilot.source.search",
        _ => "",
    };
    if own.is_empty() {
        capability_title(&step.capability, variant, &step.title, cx)
    } else {
        cx.text(own)
    }
}

/// The name of a capability: the page's, else the one it came with, else its id as words.
pub fn capability_title(id: &str, variant: &str, title: &str, cx: &gpui::App) -> SharedString {
    let language = cx.language();
    let named = |variant: &str| language.text_if(&format!("copilot.capability.{id}{variant}"));
    named(variant)
        .or_else(|| named(""))
        .or_else(|| (!title.is_empty()).then(|| title.to_owned().into()))
        .unwrap_or_else(|| id.replace('.', " ").into())
}

impl Talk {
    /// One entry of the list: what stands ahead, a turn, or the question that is on its way.
    pub fn draw(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let body = match (&self.ahead, at) {
            (Some(ahead), 0) => ahead.clone().into_any_element(),
            _ => {
                let at = at - usize::from(self.ahead.is_some());
                if at < self.rows.len() {
                    self.turn(at, window, cx)
                } else if let Some(pending) = &self.pending {
                    let files = pending.files.iter();
                    let files = files.map(|file| (file.name.clone(), file.kind.clone(), None));
                    let asked = asked(&pending.prompt, files.collect(), cx);
                    let wait = row().child(Spinner::new().small());
                    column()
                        .gap(px(12.))
                        .child(asked)
                        .child(wait)
                        .into_any_element()
                } else {
                    div().into_any_element()
                }
            }
        };
        let body = div().w_full().max_w(px(WIDTH)).child(body);
        div()
            .w_full()
            .flex()
            .justify_center()
            .px(px(20.))
            .py(px(14.))
            .child(body)
            .into_any_element()
    }

    fn turn(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let turn = self.rows[at].turn.clone();
        let run = &turn.run;
        let files = run.attachments.iter().flatten();
        let files = files.map(|file| (file.name.clone(), file.kind.clone(), Some(file.id.clone())));
        let mut body = column()
            .gap(px(10.))
            .child(asked(&run.prompt, files.collect(), cx))
            .child(self.over_question(at, cx))
            .children(said::times(run, cx));
        let scoped = turn.scoped();
        for (place, part) in turn.parts.iter().enumerate() {
            body = match part {
                Part::Text { message, text } => {
                    let key = format!("{}-{message}", run.id);
                    body.children(self.answer(at, &key, text, turn.ended(), window, cx))
                }
                Part::Step { step, variant } => {
                    body.child(self.step(at, place, step, variant, scoped, cx))
                }
                Part::Said(text) => body.child(asked(text, vec![], cx)),
            };
        }
        if !turn.ended() && !turn.busy() && turn.ask.is_none() && run.answer.is_empty() {
            body = body.child(
                row()
                    .relative()
                    .gap(px(8.))
                    .child(Spinner::new().small())
                    .child(quiet(cx.text("copilot.thinking"), cx))
                    .named("thinking"),
            );
        }
        for output in turn.outputs() {
            body = body.child(self.output(at, &output, cx));
        }
        if !turn.outputs().is_empty() && run.state == "failed" {
            body = body.child(quiet(cx.text("copilot.output.partial"), cx));
        }
        if let Some(flow) = run.flow_draft.clone() {
            let link = Route::of(["flows", "f", &flow]);
            body = body.child(
                row().child(
                    Button::new("flow-draft")
                        .outline()
                        .icon(symbol("account_tree"))
                        .label(cx.text("copilot.flowDraft.open"))
                        .on_click(move |_, window, cx| open(link.clone(), window, cx))
                        .named("flow-draft"),
                ),
            );
        }
        if let Some(ask) = &turn.ask {
            body = body.child(self.ask(ask, cx));
        }
        body = match run.state.as_str() {
            "failed" => {
                let why = run.error.clone().map(SharedString::from);
                let why = why.unwrap_or_else(|| cx.text("copilot.failed"));
                let paint = cx.paint();
                body.child(
                    row()
                        .relative()
                        .gap(px(8.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(paint.error_container)
                        .text_color(paint.on_error_container)
                        .child(symbol("error").size(px(18.)))
                        .child(div().min_w_0().child(why))
                        .named("run-failed"),
                )
            }
            "cancelled" => {
                let word = quiet(cx.text("copilot.cancelled"), cx);
                body.child(word.relative().named("run-stopped"))
            }
            _ => body,
        };
        if let Some(skills) = run.skills.as_ref().filter(|skills| !skills.is_empty()) {
            let names: Vec<_> = skills.iter().map(|skill| skill.name.as_str()).collect();
            let given = [
                ("count", names.len().into()),
                ("names", names.join(", ").into()),
            ];
            body = body.child(quiet(cx.text_with("copilot.skills.used", &given), cx));
        }
        let citations = run.source_citations.as_deref().unwrap_or_default();
        body = body.children(said::sources_of(citations, &run.answer, cx));
        if turn.ended() {
            if scoped && run.state == "done" && run.answer.is_empty() {
                body = body.child(banner("lock", cx.text("copilot.project.cannotVerify"), cx));
            }
            body = body.child(self.after(at, cx)).children(self.wrong(at, cx));
        }
        body.into_any_element()
    }

    /// What can be done with a question that was asked: it is taken along, changed, or asked again.
    fn over_question(&self, at: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let prompt = self.rows[at].turn.run.prompt.clone();
        let copied = prompt.clone();
        let copy = icon_button(
            ("copy-question", at),
            "content_copy",
            cx.text("copilot.copyQuestion"),
        );
        let edit = icon_button(
            ("edit-question", at),
            "edit",
            cx.text("copilot.editQuestion"),
        );
        row()
            .justify_end()
            .gap(px(2.))
            .child(
                copy.xsmall()
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                    })
                    .named("copy-question"),
            )
            .child(
                edit.xsmall()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.composer
                            .update(cx, |one, cx| one.write(&prompt, window, cx));
                    }))
                    .named("edit-question"),
            )
    }

    fn answer(
        &mut self,
        at: usize,
        key: &str,
        text: &str,
        whole: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let pieces = answer::pieces(text, whole);
        let mut drawn = vec![];
        for (place, piece) in pieces.into_iter().enumerate() {
            let id = format!("{key}-{place}");
            drawn.push(match piece {
                Piece::Text(text) => div()
                    .w_full()
                    .min_w_0()
                    .child(markdown(SharedString::from(id), text, cx))
                    .into_any_element(),
                Piece::View(visual) => self.shown(at, id, &visual, window, cx).into_any_element(),
                Piece::Draft(text) => self.draft(at, id, &text, window, cx).into_any_element(),
                Piece::Choices(choices) => self.choices(choices, cx),
                Piece::Page(source) => self.page(id, source, cx),
                Piece::Source(source) => {
                    let code = format!("```\n{source}\n```");
                    markdown(SharedString::from(id), code, cx).into_any_element()
                }
            });
        }
        drawn
    }

    /// Replies to choose from. Choosing puts one into the field: sending stays with the person.
    fn choices(&self, choices: Vec<String>, cx: &mut Context<Self>) -> AnyElement {
        let buttons = choices.into_iter().map(|choice| {
            let (label, name) = (choice.clone(), format!("reply {choice}"));
            Button::new(SharedString::from(name.clone()))
                .outline()
                .label(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.composer
                        .update(cx, |one, cx| one.write(&choice, window, cx));
                }))
                .named(name)
        });
        let buttons: Vec<_> = buttons.collect();
        column()
            .gap(px(6.))
            .child(quiet(cx.text("copilot.answer.choices"), cx))
            .child(row().flex_wrap().gap(px(8.)).children(buttons))
            .into_any_element()
    }

    /// A page the assistant wrote: its text here, and the page itself where pages are shown.
    fn page(&self, id: String, source: String, cx: &mut Context<Self>) -> AnyElement {
        let private = self.private;
        let look = Button::new("page-in-browser")
            .outline()
            .small()
            .icon(symbol("open_in_new"))
            .label(cx.text("copilot.pageInBrowser"))
            .on_click(move |_, _, cx| {
                let route = if private {
                    Route::of(["chat", "agent"])
                } else {
                    Route::of(["copilot"])
                };
                open_in_browser(&route, cx);
            });
        column()
            .gap(px(8.))
            .child(
                row()
                    .justify_between()
                    .child(quiet(cx.text("copilot.visual.page"), cx))
                    .child(look.named("page-in-browser")),
            )
            .child(
                div()
                    .id(SharedString::from(format!("{id}-code")))
                    .max_h(px(320.))
                    .overflow_y_scroll()
                    .child(markdown(
                        SharedString::from(id),
                        format!("```html\n{source}\n```"),
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn step(
        &self,
        at: usize,
        place: usize,
        step: &Step,
        variant: &str,
        scoped: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let title = step_title(step, variant, scoped, cx);
        let (icon, ink) = match step.outcome.as_str() {
            "done" | "proposed" => ("check_circle", paint.success),
            "waiting" => ("schedule", paint.warning),
            "conflict" => ("warning", paint.warning),
            _ => ("error", paint.error),
        };
        let mark = if step.outcome == "running" {
            Spinner::new().small().into_any_element()
        } else {
            symbol(icon)
                .size(px(16.))
                .text_color(ink)
                .into_any_element()
        };
        // What a tool that failed says is for whoever looks into it. A refusal says what to do.
        let (reason, detail) = match (step.outcome.as_str(), &step.reason) {
            // That one declined it is said already; the reason is for the model.
            ("done" | "declined", _) | (_, None) => (None, None),
            ("failed", Some(why)) => match step.capability.as_str() {
                "automation.flow.run" => (Some(cx.text("copilot.step.flowFailed")), None),
                "automation.flow.get" => (Some(cx.text("copilot.step.flowUnavailable")), None),
                _ => (None, Some(why.clone())),
            },
            (_, Some(why)) => (Some(SharedString::from(why.clone())), None),
        };
        let open = self.open.contains(&step.call);
        let call = step.call.clone();
        let word = cx.text(&format!("copilot.step.{}", step.outcome));
        let head = row()
            .id(("step", place))
            .relative()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .cursor_pointer()
            .hover(|head| head.bg(paint.surface_hover))
            .child(
                symbol("build")
                    .size(px(16.))
                    .text_color(paint.on_surface_variant),
            )
            .child(div().flex_1().min_w_0().truncate().child(title.clone()))
            .child(mark)
            .child(quiet(word, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this.open.remove(&call) {
                    this.open.insert(call.clone());
                }
                this.grew(at, cx);
            }))
            .named(format!("step {}", step.capability));
        column()
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .overflow_hidden()
            .child(head)
            .children(reason.map(|reason| {
                let line = div().px(px(34.)).pb(px(8.)).text_size(px(13.));
                line.text_color(paint.on_surface_variant).child(reason)
            }))
            .when(open, |step_card| {
                let lines = std::iter::once(step.capability.clone()).chain(detail);
                step_card.child(
                    column()
                        .gap(px(4.))
                        .px(px(34.))
                        .pb(px(8.))
                        .children(lines.map(|line| quiet(line, cx))),
                )
            })
            .into_any_element()
    }

    /// What can be done with an answer.
    fn after(&self, at: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let run = &self.rows[at].turn.run;
        let (id, prompt) = (run.id.clone(), run.prompt.clone());
        let text = answer::plain(&run.answer);
        let answered = !run.answer.is_empty();
        let idle = self.running().is_none();
        let rated = self.rated.get(&id).cloned().unwrap_or_default();
        let private = self.private;
        let rate = |verdict: &'static str, icon: &str, words: &str, cx: &mut Context<Self>| {
            let id = id.clone();
            let chosen = rated.verdict == verdict;
            let button = icon_button((verdict, at), icon, cx.text(words)).small();
            let button = if chosen { button.secondary() } else { button };
            button
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.rate(at, id.clone(), verdict, window, cx);
                }))
                .named(verdict)
        };
        let actions = row().gap(px(2.));
        let actions = if answered {
            let copy = icon_button(("copy", at), "content_copy", cx.text("copilot.answer.copy"));
            let aloud = icon_button(("aloud", at), "volume_up", cx.text("copilot.readInBrowser"));
            actions
                .child(
                    copy.small()
                        .on_click(move |_, window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                            toast(cx.text("copilot.answer.copied"), window, cx);
                        })
                        .named("copy-answer"),
                )
                .child(rate("good", "thumb_up", "copilot.rating.good", cx))
                .child(rate("bad", "thumb_down", "copilot.rating.bad", cx))
                .child(
                    aloud
                        .small()
                        .on_click(move |_, window, cx| {
                            toast(cx.text("copilot.voiceOpened"), window, cx);
                            let route = if private {
                                Route::of(["chat", "agent"])
                            } else {
                                Route::of(["copilot"])
                            };
                            open_in_browser(&route, cx);
                        })
                        .named("read-aloud"),
                )
        } else {
            actions
        };
        let again = icon_button(("again", at), "refresh", cx.text("copilot.askAgain")).small();
        actions.child(
            again
                .disabled(!idle)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.say(prompt.clone(), window, cx);
                }))
                .named("ask-again"),
        )
    }

    fn rate(
        &mut self,
        at: usize,
        run: String,
        verdict: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let before = self.rated.entry(run.clone()).or_default();
        if before.verdict == verdict {
            before.asks = verdict == "bad" && !before.asks;
            return self.grew(at, cx);
        }
        before.verdict = verdict;
        before.asks = verdict == "bad";
        before.reasons.clear();
        self.keep_rating(run, window, cx);
        self.grew(at, cx);
    }

    /// Keeps what the person thinks of an answer. The new record takes the place of the one before.
    fn keep_rating(&mut self, run: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rated) = self.rated.get(&run).cloned() else {
            return;
        };
        let reasons: Vec<_> = rated.reasons.iter().map(|one| (*one).to_owned()).collect();
        let input = FeedbackSubmitInput {
            output_id: run.clone(),
            output_kind: Some("copilot_answer".into()),
            level: Some(2),
            channel: Some("page".into()),
            verdict: rated.verdict.into(),
            reasons: (!reasons.is_empty()).then_some(reasons),
            ..Default::default()
        };
        cx.work_in(
            window,
            move |api| {
                let record = api.call::<FeedbackSubmit>(&input)?.id;
                if let Some(id) = rated.record.filter(|before| *before != record) {
                    // The older one is only superfluous: it may stay.
                    drop(api.call::<FeedbackDelete>(&FeedbackDeleteInput { id }));
                }
                Ok(record)
            },
            move |this, answer, window, cx| match answer {
                Ok(record) => {
                    if let Some(rated) = this.rated.get_mut(&run) {
                        rated.record = Some(record);
                    }
                    toast(cx.text("copilot.rating.thanks"), window, cx);
                }
                Err(error) => {
                    this.rated.remove(&run);
                    toast_problem(&error, window, cx);
                }
            },
        );
    }

    /// What was wrong with an answer, if the person wants to say.
    fn wrong(&self, at: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let run = self.rows[at].turn.run.id.clone();
        let rated = self.rated.get(&run).filter(|rated| rated.asks)?;
        let chips = REASONS.iter().map(|reason| {
            let run = run.clone();
            let chosen = rated.reasons.contains(reason);
            let chip = Button::new(*reason)
                .small()
                .label(cx.text(&format!("copilot.rating.reason.{reason}")));
            let chip = if chosen {
                chip.primary()
            } else {
                chip.outline()
            };
            chip.on_click(cx.listener(move |this, _, _, cx| {
                if let Some(rated) = this.rated.get_mut(&run) {
                    if rated.reasons.contains(reason) {
                        rated.reasons.retain(|one| one != reason);
                    } else {
                        rated.reasons.push(reason);
                    }
                }
                cx.notify();
            }))
            .named(format!("reason {reason}"))
        });
        let chips: Vec<_> = chips.collect();
        let (sent, shut) = (run.clone(), run.clone());
        let close = move |this: &mut Self, run: &str, cx: &mut Context<Self>| {
            if let Some(Rated { asks, .. }) = this.rated.get_mut(run) {
                *asks = false;
            }
            this.grew(at, cx);
        };
        Some(
            column()
                .gap(px(8.))
                .p(px(12.))
                .rounded(px(8.))
                .bg(cx.paint().surface_container)
                .child(quiet(cx.text("copilot.rating.reasonsTitle"), cx))
                .child(row().flex_wrap().gap(px(6.)).children(chips))
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            Button::new("rate")
                                .primary()
                                .small()
                                .disabled(rated.reasons.is_empty())
                                .label(cx.text("copilot.rating.submitDetails"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.keep_rating(sent.clone(), window, cx);
                                    close(this, &sent, cx);
                                }))
                                .named("rate"),
                        )
                        .child(
                            Button::new("rate-skip")
                                .ghost()
                                .small()
                                .label(cx.text("copilot.rating.skip"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    close(this, &shut, cx);
                                }))
                                .named("rate-skip"),
                        ),
                )
                .into_any_element(),
        )
    }

    /// What kept the last question from being asked. The question itself is in the field again.
    pub fn trouble(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let error = self.problem.as_ref()?;
        let paint = cx.paint();
        let away = icon_button("trouble-away", "close", cx.text("copilot.visual.close"))
            .on_click(cx.listener(|this, _, _, cx| this.forget_problem(cx)));
        Some(
            row()
                .relative()
                .w_full()
                .max_w(px(WIDTH))
                .gap(px(8.))
                .pl(px(12.))
                .rounded(px(8.))
                .bg(paint.error_container)
                .text_color(paint.on_error_container)
                .child(symbol("error").size(px(18.)))
                .child(div().flex_1().min_w_0().py(px(8.)).child(cx.problem(error)))
                .child(away)
                .named("trouble")
                .into_any_element(),
        )
    }
}

/// The person's own words, with the files they came with.
fn asked(
    prompt: &str,
    files: Vec<(String, String, Option<String>)>,
    cx: &gpui::App,
) -> impl IntoElement + use<> {
    let paint = cx.paint();
    let files = files.into_iter().map(|(name, kind, id)| {
        let named = format!("asked-with {name}");
        let card = row()
            .id(SharedString::from(named.clone()))
            .relative()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .child(symbol(icon_of(&name, &kind)).size(px(18.)))
            .child(div().max_w(px(260.)).truncate().child(name));
        let card = match id {
            Some(id) => card
                .cursor_pointer()
                .hover(|card| card.bg(paint.surface_hover))
                .on_click(move |_, window, cx| open(Route::of(["file", &id]), window, cx)),
            None => card,
        };
        card.named(named)
    });
    let files = files.collect::<Vec<_>>();
    column()
        .items_end()
        .gap(px(6.))
        .child(row().justify_end().flex_wrap().gap(px(6.)).children(files))
        .child(
            div()
                .relative()
                .max_w(px(WIDTH * 0.8))
                .px(px(14.))
                .py(px(9.))
                .rounded(px(14.))
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(prompt.to_owned())
                .named("asked"),
        )
}

/// A word that stands out in a line of others.
pub fn strong(text: impl Into<SharedString>) -> gpui::Div {
    div().font_weight(FontWeight::MEDIUM).child(text.into())
}

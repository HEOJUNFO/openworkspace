//! Surveys: asking several questions, answering them in private, and the card in the conversation with what came of it.

use crate::{
    poll::{card, percent, share},
    timeline::Timeline,
    wire::Room,
};
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputState, Textarea, TextareaState},
    radio::Radio,
};
use ows_api::chat;
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{Ask, chip, column, field, icon_button, quiet, row},
    pick::choice_button,
};
use std::collections::BTreeMap;

const QUESTIONS: usize = 5;
const CHOICES: usize = 10;

struct Question {
    prompt: Entity<InputState>,
    chooses: bool,
    options: Vec<Entity<InputState>>,
    multiple: bool,
}
/// A survey that is being written.
struct Draft {
    title: Entity<InputState>,
    about: Entity<InputState>,
    anonymous: bool,
    questions: Vec<Question>,
    problem: Option<SharedString>,
    busy: bool,
}

fn said(line: &Entity<InputState>, cx: &App) -> String {
    line.read(cx).value().trim().to_owned()
}

impl Draft {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = |id: &str, window: &mut Window, cx: &mut Context<Self>| {
            let hint = cx.text(id);
            cx.new(|cx| InputState::new(window, cx).placeholder(hint))
        };
        Self {
            title: hint("chat.survey.titlePlaceholder", window, cx),
            about: hint("chat.survey.descriptionPlaceholder", window, cx),
            anonymous: true,
            questions: vec![
                Self::question(true, window, cx),
                Self::question(false, window, cx),
            ],
            problem: None,
            busy: false,
        }
    }
    fn question(chooses: bool, window: &mut Window, cx: &mut Context<Self>) -> Question {
        let hint = cx.text("chat.survey.questionPlaceholder");
        Question {
            prompt: cx.new(|cx| InputState::new(window, cx).placeholder(hint)),
            chooses,
            options: (0..2)
                .map(|_| cx.new(|cx| InputState::new(window, cx)))
                .collect(),
            multiple: false,
        }
    }

    /// The questions as the workspace takes them, or nothing while one is not finished.
    fn asked(&self, cx: &App) -> Option<Vec<chat::survey_create::Question>> {
        let questions = self.questions.iter().enumerate().map(|(at, question)| {
            let options: Vec<_> = question
                .options
                .iter()
                .map(|option| said(option, cx))
                .collect();
            let options: Vec<_> = options
                .into_iter()
                .filter(|words| !words.is_empty())
                .collect();
            let prompt = said(&question.prompt, cx);
            let whole = !prompt.is_empty() && (!question.chooses || options.len() > 1);
            whole.then(|| chat::survey_create::Question {
                id: Some(format!("q{}", at + 1)),
                prompt,
                kind: if question.chooses { "choice" } else { "text" }.into(),
                options: question.chooses.then_some(options),
                multiple: question.chooses.then_some(question.multiple),
                required: Some(true),
            })
        });
        questions.collect()
    }
    fn send(
        &mut self,
        room: &str,
        thread: Option<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let title = said(&self.title, cx);
        let Some(questions) = self.asked(cx).filter(|_| !title.is_empty()) else {
            self.problem = Some(cx.text("chat.survey.incomplete"));
            return cx.notify();
        };
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        let input = chat::SurveyCreateInput {
            conversation: room.to_owned(),
            thread,
            title,
            description: Some(said(&self.about, cx)).filter(|about| !about.is_empty()),
            anonymous: Some(self.anonymous),
            questions,
            ..Default::default()
        };
        cx.call_in::<chat::SurveyCreate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => window.close_dialog(cx),
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
    }

    fn draw(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let question = &self.questions[at];
        let number = i64::try_from(at + 1).unwrap_or(0);
        let title = cx.text_with("chat.survey.questionNumber", &[("number", number.into())]);
        let view = cx.entity();
        // The menu of kinds is told apart by the place of its question.
        let id = ["kind-1", "kind-2", "kind-3", "kind-4", "kind-5"][at.min(QUESTIONS - 1)];
        let kinds = vec![
            (true, cx.text("chat.survey.kind.choice")),
            (false, cx.text("chat.survey.kind.text")),
        ];
        let kind = choice_button(id, &question.chooses, kinds, move |chooses, _, cx| {
            view.update(cx, |this, cx| {
                this.questions[at].chooses = chooses;
                cx.notify();
            });
        });
        let remove = (self.questions.len() > 1).then(|| {
            let label = cx.text_with("chat.survey.removeQuestion", &[("number", number.into())]);
            icon_button(SharedString::from(format!("remove {at}")), "close", label)
                .small()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.questions.remove(at);
                    cx.notify();
                }))
                .named(format!("remove-question {number}"))
        });
        let options = question.chooses.then(|| {
            let options = question.options.iter().enumerate().map(|(place, option)| {
                let least = question.options.len() > 2;
                let remove = least.then(|| {
                    let number = i64::try_from(place + 1).unwrap_or(0);
                    let label =
                        cx.text_with("chat.poll.removeOption", &[("number", number.into())]);
                    icon_button(
                        SharedString::from(format!("remove {at} {place}")),
                        "close",
                        label,
                    )
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.questions[at].options.remove(place);
                        cx.notify();
                    }))
                });
                row()
                    .relative()
                    .gap(px(4.))
                    .child(Input::new(option))
                    .children(remove)
                    .named(format!("answer {number} {}", place + 1))
            });
            let options: Vec<_> = options.collect();
            let more = (question.options.len() < CHOICES).then(|| {
                Button::new(SharedString::from(format!("more {at}")))
                    .link()
                    .label(cx.text("chat.poll.addOption"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let option = cx.new(|cx| InputState::new(window, cx));
                        option.update(cx, |option, cx| option.focus(window, cx));
                        this.questions[at].options.push(option);
                        cx.notify();
                    }))
                    .named(format!("add-answer {number}"))
            });
            let several = Checkbox::new(SharedString::from(format!("several {at}")))
                .label(cx.text("chat.poll.multiple"))
                .checked(question.multiple)
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    this.questions[at].multiple = *on;
                    cx.notify();
                }));
            column()
                .gap(px(6.))
                .children(options)
                .child(row().justify_between().children(more).child(several))
        });
        column()
            .gap(px(8.))
            .p(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(kind)
                    .children(remove),
            )
            .child(
                div()
                    .relative()
                    .child(Input::new(&question.prompt))
                    .named(format!("prompt {number}")),
            )
            .children(options)
            .into_any_element()
    }
}

impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let questions: Vec<_> = (0..self.questions.len())
            .map(|at| self.draw(at, cx))
            .collect();
        let more = (self.questions.len() < QUESTIONS).then(|| {
            Button::new("add-question")
                .link()
                .label(cx.text("chat.survey.addQuestion"))
                .on_click(cx.listener(|this, _, window, cx| {
                    let question = Self::question(false, window, cx);
                    this.questions.push(question);
                    cx.notify();
                }))
                .named("add-question")
        });
        let anonymous = Checkbox::new("anonymous")
            .label(cx.text("chat.survey.anonymous"))
            .checked(self.anonymous)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.anonymous = *on;
                cx.notify();
            }));
        let problem = self.problem.clone().map(|problem| {
            div()
                .relative()
                .text_color(cx.paint().error)
                .child(problem)
                .named("form-problem")
        });
        let title = div()
            .relative()
            .child(Input::new(&self.title))
            .named("survey-title");
        let about = div()
            .relative()
            .child(Input::new(&self.about))
            .named("survey-about");
        column()
            .gap(px(12.))
            .child(field(cx.text("chat.survey.titleField"), title, cx))
            .child(field(cx.text("chat.survey.descriptionField"), about, cx))
            .child(
                column()
                    .child(div().relative().child(anonymous).named("anonymous"))
                    .child(quiet(cx.text("chat.survey.anonymousMeans"), cx).pl(px(24.))),
            )
            .children(questions)
            .child(row().children(more))
            .children(problem)
    }
}

/// Asks for a survey's questions and posts it.
pub fn ask_survey(room: &Room, thread: Option<String>, window: &mut Window, cx: &mut App) {
    let draft = cx.new(|cx| Draft::new(window, cx));
    let first = draft.read(cx).title.clone();
    let (shown, room) = (draft.clone(), room.id.clone());
    Ask::new(
        cx.text("chat.survey.createTitle"),
        cx.text("chat.survey.createSubmit"),
    )
    .width(560.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            draft.update(cx, |draft, cx| {
                draft.send(&room, thread.clone(), window, cx)
            });
            false
        },
        window,
        cx,
    );
    first.update(cx, |first, cx| first.focus(window, cx));
}

/// A survey that is being answered.
struct Answers {
    survey: chat::survey_get::Survey,
    chosen: BTreeMap<String, Vec<i64>>,
    written: BTreeMap<String, Entity<TextareaState>>,
    problem: Option<SharedString>,
    busy: bool,
}
impl Answers {
    fn send(&mut self, timeline: Entity<Timeline>, window: &Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        let answers = self.survey.questions.iter().map(|question| {
            let text = self.written.get(&question.id);
            let text = text.map(|text| text.read(cx).value().trim().to_owned());
            let chosen = self.chosen.get(&question.id).cloned();
            chat::survey_answer::Answer {
                question_id: question.id.clone(),
                choice_indices: (question.kind == "choice").then(|| chosen.unwrap_or_default()),
                text,
            }
        });
        let input = chat::SurveyAnswerInput {
            conversation: self.survey.conversation.clone(),
            survey: self.survey.id.clone(),
            answers: answers.collect(),
        };
        let message = self.survey.message_id.clone();
        cx.call_in::<chat::SurveyAnswer>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => {
                    window.close_dialog(cx);
                    timeline.update(cx, |timeline, cx| timeline.read_one(&message, cx));
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
        });
    }
    fn choose(&mut self, question: &chat::survey_get::Question, at: i64, cx: &mut Context<Self>) {
        let chosen = self.chosen.entry(question.id.clone()).or_default();
        if question.multiple != Some(true) {
            *chosen = vec![at];
        } else if chosen.contains(&at) {
            chosen.retain(|kept| *kept != at);
        } else {
            chosen.push(at);
            chosen.sort_unstable();
        }
        cx.notify();
    }
    fn options(
        &self,
        question: &chat::survey_get::Question,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let chosen = self.chosen.get(&question.id).cloned().unwrap_or_default();
        let options = question.options.iter().flatten().zip(0i64..);
        let options = options.map(|(words, at)| {
            let (asked, on) = (question.clone(), chosen.contains(&at));
            let id = SharedString::from(format!("{} {at}", question.id));
            let choose = cx.listener(move |this, _: &bool, _, cx| this.choose(&asked, at, cx));
            let option = if question.multiple == Some(true) {
                Checkbox::new(id)
                    .label(words.clone())
                    .checked(on)
                    .on_click(choose)
                    .into_any_element()
            } else {
                Radio::new(id)
                    .label(words.clone())
                    .checked(on)
                    .on_click(choose)
                    .into_any_element()
            };
            div()
                .relative()
                .child(option)
                .named(format!("say {words}"))
                .into_any_element()
        });
        options.collect()
    }
}
impl Render for Answers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let survey = self.survey.clone();
        let questions = survey.questions.iter().map(|question| {
            let body = match self.written.get(&question.id) {
                Some(text) => {
                    let text = div().relative().child(Textarea::new(text));
                    text.named(format!("write {}", question.prompt))
                        .into_any_element()
                }
                None => column()
                    .gap(px(6.))
                    .children(self.options(question, cx))
                    .into_any_element(),
            };
            column()
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(question.prompt.clone()),
                )
                .child(body)
        });
        let questions: Vec<_> = questions.collect();
        let notice = survey
            .anonymous
            .then(|| quiet(cx.text("chat.survey.anonymousNotice"), cx));
        let problem = self.problem.clone().map(|problem| {
            div()
                .relative()
                .text_color(cx.paint().error)
                .child(problem)
                .named("form-problem")
        });
        column()
            .gap(px(14.))
            .children(notice)
            .children(survey.description.clone().map(|about| quiet(about, cx)))
            .children(questions)
            .children(problem)
    }
}

impl Timeline {
    fn answer_survey(
        &self,
        survey: &chat::survey_get::Survey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let hint = cx.text("chat.survey.textPlaceholder");
        let written = survey
            .questions
            .iter()
            .filter(|question| question.kind != "choice");
        let written = written.map(|question| {
            let hint = hint.clone();
            let text = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 6)
                    .placeholder(hint)
            });
            (question.id.clone(), text)
        });
        let written = written.collect();
        let answers = cx.new(|_| Answers {
            survey: survey.clone(),
            chosen: BTreeMap::new(),
            written,
            problem: None,
            busy: false,
        });
        let (shown, timeline) = (answers.clone(), cx.entity());
        Ask::new(survey.title.clone(), cx.text("chat.survey.submitAnswer"))
            .width(520.)
            .open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| {
                    answers.update(cx, |answers, cx| answers.send(timeline.clone(), window, cx));
                    false
                },
                window,
                cx,
            );
    }

    pub fn survey_card(
        &self,
        survey: &chat::survey_get::Survey,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let me = &Workspace::of(cx).me.user.id;
        let paint = cx.paint();
        let open = survey.state == "open";
        let manages = survey.created_by == *me || self.room.role.as_deref() == Some("manager");
        let count = i64::try_from(survey.questions.len()).unwrap_or(0);
        let mut about = vec![cx.text_with("chat.survey.questionCount", &[("count", count.into())])];
        about.extend(
            survey
                .anonymous
                .then(|| cx.text("chat.survey.anonymousBadge")),
        );
        let state = cx.text(&format!("chat.poll.state.{}", survey.state));
        let results = survey.compiled.iter().flatten().filter(|_| !open);
        let results: Vec<_> = results.map(|item| compiled(item, cx)).collect();
        let overview = survey.overview.clone().filter(|_| !open);
        let answer = open.then(|| {
            if survey.has_answered {
                let words = cx.text("chat.survey.answered");
                return chip(
                    words,
                    paint.surface_container_high,
                    paint.on_surface_variant,
                )
                .into_any_element();
            }
            let survey = survey.clone();
            Button::new(SharedString::from(format!("answer {}", survey.id)))
                .primary()
                .small()
                .label(cx.text("chat.survey.answerPrivately"))
                .on_click(
                    cx.listener(move |this, _, window, cx| this.answer_survey(&survey, window, cx)),
                )
                .named("answer-survey")
                .into_any_element()
        });
        let close = (open && manages).then(|| {
            let survey = survey.clone();
            Button::new(SharedString::from(format!("close {}", survey.id)))
                .link()
                .small()
                .label(cx.text("chat.survey.closeAndCompile"))
                .on_click(cx.listener(move |_, _, window, cx| {
                    let input = chat::SurveyCloseInput {
                        conversation: survey.conversation.clone(),
                        survey: survey.id.clone(),
                    };
                    let message = survey.message_id.clone();
                    cx.call_in::<chat::SurveyClose>(
                        window,
                        input,
                        move |this, answer, window, cx| {
                            this.acted(&message, answer.map(|_| ()), window, cx);
                        },
                    );
                }))
                .named("close-survey")
        });
        let responses = cx.text_with(
            "chat.survey.responseCount",
            &[("count", survey.response_count.into())],
        );
        card(
            "checklist",
            &survey.title,
            about.join(" \u{b7} "),
            Some(state),
            cx,
        )
        .children(survey.description.clone().map(|about| quiet(about, cx)))
        .children(overview.map(|overview| div().child(overview)))
        .children(results)
        .child(
            row()
                .flex_wrap()
                .justify_between()
                .gap(px(8.))
                .child(quiet(responses, cx))
                .child(row().gap(px(4.)).children(close).children(answer)),
        )
        .named(format!("survey {}", survey.title))
        .into_any_element()
    }
}

/// What came of one question.
fn compiled(item: &chat::survey_get::CompiledItem, cx: &App) -> AnyElement {
    let choices = item.choices.iter().flatten().map(|choice| {
        let words = div().child(choice.text.clone()).into_any_element();
        share(
            words,
            choice.count,
            percent(choice.count, item.response_count),
            false,
            cx,
        )
    });
    let texts = item.text_answers.iter().flatten();
    let texts: Vec<_> = texts
        .map(|text| div().pl(px(10.)).child(format!("\u{2022} {text}")))
        .collect();
    let none = item.kind == "text" && texts.is_empty();
    column()
        .gap(px(4.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(item.prompt.clone()),
        )
        .children(choices)
        .children(item.summary.clone().map(|summary| quiet(summary, cx)))
        .children(texts)
        .children(none.then(|| quiet(cx.text("chat.survey.noTextAnswers"), cx)))
        .into_any_element()
}

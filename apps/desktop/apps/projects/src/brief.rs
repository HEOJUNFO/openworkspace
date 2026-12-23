//! The briefing at the top of a project: what moved, what people disagree about and what could go wrong. The facts are
//! worked out here, and the server reads the discussions as this person may read them.

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::projects::{self as api, ProjectDigestOutput, project_digest::Signal};
use ows_client::CallError;
use ows_ui::{
    Calls, Named, Paints, When, Words, Workspace, open, open_link,
    parts::{Pressed, card, column, quiet, row, symbol, waiting_rows},
    people::person,
};

use crate::{
    bits::{assistant, plain_chip, small},
    facts::{Fact, Seen, facts, words_of},
    goal::{Goal, Record},
    report::ask_models,
    sources::Kind,
};

const PARTS: [(&str, &str, &str); 3] = [
    ("progress", "check_circle", "projects.brief.noneProgress"),
    ("difference", "forum", "projects.brief.noneDifference"),
    ("risk", "warning", "projects.brief.noneRisk"),
];
/// How often a model may be asked again while people write.
const PAUSE: Duration = Duration::from_secs(300);

pub struct Brief {
    goal: Entity<Goal>,
    digest: Option<ProjectDigestOutput>,
    models: bool,
    asked: Option<Instant>,
    more: bool,
    /// The signal whose earlier word is shown.
    before: Option<String>,
    looked: i64,
    turn: usize,
    version: i64,
    _heard: [Subscription; 2],
}

/// A line of the briefing, from here or from the server.
enum Line {
    Fact(Fact),
    Signal(Signal),
}

impl Brief {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = [
            cx.observe(&goal, |this, goal, cx| {
                let version = goal.read(cx).ready().map_or(0, |goal| goal.version);
                if version != this.version {
                    this.version = version;
                    this.read(cx);
                }
                cx.notify();
            }),
            cx.follow(
                &["chat.", "office.comment.", "mail.message."],
                |this, cx| this.read(cx),
            ),
        ];
        ask_models(cx, |this: &mut Self, set_up| this.models = set_up);
        // The moment of this look is kept, never what was seen.
        let workspace = Workspace::of(cx);
        let (account, name) = (
            workspace.account(),
            format!("project seen {}", goal.read(cx).id),
        );
        let looked = workspace.store.answer(&account, &name).unwrap_or(0);
        let now = cx.clock().now().timestamp().as_millisecond();
        workspace.store.keep(&account, &name, &now);
        let version = goal.read(cx).ready().map_or(0, |goal| goal.version);
        let mut brief = Self {
            goal,
            digest: None,
            models: false,
            asked: None,
            more: false,
            before: None,
            looked,
            turn: 0,
            version,
            _heard: heard,
        };
        brief.read(cx);
        brief
    }
    /// Whether there is a discussion to read at all.
    fn talks(&self, cx: &App) -> bool {
        self.goal.read(cx).ready().is_some_and(|goal| {
            let excerpt = goal.bindings.iter().any(|one| one.communication.is_some());
            excerpt || !goal.of(Kind::Conversation).is_empty()
        })
    }
    /// Reads the discussion. Many messages at once ask once.
    fn read(&mut self, cx: &mut Context<Self>) {
        if !self.talks(cx) {
            return;
        }
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(600))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.ask(false, cx);
                }
            });
        })
        .detach();
    }
    fn ask(&mut self, short: bool, cx: &mut Context<Self>) {
        let turn = self.turn;
        let input = api::ProjectDigestInput {
            project_id: self.goal.read(cx).id.clone(),
            summarize: Some(short),
        };
        cx.call::<api::ProjectDigest>(input, move |this, answer: Result<_, CallError>, cx| {
            if this.turn != turn {
                return;
            }
            match answer {
                Ok(digest) => this.digest = Some(digest),
                Err(_) if !short => {
                    this.digest = Some(ProjectDigestOutput {
                        partial: true,
                        signals: vec![],
                    });
                }
                Err(_) => {}
            }
            let rested = this.asked.is_none_or(|asked| asked.elapsed() > PAUSE);
            if !short && this.models && rested {
                this.asked = Some(Instant::now());
                this.ask(true, cx);
            }
            cx.notify();
        });
    }

    fn lines(&self, cx: &App) -> Vec<Line> {
        let goal = self.goal.read(cx);
        let Some(record) = goal.ready() else {
            return vec![];
        };
        let files = goal.files.ready().map(|files| {
            let files = files.iter();
            files
                .map(|(id, file)| (id.clone(), file.name.clone(), file.saved))
                .collect::<Vec<_>>()
        });
        let asked = goal.asked.ready().cloned().unwrap_or_default();
        let now = cx.clock().now();
        let seen = Seen {
            goal: &record,
            tasks: &goal.tasks(cx),
            asked: &asked,
            files: &files.unwrap_or_default(),
            now: now.timestamp().as_millisecond(),
            today: now.date(),
            zone: &cx.clock().zone,
            looked: self.looked,
        };
        let signals = self.digest.iter().flat_map(|digest| digest.signals.clone());
        signals
            .map(Line::Signal)
            .chain(facts(&seen).into_iter().map(Line::Fact))
            .collect()
    }

    fn draw_line(&self, at: usize, line: &Line, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let body = |at: usize, words: SharedString| {
            div()
                .id(("brief", at))
                .pressed(paint.focus_ring)
                .rounded(px(6.))
                .hover(|line| line.bg(paint.surface_hover))
                .child(words)
        };
        match line {
            Line::Fact(fact) => {
                let words = cx.text_with(
                    fact.text,
                    &[
                        ("title", fact.title.clone().into()),
                        ("before", fact.title.clone().into()),
                        ("after", fact.after.clone().into()),
                    ],
                );
                let to = fact.to.clone();
                let when = cx.short(fact.at);
                let since = fact.since.then(|| cx.text("projects.context.since"));
                let under =
                    since.map_or(when.to_string(), |since| format!("{since} \u{b7} {when}"));
                column()
                    .child(
                        body(at, words).on_click(move |_, window, cx| open(to.clone(), window, cx)),
                    )
                    .child(small(under, false, cx))
                    .into_any_element()
            }
            Line::Signal(signal) => {
                let link = signal.href.clone();
                let words: SharedString = words_of(signal).to_owned().into();
                let when = cx.short(signal.at as i64);
                let author = signal.author.clone().map(|name| {
                    let id = signal.author_id.clone().unwrap_or_default();
                    row()
                        .gap(px(4.))
                        .child(person(
                            &id,
                            name.clone(),
                            signal.author_picture.clone(),
                            16.,
                            cx,
                        ))
                        .child(small(format!("{name} \u{b7}"), false, cx))
                });
                let short = signal.summary.is_some().then(|| {
                    small(
                        format!("{} \u{b7}", cx.text("projects.brief.ai")),
                        false,
                        cx,
                    )
                });
                let earlier = signal.evidence.as_ref().map(|evidence| {
                    let shown = self.before.as_ref() == Some(&signal.href);
                    let key = signal.href.clone();
                    let label = format!(
                        "{} \u{b7} {}",
                        cx.text(&format!("projects.brief.{}", evidence.relation)),
                        cx.text("projects.brief.previous")
                    );
                    let told = shown.then(|| {
                        let link = evidence.href.clone();
                        column()
                            .pl(px(8.))
                            .border_l_2()
                            .border_color(paint.outline_variant)
                            .child(
                                div()
                                    .id(("earlier", at))
                                    .pressed(paint.focus_ring)
                                    .child(evidence.text.clone())
                                    .on_click(move |_, window, cx| open_link(&link, window, cx)),
                            )
                            .child(small(cx.short(evidence.at as i64), false, cx))
                    });
                    column()
                        .gap(px(4.))
                        .child(
                            row().child(
                                Button::new(("show-earlier", at))
                                    .ghost()
                                    .xsmall()
                                    .label(label)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.before = Some(key.clone())
                                            .filter(|key| this.before.as_ref() != Some(key));
                                        cx.notify();
                                    })),
                            ),
                        )
                        .children(told)
                });
                column()
                    .gap(px(2.))
                    .child(
                        body(at, words).on_click(move |_, window, cx| open_link(&link, window, cx)),
                    )
                    .child(
                        row()
                            .gap(px(4.))
                            .children(short)
                            .children(author)
                            .child(small(when, false, cx)),
                    )
                    .children(earlier)
                    .into_any_element()
            }
        }
    }
}

impl Render for Brief {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let lines = self.lines(cx);
        let (talks, goal) = (self.talks(cx), self.goal.read(cx));
        let id = goal.ready().map(|goal| goal.id.clone());
        let pending = goal.rows.ready().is_none() || (talks && self.digest.is_none());
        let partial = self.digest.as_ref().is_some_and(|digest| digest.partial);
        let kind_of = |line: &Line| match line {
            Line::Fact(fact) => fact.kind.to_owned(),
            Line::Signal(signal) => signal.kind.clone(),
        };
        let mut hidden = 0;
        let mut at = 0;
        let parts = PARTS.map(|(kind, icon, none)| {
            let these = lines
                .iter()
                .filter(|line| kind_of(line) == kind)
                .collect::<Vec<_>>();
            hidden += these.len().saturating_sub(2);
            let most = if self.more { usize::MAX } else { 2 };
            let shown = these.iter().take(most).map(|line| {
                at += 1;
                self.draw_line(at, line, cx)
            });
            let shown = shown.collect::<Vec<_>>();
            let nothing = these.is_empty().then(|| {
                if pending {
                    return waiting_rows(1).into_any_element();
                }
                let words = if partial {
                    "projects.brief.partial"
                } else if !talks && kind == "difference" {
                    "projects.brief.noDiscussion"
                } else {
                    none
                };
                quiet(cx.text(words), cx).into_any_element()
            });
            let color = match kind {
                "progress" => paint.success,
                "risk" => paint.error,
                _ => paint.primary,
            };
            let count = (!these.is_empty()).then(|| plain_chip(these.len().to_string(), cx));
            column()
                .flex_1()
                .min_w(px(220.))
                .gap(px(8.))
                .child(
                    row()
                        .gap(px(6.))
                        .child(symbol(icon).size(px(18.)).text_color(color))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(cx.text(&format!("projects.brief.{kind}"))),
                        )
                        .children(count),
                )
                .children(shown)
                .children(nothing)
        });
        let more = (hidden > 0).then(|| {
            let label = if self.more {
                cx.text("projects.brief.less")
            } else {
                cx.text_with("projects.brief.more", &[("count", hidden.into())])
            };
            row().child(
                Button::new("more-facts")
                    .ghost()
                    .small()
                    .label(label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more = !this.more;
                        cx.notify();
                    }))
                    .named("more-facts"),
            )
        });
        let basis = if partial {
            "projects.brief.partial"
        } else {
            "projects.brief.access"
        };
        let basis = format!(
            "{} \u{b7} {}",
            cx.text("projects.brief.private"),
            cx.text(basis)
        );
        let ask = id.filter(|_| Workspace::of(cx).has("copilot")).map(|id| {
            Button::new("ask-project")
                .ghost()
                .small()
                .icon(symbol("wand_stars").size(px(16.)))
                .label(cx.text("projects.context.ask"))
                .on_click(move |_, window, cx| {
                    open(assistant("").with("project", id.as_str()), window, cx);
                })
                .named("ask-project")
        });
        card(cx)
            .relative()
            .p(px(16.))
            .gap(px(12.))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("projects.brief.title")),
                    )
                    .child(small(basis, false, cx))
                    .child(div().flex_1())
                    .children(ask),
            )
            .child(row().items_start().flex_wrap().gap(px(20.)).children(parts))
            .children(more)
            .named("brief")
    }
}

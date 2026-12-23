//! The projects the person can open, by whose they are and whether they go on.

use gpui::{
    AnyElement, Context, Entity, EventEmitter, FontWeight, IntoElement, KeyDownEvent, Render,
    ScrollStrategy, Subscription, UniformListScrollHandle, Window, div, prelude::*, px,
    uniform_list,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_api::projects::{self as api, project_list::Card};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{Pressed, column, empty, failed, heading, main_head, quiet, row, symbol, waiting_rows},
};

use crate::sources::ms;

pub enum Said {
    Open(String),
    New,
}

pub struct List {
    pub scope: &'static str,
    cards: Loaded<Vec<Card>>,
    /// Whether the organization lets the person begin a project.
    pub begins: bool,
    find: Entity<InputState>,
    /// The project the arrows are on.
    at: Option<usize>,
    scroll: UniformListScrollHandle,
    turn: usize,
    _heard: [Subscription; 2],
}
impl EventEmitter<Said> for List {}

impl List {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("projects.search");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let heard = [
            cx.subscribe(&find, |this: &mut Self, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.at = None;
                    cx.notify();
                }
            }),
            cx.follow(
                &["projects.", "authorization.access.changed"],
                |this, cx| {
                    this.read(cx);
                },
            ),
        ];
        cx.read::<api::IdentityMe>(
            "whether a project may be begun",
            api::IdentityMeInput {
                binding_targets: Some(vec![]),
            },
            |this, answer, cx| {
                this.begins = answer.is_ok_and(|me| me.can_initiate_goal);
                cx.notify();
            },
        );
        let mut list = Self {
            scope: "all",
            cards: Loaded::Waiting,
            begins: false,
            find,
            at: None,
            scroll: UniformListScrollHandle::new(),
            turn: 0,
            _heard: heard,
        };
        list.read(cx);
        list
    }

    pub fn show(&mut self, scope: &'static str, cx: &mut Context<Self>) {
        if self.scope != scope {
            (self.scope, self.cards, self.at) = (scope, Loaded::Waiting, None);
            self.read(cx);
        }
        cx.notify();
    }
    pub fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, scope) = (self.turn, self.scope);
        let archived = scope == "archived";
        let input = api::ProjectListInput {
            state: Some(if archived { "archived" } else { "active" }.into()),
            scope: Some(if archived { "all" } else { scope }.into()),
            cards: Some(true),
            limit: Some(200),
            ..Default::default()
        };
        cx.read::<api::ProjectList>(
            &format!("list of projects {scope}"),
            input,
            move |this, answer, cx| {
                if this.turn == turn {
                    this.cards
                        .take(answer.map(|answer| answer.cards.unwrap_or_default()));
                    cx.notify();
                }
            },
        );
    }

    fn found(&self, cx: &gpui::App) -> Option<Vec<Card>> {
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let fits = |card: &&Card| {
            let summary = card.summary.as_deref().unwrap_or_default();
            card.title.to_lowercase().contains(&wanted) || summary.to_lowercase().contains(&wanted)
        };
        let cards = self.cards.ready()?;
        Some(cards.iter().filter(fits).cloned().collect())
    }

    /// The arrows go through what was found, also from the field it was looked for in, and Enter opens it.
    fn press(&mut self, key: &str, cx: &mut Context<Self>) {
        let cards = self.found(cx).unwrap_or_default();
        let last = cards.len().checked_sub(1);
        match (key, last) {
            ("down", Some(last)) => self.at = Some(self.at.map_or(0, |at| (at + 1).min(last))),
            ("up", Some(last)) => {
                self.at = Some(self.at.map_or(last, |at| at.min(last).saturating_sub(1)));
            }
            ("enter", _) => {
                if let Some(card) = self.at.and_then(|at| cards.get(at)) {
                    cx.emit(Said::Open(card.id.clone()));
                }
            }
            _ => return,
        }
        if let Some(at) = self.at {
            self.scroll.scroll_to_item(at, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    fn draw_card(&self, card: &Card, on: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let id = card.id.clone();
        let about = card
            .summary
            .as_deref()
            .unwrap_or_default()
            .replace('\n', " ");
        let at = ms(&card.updated_at).unwrap_or_default();
        row()
            .id(gpui::SharedString::from(card.id.clone()))
            .relative()
            .w_full()
            .h(px(64.))
            .px(px(16.))
            .gap(px(14.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .pressed(paint.focus_ring)
            .when(on, |line| line.bg(paint.surface_hover))
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(Said::Open(id.clone()))))
            .child(
                row()
                    .flex_none()
                    .size(px(36.))
                    .justify_center()
                    .rounded(px(8.))
                    .bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
                    .child(symbol("folder_open").size(px(20.))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(card.title.clone()),
                    )
                    .children((!about.is_empty()).then(|| quiet(about, cx).min_w_0().truncate())),
            )
            .child(
                quiet(
                    cx.text_with("projects.updated", &[("date", cx.short(at).into())]),
                    cx,
                )
                .flex_none(),
            )
            .named(format!("project {}", card.title))
            .into_any_element()
    }
}

impl Render for List {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let archived = self.scope == "archived";
        let title = if archived {
            "projects.archived".to_owned()
        } else {
            format!("projects.filter.{}", self.scope)
        };
        let begin = (self.begins && !archived).then(|| {
            Button::new("new-project")
                .primary()
                .small()
                .icon(symbol("add").size(px(18.)))
                .label(cx.text("projects.create"))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::New)))
                .named("begin-project")
        });
        let helped = begin.is_some() && Workspace::of(cx).has("copilot");
        let helped = helped.then(|| {
            Button::new("secretary")
                .outline()
                .small()
                .icon(symbol("wand_stars").size(px(16.)))
                .label(cx.text("projects.secretary.start"))
                .on_click(|_, window, cx| {
                    let words = cx.text("projects.secretary.prompt");
                    open(Route::of(["copilot"]).with("prompt", words), window, cx);
                })
                .named("plan-with-secretary")
        });
        let body = match (&self.cards, self.found(cx)) {
            (Loaded::Waiting, _) => waiting_rows(8).into_any_element(),
            (Loaded::Failed(error), _) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                failed(error, again, cx).into_any_element()
            }
            (_, Some(cards)) if !cards.is_empty() => {
                let view = cx.entity();
                uniform_list("projects", cards.len(), move |range, _, cx| {
                    view.update(cx, |this, cx| {
                        let on = this.at;
                        range
                            .map(|at| this.draw_card(&cards[at], on == Some(at), cx))
                            .collect()
                    })
                })
                .track_scroll(&self.scroll)
                .size_full()
                .into_any_element()
            }
            _ => {
                let none = self.cards.ready().is_some_and(Vec::is_empty);
                let words = match (none, archived) {
                    (false, _) => "projects.noMatches",
                    (true, true) => "projects.noArchive",
                    (true, false) => "projects.empty",
                };
                empty("folder_open", cx.text(words), None, cx).into_any_element()
            }
        };
        column()
            .size_full()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.press(event.keystroke.key.as_str(), cx);
            }))
            .child(
                main_head(cx)
                    .child(div().flex_1().child(heading(cx.text(&title))))
                    .child(
                        div()
                            .relative()
                            .w(px(260.))
                            .child(Input::new(&self.find).small().cleanable(true))
                            .named("find-project"),
                    )
                    .children(helped)
                    .children(begin),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(body)
                    .named("projects-list"),
            )
    }
}

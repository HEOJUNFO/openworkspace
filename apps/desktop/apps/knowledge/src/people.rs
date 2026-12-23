//! What suggests the person to colleagues: the messages, minutes and files of theirs that say what they know about. Each
//! can be hidden. And the colleagues who know about something. The page's `KnowledgeContributions.tsx`.

use crate::{
    model::{self, Contribution, Contributions},
    title,
};
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, Render, Role, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::{Capability, knowledge::ExpertiseCorrect};
use ows_ui::{
    Answer, Calls, Loaded, Named, Words, open,
    parts::{column, failed, quiet, row, toast_problem, waiting_rows},
    people::person,
};
use serde_json::{Value, json};

/// Someone was heard saying it in a meeting: `speakerRelation` of the page.
const SAID: &str = "minutes.speakerOf";

pub struct People {
    mine: Loaded<Contributions>,
    field: Entity<InputState>,
    found: Option<Loaded<Contributions>>,
    busy: bool,
}

impl People {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe(&field, |this: &mut Self, _, event: &InputEvent, cx| {
            match event {
                InputEvent::Change => this.found = None,
                InputEvent::PressEnter { .. } => this.find(cx),
                _ => {}
            }
            cx.notify();
        })
        .detach();
        let mut this = Self {
            mine: Loaded::Waiting,
            field,
            found: None,
            busy: false,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.work(
            |api| model::contributions(&api, None),
            |this, answer, cx| {
                this.mine.take(answer);
                cx.notify();
            },
        );
    }
    fn read_more(&mut self, cursor: String, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        cx.work_in(
            window,
            move |api| model::contributions(&api, Some(&cursor)),
            |this, answer, window, cx| {
                this.busy = false;
                match (answer, &mut this.mine) {
                    (Ok(page), Loaded::Ready(mine)) => {
                        mine.next_cursor = page.next_cursor;
                        mine.entries.extend(page.entries);
                    }
                    (Err(error), _) => toast_problem(&error, window, cx),
                    _ => {}
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    fn hide(&mut self, relation: String, hidden: bool, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = json!({ "relation": relation, "hidden": hidden });
        cx.work_in(
            window,
            move |api| api.call_value(ExpertiseCorrect::ID, &input),
            move |this, answer: Answer<Value>, window, cx| {
                this.busy = false;
                match (answer, &mut this.mine) {
                    (Ok(answer), Loaded::Ready(mine)) => {
                        let entry = mine.entries.iter_mut().find(|it| it.relation == relation);
                        if let Some(entry) = entry {
                            entry.hidden = answer["hidden"] == true;
                        }
                        this.found = None;
                    }
                    (Err(error), _) => toast_problem(&error, window, cx),
                    _ => {}
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    fn find(&mut self, cx: &mut Context<Self>) {
        let about = self.field.read(cx).value().trim().to_owned();
        if about.is_empty() {
            return;
        }
        self.found = Some(Loaded::Waiting);
        cx.work(
            move |api| model::colleagues(&api, &about),
            |this, answer, cx| {
                let mut found = Loaded::Waiting;
                found.take(answer);
                this.found = Some(found);
                cx.notify();
            },
        );
        cx.notify();
    }

    /// What a contribution is about, and the way to where it was made.
    fn draw_subject(&self, at: &str, entry: &Contribution, cx: &Context<Self>) -> AnyElement {
        let route = entry.passage().route();
        let text = if entry.role == SAID {
            let said = cx.text("knowledge.people.confirmedSpeaker");
            SharedString::from(format!("{said} {}", entry.subject))
        } else {
            entry.subject.clone().into()
        };
        div()
            .id(SharedString::from(format!("{at} {}", entry.relation)))
            .role(Role::Link)
            .flex_1()
            .min_w_0()
            .when_some(route, |line, route| {
                line.cursor_pointer()
                    .hover(|line| line.underline())
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
            })
            .child(text)
            .into_any_element()
    }

    fn draw_mine(&self, mine: &Contributions, cx: &mut Context<Self>) -> AnyElement {
        let lines: Vec<_> = mine
            .entries
            .iter()
            .map(|entry| {
                let (relation, hidden) = (entry.relation.clone(), entry.hidden);
                let act = Button::new(SharedString::from(format!("hide {relation}")))
                    .outline()
                    .small()
                    .label(cx.text(if hidden {
                        "knowledge.people.include"
                    } else {
                        "knowledge.people.exclude"
                    }))
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.hide(relation.clone(), !hidden, window, cx);
                    }))
                    .named(format!("hide {}", entry.subject));
                row()
                    .gap(px(12.))
                    .py(px(6.))
                    .when(hidden, |line| line.opacity(0.7))
                    .child(self.draw_subject("mine", entry, cx))
                    .child(act)
            })
            .collect();
        let none = lines
            .is_empty()
            .then(|| quiet(cx.text("knowledge.people.noContributions"), cx));
        let more = mine.next_cursor.clone().map(|cursor| {
            Button::new("more-contributions")
                .ghost()
                .small()
                .label(cx.text("knowledge.people.more"))
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.read_more(cursor.clone(), window, cx);
                }))
                .named("more-contributions")
        });
        column()
            .children(none)
            .children(lines)
            .children(more)
            .into_any_element()
    }

    fn draw_found(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        Some(match self.found.as_ref()? {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                ows_ui::fields::problem(cx.problem(error), cx).into_any_element()
            }
            Loaded::Ready(found) if found.entries.is_empty() => {
                quiet(cx.text("knowledge.people.noMatches"), cx)
                    .named("nobody")
                    .into_any_element()
            }
            Loaded::Ready(found) => {
                let lines: Vec<_> = found
                    .entries
                    .iter()
                    .map(|entry| {
                        let name = &entry.person.name;
                        row()
                            .gap(px(10.))
                            .py(px(6.))
                            .child(person(&entry.person.id, name.clone(), None, 28., cx))
                            .child(name.clone())
                            .child(self.draw_subject("found", entry, cx))
                            .named(format!("colleague {name}"))
                    })
                    .collect();
                column().children(lines).into_any_element()
            }
        })
    }
}

impl Render for People {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mine = match &self.mine {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(mine) => self.draw_mine(mine, cx),
        };
        let empty = self.field.read(cx).value().trim().is_empty();
        let find = row()
            .gap(px(8.))
            .child(
                div()
                    .w(px(360.))
                    .relative()
                    .child(Input::new(&self.field))
                    .named("about"),
            )
            .child(
                Button::new("find-people")
                    .primary()
                    .label(cx.text("knowledge.people.search"))
                    .disabled(empty)
                    .on_click(cx.listener(|this, _, _, cx| this.find(cx)))
                    .named("find-people"),
            );
        column()
            .size_full()
            .overflow_y_scrollbar()
            .p(px(24.))
            .child(
                column()
                    .max_w(px(760.))
                    .gap(px(12.))
                    .child(title(cx.text("knowledge.people.find"), None, cx))
                    .child(find)
                    .children(self.draw_found(cx))
                    .child(
                        title(
                            cx.text("knowledge.people.contributions"),
                            Some(cx.text("knowledge.people.explanation")),
                            cx,
                        )
                        .pt(px(16.)),
                    )
                    .child(mine),
            )
    }
}

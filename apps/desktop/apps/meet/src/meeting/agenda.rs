//! A meeting's agenda: what it is to reach, its items with their time, and what was decided on each. Hosts write it
//! before the meeting, and lead by it while it runs.

use super::item::Outcome;
use crate::page::{
    names::Names,
    parts::{section, trouble},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_api::meet::{
    AgendaAdvance, AgendaAdvanceInput, AgendaDecide, AgendaGet, AgendaGetInput, AgendaPark,
    AgendaParkInput, AgendaUpdate, AgendaUpdateInput,
    agenda_get::{Agenda, Item, PreviousOpen, Timekeeping, User},
    agenda_update::{Extend, Item as Item2, Material, Source},
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words,
    parts::{
        Ask, chip, column, failed, icon_button, quiet, row, symbol, toast_problem, waiting_rows,
    },
    pick::{People, Someone},
    when::length,
};

/// What a new item gets when nothing is said, as on the page.
const MINUTES: i64 = 10;
const LONGEST: i64 = 480;

pub struct AgendaPane {
    /// Whose agenda it is: a meeting's, or a call's, which is that of the time it was held.
    of: AgendaGetInput,
    pub(super) host: bool,
    runs: bool,
    names: Entity<Names>,
    pub(super) agenda: Loaded<Agenda>,
    time: Timekeeping,
    missing: Vec<User>,
    goal: Entity<InputState>,
    title: Entity<InputState>,
    minutes: Entity<InputState>,
    owner: Entity<People>,
    park: Entity<InputState>,
    busy: bool,
    _subscriptions: Vec<Subscription>,
}

impl AgendaPane {
    pub fn new(
        of: AgendaGetInput,
        host: bool,
        runs: bool,
        names: Entity<Names>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut line = |id: &str, text: &str| {
            let hint = cx.text(id);
            let text = text.to_owned();
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(text)
            })
        };
        let goal = line("meet.agenda.goalPlaceholder", "");
        let title = line("meet.agenda.addItemPlaceholder", "");
        let minutes = line("meet.agenda.minutesLabel", &MINUTES.to_string());
        let park = line("meet.agenda.parkPlaceholder", "");
        let who = cx.text("meet.detail.itemOwner");
        let owner = cx.new(|cx| People::new(who, window, cx).one());
        let entered = |event: &InputEvent| matches!(event, InputEvent::PressEnter { .. });
        let subscriptions = vec![
            cx.subscribe_in(&goal, window, move |this, _, event, window, cx| {
                if entered(event) || matches!(event, InputEvent::Blur) {
                    this.save_goal(window, cx);
                }
            }),
            cx.subscribe_in(&title, window, move |this, _, event, window, cx| {
                if entered(event) {
                    this.add(window, cx);
                }
                cx.notify();
            }),
            cx.subscribe_in(&park, window, move |this, _, event, window, cx| {
                if entered(event) {
                    this.park(window, cx);
                }
                cx.notify();
            }),
            cx.observe(&names, |_, _, cx| cx.notify()),
            cx.follow(&["meet.agenda."], |this, cx| this.read_soon(cx)),
        ];
        let mut this = Self {
            of,
            host,
            runs,
            names,
            agenda: Loaded::Waiting,
            time: Timekeeping::default(),
            missing: vec![],
            goal,
            title,
            minutes,
            owner,
            park,
            busy: false,
            _subscriptions: subscriptions,
        };
        this.read(window, cx);
        this
    }

    /// Whether the meeting runs, and who leads it.
    pub fn runs(&mut self, runs: bool, host: bool, cx: &mut Context<Self>) {
        (self.runs, self.host) = (runs, host);
        cx.notify();
    }

    fn read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.of.clone();
        cx.call_in::<AgendaGet>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                let goal = answer.agenda.goal.clone().unwrap_or_default();
                this.goal
                    .update(cx, |input, cx| input.set_value(goal, window, cx));
                (this.time, this.missing) = (answer.timekeeping, answer.missing);
                this.take(answer.agenda, cx);
            }
            Err(error) => this.agenda.take(Err(error)),
        });
    }

    /// Reads again after a change elsewhere. What the host is writing stays.
    fn read_soon(&mut self, cx: &mut Context<Self>) {
        let input = self.of.clone();
        cx.call::<AgendaGet>(input, |this, answer, cx| {
            if let Ok(answer) = answer {
                (this.time, this.missing) = (answer.timekeeping, answer.missing);
                this.take(answer.agenda, cx);
            }
        });
    }

    pub(super) fn take(&mut self, agenda: Agenda, cx: &mut Context<Self>) {
        let owners = agenda.items.iter().filter_map(|item| item.owner.clone());
        let acted = agenda.items.iter().flat_map(|item| &item.actions);
        let owners: Vec<_> = owners
            .chain(acted.filter_map(|action| action.owner.clone()))
            .collect();
        self.names.update(cx, |names, cx| names.want(owners, cx));
        self.agenda = Loaded::Ready(agenda);
        cx.notify();
    }

    fn change(
        &mut self,
        make: impl FnOnce(&mut AgendaUpdateInput),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut input = AgendaUpdateInput {
            meeting: self.of.meeting.clone(),
            ..Default::default()
        };
        make(&mut input);
        self.busy = true;
        cx.call_in::<AgendaUpdate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    (this.time, this.missing) = (answer.timekeeping, answer.missing);
                    this.take(answer.agenda, cx);
                }
                Err(error) => {
                    toast_problem(&error, window, cx);
                    this.read_soon(cx);
                }
            }
        });
        cx.notify();
    }

    fn save_goal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let goal = self.goal.read(cx).value().trim().to_owned();
        let known = self.agenda.ready().and_then(|agenda| agenda.goal.clone());
        if self.agenda.ready().is_none() || goal == known.unwrap_or_default() {
            return;
        }
        self.change(|input| input.goal = Some(goal), window, cx);
    }

    /// The minutes that were written, where they are some an item can have.
    fn planned(&self, cx: &gpui::App) -> Option<i64> {
        let minutes = self.minutes.read(cx).value().trim().parse().ok()?;
        (1..=LONGEST).contains(&minutes).then_some(minutes)
    }

    /// Saves the items as they are to be. The list is replaced as one: `expected_revision` keeps a change made
    /// elsewhere meanwhile from being lost.
    fn save_items(&mut self, items: Vec<Item2>, window: &mut Window, cx: &mut Context<Self>) {
        let revision = self.agenda.ready().map(|agenda| agenda.revision);
        self.change(
            |input| {
                input.items = Some(items);
                input.expected_revision = revision;
            },
            window,
            cx,
        );
    }

    fn items(&self) -> Vec<Item2> {
        let items = self.agenda.ready().into_iter().flat_map(|it| &it.items);
        items.map(kept).collect()
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.title.read(cx).value().trim().to_owned();
        let Some(minutes) = self.planned(cx).filter(|_| !title.is_empty() && !self.busy) else {
            return;
        };
        let owner = self.owner.read(cx).chosen().first().cloned();
        let mut items = self.items();
        items.push(Item2 {
            title,
            minutes: Some(minutes),
            owner: owner.as_ref().map(|owner| owner.id.clone()),
            owner_name: owner.map(|owner| owner.name),
            ..Default::default()
        });
        self.title
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.owner.update(cx, |owner, cx| owner.clear(window, cx));
        self.save_items(items, window, cx);
    }

    fn remove(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut items = self.items();
        items.retain(|item| item.id.as_deref() != Some(id));
        self.save_items(items, window, cx);
    }

    fn lift(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut items = self.items();
        let at = items.iter().position(|item| item.id.as_deref() == Some(id));
        if let Some(at) = at.filter(|at| *at > 0) {
            items.swap(at, at - 1);
            self.save_items(items, window, cx);
        }
    }

    fn park(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.park.read(cx).value().trim().to_owned();
        if text.is_empty() {
            return;
        }
        let input = AgendaParkInput {
            meeting: self.of.meeting.clone(),
            text,
            ..Default::default()
        };
        cx.call_in::<AgendaPark>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                this.park
                    .update(cx, |input, cx| input.set_value("", window, cx));
                this.take(answer.agenda, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn advance(&mut self, action: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let input = AgendaAdvanceInput {
            meeting: self.of.meeting.clone(),
            action: Some(action.into()),
            ..Default::default()
        };
        cx.call_in::<AgendaAdvance>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                (this.time, this.missing) = (answer.timekeeping, answer.missing);
                this.take(answer.agenda, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    /// Asks for a decision or a to-do on an item, and records it.
    pub(super) fn record(&mut self, item: &Item, window: &mut Window, cx: &mut Context<Self>) {
        let (this, id) = (cx.entity(), item.id.clone());
        let owner = item.owner.clone().map(|owner| {
            let name = self.names.read(cx).name(&owner, cx);
            Someone::person(owner, name)
        });
        let outcome = cx.new(|cx| Outcome::new(owner, window, cx));
        let asked = outcome.clone();
        Ask::new(
            cx.text("meet.agenda.outcomePlaceholder"),
            cx.text("meet.agenda.record"),
        )
        .open(
            move |_, _| asked.clone().into_any_element(),
            move |window, cx| {
                let input = outcome.update(cx, |outcome, cx| outcome.said(cx));
                let Some(mut input) = input else {
                    return false;
                };
                this.update(cx, |this, cx| {
                    input.meeting = this.of.meeting.clone();
                    input.item_id = Some(id.clone());
                    cx.call_in::<AgendaDecide>(window, input, |this, answer, window, cx| {
                        match answer {
                            Ok(answer) => this.take(answer.agenda, cx),
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    fn draw_goal(&self, agenda: &Agenda, cx: &mut Context<Self>) -> Div {
        let goal = if self.host {
            div()
                .relative()
                .child(Input::new(&self.goal))
                .named("goal")
                .into_any_element()
        } else {
            match &agenda.goal {
                Some(goal) => div().child(goal.clone()).into_any_element(),
                None => quiet(cx.text("meet.agenda.noGoal"), cx).into_any_element(),
            }
        };
        column()
            .gap(px(6.))
            .child(section(cx.text("meet.agenda.goalHeading")))
            .child(goal)
    }

    fn draw_phase(&self, agenda: &Agenda, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let current = agenda
            .items
            .iter()
            .position(|item| Some(&item.id) == agenda.current_item_id.as_ref());
        let progress = current.map(|at| {
            let (at, total) = (at + 1, agenda.items.len());
            let given = [("current", at.into()), ("total", total.into())];
            quiet(cx.text_with("meet.agenda.progress", &given), cx)
        });
        let left = self.time.remaining_seconds.filter(|_| current.is_some());
        let left = left.map(|left| {
            let id = if left < 0 {
                "meet.agenda.timeOver"
            } else {
                "meet.agenda.timeLeft"
            };
            let text = cx.text_with(id, &[("time", length(left.abs()).into())]);
            div()
                .when(left < 0, |time| time.text_color(paint.error))
                .child(text)
        });
        row()
            .gap(px(10.))
            .child(chip(
                cx.text(&format!("meet.agenda.phase.{}", agenda.phase)),
                paint.secondary_container,
                paint.on_secondary_container,
            ))
            .children(progress)
            .children(left)
    }

    /// Leading by the agenda, which the host does while the meeting runs.
    fn draw_leading(&self, agenda: &Agenda, cx: &mut Context<Self>) -> Option<Div> {
        if !self.host || !self.runs {
            return None;
        }
        let step = |action: &'static str, label: &str, cx: &mut Context<Self>| {
            Button::new(action)
                .outline()
                .label(cx.text(label))
                .on_click(cx.listener(move |this, _, window, cx| this.advance(action, window, cx)))
                .named(format!("agenda {action}"))
        };
        let current = agenda.current_item_id.clone();
        let steps: Vec<AnyElement> = match (agenda.phase.as_str(), current) {
            ("planned", _) if !agenda.items.is_empty() => {
                vec![step("open", "meet.agenda.start", cx).into_any_element()]
            }
            ("closing", _) => vec![step("close", "meet.agenda.finish", cx).into_any_element()],
            (_, Some(current)) => vec![
                step("next", "meet.agenda.nextItem", cx).into_any_element(),
                Button::new("extend")
                    .outline()
                    .label(cx.text("meet.agenda.extendFive"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let extend = Extend {
                            item_id: Some(current.clone()),
                            add_minutes: 5,
                        };
                        this.change(|input| input.extend = Some(extend), window, cx);
                    }))
                    .named("agenda extend")
                    .into_any_element(),
                step("closing", "meet.agenda.moveClosing", cx).into_any_element(),
            ],
            _ => return None,
        };
        Some(row().flex_wrap().gap(px(8.)).children(steps))
    }

    fn draw_adding(&self, cx: &mut Context<Self>) -> Div {
        let empty = self.title.read(cx).value().trim().is_empty();
        let wrong = self.planned(cx).is_none();
        let hint = wrong.then(|| trouble(cx.text("meet.detail.minutesHint"), cx));
        column()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.title))
                    .named("item-title"),
            )
            .child(
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .w(px(64.))
                            .flex_none()
                            .child(Input::new(&self.minutes))
                            .named("item-minutes"),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(self.owner.clone())
                            .named("item-owner"),
                    )
                    .child(
                        Button::new("add-item")
                            .primary()
                            .label(cx.text("meet.agenda.add"))
                            .disabled(empty || wrong || self.busy)
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))
                            .named("add-item"),
                    ),
            )
            .children(hint)
    }

    fn draw_parked(&self, agenda: &Agenda, cx: &mut Context<Self>) -> Div {
        let count = [("count", agenda.parked.len().into())];
        let parked: Vec<_> = agenda
            .parked
            .iter()
            .map(|parked| {
                let by = parked.raised_by_name.as_ref().map(|name| {
                    let name = [("name", name.into())];
                    quiet(cx.text_with("meet.agenda.raisedBy", &name), cx)
                });
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(symbol("bookmark").size(px(18.)))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(parked.text.clone())
                            .children(by),
                    )
            })
            .collect();
        let none = parked
            .is_empty()
            .then(|| quiet(cx.text("meet.agenda.noParked"), cx));
        let empty = self.park.read(cx).value().trim().is_empty();
        let parks = self.host.then(|| {
            row()
                .gap(px(8.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .child(Input::new(&self.park))
                        .named("park"),
                )
                .child(
                    Button::new("park-item")
                        .outline()
                        .label(cx.text("meet.agenda.park"))
                        .disabled(empty)
                        .on_click(cx.listener(|this, _, window, cx| this.park(window, cx)))
                        .named("park-item"),
                )
        });
        column()
            .gap(px(8.))
            .child(section(cx.text_with("meet.agenda.parkedHeading", &count)))
            .children(none)
            .children(parked)
            .children(parks)
    }

    fn draw_items(&self, agenda: &Agenda, cx: &mut Context<Self>) -> Div {
        let count = [("count", agenda.items.len().into())];
        let last = agenda.items.len();
        let items: Vec<_> = agenda
            .items
            .iter()
            .enumerate()
            .map(|(at, item)| {
                let changes = (self.host && item.status == "upcoming").then(|| {
                    let (up, gone) = (item.id.clone(), item.id.clone());
                    row()
                        .flex_none()
                        .children((at > 0 && last > 1).then(|| {
                            let label = cx.text("meet.detail.moveUp");
                            icon_button("up", "arrow_upward", label)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.lift(&up, window, cx);
                                }))
                                .named(format!("up {}", item.title))
                        }))
                        .child(
                            icon_button("remove", "close", cx.text("meet.detail.removeItem"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.remove(&gone, window, cx);
                                }))
                                .named(format!("remove {}", item.title)),
                        )
                });
                self.draw_item(item, &self.names, changes, cx)
            })
            .collect();
        let none = items
            .is_empty()
            .then(|| quiet(cx.text("meet.agenda.noItems"), cx));
        column()
            .gap(px(10.))
            .child(section(cx.text_with("meet.agenda.itemsHeading", &count)))
            .children(none)
            .children(items)
    }

    fn draw_previous(&self, open: &PreviousOpen, cx: &mut Context<Self>) -> Option<Div> {
        let decided = open.decisions.iter().flatten().cloned();
        let parked = open
            .parked
            .iter()
            .flatten()
            .filter_map(|it| it.text.clone());
        let acted = open.actions.iter().flatten().filter_map(|action| {
            let text = action.text.clone()?;
            Some(match &action.owner_name {
                Some(owner) => format!("{text} · {owner}"),
                None => text,
            })
        });
        let lines = decided
            .map(|text| ("check_circle", text))
            .chain(acted.map(|text| ("task_alt", text)))
            .chain(parked.map(|text| ("bookmark", text)));
        let lines: Vec<_> = lines
            .map(|(icon, text)| {
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(symbol(icon).size(px(18.)).flex_none())
                    .child(div().min_w_0().child(text))
            })
            .collect();
        (!lines.is_empty()).then(|| {
            column()
                .gap(px(6.))
                .child(section(cx.text("meet.agenda.previousHeading")))
                .children(lines)
        })
    }
}

/// An item as the list is saved with it.
fn kept(item: &Item) -> Item2 {
    let materials = item.materials.as_ref().map(|materials| {
        let kept = materials.iter().map(|one| Material {
            workspace: one.workspace.clone(),
            r#type: one.r#type.clone(),
            id: one.id.clone(),
            source: one.source.as_ref().map(|source| Source {
                connection: source.connection.clone(),
                id: source.id.clone(),
            }),
        });
        kept.collect()
    });
    Item2 {
        id: Some(item.id.clone()),
        title: item.title.clone(),
        minutes: Some(item.minutes),
        owner: item.owner.clone(),
        owner_name: item.owner_name.clone(),
        notes: item.notes.clone(),
        materials,
    }
}

impl Render for AgendaPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let agenda = match &self.agenda {
            Loaded::Waiting => return waiting_rows(4),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, window, cx| this.read(window, cx));
                return failed(error, again, cx);
            }
            Loaded::Ready(agenda) => agenda.clone(),
        };
        let missing = (self.runs && !self.missing.is_empty()).then(|| {
            let count = [("count", self.missing.len().into())];
            let names: Vec<_> = self.missing.iter().map(|one| one.name.as_str()).collect();
            column()
                .gap(px(4.))
                .child(section(cx.text_with("meet.agenda.missingHeading", &count)))
                .child(names.join(&cx.text("meet.detail.comma")))
        });
        // What a call left is no plan any more, and its clock ran out with it.
        let over = self.of.call.is_some() && !self.runs;
        let phase = (!over).then(|| self.draw_phase(&agenda, cx));
        let previous = agenda.previous_open.as_ref();
        column()
            .gap(px(18.))
            .children(phase)
            .children(self.draw_leading(&agenda, cx))
            .child(self.draw_goal(&agenda, cx))
            .children(missing)
            .children(previous.and_then(|open| self.draw_previous(open, cx)))
            .child(self.draw_items(&agenda, cx))
            .children(self.host.then(|| self.draw_adding(cx)))
            .child(self.draw_parked(&agenda, cx))
    }
}

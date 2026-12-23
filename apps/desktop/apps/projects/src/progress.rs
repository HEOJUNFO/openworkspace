//! Tasks and schedule: as a list, on a timeline and in a month, with the plan above them and what they come from below.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    menu::DropdownMenu,
    progress::Progress,
};
use ows_ui::{
    Loaded, Named, Paints, When, Words,
    parts::{
        Pressed, card, column, empty, icon_button, menu_item, quiet, row, symbol, waiting_rows,
    },
    people::person,
    pick::choice_button,
};

use crate::{
    axis::{State, state},
    bits::small,
    dashboard::change,
    gantt::{Gantt, Unscheduled, show},
    goal::{Goal, Record},
    history::History,
    link,
    month::Month,
    plan::{milestone, summary, track},
    rooms,
    sources::{self, Item, Kind},
    task,
};

const PAGE: usize = 50;
const SOURCES: usize = 25;

#[derive(Clone, Copy, Debug, PartialEq)]
enum View {
    List,
    Gantt,
    Month,
}

pub struct Progressing {
    goal: Entity<Goal>,
    view: View,
    find: Entity<InputState>,
    filter: &'static str,
    page: usize,
    planning: bool,
    sources: Option<usize>,
    gantt: Entity<Gantt>,
    month: Entity<Month>,
    history: Entity<History>,
    _heard: Vec<Subscription>,
}
impl Progressing {
    pub fn new(goal: Entity<Goal>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("projects.plan.search");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let gantt = cx.new(|cx| Gantt::new(goal.clone(), cx));
        let heard = vec![
            cx.observe(&goal, |this, _, cx| this.arrange(cx)),
            cx.subscribe(&find, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.page = 0;
                    this.arrange(cx);
                }
            }),
            cx.subscribe_in(&gantt, window, |this, _, _: &Unscheduled, window, cx| {
                this.find
                    .update(cx, |find, cx| find.set_value("", window, cx));
                this.filter = "";
                this.view = View::List;
                this.arrange(cx);
            }),
        ];
        let mut progress = Self {
            month: cx.new(|cx| Month::new(goal.clone(), cx)),
            history: cx.new(|cx| History::new(goal.clone(), cx)),
            goal,
            view: View::List,
            find,
            filter: "",
            page: 0,
            planning: false,
            sources: None,
            gantt,
            _heard: heard,
        };
        progress.arrange(cx);
        progress
    }
    /// Opens the month of a day, as a link to an event asks for it.
    pub fn show_day(&mut self, day: jiff::civil::Date, cx: &mut Context<Self>) {
        self.view = View::Month;
        self.month.update(cx, |month, cx| month.turn(day, cx));
        self.arrange(cx);
    }
    /// Everything of the schedule: tasks as the record has them, events as they were read.
    fn all(&self, cx: &App) -> Vec<Item> {
        let goal = self.goal.read(cx);
        let mut all = goal.tasks(cx);
        let rows = goal.all();
        let others = sources::dated(&rows)
            .into_iter()
            .filter(|item| item.kind == Kind::Event);
        all.extend(others);
        // What has no time is still to be planned and comes first.
        all.sort_by_key(|item| item.start.unwrap_or(i64::MIN));
        all
    }
    fn filtered(&self, cx: &App) -> Vec<Item> {
        let wanted = self.find.read(cx).value().trim().to_lowercase();
        let fits = |item: &Item| {
            let kind = match self.filter {
                "open" => item.kind == Kind::Task && !item.done(),
                "task" => item.kind == Kind::Task,
                "event" => item.kind == Kind::Event,
                _ => true,
            };
            kind && item.title.to_lowercase().contains(&wanted)
        };
        let mut all = self.all(cx).into_iter().filter(fits).collect::<Vec<_>>();
        if self.view == View::List {
            all.sort_by_key(Item::done);
        }
        all
    }
    /// Gives the timeline and the month what they show now.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        let (all, some) = (self.all(cx), self.filtered(cx));
        self.gantt
            .update(cx, |gantt, cx| gantt.show(some, &all, cx));
        self.month.update(cx, |month, cx| month.show(all, cx));
        cx.notify();
    }
    fn dates(item: &Item, cx: &App) -> String {
        let clock = cx.clock();
        let Some(start) = item.start else {
            return cx.text("projects.plan.unscheduled").to_string();
        };
        let Some(end) = item.end else {
            let day = clock.date(start);
            let day = if item.all_day {
                day
            } else {
                format!("{day} {}", clock.time(start))
            };
            return cx
                .text_with("projects.plan.due", &[("date", day.into())])
                .to_string();
        };
        let (first, last) = (clock.at(start).date(), clock.at(end - 1).date());
        let days = clock.dates(first, last);
        if item.all_day || first != last {
            days
        } else {
            format!(
                "{days} \u{b7} {} \u{2013} {}",
                clock.time(start),
                clock.time(end)
            )
        }
    }

    fn draw_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let items = self.filtered(cx);
        if items.is_empty() {
            let narrowed = !self.filter.is_empty() || !self.find.read(cx).value().is_empty();
            let words = if narrowed {
                "projects.plan.noResults"
            } else {
                "projects.panel.empty.progress"
            };
            return empty("checklist", cx.text(words), None, cx)
                .h(px(220.))
                .into_any_element();
        }
        let pages = items.len().div_ceil(PAGE);
        let page = self.page.min(pages - 1);
        let title = |label: &str, cx: &App| small(cx.text(label), false, cx);
        let lines = items.iter().skip(page * PAGE).take(PAGE).map(|item| {
            let how = state(item);
            let (icon, words, ground, ink) = match how {
                State::Done => (
                    "check",
                    "projects.panel.status.done",
                    paint.success_container,
                    paint.on_success_container,
                ),
                State::Late => (
                    "checklist",
                    "projects.summary.overdue",
                    paint.error_container,
                    paint.on_error_container,
                ),
                State::Event if item.meets => (
                    "videocam",
                    "projects.panel.kind.event",
                    paint.tertiary_container,
                    paint.on_surface,
                ),
                State::Event => (
                    "calendar_month",
                    "projects.panel.kind.event",
                    paint.tertiary_container,
                    paint.on_surface,
                ),
                State::Planned => (
                    "checklist",
                    "projects.panel.status.open",
                    paint.surface_container_high,
                    paint.on_surface_variant,
                ),
            };
            let who = item.assignee.as_ref().map(|who| {
                row()
                    .gap(px(6.))
                    .child(person(
                        &who.id,
                        who.name.clone(),
                        who.picture.clone(),
                        22.,
                        cx,
                    ))
                    .child(div().min_w_0().truncate().child(who.name.clone()))
            });
            let (goal, shown) = (self.goal.clone(), item.clone());
            row()
                .id(SharedString::from(item.key()))
                .relative()
                .min_h(px(42.))
                .gap(px(10.))
                .px(px(10.))
                .border_t_1()
                .border_color(paint.outline_variant)
                .pressed(paint.focus_ring)
                .hover(|line| line.bg(paint.surface_hover))
                .on_click(move |_, window, cx| show(&goal, &shown, window, cx))
                .child(symbol(icon).size(px(18.)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .when(how == State::Done, |title| {
                            title.text_color(paint.on_surface_variant)
                        })
                        .child(item.title.clone()),
                )
                .child(row().w(px(160.)).min_w_0().children(who))
                .child(small(Self::dates(item, cx), how == State::Late, cx).w(px(210.)))
                .child(
                    row()
                        .w(px(90.))
                        .child(ows_ui::parts::chip(cx.text(words), ground, ink)),
                )
                .named(format!("item {}", item.title))
        });
        let lines = lines.collect::<Vec<_>>();
        let turn = (pages > 1).then(|| {
            let turn = |id: &'static str,
                        icon: &str,
                        label: &str,
                        to: Option<usize>,
                        cx: &mut Context<Self>| {
                use gpui_component::Disableable;
                icon_button(id, icon, cx.text(label))
                    .disabled(to.is_none())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = to.unwrap_or_default();
                        cx.notify();
                    }))
                    .named(id)
            };
            row()
                .justify_center()
                .gap(px(8.))
                .pt(px(8.))
                .child(turn(
                    "page-before",
                    "chevron_left",
                    "projects.graph.previous",
                    page.checked_sub(1),
                    cx,
                ))
                .child(format!("{} / {pages}", page + 1))
                .child(turn(
                    "page-after",
                    "chevron_right",
                    "projects.graph.next",
                    Some(page + 1).filter(|to| *to < pages),
                    cx,
                ))
        });
        column()
            .relative()
            .child(
                row()
                    .gap(px(10.))
                    .px(px(10.))
                    .pb(px(6.))
                    .child(div().w(px(18.)))
                    .child(title("projects.plan.item", cx).flex_1())
                    .child(title("projects.team.owner", cx).w(px(160.)))
                    .child(title("projects.plan.dates", cx).w(px(210.)))
                    .child(title("projects.filter.state", cx).w(px(90.))),
            )
            .children(lines)
            .children(turn)
            .named("items")
            .into_any_element()
    }
    fn draw_tools(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let views = [
            (View::List, "view-list", "projects.plan.list"),
            (View::Gantt, "view-gantt", "projects.panel.gantt"),
            (View::Month, "view-month", "projects.panel.kind.calendar"),
        ];
        let views = views.map(|(view, id, label)| {
            Button::new(id)
                .outline()
                .small()
                .selected(self.view == view)
                .label(cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.view = view;
                    this.arrange(cx);
                }))
                .named(id)
        });
        let this = cx.entity().downgrade();
        let filters = [
            ("", "projects.plan.all"),
            ("open", "projects.plan.focus"),
            ("task", "projects.panel.kind.task"),
            ("event", "projects.panel.kind.event"),
        ];
        let filters = filters.map(|(id, label)| (id, cx.text(label))).to_vec();
        let filter = choice_button(
            "schedule-filter",
            &self.filter,
            filters,
            move |filter, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.filter = filter;
                    this.page = 0;
                    this.arrange(cx);
                });
            },
        );
        let narrow = (self.view != View::Month).then(|| {
            row()
                .gap(px(6.))
                .child(
                    div()
                        .relative()
                        .w(px(200.))
                        .child(Input::new(&self.find).small().cleanable(true))
                        .named("find-item"),
                )
                .child(filter)
        });
        let goal = self.goal.read(cx).ready();
        let create = goal.filter(|goal| goal.editable()).map(|record| {
            let goal = self.goal.clone();
            let planned = record.schedule_id.is_some();
            let meets = rooms::may(cx);
            let button = Button::new("create")
                .primary()
                .small()
                .icon(symbol("add").size(px(16.)))
                .label(cx.text("projects.plan.create"))
                .dropdown_menu(move |menu, _, cx| {
                    let act = |then: fn(&Entity<Goal>, &mut Window, &mut App)| {
                        let goal = goal.clone();
                        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                            then(&goal, window, cx)
                        }
                    };
                    let menu = menu.item(
                        menu_item(
                            "create-task",
                            "checklist",
                            cx.text("projects.panel.createTask"),
                        )
                        .on_click(act(|goal, window, cx| {
                            task::create(goal, task::Draft::default(), window, cx)
                        })),
                    );
                    let menu = menu.when(planned, |menu| {
                        menu.item(
                            menu_item(
                                "create-event",
                                "calendar_month",
                                cx.text("projects.plan.createEvent"),
                            )
                            .on_click(act(|goal, window, cx| {
                                rooms::schedule(goal, None, None, window, cx);
                            })),
                        )
                    });
                    let menu = menu.item(
                        menu_item(
                            "create-milestone",
                            "flag",
                            cx.text("projects.plan.createMark"),
                        )
                        .on_click(act(|goal, window, cx| milestone(goal, None, window, cx))),
                    );
                    let menu = menu.when(meets, |menu| {
                        menu.item(
                            menu_item(
                                "create-meeting",
                                "videocam",
                                cx.text("projects.plan.instant"),
                            )
                            .on_click(act(|goal, window, cx| rooms::begin(goal, None, window, cx))),
                        )
                    });
                    menu.separator()
                        .item(
                            menu_item("link-task", "link", cx.text("projects.panel.add.task"))
                                .on_click(act(|goal, window, cx| {
                                    link::open(goal, Kind::Task, window, cx)
                                })),
                        )
                        .item(
                            menu_item("link-event", "link", cx.text("projects.panel.addSchedule"))
                                .on_click(act(|goal, window, cx| {
                                    link::open(goal, Kind::Event, window, cx)
                                })),
                        )
                });
            div().relative().child(button).named("create")
        });
        let refresh = icon_button("refresh", "refresh", cx.text("projects.panel.refresh"))
            .on_click(cx.listener(|this, _, _, cx| this.goal.update(cx, |goal, cx| goal.read(cx))))
            .named("refresh");
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(row().gap(px(4.)).children(views))
            .child(div().flex_1())
            .children(narrow)
            .child(refresh)
            .children(create)
    }
    fn draw_plan(&self, tasks: &[Item], cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let done = tasks.iter().filter(|task| task.done()).count();
        let count = tasks.len();
        let meter =
            (count > 0).then(|| {
                row()
                    .gap(px(10.))
                    .child(div().w(px(120.)).child(
                        Progress::new("tasks-done").value(done as f32 / count as f32 * 100.),
                    ))
                    .child(quiet(
                        cx.text_with(
                            "projects.plan.completedCount",
                            &[("done", done.into()), ("count", count.into())],
                        ),
                        cx,
                    ))
            });
        let toggle = Button::new("plan-overview")
            .ghost()
            .small()
            .icon(
                symbol(if self.planning {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(16.)),
            )
            .label(cx.text("projects.plan.overview"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.planning = !this.planning;
                cx.notify();
            }))
            .named("plan-overview");
        let record = self.goal.read(cx).ready().filter(|_| self.planning);
        let body = record.map(|record| {
            let edit = (record.manages() && record.active()).then(|| {
                let goal = self.goal.clone();
                Button::new("edit-plan")
                    .outline()
                    .small()
                    .label(cx.text("projects.plan.change"))
                    .on_click(move |_, window, cx| change(&goal, window, cx))
            });
            let track = track(&self.goal, &record, tasks, cx);
            column()
                .gap(px(12.))
                .children(summary(&record, tasks, edit, cx))
                .children(track)
        });
        column()
            .gap(px(10.))
            .child(row().gap(px(12.)).child(toggle).children(meter))
            .children(body)
    }
    /// The tasks, events and calendars it is made of, to open them or let go of them.
    fn draw_sources(&self, edits: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.goal.read(cx).all();
        let rows = rows
            .iter()
            .filter(|row| matches!(row.kind, Kind::Task | Kind::Event | Kind::Calendar))
            .collect::<Vec<_>>();
        if rows.is_empty() {
            return None;
        }
        let open = self.sources.is_some();
        let pages = rows.len().div_ceil(SOURCES);
        let page = self.sources.unwrap_or_default().min(pages - 1);
        let toggle = Button::new("sources")
            .ghost()
            .small()
            .icon(
                symbol(if open {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(16.)),
            )
            .label(cx.text_with("projects.plan.sourceCount", &[("count", rows.len().into())]))
            .on_click(cx.listener(|this, _, _, cx| {
                this.sources = if this.sources.is_some() {
                    None
                } else {
                    Some(0)
                };
                cx.notify();
            }))
            .named("sources");
        let lines = rows
            .iter()
            .skip(page * SOURCES)
            .take(SOURCES)
            .filter(|_| open)
            .map(|one| {
                let title = match &one.item {
                    Some(item) if !item.title.is_empty() => item.title.clone(),
                    Some(_) => cx
                        .text(&format!("projects.panel.kind.{}", one.kind.id()))
                        .to_string(),
                    None => cx.text("projects.panel.unavailable").to_string(),
                };
                let under = one
                    .item
                    .as_ref()
                    .map(|item| small(link::details(item, cx), false, cx).into_any_element());
                let unlink = edits.then(|| {
                    let (goal, binding) = (self.goal.clone(), one.binding.clone());
                    Button::new(SharedString::from(format!("unlink {}", one.binding.id)))
                        .ghost()
                        .small()
                        .label(cx.text("projects.panel.unlink"))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            goal.update(cx, |goal, cx| goal.unlink(&binding, window, cx));
                        })
                        .named(format!("unlink {title}"))
                        .into_any_element()
                });
                crate::bits::line(
                    format!("source {title}"),
                    symbol(one.kind.icon()).size(px(18.)),
                    title,
                    under,
                    unlink,
                    one.item.as_ref().and_then(|item| item.route.clone()),
                    cx,
                )
            });
        let lines = lines.collect::<Vec<_>>();
        let turn = (open && pages > 1).then(|| {
            let next = (page + 1) % pages;
            row().justify_center().child(
                Button::new("sources-next")
                    .ghost()
                    .small()
                    .label(format!("{} / {pages}", page + 1))
                    .icon(symbol("chevron_right").size(px(16.)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.sources = Some(next);
                        cx.notify();
                    }))
                    .named("sources-next"),
            )
        });
        Some(
            column()
                .gap(px(4.))
                .child(row().child(toggle))
                .children(lines)
                .children(turn)
                .into_any_element(),
        )
    }
}
impl Render for Progressing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let tasks = self.goal.read(cx).tasks(cx);
        let waits = tasks.is_empty() && !matches!(self.goal.read(cx).rows, Loaded::Ready(_));
        let body = match self.view {
            _ if waits => waiting_rows(4).into_any_element(),
            View::List => self.draw_list(cx),
            View::Gantt => self.gantt.clone().into_any_element(),
            View::Month => self.month.clone().into_any_element(),
        };
        let plan = self.draw_plan(&tasks, cx).into_any_element();
        let tools = self.draw_tools(cx).into_any_element();
        let sources = self.draw_sources(goal.editable(), cx);
        column()
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::BOLD)
                    .child(cx.text("projects.panel.title.progress")),
            )
            .child(tools)
            .child(card(cx).p(px(12.)).child(plan))
            .child(body)
            .children(sources)
            .child(self.history.clone())
    }
}

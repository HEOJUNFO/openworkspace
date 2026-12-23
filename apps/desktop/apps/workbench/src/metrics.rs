//! One card for each app: how much was done there in the period and how much stands open now, and the panel that
//! shows what the numbers are made of.

use crate::{
    activity::{Kind, State, by_month},
    data::Row,
    history::{Feed, Which, said_of},
    overview::Overview,
    rows::{arrow, aside, copy, line, link, mark, note, tab, tone},
    week,
};
use gpui::{Context, Div, FontWeight, Role, SharedString, Stateful, Window, div, prelude::*, px};
use gpui_component::{Disableable, Sizable, button::Button, scroll::ScrollableElement};
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, icon_button, quiet, row, symbol, waiting_rows},
    texts::grouped,
};

/// How far what an app answered can be relied on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ready,
    Loading,
    Failed,
    /// Some of it is missing or was cleared away, so the numbers are the least there can be.
    Partial,
    /// The person has no mailbox here.
    Missing,
}

/// A number under the large one, and what it counts: things that stand open now, or ways something was done.
pub struct Slice {
    label: SharedString,
    tab: SharedString,
    count: usize,
    rows: Option<Vec<Row>>,
    actions: &'static [&'static str],
}

/// What the panel beside the overview shows.
pub struct Panel {
    pub kind: Kind,
    pub slice: Option<usize>,
    pub feed: Feed,
    /// How many of the rows that stand open are drawn.
    pub limit: usize,
}
impl Panel {
    fn new(kind: Kind, slice: Option<usize>, day: Option<jiff::civil::Date>) -> Self {
        Self {
            kind,
            slice,
            feed: Feed {
                kind: Some(kind),
                day,
                ..Default::default()
            },
            limit: 20,
        }
    }
}

impl Overview {
    pub(crate) fn status(&self, kind: Kind) -> Status {
        use ows_ui::Loaded::{Failed, Waiting};
        let data = &self.data;
        macro_rules! told {
            ($($part:expr),*) => {
                if $(matches!($part, Failed(_)))||* {
                    return Status::Failed;
                } else if $(matches!($part, Waiting))||* {
                    return Status::Loading;
                }
            };
        }
        match kind {
            Kind::Calendar => told!(data.calendar),
            Kind::Mail => told!(data.mail),
            Kind::Drive => told!(data.evidence, data.files),
            Kind::Tasks => told!(data.evidence, data.tasks),
            Kind::Chat => told!(data.evidence, data.chat),
            Kind::Approvals => told!(data.evidence, data.approvals),
        }
        if kind == Kind::Mail {
            return match data.mail.ready() {
                Some(mail) if !mail.connected => Status::Missing,
                Some(mail) if mail.incomplete => Status::Partial,
                _ => Status::Ready,
            };
        }
        let partial = data.evidence.ready().is_some_and(|evidence| {
            kind.is_recorded() && evidence.partial.iter().any(|source| source == kind.id())
        });
        if partial {
            Status::Partial
        } else {
            Status::Ready
        }
    }

    fn slices(&self, kind: Kind, cx: &Context<Self>) -> Vec<Slice> {
        let text = |id: &str, count: usize| cx.text_with(id, &[("count", count.into())]);
        let current = |label: &str, tab: &str, rows: Vec<Row>, count: usize| Slice {
            label: text(label, count),
            tab: cx.text(tab),
            count,
            rows: Some(rows),
            actions: &[],
        };
        let history = |label: &str, tab: &str, actions: &'static [&'static str]| {
            let records = self.worked.records.iter();
            let count = records
                .filter(|record| record.is(kind) && actions.contains(&record.action))
                .count();
            Slice {
                label: text(label, count),
                tab: cx.text(tab),
                count,
                rows: None,
                actions,
            }
        };
        match kind {
            Kind::Tasks => {
                let open = self.task_rows(cx).into_iter();
                let open = open.filter(|(state, _)| *state != State::Done);
                let open: Vec<_> = open.map(|(_, row)| row).collect();
                let late: Vec<_> = open.iter().filter(|row| row.overdue).cloned().collect();
                let (all, some) = (open.len(), late.len());
                vec![
                    current("workbench.openCount", "workbench.tab.open", open, all),
                    current("workbench.lateCount", "workbench.state.overdue", late, some),
                ]
            }
            Kind::Calendar => {
                let ahead = self.data.agenda.ready();
                let ahead = ahead.map(|(rows, _)| {
                    current(
                        "workbench.aheadCount",
                        "workbench.title.calendar",
                        rows.clone(),
                        rows.len(),
                    )
                });
                ahead.into_iter().collect()
            }
            Kind::Drive => vec![
                history(
                    "workbench.createdCount",
                    "workbench.tab.created",
                    &["created"],
                ),
                history("workbench.editedCount", "workbench.tab.edited", &["edited"]),
            ],
            Kind::Mail => vec![
                history(
                    "workbench.receivedCount",
                    "workbench.tab.received",
                    &["received"],
                ),
                history("workbench.sentCount", "workbench.tab.sent", &["outgoing"]),
            ],
            Kind::Approvals => vec![
                history(
                    "workbench.filedCount",
                    "workbench.tab.filed",
                    &["submitted"],
                ),
                history(
                    "workbench.reviewedCount",
                    "workbench.tab.reviewed",
                    &["decided", "returned"],
                ),
            ],
            Kind::Chat => {
                let rooms = self.data.chat.ready().map_or(&[][..], |rooms| rooms);
                let rows = |some: Vec<&crate::activity::Record>| -> Vec<Row> {
                    let rows = some.into_iter().map(|room| Row {
                        title: room.title.clone(),
                        link: room.link.clone(),
                        at: Some(room.at),
                        mentions: room.mentions,
                        ..Default::default()
                    });
                    rows.collect()
                };
                let unread = rows(rooms.iter().filter(|room| room.unread).collect());
                let named = rows(rooms.iter().filter(|room| room.mentions > 0).collect());
                let mentions: i64 = rooms.iter().map(|room| room.mentions).sum();
                let count = unread.len();
                vec![
                    current("workbench.unreadCount", "workbench.unread", unread, count),
                    current(
                        "workbench.mention",
                        "workbench.tab.mentions",
                        named,
                        mentions as usize,
                    ),
                ]
            }
        }
    }

    pub(crate) fn inspect(
        &mut self,
        kind: Kind,
        slice: Option<usize>,
        day: Option<jiff::civil::Date>,
        cx: &mut Context<Self>,
    ) {
        self.panel = Some(Panel::new(kind, slice, day));
        cx.notify();
    }

    pub(crate) fn draw_metrics(&self, cx: &mut Context<Self>) -> Div {
        let kinds = self.kinds(cx);
        let cards: Vec<_> = kinds
            .iter()
            .map(|kind| self.draw_metric(*kind, cx))
            .collect();
        row()
            .w_full()
            .flex_wrap()
            .items_stretch()
            .gap(px(12.))
            .children(cards)
            .relative()
            .named("metrics")
    }

    fn draw_metric(&self, kind: Kind, cx: &mut Context<Self>) -> Stateful<Div> {
        let paint = cx.paint();
        let status = self.status(kind);
        let label = cx.text(&format!("workbench.stat.{}", kind.id()));
        let of_kind = |at: &&usize| self.worked.records[**at].is(kind);
        let total = self
            .worked
            .records
            .iter()
            .filter(|one| one.is(kind))
            .count();
        let count = match status {
            Status::Ready => grouped(total as i64),
            Status::Partial if total > 0 => format!("{}+", grouped(total as i64)),
            _ => "\u{2014}".to_owned(),
        };
        let monthly = self.worked.days.len() > 31;
        let months = monthly.then(|| by_month(&self.worked.days));
        let series = months.as_deref().unwrap_or(&self.worked.days);
        let values: Vec<_> = series
            .iter()
            .map(|pile| pile.records.iter().filter(of_kind).count())
            .collect();
        let most = values.iter().copied().max().unwrap_or(1).max(1) as f32;
        let lively = values.iter().filter(|value| **value > 0).count() > 1;
        let spark = (status == Status::Ready && lively).then(|| {
            row()
                .h(px(22.))
                .items_end()
                .gap(px(2.))
                .children(values.iter().map(|value| {
                    div()
                        .flex_1()
                        .max_w(px(8.))
                        .h(px((22. * *value as f32 / most).max(2.)))
                        .rounded(px(1.))
                        .bg(tone(kind, cx).opacity(if *value > 0 { 0.85 } else { 0.2 }))
                }))
        });
        let slices = self.slices(kind, cx);
        let said = match status {
            Status::Missing => Some(cx.text("workbench.mailMissing")),
            Status::Partial => Some(cx.text("workbench.incomplete")),
            Status::Failed => Some(cx.text("workbench.partial")),
            Status::Loading => Some(cx.text("workbench.loading")),
            Status::Ready if slices.is_empty() => Some(match self.data.agenda {
                ows_ui::Loaded::Failed(_) => cx.text("workbench.partial"),
                _ => cx.text("workbench.loading"),
            }),
            Status::Ready => None,
        };
        let parts: Vec<_> = slices
            .into_iter()
            .enumerate()
            .filter(|_| said.is_none())
            .map(|(at, slice)| {
                let late = kind == Kind::Tasks && at == 1 && slice.count > 0;
                let name = format!("{} {at}", kind.id());
                div()
                    .id(SharedString::from(name.clone()))
                    .role(Role::Button)
                    .relative()
                    .tab_index(0)
                    .flex_none()
                    .rounded(px(4.))
                    .px(px(3.))
                    .cursor_pointer()
                    .hover(|part| part.bg(paint.surface_container_high))
                    .focus_visible(|part| part.border_1().border_color(paint.focus_ring))
                    .when(late, |part| part.text_color(paint.error))
                    .child(slice.label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.inspect(kind, Some(at), None, cx);
                    }))
                    .named(format!("slice {name}"))
            })
            .collect();
        column()
            .id(kind.id())
            .role(Role::Button)
            .aria_label(format!("{label} {count}"))
            .relative()
            .tab_index(0)
            .flex_1()
            .min_w(px(150.))
            .p(px(14.))
            .gap(px(6.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .cursor_pointer()
            .hover(|card| card.bg(paint.surface_container))
            .focus_visible(|card| card.border_color(paint.focus_ring))
            .on_click(cx.listener(move |this, _, _, cx| this.inspect(kind, None, None, cx)))
            .child(
                row()
                    .gap(px(8.))
                    .child(mark(kind.icon(), tone(kind, cx), 28.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(13.))
                            .line_height(px(16.))
                            .child(label),
                    ),
            )
            .child(
                row()
                    .items_end()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(28.))
                            .line_height(px(32.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(count),
                    )
                    .children(spark.map(|spark| spark.flex_1().justify_end())),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(4.))
                    .ml(px(-3.))
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .children(said.map(|said| div().min_w_0().px(px(3.)).child(said)))
                    .children(parts),
            )
            .named(format!("metric {}", kind.id()))
    }

    pub(crate) fn draw_panel(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let panel = self.panel.as_ref()?;
        let paint = cx.paint();
        let (kind, chosen, limit) = (panel.kind, panel.slice, panel.limit);
        let status = self.status(kind);
        let mut slices = self.slices(kind, cx);
        let total = self
            .worked
            .records
            .iter()
            .filter(|one| one.is(kind))
            .count();
        let tabs: Vec<_> =
            std::iter::once((cx.text(&format!("workbench.tab.{}", kind.id())), total))
                .chain(slices.iter().map(|slice| (slice.tab.clone(), slice.count)))
                .enumerate()
                .map(|(at, (label, count))| {
                    let on = at == chosen.map_or(0, |slice| slice + 1);
                    let label = SharedString::from(format!("{} {label}", grouped(count as i64)));
                    tab(("tab", at), label, on, cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.inspect(kind, at.checked_sub(1), None, cx);
                        }))
                        .named(format!("tab {at}"))
                })
                .collect();
        let slice = chosen
            .filter(|at| status == Status::Ready && *at < slices.len())
            .map(|at| slices.swap_remove(at));
        let current = slice.as_ref().is_some_and(|slice| slice.rows.is_some());
        let title = if slice.is_some() {
            cx.text(&format!("workbench.feed.{}", kind.id()))
        } else {
            cx.text(&format!("workbench.stat.{}", kind.id()))
        };
        let under = if current && kind == Kind::Calendar {
            cx.text("workbench.title.calendar")
        } else if current {
            cx.text("workbench.current")
        } else {
            let range = &self.range;
            cx.clock().dates(range.first(), range.last()).into()
        };
        let head = row()
            .p(px(16.))
            .gap(px(12.))
            .child(mark(kind.icon(), tone(kind, cx), 40.))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(quiet(under, cx)),
            )
            .child(
                icon_button("panel-close", "close", cx.text("ui.close"))
                    .on_click(cx.listener(|this, _, window, cx| this.close_panel(window, cx)))
                    .named("panel-close"),
            );
        if let Some(slice) = &slice {
            let actions = slice.actions;
            self.panel.as_mut().expect("it is open").feed.actions = actions;
        }
        let body = self.draw_inside(kind, status, slice, total, limit, cx);
        let foot = (status != Status::Missing).then(|| {
            row()
                .p(px(12.))
                .border_t_1()
                .border_color(paint.outline_variant)
                .child(
                    link(
                        "open-app",
                        cx.text(&format!("workbench.open.{}", kind.id())),
                        kind.link(),
                    )
                    .named("open-app"),
                )
        });
        Some(
            div()
                .absolute()
                .size_full()
                .top_0()
                .left_0()
                .occlude()
                .child(
                    div()
                        .id("panel-ground")
                        .size_full()
                        .bg(gpui::black().opacity(0.28))
                        .on_click(cx.listener(|this, _, window, cx| this.close_panel(window, cx))),
                )
                .child(
                    column()
                        .id("panel")
                        .absolute()
                        .top_0()
                        .right_0()
                        .h_full()
                        .w(px(510.))
                        .max_w_full()
                        .occlude()
                        .bg(paint.surface)
                        .border_l_1()
                        .border_color(paint.outline_variant)
                        .shadow_lg()
                        .child(head)
                        .children((status == Status::Ready).then(|| {
                            row()
                                .flex_wrap()
                                .px(px(16.))
                                .pb(px(8.))
                                .gap(px(4.))
                                .children(tabs)
                        }))
                        .child(
                            div().flex_1().min_h_0().child(
                                column()
                                    .size_full()
                                    .overflow_y_scrollbar()
                                    .px(px(16.))
                                    .pb(px(16.))
                                    .gap(px(6.))
                                    .child(body),
                            ),
                        )
                        .children(foot)
                        .named("panel"),
                ),
        )
    }

    pub(crate) fn close_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.panel = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn draw_inside(
        &self,
        kind: Kind,
        status: Status,
        slice: Option<Slice>,
        total: usize,
        limit: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let retry = |cx: &mut Context<Self>| {
            Button::new("retry")
                .outline()
                .label(cx.text("workbench.refresh"))
                .disabled(self.is_reading())
                .on_click(cx.listener(|this, _, _, cx| this.read_all(cx)))
                .named("retry")
        };
        let body = column().w_full().gap(px(6.));
        let nothing = |title: SharedString, hint: Option<SharedString>, cx: &Context<Self>| {
            column()
                .w_full()
                .py(px(36.))
                .gap(px(10.))
                .items_center()
                .text_center()
                .child(mark(kind.icon(), tone(kind, cx), 48.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                .children(hint.map(|hint| quiet(hint, cx).max_w(px(360.))))
        };
        match status {
            Status::Loading => return body.child(waiting_rows(4)),
            Status::Missing => {
                let connect = self.data.mail.ready().is_some_and(|mail| mail.may_connect);
                return body.child(
                    nothing(cx.text("workbench.mailMissing"), None, cx).children(connect.then(
                        || {
                            link("connect", cx.text("workbench.connect"), "#/mail?setup=1")
                                .named("connect")
                        },
                    )),
                );
            }
            Status::Failed if total == 0 => {
                let said = cx.text("workbench.unavailable");
                return body.child(nothing(said, None, cx).child(retry(cx)));
            }
            _ => {}
        }
        let empty = slice.as_ref().map_or(total, |slice| slice.count) == 0;
        let current = slice.as_ref().is_some_and(|slice| slice.rows.is_some());
        let told = if current {
            cx.text(&format!("workbench.now.{}", kind.id()))
        } else {
            cx.text(&format!("workbench.counts.{}", kind.id()))
        };
        if status == Status::Ready && empty {
            let title = match &slice {
                Some(_) if current => cx.text("workbench.noneNow"),
                Some(_) => cx.text("workbench.quiet"),
                None => cx.text(&format!("workbench.noActivity.{}", kind.id())),
            };
            // Nothing was finished, though this much stands open.
            let open = self.slices(kind, cx).into_iter().next();
            let open = open.filter(|open| slice.is_none() && open.count > 0);
            let open = open.and_then(|open| Some((open.label, open.rows?)));
            let act = open.is_none();
            return body
                .child(
                    nothing(title, Some(told), cx)
                        .when(act && kind == Kind::Tasks, |none| {
                            none.child(
                                Button::new("add-task")
                                    .outline()
                                    .icon(symbol("add"))
                                    .label(cx.text("workbench.newTask"))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.panel = None;
                                        this.add_task(false, window, cx);
                                    }))
                                    .named("add-task"),
                            )
                        })
                        .when(act && kind == Kind::Calendar, |none| {
                            let label = cx.text("workbench.schedule");
                            let to = "#/calendar?create=event";
                            none.child(link("add-event", label, to).named("add-event"))
                        }),
                )
                .children(open.map(|(label, rows)| {
                    column()
                        .w_full()
                        .gap(px(4.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                        .children(self.draw_current(kind, &rows, 3, cx))
                }));
        }
        let shaky = status == Status::Failed || (kind == Kind::Mail && status == Status::Partial);
        body.child(
            row()
                .items_start()
                .gap(px(8.))
                .child(symbol("info").size(px(16.)).flex_none().mt(px(5.)))
                .child(note(told, cx)),
        )
        .map(|body| match slice.and_then(|slice| slice.rows) {
            Some(rows) => {
                let left = rows.len() > limit;
                body.children(self.draw_current(kind, &rows, limit, cx))
                    .children(left.then(|| {
                        Button::new("panel-more")
                            .small()
                            .label(cx.text("workbench.loadMore"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(panel) = &mut this.panel {
                                    panel.limit += 20;
                                }
                                cx.notify();
                            }))
                            .named("panel-more")
                    }))
            }
            None => body.child(self.draw_feed(Which::Panel, cx)),
        })
        .children(shaky.then(|| retry(cx)))
    }

    fn draw_current(
        &self,
        kind: Kind,
        rows: &[Row],
        limit: usize,
        cx: &Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let rows = rows.iter().take(limit).enumerate().map(|(at, row)| {
            let detail = match (kind, row.at) {
                (Kind::Calendar, Some(start)) => {
                    said_of([week::when(start, row.end, cx), row.detail.clone()])
                }
                _ => row.detail.clone(),
            };
            let end = match row.at {
                _ if row.mentions > 0 => {
                    Some(cx.text_with("workbench.mention", &[("count", row.mentions.into())]))
                }
                Some(at) if kind == Kind::Chat => Some(cx.short(at).into()),
                _ => None,
            };
            let title = if row.title.is_empty() {
                cx.text("workbench.untitled")
            } else {
                row.title.clone().into()
            };
            line(("current", at), &row.link, cx)
                .min_h(px(52.))
                .child(mark(kind.icon(), tone(kind, cx), 30.))
                .child(
                    copy(title.clone(), Some(detail.into()), cx)
                        .when(row.overdue, |copy| copy.text_color(cx.paint().error)),
                )
                .children(end.map(|end| aside(end, false, cx)))
                .child(arrow(cx))
                .named(format!("current {title}"))
                .into_any_element()
        });
        rows.collect()
    }
}

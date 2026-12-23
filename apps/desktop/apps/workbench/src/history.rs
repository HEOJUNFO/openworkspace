//! The history of a period: how much was done on each day and in which app, and what it was. The overview shows it
//! whole, and the panel beside it shows the part of one app.

use crate::{
    activity::{Bucket, Kind, Record, by_month},
    file::look,
    metrics::Status,
    overview::Overview,
    period::Period,
    report,
    rows::{arrow, aside, card, copy, head, line, mark, note, tab, tag, tone},
};
use gpui::{AnyElement, Context, Div, Role, SharedString, Stateful, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    menu::{DropdownMenu, PopupMenuItem},
};
use jiff::civil::Date;
use ows_ui::{
    Named, Paints, When, Words, Workspace,
    parts::{column, quiet, row, symbol, waiting_rows},
    people::person,
    texts::grouped,
};
use std::collections::BTreeMap;

/// What of the history is shown.
#[derive(Clone, Debug, Default)]
pub struct Feed {
    pub kind: Option<Kind>,
    /// Only what belongs to a project, by its link.
    pub project: Option<String>,
    pub month: Option<Date>,
    pub day: Option<Date>,
    /// Only files of one sort.
    pub sort: Option<String>,
    /// Only what was done in one of these ways.
    pub actions: &'static [&'static str],
    /// How many more are shown than at first.
    pub more: usize,
    pub explained: bool,
}
/// The overview has two of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Board,
    Panel,
}

impl Overview {
    fn feed_of(&mut self, which: Which) -> Option<&mut Feed> {
        match which {
            Which::Board => Some(&mut self.feed),
            Which::Panel => self.panel.as_mut().map(|panel| &mut panel.feed),
        }
    }
    pub(crate) fn change_feed(&mut self, which: Which, change: impl FnOnce(&mut Feed)) {
        if let Some(feed) = self.feed_of(which) {
            change(feed);
            feed.more = 0;
        }
    }

    pub(crate) fn draw_history(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let kinds = self.kinds(cx);
        let tabs = std::iter::once(None).chain(kinds.into_iter().map(Some));
        let tabs: Vec<_> = tabs
            .map(|kind| {
                let id = kind.map_or("all", Kind::id);
                let dot = kind.map(|kind| {
                    div()
                        .size(px(7.))
                        .rounded_full()
                        .bg(tone(kind, cx))
                        .into_any_element()
                });
                tab(
                    id,
                    cx.text(&format!("workbench.feed.{id}")),
                    self.feed.kind == kind,
                    cx,
                )
                .children(dot)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.feed = Feed {
                        kind,
                        project: this.feed.project.take(),
                        ..Default::default()
                    };
                    cx.notify();
                }))
                .named(format!("feed {id}"))
            })
            .collect();
        card("history", cx)
            .child(self.mark_history())
            .child(head(cx.text("workbench.updates"), None, cx))
            .child(row().flex_wrap().gap(px(4.)).children(tabs))
            .child(self.draw_feed(Which::Board, cx))
    }

    /// The projects that something was done for, to choose one of them; or the one that is chosen.
    fn draw_related(&self, feed: &Feed, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let all = self.data.projects.ready()?;
        let shortcut = |id: SharedString| {
            row()
                .id(id)
                .role(Role::Button)
                .relative()
                .tab_index(0)
                .max_w(px(280.))
                .h(px(26.))
                .px(px(10.))
                .gap(px(6.))
                .rounded_full()
                .cursor_pointer()
                .bg(paint.surface_container)
                .hover(|one| one.bg(paint.surface_container_high))
                .focus_visible(|one| one.border_1().border_color(paint.focus_ring))
                .text_size(px(12.))
                .child(symbol("folder").size(px(14.)).flex_none())
        };
        if let Some(link) = &feed.project {
            let project = all.iter().find(|project| project.link == *link)?;
            return Some(
                row().child(
                    shortcut("project-off".into())
                        .child(div().min_w_0().truncate().child(project.title.clone()))
                        .child(quiet(cx.text("workbench.clearFilter"), cx).flex_none())
                        .child(symbol("close").size(px(14.)).flex_none())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.feed.project = None;
                            cx.notify();
                        }))
                        .named("project-off"),
                ),
            );
        }
        if feed.kind.is_some() {
            return None;
        }
        let some = self.worked.projects.iter();
        let some: Vec<_> = some.filter(|(_, of)| !of.is_empty()).take(3).collect();
        (!some.is_empty()).then(|| {
            row()
                .flex_wrap()
                .gap(px(6.))
                .child(quiet(cx.text("workbench.related"), cx).text_size(px(12.)))
                .children(some.into_iter().map(|(at, of)| {
                    let project = &all[*at];
                    let link = project.link.clone();
                    let name = format!("related {}", project.title);
                    shortcut(name.clone().into())
                        .child(div().min_w_0().truncate().child(project.title.clone()))
                        .child(quiet(grouped(of.len() as i64), cx).flex_none())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.feed.project = Some(link.clone());
                            cx.notify();
                        }))
                        .named(name)
                }))
        })
    }

    pub(crate) fn draw_feed(&self, which: Which, cx: &mut Context<Self>) -> Div {
        let feed = match which {
            Which::Board => &self.feed,
            Which::Panel => &self.panel.as_ref().expect("a panel is open").feed,
        };
        let all = self.data.projects.ready().map_or(&[][..], |all| all);
        let of_project = feed.project.as_ref().and_then(|link| {
            let mut projects = self.worked.projects.iter();
            projects.find(|(at, _)| all.get(*at).is_some_and(|one| one.link == *link))
        });
        let records = &self.worked.records;
        let fits = |at: usize| {
            let record = &records[at];
            feed.kind.is_none_or(|kind| record.is(kind))
                && (feed.actions.is_empty() || feed.actions.contains(&record.action))
                && of_project.is_none_or(|(_, of)| of.contains(&at))
        };
        let mut sorts: BTreeMap<&str, usize> = BTreeMap::new();
        if feed.kind == Some(Kind::Drive) {
            for (at, record) in records.iter().enumerate() {
                if let Some(sort) = record.file.as_deref().filter(|_| fits(at)) {
                    *sorts.entry(sort).or_default() += 1;
                }
            }
        }
        let sort = feed.sort.as_deref();
        let sort = sort.filter(|sort| sorts.contains_key(sort));
        let shown = |at: &usize| {
            fits(*at) && sort.is_none_or(|sort| records[*at].file.as_deref() == Some(sort))
        };
        let days: Vec<_> = self
            .worked
            .days
            .iter()
            .filter(|day| {
                feed.month
                    .is_none_or(|month| day.date.first_of_month() == month)
            })
            .map(|day| Bucket {
                records: day.records.iter().copied().filter(shown).collect(),
                ..day.clone()
            })
            .collect();
        let monthly = feed.month.is_none() && days.len() > 31;
        let piles = if monthly {
            by_month(&days)
        } else {
            days.clone()
        };
        let active = piles
            .iter()
            .find(|pile| !monthly && Some(pile.date) == feed.day);
        let found: Vec<usize> = match active {
            Some(day) => day.records.clone(),
            None => {
                let days = days.iter().rev();
                days.flat_map(|day| day.records.iter().copied()).collect()
            }
        };
        let kinds = match feed.kind {
            Some(kind) => vec![kind],
            None => self.kinds(cx),
        };
        let states: Vec<_> = kinds.iter().map(|kind| self.status(*kind)).collect();
        let partial = states
            .iter()
            .any(|state| matches!(state, Status::Failed | Status::Partial));
        let loading = states.contains(&Status::Loading);
        let page = if which == Which::Panel { 20 } else { 5 };
        let limit = page + feed.more;
        let on_board = which == Which::Board;
        let limited = feed.kind.is_none_or(|kind| kind == Kind::Mail)
            && self.data.mail.ready().is_some_and(|mail| mail.incomplete);
        let nothing = !loading && !partial && records.is_empty();
        let rows: Vec<_> = found
            .iter()
            .take(limit)
            .map(|at| self.draw_record(*at, which, cx))
            .collect();
        let more = (found.len() > limit).then(|| {
            Button::new("feed-more")
                .ghost()
                .small()
                .label(cx.text("workbench.loadMore"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(feed) = this.feed_of(which) {
                        feed.more += 10;
                    }
                    cx.notify();
                }))
                .named("feed-more")
        });
        column()
            .w_full()
            .gap(px(8.))
            .when(on_board, |feed_| {
                feed_.children(self.draw_related(feed, cx))
            })
            .children((!sorts.is_empty()).then(|| self.draw_sorts(which, &sorts, sort, cx)))
            .children(
                (piles.len() > 1 && piles.iter().any(|pile| !pile.records.is_empty()))
                    .then(|| self.draw_piles(which, &piles, monthly, active, cx)),
            )
            .children((!nothing).then(|| {
                self.draw_count(
                    which,
                    feed,
                    &days,
                    active.map(|day| day.date),
                    found.len(),
                    cx,
                )
            }))
            .children((on_board && feed.explained).then(|| note(cx.text("workbench.method"), cx)))
            .children(partial.then(|| note(cx.text("workbench.partialNote"), cx).named("partial")))
            .children(limited.then(|| note(cx.text("workbench.limitedMail"), cx)))
            .children((found.is_empty() && loading).then(|| waiting_rows(3)))
            .children(
                (found.is_empty() && !loading && !partial)
                    .then(|| self.draw_quiet(which, nothing, active.is_some(), cx)),
            )
            .children(rows)
            .child(
                row()
                    .gap(px(8.))
                    .children(more)
                    .when(on_board, |foot| foot.children(self.draw_reports(cx))),
            )
    }

    fn draw_sorts(
        &self,
        which: Which,
        sorts: &BTreeMap<&str, usize>,
        chosen: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let sorts = sorts.iter().map(|(sort, count)| {
            let (icon, color) = look(sort);
            let on = chosen == Some(*sort);
            let name = cx.text(&format!("workbench.sort.{}", known_sort(sort)));
            let sort = (*sort).to_owned();
            let named = format!("sort {sort}");
            tab(SharedString::from(named.clone()), name, on, cx)
                .border_1()
                .border_color(paint.outline_variant)
                .child(symbol(icon).size(px(15.)).text_color(color))
                .child(quiet(grouped(*count as i64), cx).text_size(px(12.)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let sort = sort.clone();
                    this.change_feed(which, |feed| {
                        feed.sort = if feed.sort.as_ref() == Some(&sort) {
                            None
                        } else {
                            Some(sort)
                        };
                        feed.day = None;
                    });
                    cx.notify();
                }))
                .named(named)
        });
        row()
            .flex_wrap()
            .gap(px(6.))
            .children(sorts.collect::<Vec<_>>())
    }

    /// Which days these are and how many records, and how they are counted.
    fn draw_count(
        &self,
        which: Which,
        feed: &Feed,
        days: &[Bucket],
        active: Option<Date>,
        count: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let narrowed = active.is_some() || feed.month.is_some();
        let range = match (active, days.first(), days.last()) {
            (Some(day), ..) => cx.clock().date_of(day),
            (None, Some(first), Some(last)) => cx.clock().dates(first.date, last.date),
            _ => String::new(),
        };
        let said = if which == Which::Panel && !narrowed {
            cx.text_with("workbench.records", &[("count", count.into())])
        } else {
            cx.text_with(
                "workbench.rangeCount",
                &[("range", range.into()), ("count", count.into())],
            )
        };
        row()
            .flex_wrap()
            .gap(px(8.))
            .children((count > 0).then(|| quiet(said, cx).text_size(px(12.))))
            .children(narrowed.then(|| {
                Button::new("whole")
                    .ghost()
                    .xsmall()
                    .label(cx.text("workbench.wholePeriod"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_feed(which, |feed| {
                            feed.day = None;
                            feed.month = None;
                        });
                        cx.notify();
                    }))
                    .named("whole")
            }))
            .child(div().flex_1())
            .children((which == Which::Board).then(|| {
                Button::new("counted")
                    .ghost()
                    .xsmall()
                    .icon(symbol("info"))
                    .label(cx.text("workbench.howCounted"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.feed.explained = !this.feed.explained;
                        cx.notify();
                    }))
                    .named("counted")
            }))
    }

    fn draw_quiet(&self, which: Which, nothing: bool, of_day: bool, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let kind = match which {
            Which::Board => self.feed.kind,
            Which::Panel => self.panel.as_ref().map(|panel| panel.kind),
        };
        let whole = kind.is_none();
        let last_week = whole && nothing && self.period == Period::Week && !self.is_reading();
        let (title, hint) = if whole && nothing {
            let hint = if self.has("todos", cx) && self.has("drive", cx) {
                "workbench.firstHint"
            } else {
                "workbench.emptyHint"
            };
            let title = if last_week {
                "workbench.firstWeek"
            } else {
                "workbench.quiet"
            };
            (title, Some(cx.text(hint)))
        } else {
            ("workbench.quiet", None)
        };
        row()
            .w_full()
            .gap(px(12.))
            .p(px(16.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .child(copy(cx.text(title), hint, cx))
            .children(last_week.then(|| {
                Button::new("review-last")
                    .outline()
                    .small()
                    .label(cx.text("workbench.reviewLast"))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.choose_period(Period::LastWeek, cx)),
                    )
                    .named("review-last")
            }))
            .children((which == Which::Board && !whole && !of_day).then(|| {
                Button::new("show-all")
                    .outline()
                    .small()
                    .label(cx.text("workbench.showAll"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.feed = Feed::default();
                        cx.notify();
                    }))
                    .named("show-all")
            }))
            .named("quiet")
    }

    /// What a record says of itself under its title.
    fn told(&self, record: &Record, in_panel: bool, cx: &Context<Self>) -> String {
        let timed = matches!(record.kind, Some(Kind::Tasks | Kind::Calendar | Kind::Chat));
        if in_panel && record.is(Kind::Calendar) {
            return said_of([
                crate::week::when(record.at, record.end, cx),
                record.detail.clone(),
            ]);
        }
        if in_panel && timed {
            return cx.clock().long(record.at);
        }
        let who = record.who.as_ref().map(|who| who.name.clone());
        said_of([
            cx.text(&format!("workbench.action.{}", record.action))
                .to_string(),
            who.unwrap_or_default(),
        ])
    }

    fn draw_record(&self, at: usize, which: Which, cx: &mut Context<Self>) -> AnyElement {
        let record = &self.worked.records[at];
        let kind = record.kind.expect("a record is of an app");
        let paint = cx.paint();
        let in_panel = which == Which::Panel;
        let face: AnyElement = match (&record.file, &record.who) {
            (Some(sort), _) => {
                let (icon, color) = look(sort);
                mark(icon, color, 30.).into_any_element()
            }
            (None, Some(who)) => {
                person(&who.id, who.name.clone(), None, 30., cx).into_any_element()
            }
            _ => mark(kind.icon(), tone(kind, cx), 30.).into_any_element(),
        };
        let all = self.data.projects.ready().map_or(&[][..], |all| all);
        let project = self.feed.project.is_none().then(|| {
            let mut projects = self.worked.projects.iter();
            let found = projects.find(|(_, of)| of.contains(&at))?;
            all.get(found.0).map(|project| project.title.clone())
        });
        let project = project.flatten();
        let mut under = self.told(record, in_panel, cx);
        if in_panel && let Some(project) = &project {
            under = said_of([under, project.clone()]);
        }
        let timed = in_panel && matches!(kind, Kind::Tasks | Kind::Calendar | Kind::Chat);
        let title = if record.title.is_empty() {
            cx.text("workbench.untitled")
        } else {
            record.title.clone().into()
        };
        let reopened = in_panel && kind == Kind::Tasks && {
            let items = self.data.tasks.ready().map_or(&[][..], |items| items);
            items.iter().any(|item| {
                record.resource.strip_prefix("todos.item/") == Some(&item.id)
                    && item.state != "done"
            })
        };
        let name = format!("record {title}");
        line(
            SharedString::from(format!("{which:?} {at}")),
            &record.link,
            cx,
        )
        .min_h(px(52.))
        .child(face)
        .children(record.unread.then(|| {
            div()
                .flex_none()
                .size(px(7.))
                .rounded_full()
                .bg(paint.primary)
        }))
        .child(copy(title, Some(under.into()), cx))
        .children(project.filter(|_| !in_panel).map(|project| {
            row()
                .flex_none()
                .max_w(px(200.))
                .gap(px(5.))
                .px(px(7.))
                .h(px(22.))
                .rounded(px(5.))
                .bg(paint.surface_container)
                .text_size(px(12.))
                .text_color(paint.on_surface_variant)
                .child(symbol("folder").size(px(13.)).flex_none())
                .child(div().min_w_0().truncate().child(project))
        }))
        .children(reopened.then(|| tag(cx.text("workbench.reopened"), tone(Kind::Tasks, cx), cx)))
        .children((!timed).then(|| aside(cx.short(record.at), false, cx)))
        .children(in_panel.then(|| arrow(cx)))
        .named(name)
        .into_any_element()
    }

    /// The drafts of a report the secretary can begin with what stands here.
    fn draw_reports(&self, cx: &mut Context<Self>) -> Option<Div> {
        let approved = self.data.approved.ready();
        let has = |rows: Option<&crate::data::Rows>| rows.is_some_and(|rows| !rows.rows.is_empty());
        let any = !self.worked.records.is_empty()
            || has(approved)
            || has(self.data.approvals.ready())
            || self
                .data
                .tasks
                .ready()
                .is_some_and(|items| !items.is_empty());
        if !any || !Workspace::of(cx).has("copilot") {
            return None;
        }
        let main = match self.period {
            Period::Week | Period::LastWeek => "weekly",
            Period::Month | Period::LastMonth => "monthly",
            _ => "summary",
        };
        let this = cx.entity();
        let count = approved.filter(|rows| !rows.rows.is_empty()).map(|rows| {
            let count = report::counted(rows.rows.len(), rows.more);
            cx.text_with("workbench.report.count", &[("count", count.into())])
        });
        Some(
            row()
                .flex_1()
                .justify_end()
                .gap(px(8.))
                .children(count.map(|count| quiet(count, cx).text_size(px(12.))))
                .child(
                    div().relative().named("reports").child(
                        Button::new("reports")
                            .outline()
                            .small()
                            .label(cx.text(&format!("workbench.report.{main}")))
                            .accessibility_label(cx.text("workbench.reportMore"))
                            .dropdown_caret(true)
                            .disabled(self.is_reading())
                            .dropdown_menu(move |menu, _, cx| {
                                [main, "pending", "next", "project"].into_iter().fold(
                                    menu,
                                    |menu, id| {
                                        let label = cx.text(&format!("workbench.report.{id}"));
                                        let (this, read) = (this.clone(), label.clone());
                                        menu.item(
                                            PopupMenuItem::element(move |_, _| {
                                                div()
                                                    .relative()
                                                    .child(label.clone())
                                                    .named(format!("report {id}"))
                                            })
                                            .accessibility_label(read)
                                            .on_click(move |_, window, cx| {
                                                let text = this.read(cx).report(id, cx);
                                                Self::tell_secretary(text, window, cx);
                                            }),
                                        )
                                    },
                                )
                            }),
                    ),
                ),
        )
    }
}

/// The parts that say something, one after the other.
pub fn said_of<const N: usize>(parts: [String; N]) -> String {
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(" \u{b7} ")
}

/// The sorts of files there are names for.
pub fn known_sort(sort: &str) -> &str {
    match sort {
        "doc" | "smartdoc" | "sheet" | "slide" | "base" | "board" | "pdf" | "form" | "site"
        | "flow" | "image" | "video" | "folder" => sort,
        _ => "upload",
    }
}

#[cfg(test)]
mod tests {
    use super::known_sort;
    use std::collections::BTreeMap;

    #[test]
    fn every_sort_of_files_has_a_name() {
        let texts: [BTreeMap<String, String>; 2] = [
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
        ]
        .map(|texts| serde_json::from_str(texts).expect("texts"));
        for sort in [
            "doc",
            "smartdoc",
            "sheet",
            "slide",
            "base",
            "board",
            "pdf",
            "form",
            "site",
            "flow",
            "image",
            "video",
            "folder",
            "upload",
            "something new",
        ] {
            let id = format!("workbench.sort.{}", known_sort(sort));
            assert!(texts.iter().all(|texts| texts.contains_key(&id)), "{id}");
        }
    }
}

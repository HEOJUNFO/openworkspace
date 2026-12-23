use super::{DENSE, Graph, Mode, Shown};
use crate::{
    bits::{plain_chip, small, wide_button},
    relations::CATEGORIES,
};
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::Input,
};
use ows_ui::{
    Loaded, Named, Words,
    parts::{card, column, failed, quiet, row, symbol, waiting_rows},
    people::person,
    pick::choice_button,
};
use std::collections::HashMap;

impl Graph {
    pub(super) fn draw_tools(&self, shown: &Shown, cx: &mut Context<Self>) -> Div {
        let views = [
            (false, "graph-map", "projects.graph.map"),
            (true, "graph-list", "projects.graph.list"),
        ];
        let views = views.map(|(list, id, label)| {
            Button::new(id)
                .outline()
                .small()
                .selected(self.list == list)
                .label(cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.list = list;
                    cx.notify();
                }))
                .named(id)
        });
        let find = div()
            .relative()
            .w(px(200.))
            .child(Input::new(&self.find).small().cleanable(true))
            .named("find-connection");
        let modes = [
            (Mode::Overview, "mode-overview", "projects.graph.overview"),
            (Mode::Focus, "mode-focus", "projects.graph.focus"),
            (Mode::Every, "mode-every", "projects.graph.every"),
        ];
        let modes = modes.map(|(mode, id, label)| {
            Button::new(id)
                .outline()
                .small()
                .selected(self.mode == mode)
                .label(cx.text(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mode = mode;
                    this.arrange(cx);
                }))
                .named(id)
        });
        let modes =
            (!self.list && !shown.kinds.is_empty()).then(|| row().gap(px(4.)).children(modes));
        let compare = match &self.other {
            None => Button::new("compare-projects")
                .outline()
                .small()
                .selected(self.offers.is_some())
                .icon(symbol("compare_arrows").size(px(16.)))
                .label(cx.text("projects.graph.discover"))
                .on_click(cx.listener(|this, _, _, cx| this.offer(cx)))
                .named("compare-projects"),
            Some(_) => Button::new("stop-comparing")
                .outline()
                .small()
                .icon(symbol("close").size(px(16.)))
                .label(cx.text("projects.graph.remove"))
                .on_click(cx.listener(|this, _, _, cx| this.compare(None, cx)))
                .named("stop-comparing"),
        };
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(row().gap(px(4.)).children(views))
            .children(modes)
            .child(div().flex_1())
            .child(find)
            .child(compare)
            .child(wide_button(
                &self.goal,
                "projects.graph.expand",
                "projects.graph.collapse",
                cx,
            ))
    }
    pub(super) fn draw_filters(&self, shown: &Shown, cx: &mut Context<Self>) -> Div {
        let choose = |id: &'static str,
                      value: &'static str,
                      all: Vec<(&'static str, SharedString)>,
                      put: fn(&mut Self, &'static str),
                      cx: &mut Context<Self>| {
            let this = cx.entity().downgrade();
            choice_button(id, &value, all, move |value: &'static str, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    put(this, value);
                    this.page = 0;
                    this.arrange(cx);
                });
            })
        };
        let words = |id: &str| cx.text(&format!("projects.graph.{id}"));
        let mut categories = vec![("", cx.text("projects.graph.all"))];
        categories.extend(CATEGORIES.map(|(id, _, _)| (id, words(id))));
        let mut kinds = vec![("", cx.text("projects.graph.types"))];
        kinds.extend(shown.kinds.iter().map(|id| (*id, words(id))));
        let times = [
            (0, "projects.graph.allTime"),
            (7, "projects.graph.week"),
            (30, "projects.graph.month"),
        ];
        let times = times.map(|(days, label)| (days, cx.text(label))).to_vec();
        let this = cx.entity().downgrade();
        let time = choice_button("graph-time", &self.days, times, move |days: i64, _, cx| {
            let _ = this.update(cx, |this, cx| {
                (this.days, this.page) = (days, 0);
                this.arrange(cx);
            });
        });
        let kind = if shown.kinds.contains(&self.kind) {
            self.kind
        } else {
            ""
        };
        let kinds = (!shown.kinds.is_empty()).then(|| {
            let put = |this: &mut Self, kind| (this.kind, this.mode) = (kind, Mode::Every);
            choose("graph-kind", kind, kinds, put, cx)
        });
        let common = self.other.is_some().then(|| {
            Button::new("graph-common")
                .outline()
                .small()
                .selected(self.common)
                .label(cx.text("projects.graph.common"))
                .on_click(cx.listener(|this, _, _, cx| {
                    (this.common, this.page) = (!this.common, 0);
                    this.arrange(cx);
                }))
                .named("graph-common")
        });
        let narrowed = !self.category.is_empty()
            || !kind.is_empty()
            || self.days > 0
            || self.common
            || !self.find.read(cx).value().is_empty();
        let clear = narrowed.then(|| {
            Button::new("graph-clear")
                .ghost()
                .small()
                .label(cx.text("projects.graph.clear"))
                .on_click(cx.listener(|this, _, window, cx| {
                    (this.category, this.kind, this.days) = ("", "", 0);
                    (this.common, this.page) = (false, 0);
                    this.find
                        .update(cx, |find, cx| find.set_value("", window, cx));
                    this.arrange(cx);
                }))
                .named("graph-clear")
        });
        let mut said = cx
            .text_with(
                "projects.graph.count",
                &[("count", shown.groups.len().into())],
            )
            .to_string();
        if !shown.ties.is_empty() {
            let ties = cx.text_with(
                "projects.graph.edgeCount",
                &[("count", shown.ties.len().into())],
            );
            said = format!("{said} \u{b7} {ties}");
        }
        let put = |this: &mut Self, category| this.category = category;
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(choose("graph-category", self.category, categories, put, cx))
            .child(time)
            .children(kinds)
            .children(common)
            .children(clear)
            .child(div().flex_1())
            .child(quiet(said, cx))
    }
    /// How many connections of each sort there are, where the map would only show a tangle.
    pub(super) fn draw_sums(&self, shown: &Shown, cx: &mut Context<Self>) -> Option<Div> {
        if self.list || self.mode != Mode::Overview || shown.ties.len() <= DENSE {
            return None;
        }
        let kinds = shown
            .groups
            .iter()
            .map(|group| (group.item().key.as_str(), group.item().category));
        let kinds = kinds.collect::<HashMap<_, _>>();
        let mut sums: Vec<((&str, &'static str, &str), usize)> = vec![];
        for tie in shown.ties.iter().filter(|tie| tie.kind != "mentions") {
            let (Some(from), Some(to)) = (kinds.get(tie.from.as_str()), kinds.get(tie.to.as_str()))
            else {
                continue;
            };
            let sum = (*from, tie.kind, *to);
            match sums.iter_mut().find(|(known, _)| *known == sum) {
                Some((_, count)) => *count += 1,
                None => sums.push((sum, 1)),
            }
        }
        sums.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        let sums = sums.into_iter().map(|((from, kind, to), count)| {
            let words = |id: &str| cx.text(&format!("projects.graph.{id}"));
            let label = format!(
                "{} {} {} \u{b7} {count}",
                words(from),
                words(kind),
                words(to)
            );
            let id = SharedString::from(format!("{from} {kind} {to}"));
            Button::new(id.clone())
                .outline()
                .xsmall()
                .label(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    (this.kind, this.mode) = (kind, Mode::Every);
                    this.arrange(cx);
                }))
                .named(format!("sum {id}"))
        });
        Some(
            row()
                .flex_wrap()
                .gap(px(6.))
                .children(sums.collect::<Vec<_>>()),
        )
    }
    pub(super) fn draw_offers(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let offers = match self.offers.as_ref()? {
            Loaded::Waiting => return Some(waiting_rows(3).into_any_element()),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.offers = None;
                    this.offer(cx);
                });
                return Some(failed(error, again, cx).into_any_element());
            }
            Loaded::Ready(offers) if offers.is_empty() => {
                return Some(quiet(cx.text("projects.graph.none"), cx).into_any_element());
            }
            Loaded::Ready(offers) => offers.clone(),
        };
        let full = (offers.len() == 200).then(|| quiet(cx.text("projects.graph.limit"), cx));
        let lines = offers.iter().map(|offer| {
            let id = offer.id.clone();
            let reasons = offer.reasons.iter().flatten();
            let reasons =
                reasons.map(|reason| cx.text(&format!("projects.graph.{reason}")).to_string());
            let reasons = reasons.collect::<Vec<_>>().join(" \u{b7} ");
            let owner = offer.owner.clone().map(|name| {
                person(
                    offer.owner_id.as_deref().unwrap_or_default(),
                    name,
                    None,
                    22.,
                    cx,
                )
            });
            row()
                .min_h(px(38.))
                .gap(px(10.))
                .child(symbol("folder_open").size(px(18.)))
                .child(div().min_w_0().truncate().child(offer.title.clone()))
                .children(
                    (offer.state == "archived")
                        .then(|| plain_chip(cx.text("projects.archived"), cx)),
                )
                .children(owner)
                .child(small(reasons, false, cx).flex_1())
                .child(
                    Button::new(SharedString::from(format!("compare {id}")))
                        .outline()
                        .small()
                        .label(cx.text("projects.graph.add"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.compare(Some(id.clone()), cx);
                        }))
                        .named(format!("compare with {}", offer.title)),
                )
        });
        Some(
            card(cx)
                .p(px(12.))
                .children(full)
                .child(
                    column()
                        .id("compared")
                        .max_h(px(260.))
                        .overflow_y_scroll()
                        .children(lines.collect::<Vec<_>>()),
                )
                .into_any_element(),
        )
    }
}

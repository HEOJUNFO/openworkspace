//! The advanced search, which writes the same query as the field and the chips, and the days of the Modified filter
//! a person sets themselves. The page's `AdvancedSearch.tsx`.

use crate::{
    Drive,
    bar::{SOURCES, TYPES},
    query::{LOCATIONS, MORE_DAYS, Query, days_named, days_of, words},
};
use gpui::{
    AppContext, Context, Div, Entity, Focusable, IntoElement, Render, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use jiff::civil::Date;
use ows_ui::{
    Named, When, Words,
    fields::{Days, Offer, panel, select, tick},
    parts::{column, field, row},
};

/// The first and the last day of a query, which keeps the day after the last.
fn days_in(query: &Query) -> (Option<Date>, Option<Date>) {
    let through = query.before.and_then(|day| day.yesterday().ok());
    (query.after, through)
}
fn before((from, through): (Option<Date>, Option<Date>)) -> (Option<Date>, Option<Date>) {
    (from, through.and_then(|day| day.tomorrow().ok()))
}

struct Advanced {
    drive: Entity<Drive>,
    words: Entity<InputState>,
    title: Entity<InputState>,
    query: Query,
    /// Which of the named days, `any` or `custom`.
    days: String,
    custom: Days,
    owners: Vec<(String, String)>,
    labels: Vec<(String, String)>,
}

impl Drive {
    pub fn search_more(&mut self, query: Query, window: &mut Window, cx: &mut Context<Self>) {
        let owners = self.files().map(|files| files.owners()).unwrap_or_default();
        let owners = owners
            .into_iter()
            .map(|owner| (owner.id.clone(), owner.name.clone()))
            .collect();
        let labels = self
            .labels
            .iter()
            .map(|label| (label.id.clone(), label.name.clone()))
            .collect();
        let drive = cx.entity();
        let view = cx.new(|cx| Advanced::new(drive, query, owners, labels, window, cx));
        panel(
            |cx| cx.text("drive.search.advanced"),
            520.,
            view,
            window,
            cx,
        );
    }

    /// Asks for the days of the Modified filter.
    pub fn choose_days(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (drive, query) = (cx.entity(), self.filters().clone());
        let (from, through) = days_in(&query);
        let view = cx.new(|cx| Range {
            days: Days::new(from, through, window, cx),
            drive,
        });
        panel(
            |cx| cx.text("drive.search.customRange"),
            420.,
            view,
            window,
            cx,
        );
    }
}

impl Advanced {
    fn new(
        drive: Entity<Drive>,
        query: Query,
        owners: Vec<(String, String)>,
        labels: Vec<(String, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut line = |hint: &str, words: &[String], window: &mut Window| {
            let hint = cx.text(hint);
            let value = Query {
                words: words.to_vec(),
                ..Default::default()
            };
            let state = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(value.to_string())
            });
            cx.subscribe_in(&state, window, |this: &mut Self, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.search(window, cx);
                }
            })
            .detach();
            state
        };
        let words = line("drive.search.hasTheWordsHint", &query.words, window);
        let title = line("drive.search.itemNameHint", &query.title, window);
        words.focus_handle(cx).focus(window, cx);
        let today = cx.clock().now().date();
        let (from, through) = days_in(&query);
        Self {
            drive,
            words,
            title,
            days: days_named(&query, &MORE_DAYS, today)
                .unwrap_or("any")
                .to_owned(),
            custom: Days::new(from, through, window, cx),
            query,
            owners,
            labels,
        }
    }

    fn search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.days == "custom" && !self.custom.are_in_order(cx) {
            return;
        }
        let mut query = self.query.clone();
        query.words = words(&self.words.read(cx).value());
        query.title = words(&self.title.read(cx).value());
        (query.after, query.before) = if self.days == "custom" {
            before(self.custom.read(cx))
        } else {
            days_of(&self.days, cx.clock().now().date())
        };
        window.close_dialog(cx);
        self.drive
            .update(cx, |drive, cx| drive.search(query, window, cx));
    }
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for field in [&self.words, &self.title] {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
        self.query = Query::default();
        self.days = "any".to_owned();
        self.custom = Days::new(None, None, window, cx);
        self.words.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    /// A menu that sets one filter; nothing chosen is any.
    fn menu(
        &self,
        name: &'static str,
        value: Option<&str>,
        any: &str,
        offered: Vec<Offer>,
        set: impl Fn(&mut Self, Option<String>) + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut offers = vec![Offer::new("", cx.text(any))];
        offers.extend(offered);
        let view = cx.entity();
        let value = value.unwrap_or_default();
        // A filter from an address that is not offered here stays, by its own name.
        if !offers.iter().any(|offer| offer.value == value) {
            offers.push(Offer::new(value, value.to_owned()));
        }
        row().child(select(name, value, offers, false, move |value, _, cx| {
            view.update(cx, |this, cx| {
                set(this, (!value.is_empty()).then_some(value));
                cx.notify();
            });
        }))
    }
}

impl Render for Advanced {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let input = |state, name| div().relative().child(Input::new(state)).named(name);
        let kinds = TYPES
            .map(|kind| Offer::new(kind, cx.text(&format!("drive.kind.{kind}"))))
            .to_vec();
        let kind = self.menu(
            "of-type",
            self.query.kind.as_deref(),
            "drive.search.any",
            kinds,
            |this, kind| this.query.kind = kind,
            cx,
        );
        let mut owners = vec![
            Offer::new("me", cx.text("drive.search.ownedByMe")),
            Offer::new("-me", cx.text("drive.search.notOwnedByMe")),
        ];
        owners.extend(
            self.owners
                .iter()
                .map(|(id, name)| Offer::new(&**id, name.clone())),
        );
        let not = if self.query.not_owner { "-" } else { "" };
        let owner = self
            .query
            .owner
            .as_ref()
            .map(|owner| format!("{not}{owner}"));
        let owner = self.menu(
            "of-owner",
            owner.as_deref(),
            "drive.search.anyone",
            owners,
            |this, owner| {
                this.query.not_owner = owner.as_ref().is_some_and(|owner| owner.starts_with('-'));
                this.query.owner = owner.map(|owner| owner.trim_start_matches('-').to_owned());
            },
            cx,
        );
        let places = LOCATIONS
            .map(|place| Offer::new(place, cx.text(location_text(place))))
            .to_vec();
        let location = self.menu(
            "in-place",
            self.query.location.as_deref(),
            "drive.search.anywhere",
            places,
            |this, place| this.query.location = place,
            cx,
        );
        let mut days: Vec<_> = MORE_DAYS
            .map(|name| Offer::new(name, cx.text(&format!("drive.search.date.{name}"))))
            .to_vec();
        days.push(Offer::new("custom", cx.text("drive.search.date.custom")));
        let changed = self.menu(
            "changed",
            (self.days != "any").then_some(self.days.as_str()),
            "drive.search.date.any",
            days,
            |this, days| this.days = days.unwrap_or_else(|| "any".to_owned()),
            cx,
        );
        let sources = SOURCES
            .map(|source| Offer::new(source, cx.text(&format!("drive.source.{source}"))))
            .to_vec();
        let source = self.menu(
            "from-source",
            self.query.source.as_deref(),
            "drive.search.any",
            sources,
            |this, source| this.query.source = source,
            cx,
        );
        let labels = self
            .labels
            .iter()
            .map(|(id, name)| Offer::new(&**id, name.clone()))
            .collect::<Vec<_>>();
        let has_labels = !labels.is_empty() || self.query.label.is_some();
        let label = has_labels.then(|| {
            self.menu(
                "with-label",
                self.query.label.as_deref(),
                "drive.search.any",
                labels,
                |this, label| this.query.label = label,
                cx,
            )
        });
        let pair = |left: Div, right: Div| {
            row()
                .items_start()
                .gap(px(16.))
                .child(left.flex_1())
                .child(right.flex_1())
        };
        let (thrown, starred) = (cx.entity(), cx.entity());
        column()
            .gap(px(14.))
            .child(field(
                cx.text("drive.search.hasTheWords"),
                input(&self.words, "with-words"),
                cx,
            ))
            .child(field(
                cx.text("drive.search.itemName"),
                input(&self.title, "with-name"),
                cx,
            ))
            .child(pair(
                field(cx.text("drive.type"), kind, cx),
                field(cx.text("drive.search.owner"), owner, cx),
            ))
            .child(pair(
                field(cx.text("drive.search.location"), location, cx),
                field(cx.text("drive.search.dateModified"), changed, cx),
            ))
            .children((self.days == "custom").then(|| self.custom.draw(cx)))
            .child(pair(
                field(cx.text("drive.search.source"), source, cx),
                label.map_or(div(), |label| {
                    field(cx.text("drive.labels.filter"), label, cx)
                }),
            ))
            .child(
                row()
                    .gap(px(20.))
                    .child(tick(
                        "in-trash",
                        cx.text("drive.search.inTrash"),
                        self.query.trashed,
                        false,
                        move |on, _, cx| {
                            thrown.update(cx, |this, cx| {
                                this.query.trashed = on;
                                cx.notify();
                            });
                        },
                    ))
                    .child(tick(
                        "with-star",
                        cx.text("drive.starred"),
                        self.query.starred,
                        false,
                        move |on, _, cx| {
                            starred.update(cx, |this, cx| {
                                this.query.starred = on;
                                cx.notify();
                            });
                        },
                    )),
            )
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("reset")
                            .outline()
                            .label(cx.text("drive.search.reset"))
                            .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx)))
                            .named("reset"),
                    )
                    .child(
                        Button::new("search")
                            .primary()
                            .label(cx.text("drive.search"))
                            .on_click(cx.listener(|this, _, window, cx| this.search(window, cx)))
                            .named("search"),
                    ),
            )
    }
}

/// What the place of a filter is called.
pub fn location_text(place: &str) -> &'static str {
    match place {
        "my-files" => "drive.page.files",
        "shared-with-me" => "drive.page.shared",
        _ => "drive.page.projects",
    }
}

struct Range {
    drive: Entity<Drive>,
    days: Days,
}
impl Render for Range {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chosen = self.days.read(cx) != (None, None) && self.days.are_in_order(cx);
        column().gap(px(16.)).child(self.days.draw(cx)).child(
            row()
                .justify_end()
                .gap(px(8.))
                .child(
                    Button::new("clear-days")
                        .outline()
                        .label(cx.text("drive.search.clearAll"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.days = Days::new(None, None, window, cx);
                            cx.notify();
                        }))
                        .named("clear-days"),
                )
                .child(
                    Button::new("apply-days")
                        .primary()
                        .label(cx.text("drive.search.apply"))
                        .disabled(!chosen)
                        .on_click(cx.listener(|this, _, window, cx| {
                            let days = before(this.days.read(cx));
                            window.close_dialog(cx);
                            this.drive.update(cx, |drive, cx| {
                                drive.refine(
                                    |query| (query.after, query.before) = days,
                                    window,
                                    cx,
                                );
                            });
                        }))
                        .named("apply-days"),
                ),
        )
    }
}

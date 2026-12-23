//! What stands over the files: where one is, the filters or what can be done with the chosen files, and the heads of
//! the columns.

use crate::{
    Drive, GRID,
    files::Dragged,
    go,
    listing::{By, Sort},
    menus,
    place::Place,
    query::{DAYS, Query, days_named, days_of},
};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
};
use ows_ui::{
    Named, Paints, When, Words, Workspace,
    parts::{banner, column, heading, icon_button, main_head, menu_item, quiet, row, symbol},
};

/// The types the filter offers: those that are made here, and those that are uploaded. Texts: `drive.kind.<type>`.
pub const TYPES: [&str; 14] = [
    "folder", "doc", "smartdoc", "sheet", "slide", "base", "board", "pdf", "form", "site", "image",
    "video", "audio", "archive",
];
/// The apps a file can have been sent in. Texts: `drive.source.<app>`.
pub const SOURCES: [&str; 6] = ["chat", "mail", "copilot", "meet", "calendar", "projects"];

impl Drive {
    /// The filters that hold: a search's own, or the chips over a place.
    pub fn filters(&self) -> &Query {
        match &self.place {
            Place::Search(query) => query,
            _ => &self.filter,
        }
    }
    /// Changes the filters. A search with other filters is another place, with an address of its own.
    pub fn refine(
        &mut self,
        change: impl FnOnce(&mut Query),
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let mut query = self.filters().clone();
        change(&mut query);
        if matches!(self.place, Place::Search(_)) {
            go(&Place::Search(query), window, cx);
        } else {
            self.filter = query;
            self.arrange(cx);
        }
    }

    pub fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let layout = if self.grid {
            ("view_list", "drive.listLayout")
        } else {
            ("grid_view", "drive.gridLayout")
        };
        let lists = self.place.lists_files() && self.asking.is_none();
        let head = main_head(cx)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(row().gap(px(2.)).children(self.draw_path(cx))),
            )
            .when(lists, |head| {
                head.child(
                    icon_button("layout", layout.0, cx.text(layout.1))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.grid = !this.grid;
                            Workspace::of(cx).store.choose(GRID, &this.grid);
                            this.lay_out();
                            cx.notify();
                        }))
                        .named("layout"),
                )
            });
        let tools = if !lists {
            None
        } else if self.choice.count() > 0 {
            Some(self.draw_chosen(cx))
        } else {
            Some(self.draw_filters(cx))
        };
        column()
            .flex_none()
            .child(head)
            .children(self.draw_notes(cx))
            .children(tools.map(|tools| {
                tools
                    .flex_none()
                    .h(px(44.))
                    .px(px(16.))
                    .gap(px(6.))
                    .relative()
            }))
            .when(lists && !self.grid && !self.listing.is_empty(), |head| {
                head.child(self.draw_columns(cx))
            })
    }

    /// The way from the top to the folder that is open. Each step leads there, and takes files dragged onto it.
    fn draw_path(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Place::Folder(id) = &self.place else {
            let title = match &self.place {
                Place::Search(_) => cx.text("drive.searchResults"),
                Place::Drives => cx.text("drive.page.projects"),
                place => cx.text(&format!("drive.page.{}", place.name())),
            };
            return vec![heading(title).into_any_element()];
        };
        let (Some(files), Some(folder)) = (self.files(), self.get(id)) else {
            return vec![];
        };
        let mut over: Vec<_> = files.path(folder).collect();
        over.reverse();
        let top = over.first().copied().unwrap_or(folder);
        let root = if top.is_drive() {
            Place::Drives
        } else if top.is_shared() || !top.owner.me {
            Place::Shared
        } else {
            Place::Mine
        };
        let root_text = match root {
            Place::Drives => "drive.page.projects",
            Place::Shared => "drive.page.shared",
            _ => "drive.page.files",
        };
        let mut out = vec![self.draw_step(root, cx.text(root_text), cx)];
        for folder in over {
            out.push(self.draw_step(
                Place::Folder(folder.id.clone()),
                folder.name.clone().into(),
                cx,
            ));
        }
        out.push(heading(folder.name.clone()).into_any_element());
        out
    }

    fn draw_step(&self, place: Place, text: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let folder = match &place {
            Place::Folder(id) => Some(Some(id.clone())),
            Place::Mine => Some(None),
            _ => None,
        };
        let ground = paint.primary_container;
        let name = match &place {
            Place::Folder(_) => format!("step {text}"),
            place => format!("step {}", place.name()),
        };
        row()
            .flex_none()
            .max_w(px(220.))
            .child(
                div()
                    .id(SharedString::from(name.clone()))
                    .role(gpui::Role::Link)
                    .relative()
                    .px(px(6.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .truncate()
                    .text_size(px(15.))
                    .text_color(paint.on_surface_variant)
                    .hover(|step| step.bg(paint.surface_container))
                    .child(text)
                    .on_click(cx.listener(move |_, _, window, cx| go(&place, window, cx)))
                    .when_some(folder, |step, folder| {
                        step.drag_over::<Dragged>(move |step, _, _, _| step.bg(ground))
                            .on_drop(cx.listener(move |this, dragged: &Dragged, window, cx| {
                                this.move_to(dragged.files.clone(), folder.clone(), window, cx);
                            }))
                    })
                    .named(name),
            )
            .child(
                symbol("chevron_right")
                    .size(px(16.))
                    .text_color(paint.on_surface_variant),
            )
            .into_any_element()
    }

    /// What there is to say about all of the place.
    fn draw_notes(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut notes = vec![];
        if let Some(storage) = self.storage.ready()
            && ["warning", "critical", "exceeded"].contains(&storage.status.as_str())
        {
            let title = cx.text(&format!("drive.storage.{}", storage.status));
            let lead = storage
                .remediation
                .clone()
                .unwrap_or_else(|| cx.text("drive.storage.alertRemediation").to_string());
            notes.push(banner("cloud", format!("{title}. {lead}"), cx).into_any_element());
        }
        if self.place == Place::Trash && !self.listing.is_empty() {
            let deletable = self
                .listing
                .files()
                .any(|file| file.capabilities.can_delete);
            notes.push(
                row()
                    .flex_none()
                    .justify_between()
                    .px(px(16.))
                    .py(px(6.))
                    .bg(cx.paint().surface_container)
                    .child(quiet(cx.text("drive.itemsStayInTheTrashUntil"), cx))
                    .children(deletable.then(|| {
                        Button::new("empty-trash")
                            .ghost()
                            .small()
                            .label(cx.text("drive.emptyTrash"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                let files = this.listing.files().cloned().collect();
                                this.ask_to_delete(files, window, cx);
                            }))
                            .named("empty-trash")
                    }))
                    .into_any_element(),
            );
        }
        notes
    }

    /// A chip that opens a menu: filled where its filter holds.
    fn chip(&self, id: &'static str, text: SharedString, on: bool) -> Button {
        let chip = Button::new(id).small().label(text).dropdown_caret(true);
        if on { chip.primary() } else { chip.outline() }
    }

    fn draw_filters(&self, cx: &mut Context<Self>) -> Div {
        let query = self.filters();
        let today = cx.clock().now().date();
        let view = cx.entity();
        let mut chips: Vec<AnyElement> = vec![];
        let kind_text = query
            .kind
            .as_deref()
            .filter(|kind| TYPES.contains(kind))
            .map_or(cx.text("drive.type"), |kind| {
                cx.text(&format!("drive.kind.{kind}"))
            });
        chips.push(
            self.menu_chip(
                "filter-type",
                kind_text,
                query.kind.is_some(),
                TYPES
                    .iter()
                    .map(|kind| {
                        (
                            *kind,
                            cx.text(&format!("drive.kind.{kind}")),
                            crate::file::look(kind).0,
                            query.kind.as_deref() == Some(kind),
                        )
                    })
                    .collect(),
                |query, kind| query.kind = kind.map(str::to_owned),
                &view,
            ),
        );
        let days = days_named(query, &DAYS, today);
        let days_text = |name: &str| {
            let year = i64::from(today.year());
            match name {
                "year" => cx.text_with("drive.days.year", &[("year", year.to_string().into())]),
                "lastYear" => cx.text_with(
                    "drive.days.lastYear",
                    &[("year", (year - 1).to_string().into())],
                ),
                name => cx.text(&format!("drive.days.{name}")),
            }
        };
        chips.push(
            self.menu_chip(
                "filter-days",
                days.map_or(cx.text("drive.modified"), days_text),
                days.is_some(),
                DAYS.iter()
                    .map(|name| (*name, days_text(name), "schedule", days == Some(name)))
                    .collect(),
                move |query, name| {
                    (query.after, query.before) =
                        name.map_or((None, None), |name| days_of(name, today));
                },
                &view,
            ),
        );
        let source_text = query
            .source
            .as_deref()
            .filter(|source| SOURCES.contains(source))
            .map_or(cx.text("drive.search.source"), |source| {
                cx.text(&format!("drive.source.{source}"))
            });
        if matches!(self.place, Place::Search(_)) {
            chips.push(
                self.menu_chip(
                    "filter-source",
                    source_text,
                    query.source.is_some(),
                    SOURCES
                        .iter()
                        .map(|source| {
                            (
                                *source,
                                cx.text(&format!("drive.source.{source}")),
                                "send",
                                query.source.as_deref() == Some(source),
                            )
                        })
                        .collect(),
                    |query, source| query.source = source.map(str::to_owned),
                    &view,
                ),
            );
        }
        let sort = self.sort();
        row()
            .children(chips)
            .children(query.has_filters().then(|| {
                Button::new("clear-filters")
                    .ghost()
                    .small()
                    .label(cx.text("drive.clearFilters"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.refine(
                            |query| {
                                *query = Query {
                                    words: std::mem::take(&mut query.words),
                                    title: std::mem::take(&mut query.title),
                                    ..Default::default()
                                };
                            },
                            window,
                            cx,
                        );
                    }))
                    .named("clear-filters")
            }))
            .child(div().flex_1())
            .child(self.draw_order(sort, cx))
    }

    /// A chip whose menu sets a filter, or clears it again.
    fn menu_chip(
        &self,
        id: &'static str,
        text: SharedString,
        on: bool,
        offered: Vec<(&'static str, SharedString, &'static str, bool)>,
        set: impl Fn(&mut Query, Option<&'static str>) + Clone + 'static,
        view: &gpui::Entity<Self>,
    ) -> AnyElement {
        let view = view.clone();
        div()
            .relative()
            .child(self.chip(id, text, on).dropdown_menu(move |menu, _, _| {
                offered.iter().fold(
                    menu.max_h(px(420.)).scrollable(true),
                    |menu, (value, text, icon, holds)| {
                        let (view, set) = (view.clone(), set.clone());
                        let name = format!("choose {value}");
                        let value = (!holds).then_some(*value);
                        let icon = if *holds { "check" } else { icon };
                        menu.item(menu_item(name, icon, text.clone()).on_click(
                            move |_, window, cx| {
                                view.update(cx, |this, cx| {
                                    this.refine(|query| set(query, value), window, cx);
                                });
                            },
                        ))
                    },
                )
            }))
            .named(id)
            .into_any_element()
    }

    fn draw_order(&self, sort: Sort, cx: &mut Context<Self>) -> Div {
        let view = cx.entity();
        let offered: Vec<(By, SharedString)> = Sort::offered(&self.place)
            .iter()
            .map(|by| (*by, cx.text(&format!("drive.column.{}", by.name()))))
            .collect();
        row()
            .child(
                div()
                    .relative()
                    .child(
                        Button::new("sort")
                            .ghost()
                            .small()
                            .label(cx.text(&format!("drive.column.{}", sort.by.name())))
                            .dropdown_caret(true)
                            .dropdown_menu(move |menu, _, _| {
                                offered.iter().fold(menu, |menu, (by, text)| {
                                    let (view, by) = (view.clone(), *by);
                                    let icon = if by == sort.by { "check" } else { "sort" };
                                    menu.item(menu_item(by.name(), icon, text.clone()).on_click(
                                        move |_, _, cx| {
                                            view.update(cx, |this, cx| {
                                                this.sort_by(Sort::new(by), cx);
                                            });
                                        },
                                    ))
                                })
                            }),
                    )
                    .named("sort"),
            )
            .child(
                icon_button(
                    "reverse",
                    if sort.falls {
                        "arrow_downward"
                    } else {
                        "arrow_upward"
                    },
                    cx.text("drive.reverseSortDirection"),
                )
                .small()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let falls = !sort.falls;
                    this.sort_by(Sort { falls, ..sort }, cx);
                }))
                .named("reverse"),
            )
    }

    fn sort_by(&mut self, sort: Sort, cx: &mut Context<Self>) {
        self.sorts.insert(self.place.name(), sort);
        self.arrange(cx);
    }

    /// What can be done with the chosen files.
    fn draw_chosen(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.chosen();
        let view = cx.entity();
        let count = [("count", chosen.len().into())];
        let mut tools = row()
            .rounded(px(8.))
            .bg(cx.paint().surface_container)
            .child(
                icon_button("clear-chosen", "close", cx.text("drive.clearSelection"))
                    .small()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.choice.clear();
                        cx.notify();
                    }))
                    .named("clear-chosen"),
            )
            .child(
                div()
                    .pr(px(8.))
                    .text_size(px(13.))
                    .child(cx.text_with("drive.selected", &count)),
            );
        for action in menus::toolbar(self, &chosen, cx) {
            let act = action.act.clone();
            let view = view.clone();
            tools = tools.child(
                icon_button(action.name, action.icon, action.text.clone())
                    .small()
                    .disabled(!action.allowed)
                    .on_click(move |_, window, cx| {
                        view.update(cx, |this, cx| act(this, window, cx));
                    })
                    .named(format!("do {}", action.name)),
            );
        }
        let menu_view = view.clone();
        tools.child(
            div()
                .relative()
                .child(
                    icon_button("chosen-more", "more_vert", cx.text("drive.moreActions"))
                        .small()
                        .dropdown_menu(move |menu, window, cx| {
                            menus::on_chosen(menu, &menu_view, window, cx)
                        }),
                )
                .named("chosen-more"),
        )
    }

    fn draw_columns(&self, cx: &mut Context<Self>) -> Div {
        let sort = self.sort();
        let paint = cx.paint();
        let offered = Sort::offered(&self.place);
        let head = |column: &'static str, cx: &mut Context<Self>| {
            let by = offered.iter().find(|by| by.name() == column).copied();
            let holds = by == Some(sort.by);
            row()
                .id(SharedString::from(format!("column {column}")))
                .relative()
                .gap(px(4.))
                .text_size(px(12.))
                .text_color(if holds {
                    paint.on_surface
                } else {
                    paint.on_surface_variant
                })
                .child(cx.text(&format!("drive.column.{column}")))
                .children(holds.then(|| {
                    symbol(if sort.falls {
                        "arrow_downward"
                    } else {
                        "arrow_upward"
                    })
                    .size(px(14.))
                }))
                .when_some(by, |head, by| {
                    head.cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let falls = if holds { !sort.falls } else { by.falls() };
                            this.sort_by(Sort { by, falls }, cx);
                        }))
                })
                .named(format!("column {column}"))
        };
        let mut heads = row()
            .flex_none()
            .h(px(32.))
            .gap(px(12.))
            .pl(px(56.))
            .pr(px(58.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(div().flex_1().child(head("name", cx)));
        for (column, width) in self.columns() {
            heads = heads.child(div().w(px(*width)).flex_none().child(head(column, cx)));
        }
        heads
    }
}

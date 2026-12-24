//! A list of records: columns, a search, filters, an order, several chosen at once, what can be done with them, and
//! the rest of a long list as it is asked for. Rows are drawn while they are in sight, so that thousands stay smooth.

use crate::{
    files,
    look::Paints,
    parts::{
        Named, Parts, column, empty, failed, icon_button, menu_item, quiet, row, symbol,
        waiting_rows,
    },
    pick::choice_button,
    workspace::{Calls, Loaded, Words},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FocusHandle, Focusable, FontWeight,
    IntoElement, KeyDownEvent, Pixels, Render, Role, ScrollStrategy, SharedString, Subscription,
    UniformListScrollHandle, Window, canvas, div, prelude::*, px, uniform_list,
};
use gpui_component::{
    Sizable,
    button::Button,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    menu::DropdownMenu,
};
use ows_client::{Api, api::Answer};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    rc::Rc,
    sync::Arc,
    time::Duration,
};

const HEIGHT: f32 = 44.;
/// What the column without a width keeps at least.
const LEAST: f32 = 220.;

/// What is asked of a list: the words of its search, its filters by name, and where the last part ended.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub words: String,
    pub filters: BTreeMap<&'static str, String>,
    pub after: Option<String>,
}
impl Query {
    pub fn words(&self) -> Option<String> {
        Some(self.words.clone()).filter(|words| !words.is_empty())
    }
    /// What a filter is set to. None where it lets everything through.
    pub fn get(&self, filter: &str) -> Option<String> {
        self.filters
            .get(filter)
            .cloned()
            .filter(|set| !set.is_empty())
    }
}

/// A part of a list, and where the next one begins.
pub struct Batch<R> {
    pub rows: Vec<R>,
    pub next: Option<String>,
}
impl<R> From<Vec<R>> for Batch<R> {
    fn from(rows: Vec<R>) -> Self {
        Self { rows, next: None }
    }
}

type Text<R> = Rc<dyn Fn(&R, &App) -> SharedString>;
type Drawn<R> = Rc<dyn Fn(&R, &App) -> AnyElement>;
type Rank<R> = Rc<dyn Fn(&R) -> f64>;

/// A column: its title, and what it says of a record. One without a width takes the room that is left.
struct Column<R> {
    title: &'static str,
    text: Text<R>,
    drawn: Option<Drawn<R>>,
    rank: Option<Rank<R>>,
    width: Option<f32>,
}
/// Something that can be done with a record, or with several.
struct Act<R> {
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    may: May<R>,
    many: bool,
    run: Run<R>,
}
type May<R> = Rc<dyn Fn(&R, &App) -> bool>;
type Run<R> = Rc<dyn Fn(Vec<R>, &mut Window, &mut App)>;
type Open<R> = Rc<dyn Fn(&R, &mut Window, &mut App)>;

struct Filter {
    name: &'static str,
    choices: Vec<(String, SharedString)>,
}

type Read<R> = Arc<dyn Fn(&Api, &Query) -> Answer<Batch<R>> + Send + Sync>;
type Fits<R> = Rc<dyn Fn(&R, &Query, &App) -> bool>;
type Tools = Rc<dyn Fn(&mut Window, &mut App) -> Parts>;

pub struct Records<R: 'static> {
    id: fn(&R) -> String,
    columns: Vec<Column<R>>,
    read: Read<R>,
    fits: Option<Fits<R>>,
    acts: Vec<Act<R>>,
    filters: Vec<Filter>,
    tools: Option<Tools>,
    open: Option<Open<R>>,
    saves: Option<&'static str>,
    empty: (&'static str, &'static str, Option<&'static str>),
    search: Option<Entity<InputState>>,
    also: Option<Text<R>>,
    /// Whether the workspace does the searching: what it found is not searched a second time.
    asks: bool,
    rows: Loaded<Rc<Vec<R>>>,
    next: Option<String>,
    more: bool,
    query: Query,
    /// The rows that fit, in their order, by their place in `rows`.
    shown: Vec<usize>,
    order: Option<(usize, bool)>,
    chosen: BTreeSet<String>,
    /// The record that is open beside the list.
    opened: Option<String>,
    at: Option<usize>,
    turn: usize,
    focus: FocusHandle,
    /// How wide the list was drawn last: where it is narrow, the last columns stay away.
    room: Pixels,
    scroll: UniformListScrollHandle,
    _heard: Vec<Subscription>,
}
impl<R: 'static> Focusable for Records<R> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl<R: Send + Clone + 'static> Records<R> {
    /// A list that `read` reads, off the main thread. It is read as soon as it is made.
    pub fn new(
        id: fn(&R) -> String,
        read: impl Fn(&Api, &Query) -> Answer<Batch<R>> + Send + Sync + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.defer_in(window, |this, _, cx| this.again(cx));
        Self {
            id,
            columns: vec![],
            also: None,
            read: Arc::new(read),
            fits: None,
            acts: vec![],
            filters: vec![],
            tools: None,
            open: None,
            saves: None,
            empty: ("list_alt", "ui.nothing", None),
            search: None,
            asks: false,
            rows: Loaded::Waiting,
            next: None,
            more: false,
            query: Query::default(),
            shown: vec![],
            order: None,
            chosen: BTreeSet::new(),
            opened: None,
            at: None,
            turn: 0,
            focus: cx.focus_handle(),
            room: px(0.),
            scroll: UniformListScrollHandle::new(),
            _heard: vec![],
        }
    }
    /// Adds a column: its title's text id, and what it says of a record. `wide`, `drawn` and `by` speak of the last one.
    pub fn column(
        mut self,
        title: &'static str,
        text: impl Fn(&R, &App) -> SharedString + 'static,
    ) -> Self {
        self.columns.push(Column {
            title,
            text: Rc::new(text),
            drawn: None,
            rank: None,
            width: None,
        });
        self
    }
    pub fn wide(mut self, width: f32) -> Self {
        self.last_column().width = Some(width);
        self
    }
    /// Draws the cell as more than its words.
    pub fn drawn(mut self, drawn: impl Fn(&R, &App) -> AnyElement + 'static) -> Self {
        self.last_column().drawn = Some(Rc::new(drawn));
        self
    }
    /// Orders by a number or a time in place of the words.
    pub fn by(mut self, rank: impl Fn(&R) -> f64 + 'static) -> Self {
        self.last_column().rank = Some(Rc::new(rank));
        self
    }
    fn last_column(&mut self) -> &mut Column<R> {
        self.columns.last_mut().expect("a column was added")
    }
    /// A search in what was read already. The words are looked for in every column.
    /// Other words the search finds a record by, that no column says.
    pub fn found_by(mut self, words: impl Fn(&R, &App) -> SharedString + 'static) -> Self {
        self.also = Some(Rc::new(words));
        self
    }
    pub fn searched(self, hint: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        self.with_search(hint, false, window, cx)
    }
    /// A search the workspace does: the list is read again for each.
    pub fn asked(self, hint: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        self.with_search(hint, true, window, cx)
    }
    fn with_search(
        mut self,
        hint: &str,
        ask: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text(hint);
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        self._heard
            .push(cx.subscribe(&search, move |this, search, event, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                this.query.words = search.read(cx).value().trim().to_owned();
                if !ask {
                    return this.arrange(cx);
                }
                this.turn += 1;
                let turn = this.turn;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(250))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if this.turn == turn {
                            this.again(cx);
                        }
                    });
                })
                .detach();
            }));
        self.asks = ask;
        self.search = Some(search);
        self
    }
    /// A filter by its name. The first choice is what lets everything through, with an empty value.
    pub fn filtered(mut self, name: &'static str, choices: Vec<(String, SharedString)>) -> Self {
        self.filters.push(Filter { name, choices });
        self
    }
    /// Says which rows fit the filters, where the workspace is not asked to filter.
    pub fn fits(mut self, fits: impl Fn(&R, &Query, &App) -> bool + 'static) -> Self {
        self.fits = Some(Rc::new(fits));
        self
    }
    /// Adds something that can be done with a record: its id, which the tour clicks, its icon and its text's id.
    /// `may` and `many` speak of the last one.
    pub fn act(
        mut self,
        id: &'static str,
        icon: &'static str,
        label: &'static str,
        run: impl Fn(Vec<R>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.acts.push(Act {
            id,
            icon,
            label,
            may: Rc::new(|_, _| true),
            many: false,
            run: Rc::new(run),
        });
        self
    }
    /// With which records it can be done.
    pub fn may(mut self, may: impl Fn(&R, &App) -> bool + 'static) -> Self {
        self.last_act().may = Rc::new(may);
        self
    }
    /// It can be done with several at once.
    pub fn many(mut self) -> Self {
        self.last_act().many = true;
        self
    }
    fn last_act(&mut self) -> &mut Act<R> {
        self.acts.last_mut().expect("an act was added")
    }
    pub fn opens(mut self, open: impl Fn(&R, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Rc::new(open));
        self
    }
    /// What stands beside the search.
    pub fn tools(mut self, tools: impl Fn(&mut Window, &mut App) -> Parts + 'static) -> Self {
        self.tools = Some(Rc::new(tools));
        self
    }
    /// The list can be saved as a table, under this name.
    pub fn saves(mut self, name: &'static str) -> Self {
        self.saves = Some(name);
        self
    }
    /// What is said where there is nothing: an icon, a text's id, and one that says what to do.
    pub fn says(
        mut self,
        icon: &'static str,
        title: &'static str,
        lead: Option<&'static str>,
    ) -> Self {
        self.empty = (icon, title, lead);
        self
    }
    pub fn ordered(mut self, column: usize, falling: bool) -> Self {
        self.order = Some((column, falling));
        self
    }
    /// Reads again when something changed: the beginnings of the events' kinds.
    pub fn follows(mut self, kinds: &'static [&'static str], cx: &mut Context<Self>) -> Self {
        self._heard.push(cx.follow(kinds, Self::again));
        self
    }

    pub fn rows(&self) -> &[R] {
        self.rows.ready().map_or(&[], |rows| rows.as_slice())
    }
    pub fn query(&self) -> &Query {
        &self.query
    }
    /// Sets a filter from elsewhere, such as from a link.
    pub fn filter(&mut self, name: &'static str, value: String, cx: &mut Context<Self>) {
        self.query.filters.insert(name, value);
        if self.fits.is_some() {
            self.arrange(cx);
        } else {
            self.again(cx);
        }
    }
    /// Marks the record that is open beside the list.
    pub fn mark(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.opened = id;
        cx.notify();
    }
    pub fn choose_none(&mut self, cx: &mut Context<Self>) {
        self.chosen.clear();
        cx.notify();
    }

    /// Reads the list again, as far as it was read.
    pub fn again(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let (read, mut query) = (self.read.clone(), self.query.clone());
        query.after = None;
        let had = self.rows().len();
        cx.work(
            move |api| {
                let mut all = read(&api, &query)?;
                // What was in sight stays in sight: as many are read again as there were.
                while all.rows.len() < had
                    && let Some(after) = all.next.take()
                {
                    query.after = Some(after);
                    let part = read(&api, &query)?;
                    all.next = part.next;
                    all.rows.extend(part.rows);
                }
                Ok(all)
            },
            move |this, answer: Answer<Batch<R>>, cx| {
                if this.turn != turn {
                    return;
                }
                this.more = false;
                if let Ok(batch) = &answer {
                    this.next = batch.next.clone();
                }
                this.rows.take(answer.map(|batch| Rc::new(batch.rows)));
                this.arrange(cx);
            },
        );
    }

    fn read_more(&mut self, cx: &mut Context<Self>) {
        let Some(after) = self.next.clone().filter(|_| !self.more) else {
            return;
        };
        self.more = true;
        let turn = self.turn;
        let (read, mut query) = (self.read.clone(), self.query.clone());
        query.after = Some(after);
        cx.work(
            move |api| read(&api, &query),
            move |this, answer: Answer<Batch<R>>, cx| {
                if this.turn != turn {
                    return;
                }
                this.more = false;
                if let Ok(batch) = answer {
                    this.next = batch.next;
                    let mut rows = this.rows().to_vec();
                    rows.extend(batch.rows);
                    this.rows = Loaded::Ready(Rc::new(rows));
                    this.arrange(cx);
                }
            },
        );
    }

    /// Finds the rows that fit, and puts them in order.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        let words = self.query.words.to_lowercase();
        let rows = self.rows.ready().cloned().unwrap_or_default();
        let fits = |row: &R| match &self.fits {
            Some(fits) => fits(row, &self.query, cx),
            None => true,
        };
        let found = |row: &R| {
            words.is_empty()
                || self
                    .columns
                    .iter()
                    .map(|column| &column.text)
                    .chain(&self.also)
                    .any(|text| text(row, cx).to_lowercase().contains(&words))
        };
        let mut shown: Vec<usize> = (0..rows.len())
            .filter(|at| fits(&rows[*at]) && (self.asks || found(&rows[*at])))
            .collect();
        if let Some((column, falling)) = self.order
            && let Some(column) = self.columns.get(column)
        {
            match &column.rank {
                Some(rank) => shown.sort_by(|a, b| {
                    let (a, b) = (rank(&rows[*a]), rank(&rows[*b]));
                    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
                }),
                None => shown.sort_by_cached_key(|at| (column.text)(&rows[*at], cx).to_lowercase()),
            }
            if falling {
                shown.reverse();
            }
        }
        self.shown = shown;
        let there: BTreeSet<_> = rows.iter().map(self.id).collect();
        self.chosen.retain(|id| there.contains(id));
        self.at = self.at.filter(|at| *at < self.shown.len());
        cx.notify();
    }

    fn row(&self, at: usize) -> Option<&R> {
        self.rows().get(*self.shown.get(at)?)
    }
    fn open(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.at = Some(at);
        if let (Some(row), Some(open)) = (self.row(at).cloned(), self.open.clone()) {
            window.defer(cx, move |window, cx| open(&row, window, cx));
        }
        cx.notify();
    }
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let last = self.shown.len().saturating_sub(1) as isize;
        let at = self.at.map_or(0, |at| (at as isize + by).clamp(0, last));
        self.at = Some(at as usize);
        self.scroll
            .scroll_to_item(at as usize, ScrollStrategy::Center);
        cx.notify();
    }
    fn tick(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.chosen.remove(&id) {
            self.chosen.insert(id);
        }
        cx.notify();
    }
    fn takes_many(&self) -> bool {
        self.acts.iter().any(|act| act.many)
    }

    /// Writes what is shown as a table that spreadsheets read, where the person says.
    fn save(&mut self, name: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let cell = |text: &str| {
            // A cell that begins like a formula is one in a spreadsheet; the apostrophe keeps it words.
            let guard = if text.starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!("\"{guard}{}\"", text.replace('"', "\"\""))
        };
        let line = |cells: Vec<String>| cells.join(",") + "\r\n";
        let titles = self
            .columns
            .iter()
            .map(|column| cell(&cx.text(column.title)));
        let mut table = String::from("\u{feff}") + &line(titles.collect());
        for at in 0..self.shown.len() {
            let Some(row) = self.row(at) else { continue };
            let cells = self
                .columns
                .iter()
                .map(|column| cell(&(column.text)(row, cx)));
            table += &line(cells.collect());
        }
        files::keep(name, table.into_bytes(), window, cx);
    }

    fn draw_tools(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let mut parts: Parts = vec![];
        if let Some(search) = &self.search {
            parts.push(
                div()
                    .relative()
                    .w(px(280.))
                    .child(
                        Input::new(search)
                            .cleanable(true)
                            .prefix(symbol("search").size(px(16.))),
                    )
                    .named("search")
                    .into_any_element(),
            );
        }
        for filter in &self.filters {
            let (this, name) = (cx.entity(), filter.name);
            let first = || filter.choices.first().map(|(value, _)| value.clone());
            let value = self.query.get(name).or_else(first).unwrap_or_default();
            let choice =
                choice_button(name, &value, filter.choices.clone(), move |value, _, cx| {
                    this.update(cx, |this, cx| this.filter(name, value, cx));
                });
            parts.push(choice.into_any_element());
        }
        parts.push(div().flex_1().into_any_element());
        if let Some(name) = self.saves {
            parts.push(
                icon_button("save-list", "download", cx.text("ui.saveTable"))
                    .on_click(cx.listener(move |this, _, window, cx| this.save(name, window, cx)))
                    .named("save-list")
                    .into_any_element(),
            );
        }
        if let Some(tools) = self.tools.clone() {
            parts.extend(tools(window, cx));
        }
        (parts.len() > 1).then(|| {
            row()
                .flex_none()
                .flex_wrap()
                .gap(px(8.))
                .px(px(16.))
                .py(px(10.))
                .children(parts)
        })
    }

    /// What can be done with the records that are chosen, in place of the titles of the columns.
    fn draw_chosen(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let rows: Vec<R> = self
            .rows()
            .iter()
            .filter(|row| self.chosen.contains(&(self.id)(row)))
            .cloned()
            .collect();
        let acts: Vec<_> = self
            .acts
            .iter()
            .filter(|act| act.many)
            .map(|act| {
                let able: Vec<R> = rows
                    .iter()
                    .filter(|row| (act.may)(row, cx))
                    .cloned()
                    .collect();
                let run = act.run.clone();
                let none = able.is_empty();
                gpui_component::Disableable::disabled(
                    Button::new(act.id)
                        .small()
                        .icon(symbol(act.icon))
                        .label(cx.text(act.label)),
                    none,
                )
                .on_click(move |_, window, cx| run(able.clone(), window, cx))
                .named(act.id)
            })
            .collect();
        row()
            .flex_none()
            .h(px(40.))
            .px(px(16.))
            .gap(px(8.))
            .bg(paint.primary_container)
            .text_color(paint.on_primary_container)
            .child(
                icon_button("choose-none", "close", cx.text("ui.chooseNone"))
                    .on_click(cx.listener(|this, _, _, cx| this.choose_none(cx)))
                    .named("choose-none"),
            )
            .child(cx.text_with("ui.chosen", &[("count", self.chosen.len().into())]))
            .child(div().flex_1())
            .children(acts)
    }

    /// The columns there is room for. The first always is one; the others leave from the last.
    fn columns(&self) -> &[Column<R>] {
        let needs = |columns: &[Column<R>]| {
            let of = |column: &Column<R>| 12. + column.width.unwrap_or(LEAST);
            columns.iter().map(of).sum::<f32>()
        };
        let room = f32::from(self.room) - 90.;
        let mut count = self.columns.len();
        while self.room > px(0.) && count > 1 && needs(&self.columns[..count]) > room {
            count -= 1;
        }
        &self.columns[..count]
    }

    fn draw_titles(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let titles: Vec<_> = self
            .columns()
            .iter()
            .enumerate()
            .map(|(nth, column)| {
                let ordered = self.order.filter(|(by, _)| *by == nth);
                let arrow = ordered.map(|(_, falling)| {
                    symbol(if falling {
                        "arrow_downward"
                    } else {
                        "arrow_upward"
                    })
                    .size(px(14.))
                });
                cell(column.width)
                    .id(("title", nth))
                    .role(Role::Button)
                    .relative()
                    .gap(px(4.))
                    .cursor_pointer()
                    .hover(|title| title.text_color(paint.on_surface))
                    .child(div().min_w_0().truncate().child(cx.text(column.title)))
                    .children(arrow)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.order = match this.order {
                            Some((by, falling)) if by == nth => Some((nth, !falling)),
                            _ => Some((nth, false)),
                        };
                        this.arrange(cx);
                    }))
                    .named(format!("title {}", column.title))
            })
            .collect();
        let all = !self.shown.is_empty()
            && (0..self.shown.len())
                .filter_map(|at| self.row(at))
                .all(|row| self.chosen.contains(&(self.id)(row)));
        row()
            .flex_none()
            .h(px(36.))
            .px(px(16.))
            .gap(px(12.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(paint.on_surface_variant)
            .children(self.takes_many().then(|| {
                let every: Vec<_> = (0..self.shown.len())
                    .filter_map(|at| self.row(at))
                    .map(self.id)
                    .collect();
                div()
                    .relative()
                    .child(
                        Checkbox::new("choose-all")
                            .accessibility_label(cx.text("ui.chooseAll"))
                            .checked(all)
                            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                                this.chosen = if *on {
                                    every.iter().cloned().collect()
                                } else {
                                    BTreeSet::new()
                                };
                                cx.notify();
                            })),
                    )
                    .named("choose-all")
            }))
            .children(titles)
            .when(!self.acts.is_empty(), |head| {
                head.child(div().w(px(28.)).flex_none())
            })
    }

    fn draw_row(&self, at: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let paint = cx.paint();
        let record = self.row(at)?;
        let id = (self.id)(record);
        let open = self.opened.as_ref() == Some(&id);
        let label = self.columns.first().map(|column| (column.text)(record, cx));
        let cells: Vec<_> = self
            .columns()
            .iter()
            .map(|column| {
                cell(column.width).child(match &column.drawn {
                    Some(drawn) => drawn(record, cx),
                    None => div()
                        .min_w_0()
                        .truncate()
                        .child((column.text)(record, cx))
                        .into_any_element(),
                })
            })
            .collect();
        let tick = self.takes_many().then(|| {
            let ticked = id.clone();
            div()
                .relative()
                .flex_none()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Checkbox::new(("choose", at))
                        .accessibility_label(label.clone().unwrap_or_default())
                        .checked(self.chosen.contains(&id))
                        .on_change(cx.listener(move |this, _: &bool, _, cx| {
                            this.tick(ticked.clone(), cx);
                        })),
                )
                .named(format!("choose {}", label.clone().unwrap_or_default()))
        });
        // Drawn with the row: the menu holds what can be done with this record as it is now.
        let acts: Vec<_> = self
            .acts
            .iter()
            .filter(|act| (act.may)(record, cx))
            .map(|act| (act.id, act.icon, act.label, act.run.clone()))
            .collect();
        let menu = (!acts.is_empty()).then(|| {
            let record = record.clone();
            // As wide as the room that the titles keep for it, and a row without one.
            div()
                .relative()
                .flex_none()
                .w(px(28.))
                .named(format!("menu {}", label.clone().unwrap_or_default()))
                .child(
                    icon_button(("menu", at), "more_vert", cx.text("ui.more"))
                        .small()
                        .dropdown_menu(move |menu, _, cx| {
                            acts.iter().fold(menu, |menu, (id, icon, label, run)| {
                                let (run, record) = (run.clone(), record.clone());
                                menu.item(menu_item(*id, icon, cx.text(label)).on_click(
                                    move |_, window, cx| run(vec![record.clone()], window, cx),
                                ))
                            })
                        }),
                )
        });
        Some(
            row()
                .id(("record", at))
                .role(Role::Row)
                .aria_label(label.clone().unwrap_or_default())
                .relative()
                .w_full()
                .h(px(HEIGHT))
                .px(px(16.))
                .gap(px(12.))
                .border_b_1()
                .border_color(paint.outline_variant)
                .when(self.open.is_some(), |row| row.cursor_pointer())
                .map(|row| {
                    if open {
                        row.bg(paint.primary_container)
                            .text_color(paint.on_primary_container)
                    } else {
                        row.when(self.at == Some(at), |row| row.bg(paint.surface_container))
                            .hover(|row| row.bg(paint.surface_hover))
                    }
                })
                .children(tick)
                .children(cells)
                .when(!self.acts.is_empty(), |row| {
                    row.child(match menu {
                        Some(menu) => menu,
                        None => div().w(px(28.)).flex_none(),
                    })
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    window.focus(&this.focus, cx);
                    this.open(at, window, cx);
                }))
                .named(format!("record {}", label.unwrap_or_default()))
                .into_any_element(),
        )
    }

    fn draw_rows(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Loaded::Failed(error) = &self.rows {
            let retry = cx.listener(|this, _, _, cx| {
                this.rows = Loaded::Waiting;
                this.again(cx);
            });
            return failed(error, retry, cx).into_any_element();
        }
        if self.rows.ready().is_none() {
            return waiting_rows(8).into_any_element();
        }
        if self.shown.is_empty() {
            let asked = !self.query.words.is_empty()
                || self.query.filters.values().any(|set| !set.is_empty());
            let (icon, title, lead) = if asked {
                ("search", "ui.nothingFound", None)
            } else {
                self.empty
            };
            return empty(icon, cx.text(title), lead.map(|lead| cx.text(lead)), cx)
                .named("nothing")
                .into_any_element();
        }
        uniform_list(
            "records",
            self.shown.len(),
            cx.processor(|this, range: Range<usize>, _, cx| {
                if range.end + 5 >= this.shown.len() && this.next.is_some() && !this.more {
                    let list = cx.entity();
                    cx.defer(move |cx| list.update(cx, |this, cx| this.read_more(cx)));
                }
                range
                    .filter_map(|at| this.draw_row(at, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full()
        .into_any_element()
    }
}

/// The place of a column in a row.
fn cell(width: Option<f32>) -> Div {
    let cell = row().min_w_0().overflow_hidden();
    match width {
        Some(width) => cell.w(px(width)).flex_none(),
        None => cell.flex_1(),
    }
}

impl<R: Send + Clone + 'static> Render for Records<R> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let head = if self.chosen.is_empty() {
            self.draw_titles(cx)
        } else {
            self.draw_chosen(cx)
        };
        let list = cx.weak_entity();
        let measured = canvas(
            move |bounds, _, cx| {
                let _ = list.update(cx, |list, cx| {
                    if list.room != bounds.size.width {
                        list.room = bounds.size.width;
                        cx.notify();
                    }
                });
            },
            |_, (), _, _| {},
        )
        .w_full()
        .h(px(0.));
        let count = self.shown.len();
        let foot = (count > 0).then(|| {
            let id = if self.next.is_some() {
                "ui.countAndMore"
            } else {
                "ui.count"
            };
            row()
                .flex_none()
                .h(px(28.))
                .px(px(16.))
                .child(quiet(cx.text_with(id, &[("count", count.into())]), cx))
        });
        column()
            .id("list")
            .role(Role::Table)
            .track_focus(&self.focus)
            .size_full()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if !this.focus.is_focused(window) {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "down" => this.step(1, cx),
                    "up" => this.step(-1, cx),
                    "enter" => {
                        if let Some(at) = this.at {
                            this.open(at, window, cx);
                        }
                    }
                    "space" if this.takes_many() => {
                        let id = this.at.and_then(|at| this.row(at)).map(this.id);
                        if let Some(id) = id {
                            this.tick(id, cx);
                        }
                    }
                    "escape" if !this.chosen.is_empty() => this.choose_none(cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(measured)
            .children(self.draw_tools(window, cx))
            .child(head)
            .child(div().flex_1().min_h_0().child(self.draw_rows(cx)))
            .children(foot)
    }
}

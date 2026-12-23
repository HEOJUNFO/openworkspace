//! Searching Drive: the field over the list with what opens under it, and what the workspace finds beyond the names
//! that are here already. The page's `SearchBox.tsx`.

use crate::{
    Drive,
    file::File,
    go,
    listing::{self, Found},
    place::Place,
    query::Query,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, Focusable, IntoElement, MouseButton, Render,
    Role, SharedString, Subscription, WeakEntity, Window, deferred, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    input::{Input, InputEvent, InputState},
};
use jiff::civil::Date;
use ows_api::{
    Capability,
    drive::{FileSearch, FileSearchInput},
    knowledge::Search,
};
use ows_client::{Api, CallError};
use ows_ui::{
    Answer, Calls, Named, Paints, Route, When, Words, Workspace, open,
    parts::{icon_button, quiet, row, symbol},
    passage::{FILE, Passage, marked},
};
use serde_json::json;
use std::collections::HashSet;

/// How many files are suggested, and how many searches are remembered: as many as the page.
const SUGGESTED: usize = 5;
const REMEMBERED: usize = 5;
/// The person's last searches, in what the client keeps for them.
const RECENT: &str = "drive searches";
/// How many pages of names are read for one search.
const PAGES: usize = 10;

impl Drive {
    /// Opens a search and remembers it.
    pub fn search(&mut self, query: Query, window: &mut Window, cx: &mut Context<Self>) {
        if query.is_empty() {
            return;
        }
        let workspace = Workspace::of(cx);
        let (store, account) = (&workspace.store, workspace.account());
        let mut recent: Vec<String> = store.answer(&account, RECENT).unwrap_or_default();
        remember(&mut recent, query.to_string());
        store.keep(&account, RECENT, &recent);
        go(&Place::Search(query), window, cx);
    }

    /// Asks the workspace for what the names here cannot tell: names in another writing, words inside files, and
    /// where a file was sent.
    pub fn look_for(&mut self, cx: &mut Context<Self>) {
        self.found = Found::default();
        self.problem = None;
        let Place::Search(query) = &self.place else {
            return;
        };
        let query = query.clone();
        let asked = query.clone();
        cx.work(
            move |api| look(&api, &asked),
            move |this, answer, cx| {
                if this.place != Place::Search(query) {
                    return;
                }
                match answer {
                    Ok(found) => this.found = found,
                    Err(error) => this.problem = Some(error),
                }
                this.arrange(cx);
            },
        );
    }
}

/// The newest search first, and each once.
fn remember(recent: &mut Vec<String>, line: String) {
    recent.retain(|one| *one != line);
    recent.insert(0, line);
    recent.truncate(REMEMBERED);
}

fn look(api: &Api, query: &Query) -> Answer<Found> {
    let mut found = Found::default();
    let names = query.names();
    if !names.is_empty() {
        let input = FileSearchInput {
            query: Some(names),
            trashed: Some(query.trashed),
            ..Default::default()
        };
        found.names = all(api, input)?;
    }
    if query.source.is_some() {
        let input = FileSearchInput {
            source: query.source.clone(),
            ..Default::default()
        };
        found.sent = Some(all(api, input)?);
    }
    if !query.words.is_empty() {
        let input = json!({
            "query": query.words.join(" "), "type": FILE, "ranking": "keyword", "limit": 50,
        });
        // Where nothing is searched inside files, their names are found all the same.
        if let Ok(answer) = api.call_value(Search::ID, &input) {
            let passages: Vec<Passage> =
                serde_json::from_value(answer["passages"].clone()).unwrap_or_default();
            found.inside = passages
                .into_iter()
                .map(|passage| passage.resource.id)
                .collect();
        }
    }
    Ok(found)
}
/// The files of every page of an answer, by their ids.
fn all(api: &Api, mut input: FileSearchInput) -> Result<HashSet<String>, CallError> {
    let mut ids = HashSet::new();
    for _ in 0..PAGES {
        let page = api.call::<FileSearch>(&input)?;
        ids.extend(page.files.into_iter().map(|file| file.id));
        input.cursor = page.next_cursor;
        if input.cursor.is_none() {
            break;
        }
    }
    Ok(ids)
}

/// What a line under the field does.
#[derive(Clone)]
enum Choice {
    File(File),
    /// A search made before, or one that is offered for what is typed.
    Search(Query, SharedString, &'static str),
}

pub struct Finder {
    drive: WeakEntity<Drive>,
    field: Entity<InputState>,
    open: bool,
    at: Option<usize>,
    recent: Vec<String>,
    _heard: [Subscription; 2],
}

impl Finder {
    pub fn new(window: &mut Window, cx: &mut Context<Drive>) -> Entity<Self> {
        let drive = cx.entity().downgrade();
        let say = cx.text("drive.searchInDrive");
        cx.new(|cx| {
            let field = cx.new(|cx| InputState::new(window, cx).placeholder(say));
            let heard =
                cx.subscribe_in(
                    &field,
                    window,
                    |this: &mut Self, _, event, window, cx| match event {
                        InputEvent::Focus => this.unfold(cx),
                        InputEvent::Change => {
                            (this.open, this.at) = (true, None);
                            cx.notify();
                        }
                        InputEvent::Blur => this.fold(cx),
                        InputEvent::PressEnter { .. } => this.enter(window, cx),
                    },
                );
            let list = drive.upgrade().expect("Drive makes its field");
            Self {
                drive,
                field,
                open: false,
                at: None,
                recent: vec![],
                _heard: [heard, cx.observe(&list, |_, _, cx| cx.notify())],
            }
        })
    }

    /// Shows the words of the search that is open.
    pub fn tell(&mut self, line: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.field.read(cx).value() != line {
            self.field
                .update(cx, |field, cx| field.set_value(line, window, cx));
        }
        self.fold(cx);
    }
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.field.focus_handle(cx).focus(window, cx);
    }
    fn unfold(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let recent = workspace.store.answer(&workspace.account(), RECENT);
        self.recent = recent.unwrap_or_default();
        (self.open, self.at) = (true, None);
        cx.notify();
    }
    fn fold(&mut self, cx: &mut Context<Self>) {
        (self.open, self.at) = (false, None);
        cx.notify();
    }

    fn typed(&self, cx: &App) -> String {
        self.field.read(cx).value().trim().to_owned()
    }
    /// The search the field asks for: what is typed, over the filters of the search that is open.
    fn asked(&self, cx: &App) -> Query {
        let line = self.typed(cx);
        match self
            .drive
            .upgrade()
            .map(|drive| drive.read(cx).place.clone())
        {
            Some(Place::Search(query)) => query.typed_over(&line),
            _ => Query::parse(&line),
        }
    }

    fn choices(&self, cx: &App) -> Vec<Choice> {
        let (typed, Some(drive)) = (Query::parse(&self.typed(cx)), self.drive.upgrade()) else {
            return vec![];
        };
        let Some(files) = drive.read(cx).files() else {
            return vec![];
        };
        let names = typed.names();
        if names.is_empty() {
            let again =
                |line: &String| Choice::Search(Query::parse(line), line.clone().into(), "history");
            return self.recent.iter().map(again).collect();
        }
        let clock = &Workspace::of(cx).clock;
        let words = names.to_lowercase();
        let mut found: Vec<&File> = files
            .kept()
            .filter(|file| {
                let name = file.name.to_lowercase();
                words.split_whitespace().all(|word| name.contains(word))
                    && typed.takes(file, false, clock)
            })
            .collect();
        found.sort_by_key(|file| {
            std::cmp::Reverse((listing::relevance(file, &words), listing::touched(file)))
        });
        let mut choices: Vec<Choice> = found
            .into_iter()
            .take(SUGGESTED)
            .cloned()
            .map(Choice::File)
            .collect();
        let asked = self.asked(cx);
        let without = |word: &str| Query {
            words: asked
                .words
                .iter()
                .filter(|one| *one != word)
                .cloned()
                .collect(),
            ..asked.clone()
        };
        // A year that is typed is offered as its days, and a name as whose the files are.
        for word in &typed.words {
            if let Some(year) = year(word) {
                let query = Query {
                    after: Date::new(year, 1, 1).ok(),
                    before: Date::new(year + 1, 1, 1).ok(),
                    ..without(word)
                };
                let text = cx.text_with("drive.days.year", &[("year", word.as_str().into())]);
                choices.push(Choice::Search(query, text, "schedule"));
            }
            let person = files
                .owners()
                .into_iter()
                .find(|owner| begins(&owner.name, word));
            if let Some(owner) = person {
                let query = Query {
                    owner: Some(owner.id.clone()),
                    not_owner: false,
                    ..without(word)
                };
                let name = owner.name.as_str();
                let text = cx.text_with("drive.search.ownedBy", &[("name", name.into())]);
                choices.push(Choice::Search(query, text, "person"));
            }
        }
        choices
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = self.at.and_then(|at| self.choices(cx).get(at).cloned());
        match choice {
            Some(choice) => self.choose(choice, window, cx),
            None => {
                let query = self.asked(cx);
                self.search(query, window, cx);
            }
        }
    }
    fn choose(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        self.fold(cx);
        match choice {
            Choice::Search(query, ..) => self.search(query, window, cx),
            Choice::File(file) => {
                let _ = self
                    .drive
                    .update(cx, |drive, cx| drive.open_file(&file, window, cx));
            }
        }
    }
    fn search(&mut self, query: Query, window: &mut Window, cx: &mut Context<Self>) {
        self.fold(cx);
        let _ = self
            .drive
            .update(cx, |drive, cx| drive.search(query, window, cx));
    }
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = self.choices(cx).len() as isize;
        if count > 0 {
            self.open = true;
            let from = self
                .at
                .map_or(if by > 0 { -1 } else { 0 }, |at| at as isize);
            self.at = Some((from + by).rem_euclid(count) as usize);
            cx.notify();
        }
    }
    fn forget(&mut self, line: Option<String>, cx: &mut Context<Self>) {
        match line {
            Some(line) => self.recent.retain(|one| *one != line),
            None => self.recent.clear(),
        }
        let workspace = Workspace::of(cx);
        let account = workspace.account();
        workspace.store.keep(&account, RECENT, &self.recent);
        self.at = None;
        cx.notify();
    }

    fn draw_choice(&self, at: usize, choice: Choice, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let typed = Query::parse(&self.typed(cx)).names();
        let (name, icon, text, about, line) = match &choice {
            Choice::File(file) => (
                format!("suggested {}", file.name),
                file.icon().0,
                SharedString::from(file.name.clone()),
                Some(cx.short(listing::touched(file))),
                None,
            ),
            Choice::Search(query, text, icon) => {
                let remembered = (*icon == "history").then(|| query.to_string());
                (
                    format!("search {text}"),
                    *icon,
                    text.clone(),
                    None,
                    remembered,
                )
            }
        };
        row()
            .id(("choice", at))
            .role(Role::ListBoxOption)
            .relative()
            .gap(px(10.))
            .h(px(34.))
            .px(px(12.))
            .cursor_pointer()
            .when(self.at == Some(at), |row| row.bg(paint.surface_container))
            .hover(|row| row.bg(paint.surface_container))
            .child(symbol(icon).size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(marked(text, &typed, cx)),
            )
            .children(about.map(|about| quiet(about, cx).flex_none()))
            .children(line.map(|line| {
                let say = cx.text_with("drive.find.remove", &[("query", line.as_str().into())]);
                let name = format!("forget {line}");
                icon_button(("forget", at), "close", say)
                    .xsmall()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.forget(Some(line.clone()), cx);
                    }))
                    .named(name)
            }))
            // Before the field loses the focus, and with it the list.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| this.choose(choice.clone(), window, cx)),
            )
            .named(name)
            .into_any_element()
    }

    /// A line at the foot of the list.
    fn draw_foot(
        &self,
        name: &'static str,
        text: &str,
        act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        div()
            .id(name)
            .role(Role::Button)
            .relative()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(6.))
            .text_size(px(13.))
            .text_color(paint.primary)
            .cursor_pointer()
            .hover(|line| line.bg(paint.surface_container))
            .child(cx.text(text))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    act(this, window, cx);
                }),
            )
            .named(name)
            .into_any_element()
    }

    fn draw_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let (typed, choices) = (self.typed(cx), self.choices(cx));
        let fresh = typed.is_empty();
        let title = (fresh && !choices.is_empty()).then(|| {
            quiet(cx.text("drive.search.recent"), cx)
                .px(px(12.))
                .py(px(4.))
        });
        let nothing = (!fresh && choices.is_empty()).then(|| {
            quiet(cx.text("drive.search.noNameMatches"), cx)
                .px(px(12.))
                .py(px(8.))
        });
        let forgets = fresh && !choices.is_empty();
        let rows: Vec<_> = choices
            .into_iter()
            .enumerate()
            .map(|(at, choice)| self.draw_choice(at, choice, cx))
            .collect();
        let mut foot = row()
            .flex_wrap()
            .gap(px(2.))
            .px(px(6.))
            .pt(px(4.))
            .mt(px(4.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(self.draw_foot(
                "advanced",
                "drive.search.advanced",
                |this, window, cx| {
                    let query = this.asked(cx);
                    this.fold(cx);
                    let _ = this
                        .drive
                        .update(cx, |drive, cx| drive.search_more(query, window, cx));
                },
                cx,
            ));
        if forgets {
            foot = foot.child(self.draw_foot(
                "clear-history",
                "drive.find.clearHistory",
                |this, _, cx| this.forget(None, cx),
                cx,
            ));
        }
        if !fresh {
            foot = foot
                .child(self.draw_foot(
                    "search-inside",
                    "drive.search.workspaceContent",
                    |this, window, cx| {
                        let words = Query::parse(&this.typed(cx)).names();
                        this.fold(cx);
                        open(
                            Route::of(["knowledge", "search"]).with("q", words),
                            window,
                            cx,
                        );
                    },
                    cx,
                ))
                .child(self.draw_foot(
                    "all-results",
                    "drive.search.allResults",
                    |this, window, cx| {
                        let query = this.asked(cx);
                        this.search(query, window, cx);
                    },
                    cx,
                ));
        }
        deferred(
            gpui_component::v_flex()
                .id("suggestions")
                .role(Role::ListBox)
                .absolute()
                .top_full()
                .right_0()
                .w(px(420.))
                .mt(px(4.))
                .py(px(6.))
                .occlude()
                .rounded(px(10.))
                .border_1()
                .border_color(paint.outline_variant)
                .bg(paint.surface)
                .shadow_lg()
                .children(title)
                .children(rows)
                .children(nothing)
                .child(foot),
        )
        .with_priority(1)
        .into_any_element()
    }
}

fn year(word: &str) -> Option<i16> {
    let year = word.parse().ok()?;
    (word.len() == 4 && (1900..2100).contains(&year)).then_some(year)
}
/// Whether one of the words of a name begins with what is typed.
fn begins(name: &str, typed: &str) -> bool {
    let typed = typed.to_lowercase();
    typed.chars().count() > 1
        && name
            .to_lowercase()
            .split_whitespace()
            .any(|part| part.starts_with(&typed))
}

impl Render for Finder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = self.open.then(|| self.draw_list(cx));
        div()
            .relative()
            .w(px(280.))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "down" => this.step(1, cx),
                    "up" => this.step(-1, cx),
                    "escape" => {
                        this.fold(cx);
                        let _ = this
                            .drive
                            .update(cx, |drive, cx| drive.focus.focus(window, cx));
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(
                Input::new(&self.field)
                    .small()
                    .prefix(symbol("search").size(px(16.)))
                    .cleanable(true),
            )
            .children(list)
            .named("find-files")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_is_remembered_once_and_the_newest_first() {
        let mut recent = vec![];
        for line in ["a", "b", "c", "a", "d", "e", "f"] {
            remember(&mut recent, line.to_owned());
        }
        assert_eq!(recent, ["f", "e", "d", "a", "c"]);
    }

    #[test]
    fn what_a_word_can_mean_besides_itself() {
        assert_eq!(
            ["2026", "3000", "26", "plan"].map(year),
            [Some(2026), None, None, None]
        );
        assert!(begins("Grace Hopper", "hop"));
        assert!(!begins("Grace Hopper", "race"));
        assert!(!begins("Grace Hopper", "g"), "one letter names nobody");
    }
}

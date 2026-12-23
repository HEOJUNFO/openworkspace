//! Contacts: the person's own address book with its labels, the organization's directory, the people they were in
//! touch with, and the details of the one that is open. The page's app is `modules/contacts/client/Contacts.tsx`.

mod asks;
mod detail;
mod editor;
mod exchange;
mod facts;
mod others;
mod side;
mod table;

use detail::Shown;
use editor::Editor;
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, Subscription, UniformListScrollHandle,
    Window, prelude::*,
};
use gpui_component::input::{InputEvent, InputState};
use ows_api::contacts::{
    ContactDuplicatesAll, ContactDuplicatesAllInput, ContactList, ContactListInput,
    ContactListOutput, DirectoryList, DirectoryListInput, ExternalList, ExternalListInput,
    FrequentList, FrequentListInput, LabelList, LabelListInput, OtherList, OtherListInput,
    OtherListOutput, TrashList, TrashListInput,
    addressbook_search::Result,
    batch_create::Batch,
    contact_duplicates_all::Pair,
    directory_list::{Department, Group},
    external_get::External,
    frequent_list::Frequent,
    label_list::Label as Label2,
    trash_list::Trash,
};
use ows_ui::{
    Answer, Calls, Entry, Loaded, Page, Route, Words, Workspace, page,
    parts::{column, row},
    pick::{Chosen, People},
};
use std::{collections::BTreeSet, time::Duration};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "contacts",
        name: "contacts.name",
        icon: "contacts",
        module: "contacts",
        routes: &["contacts"],
        pinned: false,
        admins: false,
        page: page!(Contacts),
    }
}

/// How many contacts one call answers.
const PAGE: i64 = 100;

/// What the middle shows.
#[derive(Clone, Debug, PartialEq)]
enum Place {
    Mine,
    Label(String),
    Frequent,
    Other,
    Directory,
    External,
    Fix,
    Trash,
}
impl Place {
    /// The person's own contacts, whole or by a label.
    fn is_book(&self) -> bool {
        matches!(self, Self::Mine | Self::Label(_))
    }
}

/// The organization, as far as it was read.
struct Directory {
    entries: Vec<Result>,
    departments: Vec<Department>,
    groups: Vec<Group>,
    restricted: bool,
    next: Option<String>,
}

pub struct Contacts {
    place: Place,
    search: Entity<InputState>,
    lookup: Entity<People>,
    query: String,
    book: Loaded<Vec<Batch>>,
    next: Option<String>,
    /// How many fit the search, where the server says.
    fitting: Option<i64>,
    /// How many contacts the person has.
    total: Option<i64>,
    labels: Vec<Label2>,
    pairs: Loaded<Vec<Pair>>,
    frequent: Loaded<Vec<Frequent>>,
    others: Loaded<OtherListOutput>,
    directory: Loaded<Directory>,
    external: Loaded<(Vec<External>, Option<String>)>,
    trash: Loaded<Vec<Trash>>,
    department: Option<String>,
    below: bool,
    group: Option<String>,
    chosen: BTreeSet<String>,
    shown: Option<Shown>,
    editor: Option<Entity<Editor>>,
    looks: table::Looks,
    scroll: UniformListScrollHandle,
    /// Raised whenever something else is asked for, so that an answer that comes late is left alone.
    turn: usize,
    reading_more: bool,
    _subscriptions: Vec<Subscription>,
}

impl Contacts {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (filter, find) = (cx.text("contacts.search"), cx.text("contacts.lookup"));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(filter));
        let lookup = cx.new(|cx| {
            let kinds = ["person", "group", "label"];
            let sources = ["directory", "contact", "other", "external", "label"];
            People::new(find, window, cx).finds(&kinds, &sources).one()
        });
        let subscriptions = vec![
            cx.subscribe(&search, |this, search, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.search_for(search.read(cx).value().trim().to_owned(), cx);
                }
            }),
            cx.subscribe_in(&lookup, window, |this, lookup, _: &Chosen, window, cx| {
                let found = lookup.read(cx).chosen().first().cloned();
                lookup.update(cx, |lookup, cx| lookup.clear(window, cx));
                // The field has done its work: it does not offer more people over the list.
                window.blur(cx);
                if let Some(found) = found {
                    this.look_up(&found, window, cx);
                }
            }),
            cx.follow(&["contacts.", "directory."], |this, cx| this.read(cx)),
        ];
        let looks = Workspace::of(cx).store.choice("contacts/list");
        editor::keys(cx);
        let mut this = Self {
            place: Place::Mine,
            search,
            lookup,
            query: String::new(),
            book: Loaded::Waiting,
            next: None,
            fitting: None,
            total: None,
            labels: vec![],
            pairs: Loaded::Waiting,
            frequent: Loaded::Waiting,
            others: Loaded::Waiting,
            directory: Loaded::Waiting,
            external: Loaded::Waiting,
            trash: Loaded::Waiting,
            department: None,
            below: true,
            group: None,
            chosen: BTreeSet::new(),
            shown: None,
            editor: None,
            looks: looks.unwrap_or_default(),
            scroll: UniformListScrollHandle::new(),
            turn: 0,
            reading_more: false,
            _subscriptions: subscriptions,
        };
        this.read(cx);
        this
    }

    fn asked(&self) -> Option<String> {
        (!self.query.is_empty()).then(|| self.query.clone())
    }
    fn book_input(&self, after: Option<String>) -> ContactListInput {
        ContactListInput {
            query: self.asked(),
            label_id: match &self.place {
                Place::Label(label) => Some(label.clone()),
                _ => None,
            },
            after,
            limit: Some(PAGE),
        }
    }

    /// Reads what the list on the left counts, what is shown, and what is open beside it.
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<LabelList>("", LabelListInput {}, |this, answer, _| {
            if let Ok(answer) = answer {
                this.labels = answer.labels;
            }
        });
        cx.read::<ContactDuplicatesAll>("", ContactDuplicatesAllInput {}, |this, answer, _| {
            this.pairs.take(answer.map(|answer| answer.pairs));
        });
        if self.place != Place::Mine || !self.query.is_empty() {
            let input = ContactListInput {
                limit: Some(1),
                ..Default::default()
            };
            cx.read::<ContactList>("count", input, |this, answer, _| {
                if let Ok(answer) = answer {
                    this.total = answer.total;
                }
            });
        }
        self.read_place(cx);
        self.read_shown(cx);
    }

    fn read_place(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, query) = (self.turn, self.asked());
        match &self.place {
            Place::Mine | Place::Label(_) => {
                let input = self.book_input(None);
                let name = format!("{:?} {}", self.place, self.query);
                cx.read::<ContactList>(&name, input, move |this, answer, cx| {
                    if this.turn == turn {
                        this.took_book(answer, cx);
                    }
                });
            }
            Place::Frequent => {
                let input = FrequentListInput {
                    query: query.clone(),
                };
                cx.read::<FrequentList>(&self.query, input, move |this, answer, _| {
                    if this.turn == turn {
                        this.frequent.take(answer);
                    }
                });
            }
            Place::Other => {
                let input = OtherListInput {
                    query: query.clone(),
                    limit: Some(PAGE),
                };
                cx.read::<OtherList>(&self.query, input, move |this, answer, _| {
                    if this.turn == turn {
                        this.others.take(answer);
                    }
                });
            }
            Place::Directory => {
                let name = format!("{:?} {} {:?}", self.department, self.below, self.group);
                let input = self.directory_input(None);
                cx.read::<DirectoryList>(
                    &format!("{name} {}", self.query),
                    input,
                    move |this, answer, _| {
                        if this.turn == turn {
                            this.directory.take(answer.map(|answer| Directory {
                                entries: answer.entries,
                                departments: answer.departments,
                                groups: answer.groups,
                                restricted: answer.directory_restricted,
                                next: answer.next,
                            }));
                        }
                    },
                );
            }
            Place::External => {
                let input = ExternalListInput {
                    query: query.clone(),
                    limit: Some(PAGE),
                    after: None,
                };
                cx.read::<ExternalList>(&self.query, input, move |this, answer, _| {
                    if this.turn == turn {
                        this.external
                            .take(answer.map(|answer| (answer.contacts, answer.next)));
                    }
                });
            }
            Place::Trash => {
                cx.read::<TrashList>("", TrashListInput {}, move |this, answer, _| {
                    if this.turn == turn {
                        this.trash.take(answer);
                    }
                });
            }
            Place::Fix => {}
        }
    }

    fn directory_input(&self, after: Option<String>) -> DirectoryListInput {
        DirectoryListInput {
            query: self.asked(),
            department_id: self.department.clone(),
            include_descendants: self.department.as_ref().map(|_| self.below),
            group_id: self.group.clone(),
            after,
            limit: Some(PAGE),
        }
    }

    fn took_book(&mut self, answer: Answer<ContactListOutput>, _: &mut Context<Self>) {
        if let Ok(answer) = &answer {
            self.next = answer.next.clone();
            self.fitting = answer.total;
            if self.place == Place::Mine && self.query.is_empty() {
                self.total = answer.total;
            }
        }
        self.book.take(answer.map(|answer| answer.contacts));
        let there: BTreeSet<_> = self.people().iter().map(|one| one.id.clone()).collect();
        if self.place.is_book() {
            self.chosen.retain(|id| there.contains(id));
        }
    }

    /// Reads on when the end of a list comes near.
    fn read_more(&mut self, cx: &mut Context<Self>) {
        let turn = self.turn;
        if self.reading_more {
            return;
        }
        match &self.place {
            Place::Mine | Place::Label(_) => {
                let Some(after) = self.next.clone() else {
                    return;
                };
                self.reading_more = true;
                let input = self.book_input(Some(after));
                cx.call::<ContactList>(input, move |this, answer, _| {
                    this.reading_more = false;
                    if let (true, Ok(answer), Some(book)) =
                        (this.turn == turn, answer, this.book.ready_mut())
                    {
                        book.extend(answer.contacts);
                        this.next = answer.next;
                    }
                });
            }
            Place::Directory => {
                let after = self.directory.ready().and_then(|read| read.next.clone());
                let Some(after) = after else { return };
                self.reading_more = true;
                let input = self.directory_input(Some(after));
                cx.call::<DirectoryList>(input, move |this, answer, _| {
                    this.reading_more = false;
                    if let (true, Ok(answer), Some(read)) =
                        (this.turn == turn, answer, this.directory.ready_mut())
                    {
                        read.entries.extend(answer.entries);
                        read.next = answer.next;
                    }
                });
            }
            Place::External => {
                let after = self.external.ready().and_then(|(_, next)| next.clone());
                let Some(after) = after else { return };
                self.reading_more = true;
                let input = ExternalListInput {
                    query: self.asked(),
                    after: Some(after),
                    limit: Some(PAGE),
                };
                cx.call::<ExternalList>(input, move |this, answer, _| {
                    this.reading_more = false;
                    if let (true, Ok(answer), Some((read, next))) =
                        (this.turn == turn, answer, this.external.ready_mut())
                    {
                        read.extend(answer.contacts);
                        *next = answer.next;
                    }
                });
            }
            _ => {}
        }
    }

    fn people(&self) -> &[Batch] {
        self.book.ready().map_or(&[], Vec::as_slice)
    }
    fn label(&self, id: &str) -> Option<&Label2> {
        self.labels.iter().find(|label| label.id == id)
    }
    fn label_names(&self, ids: Option<&Vec<String>>) -> String {
        let ids = ids.into_iter().flatten();
        let names: Vec<_> = ids
            .filter_map(|id| Some(self.label(id)?.name.as_str()))
            .collect();
        names.join(", ")
    }
    /// The chosen contacts of the book or of the trash.
    fn chosen_people(&self) -> Vec<Batch> {
        let trash = self.trash.ready().into_iter().flatten();
        let trash = trash.map(|row| &row.contact);
        let all: Vec<&Batch> = match self.place {
            Place::Trash => trash.collect(),
            _ => self.people().iter().collect(),
        };
        all.into_iter()
            .filter(|one| self.chosen.contains(&one.id))
            .cloned()
            .collect()
    }

    fn search_for(&mut self, query: String, cx: &mut Context<Self>) {
        if query == self.query {
            return;
        }
        self.query = query;
        self.chosen.clear();
        self.turn += 1;
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(180))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.turn == turn {
                    this.read_place(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn show(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_editor(
            move |this, window, cx| {
                this.search
                    .update(cx, |search, cx| search.set_value("", window, cx));
                // A place is shown whole: what narrowed it before is forgotten.
                (this.department, this.group) = (None, None);
                this.show_with(place.clone(), String::new(), cx);
            },
            window,
            cx,
        );
    }
    fn show_with(&mut self, place: Place, query: String, cx: &mut Context<Self>) {
        if self.place != place || self.query != query {
            self.chosen.clear();
            self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
            match place {
                Place::Mine | Place::Label(_) => self.book = Loaded::Waiting,
                Place::Frequent => self.frequent = Loaded::Waiting,
                Place::Other => self.others = Loaded::Waiting,
                Place::Directory => self.directory = Loaded::Waiting,
                Place::External => self.external = Loaded::Waiting,
                Place::Fix | Place::Trash => {}
            }
        }
        self.place = place;
        self.query = query;
        self.shown = None;
        self.editor = None;
        self.read_place(cx);
        cx.notify();
    }

    /// Goes where someone found stands.
    fn look_up(
        &mut self,
        found: &ows_ui::pick::Someone,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (source, id) = found.id.split_once(':').unwrap_or(("", &found.id));
        match (found.kind.as_str(), source) {
            ("label", _) => self.show(Place::Label(id.to_owned()), window, cx),
            ("group", _) => {
                self.show(Place::Directory, window, cx);
                self.group = Some(found.id.clone());
                self.read_place(cx);
            }
            (_, "contact") => {
                self.show(Place::Mine, window, cx);
                self.open_contact(id, cx);
            }
            _ => {
                let place = match source {
                    "external" => Place::External,
                    "other" => Place::Other,
                    _ => Place::Directory,
                };
                self.show(place, window, cx);
                self.open_card(&found.id, cx);
            }
        }
    }
}

impl Page for Contacts {
    /// `#/contacts/<contact>`, as the page writes it; `#/contacts/person/<id>` from the search, for anybody; and the
    /// places by their names.
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        match (route.part(1), route.part(2)) {
            (None, _) => {}
            (Some("person"), Some(id)) => {
                let id = id.to_owned();
                self.leave_editor(move |this, _, cx| this.open_anybody(&id, cx), window, cx);
            }
            (Some("directory"), _) => self.show(Place::Directory, window, cx),
            (Some("other"), _) => self.show(Place::Other, window, cx),
            (Some("external"), _) => self.show(Place::External, window, cx),
            (Some("trash"), _) => self.show(Place::Trash, window, cx),
            (Some(id), _) => {
                let id = id.to_owned();
                self.leave_editor(move |this, _, cx| this.open_contact(&id, cx), window, cx);
            }
        }
    }
}

impl Render for Contacts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match &self.editor {
            Some(editor) => editor.clone().into_any_element(),
            None => {
                let list = match self.place {
                    Place::Mine | Place::Label(_) => self.draw_book(window, cx),
                    Place::Frequent => self.draw_frequent(cx),
                    Place::Other => self.draw_others(cx),
                    Place::Directory => self.draw_directory(cx),
                    Place::External => self.draw_external(cx),
                    Place::Fix => self.draw_fix(cx),
                    Place::Trash => self.draw_trash(cx),
                };
                let beside = self.shown.as_ref().map(|shown| self.draw_shown(shown, cx));
                column()
                    .size_full()
                    .child(self.draw_head(cx))
                    .child(
                        row()
                            .flex_1()
                            .min_h_0()
                            .items_stretch()
                            .child(column().flex_1().min_w_0().child(list))
                            .children(beside),
                    )
                    .into_any_element()
            }
        };
        row()
            .size_full()
            .items_stretch()
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" && this.editor.is_none() {
                    this.shown = None;
                    this.chosen.clear();
                    cx.notify();
                }
            }))
            .child(self.draw_side(cx))
            .child(column().flex_1().min_w_0().child(content))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_is_there_in_both_languages() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("lib.rs"),
                include_str!("asks.rs"),
                include_str!("detail.rs"),
                include_str!("detail/told.rs"),
                include_str!("editor.rs"),
                include_str!("editor/form.rs"),
                include_str!("exchange.rs"),
                include_str!("others.rs"),
                include_str!("side.rs"),
                include_str!("table.rs"),
            ],
            &["contacts."],
        );
    }
}

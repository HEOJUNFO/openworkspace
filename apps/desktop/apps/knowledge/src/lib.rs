//! Knowledge: a search through everything of the workspace the person can read, with answers from what it found; their
//! research notebooks, which answer from chosen sources alone; and what suggests them to colleagues. The page keeps
//! these inside the Agent app, at `#/agent/search` and `#/agent/notebooks`: `Notebooks.tsx`,
//! `KnowledgeContributions.tsx` and `platform/client-core/src/knowledge.tsx`.

mod adding;
mod cited;
mod model;
mod notebook;
mod people;
mod place;
mod search;

use gpui::{
    AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{
    WindowExt,
    input::{Input, InputState},
    menu::ContextMenuExt,
    scroll::ScrollableElement,
};
use model::{Notebook as Summary, contributions, notebooks};
use notebook::Notebook;
use ows_api::{
    Capability,
    knowledge::{NotebookCreate, NotebookDelete, NotebookUpdate},
};
use ows_ui::{
    Answer, Calls, Entry, Loaded, Named, Page, Paints, Route, Words, Workspace, open, page,
    parts::{
        Ask, column, confirm, empty, failed, field, menu_item, quiet, row, side, side_button,
        side_head, side_row, side_section, symbol, toast_problem, waiting_rows,
    },
};
use people::People;
use place::Place;
use search::Search;
use serde_json::json;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "knowledge",
        name: "knowledge.name",
        icon: "menu_book",
        module: "knowledge",
        routes: &["knowledge"],
        pinned: false,
        admins: false,
        page: page!(Knowledge),
    }
}

/// The list of notebooks in what the client keeps.
const KEPT: &str = "knowledge notebooks";

pub struct Knowledge {
    place: Place,
    notebooks: Loaded<Vec<Summary>>,
    search: Entity<Search>,
    open: Option<Entity<Notebook>>,
    people: Option<Entity<People>>,
    /// The workspace suggests colleagues by what they contributed.
    suggests: bool,
    _changed: Subscription,
}

impl Knowledge {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let workspace = Workspace::of(cx);
        let kept = workspace.store.answer(&workspace.account(), KEPT);
        let mut this = Self {
            place: Place::default(),
            notebooks: kept.map_or(Loaded::Waiting, Loaded::Ready),
            search: cx.new(|cx| Search::new(window, cx)),
            open: None,
            people: None,
            suggests: false,
            _changed: cx.follow(&["knowledge.notebook."], Self::read),
        };
        this.read(cx);
        cx.work(
            |api| contributions(&api, None).is_ok_and(|mine| mine.enabled),
            |this, suggests, cx| {
                this.suggests = suggests;
                cx.notify();
            },
        );
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let (store, account) = (workspace.store.clone(), workspace.account());
        cx.work(
            move |api| {
                let answer = notebooks(&api);
                if let Ok(all) = &answer {
                    store.keep(&account, KEPT, all);
                }
                answer
            },
            |this, answer, cx| {
                this.notebooks.take(answer);
                cx.notify();
            },
        );
        if let Some(open) = &self.open {
            open.update(cx, |open, cx| open.read(cx));
        }
    }

    fn all(&self) -> &[Summary] {
        self.notebooks.ready().map_or(&[], Vec::as_slice)
    }

    /// Asks what a notebook is called and about, for a new one or one that is there.
    fn name(&mut self, notebook: Option<Summary>, window: &mut Window, cx: &mut Context<Self>) {
        let (title, action) = match &notebook {
            Some(_) => ("knowledge.rename", "knowledge.notebooks.save"),
            None => ("knowledge.notebooks.new", "knowledge.notebooks.create"),
        };
        let had = notebook.clone().unwrap_or_default();
        let input = |hint: &str, value: &str, window: &mut Window, cx: &mut Context<Self>| {
            let (hint, value) = (cx.text(hint), value.to_owned());
            cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(value)
            })
        };
        let name = input(
            "knowledge.notebooks.titlePlaceholder",
            &had.title,
            window,
            cx,
        );
        let about = input(
            "knowledge.notebooks.descriptionPlaceholder",
            &had.description,
            window,
            cx,
        );
        let (view, drawn, said) = (cx.entity(), name.clone(), about.clone());
        Ask::new(cx.text(title), cx.text(action)).open(
            move |_, cx| {
                let line = |state, name| div().relative().child(Input::new(state)).named(name);
                column()
                    .gap(px(14.))
                    .child(field(
                        cx.text("knowledge.notebooks.titlePlaceholder"),
                        line(&drawn, "title"),
                        cx,
                    ))
                    .child(field(
                        cx.text("knowledge.description"),
                        line(&said, "description"),
                        cx,
                    ))
                    .into_any_element()
            },
            move |window, cx| {
                let title = name.read(cx).value().trim().to_owned();
                let description = about.read(cx).value().trim().to_owned();
                if title.is_empty() {
                    return false;
                }
                view.update(cx, |this, cx| {
                    this.save(notebook.as_ref(), title, description, window, cx);
                });
                true
            },
            window,
            cx,
        );
    }

    fn save(
        &mut self,
        notebook: Option<&Summary>,
        title: String,
        description: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (id, input) = match notebook {
            Some(had) => (
                NotebookUpdate::ID,
                json!({
                    "id": had.id, "title": title, "description": description,
                    "expectedVersion": had.version,
                }),
            ),
            None => (
                NotebookCreate::ID,
                json!({ "title": title, "description": description }),
            ),
        };
        let is_new = notebook.is_none();
        cx.work_in(
            window,
            move |api| model::ask::<Summary>(&api, id, &input),
            move |this, answer: Answer<Summary>, window, cx| {
                match answer {
                    Ok(made) if is_new => {
                        open(Place::Notebook(made.id).route(), window, cx);
                    }
                    Ok(_) => {}
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
    }

    fn ask_to_delete(&mut self, notebook: &Summary, window: &mut Window, cx: &mut Context<Self>) {
        let (view, id) = (cx.entity(), notebook.id.clone());
        confirm(
            cx.text("knowledge.notebooks.delete"),
            cx.text_with(
                "knowledge.deleteLead",
                &[("title", notebook.title.as_str().into())],
            ),
            cx.text("knowledge.delete"),
            true,
            move |window, cx| {
                let id = id.clone();
                view.update(cx, |this, cx| this.delete(id, window, cx));
            },
            window,
            cx,
        );
    }
    fn delete(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let gone = id.clone();
        cx.work_in(
            window,
            move |api| api.call_value(NotebookDelete::ID, &json!({ "id": id })),
            move |this, answer, window, cx| {
                match answer {
                    Ok(_) if this.place == Place::Notebook(gone) => {
                        open(Place::default().route(), window, cx);
                    }
                    Ok(_) => {}
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
    }

    fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let place = |id: &'static str, icon: &str, text: &str, place: Place, cx: &gpui::App| {
            side_row(
                id,
                std::mem::discriminant(&self.place) == std::mem::discriminant(&place),
                cx,
            )
            .child(symbol(icon).size(px(18.)))
            .child(div().flex_1().truncate().child(cx.text(text)))
            .on_click(move |_, window, cx| open(place.route(), window, cx))
            .named(format!("place {id}"))
        };
        let rows: Vec<_> = self
            .all()
            .iter()
            .map(|notebook| self.draw_notebook(notebook, cx))
            .collect();
        let list = match &self.notebooks {
            Loaded::Waiting => waiting_rows(3),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).h(px(240.))
            }
            Loaded::Ready(all) if all.is_empty() => div()
                .px(px(16.))
                .py(px(6.))
                .text_size(px(13.))
                .opacity(0.8)
                .child(cx.text("knowledge.notebooks.empty")),
            Loaded::Ready(_) => column().children(rows),
        };
        let new = side_button(
            "new-notebook",
            "add",
            cx.text("knowledge.notebooks.new"),
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| this.name(None, window, cx)))
        .named("new-notebook");
        let searched = self.search.read(cx).line(cx);
        side(cx)
            .child(side_head(cx.text("knowledge.name"), new))
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .pb(px(12.))
                        .child(place(
                            "search",
                            "search",
                            "knowledge.searchAll",
                            Place::Search(searched),
                            cx,
                        ))
                        .children(self.suggests.then(|| {
                            place(
                                "people",
                                "psychology",
                                "knowledge.people.contributions",
                                Place::People,
                                cx,
                            )
                        }))
                        .child(side_section(cx.text("knowledge.notebooks.heading")))
                        .child(list),
                ),
            )
    }

    fn draw_notebook(
        &self,
        notebook: &Summary,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_open = self.place == Place::Notebook(notebook.id.clone());
        let (view, known, id) = (cx.entity(), notebook.clone(), notebook.id.clone());
        let counts = cx.text_with(
            "knowledge.notebooks.counts",
            &[
                ("sources", notebook.source_count.into()),
                ("notes", notebook.note_count.into()),
            ],
        );
        side_row(SharedString::from(format!("notebook {id}")), is_open, cx)
            .h(px(46.))
            .child(
                symbol(if is_open {
                    "menu_book-fill"
                } else {
                    "menu_book"
                })
                .size(px(18.)),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(notebook.title.clone()))
                    .child(
                        div()
                            .text_size(px(12.))
                            .opacity(0.8)
                            .truncate()
                            .child(counts),
                    ),
            )
            .on_click(move |_, window, cx| {
                open(Place::Notebook(id.clone()).route(), window, cx);
            })
            .context_menu(move |menu, _, cx| {
                let (renamed, deleted) =
                    ((view.clone(), known.clone()), (view.clone(), known.clone()));
                menu.item(
                    menu_item("rename", "edit", cx.text("knowledge.rename")).on_click(
                        move |_, window, cx| {
                            let (view, known) = renamed.clone();
                            view.update(cx, |this, cx| this.name(Some(known), window, cx));
                        },
                    ),
                )
                .item(
                    menu_item("delete", "delete", cx.text("knowledge.notebooks.delete")).on_click(
                        move |_, window, cx| {
                            let (view, known) = deleted.clone();
                            view.update(cx, |this, cx| this.ask_to_delete(&known, window, cx));
                        },
                    ),
                )
            })
            .named(format!("notebook {}", notebook.title))
    }

    fn draw_main(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        match &self.place {
            Place::Search(_) => self.search.clone().into_any_element(),
            Place::People => {
                let people = self
                    .people
                    .get_or_insert_with(|| cx.new(|cx| People::new(window, cx)));
                people.clone().into_any_element()
            }
            Place::Notebook(id) => {
                let gone = matches!(&self.notebooks, Loaded::Ready(all)
                    if !all.iter().any(|one| &one.id == id));
                match &self.open {
                    // A new one is opened before the list has it.
                    Some(open) if !gone || open.read(cx).is_there() => {
                        open.clone().into_any_element()
                    }
                    _ => empty(
                        "menu_book",
                        cx.text("knowledge.gone"),
                        Some(cx.text("knowledge.notebooks.selectHint")),
                        cx,
                    )
                    .named("gone")
                    .into_any_element(),
                }
            }
        }
    }
}

impl Page for Knowledge {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let place = Place::of(route);
        window.close_all_dialogs(cx);
        match &place {
            Place::Search(line) => {
                let line = line.clone();
                self.search
                    .update(cx, |search, cx| search.show(line, window, cx));
            }
            Place::Notebook(id) => {
                let same = |open: &Entity<Notebook>| open.read(cx).id == *id;
                if !self.open.as_ref().is_some_and(same) {
                    let (id, knowledge) = (id.clone(), cx.entity());
                    self.open = Some(cx.new(|cx| Notebook::new(id, knowledge, window, cx)));
                }
            }
            Place::People => {}
        }
        self.place = place;
        cx.notify();
    }
}

impl Render for Knowledge {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let main = self.draw_main(window, cx);
        row()
            .size_full()
            .items_stretch()
            .bg(cx.paint().surface)
            .child(self.draw_side(cx))
            .child(div().flex_1().min_w_0().h_full().child(main))
    }
}

/// The words over a part of a page, and what they are about.
fn title(text: impl Into<SharedString>, about: Option<SharedString>, cx: &gpui::App) -> Div {
    column()
        .gap(px(2.))
        .child(ows_ui::parts::heading(text))
        .children(about.map(|about| quiet(about, cx)))
}

#[cfg(test)]
mod tests {
    /// Every text the code names is there, in both languages.
    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("adding.rs"),
                include_str!("cited.rs"),
                include_str!("lib.rs"),
                include_str!("notebook.rs"),
                include_str!("people.rs"),
                include_str!("search.rs"),
                include_str!("search/found.rs"),
            ],
            &["knowledge."],
        );
    }
}

//! Drive: the places on the left, the files of the one that is open, and the details of a file beside them. The
//! page's app is `modules/drive/client/Drive.tsx`. Like the page it reads the whole list of the person's files at
//! once and works out each place from it, so that a folder opens without waiting.

mod acts;
mod approve;
mod ask;
mod bar;
mod catalog;
mod choosing;
mod details;
mod disk;
mod file;
mod files;
mod form;
mod governance;
mod labels;
mod lacking;
mod listing;
mod members;
mod menus;
mod moving;
mod notify;
mod panel;
mod place;
mod publish;
mod query;
mod review;
mod share;
mod side;
mod transfers;

use ask::Asking;
use catalog::Catalog;
use details::{Details, Part, Told};
use file::File;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, Pixels, Render,
    ScrollStrategy, Subscription, Window, div, prelude::*, px,
};
use gpui_component::VirtualListScrollHandle;
use listing::{Asked, Found, Listing, Sort};
use ows_api::drive::{
    PolicyCreationGet, PolicyCreationGetInput, PolicyCreationGetOutput, StorageSummary,
    StorageSummaryInput, StorageSummaryOutput,
};
use ows_ui::{
    Answer, Calls, Entry, Loaded, Page, Paints, Route, Words, Workspace, open, page,
    parts::{column, row},
};
use place::{Also, Place};
use query::Query;
use std::{collections::HashMap, sync::Arc};
use transfers::{Over, State, Transfers, Way};

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "drive",
        name: "drive.name",
        icon: "hard_drive",
        module: "files",
        routes: place::ROUTES,
        pinned: true,
        admins: false,
        page: page!(Drive),
    }
}

/// How many files the home shows at first.
const HOME: usize = 14;
/// The list of files in what the client keeps, and the layout among its choices.
const KEPT: &str = "drive files";
const GRID: &str = "files as cards";

pub struct Drive {
    catalog: Loaded<Arc<Catalog>>,
    place: Place,
    /// The chips over the list, of every place but a search.
    filter: Query,
    sorts: HashMap<&'static str, Sort>,
    grid: bool,
    home: usize,
    found: Found,
    listing: Listing,
    rows: files::Rows,
    /// How wide the list was when it was last drawn, for the cards of a row.
    width: Pixels,
    scroll: VirtualListScrollHandle,
    choice: choosing::Choice,
    focus: FocusHandle,
    transfers: Entity<Transfers>,
    creation: Loaded<PolicyCreationGetOutput>,
    storage: Loaded<StorageSummaryOutput>,
    /// The details of a file beside the list, which follow the one that is chosen.
    details: Option<Entity<Details>>,
    /// Stands in place of the files where an address leads to nothing the person can open.
    asking: Option<Entity<Asking>>,
    /// The shared drives in the list on the left are shown.
    drives_shown: bool,
    /// Raised by each change made here. A list that was asked for before it is out of date, and another follows.
    turn: usize,
    /// A file that was just made or sent, to be chosen as soon as it is in the list.
    wanted: Option<String>,
    /// The shared drive that is open is to be managed as soon as it is in the list.
    managed: bool,
    /// The transfer whose file is to be chosen so.
    awaited: Option<usize>,
    _subscriptions: Vec<Subscription>,
}

impl Drive {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let transfers = cx.new(|_| Transfers::default());
        let _subscriptions = vec![
            cx.follow(&["files.", "drive.", "authorization."], Self::read),
            cx.observe(&transfers, |_, _, cx| cx.notify()),
            cx.subscribe_in(&transfers, window, Self::transferred),
        ];
        let mut this = Self {
            catalog: Loaded::Waiting,
            place: Place::Home,
            filter: Query::default(),
            sorts: HashMap::new(),
            grid: Workspace::of(cx).store.choice(GRID).unwrap_or(false),
            home: HOME,
            found: Found::default(),
            listing: Listing::default(),
            rows: files::Rows::default(),
            width: px(0.),
            scroll: VirtualListScrollHandle::new(),
            choice: choosing::Choice::default(),
            focus: cx.focus_handle(),
            transfers,
            creation: Loaded::Waiting,
            storage: Loaded::Waiting,
            details: None,
            asking: None,
            drives_shown: true,
            turn: 0,
            wanted: None,
            managed: false,
            awaited: None,
            _subscriptions,
        };
        this.read_kept(cx);
        this.read(cx);
        this
    }

    /// The list as it was last, for the moment until the workspace answers, and for when it does not.
    fn read_kept(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let (store, account) = (workspace.store.clone(), workspace.account());
        cx.work(
            move |_| store.answer::<Vec<File>>(&account, KEPT),
            |this, kept, cx| {
                if let (Some(files), None) = (kept, this.catalog.ready()) {
                    this.take(Ok(files), cx);
                }
            },
        );
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let (store, account) = (workspace.store.clone(), workspace.account());
        let turn = self.turn;
        cx.work(
            move |api| {
                let answer = api.get::<Vec<File>>("/workspace-api/files");
                if let Ok(files) = &answer {
                    store.keep(&account, KEPT, files);
                }
                answer
            },
            move |this, answer, cx| {
                if this.turn == turn {
                    this.take(answer, cx);
                }
            },
        );
        cx.read::<PolicyCreationGet>("", PolicyCreationGetInput {}, |this, answer, _| {
            this.creation.take(answer);
        });
        cx.read::<StorageSummary>("", StorageSummaryInput {}, |this, answer, _| {
            this.storage.take(answer);
        });
    }

    fn take(&mut self, answer: Answer<Vec<File>>, cx: &mut Context<Self>) {
        self.catalog
            .take(answer.map(|files| Arc::new(Catalog::new(files))));
        self.arrange(cx);
    }

    /// Changes the list here at once, before the workspace has. What it answers comes after.
    fn alter(&mut self, ids: &[String], change: impl Fn(&mut File), cx: &mut Context<Self>) {
        self.turn += 1;
        if let Some(catalog) = self.catalog.ready() {
            let mut files = catalog.all().to_vec();
            files
                .iter_mut()
                .filter(|file| ids.contains(&file.id))
                .for_each(change);
            self.catalog = Loaded::Ready(Arc::new(Catalog::new(files)));
            self.arrange(cx);
        }
    }

    fn transferred(
        &mut self,
        transfers: &Entity<Transfers>,
        over: &Over,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let transfers = transfers.read(cx);
        let Some(transfer) = transfers.get(over.id) else {
            return;
        };
        if transfer.job.way == Way::Up && transfer.state == State::Done {
            if self.awaited == Some(over.id) {
                self.wanted = transfer.made.file.clone();
            }
            // Of many the list is read once, and whenever the workspace tells of one.
            if transfers.going() == 0 {
                self.turn += 1;
                self.read(cx);
            }
        }
    }

    fn sort(&self) -> Sort {
        self.sorts
            .get(self.place.name())
            .copied()
            .unwrap_or_else(|| Sort::of(&self.place))
    }

    /// Works out what is shown anew, after the files, the place, a filter or the order changed.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        if let Some(catalog) = self.catalog.ready() {
            self.listing = listing::list(&Asked {
                catalog,
                place: &self.place,
                filter: &self.filter,
                sort: self.sort(),
                found: &self.found,
                clock: &Workspace::of(cx).clock,
                most: self.home,
            });
            self.choice.keep(&self.listing);
        }
        self.lay_out();
        if let Some(id) = &self.wanted
            && let Some(row) = self.rows.of(id)
        {
            self.choice.only(id);
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
            self.wanted = None;
        }
        cx.notify();
    }

    /// Shows the details of a file, or another part of those that are shown.
    fn inform(&mut self, file: &File, part: Part, window: &mut Window, cx: &mut Context<Self>) {
        let told = self.told(file, cx);
        let (file, drive) = (file.clone(), cx.entity().downgrade());
        self.details = Some(cx.new(|cx| Details::new(file, told, part, drive, window, cx)));
        cx.notify();
    }
    fn told(&self, file: &File, cx: &App) -> Told {
        let over = self.files().map(|files| files.path(file));
        let mut path: Vec<String> = over
            .into_iter()
            .flatten()
            .map(|folder| folder.name.clone())
            .collect();
        path.reverse();
        if file.drive_id.is_none() && !file.is_shared() {
            path.insert(0, cx.text("drive.page.files").to_string());
        }
        Told {
            location: if path.is_empty() {
                self.location_of(file, cx)
            } else {
                path.join(" / ").into()
            },
            owner: self.owner_of(file, cx),
        }
    }
    /// Asks for access in place of a folder that is not among the person's files, and opens the management of a shared
    /// drive an address asked for, once the list says which it is.
    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(files), Place::Folder(id)) = (self.files(), &self.place) else {
            self.asking = None;
            return;
        };
        let (found, id) = (files.get(id).cloned(), id.clone());
        match found {
            Some(folder) => {
                self.asking = None;
                if std::mem::take(&mut self.managed) && folder.is_drive() {
                    self.manage(&folder, window, cx);
                }
            }
            None if self
                .asking
                .as_ref()
                .is_none_or(|asking| asking.read(cx).id != id) =>
            {
                self.asking = Some(cx.new(|cx| Asking::new(id, window, cx)));
            }
            None => {}
        }
    }

    /// The details that are open go with the one file that is chosen, and take what the list has of it now.
    fn keep_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(details) = self.details.clone() else {
            return;
        };
        let (shown, part) = {
            let details = details.read(cx);
            (details.file.id.clone(), details.part)
        };
        let chosen = self.chosen();
        match chosen.as_slice() {
            [one] if one.id != shown => self.inform(&one.clone(), part, window, cx),
            _ => {
                let Some(file) = self.get(&shown).cloned() else {
                    // It was deleted, or is no longer shared.
                    if self.files().is_some() {
                        self.details = None;
                    }
                    return;
                };
                let told = self.told(&file, cx);
                details.update(cx, |details, cx| details.tell(file, told, cx));
            }
        }
    }

    fn files(&self) -> Option<&Catalog> {
        self.catalog.ready().map(Arc::as_ref)
    }
    fn get(&self, id: &str) -> Option<&File> {
        self.files()?.get(id)
    }
    /// The folder that is open: where a new file goes. None at the top of the person's own files.
    fn folder(&self) -> Option<&File> {
        match &self.place {
            Place::Folder(id) => self.get(id),
            _ => None,
        }
    }

    fn show(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        if self.place == place {
            return;
        }
        self.place = place;
        self.filter = Query::default();
        self.home = HOME;
        self.choice = choosing::Choice::default();
        self.scroll = VirtualListScrollHandle::new();
        self.focus.focus(window, cx);
        self.arrange(cx);
    }
}

impl Focusable for Drive {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Page for Drive {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let Some((place, also)) = Place::of(route) else {
            return;
        };
        self.show(place, window, cx);
        match also {
            Also::NewDrive => self.new_drive(window, cx),
            Also::Members => self.managed = true,
            Also::Nothing => {}
        }
    }
}

/// Goes to a place as a link does, so that the arrows of the bar lead back.
fn go(place: &Place, window: &mut Window, cx: &mut App) {
    open(place.route(), window, cx);
}

impl Render for Drive {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle(window, cx);
        self.keep_details(window, cx);
        row()
            .size_full()
            .items_stretch()
            .bg(cx.paint().surface)
            .child(self.draw_side(cx))
            .child(
                column()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(self.draw_head(cx))
                    .child(div().flex_1().min_h_0().child(self.draw_files(cx)))
                    .child(self.transfers.clone()),
            )
            .children(self.details.clone())
    }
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
                include_str!("acts.rs"),
                include_str!("approve.rs"),
                include_str!("ask.rs"),
                include_str!("bar.rs"),
                include_str!("details.rs"),
                include_str!("disk.rs"),
                include_str!("files.rs"),
                include_str!("governance.rs"),
                include_str!("labels.rs"),
                include_str!("lacking.rs"),
                include_str!("lib.rs"),
                include_str!("members.rs"),
                include_str!("menus.rs"),
                include_str!("moving.rs"),
                include_str!("notify.rs"),
                include_str!("panel.rs"),
                include_str!("place.rs"),
                include_str!("publish.rs"),
                include_str!("review.rs"),
                include_str!("share.rs"),
                include_str!("side.rs"),
            ],
            &["drive."],
        );
    }
}

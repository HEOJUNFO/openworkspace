//! Drive: the places on the left, the files of the one that is open, and the details of a file beside them. The
//! page's app is `modules/drive/client/Drive.tsx`. Like the page it reads the whole list of the person's files at
//! once and works out each place from it, so that a folder opens without waiting.

mod access;
mod activity;
mod acts;
mod advanced;
mod approve;
mod ask;
mod bar;
mod catalog;
mod choosing;
mod content;
mod convert;
mod details;
mod disk;
mod file;
mod files;
mod find;
mod governance;
mod labels;
mod lacking;
mod leaving;
mod listing;
mod members;
mod menus;
mod moving;
mod naming;
mod notify;
mod overview;
mod pages;
mod panel;
mod place;
mod preview;
mod publish;
mod query;
mod review;
mod settings;
mod share;
mod side;
mod templates;
mod transfers;
mod usage;

use activity::Activity;
use ask::Asking;
use catalog::Catalog;
use details::{Details, Part, Told};
use file::File;
use find::Finder;
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, Pixels, Render,
    ScrollStrategy, Subscription, Window, div, prelude::*, px,
};
use gpui_component::VirtualListScrollHandle;
use listing::{Asked, Found, Listing, Sort};
use overview::Overview;
use ows_api::drive::{
    LabelDefinitionList, LabelDefinitionListInput, PolicyCreationGet, PolicyCreationGetInput,
    PolicyCreationGetOutput, StorageSummary, StorageSummaryInput, StorageSummaryOutput,
    label_definition_list::Definition,
};
use ows_ui::{
    Answer, CallError, Calls, Entry, Loaded, Page, Paints, Route, Words, Workspace, open, page,
    parts::{column, row},
};
use place::{Also, Place};
use preview::Preview;
use query::Query;
use std::{collections::HashMap, sync::Arc};
use transfers::{Over, State, Transfers, Way};
use usage::Holding;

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
    /// What a search found beside the names here, and what kept it from looking.
    found: Found,
    problem: Option<CallError>,
    finder: Entity<Finder>,
    overview: Option<Entity<Overview>>,
    /// The labels of the organization a file can have.
    labels: Vec<Definition>,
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
    holding: Holding,
    /// What happened with the files, on the page of its own.
    activity: Option<Entity<Activity>>,
    /// Copies of the files that are being dragged, for when they leave the window.
    leaving: leaving::Leaving,
    /// The details of a file beside the list, which follow the one that is chosen.
    details: Option<Entity<Details>>,
    /// The file that is shown in place of the list.
    preview: Option<Entity<Preview>>,
    /// Where the person was when they opened it.
    before: Option<Place>,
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
    /// The file an address asked to share, until the list says where it lies.
    to_share: Option<String>,
    /// Where one types which of the shared drives to list.
    drive_name: Option<naming::Naming>,
    /// The file that was just sent, for which a copy to edit is offered as soon as it is in the list.
    offered: Option<String>,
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
            problem: None,
            finder: Finder::new(window, cx),
            overview: None,
            labels: vec![],
            listing: Listing::default(),
            rows: files::Rows::default(),
            width: px(0.),
            scroll: VirtualListScrollHandle::new(),
            choice: choosing::Choice::default(),
            focus: cx.focus_handle(),
            transfers,
            creation: Loaded::Waiting,
            storage: Loaded::Waiting,
            holding: Holding::default(),
            activity: None,
            leaving: leaving::Leaving::default(),
            details: None,
            preview: None,
            before: None,
            asking: None,
            drives_shown: true,
            turn: 0,
            wanted: None,
            managed: false,
            to_share: None,
            drive_name: None,
            offered: None,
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
        let input = LabelDefinitionListInput {
            include_archived: None,
        };
        cx.read::<LabelDefinitionList>("", input, |this, answer, _| {
            if let Ok(all) = answer {
                this.labels = all;
                this.labels.retain(|one| one.state == "active");
            }
        });
        cx.read::<StorageSummary>("", StorageSummaryInput {}, |this, answer, _| {
            this.storage.take(answer);
        });
        self.keep_holding(true, cx);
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
                self.offered = self.wanted.clone();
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
        let offered = self.offered.as_ref().and_then(|id| self.get(id)).cloned();
        if let Some(file) = offered {
            self.offered = None;
            self.offer_a_copy(&file, window, cx);
        }
        let id = match (&self.to_share, &self.place) {
            (Some(id), _) | (None, Place::Folder(id)) => id.clone(),
            (None, Place::Preview(seen)) => seen.id.clone(),
            _ => String::new(),
        };
        let Some(files) = self.files().filter(|_| !id.is_empty()) else {
            self.asking = None;
            return;
        };
        match files.get(&id).cloned() {
            Some(file) if self.to_share.is_some() => {
                (self.to_share, self.asking) = (None, None);
                self.share_where_it_lies(&file, window, cx);
            }
            Some(file) if matches!(self.place, Place::Preview(_)) => {
                self.asking = None;
                self.keep_preview(file, window, cx);
            }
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
                let lead = if self.to_share.is_some() {
                    // As for a folder that is not here: nothing of the place before stays around it.
                    self.show(Place::Folder(id.clone()), window, cx);
                    ["drive.share.notHere", "drive.share.notHereHint"]
                } else {
                    ["drive.askAccess.title", "drive.askAccess.hint"]
                };
                self.asking = Some(cx.new(|cx| Asking::new(id, lead, window, cx)));
            }
            None => {}
        }
    }

    /// Shows the file the place names, and tells the one that is shown what the list has of it now.
    fn keep_preview(&mut self, file: File, window: &mut Window, cx: &mut Context<Self>) {
        let Place::Preview(seen) = self.place.clone() else {
            return;
        };
        match self.preview.clone() {
            Some(preview) if preview.read(cx).seen == seen => {
                preview.update(cx, |preview, cx| preview.tell(file, cx));
            }
            _ => {
                let drive = cx.entity();
                self.preview = Some(cx.new(|cx| Preview::new(file, seen, drive, window, cx)));
            }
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
        let before = std::mem::replace(&mut self.place, place);
        self.preview = None;
        if !matches!(before, Place::Preview(_)) {
            self.before = self.files().is_some().then_some(before);
        }
        self.filter = Query::default();
        self.drive_name = self.name_drives(window, cx);
        self.home = HOME;
        self.choice = choosing::Choice::default();
        self.scroll = VirtualListScrollHandle::new();
        self.focus.focus(window, cx);
        let words = match &self.place {
            Place::Search(query) => Some((query.line_of_words(), query.words.join(" "))),
            _ => None,
        };
        let (line, question) = words.unwrap_or_default();
        self.finder
            .update(cx, |finder, cx| finder.tell(line, window, cx));
        self.overview = match self.overview.take().filter(|_| !question.is_empty()) {
            Some(overview) => {
                overview.update(cx, |overview, cx| overview.tell(question, cx));
                Some(overview)
            }
            None if question.is_empty() => None,
            None => {
                let drive = cx.entity();
                Some(cx.new(|cx| Overview::new(drive, question, cx)))
            }
        };
        self.activity = (self.place == Place::Activity).then(|| {
            let drive = cx.entity().downgrade();
            cx.new(|cx| Activity::new(drive, cx))
        });
        self.look_for(cx);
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
        let shared = match &also {
            Also::Share(id) => Some(id.clone()),
            _ => None,
        };
        // What stands in place of a file that is not here says it in other words than for a folder.
        if self.to_share != shared {
            (self.to_share, self.asking) = (shared, None);
            cx.notify();
        }
        // Where that file lies is known once the list is there: `settle` goes there.
        if matches!(also, Also::Share(_)) {
            return;
        }
        self.show(place, window, cx);
        match also {
            Also::NewDrive => self.new_drive(window, cx),
            Also::Members => self.managed = true,
            Also::Share(_) | Also::Nothing => {}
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
        self.keep_holding(false, cx);
        self.keep_details(window, cx);
        let preview = self.preview.clone().filter(|_| self.asking.is_none());
        let list = preview.is_none();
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
                    .children(preview.map(|preview| div().flex_1().min_h_0().child(preview)))
                    .when(list, |main| {
                        main.child(self.draw_head(cx))
                            .child(div().flex_1().min_h_0().child(match &self.activity {
                                Some(activity) => activity.clone().into_any_element(),
                                None => self.draw_files(cx),
                            }))
                    })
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
                include_str!("activity.rs"),
                include_str!("acts.rs"),
                include_str!("advanced.rs"),
                include_str!("approve.rs"),
                include_str!("approve/attached.rs"),
                include_str!("approve/who.rs"),
                include_str!("ask.rs"),
                include_str!("bar.rs"),
                include_str!("content.rs"),
                include_str!("convert.rs"),
                include_str!("details.rs"),
                include_str!("disk.rs"),
                include_str!("files.rs"),
                include_str!("find.rs"),
                include_str!("governance.rs"),
                include_str!("labels.rs"),
                include_str!("lacking.rs"),
                include_str!("lib.rs"),
                include_str!("members.rs"),
                include_str!("leaving.rs"),
                include_str!("menus.rs"),
                include_str!("moving.rs"),
                include_str!("naming.rs"),
                include_str!("notify.rs"),
                include_str!("overview.rs"),
                include_str!("pages.rs"),
                include_str!("panel.rs"),
                include_str!("place.rs"),
                include_str!("preview.rs"),
                include_str!("publish.rs"),
                include_str!("review.rs"),
                include_str!("review/approval.rs"),
                include_str!("settings.rs"),
                include_str!("share.rs"),
                include_str!("share/adding.rs"),
                include_str!("share/general.rs"),
                include_str!("share/people.rs"),
                include_str!("share/settings.rs"),
                include_str!("side.rs"),
                include_str!("templates.rs"),
                include_str!("usage.rs"),
            ],
            &["drive."],
        );
    }
}

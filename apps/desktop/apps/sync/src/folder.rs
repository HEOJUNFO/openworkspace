//! The synced folder of whoever is signed in. It lives as long as the workspace is open, whatever is on the screen.

use crate::view::SyncFolder;
use futures_channel::mpsc;
use futures_util::StreamExt;
use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use ows_client::Store;
use ows_sync::{
    disk::Disk,
    drive::Drive,
    engine::Words,
    files::Files,
    folder::Unfit,
    remote::{Id, Remote},
    report::Answer,
    run::{Setting, Shown, Sync},
};
use ows_ui::{
    News, SettingsPart, Words as _, Workspace,
    setup::{self, Place, SetupPart},
    work::apart,
};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// The folder's name on the computer, in every language: it is the workspace's own.
const NAME: &str = "Open Workspace";

/// What the synced folder works with. The client uses the computer's disk and the workspace; a tour brings its own.
#[derive(Clone)]
pub struct Means {
    /// Where the application keeps what it knows about the folder.
    pub data: PathBuf,
    /// Where the folder is made, where the person names no other place.
    pub place: PathBuf,
    pub files: Arc<dyn Files>,
    pub remote: Arc<dyn Remote>,
    /// What is picked where the system would ask for a folder.
    pub picked: Option<PathBuf>,
}
impl Global for Means {}

impl Means {
    fn of(cx: &App) -> Self {
        if let Some(means) = cx.try_global::<Self>() {
            return means.clone();
        }
        let workspace = Workspace::of(cx);
        let account = Sha256::digest(workspace.account());
        let account: String = account[..16].iter().map(|b| format!("{b:02x}")).collect();
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
        Self {
            data: Store::folder().join("sync").join(account),
            place: home.map(PathBuf::from).unwrap_or_default(),
            files: Arc::new(Disk::default()),
            remote: Arc::new(Drive::new(workspace.api.clone())),
            picked: None,
        }
    }
}

/// How far the folder is.
pub enum Stands {
    /// What was synced before is being opened.
    Opening,
    /// Nothing is synced on this computer.
    Off,
    On(Sync, Box<Shown>),
    /// There is a folder, and it could not be opened.
    Failed(Unfit),
    /// It is being ended.
    Ending,
}

pub struct Folder {
    /// Whose it is.
    account: String,
    pub means: Means,
    pub stands: Stands,
    changed: mpsc::UnboundedSender<()>,
    _hub: Subscription,
}

struct Current(Entity<Folder>);
impl Global for Current {}

/// Goes on with the synced folder of whoever signs in, and ends it when they leave, and adds the settings' page and the line of
/// the page for a new computer. The client calls it once, when it starts.
pub fn begin(cx: &mut App) {
    let part = SettingsPart {
        id: "sync",
        name: "sync.name",
        icon: "cloud_sync",
        module: "drive",
        view: |window, cx| cx.new(|cx| SyncFolder::new(window, cx)).into(),
    };
    part.add(cx);
    SetupPart {
        id: "sync",
        name: "sync.name",
        lead: "sync.setup.lead",
        icon: "cloud_sync",
        module: "drive",
        stands: |cx| match Folder::of(cx).read(cx).stands {
            Stands::On(..) | Stands::Failed(_) => setup::Stands::Done,
            _ => setup::Stands::Waiting,
        },
        place: Place::Here(|window, cx| cx.new(|cx| SyncFolder::new(window, cx)).into()),
    }
    .add(cx);
    cx.observe_global::<Workspace>(|cx| match Workspace::try_of(cx) {
        Some(_) => drop(Folder::of(cx)),
        None if cx.has_global::<Current>() => {
            cx.remove_global::<Current>();
        }
        None => {}
    })
    .detach();
}

impl Folder {
    /// The one of whoever is signed in now.
    pub fn of(cx: &mut App) -> Entity<Self> {
        let account = Workspace::of(cx).account();
        if let Some(Current(folder)) = cx.try_global::<Current>()
            && folder.read(cx).account == account
        {
            return folder.clone();
        }
        let folder = cx.new(|cx| Self::new(account, cx));
        cx.set_global(Current(folder.clone()));
        folder
    }

    fn new(account: String, cx: &mut Context<Self>) -> Self {
        let (changed, mut heard) = mpsc::unbounded();
        cx.spawn(async move |folder, cx| {
            while let Some(()) = heard.next().await {
                let told = folder.update(cx, |folder: &mut Self, cx| {
                    if let Stands::On(sync, shown) = &mut folder.stands {
                        **shown = sync.shown();
                        cx.notify();
                    }
                });
                if told.is_err() {
                    return;
                }
            }
        })
        .detach();
        let hub = Workspace::hub(cx);
        let mut this = Self {
            account,
            means: Means::of(cx),
            stands: Stands::Opening,
            changed,
            _hub: cx.subscribe(&hub, |this, _, news: &News, _| this.hear(news)),
        };
        this.open(cx);
        this
    }

    fn hear(&self, news: &News) {
        let Stands::On(sync, _) = &self.stands else {
            return;
        };
        match news {
            News::Event(event) => sync.hear(event),
            News::Reread | News::Online(true) => sync.changed_there(None),
            _ => {}
        }
    }

    fn setting(&self, cx: &App) -> Setting {
        let name = Workspace::of(cx).me.user.name.clone();
        let words = |id| {
            // The day is put in when it happens.
            let given = [("name", name.as_str().into()), ("date", "{date}".into())];
            format!(" ({})", cx.text_with(id, &given))
        };
        Setting {
            files: self.means.files.clone(),
            remote: self.means.remote.clone(),
            data: self.means.data.clone(),
            words: Words {
                my_files: cx.text("sync.myFiles").to_string(),
                conflict: words("sync.copy.conflict"),
                copy: words("sync.copy.own"),
            },
        }
    }
    fn tell(&self) -> impl Fn() + Send + 'static {
        let changed = self.changed.clone();
        move || drop(changed.unbounded_send(()))
    }

    /// Goes on with what was synced before.
    pub fn open(&mut self, cx: &mut Context<Self>) {
        self.stands = Stands::Opening;
        let (setting, tell) = (self.setting(cx), self.tell());
        self.then(
            move || setting.open(tell),
            cx,
            |this, opened| {
                this.stands = match opened {
                    Ok(Some(sync)) => Stands::on(sync),
                    Ok(None) => Stands::Off,
                    Err(unfit) => Stands::Failed(unfit),
                }
            },
        );
    }

    /// The folder where one would be made in `place`.
    pub fn at(place: &Path) -> PathBuf {
        if place.file_name().is_some_and(|name| name == NAME) {
            place.to_owned()
        } else {
            place.join(NAME)
        }
    }

    /// Makes the synced folder and begins. `then` hears why it could not be.
    pub fn found(
        &mut self,
        folder: PathBuf,
        places: Vec<Id>,
        merge: bool,
        cx: &mut Context<Self>,
        then: impl FnOnce(Option<Unfit>, &mut Context<Self>) + 'static,
    ) {
        let (setting, tell) = (self.setting(cx), self.tell());
        let begin = move || setting.begin(&folder, &places, merge, tell);
        let begun = apart(begin);
        cx.spawn(async move |this, cx| {
            let Ok(begun) = begun.await else { return };
            let _ = this.update(cx, |this, cx| {
                let unfit = match begun {
                    Ok(sync) => {
                        this.stands = Stands::on(sync);
                        None
                    }
                    Err(unfit) => Some(unfit),
                };
                then(unfit, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Ends syncing. The files stay on this computer as ordinary ones.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if let Stands::On(sync, _) = std::mem::replace(&mut self.stands, Stands::Ending) {
            self.then(move || sync.stop(), cx, |this, _| this.stands = Stands::Off);
        }
    }

    pub fn answer(&self, answer: Answer) {
        if let Stands::On(sync, _) = &self.stands {
            sync.answer(answer);
        }
    }

    /// Work on a thread of its own, and what follows from it.
    fn then<T: Send + 'static>(
        &mut self,
        work: impl FnOnce() -> T + Send + 'static,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, T) + 'static,
    ) {
        let done = apart(work);
        cx.spawn(async move |this, cx| {
            if let Ok(done) = done.await {
                let _ = this.update(cx, |this, cx| {
                    then(this, done);
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }
}

impl Stands {
    fn on(sync: Sync) -> Self {
        let shown = Box::new(sync.shown());
        Self::On(sync, shown)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // What is on its way comes to its end first, which the window does not wait for.
        if let Stands::On(sync, _) = std::mem::replace(&mut self.stands, Stands::Ending) {
            drop(apart(move || drop(sync)));
        }
    }
}

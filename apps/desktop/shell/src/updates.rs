//! Updates as the person meets them: a newer client arrives by itself, the bar says that it is there, and it takes the
//! place of the old one when the person restarts. Nothing asks in between.

use gpui::{App, Context, Entity, EventEmitter, Global, Task, Window, prelude::*};
use ows_client::{Client, Store};
use ows_computer::{
    Installed,
    update::{self, Failed, Next, Update},
};
use ows_ui::{Workspace, work};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

/// Soon after the start, when the first screens are there, and then as often as a release can matter.
const FIRST: Duration = Duration::from_secs(20);
const AGAIN: Duration = Duration::from_secs(4 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// This client takes no updates: it was started from its source, or built without a key.
    Never,
    Current,
    Looking,
    Fetching {
        version: String,
        /// In hundredths.
        part: u64,
    },
    /// It waits for a restart.
    Ready {
        version: String,
        package: PathBuf,
    },
    /// The system's package manager puts it in place, or the person does.
    ByHand {
        version: String,
    },
    /// The text's id.
    Failed(&'static str),
}

pub struct Updates {
    pub state: State,
    installed: Option<Installed>,
    looking: Option<Task<()>>,
    _clock: Task<()>,
}
impl EventEmitter<()> for Updates {}

struct Here(Entity<Updates>);
impl Global for Here {}

impl Updates {
    /// The one of this client. It lives as long as the client does, whoever is signed in.
    pub fn of(cx: &mut App) -> Entity<Self> {
        if let Some(here) = cx.try_global::<Here>() {
            return here.0.clone();
        }
        let updates = cx.new(|cx| Self::new(Installed::here(), cx));
        cx.set_global(Here(updates.clone()));
        updates
    }

    fn new(installed: Option<Installed>, cx: &mut Context<Self>) -> Self {
        let takes = installed.as_ref().is_some_and(update::takes);
        let _clock = cx.spawn(async move |this, cx| {
            if !takes {
                return;
            }
            let mut wait = FIRST;
            loop {
                cx.background_executor().timer(wait).await;
                wait = AGAIN;
                if this.update(cx, |this, cx| this.look(cx)).is_err() {
                    break;
                }
            }
        });
        Self {
            state: if takes { State::Current } else { State::Never },
            installed: installed.filter(|_| takes),
            looking: None,
            _clock,
        }
    }

    /// Asks the workspace that is open for a newer client, and fetches it.
    pub fn look(&mut self, cx: &mut Context<Self>) {
        let (Some(installed), Some(workspace)) = (self.installed.clone(), Workspace::try_of(cx))
        else {
            return;
        };
        if matches!(
            self.state,
            State::Looking | State::Fetching { .. } | State::Ready { .. }
        ) {
            return;
        }
        let address = workspace.api.address().clone();
        self.state = State::Looking;
        cx.notify();
        self.looking = Some(cx.spawn(async move |this, cx| {
            let client = Client::default();
            let (asked, at, here) = (client.clone(), address.clone(), installed.clone());
            let found = work::aside(move || {
                let found = update::find(&asked, &at, &here);
                if matches!(found, Ok(None)) {
                    update::tidy(&Store::folder());
                }
                found
            })
            .await;
            let update = match found.unwrap_or(Err(Failed::Stopped)) {
                Ok(Some(update)) => update,
                Ok(None) => return drop(this.update(cx, |this, cx| this.be(State::Current, cx))),
                Err(error) => return drop(this.update(cx, |this, cx| this.fail(&error, cx))),
            };
            let version = update.version.to_string();
            if !update::replaces(&installed) {
                return drop(this.update(cx, |this, cx| this.be(State::ByHand { version }, cx)));
            }
            this.update(cx, |this, cx| this.fetch(client, address, update, cx))
                .ok();
        }));
    }

    fn fetch(
        &mut self,
        client: Client,
        address: ows_client::Address,
        update: Update,
        cx: &mut Context<Self>,
    ) {
        let version = update.version.to_string();
        self.be(
            State::Fetching {
                version: version.clone(),
                part: 0,
            },
            cx,
        );
        let (had, size) = (Arc::new(AtomicU64::new(0)), update.size.max(1));
        let count = had.clone();
        let mut fetched = work::apart(move || {
            update::fetch(&client, &address, &update, &Store::folder(), |bytes| {
                count.store(bytes, Ordering::Relaxed);
                true
            })
        });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let package = loop {
                if let Ok(Some(done)) = fetched.try_recv() {
                    break done;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let part = had.load(Ordering::Relaxed) * 100 / size;
                let state = State::Fetching {
                    version: version.clone(),
                    part,
                };
                if this.update(cx, |this, cx| this.be(state, cx)).is_err() {
                    return;
                }
            };
            let _ = this.update(cx, |this, cx| match package {
                Ok(package) => this.be(State::Ready { version, package }, cx),
                Err(error) => this.fail(&error, cx),
            });
        }));
    }

    /// Puts the new client in its place and starts it. The old one goes on where that cannot be done.
    pub fn restart(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(installed), State::Ready { package, .. }) = (self.installed.clone(), &self.state)
        else {
            return;
        };
        let package = package.clone();
        let done = work::apart(move || update::install(&package, &installed));
        self.be(State::Looking, cx);
        cx.spawn_in(window, async move |this, cx| {
            let next = done.await.unwrap_or(Err(Failed::Stopped));
            let _ = this.update(cx, |this, cx| match next {
                Ok(Next::Restart(at)) => {
                    cx.set_restart_path(at);
                    cx.restart();
                }
                Ok(Next::End) => cx.quit(),
                Err(error) => this.fail(&error, cx),
            });
        })
        .detach();
    }

    fn be(&mut self, state: State, cx: &mut Context<Self>) {
        if self.state != state {
            self.state = state;
            cx.notify();
        }
    }

    fn fail(&mut self, error: &Failed, cx: &mut Context<Self>) {
        eprintln!("An update could not be taken: {error:?}");
        let text = match error {
            Failed::Call(_) => "shell.update.unreachable",
            Failed::Altered => "shell.update.altered",
            Failed::Shared => "shell.update.shared",
            Failed::Computer(_) | Failed::Stopped => "shell.update.failed",
        };
        self.be(State::Failed(text), cx);
    }

    /// For the pictures: no test runs as an installed client.
    #[cfg(feature = "testing")]
    pub fn pretend(state: State, cx: &mut App) {
        Self::of(cx).update(cx, |this, cx| this.be(state, cx));
    }
}

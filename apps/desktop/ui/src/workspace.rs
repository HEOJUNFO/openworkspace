//! What every app gets from the shell: the workspace as the person who is signed in, what changes in it, their
//! language and clock, and the way to other places.

use crate::{
    route::Route,
    texts::{Given, Language},
    when::Clock,
    work,
};
use futures_channel::mpsc;
use futures_util::StreamExt;
use gpui::{
    AnyView, App, AppContext, Context, Entity, EntityId, EventEmitter, Global, SharedString,
    Subscription, Window,
};
use ows_api::Capability;
use ows_client::{
    Api, CallError, Store,
    api::Answer,
    live::{self, Channel, Event, Live},
};
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Mutex,
    time::Duration,
};

/// Who is signed in, and where: the principal of `GET /workspace-api/session`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Me {
    pub user: Account,
    pub scopes: Vec<String>,
    pub workspace: Option<Organization>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub picture: Option<String>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub role: String,
}

impl Me {
    /// Whether they administer the organization, for what the interface offers. The server decides.
    pub fn administers(&self) -> bool {
        let role = self
            .workspace
            .as_ref()
            .map(|workspace| workspace.role.as_str());
        matches!(role, Some("owner" | "admin")) || self.scopes.iter().any(|scope| scope == "admin")
    }
}

/// What happens in the workspace while the client is open.
#[derive(Clone, Debug)]
pub enum News {
    /// A change the person may read, as it was committed.
    Event(Rc<Event>),
    /// Something may have been missed: what is shown is read again.
    Reread,
    /// The connection came or went.
    Online(bool),
    /// The session ended.
    SignedOut,
}

/// Where the news is told. An app subscribes to it: `cx.subscribe(&Workspace::hub(cx), …)`.
pub struct Hub {
    pub online: bool,
    /// How often the connection came back.
    pub(crate) returns: usize,
    _channel: Option<Channel>,
}
impl EventEmitter<News> for Hub {}

type Open = Rc<dyn Fn(Route, &mut Window, &mut App)>;

/// What a workspace is opened with.
pub struct Here {
    pub api: Api,
    pub store: Store,
    pub me: Me,
    pub clock: Clock,
    pub modules: HashSet<String>,
    pub portraits: bool,
}

/// The workspace the client is connected to. There is one while the shell is open.
pub struct Workspace {
    pub api: Api,
    pub store: Store,
    pub me: Me,
    pub clock: Clock,
    /// The modules that are on in the organization, by their ids.
    pub modules: HashSet<String>,
    /// Whether people without a picture have a portrait. The organization may choose letters instead.
    pub portraits: bool,
    /// Where the person was in the app they left last, for an app that can say something about it.
    pub left: Option<Route>,
    hub: Entity<Hub>,
    open: Open,
    /// Which views have read what: only the first time does a kept answer come before the new one.
    shown: HashSet<(EntityId, String)>,
    /// The pictures that could not be had, and after which return of the connection they were last asked for.
    pub(crate) missing: HashMap<SharedString, usize>,
}
impl Global for Workspace {}

impl Workspace {
    pub fn begin(here: Here, open: impl Fn(Route, &mut Window, &mut App) + 'static, cx: &mut App) {
        let Here {
            api,
            store,
            me,
            clock,
            modules,
            portraits,
        } = here;
        crate::apart::close_all(cx);
        let (tell, mut heard) = mpsc::unbounded();
        let channel = live::listen(api.clone(), move |live| tell.unbounded_send(live).is_ok());
        let hub = cx.new(|cx: &mut Context<Hub>| {
            cx.spawn(async move |hub, cx| {
                while let Some(live) = heard.next().await {
                    let told = hub.update(cx, |hub, cx| {
                        let online = !matches!(live, Live::Lost);
                        if hub.online != online {
                            hub.online = online;
                            hub.returns += usize::from(online);
                            cx.emit(News::Online(online));
                            cx.notify();
                        }
                        match live {
                            Live::Event(event) => cx.emit(News::Event(Rc::from(*event))),
                            Live::Reset | Live::Connected { resumed: false } => {
                                cx.emit(News::Reread)
                            }
                            Live::Refused => cx.emit(News::SignedOut),
                            Live::Lost | Live::Connected { resumed: true } => {}
                        }
                    });
                    if told.is_err() {
                        break;
                    }
                }
            })
            .detach();
            Hub {
                online: true,
                returns: 0,
                _channel: Some(channel),
            }
        });
        cx.set_global(Self {
            api,
            store,
            me,
            clock,
            modules,
            portraits,
            left: None,
            hub,
            open: Rc::new(open),
            shown: HashSet::new(),
            missing: HashMap::new(),
        });
    }

    /// Changes the language everything is drawn in, and the server answers in.
    pub fn speak(language: Language, cx: &mut App) {
        speak(language, cx);
        let workspace = cx.global_mut::<Self>();
        workspace.clock.language = language;
        workspace.api = workspace.api.speaking(language.tag());
        cx.refresh_windows();
    }

    /// Leaves the workspace: the live channel ends with it.
    pub fn end(cx: &mut App) {
        crate::apart::close_all(cx);
        if cx.has_global::<Self>() {
            cx.remove_global::<Self>();
        }
    }

    pub fn of(cx: &App) -> &Self {
        cx.global::<Self>()
    }
    pub fn try_of(cx: &App) -> Option<&Self> {
        cx.try_global::<Self>()
    }
    /// Said by the shell when another app is opened.
    pub fn leave(route: Route, cx: &mut App) {
        cx.global_mut::<Self>().left = Some(route);
    }
    pub fn hub(cx: &App) -> Entity<Hub> {
        Self::of(cx).hub.clone()
    }

    /// Whose answers these are in the store.
    pub fn account(&self) -> String {
        let organization = self
            .me
            .workspace
            .as_ref()
            .map_or("", |workspace| &workspace.id);
        format!("{} {} {organization}", self.api.address(), self.me.user.id)
    }
    pub fn has(&self, module: &str) -> bool {
        self.modules.contains(module)
    }
}

/// Opens a place of the workspace: in the client where it has that place, and in the browser otherwise.
pub fn open(route: Route, window: &mut Window, cx: &mut App) {
    if crate::apart::takes(&route, window, cx) {
        return;
    }
    if let Some(open) = Workspace::try_of(cx).map(|workspace| workspace.open.clone()) {
        open(route, window, cx);
    }
}

/// Opens a link from a message, a file or the server: a place of the workspace, or the browser.
pub fn open_link(link: &str, window: &mut Window, cx: &mut App) {
    let address = Workspace::of(cx).api.address().to_string();
    if let Some(route) = Route::parse(link, &address) {
        return open(route, window, cx);
    }
    if let Some(path) = link.strip_prefix('/') {
        browse(&format!("{address}/{path}"), cx);
    } else if ["https://", "http://", "mailto:"]
        .iter()
        .any(|scheme| link.starts_with(scheme))
    {
        browse(link, cx);
    }
}

/// The page's own form of a place, in the person's browser, where they are signed in already.
pub fn open_in_browser(route: &Route, cx: &App) {
    browse(&format!("{}/{route}", Workspace::of(cx).api.address()), cx);
}

/// Hands an address to the system. The tour, which has no browser, hears it.
fn browse(address: &str, cx: &App) {
    #[cfg(feature = "testing")]
    crate::tour::heard(address);
    cx.open_url(address);
}

/// An app of the client. The shell makes its page once, when it is first opened, and keeps it.
pub struct Entry {
    /// The app's name in the page's addresses, and in the client's own ids.
    pub id: &'static str,
    /// The text id of its name.
    pub name: &'static str,
    /// Its icon, by its name in `icons/`. The one with `-fill` shows that the app is open.
    pub icon: &'static str,
    /// The module of the workspace it belongs to. The app is there where the module is on.
    pub module: &'static str,
    /// The first parts of the routes it takes: `chat` for `#/chat/…`.
    pub routes: &'static [&'static str],
    /// Whether it stands in the rail, or in "All apps" alone.
    pub pinned: bool,
    /// Whether only administrators have it.
    pub admins: bool,
    pub page: fn(&mut Window, &mut App) -> Box<dyn Opened>,
}

/// A page of the client's settings that an app brings: what is about this computer and that app.
#[derive(Clone)]
pub struct SettingsPart {
    pub id: &'static str,
    /// The text id of its name.
    pub name: &'static str,
    pub icon: &'static str,
    /// The module of the workspace it belongs to.
    pub module: &'static str,
    pub view: fn(&mut Window, &mut App) -> AnyView,
}

#[derive(Default)]
struct SettingsParts(Vec<SettingsPart>);
impl Global for SettingsParts {}

impl SettingsPart {
    /// Adds the page after the client's own. Once, when the client starts.
    pub fn add(self, cx: &mut App) {
        cx.default_global::<SettingsParts>().0.push(self);
    }
    /// The ones of the modules that are on.
    pub fn all(cx: &App) -> Vec<Self> {
        let workspace = Workspace::of(cx);
        let parts = cx.try_global::<SettingsParts>();
        let parts = parts.into_iter().flat_map(|parts| &parts.0);
        let parts = parts.filter(|part| workspace.has(part.module));
        parts.cloned().collect()
    }
}

/// An app's page. `go` is told where to go: at first, and whenever a link leads into the app.
pub trait Page: gpui::Render + 'static {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>);
    /// What waits for the person in the app, for its mark in the rail.
    fn waiting(&self, _cx: &App) -> usize {
        0
    }
    /// What it shows now, for the title of a window that shows nothing else.
    fn title(&self, _cx: &App) -> Option<SharedString> {
        None
    }
    /// The person came to the app, or went elsewhere in the workspace. The page is kept either way.
    fn shown(&mut self, _shown: bool, _window: &mut Window, _cx: &mut Context<Self>) {}
}

pub trait Opened {
    fn view(&self) -> AnyView;
    fn go(&self, route: &Route, window: &mut Window, cx: &mut App);
    fn waiting(&self, cx: &App) -> usize;
    fn title(&self, cx: &App) -> Option<SharedString>;
    fn shown(&self, shown: bool, window: &mut Window, cx: &mut App);
}
impl<P: Page> Opened for Entity<P> {
    fn view(&self) -> AnyView {
        self.clone().into()
    }
    fn go(&self, route: &Route, window: &mut Window, cx: &mut App) {
        self.update(cx, |page, cx| page.go(route, window, cx));
    }
    fn waiting(&self, cx: &App) -> usize {
        self.read(cx).waiting(cx)
    }
    fn title(&self, cx: &App) -> Option<SharedString> {
        self.read(cx).title(cx)
    }
    fn shown(&self, shown: bool, window: &mut Window, cx: &mut App) {
        self.update(cx, |page, cx| page.shown(shown, window, cx));
    }
}

/// Makes a view that is there whichever app is open.
pub type Over = fn(&mut Window, &mut App) -> AnyView;
static OVER: Mutex<Vec<Over>> = Mutex::new(vec![]);

/// Puts a view at the foot of the window, under whichever app is open: for what goes on while the person is
/// elsewhere, such as a call. The shell makes it once for each workspace that is opened. It takes the height it needs,
/// or none, and what it places absolutely stands over the content.
pub fn over(view: Over) {
    let mut all = OVER.lock().unwrap();
    if !all.iter().any(|known| std::ptr::fn_addr_eq(*known, view)) {
        all.push(view);
    }
}
/// The views of `over`, for the shell.
pub fn overs() -> Vec<Over> {
    OVER.lock().unwrap().clone()
}

/// `Entry::page` for a page that is made with `new(window, cx)`.
#[macro_export]
macro_rules! page {
    ($page:ty) => {
        |window, cx| Box::new(gpui::AppContext::new(cx, |cx| <$page>::new(window, cx)))
    };
}

/// Something that is read from the workspace.
#[derive(Clone, Debug, Default)]
pub enum Loaded<T> {
    #[default]
    Waiting,
    Ready(T),
    Failed(CallError),
}
impl<T> Loaded<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Self::Ready(value) => Some(value),
            _ => None,
        }
    }
    pub fn ready_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Ready(value) => Some(value),
            _ => None,
        }
    }
    /// Takes an answer. A failure does not wipe out what is shown already.
    pub fn take(&mut self, answer: Answer<T>) {
        match answer {
            Ok(value) => *self = Self::Ready(value),
            Err(error) if self.ready().is_none() => *self = Self::Failed(error),
            Err(_) => {}
        }
    }
}

/// Calls to the workspace from a view. Each comes back on the main thread, and not at all once the view is gone.
pub trait Calls<V: 'static> {
    fn call<C: Capability>(
        &mut self,
        input: C::Input,
        then: impl FnOnce(&mut V, Answer<C::Output>, &mut Context<V>) + 'static,
    );
    /// The same, with the window for what the answer opens or focuses.
    fn call_in<C: Capability>(
        &mut self,
        window: &Window,
        input: C::Input,
        then: impl FnOnce(&mut V, Answer<C::Output>, &mut Window, &mut Context<V>) + 'static,
    );
    /// Shows the last answer at once, and the new one when it comes: `then` may be called twice. When the view reads
    /// the same again, only the new one comes. `name` names the answer in the store, with whatever tells it from
    /// others of the capability.
    fn read<C: Capability>(
        &mut self,
        name: &str,
        input: C::Input,
        then: impl FnMut(&mut V, Answer<C::Output>, &mut Context<V>) + 'static,
    ) where
        C::Output: Serialize;
    /// Reads again when something changed: `again` is called once for a burst of events whose kinds begin with one of
    /// `kinds`, and whenever something may have been missed. It lasts as long as what it answers is kept.
    fn follow(
        &mut self,
        kinds: &'static [&'static str],
        again: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Subscription;
    /// Whether the person can use a capability at this moment. One that asks a model can be there and yet have none to
    /// ask, and is then not offered.
    fn usable(
        &mut self,
        id: &'static str,
        then: impl FnOnce(&mut V, bool, &mut Context<V>) + 'static,
    );
    /// Any blocking work with the workspace, such as several calls in a row or a file.
    fn work<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(Api) -> T + Send + 'static,
        then: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    );
    /// The same, with the window for what the answer opens or says.
    fn work_in<T: Send + 'static>(
        &mut self,
        window: &Window,
        work: impl FnOnce(Api) -> T + Send + 'static,
        then: impl FnOnce(&mut V, T, &mut Window, &mut Context<V>) + 'static,
    );
}

impl<V: 'static> Calls<V> for Context<'_, V> {
    fn call<C: Capability>(
        &mut self,
        input: C::Input,
        then: impl FnOnce(&mut V, Answer<C::Output>, &mut Context<V>) + 'static,
    ) {
        self.work(
            move |api| api.call::<C>(&input),
            move |view, answer, cx| {
                heed(&answer, cx);
                then(view, answer, cx);
            },
        );
    }

    fn call_in<C: Capability>(
        &mut self,
        window: &Window,
        input: C::Input,
        then: impl FnOnce(&mut V, Answer<C::Output>, &mut Window, &mut Context<V>) + 'static,
    ) {
        self.work_in(
            window,
            move |api| api.call::<C>(&input),
            move |view, answer, window, cx| {
                heed(&answer, cx);
                then(view, answer, window, cx);
            },
        );
    }

    fn read<C: Capability>(
        &mut self,
        name: &str,
        input: C::Input,
        mut then: impl FnMut(&mut V, Answer<C::Output>, &mut Context<V>) + 'static,
    ) where
        C::Output: Serialize,
    {
        let workspace = Workspace::of(self);
        let (api, store, account) = (
            workspace.api.clone(),
            workspace.store.clone(),
            workspace.account(),
        );
        let name = format!("{} {name}", C::ID);
        let view = self.entity_id();
        let first = self
            .global_mut::<Workspace>()
            .shown
            .insert((view, name.clone()));
        let (send, mut answers) = mpsc::unbounded();
        let done = work::aside(move || {
            if first && let Some(kept) = store.answer::<C::Output>(&account, &name) {
                let _ = send.unbounded_send(Ok(kept));
            }
            let answer = api.call::<C>(&input);
            if let Ok(answer) = &answer {
                store.keep(&account, &name, answer);
            }
            let _ = send.unbounded_send(answer);
        });
        self.spawn(async move |view, cx| {
            while let Some(answer) = answers.next().await {
                let told = view.update(cx, |view, cx| {
                    heed(&answer, cx);
                    then(view, answer, cx);
                    cx.notify();
                });
                if told.is_err() {
                    break;
                }
            }
            drop(done);
        })
        .detach();
    }

    fn follow(
        &mut self,
        kinds: &'static [&'static str],
        again: impl Fn(&mut V, &mut Context<V>) + 'static,
    ) -> Subscription {
        let again = Rc::new(again);
        let soon = Rc::new(Cell::new(false));
        let hub = Workspace::hub(self);
        self.subscribe(&hub, move |_, _, news, cx| {
            let concerns = match news {
                News::Event(event) => kinds.iter().any(|kind| event.kind.starts_with(kind)),
                News::Reread => true,
                News::Online(_) | News::SignedOut => false,
            };
            if !concerns || soon.replace(true) {
                return;
            }
            let (again, soon) = (again.clone(), soon.clone());
            cx.spawn(async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                soon.set(false);
                let _ = view.update(cx, |view, cx| again(view, cx));
            })
            .detach();
        })
    }

    fn usable(
        &mut self,
        id: &'static str,
        then: impl FnOnce(&mut V, bool, &mut Context<V>) + 'static,
    ) {
        self.work(
            move |api| {
                let path = format!("/workspace-api/capabilities?availability={id}");
                let known: Answer<Vec<serde_json::Value>> = api.get(&path);
                known.is_ok_and(|known| {
                    known
                        .iter()
                        .any(|one| one["id"] == id && one["availability"]["state"] == "ready")
                })
            },
            then,
        );
    }

    fn work<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(Api) -> T + Send + 'static,
        then: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    ) {
        let api = Workspace::of(self).api.clone();
        let answer = work::aside(move || work(api));
        self.spawn(async move |view, cx| {
            if let Ok(answer) = answer.await {
                let _ = view.update(cx, |view, cx| {
                    then(view, answer, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn work_in<T: Send + 'static>(
        &mut self,
        window: &Window,
        work: impl FnOnce(Api) -> T + Send + 'static,
        then: impl FnOnce(&mut V, T, &mut Window, &mut Context<V>) + 'static,
    ) {
        let api = Workspace::of(self).api.clone();
        let answer = work::aside(move || work(api));
        self.spawn_in(window, async move |view, cx| {
            if let Ok(answer) = answer.await {
                let _ = view.update_in(cx, |view, window, cx| {
                    then(view, answer, window, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

/// A call that finds nobody signed in tells the shell, whoever made it.
fn heed<T>(answer: &Answer<T>, cx: &mut App) {
    if matches!(answer, Err(CallError::SignedOut)) && cx.has_global::<Workspace>() {
        Workspace::hub(cx).update(cx, |_, cx| cx.emit(News::SignedOut));
    }
}

/// The system's main modifier with a key: Command on a Mac, Control elsewhere. `main_key!("k")`.
#[cfg(target_os = "macos")]
#[macro_export]
macro_rules! main_key {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}
#[cfg(not(target_os = "macos"))]
#[macro_export]
macro_rules! main_key {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

/// The person's language, wherever there is an `App`.
struct Spoken(Language);
impl Global for Spoken {}

/// Sets the language of everything that is drawn, the components' own words included.
pub fn speak(language: Language, cx: &mut App) {
    gpui_component::set_locale(match language {
        Language::English => "en",
        Language::Chinese => "zh-CN",
    });
    cx.set_global(Spoken(language));
}

pub trait Words {
    fn language(&self) -> Language;
    fn text(&self, id: &str) -> SharedString {
        self.language().text(id)
    }
    fn text_with(&self, id: &str, given: &[(&str, Given)]) -> SharedString {
        self.language().text_with(id, given)
    }
    /// Why something did not work. What the server says itself is in the person's language already.
    fn problem(&self, error: &CallError) -> SharedString {
        match error {
            CallError::Offline => self.text("ui.error.offline"),
            CallError::SignedOut => self.text("ui.error.signedOut"),
            CallError::Refused(refused) if !refused.message.is_empty() => {
                refused.message.clone().into()
            }
            CallError::Refused(_) | CallError::Unreadable(_) => self.text("ui.error.other"),
        }
    }
}
impl Words for App {
    fn language(&self) -> Language {
        self.try_global::<Spoken>()
            .map_or_else(Language::of_system, |spoken| spoken.0)
    }
}

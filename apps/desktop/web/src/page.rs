//! A place of the workspace's own page, shown in the client.

use crate::{
    bar::{self, Find, Finding},
    leave::Opened,
    lock::Lock,
    native::{COVERS, Native, STAYS},
    told::{Fault, Plan, Reply, Said, Told, color},
};
use futures_channel::{mpsc, oneshot};
use futures_util::StreamExt;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, actions, div,
    prelude::FluentBuilder, px,
};
use gpui_component::{
    WindowExt, button::Button, button::ButtonVariants, notification::Notification,
};
use ows_client::CallError;
use ows_ui::{
    Calls, Language, Look, Named, News, Paints, Route, Words, Workspace,
    parts::{self, empty},
    workspace::{open_in_browser, open_link},
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

actions!(web, [FindText, Reload, Print, ZoomIn, ZoomOut, ZoomNormal]);
const CONTEXT: &str = "WebPage";
const SCRIPT: &str = include_str!("page.js");
/// For every page of the workspace, beside the client's script.
pub(crate) const NOTICES: &str = include_str!("notices.js");
/// The steps of a browser's zoom.
const ZOOMS: [f64; 11] = [0.5, 0.67, 0.75, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2.];
const NORMAL: usize = 5;

/// One step of the zoom, or back to the size the page was made in.
#[derive(Clone, Copy, Debug)]
pub enum Zoom {
    In,
    Out,
    Normal,
}

/// The keys of a page. The page has them first: what it takes itself, such as an editor's own search, stays its own.
pub(crate) fn keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(ows_ui::main_key!("f"), FindText, Some(CONTEXT)),
        KeyBinding::new(ows_ui::main_key!("r"), Reload, Some(CONTEXT)),
        KeyBinding::new(ows_ui::main_key!("p"), Print, Some(CONTEXT)),
        KeyBinding::new(ows_ui::main_key!("="), ZoomIn, Some(CONTEXT)),
        KeyBinding::new(ows_ui::main_key!("+"), ZoomIn, Some(CONTEXT)),
        KeyBinding::new(ows_ui::main_key!("-"), ZoomOut, Some(CONTEXT)),
        KeyBinding::new(ows_ui::main_key!("0"), ZoomNormal, Some(CONTEXT)),
    ]);
}

/// What an app hears of its page.
#[derive(Clone, Debug)]
pub enum Happened {
    Titled(SharedString),
    /// The page went to another of the places it was given.
    Moved(Route),
}

#[derive(Clone, Debug, PartialEq)]
enum State {
    /// Nothing is drawn yet. Whether the wait has lasted long enough to be shown.
    Waiting(bool),
    Shown,
    Offline,
    SignedOut,
    Ended,
    Other,
    /// The system has no view that could be shown here.
    Unsupported,
}

/// A place of the workspace, drawn by the workspace's page. It is signed in as the person is, and follows their
/// language and mode.
pub struct WebPage {
    route: Route,
    places: Vec<String>,
    frames: Vec<String>,
    native: Option<Native>,
    state: State,
    title: SharedString,
    /// What the page was started with.
    language: Language,
    dark: bool,
    zoom: usize,
    find: Option<(Entity<Find>, Subscription)>,
    /// Whether something was typed or clicked since the page began.
    touched: bool,
    /// How long the page may keep to itself that something was typed.
    holds: Duration,
    leaving: bool,
    /// Whether something of the client stands over the page, where the page would hide it.
    covered: bool,
    focus: FocusHandle,
    listens: Task<()>,
    _news: Subscription,
}
impl EventEmitter<Happened> for WebPage {}

impl WebPage {
    /// `places` are the beginnings of the routes this view shows itself: `file/<id>` for one file, or `forms/` for
    /// what is under the forms' home but not the home. Any other place the page leads to is opened by the client.
    pub fn new(places: &[&str], route: Route, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::framing(places, route, vec![], window, cx)
    }

    /// The same for a page whose frames show other origins too, such as the one Sites are served from.
    pub fn framing(
        places: &[&str],
        route: Route,
        frames: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::get_ready(cx);
        let hub = Workspace::hub(cx);
        let _news = cx.subscribe_in(&hub, window, |this, _, news, window, cx| match news {
            News::SignedOut => this.end(cx),
            News::Online(true) if this.state == State::Offline => this.load(window, cx),
            _ => {}
        });
        let mut this = Self {
            route,
            places: places.iter().map(|&place| place.to_owned()).collect(),
            frames,
            native: None,
            state: State::Waiting(false),
            title: SharedString::default(),
            language: cx.language(),
            dark: cx.global::<Look>().dark,
            zoom: NORMAL,
            find: None,
            touched: false,
            // An editor gathers what is typed for a moment before it counts it as a change.
            holds: Duration::from_millis(800),
            leaving: false,
            covered: false,
            focus: cx.focus_handle(),
            listens: Task::ready(()),
            _news,
        };
        Opened::add(cx.weak_entity(), cx);
        this.load(window, cx);
        this
    }

    pub fn title(&self) -> &SharedString {
        &self.title
    }
    pub fn route(&self) -> &Route {
        &self.route
    }
    /// Whether the page is there to be typed into.
    pub fn is_shown(&self) -> bool {
        self.state == State::Shown
    }
    /// For a page that saves some time after the last key, and does not object to being closed until then.
    pub fn holds_for(&mut self, holds: Duration) {
        self.holds = holds;
    }
    pub(crate) fn holds(&self) -> Duration {
        self.holds
    }
    pub(crate) fn may_have_changes(&self) -> bool {
        self.touched && self.native.is_some()
    }
    pub(crate) fn run(&self, script: &str) -> Option<oneshot::Receiver<Option<String>>> {
        self.native.as_ref().map(|native| native.run(script))
    }
    pub(crate) fn set_leaving(&mut self, leaving: bool, cx: &mut Context<Self>) {
        self.leaving = leaving;
        cx.notify();
    }

    /// Goes to another place of the page's own, without loading it again.
    pub fn go(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        if route == self.route {
            return;
        }
        self.route = route;
        if self.state == State::Shown {
            let hash = serde_json::to_string(&self.route.to_string()).expect("text is JSON");
            let _ = self.run(&format!("location.hash = {hash}; 0"));
        } else {
            self.load(window, cx);
        }
    }

    /// The page's own window, with the Google pack: that one draws an editor without the workspace's rail and bar.
    fn address(&self, cx: &App) -> String {
        let home = &Workspace::of(cx).api;
        home.address().at(&format!("/?pack=google{}", self.route))
    }

    fn script(&self, cx: &App) -> String {
        let given = serde_json::json!({
            "origin": Workspace::of(cx).api.address().to_string(),
            "places": self.places,
            "language": self.language.tag(),
            "dark": self.dark,
            "webkit": !cfg!(windows),
        });
        script(&given)
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.language = cx.language();
        self.dark = cx.global::<Look>().dark;
        self.touched = false;
        self.state = State::Waiting(false);
        let (tell, mut told) = mpsc::unbounded();
        let plan = Plan {
            lock: Lock::to(&Workspace::of(cx).api.address().to_string(), &self.frames),
            script: Some(self.script(cx)),
            dark: self.dark,
        };
        let native = match Native::new(plan, tell, window, cx) {
            Ok(native) => native,
            Err(_) => {
                self.native = None;
                self.state = State::Unsupported;
                return cx.notify();
            }
        };
        native.set_background(cx.paint().surface, cx);
        native.zoom(ZOOMS[self.zoom], cx);
        native.load(&self.address(cx), Workspace::of(cx).api.view_cookie());
        self.native = Some(native);
        self.listens = cx.spawn_in(window, async move |this, cx| {
            while let Some(told) = told.next().await {
                if this
                    .update_in(cx, |this, window, cx| this.hear(told, window, cx))
                    .is_err()
                {
                    break;
                }
            }
        });
        self.ask_who(cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(bar::PATIENCE).await;
            let _ = this.update(cx, |this, cx| {
                if this.state == State::Waiting(false) {
                    this.state = State::Waiting(true);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// Without a session the page would ask for a password in here. The client does that itself.
    fn ask_who(&mut self, cx: &mut Context<Self>) {
        cx.work(
            |api| api.get::<serde_json::Value>("/workspace-api/session"),
            |this: &mut Self, answer, cx| {
                if matches!(answer, Err(CallError::SignedOut)) {
                    Workspace::hub(cx).update(cx, |_, cx| cx.emit(News::SignedOut));
                    this.end(cx);
                }
            },
        );
    }

    /// The session is over: the page goes, and what it kept with it.
    fn end(&mut self, cx: &mut Context<Self>) {
        self.native = None;
        self.touched = false;
        self.state = State::SignedOut;
        Native::forget();
        cx.notify();
    }

    fn hear(&mut self, told: Told, window: &mut Window, cx: &mut Context<Self>) {
        match told {
            Told::Done => {}
            Told::Shown => {
                self.state = State::Shown;
                // The keyboard goes to the page where the person left it to this view.
                if self.focus.is_focused(window) {
                    self.take_keyboard(window, cx);
                }
            }
            Told::Failed(fault) => {
                // What is on the screen stays, when only a reload did not come through.
                if self.state != State::Shown || fault == Fault::Ended || !STAYS {
                    self.native = None;
                    self.state = match fault {
                        Fault::Offline => State::Offline,
                        Fault::Ended => State::Ended,
                        Fault::Other(_) => State::Other,
                    };
                }
            }
            Told::Said(said) => self.heed(said, window, cx),
            Told::Browser(address) => {
                #[cfg(feature = "testing")]
                return crate::testing::note_browsed(address);
                #[cfg(not(feature = "testing"))]
                cx.open_url(&address)
            }
            Told::Window(address) => open_link(&address, window, cx),
            Told::Save { name, reply } => self.save(name, reply, cx),
            Told::Saved(to) => said_saved(to, window, cx),
            Told::NotSaved(why) => {
                let text = cx.text_with("web.notSaved", &[("name", why.into())]);
                window.push_notification(Notification::error(text), cx);
            }
        }
        cx.notify();
    }

    fn heed(&mut self, said: Said, window: &mut Window, cx: &mut Context<Self>) {
        match said {
            Said::Title { value } => {
                self.title = value.into();
                cx.emit(Happened::Titled(self.title.clone()));
            }
            Said::Place { value } => {
                if let Some(route) = Route::parse(&value, "") {
                    self.route = route.clone();
                    cx.emit(Happened::Moved(route));
                }
            }
            Said::Open { value } => {
                if let Some(route) = Route::parse(&value, "") {
                    ows_ui::open(route, window, cx);
                }
            }
            Said::Color { value } => {
                if let (Some(color), Some(native)) = (color(&value), &self.native) {
                    native.set_background(color.into(), cx);
                }
            }
            Said::Touched => self.touched = true,
        }
    }

    fn save(&mut self, name: String, reply: Reply<Option<PathBuf>>, cx: &mut Context<Self>) {
        // The name comes from the page: it names a file, never a way through the folders.
        let name: String = name
            .chars()
            .map(|letter| {
                if matches!(letter, '/' | '\\' | ':') || letter.is_control() {
                    '_'
                } else {
                    letter
                }
            })
            .collect();
        #[cfg(feature = "testing")]
        if let Some(to) = crate::testing::save_to(&name) {
            return reply(Some(to));
        }
        let asked = cx.prompt_for_new_path(&downloads(), Some(&name));
        cx.spawn(async move |_, _| {
            let to = asked.await.ok().and_then(Result::ok).flatten();
            reply(to);
        })
        .detach();
    }

    /// Gives the keyboard to the page.
    pub fn take_keyboard(&self, window: &mut Window, cx: &mut App) {
        match &self.native {
            Some(native) if self.state == State::Shown => {
                native.take_keyboard(window, cx);
            }
            _ => window.focus(&self.focus, cx),
        }
    }

    pub fn reload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let leaves = self.leave(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            if leaves.await {
                let _ = this.update_in(cx, |this, window, cx| {
                    this.touched = false;
                    match &this.native {
                        Some(native) if this.state == State::Shown => native.reload(),
                        _ => this.load(window, cx),
                    }
                });
            }
        })
        .detach();
    }
    pub fn back(&self) {
        if let Some(native) = &self.native {
            native.back();
        }
    }
    pub fn print(&self, window: &mut Window) {
        if let Some(native) = &self.native {
            native.print(window);
        }
    }
    pub fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((find, _)) = &self.find {
            return find.update(cx, |find, cx| find.focus(window, cx));
        }
        let find = cx.new(|cx| Find::new(window, cx));
        let heard = cx.subscribe_in(&find, window, |this, find, event, window, cx| match event {
            Finding::Look(text, backwards) => {
                let Some(native) = &this.native else {
                    return;
                };
                let (found, find) = (native.find(text, *backwards), find.downgrade());
                cx.spawn(async move |_, cx| {
                    let found = found.await.unwrap_or_default();
                    let _ = find.update(cx, |find, cx| find.found(found, cx));
                })
                .detach();
            }
            Finding::Close => {
                this.find = None;
                this.take_keyboard(window, cx);
                cx.notify();
            }
        });
        self.find = Some((find, heard));
        cx.notify();
    }
    pub fn zoom(&mut self, zoom: Zoom, cx: &App) {
        self.zoom = match zoom {
            Zoom::In => (self.zoom + 1).min(ZOOMS.len() - 1),
            Zoom::Out => self.zoom.saturating_sub(1),
            Zoom::Normal => NORMAL,
        };
        if let Some(native) = &self.native {
            native.zoom(ZOOMS[self.zoom], cx);
        }
    }

    /// Follows the person's mode at once, and their language by loading the page again when nothing is lost by it.
    fn follow_person(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = cx.global::<Look>().dark;
        if self.dark != dark {
            self.dark = dark;
            if let Some(native) = &self.native {
                native.set_dark(dark, cx);
                native.set_background(cx.paint().surface, cx);
            }
        }
        if self.language != cx.language() && !self.leaving {
            self.language = cx.language();
            cx.defer_in(window, |this, window, cx| {
                let leaves = this.leave(window, cx);
                cx.spawn_in(window, async move |this, cx| {
                    if leaves.await {
                        let _ = this.update_in(cx, Self::load);
                    }
                })
                .detach();
            });
        }
    }

    /// Where the system draws the view in front of everything, it makes room for what is meant to stand over it. What
    /// stands there is known once the frame is drawn.
    fn make_room(&self, window: &mut Window, cx: &mut Context<Self>) {
        cx.on_next_frame(window, |this, window, cx| {
            let covered = stands_over(window, cx);
            if this.covered != covered {
                this.covered = covered;
                cx.notify();
            }
        });
    }

    fn problem(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (icon, text) = match self.state {
            State::Waiting(_) | State::Shown => return None,
            State::Offline => ("cloud_off", "web.offline"),
            State::SignedOut => ("error", "web.signedOut"),
            State::Ended => ("error", "web.ended"),
            State::Other => ("error", "web.other"),
            State::Unsupported => ("open_in_new", "web.unsupported"),
        };
        let again = matches!(self.state, State::Offline | State::Ended | State::Other);
        let browser = matches!(self.state, State::Other | State::Unsupported);
        let buttons = parts::row()
            .gap(px(8.))
            .when(again, |row| {
                row.child(
                    Button::new("retry")
                        .label(cx.text("ui.retry"))
                        .on_click(cx.listener(|this, _, window, cx| this.load(window, cx)))
                        .named("retry"),
                )
            })
            .when(browser, |row| {
                row.child(
                    Button::new("browser")
                        .label(cx.text("web.browser"))
                        .on_click(cx.listener(|this, _, _, cx| open_in_browser(&this.route, cx)))
                        .named("browser"),
                )
            });
        Some(
            empty(icon, cx.text(text), None, cx)
                .bg(cx.paint().surface)
                .child(buttons)
                .named("web-problem")
                .into_any_element(),
        )
    }
}

impl Focusable for WebPage {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.native {
            Some(native) if self.state == State::Shown => native.focus_handle(cx),
            _ => self.focus.clone(),
        }
    }
}

impl Render for WebPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow_person(window, cx);
        let paint = cx.paint();
        if COVERS {
            self.make_room(window, cx);
        }
        let shown = self.state == State::Shown && !self.leaving && !self.covered;
        div()
            .id("web-page")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .on_action(cx.listener(|this, _: &FindText, window, cx| this.find(window, cx)))
            .on_action(cx.listener(|this, _: &Reload, window, cx| this.reload(window, cx)))
            .on_action(cx.listener(|this, _: &Print, window, _| this.print(window)))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.zoom(Zoom::In, cx)))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.zoom(Zoom::Out, cx)))
            .on_action(cx.listener(|this, _: &ZoomNormal, _, cx| this.zoom(Zoom::Normal, cx)))
            .children(
                self.native
                    .as_ref()
                    .filter(|_| shown)
                    .map(|native| div().size_full().child(native.element()).named("web-view")),
            )
            .children((!shown && self.problem(cx).is_none()).then(|| {
                // The page's place, until it draws.
                div().absolute().inset_0().bg(paint.surface)
            }))
            .children(matches!(self.state, State::Waiting(true)).then(|| {
                div()
                    .id("web-waiting")
                    .aria_label(cx.text("web.opening"))
                    .absolute()
                    .inset_0()
                    .child(bar::loading(cx))
                    .named("web-waiting")
            }))
            .children(self.leaving.then(|| {
                parts::waiting(cx)
                    .absolute()
                    .inset_0()
                    .gap(px(12.))
                    .child(parts::quiet(cx.text("web.saving"), cx))
                    .named("web-saving")
            }))
            .children(self.problem(cx))
            .children(self.find.as_ref().filter(|_| shown).map(|(find, _)| {
                div()
                    .absolute()
                    .top(px(8.))
                    .right(px(16.))
                    .child(find.clone())
            }))
    }
}

fn script(given: &serde_json::Value) -> String {
    SCRIPT.replacen("GIVEN", &given.to_string(), 1)
}

/// Whether a dialog, a menu or anything else of the client stands over its content.
fn stands_over(window: &mut Window, cx: &mut App) -> bool {
    let menus = [
        "PopupMenu",
        "Popover",
        "Dialog",
        "Sheet",
        "Select",
        "DatePicker",
    ];
    window.has_active_dialog(cx)
        || window.has_active_sheet(cx)
        || window
            .context_stack()
            .iter()
            .any(|context| menus.iter().any(|menu| context.contains(menu)))
}

fn said_saved(to: PathBuf, window: &mut Window, cx: &mut App) {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    let text = cx.text_with("web.saved", &[("name", name.into_owned().into())]);
    let note = Notification::success(text).action(move |_, _, cx| {
        let to = to.clone();
        Button::new("show-saved")
            .link()
            .label(cx.text("web.show"))
            .on_click(move |_, _, cx| cx.reveal_path(&to))
    });
    window.push_notification(note, cx);
}

/// Where a person's saved files go, as every system names it.
fn downloads() -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    let downloads = home.join("Downloads");
    if Path::is_dir(&downloads) {
        downloads
    } else {
        home
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_is_given_what_it_starts_with() {
        let script = script(&serde_json::json!({ "places": ["file"] }));
        assert!(script.contains("const given = {\"places\":[\"file\"]};"));
    }
}

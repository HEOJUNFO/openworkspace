//! The frame: the bar with search, the state of the connection and notifications; the rail of apps; and the page of
//! the app that is open. A page is made when its app is first opened and kept until the person leaves the workspace.

use crate::{
    computer::restart_button,
    notices::Notices,
    search::Search,
    settings::Settings,
    updates::{State, Updates},
};
use gpui::{
    AnyView, App, Context, Entity, EventEmitter, FocusHandle, FontWeight, Role, SharedString,
    Stateful, Subscription, Window, actions, div, prelude::*, px,
};
use gpui_component::{
    ActiveTheme, Disableable, Sizable, TitleBar, popover::Popover, scroll::ScrollableElement,
};
use ows_api::{
    Capability,
    admin::{RoleAssignmentList, RoleAssignmentListInput},
    localization::PreferencesGet,
    organization::{AdminscopeList, AdminscopeListInput},
    workspace::ModuleList,
};
use ows_client::{Api, CallError, Store};
use ows_ui::{
    Entry, Look, Named, News, Paints, Route, Words, Workspace,
    offer::{Offer, asking},
    palette::PALETTES,
    parts::{bar_button, column, count, quiet, row, symbol},
    people::person,
    texts::Language,
    when::Clock,
    workspace::{Here, Me, Opened, open_in_browser, overs, speak},
};
use std::{cell::Cell, collections::HashMap, rc::Rc};

actions!(shell, [Find, OpenSettings, Back, Forward]);
const CONTEXT: &str = "Shell";

/// The keys of the shell, for the client's start.
pub fn keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new(ows_ui::main_key!("k"), Find, Some(CONTEXT)),
        gpui::KeyBinding::new(ows_ui::main_key!(","), OpenSettings, Some(CONTEXT)),
        gpui::KeyBinding::new(ows_ui::main_key!("["), Back, Some(CONTEXT)),
        gpui::KeyBinding::new(ows_ui::main_key!("]"), Forward, Some(CONTEXT)),
    ]);
}

/// What the workspace says before the shell opens. It is read off the main thread, and kept, so that the client
/// starts without a network too.
pub struct Begin {
    me: Me,
    portraits: bool,
    modules: Vec<ows_api::workspace::module_list::Module>,
    preferences: ows_api::localization::PreferencesGetOutput,
    /// Whether the apps that are only for some are for this person.
    offers: HashMap<&'static str, Offer>,
    /// Whether they were given a part of the administration, a department or a role, without being an administrator.
    delegated: bool,
}

/// Whether the person was given any part of the administration. What it is, Admin asks itself. Without an answer
/// Admin is not offered, as it is in the browser.
fn is_delegated(api: &Api) -> bool {
    let mine = Some(true);
    let scopes = api.call::<AdminscopeList>(&AdminscopeListInput {
        mine,
        ..Default::default()
    });
    let roles = || {
        api.call::<RoleAssignmentList>(&RoleAssignmentListInput {
            mine,
            ..Default::default()
        })
    };
    scopes.is_ok_and(|given| !given.scopes.is_empty())
        || roles().is_ok_and(|given| !given.assignments.is_empty())
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    principal: Me,
    default_avatar_style: Option<String>,
}

impl Begin {
    /// Asks the workspace, and takes what was kept from the last time where it cannot be reached.
    pub fn read(api: &Api, store: &Store) -> Result<Self, CallError> {
        let address = api.address().to_string();
        let kept = |name: &str, answer: Result<serde_json::Value, CallError>| match answer {
            Ok(value) => {
                store.keep(&address, name, &value);
                Ok(value)
            }
            Err(CallError::Offline) => store.answer(&address, name).ok_or(CallError::Offline),
            Err(error) => Err(error),
        };
        fn read<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> Result<T, CallError> {
            serde_json::from_value(value).map_err(|error| CallError::Unreadable(error.to_string()))
        }
        let call = |id: &str| api.call_value(id, &serde_json::json!({}));
        let here: Session = read(kept("session", api.get("/workspace-api/session"))?)?;
        // A refusal says no more than that the app is not for the person.
        let offers = asking()
            .into_iter()
            .map(|one| {
                let answer = kept(one.capability, call(one.capability));
                (one.app, answer.map(one.read).unwrap_or_default())
            })
            .collect();
        let me = here.principal;
        let role = me.workspace.as_ref().map(|here| here.role.as_str());
        Ok(Self {
            delegated: !me.administers() && role != Some("guest") && is_delegated(api),
            me,
            portraits: here.default_avatar_style.as_deref() != Some("initials"),
            modules: read(kept("modules", call(ModuleList::ID))?)?,
            preferences: read(kept("preferences", call(PreferencesGet::ID))?)?,
            offers,
        })
    }

    /// The language the person chose in the workspace, or none where they chose none.
    pub fn language(&self) -> Option<Language> {
        let chosen = self.preferences.preferences.ui_locale.own.as_ref()?;
        Some(Language::of([chosen.clone()]))
    }

    #[cfg(feature = "testing")]
    pub(crate) fn forget_language(&mut self) {
        self.preferences.preferences.ui_locale.own = None;
    }

    fn clock(&self, language: Language) -> Clock {
        let mut clock = Clock::new(language);
        let context = &self.preferences.context;
        if !self.preferences.preferences.follow_device.value {
            clock.place(&context.time_zone);
        }
        if self.preferences.preferences.format_locale.own.is_some() {
            clock.twelve_hours = matches!(context.hour_cycle.as_str(), "h11" | "h12");
        }
        clock.begin_week(context.first_day_of_week);
        clock
    }
}

/// The person left the workspace, or their session ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    SignedOut,
    /// They asked to.
    SignOut,
}

#[derive(Clone, PartialEq, Eq)]
enum At {
    App(usize),
    All,
    Settings,
}

pub struct Shell {
    entries: Rc<Vec<Entry>>,
    pages: HashMap<usize, Box<dyn Opened>>,
    at: At,
    /// The address each app was last opened with.
    places: HashMap<usize, Route>,
    /// Where the person was, and where in that they are.
    trail: Vec<(At, Option<Route>)>,
    step: usize,
    /// Whether a page is being told its address now.
    telling: Rc<Cell<bool>>,
    search: Entity<Search>,
    notices: Entity<Notices>,
    settings: Entity<Settings>,
    updates: Entity<Updates>,
    notices_open: bool,
    /// What stands under every app, such as a call that goes on.
    over: Vec<AnyView>,
    /// What has the focus where nothing else has it: without one, no key of the client is heard.
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Ended> for Shell {}

impl Shell {
    /// Opens the workspace for whoever `begin` says is signed in.
    pub fn new(
        api: Api,
        store: Store,
        begin: Begin,
        entries: Vec<Entry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let language = begin.language().unwrap_or_else(|| cx.language());
        speak(language, cx);
        let clock = begin.clock(language);
        let modules = begin
            .modules
            .iter()
            .filter(|module| module.on != Some(false));
        let modules = modules.map(|module| module.id.clone()).collect();
        let (shell, own) = (cx.weak_entity(), window.window_handle());
        let telling = Rc::new(Cell::new(false));
        let told = telling.clone();
        Workspace::begin(
            Here {
                api,
                store,
                me: begin.me,
                clock,
                modules,
                portraits: begin.portraits,
            },
            move |route, window, cx| {
                let shell = shell.clone();
                let leads_on = told.get();
                let go = move |window: &mut Window, cx: &mut App| {
                    let _ = shell.update(cx, |shell, cx| {
                        if leads_on {
                            shell.forget(&route);
                        }
                        shell.go(route, window, cx);
                    });
                };
                // An app may open a place from inside its own update.
                if window.window_handle() == own {
                    return window.defer(cx, go);
                }
                // A window of its own, such as that of a call, leads to a place in this one.
                cx.defer(move |cx| {
                    let _ = own.update(cx, |_, window, cx| {
                        window.activate_window();
                        go(window, cx);
                    });
                });
            },
            cx,
        );
        let workspace = Workspace::of(cx);
        let administers = workspace.me.administers() || begin.delegated;
        let entries: Rc<Vec<Entry>> = Rc::new(
            entries
                .into_iter()
                .filter(|entry| {
                    (entry.module.is_empty() || workspace.has(entry.module))
                        && (administers || !entry.admins)
                        && begin.offers.get(entry.id).is_none_or(|offer| offer.there)
                })
                .collect(),
        );
        let hub = Workspace::hub(cx);
        let search = cx.new(|cx| Search::new(entries.clone(), window, cx));
        let has_cards = entries
            .iter()
            .any(|entry| entry.routes.contains(&"notifications"));
        let notices = cx.new(|cx| Notices::new(has_cards, window, cx));
        let settings = cx.new(|cx| Settings::new(begin.preferences, window, cx));
        let updates = Updates::of(cx);
        let _subscriptions = vec![
            cx.observe(&updates, |_, _, cx| cx.notify()),
            cx.subscribe(&hub, |_, _, news: &News, cx| match news {
                News::SignedOut => cx.emit(Ended::SignedOut),
                News::Online(_) => cx.notify(),
                _ => {}
            }),
            cx.subscribe(&settings, |_, _, ended: &Ended, cx| cx.emit(*ended)),
            cx.observe(&notices, |_, _, cx| cx.notify()),
            // The field that had it is gone with its page, and the page that came has none.
            cx.on_focus_lost(window, |this, window, cx| this.focus.focus(window, cx)),
        ];
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut this = Self {
            entries,
            pages: HashMap::new(),
            at: At::All,
            places: HashMap::new(),
            trail: vec![],
            step: 0,
            telling,
            search,
            notices,
            settings,
            updates,
            notices_open: false,
            over: vec![],
            focus,
            _subscriptions,
        };
        this.over = overs().into_iter().map(|make| make(window, cx)).collect();
        let starts = |entry: &Entry| begin.offers.get(entry.id).is_some_and(|offer| offer.first);
        let first = this.entries.iter().position(starts);
        match first.or_else(|| this.entries.iter().position(|entry| entry.pinned)) {
            Some(first) => this.open(At::App(first), None, window, cx),
            None => this.open(At::All, None, window, cx),
        }
        this
    }

    /// Goes to a place of the workspace. One the client has no app for opens in the browser, where the person is
    /// signed in too.
    pub fn go(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        let first = route.part(0).unwrap_or_default().to_owned();
        if first == "settings" {
            if let Some(part) = route.part(1) {
                self.settings
                    .update(cx, |settings, cx| settings.show(part, window, cx));
            }
            return self.open(At::Settings, None, window, cx);
        }
        let entry = self
            .entries
            .iter()
            .position(|entry| entry.routes.contains(&first.as_str()));
        match entry {
            Some(entry) => self.open(At::App(entry), Some(route), window, cx),
            None => {
                // The list of notices would otherwise stay over the window that the person leaves for the browser.
                self.notices_open = false;
                open_in_browser(&route, cx);
                cx.notify();
            }
        }
    }

    /// A page that was told its address leads on to `route`, since what was there has moved. The address is left out of
    /// where the person was: going back to it would lead on once more, and they would never get past it.
    fn forget(&mut self, route: &Route) {
        let first = route.part(0).unwrap_or_default();
        if (self.entries.iter()).any(|entry| entry.routes.contains(&first)) {
            self.trail.truncate(self.step);
        }
    }

    fn open(&mut self, at: At, route: Option<Route>, window: &mut Window, cx: &mut Context<Self>) {
        self.trail.truncate(self.step + 1);
        if self.trail.last() != Some(&(at.clone(), route.clone())) {
            self.trail.push((at.clone(), route.clone()));
        }
        self.step = self.trail.len() - 1;
        self.show(at, route, window, cx);
    }

    fn show(&mut self, at: At, route: Option<Route>, window: &mut Window, cx: &mut Context<Self>) {
        if let At::App(before) = self.at
            && self.at != at
        {
            if let Some(page) = self.pages.get(&before) {
                page.shown(false, window, cx);
            }
            if let Some(left) = self.places.get(&before) {
                Workspace::leave(left.clone(), cx);
            }
        }
        self.at = at;
        self.notices_open = false;
        if let At::App(entry) = self.at {
            let page = self.entries[entry].page;
            let new = !self.pages.contains_key(&entry);
            let page = self.pages.entry(entry).or_insert_with(|| page(window, cx));
            if new || route.is_some() {
                let route = route.unwrap_or_else(|| Route::of([self.entries[entry].routes[0]]));
                self.telling.set(true);
                page.go(&route, window, cx);
                self.telling.set(false);
                self.places.insert(entry, route);
            }
            page.shown(true, window, cx);
        }
        cx.notify();
    }

    fn walk(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(step) = self.step.checked_add_signed(by) else {
            return;
        };
        if let Some((at, route)) = self.trail.get(step).cloned() {
            self.step = step;
            self.show(at, route, window, cx);
        }
    }

    fn find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Search::open(&self.search, window, cx);
    }

    fn bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let online = Workspace::hub(cx).read(cx).online;
        let unread = self.notices.read(cx).unread;
        let me = Workspace::of(cx).me.clone();
        let state = if online {
            ("cloud_done", cx.text("shell.synced"))
        } else {
            ("cloud_off", cx.text("shell.offline"))
        };
        let shell = cx.entity();
        let notices = self.notices.clone();
        let on = paint.on_chrome;
        TitleBar::new()
            .h(px(44.))
            .bg(paint.chrome)
            .border_color(paint.chrome)
            .text_color(on)
            .child(
                row()
                    .w(px(96.))
                    .gap(px(2.))
                    .child(
                        div()
                            .relative()
                            .child(
                                bar_button("back", "arrow_back", cx.text("shell.back"), cx)
                                    .small()
                                    .disabled(self.step == 0)
                                    .on_click(
                                        cx.listener(|this, _, window, cx| {
                                            this.walk(-1, window, cx)
                                        }),
                                    ),
                            )
                            .named("back"),
                    )
                    .child(
                        div()
                            .relative()
                            .child(
                                bar_button(
                                    "forward",
                                    "arrow_forward",
                                    cx.text("shell.forward"),
                                    cx,
                                )
                                .small()
                                .disabled(self.step + 1 >= self.trail.len())
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.walk(1, window, cx)),
                                ),
                            )
                            .named("forward"),
                    ),
            )
            .child(
                row().flex_1().justify_center().child(
                    row()
                        .id("find")
                        .role(Role::Search)
                        .aria_label(cx.text("shell.find"))
                        .relative()
                        .w(px(520.))
                        .h(px(28.))
                        .px(px(10.))
                        .gap(px(8.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .bg(on.opacity(0.14))
                        .hover(|field| field.bg(on.opacity(0.2)))
                        .text_size(px(13.))
                        .child(symbol("search").size(px(18.)))
                        .child(div().flex_1().child(cx.text("shell.find")))
                        .child(div().opacity(0.8).child(FIND))
                        .named("find")
                        .on_click(cx.listener(|this, _, window, cx| this.find(window, cx))),
                ),
            )
            .child(
                row()
                    .gap(px(6.))
                    .pr(px(10.))
                    // A newer client is there: one click, whenever it suits the person.
                    .children(
                        matches!(self.updates.read(cx).state, State::Ready { .. }).then(|| {
                            div()
                                .relative()
                                .child(restart_button(&self.updates, cx).xsmall())
                        }),
                    )
                    .child(
                        row()
                            .id("state")
                            .role(Role::Status)
                            .aria_label(state.1.clone())
                            .relative()
                            .gap(px(4.))
                            .px(px(6.))
                            .text_size(px(12.))
                            .child(symbol(state.0).size(px(18.)))
                            .child(state.1)
                            .named(if online { "online" } else { "offline" }),
                    )
                    .child(
                        div()
                            .relative()
                            .child(
                                Popover::new("notices")
                                    .anchor(gpui::Anchor::TopRight)
                                    .open(self.notices_open)
                                    .p_0()
                                    .on_open_change(move |open, _, cx| {
                                        shell.update(cx, |shell, cx| {
                                            shell.notices_open = *open;
                                            if *open {
                                                shell
                                                    .notices
                                                    .update(cx, |notices, cx| notices.read(cx));
                                            }
                                            cx.notify();
                                        });
                                    })
                                    .trigger(
                                        bar_button(
                                            "bell",
                                            "notifications",
                                            cx.text("shell.notices"),
                                            cx,
                                        )
                                        .named("bell"),
                                    )
                                    .content(move |_, _, _| notices.clone()),
                            )
                            .children(
                                count(unread, cx)
                                    .map(|count| count.absolute().top(px(-3.)).right(px(-5.))),
                            ),
                    )
                    .child(
                        div()
                            .id("me")
                            .role(Role::Button)
                            .aria_label(me.user.name.clone())
                            .relative()
                            .pl(px(6.))
                            .cursor_pointer()
                            .child(person(
                                &me.user.id,
                                me.user.name.clone(),
                                me.user.picture.clone(),
                                26.,
                                cx,
                            ))
                            .named("me")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open(At::Settings, None, window, cx)
                            })),
                    ),
            )
    }

    fn mark(
        &self,
        at: At,
        id: &'static str,
        icon: &str,
        label: SharedString,
        waiting: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<gpui::Div> {
        let paint = cx.paint();
        let open = self.at == at;
        let icon = if open {
            format!("{icon}-fill")
        } else {
            icon.to_owned()
        };
        column()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .relative()
            .w(px(70.))
            .py(px(4.))
            .gap(px(2.))
            .items_center()
            .cursor_pointer()
            .group(id)
            .child(
                row()
                    .relative()
                    .justify_center()
                    .size(px(36.))
                    .rounded(px(8.))
                    .map(|frame| {
                        if open {
                            frame.bg(paint.on_chrome.opacity(0.24))
                        } else {
                            frame.group_hover(id, |frame| frame.bg(paint.on_chrome.opacity(0.14)))
                        }
                    })
                    .child(symbol(&icon).size(px(22.)))
                    .children(
                        count(waiting, cx)
                            .map(|count| count.absolute().top(px(-4.)).right(px(-6.))),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .text_center()
                    .truncate()
                    .text_size(px(11.))
                    .line_height(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(label),
            )
            .named(format!("app {id}"))
            .on_click(
                cx.listener(move |this, _, window, cx| this.open(at.clone(), None, window, cx)),
            )
    }

    fn rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let entries = self.entries.clone();
        let marks: Vec<_> = entries
            .iter()
            .enumerate()
            .filter(|(at, entry)| entry.pinned || self.at == At::App(*at))
            .map(|(at, entry)| {
                let waiting = self.pages.get(&at).map_or(0, |page| page.waiting(cx));
                self.mark(
                    At::App(at),
                    entry.id,
                    entry.icon,
                    cx.text(entry.name),
                    waiting,
                    cx,
                )
            })
            .collect();
        column()
            .w(px(72.))
            .flex_none()
            .h_full()
            .items_center()
            .bg(paint.chrome)
            .text_color(paint.on_chrome)
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .gap(px(4.))
                    .py(px(6.))
                    .overflow_y_scrollbar()
                    .children(marks)
                    .child(self.mark(At::All, "all", "apps", cx.text("shell.all"), 0, cx)),
            )
            .child(div().pb(px(10.)).child(self.mark(
                At::Settings,
                "settings",
                "settings",
                cx.text("shell.settings"),
                0,
                cx,
            )))
    }

    fn all(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let entries = self.entries.clone();
        let cards: Vec<_> = entries
            .iter()
            .enumerate()
            .map(|(at, entry)| {
                let name = cx.text(entry.name);
                row()
                    .id(entry.id)
                    .role(Role::Button)
                    .aria_label(name.clone())
                    .relative()
                    .w(px(232.))
                    .gap(px(12.))
                    .p(px(14.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .cursor_pointer()
                    .hover(|card| card.bg(paint.surface_hover))
                    .child(
                        row()
                            .justify_center()
                            .flex_none()
                            .size(px(40.))
                            .rounded(px(10.))
                            .bg(paint.primary_container)
                            .text_color(paint.on_primary_container)
                            .child(symbol(&format!("{}-fill", entry.icon)).size(px(22.))),
                    )
                    .child(
                        column()
                            .min_w_0()
                            .child(div().font_weight(FontWeight::MEDIUM).truncate().child(name))
                            .children(
                                cx.language()
                                    .text_if(&format!("{}.lead", entry.name))
                                    .map(|lead| quiet(lead, cx)),
                            ),
                    )
                    .named(format!("card {}", entry.id))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open(At::App(at), None, window, cx)
                    }))
            })
            .collect();
        column().size_full().overflow_y_scrollbar().child(
            column()
                .p(px(28.))
                .gap(px(18.))
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::BOLD)
                        .child(cx.text("shell.all")),
                )
                .child(div().flex().flex_wrap().gap(px(12.)).children(cards)),
        )
    }
}

const FIND: &str = if cfg!(target_os = "macos") {
    "\u{2318}K"
} else {
    "Ctrl K"
};

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let page: Option<AnyView> = match &self.at {
            At::App(entry) => self.pages.get(entry).map(|page| page.view()),
            At::Settings => Some(self.settings.clone().into()),
            At::All => None,
        };
        column()
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Find, window, cx| this.find(window, cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.open(At::Settings, None, window, cx)
            }))
            .on_action(cx.listener(|this, _: &Back, window, cx| this.walk(-1, window, cx)))
            .on_action(cx.listener(|this, _: &Forward, window, cx| this.walk(1, window, cx)))
            .size_full()
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .font_family(cx.theme().font_family.clone())
            .text_size(px(14.))
            .line_height(px(20.))
            // A place of its own, without a size: a click beside a field leaves the focus where it is.
            .child(div().absolute().track_focus(&self.focus))
            .child(self.bar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.rail(cx))
                    .child(match page {
                        Some(page) => div().flex_1().min_w_0().h_full().child(page),
                        None => div().flex_1().min_w_0().h_full().child(self.all(cx)),
                    }),
            )
            .children(self.over.clone())
    }
}

/// The palettes, light and dark, with their names, for settings and commands.
pub fn palettes(cx: &App) -> Vec<(&'static str, SharedString)> {
    PALETTES
        .iter()
        .map(|palette| {
            let id = palette.id.replace('.', "-");
            (palette.id, cx.text(&format!("shell.palette.{id}")))
        })
        .collect()
}

/// How the client looks on this computer: a palette, and light, dark or as the system is.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize, PartialEq, Eq)]
pub struct Appearance {
    pub palette: String,
    /// None follows the system.
    pub dark: Option<bool>,
}
impl Appearance {
    const NAME: &str = "appearance";
    pub fn kept(store: &Store) -> Self {
        store.choice(Self::NAME).unwrap_or(Self {
            palette: PALETTES[0].id.to_owned(),
            dark: None,
        })
    }
    pub fn keep(&self, store: &Store) {
        store.choose(Self::NAME, self);
    }
    pub fn apply(&self, cx: &mut App) {
        let system = Look::of_system(cx.window_appearance()).dark;
        Look::new(&self.palette, self.dark.unwrap_or(system)).apply(cx);
    }
}

//! The window: the first run until someone is connected, and the shell from then on.

use crate::{
    apps,
    arriving::Arriving,
    first_run::{Connected, FirstRun, Services},
};
use gpui::{AnyView, Context, Entity, Render, Subscription, Window, div, prelude::*};
use gpui_component::{TitleBar, WindowExt, notification::Notification};
use ows_client::{Address, Api, Link, Store};
use ows_computer::reports::Report;
use ows_shell::{Begin, Ended, Setup, Shell, report};
use ows_sync::link::DocumentLink;
use ows_ui::{Paints, Route, Words, Workspace, parts::column, work};
use std::time::Duration;

/// How long the start waits for the workspace before it asks about the last run without one.
const PATIENCE: Duration = Duration::from_secs(5);

pub struct Home {
    services: Services,
    store: Store,
    first_run: Entity<FirstRun>,
    shell: Option<(Entity<Shell>, Subscription)>,
    /// What is offered once on a new computer, over the workspace that is open already.
    setup: Option<(Entity<Setup>, Subscription)>,
    /// What the last run wrote down when it ended unexpectedly, until the person was asked about it.
    report: Option<Report>,
    /// A link whose place opens once its workspace has.
    open: Option<Link>,
    /// A document that was opened before the workspace was.
    document: Option<DocumentLink>,
    _connected: Subscription,
}

impl Home {
    pub fn new(
        services: Services,
        store: Store,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let first_run = cx.new(|cx| FirstRun::new(services.clone(), window, cx));
        let _connected = cx.subscribe_in(&first_run, window, |this, _, connected, window, cx| {
            this.enter(connected, window, cx)
        });
        Self {
            services,
            store,
            first_run,
            shell: None,
            setup: None,
            report: None,
            open: None,
            document: None,
            _connected,
        }
    }

    /// Asks about the last run once the workspace is open, where the report can be sent, or soon after the start where
    /// none is.
    pub fn ask_about(&mut self, report: Report, window: &mut Window, cx: &mut Context<Self>) {
        self.report = Some(report);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PATIENCE).await;
            let _ = this.update_in(cx, |this, window, cx| this.ask(window, cx));
        })
        .detach();
    }

    fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.setup.is_none()
            && let Some(report) = self.report.take()
        {
            report::ask(report, window, cx);
        }
    }

    /// Opens the workspace the person is connected to.
    fn enter(&mut self, connected: &Connected, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        let api = Api::new(
            &self.services.client,
            connected.address.clone(),
            connected.session.as_ref(),
            cx.language().tag(),
        );
        // Without a network the bar says so itself.
        let notice = connected
            .notice
            .filter(|notice| *notice != "connected.offline");
        let store = self.store.clone();
        let (asked, kept) = (api.clone(), store.clone());
        // The apps come first: some have the workspace asked whether they are for the person.
        let entries = apps::all();
        let begun = work::aside(move || Begin::read(&asked, &kept));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(begun) = begun.await else { return };
            let _ = this.update_in(cx, |this, window, cx| match begun {
                Ok(begin) => {
                    let api = api.speaking(begin.language().unwrap_or(cx.language()).tag());
                    let shell = cx.new(|cx| Shell::new(api, store, begin, entries, window, cx));
                    let ended = cx.subscribe_in(&shell, window, |this, _, ended, window, cx| {
                        this.leave(*ended, window, cx)
                    });
                    this.shell = Some((shell, ended));
                    this.setup = Setup::due(&this.store, cx).map(|setup| {
                        let done = cx.subscribe_in(&setup, window, |this, _, done, window, cx| {
                            this.setup = None;
                            if let (Some(route), Some((shell, _))) = (done.0.clone(), &this.shell) {
                                shell.update(cx, |shell, cx| shell.go(route, window, cx));
                            }
                            this.ask(window, cx);
                            cx.notify();
                        });
                        (setup, done)
                    });
                    this.ask(window, cx);
                    if let Some(notice) = notice {
                        let text = cx.text(notice);
                        window.push_notification(Notification::warning(text), cx);
                    }
                    let here = Workspace::of(cx).api.address().clone();
                    if let Some(link) = this.open.take_if(|link| link.address == here)
                        && let Some(place) = link.open
                    {
                        this.go(&place, window, cx);
                    }
                    if let Some(document) = this.document.take() {
                        this.open_document(document, window, cx);
                    }
                    cx.notify();
                }
                Err(error) => this
                    .first_run
                    .update(cx, |first_run, cx| first_run.not_opened(&error, cx)),
            });
        })
        .detach();
    }

    /// Ends what is open, and what of it this computer has. Says whether anything was.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.shell.take().is_none() {
            return false;
        }
        let workspace = Workspace::of(cx);
        self.store.forget(&workspace.account());
        self.store.forget(&workspace.api.address().to_string());
        window.close_all_dialogs(cx);
        // The shell's views may still be on their way out: the workspace ends after them.
        window.defer(cx, |_, cx| Workspace::end(cx));
        true
    }

    fn leave(&mut self, ended: Ended, window: &mut Window, cx: &mut Context<Self>) {
        if !self.close(window, cx) {
            return;
        }
        self.first_run.update(cx, |first_run, cx| match ended {
            Ended::SignOut => first_run.sign_out(cx),
            Ended::SignedOut => first_run.expired(cx),
        });
        cx.notify();
    }

    fn go(&mut self, place: &str, window: &mut Window, cx: &mut Context<Self>) {
        let route = Route::parse(place, "").or_else(|| Route::parse(&format!("#/{place}"), ""));
        if let (Some(route), Some((shell, _))) = (route, &self.shell) {
            shell.update(cx, |shell, cx| shell.go(route, window, cx));
        }
    }

    pub fn arrive(&mut self, what: Arriving, window: &mut Window, cx: &mut Context<Self>) {
        cx.activate(true);
        match what {
            Arriving::Link(link) => self.open_link(link, window, cx),
            Arriving::Document(document) => self.open_document(document, window, cx),
        }
    }

    /// A document of the sync folder. The file may have come from anyone, so it opens in the workspace the person is
    /// connected to and leads to no other.
    fn open_document(
        &mut self,
        document: DocumentLink,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shell.is_none() {
            self.document = Some(document);
            return;
        }
        let Ok(address) = Address::parse(&document.address) else {
            return;
        };
        if *Workspace::of(cx).api.address() == address {
            return self.go(&format!("#/file/{}", document.file), window, cx);
        }
        let address = address.name().as_str().into();
        let text = cx.text_with("link.elsewhere", &[("address", address)]);
        window.push_notification(Notification::warning(text), cx);
    }

    /// A link of the page: to a place of the workspace that is open, or from one the person is not connected to yet.
    fn open_link(&mut self, link: Link, window: &mut Window, cx: &mut Context<Self>) {
        let here = self.shell.is_some() && *Workspace::of(cx).api.address() == link.address;
        if here {
            if let Some(place) = &link.open {
                self.go(&place.clone(), window, cx);
            }
            return;
        }
        self.open = Some(link.clone());
        self.first_run
            .update(cx, |first_run, cx| first_run.open_link(link, cx));
        // Another workspace asks: the question is shown over the one that is open, which stays connected until it is
        // answered.
        cx.notify();
    }
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let asks = self.first_run.read(cx).asks();
        let page: AnyView = match (&self.shell, &self.setup) {
            (Some(_), Some((setup, _))) if !asks => setup.clone().into(),
            (Some((shell, _)), None) if !asks => return div().size_full().child(shell.clone()),
            _ => self.first_run.clone().into(),
        };
        let paint = cx.paint();
        column()
            .size_full()
            .bg(paint.page)
            .child(TitleBar::new().bg(paint.page).border_color(paint.page))
            .child(div().flex_1().min_h_0().child(page))
    }
}

/// Speaks a language from the client's first window on.
pub fn speak(language: ows_ui::Language, cx: &mut gpui::App) {
    ows_ui::speak(language, cx);
}

#[cfg(test)]
#[path = "home_tour.rs"]
mod tour;

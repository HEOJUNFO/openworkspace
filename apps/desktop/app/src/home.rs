//! The window: the first run until someone is connected, and the shell from then on.

use crate::{
    apps,
    first_run::{Connected, FirstRun, Services},
};
use gpui::{Context, Entity, Render, Subscription, Window, div, prelude::*};
use gpui_component::{TitleBar, WindowExt, notification::Notification};
use ows_client::{Api, Link, Store};
use ows_shell::{Begin, Ended, Shell};
use ows_ui::{Paints, Route, Words, Workspace, parts::column, work};

pub struct Home {
    services: Services,
    store: Store,
    first_run: Entity<FirstRun>,
    shell: Option<(Entity<Shell>, Subscription)>,
    /// Where a link leads, once the workspace is open.
    open: Option<String>,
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
            open: None,
            _connected,
        }
    }

    /// Opens the workspace the person is connected to.
    fn enter(&mut self, connected: &Connected, window: &mut Window, cx: &mut Context<Self>) {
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
        let begun = work::aside(move || Begin::read(&asked, &kept));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(begun) = begun.await else { return };
            let _ = this.update_in(cx, |this, window, cx| match begun {
                Ok(begin) => {
                    let api = api.speaking(begin.language().unwrap_or(cx.language()).tag());
                    let shell = cx.new(|cx| Shell::new(api, store, begin, apps::all(), window, cx));
                    let ended = cx.subscribe_in(&shell, window, |this, _, ended, window, cx| {
                        this.leave(*ended, window, cx)
                    });
                    this.shell = Some((shell, ended));
                    if let Some(notice) = notice {
                        let text = cx.text(notice);
                        window.push_notification(Notification::warning(text), cx);
                    }
                    if let Some(place) = this.open.take() {
                        this.go(&place, window, cx);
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

    fn leave(&mut self, ended: Ended, window: &mut Window, cx: &mut Context<Self>) {
        if self.shell.take().is_none() {
            return;
        }
        let workspace = Workspace::of(cx);
        self.store.forget(&workspace.account());
        self.store.forget(&workspace.api.address().to_string());
        window.close_all_dialogs(cx);
        // The shell's views may still be on their way out: the workspace ends after them.
        window.defer(cx, |_, cx| Workspace::end(cx));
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

    /// A link of the page: to a place of the workspace that is open, or from one the person is not connected to yet.
    pub fn open_link(&mut self, link: Link, window: &mut Window, cx: &mut Context<Self>) {
        cx.activate(true);
        let here = self.shell.is_some() && *Workspace::of(cx).api.address() == link.address;
        if here {
            if let Some(place) = &link.open {
                self.go(&place.clone(), window, cx);
            }
            return;
        }
        self.open = link.open.clone();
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
        match &self.shell {
            Some((shell, _)) if !asks => div().size_full().child(shell.clone()),
            _ => {
                let paint = cx.paint();
                column()
                    .size_full()
                    .bg(paint.page)
                    .child(TitleBar::new().bg(paint.page).border_color(paint.page))
                    .child(div().flex_1().min_h_0().child(self.first_run.clone()))
            }
        }
    }
}

/// Speaks a language from the client's first window on.
pub fn speak(language: ows_ui::Language, cx: &mut gpui::App) {
    ows_ui::speak(language, cx);
}

#[cfg(test)]
#[path = "home_tour.rs"]
mod tour;

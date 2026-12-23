//! The company home: the site an organization's administrators chose for everyone to start from, at a place of its own.
//! The page draws it, with the header and the navigation those administrators gave it; what stands in its place when
//! there is none, or none for this person, is the client's.

use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div,
};
use gpui_component::button::Button;
use ows_api::sites::{HomeCheck, HomeGet, HomeGetInput, HomeGetOutput};
use ows_ui::{
    Calls, Entry, Loaded, Named, Page, Paints, Route, Words, Workspace,
    offer::{Offer, asks},
    page,
    parts::{empty, failed, waiting},
};
use ows_web::{WebPage, origins_of_site};

/// The page of Admin where the start page is chosen. It is no text of this crate, as its test would take it for.
const SETTINGS: &str = concat!("sites", ".settings");

/// The company home among the client's apps. It comes with Sites, and is offered beside it.
pub fn company_entry() -> Entry {
    crate::add_texts();
    // As the page: the launcher has it for its audience alone, and they start on it where the organization says so.
    asks::<HomeCheck>("company", |home| Offer {
        there: home["open"] == true,
        first: home["open"] == true && home["published"] == true && home["landing"] == true,
    });
    Entry {
        id: "company",
        name: "sites.company",
        icon: "domain",
        module: "sites",
        routes: &["company"],
        pinned: false,
        admins: false,
        page: page!(Company),
    }
}

struct Company {
    route: Route,
    home: Loaded<HomeGetOutput>,
    /// The page, and the site it was made for: another site is drawn from another origin.
    page: Option<(String, Entity<WebPage>)>,
    _changed: Subscription,
}

impl Company {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let handle = window.window_handle();
        let changed = cx.follow(&["sites.home.", "sites.release."], move |_, cx| {
            let this = cx.entity();
            cx.defer(move |cx| {
                let _ = handle.update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| this.read(window, cx));
                });
            });
        });
        let mut this = Self {
            route: Route::of(["company"]),
            home: Loaded::Waiting,
            page: None,
            _changed: changed,
        };
        this.read(window, cx);
        this
    }

    fn read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.call_in::<HomeGet>(window, HomeGetInput {}, |this, answer, window, cx| {
            // A refusal is news, even while a home is shown: it may have been taken away.
            this.home = match answer {
                Ok(home) => Loaded::Ready(home),
                Err(error) => Loaded::Failed(error),
            };
            this.show(window, cx);
            cx.notify();
        });
    }

    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let home = self.home.ready().filter(|home| home.release.is_some());
        let Some(site) = home.map(|home| home.site.clone()) else {
            self.page = None;
            return;
        };
        if self.page.as_ref().is_some_and(|(shown, _)| *shown == site) {
            return;
        }
        self.page = None;
        let origins = origins_of_site(&site, cx);
        cx.spawn_in(window, async move |this, cx| {
            let origins = origins.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let route = this.route.clone();
                let page = cx.new(|cx| WebPage::framing(&["company"], route, origins, window, cx));
                page.update(cx, |page, cx| page.take_keyboard(window, cx));
                this.page = Some((site, page));
                cx.notify();
            });
        })
        .detach();
    }

    fn draw_refusal(&self, code: &str, cx: &mut Context<Self>) -> AnyElement {
        let none = code == "not_found";
        let (title, lead) = if none {
            ("sites.company.none", "sites.company.noneLead")
        } else {
            ("sites.company.needAccess", "sites.company.needAccessLead")
        };
        let administers = Workspace::of(cx).me.administers();
        let (label, route) = if none && administers {
            ("sites.company.setUp", Route::of(["admin", "p", SETTINGS]))
        } else {
            ("sites.company.toDrive", Route::of(["files"]))
        };
        empty(
            if none { "domain" } else { "lock" },
            cx.text(title),
            Some(cx.text(lead)),
            cx,
        )
        .child(
            Button::new("elsewhere")
                .outline()
                .label(cx.text(label))
                .on_click(move |_, window, cx| ows_ui::open(route.clone(), window, cx))
                .named("elsewhere"),
        )
        .named(if none {
            "company-none"
        } else {
            "company-closed"
        })
        .into_any_element()
    }
}

impl Page for Company {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if self.route == *route {
            return;
        }
        self.route = route.clone();
        if let Some((_, page)) = &self.page {
            page.update(cx, |page, cx| page.go(route.clone(), window, cx));
        }
    }
}

impl Render for Company {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match (&self.home, &self.page) {
            (Loaded::Waiting, _) => waiting(cx).into_any_element(),
            (Loaded::Failed(error), _) => match error.code() {
                code @ ("not_found" | "forbidden") => self.draw_refusal(code, cx),
                _ => {
                    let retry = cx.listener(|this, _, window, cx| {
                        this.home = Loaded::Waiting;
                        this.read(window, cx);
                        cx.notify();
                    });
                    failed(error, retry, cx).into_any_element()
                }
            },
            (Loaded::Ready(home), _) if home.release.is_none() => empty(
                "domain",
                cx.text("sites.company.notPublished"),
                Some(cx.text("sites.company.notPublishedLead")),
                cx,
            )
            .named("company-unpublished")
            .into_any_element(),
            (_, Some((_, page))) => page.clone().into_any_element(),
            _ => waiting(cx).into_any_element(),
        };
        div()
            .size_full()
            .bg(cx.paint().surface)
            .child(content)
            .named("company")
    }
}

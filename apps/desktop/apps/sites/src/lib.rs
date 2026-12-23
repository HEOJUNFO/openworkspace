//! Sites: the person's sites, starting a new one, and everything about one that is not its content: publishing, who
//! sees it, its versions, its visits and what was proposed for it. A site itself is made of web content: the page draws
//! it, and its editor opens as a file does (decision 0138, item 3). The page's app is `modules/sites/client/`.

mod access;
mod company;
mod detail;
mod home;
mod publish;
mod start;

pub use company::company_entry;

use detail::Detail;
use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Context, Div, Entity, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window, div,
};
use gpui_component::input::{Input, InputEvent, InputState};
use ows_api::{
    drive::{FileTrash, FileTrashInput, FileUpdate, FileUpdateInput},
    sites::{ProjectList, ProjectListInput, project_list::Project as Site},
};
use ows_ui::{
    Answer, Calls, Entry, Loaded, Named, Page, Paints, Route, Words, Workspace, page,
    parts::{Ask, column, confirm, heading, icon_button, main_head, toast, toast_problem, waiting},
    workspace::open_in_browser,
};
use ows_web::{WebPage, origins_of_site};

fn add_texts() {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
}

pub fn entry() -> Entry {
    add_texts();
    Entry {
        id: "sites",
        name: "sites.name",
        icon: "web",
        module: "sites",
        routes: &["sites"],
        pinned: false,
        admins: false,
        page: page!(Sites),
    }
}

/// A site as others see it, or a version of its draft.
struct Shown {
    /// Nothing until the workspace said where the site is drawn from.
    page: Option<Entity<WebPage>>,
    route: Route,
    turn: usize,
}
impl Shown {
    /// `sites/view/<site>`, `sites/preview/<site>/<version>` and `sites/<site>` name one.
    fn site(&self) -> Option<&str> {
        match self.route.part(1)? {
            "view" | "preview" => self.route.part(2),
            site => Some(site),
        }
    }
}

pub struct Sites {
    sites: Loaded<Vec<Site>>,
    view: &'static str,
    search: Entity<InputState>,
    whole_gallery: bool,
    detail: Option<Entity<Detail>>,
    shown: Option<Shown>,
    /// A site is being made: a second click makes no second one.
    making: bool,
    turn: usize,
    _subscriptions: Vec<Subscription>,
}

impl Sites {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("sites.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let typed = cx.subscribe(&search, |_, _, event, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        });
        let changed = cx.follow(
            &["sites.", "files.file.", "authorization.access."],
            Self::read,
        );
        let mut this = Self {
            sites: Loaded::Waiting,
            view: "all",
            search,
            whole_gallery: false,
            detail: None,
            shown: None,
            making: false,
            turn: 0,
            _subscriptions: vec![typed, changed],
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<ProjectList>("", ProjectListInput {}, |this, answer, cx| {
            this.sites.take(answer.map(|mut sites| {
                let changed = |site: &Site| site.updated_at.unwrap_or_default();
                sites.sort_by(|one, other| changed(other).total_cmp(&changed(one)));
                sites
            }));
            // What somebody took away has no details any more.
            let gone = this.detail.as_ref().is_some_and(|detail| {
                let id = detail.read(cx).site();
                let sites = this.sites.ready();
                sites.is_some_and(|sites| !sites.iter().any(|site| site.id == id))
            });
            if gone {
                this.detail = None;
            }
            cx.notify();
        });
    }

    fn select(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let same = |open: &Entity<Detail>| open.read(cx).site() == id;
        if self.detail.as_ref().is_some_and(same) {
            return;
        }
        let (this, id) = (cx.entity().downgrade(), id.to_owned());
        self.detail = Some(cx.new(|cx| Detail::new(this, id, window, cx)));
        cx.notify();
    }

    /// Shows a site in the page, in frames of the origin the workspace names for it.
    fn show(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let shown = Shown {
            page: None,
            route: route.clone(),
            turn,
        };
        let origins = origins_of_site(shown.site().unwrap_or_default(), cx);
        self.shown = Some(shown);
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let origins = origins.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(shown) = this.shown.as_mut().filter(|shown| shown.turn == turn) else {
                    return;
                };
                let page = cx.new(|cx| WebPage::framing(&["sites/"], route, origins, window, cx));
                page.update(cx, |page, cx| page.take_keyboard(window, cx));
                shown.page = Some(page);
                cx.notify();
            });
        })
        .detach();
    }

    fn rename(&mut self, site: &Site, window: &mut Window, cx: &mut Context<Self>) {
        let name = site.name.clone();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let (shown, this, id) = (input.clone(), cx.entity(), site.id.clone());
        Ask::new(cx.text("sites.rename"), cx.text("sites.save"))
            .width(420.)
            .open(
                move |_, _| Input::new(&shown).into_any_element(),
                move |window, cx| {
                    let name = input.read(cx).value().trim().to_owned();
                    if name.is_empty() {
                        return false;
                    }
                    let input = FileUpdateInput {
                        id: id.clone(),
                        name: Some(name),
                        ..Default::default()
                    };
                    this.update(cx, |_, cx| {
                        cx.call_in::<FileUpdate>(window, input, |this, answer, window, cx| {
                            this.took(answer.map(|_| ()), "sites.renamed", window, cx);
                        });
                    });
                    true
                },
                window,
                cx,
            );
    }

    fn trash(&mut self, site: &Site, window: &mut Window, cx: &mut Context<Self>) {
        let (this, id) = (cx.entity(), site.id.clone());
        let lead = if site.published.is_some() {
            "sites.trashPublishedLead"
        } else {
            "sites.trashLead"
        };
        confirm(
            cx.text_with("sites.trashNamed", &[("name", (&site.name).into())]),
            cx.text(lead),
            cx.text("sites.trash"),
            true,
            move |window, cx| {
                let input = FileTrashInput { id: id.clone() };
                let id = id.clone();
                this.update(cx, |_, cx| {
                    cx.call_in::<FileTrash>(window, input, move |this, answer, window, cx| {
                        if answer.is_ok()
                            && let Some(open) = &this.detail
                            && open.read(cx).site() == id
                        {
                            this.detail = None;
                        }
                        this.took(answer.map(|_| ()), "sites.trashed", window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn took(
        &mut self,
        answer: Answer<()>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(()) => toast(cx.text(said), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read(cx);
    }

    fn draw_shown(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let site = shown.site().and_then(|site| {
            let mut sites = self.sites.ready()?.iter();
            sites.find(|one| one.id == site || one.address.as_deref() == Some(site))
        });
        let title = match site {
            Some(site) => site.name.clone().into(),
            None => shown
                .page
                .as_ref()
                .map(|page| page.read(cx).title().clone())
                .unwrap_or_default(),
        };
        let edit = site.filter(|site| site.access.can_edit).map(|site| {
            let route = Route::of(["file", &site.id]);
            icon_button("edit", "edit", cx.text("sites.edit"))
                .on_click(move |_, window, cx| ows_ui::open(route.clone(), window, cx))
                .named("edit")
        });
        let route = shown.route.clone();
        let bar = main_head(cx)
            .child(
                icon_button("back", "arrow_back", cx.text("sites.back"))
                    .on_click(|_, window, cx| {
                        ows_ui::open(Route::of(["sites"]), window, cx);
                    })
                    .named("sites-back"),
            )
            .child(div().flex_1().min_w_0().child(heading(title)))
            .children(edit)
            .child(
                icon_button("browser", "open_in_new", cx.text("sites.browser"))
                    .on_click(move |_, _, cx| open_in_browser(&route, cx))
                    .named("browser"),
            );
        column()
            .size_full()
            .bg(paint.surface)
            .child(bar)
            .child(div().flex_1().min_h_0().child(match &shown.page {
                Some(page) => page.clone().into_any_element(),
                None => waiting(cx).into_any_element(),
            }))
            .named("site")
            .into_any_element()
    }
}

/// The address others open the published site at, `<workspace>/s/<name>`.
fn published_at(address: &str, cx: &App) -> String {
    format!("{}/s/{address}", Workspace::of(cx).api.address())
}
fn copy_link(address: &str, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(published_at(address, cx)));
    toast(cx.text("sites.linkCopied"), window, cx);
}

/// A control the tour finds by its name.
fn place(name: impl Into<String>, control: impl IntoElement) -> Div {
    div().relative().child(control).named(name)
}

/// What is said of a time and of who did it: `Dec 23, 9:46 PM · Ada`.
fn by(at: f64, name: &str, cx: &App) -> SharedString {
    use ows_ui::When;
    format!("{} \u{b7} {name}", cx.clock().long(at as i64)).into()
}

impl Page for Sites {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if route.part(1).is_some() {
            return self.show(route.clone(), window, cx);
        }
        self.shown = None;
        cx.notify();
    }
}

impl Render for Sites {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.shown {
            Some(shown) => self.draw_shown(shown, cx),
            None => self.draw_home(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("lib.rs"),
                include_str!("access.rs"),
                include_str!("company.rs"),
                include_str!("detail.rs"),
                include_str!("home.rs"),
                include_str!("publish.rs"),
                include_str!("start.rs"),
            ],
            &["sites."],
        );
    }

    #[test]
    fn a_route_names_its_site() {
        let of = |link: &str| {
            let route = Route::parse(link, "http://127.0.0.1").expect("a route");
            let shown = Shown {
                page: None,
                route,
                turn: 0,
            };
            shown.site().map(str::to_owned)
        };
        assert_eq!(of("#/sites/view/s1/about"), Some("s1".into()));
        assert_eq!(of("#/sites/preview/s1/3"), Some("s1".into()));
        assert_eq!(of("#/sites/s1"), Some("s1".into()));
        assert_eq!(of("#/sites"), None);
    }
}

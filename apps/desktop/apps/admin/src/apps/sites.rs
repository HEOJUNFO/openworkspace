//! Sites: the company home, which is one Site that belongs to the organization: which it is, its name, logo and
//! colors, the links in its header, who may open it and who publishes it.

use crate::common::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::Rgba;
use ows_api::{
    drive::{AdminFileSearch, AdminFileSearchInput},
    sites::{
        HomeAudienceSet, HomeAudienceSetInput, HomeDesignate, HomeDesignateInput,
        HomeNavigationSet, HomeNavigationSetInput, HomePublishersSet, HomePublishersSetInput,
        HomeSettingsGet, HomeSettingsGetInput, HomeSettingsGetOutput as Home, HomeUpdate,
        HomeUpdateInput,
        access_get::Subject,
        access_grant::Subject as NewSubject,
        home_get::NavigationItem,
        home_navigation_set::Item,
        home_update::{Logo, Theme as NewTheme},
    },
};
use ows_ui::picture::picture;
use serde_json::json;
use std::fs;

type Page = Board<Sites>;
/// The kind of resource a link to a file in Drive names.
const FILE: &str = "drive.file";
const MOST_LINKS: usize = 50;

pub struct Sites;
impl Made for Sites {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

/// Where a link leads: what kind of thing, and which.
fn leads_to(target: &Value) -> (&'static str, String) {
    let text = |at: &str| {
        target
            .pointer(at)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    if let Some(page) = text("/page") {
        return ("page", page);
    }
    match text("/url") {
        Some(url) => ("url", url),
        None => ("file", text("/resource/id").unwrap_or_default()),
    }
}
fn target(kind: &str, value: &str) -> Value {
    match kind {
        "page" => json!({ "page": value }),
        "url" => json!({ "url": value }),
        _ => json!({ "resource": { "type": FILE, "id": file_of(value) } }),
    }
}
fn links(home: &Home) -> Vec<Item> {
    let links = home.navigation.iter().map(|one| Item {
        label: one.label.clone(),
        target: one.target.clone(),
    });
    links.collect()
}

impl Sheet for Sites {
    type Read = Option<Home>;
    const FOLLOWS: &'static [&'static str] = &["sites."];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| {
            match api.call::<HomeSettingsGet>(&HomeSettingsGetInput {}) {
                Ok(home) => Ok(Some(home)),
                // Nothing was designated yet, which is a state of the page and no fault.
                Err(CallError::Refused(refused)) if refused.code == "not_found" => Ok(None),
                Err(error) => Err(error),
            }
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.sites.admin.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.sites.admin.lead"))
    }
    fn actions(_: &Page, _: &Self::Read, cx: &mut Context<Page>) -> Parts {
        vec![also(
            "sites",
            "admin.sites.admin.goToSites",
            cx,
            |_, window, cx| {
                open(Route::of(["sites"]), window, cx);
            },
        )]
    }
    fn draw(board: &Page, home: &Self::Read, window: &mut Window, cx: &mut Context<Page>) -> Body {
        let mut parts = vec![draw_site(home.as_ref(), cx)];
        if let Some(home) = home {
            parts.push(draw_look(home, window, cx));
            parts.push(draw_links(board, home, cx));
            parts.push(draw_people(home, true, cx));
            parts.push(draw_people(home, false, cx));
        }
        Body::Parts(parts)
    }
}
fn draw_site(home: Option<&Home>, cx: &mut Context<Page>) -> AnyElement {
    let label = match home {
        Some(_) => "admin.sites.admin.designateAnother",
        None => "admin.sites.admin.designate",
    };
    let mut actions = vec![also("designate", label, cx, designate)];
    if home.is_some_and(|home| home.available) {
        // A Site is a page of the web, which the browser shows.
        actions.push(also("open", "admin.sites.admin.open", cx, |_, _, cx| {
            open_in_browser(&Route::of(["company"]), cx);
        }));
    }
    let title = cx.text("admin.sites.admin.site");
    let part = block(
        title,
        Some(cx.text("admin.sites.admin.siteHint")),
        actions,
        cx,
    );
    let Some(home) = home else {
        let none = quiet(cx.text("admin.sites.admin.notDesignated"), cx);
        return part.child(none).into_any_element();
    };
    let name = Some(home.site_name.clone()).filter(|name| !name.is_empty());
    let name = name.map(SharedString::from);
    let mut said = vec![];
    if let Some(drive) = &home.drive {
        said.push(with(
            "admin.sites.admin.inDrive",
            "drive",
            drive.name.clone(),
            cx,
        ));
    }
    let release = home.release.as_ref().and_then(|release| {
        let number = release.get("number")?.as_i64()?;
        let at = release.get("publishedAt")?;
        let at = at.as_f64().map(|ms| when(Some(ms), cx));
        Some([
            ("number", number.to_string().into()),
            ("when", at.unwrap_or_default().to_string().into()),
        ])
    });
    said.push(match release {
        Some(given) => cx.text_with("admin.sites.admin.release", &given),
        None => cx.text("admin.sites.admin.notPublished"),
    });
    let by = home.designated_by.name.clone();
    said.push(with("admin.sites.admin.designatedBy", "name", by, cx));
    let gone = (!home.available).then(|| {
        note(
            "warning",
            cx.text("admin.sites.admin.siteUnavailable"),
            Tone::Bad,
            cx,
        )
    });
    let said = said.into_iter().map(|said| quiet(said, cx));
    part.child(name.unwrap_or_else(|| cx.text("admin.sites.admin.siteGone")))
        .children(gone)
        .children(said)
        .into_any_element()
}
fn designate(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let work = |api: &Api| {
        api.call::<AdminFileSearch>(&AdminFileSearchInput {
            kind: Some("site".into()),
            trashed: Some(false),
            limit: Some(100),
            ..Default::default()
        })
    };
    board.act_then(window, cx, work, |board, files, window, cx| {
        let now = board
            .read
            .ready()
            .and_then(Option::as_ref)
            .map(|home| home.site.clone());
        let files = files
            .into_iter()
            .filter(|file| Some(&file.id) != now.as_ref());
        let files = files.map(|file| {
            Choice::from((file.id, file.name)).with(file.owner.name.unwrap_or_default())
        });
        let files: Vec<Choice> = files.collect();
        if files.is_empty() {
            return toast(cx.text("admin.sites.admin.noSites"), window, cx);
        }
        let form = Form::new(window, cx, |form| {
            form.note("admin.sites.admin.designateHint")
                .pick("site", "admin.sites.admin.sitesFound", "", files)
                .needed();
        });
        let label = "admin.sites.admin.designate";
        let ask = asking(label, label, cx);
        board.ask(
            ask,
            form,
            "admin.companyHome.designated",
            window,
            cx,
            |api, given| {
                api.call::<HomeDesignate>(&HomeDesignateInput {
                    site: given.text("site"),
                    ..Default::default()
                })
            },
        );
    });
}
fn draw_look(home: &Home, window: &mut Window, cx: &mut Context<Page>) -> AnyElement {
    let change = also("look", "admin.sites.admin.change", cx, change_look);
    let logo = home
        .logo
        .as_ref()
        .and_then(|logo| picture(logo, window, cx));
    let edge = cx.paint().outline_variant;
    let swatch = |color: &str| {
        let ink = Rgba::try_from(color).ok()?;
        let color = SharedString::from(color.to_owned());
        let square = div()
            .size_5()
            .rounded_sm()
            .border_1()
            .border_color(edge)
            .bg(ink);
        Some(row().gap_2().child(square).child(color))
    };
    let colors = [Some(&home.theme.primary), home.theme.surface.as_ref()];
    let colors: Vec<_> = colors
        .into_iter()
        .flatten()
        .filter_map(|color| swatch(color))
        .collect();
    let title = cx.text("admin.sites.admin.look");
    let lead = cx.text("admin.sites.admin.lookHint");
    let look = row()
        .gap_4()
        .children(logo.map(|logo| logo.h_8()))
        .child(home.name.clone())
        .children(colors);
    block(title, Some(lead), vec![change], cx)
        .child(look)
        .into_any_element()
}
fn change_look(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(home)) = board.read.ready() else {
        return;
    };
    let size = (home.logo_bytes / 1024).to_string();
    let limit = with("admin.sites.admin.logoHint", "size", size.clone(), cx);
    let too_large = with("admin.sites.admin.logoTooLarge", "size", size, cx);
    let surface = home.theme.surface.clone();
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.sites.admin.name", &home.name)
            .needed()
            .file("logo", "admin.sites.admin.logo")
            .note_of(limit);
        if home.logo.is_some() {
            form.yes("without", "admin.sites.admin.removeLogo", false);
        }
        form.line("primary", "admin.sites.admin.primary", &home.theme.primary)
            .needed()
            .hint("#1a73e8")
            .yes("own", "admin.sites.admin.ownSurface", surface.is_some())
            .line(
                "surface",
                "admin.sites.admin.surface",
                surface.as_deref().unwrap_or("#ffffff"),
            )
            .when("own", &["true"]);
    });
    let (version, largest) = (home.version, home.logo_bytes);
    let ask = asking("admin.sites.admin.look", "ui.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let logo = match given.file("logo") {
            _ if given.yes("without") => Some(None),
            Some(path) => {
                let content = fs::read(&path).map_err(|_| gone(too_large.clone()))?;
                if content.len() as i64 > largest {
                    return Err(gone(too_large.clone()));
                }
                Some(Some(Logo {
                    r#type: None,
                    content: STANDARD.encode(content),
                }))
            }
            None => None,
        };
        api.call::<HomeUpdate>(&HomeUpdateInput {
            name: given.some("name"),
            logo,
            theme: Some(NewTheme {
                primary: given.text("primary"),
                surface: given.some("surface").filter(|_| given.yes("own")),
            }),
            expected_version: Some(version),
        })
    });
}
fn set_links(board: &mut Page, items: Vec<Item>, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(home)) = board.read.ready() else {
        return;
    };
    let input = HomeNavigationSetInput {
        items,
        expected_version: Some(home.version),
    };
    board.act("ui.saved", window, cx, move |api| {
        api.call::<HomeNavigationSet>(&input)
    });
}
fn draw_links(board: &Page, home: &Home, cx: &mut Context<Page>) -> AnyElement {
    let mut actions = vec![];
    if home.navigation.len() < MOST_LINKS {
        actions.push(also(
            "link",
            "admin.sites.addItem",
            cx,
            |board, window, cx| {
                change_link(board, None, window, cx);
            },
        ));
    }
    let title = cx.text("admin.sites.admin.navigation");
    let lead = cx.text("admin.sites.admin.navigationHint");
    let part = block(title, Some(lead), actions, cx);
    if home.navigation.is_empty() {
        let none = quiet(cx.text("admin.sites.admin.noNavigation"), cx);
        return part.child(none).into_any_element();
    }
    let last = home.navigation.len() - 1;
    let rows = home.navigation.iter().enumerate();
    let rows = rows.map(|(at, link)| draw_link(board, link, at, last, cx));
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn draw_link(
    board: &Page,
    link: &NavigationItem,
    at: usize,
    last: usize,
    cx: &mut Context<Page>,
) -> AnyElement {
    let mut back = vec![];
    let ways = [
        (
            at > 0,
            "arrow_upward",
            "admin.category.up",
            at.wrapping_sub(1),
        ),
        (at < last, "arrow_downward", "admin.category.down", at + 1),
    ];
    for (may, icon, label, to) in ways {
        if may {
            back.push(tool(
                format!("{icon} {at}"),
                icon,
                label,
                board,
                cx,
                move |board, window, cx| {
                    let Some(Some(home)) = board.read.ready() else {
                        return;
                    };
                    let mut items = links(home);
                    items.swap(at, to);
                    set_links(board, items, window, cx);
                },
            ));
        }
    }
    let label = "admin.sites.admin.change";
    back.push(tool(
        format!("change {at}"),
        "edit",
        label,
        board,
        cx,
        move |board, window, cx| {
            change_link(board, Some(at), window, cx);
        },
    ));
    let label = "admin.sites.admin.remove";
    back.push(tool(
        format!("remove {at}"),
        "close",
        label,
        board,
        cx,
        move |board, window, cx| {
            let Some(Some(home)) = board.read.ready() else {
                return;
            };
            let mut items = links(home);
            items.remove(at);
            set_links(board, items, window, cx);
        },
    ));
    let (kind, value) = leads_to(&link.target);
    let under = with(
        &format!("admin.sites.admin.leadsTo.{kind}"),
        "value",
        value,
        cx,
    );
    line(None, link.label.clone(), [under], back, cx).into_any_element()
}
fn change_link(board: &mut Page, at: Option<usize>, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(home)) = board.read.ready() else {
        return;
    };
    let now = at.and_then(|at| home.navigation.get(at));
    let (kind, value) = now.map_or(("page", String::new()), |link| leads_to(&link.target));
    let label = now.map(|link| link.label.clone()).unwrap_or_default();
    let kinds = choices("admin.sites.admin.kind.", ["page", "url", "file"], cx);
    let value = |of: &str| {
        if of == kind {
            value.clone()
        } else {
            String::new()
        }
    };
    let (page, url, file) = (value("page"), value("url"), value("file"));
    let hint = cx.text("admin.sites.admin.placeholder.file");
    let form = Form::new(window, cx, |form| {
        form.line("label", "admin.sites.admin.label", &label)
            .needed()
            .one("kind", "admin.companyHome.leads", kind, kinds)
            .line("page", "admin.sites.admin.kind.page", &page)
            .needed()
            .hint("index.html")
            .when("kind", &["page"])
            .line("url", "admin.sites.admin.kind.url", &url)
            .needed()
            .hint("https://")
            .when("kind", &["url"])
            .line("file", "admin.sites.admin.kind.file", &file)
            .needed()
            .hint(hint)
            .when("kind", &["file"])
            .note("admin.sites.admin.fileHint")
            .when("kind", &["file"]);
    });
    let (items, version) = (links(home), home.version);
    let title = if at.is_some() {
        "admin.companyHome.link"
    } else {
        "admin.sites.addItem"
    };
    let ask = asking(title, "ui.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let kind = given.text("kind");
        let item = Item {
            label: given.text("label"),
            target: target(&kind, given.text(&kind).trim()),
        };
        let mut items = items.clone();
        match at.and_then(|at| items.get_mut(at)) {
            Some(place) => *place = item,
            None => items.push(item),
        }
        api.call::<HomeNavigationSet>(&HomeNavigationSetInput {
            items,
            expected_version: Some(version),
        })
    });
}
/// Who may open the published home, or who publishes it.
fn draw_people(home: &Home, audience: bool, cx: &mut Context<Page>) -> AnyElement {
    let (id, title, lead, none, now) = if audience {
        (
            "audience",
            "admin.sites.admin.audience",
            "admin.sites.admin.audienceHint",
            "admin.sites.admin.audienceNone",
            &home.audience,
        )
    } else {
        (
            "publishers",
            "admin.sites.admin.publishers",
            "admin.sites.admin.publishersHint",
            "admin.sites.admin.publishersNone",
            &home.publishers,
        )
    };
    let actions = if home.available {
        vec![also(
            id,
            "admin.sites.admin.change",
            cx,
            move |board, window, cx| {
                change_people(board, audience, window, cx);
            },
        )]
    } else {
        vec![]
    };
    let part = block(cx.text(title), Some(cx.text(lead)), actions, cx);
    if now.is_empty() {
        return part.child(quiet(cx.text(none), cx)).into_any_element();
    }
    let names = now.iter().map(|one| match (one.kind.as_str(), &one.id) {
        ("group", Some(id)) => Known::group(id, cx).to_string(),
        ("user", Some(id)) => Known::person(id, cx).to_string(),
        _ => cx.text("admin.sites.admin.everyone").to_string(),
    });
    part.child(names.collect::<Vec<_>>().join(", "))
        .into_any_element()
}
fn change_people(board: &mut Page, audience: bool, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(home)) = board.read.ready() else {
        return;
    };
    let now = if audience {
        &home.audience
    } else {
        &home.publishers
    };
    let ids = |kind: &str| {
        let of = now.iter().filter(|one| one.kind == kind);
        of.filter_map(|one| one.id.clone()).collect::<Vec<_>>()
    };
    let chosen = whom(&ids("user"), &ids("group"), cx);
    let everyone = now.iter().any(|one: &Subject| one.kind == "members");
    let form = Form::new(window, cx, |form| {
        if audience {
            form.yes("everyone", "admin.sites.admin.everyoneHint", everyone);
        }
        form.people("who", "admin.services.some", |people| {
            people
                .finds(&["person", "group"], &["directory", "group"])
                .having(chosen)
        });
    });
    let title = if audience {
        "admin.sites.admin.audience"
    } else {
        "admin.sites.admin.publishers"
    };
    let ask = asking(title, "ui.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let (people, groups) = people_and_groups(given.people("who"));
        let subject = |kind: &'static str| {
            move |id: String| NewSubject {
                kind: kind.into(),
                id: Some(id),
            }
        };
        let everyone = given.yes("everyone").then(|| NewSubject {
            kind: "members".into(),
            id: None,
        });
        let people = people.into_iter().map(subject("user"));
        let groups = groups.into_iter().map(subject("group"));
        let subjects: Vec<_> = everyone.into_iter().chain(groups).chain(people).collect();
        if audience {
            api.call::<HomeAudienceSet>(&HomeAudienceSetInput { subjects })?;
        } else {
            api.call::<HomePublishersSet>(&HomePublishersSetInput { subjects })?;
        }
        Ok(())
    });
}

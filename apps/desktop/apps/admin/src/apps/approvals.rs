//! Approvals: the business categories that templates and files share, in the order people see them. Templates and the
//! analytics belong to the app itself, which this page leads to.

use crate::common::*;
use ows_api::{
    Capability,
    approvals::{CategoryChange, CategoryChangeInput, CategoryList},
};
use serde::Deserialize;
use serde_json::json;

type Page = Board<Approvals>;
/// The pictures a category may have, by the names the server knows, with ours.
const ICONS: [(&str, &str); 10] = [
    ("folder", "folder"),
    ("people", "group"),
    ("money", "payments"),
    ("cart", "shopping_cart"),
    ("office", "corporate_fare"),
    ("shield", "shield"),
    ("travel", "travel_explore"),
    ("project", "folder_managed"),
    ("key", "key"),
    ("tag", "label"),
];

/// What the catalog holds, which its capability describes as an object alone.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Catalog {
    revision: i64,
    categories: Vec<Category>,
    can_manage: bool,
    can_analyze: bool,
}
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Category {
    id: String,
    name: String,
    icon: String,
    enabled: bool,
    template_count: Option<i64>,
    merged_into: Option<String>,
}

pub struct Approvals;
impl Made for Approvals {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}
fn change(api: &Api, input: &CategoryChangeInput) -> Answer<()> {
    api.call_value(
        CategoryChange::ID,
        &serde_json::to_value(input).unwrap_or_default(),
    )?;
    Ok(())
}

impl Sheet for Approvals {
    type Read = Catalog;
    const FOLLOWS: &'static [&'static str] = &["approvals."];

    fn read(&self, _: &Route, _: &App) -> Reading<Catalog> {
        reading(|api| {
            let catalog = api.call_value(CategoryList::ID, &json!({}))?;
            Ok(serde_json::from_value(catalog).unwrap_or_default())
        })
    }
    fn title(&self, _: Option<&Catalog>, cx: &App) -> SharedString {
        cx.text("admin.page.approvals.management")
    }
    fn actions(_: &Page, read: &Catalog, cx: &mut Context<Page>) -> Parts {
        let to = |part: &'static str, label: &str, cx: &Context<Page>| {
            also(part, label, cx, move |_, window, cx| {
                open(Route::of(["approvals", part]), window, cx);
            })
        };
        let mut actions = vec![to("templates", "admin.approvals.nav.templates", cx)];
        if read.can_analyze {
            actions.push(to("analytics", "admin.approvals.analytics", cx));
        }
        if Known::may(admin!("roles.manage"), cx) {
            let label = "admin.approvals.adminRoles";
            actions.push(also("roles", label, cx, |_, window, cx| {
                go("console.roles", window, cx);
            }));
        }
        if read.can_manage {
            let label = "admin.approvals.catalog.create";
            actions.push(first("create", label, cx, |board, window, cx| {
                edit(board, None, window, cx);
            }));
        }
        actions
    }
    fn draw(board: &Page, read: &Catalog, _: &mut Window, cx: &mut Context<Page>) -> Body {
        if !read.can_manage {
            let none = quiet(cx.text("admin.approvals.noCategories"), cx);
            return Body::Parts(vec![none.into_any_element()]);
        }
        let last = read.categories.len().saturating_sub(1);
        let rows = read.categories.iter().enumerate();
        let rows = rows.map(|(at, one)| draw_category(board, read, one, at == 0, at == last, cx));
        let rows = rows.collect();
        let title = cx.text("admin.approvals.categories");
        let lead = cx.text("admin.approvals.catalog.lead");
        let part = block(title, Some(lead), vec![], cx).child(lines(rows, cx));
        let history = quiet(cx.text("admin.approvals.catalog.history"), cx);
        Body::Parts(vec![part.child(history).into_any_element()])
    }
}
fn draw_category(
    board: &Page,
    read: &Catalog,
    one: &Category,
    is_first: bool,
    is_last: bool,
    cx: &mut Context<Page>,
) -> AnyElement {
    let picture = ICONS.iter().find(|(name, _)| *name == one.icon);
    let picture = symbol(picture.map_or("label", |(_, icon)| *icon)).into_any_element();
    let into = one.merged_into.as_ref();
    if let Some(into) = into.and_then(|id| read.categories.iter().find(|one| one.id == *id)) {
        let under = with(
            "admin.approvals.catalog.merged",
            "name",
            into.name.clone(),
            cx,
        );
        return line(Some(picture), one.name.clone(), [under], vec![], cx).into_any_element();
    }
    let used = one.template_count.unwrap_or_default();
    let under = if one.enabled {
        cx.text_with("admin.approvals.catalog.usage", &[("count", used.into())])
    } else {
        cx.text("admin.approvals.catalog.inactive")
    };
    let revision = read.revision;
    let act = |action: &'static str, picture, label: &str, cx: &mut Context<Page>| {
        let id = one.id.clone();
        tool(
            format!("{action} {id}"),
            picture,
            label,
            board,
            cx,
            move |board, window, cx| {
                let input = CategoryChangeInput {
                    revision,
                    id: Some(id.clone()),
                    action: action.into(),
                    ..Default::default()
                };
                board.act("admin.approvals.catalog.saved", window, cx, move |api| {
                    change(api, &input)
                });
            },
        )
    };
    let mut back = vec![];
    if !is_first {
        back.push(act("up", "arrow_upward", "admin.category.up", cx));
    }
    if !is_last {
        back.push(act("down", "arrow_downward", "admin.category.down", cx));
    }
    let now = one.clone();
    let label = "admin.approvals.catalog.edit";
    back.push(tool(
        format!("edit {}", one.id),
        "edit",
        label,
        board,
        cx,
        move |board, window, cx| {
            edit(board, Some(now.clone()), window, cx);
        },
    ));
    let active = read
        .categories
        .iter()
        .filter(|one| one.enabled && one.merged_into.is_none());
    let active: Vec<_> = active.cloned().collect();
    let others: Vec<_> = active
        .iter()
        .filter(|other| other.id != one.id)
        .cloned()
        .collect();
    if !others.is_empty() {
        let (now, label) = (one.clone(), "admin.approvals.catalog.merge");
        back.push(tool(
            format!("merge {}", one.id),
            "forward",
            label,
            board,
            cx,
            move |board, window, cx| {
                merge(board, &now, &others, revision, window, cx);
            },
        ));
    }
    // One that templates use, or the last there is, cannot be hidden.
    if one.enabled && used == 0 && active.len() > 1 {
        let now = one.clone();
        let label = "admin.approvals.catalog.disable";
        back.push(tool(
            format!("disable {}", one.id),
            "block",
            label,
            board,
            cx,
            move |board, window, cx| {
                let words = (
                    cx.text("admin.approvals.catalog.disable"),
                    with(
                        "admin.approvals.catalog.confirmDisable",
                        "name",
                        now.name.clone(),
                        cx,
                    ),
                    cx.text("admin.approvals.catalog.disable"),
                );
                let input = CategoryChangeInput {
                    revision,
                    id: Some(now.id.clone()),
                    action: "disable".into(),
                    ..Default::default()
                };
                let said = "admin.approvals.catalog.saved";
                board.sure(words, true, said, window, cx, move |api| {
                    change(api, &input)
                });
            },
        ));
    } else if !one.enabled {
        back.push(act("enable", "check", "admin.approvals.catalog.enable", cx));
    }
    line(Some(picture), one.name.clone(), [under], back, cx).into_any_element()
}
fn edit(board: &mut Page, now: Option<Category>, window: &mut Window, cx: &mut Context<Page>) {
    let Some(revision) = board.read.ready().map(|read| read.revision) else {
        return;
    };
    let icons = ICONS.map(|(name, _)| {
        let id = format!("admin.approvals.icon.{name}");
        Choice::from((name, cx.text(&id)))
    });
    let (name, icon) = match &now {
        Some(one) => (one.name.clone(), one.icon.clone()),
        None => (String::new(), "tag".into()),
    };
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.approvals.catalog.name", &name)
            .needed()
            .pick("icon", "admin.approvals.catalog.icon", &icon, icons.into());
    });
    let (title, action) = match now {
        Some(_) => ("admin.approvals.catalog.edit", "edit"),
        None => ("admin.approvals.catalog.create", "create"),
    };
    let id = now.map(|one| one.id);
    let ask = asking(title, "ui.save", cx);
    let said = "admin.approvals.catalog.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        change(
            api,
            &CategoryChangeInput {
                revision,
                id: id.clone(),
                name: given.some("name"),
                icon: given.some("icon"),
                action: action.into(),
                target: None,
            },
        )
    });
}
/// Moves what a category holds into another, which cannot be taken apart again.
fn merge(
    board: &mut Page,
    one: &Category,
    others: &[Category],
    revision: i64,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let given = [
        ("name", one.name.clone().into()),
        ("count", one.template_count.unwrap_or_default().into()),
    ];
    let hint = cx.text_with("admin.approvals.catalog.mergeHint", &given);
    let others = others
        .iter()
        .map(|one| Choice::from((one.id.clone(), one.name.clone())));
    let form = Form::new(window, cx, |form| {
        form.note_of(hint)
            .pick(
                "target",
                "admin.approvals.catalog.target",
                "",
                others.collect(),
            )
            .needed();
    });
    let title = "admin.approvals.catalog.merge";
    let ask = Ask {
        danger: true,
        ..asking(title, title, cx)
    };
    let (id, said) = (one.id.clone(), "admin.approvals.catalog.saved");
    board.ask(ask, form, said, window, cx, move |api, given| {
        change(
            api,
            &CategoryChangeInput {
                revision,
                id: Some(id.clone()),
                target: given.some("target"),
                action: "merge".into(),
                ..Default::default()
            },
        )
    });
}

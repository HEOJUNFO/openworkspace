//! Account, Start page: the app that opens first, for the organization and for groups, and whether members choose
//! their own.

use crate::{common::*, settings::value::start_pages};
use gpui_component::switch::Switch;
use ows_api::workspace::{
    StartpageGet, StartpageGetInput, StartpageGetOutput as View, StartpageSet, StartpageSetInput,
    startpage_get::GroupOverride,
};

const SAVED: &str = "admin.startPage.saved";

pub struct StartPage;
impl Made for StartPage {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

fn page_name(page: &str, cx: &App) -> SharedString {
    let choices = start_pages(true, cx);
    let choice = choices.into_iter().find(|choice| choice.value == page);
    choice.map_or_else(|| page.to_owned().into(), |choice| choice.name)
}
/// The input that changes nothing, for the organization or for one group.
fn for_scope(scope: &str) -> StartpageSetInput {
    StartpageSetInput {
        scope: scope.into(),
        ..Default::default()
    }
}

fn change_default(
    board: &mut Board<StartPage>,
    now: &View,
    window: &mut Window,
    cx: &mut Context<Board<StartPage>>,
) {
    let pages = start_pages(now.company_home_available, cx);
    let page = current(now).to_owned();
    let form = Form::new(window, cx, |form| {
        form.one("page", "admin.startPage.title", &page, pages)
            .help("admin.startPage.organizationDefaultHint");
    });
    let ask = asking("admin.startPage.organizationDefault", "admin.save", cx);
    board.ask(ask, form, SAVED, window, cx, |api, given| {
        api.call::<StartpageSet>(&StartpageSetInput {
            target: Some(given.some("page")),
            ..for_scope("organization")
        })
    });
}
/// The page that opens for the organization: nothing chosen is Drive, or the organization's own page.
fn current(view: &View) -> &str {
    match view.organization_default.as_str() {
        "" if view.company_home_available && view.start_page == "company" => "company",
        "" => "drive",
        chosen => chosen,
    }
}
fn change_group(
    board: &mut Board<StartPage>,
    now: &View,
    one: Option<GroupOverride>,
    window: &mut Window,
    cx: &mut Context<Board<StartPage>>,
) {
    let pages = start_pages(now.company_home_available, cx);
    let taken = now.group_overrides.iter().flatten();
    let taken: Vec<_> = taken.map(|taken| taken.group_id.clone()).collect();
    let groups = Known::of(cx).groups.clone().into_iter();
    let groups: Vec<_> = groups
        .filter(|group| !taken.contains(&group.value))
        .collect();
    if one.is_none() && groups.is_empty() {
        return toast(cx.text("admin.startPages.noGroups"), window, cx);
    }
    let page = one.as_ref().map_or("drive", |one| &one.target).to_owned();
    let fixed = one.as_ref().map(|one| one.group_id.clone());
    let form = Form::new(window, cx, |form| {
        if fixed.is_none() {
            form.pick("group", "admin.startPage.groupColumn", "", groups)
                .needed();
        }
        form.one("page", "admin.startPage.targetColumn", &page, pages);
    });
    let ask = match &one {
        Some(one) => {
            let title = with(
                "admin.startPage.groupTargetLabel",
                "group",
                &one.group_name,
                cx,
            );
            Ask::new(title, cx.text("admin.save")).width(520.)
        }
        None => asking("admin.startPage.addGroupOverride", "admin.save", cx),
    };
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let group = fixed.clone().unwrap_or_else(|| given.text("group"));
        api.call::<StartpageSet>(&StartpageSetInput {
            group_id: Some(group),
            target: Some(given.some("page")),
            ..for_scope("group")
        })
    });
}

impl Sheet for StartPage {
    type Read = View;
    const FOLLOWS: &'static [&'static str] = &[admin!("startpage")];

    fn read(&self, _: &Route, _: &App) -> Reading<View> {
        reading(|api| api.call::<StartpageGet>(&StartpageGetInput {}))
    }
    fn title(&self, _: Option<&View>, cx: &App) -> SharedString {
        cx.text("admin.startPage.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.startPage.lead"))
    }
    fn draw(
        board: &Board<Self>,
        view: &View,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let now = view.clone();
        let edit = also("change", "admin.change", cx, move |board, window, cx| {
            change_default(board, &now, window, cx);
        });
        let default = block(
            cx.text("admin.startPage.organizationDefault"),
            Some(cx.text("admin.startPage.organizationDefaultHint")),
            vec![edit],
            cx,
        )
        .child(facts(
            vec![(
                cx.text("admin.startPage.title"),
                page_name(current(view), cx),
            )],
            cx,
        ))
        .into_any_element();
        let allow = Switch::new("personal")
            .checked(view.personal_allowed)
            .disabled(board.busy)
            .accessibility_label(cx.text("admin.startPage.allowPersonal"))
            .on_click(cx.listener(|board, on: &bool, window, cx| {
                let input = StartpageSetInput {
                    personal_allowed: Some(*on),
                    ..for_scope("organization")
                };
                board.act(SAVED, window, cx, move |api| {
                    api.call::<StartpageSet>(&input)
                });
            }));
        let allow = div()
            .relative()
            .child(allow)
            .named("personal")
            .into_any_element();
        let personal = block(cx.text("admin.startPage.personalHeading"), None, vec![], cx)
            .child(line(
                None,
                cx.text("admin.startPage.allowPersonal"),
                [cx.text("admin.startPage.personalHint")],
                vec![allow],
                cx,
            ))
            .into_any_element();
        Body::Parts(vec![default, personal, draw_groups(view, cx)])
    }
}
fn draw_groups(view: &View, cx: &mut Context<Board<StartPage>>) -> AnyElement {
    let now = view.clone();
    let add = also(
        "add-group",
        "admin.startPage.addGroupOverride",
        cx,
        move |board, window, cx| change_group(board, &now, None, window, cx),
    );
    let groups = view.group_overrides.clone().unwrap_or_default();
    let order: Vec<_> = groups.iter().map(|group| group.group_id.clone()).collect();
    let rows = groups.into_iter().enumerate().map(|(at, group)| {
        let moved = |to: Option<usize>, icon: &'static str, label: &str| {
            let mut order = order.clone();
            let to = to.filter(|to| *to < order.len());
            if let Some(to) = to {
                order.swap(at, to);
            }
            let name = SharedString::from(format!("{icon} {}", group.group_id));
            icon_button(name, icon, cx.text(label))
                .disabled(to.is_none())
                .on_click(cx.listener(move |board, _, window, cx| {
                    let input = StartpageSetInput {
                        group_order: Some(order.clone()),
                        ..for_scope("organization")
                    };
                    board.act(SAVED, window, cx, move |api| {
                        api.call::<StartpageSet>(&input)
                    });
                }))
                .named(format!("{icon} {at}"))
                .into_any_element()
        };
        let (now, one) = (view.clone(), group.clone());
        let id = SharedString::from(format!("edit {}", group.group_id));
        let edit = icon_button(id, "edit", cx.text("admin.change"))
            .on_click(cx.listener(move |board, _, window, cx| {
                change_group(board, &now, Some(one.clone()), window, cx);
            }))
            .named(format!("edit {at}"))
            .into_any_element();
        let taken = group.group_id.clone();
        let id = SharedString::from(format!("remove {}", group.group_id));
        let remove = icon_button(id, "close", cx.text("admin.startPage.remove"))
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = StartpageSetInput {
                    group_id: Some(taken.clone()),
                    target: Some(None),
                    ..for_scope("group")
                };
                board.act(SAVED, window, cx, move |api| {
                    api.call::<StartpageSet>(&input)
                });
            }))
            .named(format!("remove {at}"))
            .into_any_element();
        let back = vec![
            moved(at.checked_sub(1), "arrow_upward", "admin.startPage.moveUp"),
            moved(Some(at + 1), "arrow_downward", "admin.startPage.moveDown"),
            edit,
            remove,
        ];
        let front = div()
            .w(px(20.))
            .child(format!("{}", at + 1))
            .into_any_element();
        let page = page_name(&group.target, cx);
        line(Some(front), group.group_name.clone(), [page], back, cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("admin.startPage.noGroupOverrides"), cx));
    block(
        cx.text("admin.startPage.groupOverrides"),
        Some(cx.text("admin.startPage.groupOverridesHint")),
        vec![add],
        cx,
    )
    .children(none)
    .child(lines(rows, cx))
    .into_any_element()
}

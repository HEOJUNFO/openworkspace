//! Directory, Departments: the tree on the left, where one is dragged into another, and the department on the right.

use super::unit::Unit;
use crate::{common::*, known::path_words};
use gpui::{ClickEvent, ElementId, Role, UniformListScrollHandle, uniform_list};
use gpui_component::input::{Input, InputEvent, InputState};
use ows_api::organization::{
    DepartmentArchive, DepartmentArchiveInput, DepartmentCreate, DepartmentCreateInput,
    DepartmentList, DepartmentListInput, DepartmentMove, DepartmentMoveInput,
    department_get::Department,
};
use std::{collections::BTreeMap, rc::Rc, sync::Arc};

pub struct Units {
    search: Entity<InputState>,
    archived: bool,
    /// What the person opened or closed; the rest is open where the tree is small.
    folds: BTreeMap<String, bool>,
    scroll: UniformListScrollHandle,
    unit: Option<(String, Entity<Board<Unit>>)>,
    _typed: gpui::Subscription,
}
/// A department in the tree as it is shown: how deep it stands, and whether it is folded.
struct Shown {
    unit: Rc<Department>,
    depth: usize,
    open: Option<bool>,
}
/// What is dragged: the department, and where it stands.
#[derive(Clone)]
struct Dragged {
    id: String,
    path: String,
    name: String,
    version: i64,
}
impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .border_1()
            .border_color(paint.outline_variant)
            .child(self.name.clone())
    }
}

impl Made for Units {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let hint = cx.text("admin.organization.departments.searchPlaceholder");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typed = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            search,
            archived: false,
            folds: BTreeMap::new(),
            scroll: UniformListScrollHandle::new(),
            unit: None,
            _typed: typed,
        }
    }
}

/// Whether a department lies in another, or is it.
pub fn is_in(path: &str, root: &str) -> bool {
    path == root || path.starts_with(&format!("{}/", root.trim_end_matches('/')))
}

impl Units {
    /// The tree from the top, as far as it is open. A search shows what fits and all that is over it.
    fn shown(&self, units: &[Department], cx: &App) -> Vec<Shown> {
        let words = self.search.read(cx).value().trim().to_lowercase();
        let known: BTreeMap<&str, &Department> =
            units.iter().map(|unit| (unit.id.as_str(), unit)).collect();
        let mut below: BTreeMap<Option<&str>, Vec<&Department>> = BTreeMap::new();
        for unit in units {
            let over = unit
                .parent_id
                .as_deref()
                .filter(|id| known.contains_key(id));
            below.entry(over).or_default().push(unit);
        }
        for units in below.values_mut() {
            units.sort_by_key(|unit| (unit.sort_order, unit.name.to_lowercase()));
        }
        let fits = |unit: &Department| {
            let path = unit.display_path.clone().unwrap_or_default();
            let code = unit.code.clone().unwrap_or_default();
            [&unit.name, &path, &code]
                .iter()
                .any(|text| text.to_lowercase().contains(&words))
        };
        let mut wanted: Option<Vec<&str>> = None;
        if !words.is_empty() {
            let found: Vec<_> = units.iter().filter(|unit| fits(unit)).collect();
            let over = units
                .iter()
                .filter(|unit| found.iter().any(|found| is_in(&found.path, &unit.path)));
            wanted = Some(over.map(|unit| unit.id.as_str()).collect());
        }
        let mut shown = vec![];
        let mut stack: Vec<(&Department, usize)> = vec![];
        let top = below.get(&None).into_iter().flatten().rev();
        stack.extend(top.map(|unit| (*unit, 0)));
        while let Some((unit, depth)) = stack.pop() {
            if wanted
                .as_ref()
                .is_some_and(|wanted| !wanted.contains(&unit.id.as_str()))
            {
                continue;
            }
            let under = below.get(&Some(unit.id.as_str()));
            let open = under.map(|_| {
                let first = units.len() <= 50;
                wanted.is_some() || *self.folds.get(&unit.id).unwrap_or(&first)
            });
            if open == Some(true) {
                let under = under.into_iter().flatten().rev();
                stack.extend(under.map(|unit| (*unit, depth + 1)));
            }
            shown.push(Shown {
                unit: Rc::new(unit.clone()),
                depth,
                open,
            });
        }
        shown
    }
}

fn draw_unit(board: &Board<Units>, shown: &Shown, cx: &mut Context<Board<Units>>) -> AnyElement {
    let paint = cx.paint();
    let unit = shown.unit.clone();
    let open = board
        .sheet
        .unit
        .as_ref()
        .is_some_and(|(id, _)| *id == unit.id);
    let active = unit.state == "active";
    let (id, folded) = (unit.id.clone(), shown.open);
    let fold = shown.open.map(|is| {
        let id = id.clone();
        icon_button(
            SharedString::from(format!("fold {id}")),
            if is {
                "keyboard_arrow_down"
            } else {
                "chevron_right"
            },
            cx.text(if is {
                "admin.units.fold"
            } else {
                "admin.units.unfold"
            }),
        )
        .xsmall()
        .on_click(cx.listener(move |board, _, _, cx| {
            cx.stop_propagation();
            board.sheet.folds.insert(id.clone(), folded != Some(true));
            cx.notify();
        }))
    });
    let count = unit.direct_member_count.unwrap_or_default();
    let dragged = Dragged {
        id: unit.id.clone(),
        path: unit.path.clone(),
        name: unit.name.clone(),
        version: unit.version,
    };
    let (here, onto) = (unit.path.clone(), unit.id.clone());
    row()
        .id(ElementId::from(SharedString::from(unit.id.clone())))
        .role(Role::TreeItem)
        .aria_label(unit.name.clone())
        .aria_selected(open)
        .relative()
        .w_full()
        .h(px(32.))
        .pl(px(8. + shown.depth as f32 * 18.))
        .pr(px(10.))
        .gap(px(4.))
        .rounded(px(6.))
        .cursor_pointer()
        .map(|line| {
            if open {
                line.bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
            } else {
                line.hover(|line| line.bg(paint.surface_hover))
            }
        })
        .child(div().w(px(20.)).flex_none().children(fold))
        .child(div().flex_1().min_w_0().truncate().child(unit.name.clone()))
        .children((!active).then(|| {
            state(
                cx.text("admin.organization.departments.archived"),
                Tone::Plain,
                cx,
            )
        }))
        .child(
            div()
                .flex_none()
                .text_size(px(12.))
                .when(!open, |count| count.text_color(paint.on_surface_variant))
                .child(count.to_string()),
        )
        .on_click(cx.listener({
            let id = unit.id.clone();
            move |_, _: &ClickEvent, window, cx| {
                let route = Route::of(["admin", "p", "organization.units", &id]);
                window.defer(cx, move |window, cx| open_at(route, window, cx));
            }
        }))
        .when(active && Known::may("departments.manage", cx), |line| {
            line.on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
                .drag_over::<Dragged>({
                    let here = here.clone();
                    let over = paint.primary_container;
                    move |line, dragged, _, _| {
                        if is_in(&here, &dragged.path) {
                            line
                        } else {
                            line.bg(over)
                        }
                    }
                })
                .on_drop(cx.listener(move |board, dragged: &Dragged, window, cx| {
                    if !is_in(&here, &dragged.path) {
                        put_under(board, dragged, Some(onto.clone()), window, cx);
                    }
                }))
        })
        .named(format!("unit {}", unit.name))
        .into_any_element()
}
fn open_at(route: Route, window: &mut Window, cx: &mut App) {
    open(route, window, cx);
}
fn put_under(
    board: &mut Board<Units>,
    dragged: &Dragged,
    parent_id: Option<String>,
    window: &mut Window,
    cx: &mut Context<Board<Units>>,
) {
    let input = DepartmentMoveInput {
        id: dragged.id.clone(),
        parent_id,
        sort_order: None,
        expected_version: Some(dragged.version),
    };
    board.act("admin.units.moved", window, cx, move |api| {
        api.call::<DepartmentMove>(&input)
    });
}

/// Asks for a new department under another, or at the top.
pub fn create<S: Sheet>(
    board: &mut Board<S>,
    under: Option<&Department>,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let parents = Known::of(cx).departments.clone();
    let parent = under.map(|unit| unit.id.clone()).unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        let code = form
            .app()
            .text("admin.organization.departments.codePlaceholder");
        form.line("name", "admin.organization.name", "").needed();
        if !parents.is_empty() {
            form.pick(
                "parent",
                "admin.organization.departments.parent",
                &parent,
                parents,
            );
        }
        form.line("code", "admin.organization.departments.code", "")
            .hint(code);
    });
    let title = match under {
        Some(unit) => with(
            "admin.organization.departments.addSubTitle",
            "name",
            &unit.name,
            cx,
        ),
        None => cx.text("admin.organization.departments.create"),
    };
    board.ask_then(
        Ask::new(title, cx.text("admin.organization.create")),
        form,
        window,
        cx,
        |api, given| {
            api.call::<DepartmentCreate>(&DepartmentCreateInput {
                name: given.text("name"),
                parent_id: Some(given.some("parent")),
                code: given.some("code").map(Some),
                ..Default::default()
            })
        },
        |_, unit, window, cx| {
            let route = Route::of(["admin", "p", "organization.units", &unit.id]);
            window.defer(cx, move |window, cx| open(route, window, cx));
        },
    );
}
pub fn archive<S: Sheet>(
    board: &mut Board<S>,
    unit: &Department,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let words = (
        with(
            "admin.organization.departments.archiveTitle",
            "name",
            &unit.name,
            cx,
        ),
        cx.text("admin.organization.departments.archiveLead"),
        cx.text("admin.organization.departments.archive"),
    );
    let input = DepartmentArchiveInput {
        id: unit.id.clone(),
        expected_version: Some(unit.version),
    };
    board.sure(
        words,
        true,
        "admin.units.archived",
        window,
        cx,
        move |api| api.call::<DepartmentArchive>(&input),
    );
}

impl Sheet for Units {
    type Read = Arc<Vec<Department>>;
    const FOLLOWS: &'static [&'static str] = &["organization.department", "organization.member"];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        let include_archived = Some(self.archived);
        reading(move |api| {
            let answer = api.call::<DepartmentList>(&DepartmentListInput {
                include_archived,
                ..Default::default()
            })?;
            Ok(Arc::new(answer.departments))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.units")
    }
    fn actions(_: &Board<Self>, _: &Self::Read, cx: &mut Context<Board<Self>>) -> Parts {
        let mut actions = vec![
            press("chart", "admin.organization.departments.openOrgChart", cx)
                .on_click(|_, window, cx| go("organization.orgchart", window, cx))
                .into_any_element(),
        ];
        if Known::may("departments.manage", cx) {
            actions.push(
                press("import", "admin.organization.departments.importCsv", cx)
                    .on_click(|_, window, cx| {
                        let page = "organization.csvImport";
                        open(Route::of(["admin", "p", page, "departments"]), window, cx);
                    })
                    .into_any_element(),
            );
            actions.push(
                press_first("create", "admin.organization.departments.create", cx)
                    .on_click(cx.listener(|board, _, window, cx| create(board, None, window, cx)))
                    .into_any_element(),
            );
        }
        actions
    }
    fn draw(
        board: &Board<Self>,
        units: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let paint = cx.paint();
        if units.is_empty() && !board.sheet.archived {
            let none = cx.text("admin.organization.departments.none");
            return Body::Whole(
                ows_ui::parts::empty("account_tree", none, None, cx).into_any_element(),
            );
        }
        let shown = Rc::new(board.sheet.shown(units, cx));
        let count = shown.len();
        let list = cx.processor(
            move |board: &mut Board<Self>, range: std::ops::Range<usize>, _, cx| {
                let lines = range.filter_map(|at| shown.get(at));
                lines
                    .map(|line| draw_unit(board, line, cx))
                    .collect::<Vec<_>>()
            },
        );
        let top = cx.listener(|board, dragged: &Dragged, window, cx| {
            put_under(board, dragged, None, window, cx);
        });
        let over = paint.primary_container;
        let tree = column()
            .flex_none()
            .w(px(300.))
            .h_full()
            .border_r_1()
            .border_color(paint.outline_variant)
            .child(
                column()
                    .flex_none()
                    .p(px(12.))
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .child(
                                Input::new(&board.sheet.search)
                                    .cleanable(true)
                                    .prefix(symbol("search").size(px(16.))),
                            )
                            .named("search"),
                    )
                    .child(
                        gpui_component::checkbox::Checkbox::new("archived")
                            .label(cx.text("admin.organization.departments.showArchived"))
                            .checked(board.sheet.archived)
                            .on_change(cx.listener(|board, on: &bool, _, cx| {
                                board.sheet.archived = *on;
                                board.again(cx);
                            })),
                    ),
            )
            .child(
                uniform_list("tree", count, list)
                    .track_scroll(&board.sheet.scroll)
                    .flex_1()
                    .min_h_0()
                    .px(px(8.)),
            )
            .child(
                div()
                    .id("top")
                    .relative()
                    .flex_none()
                    .p(px(12.))
                    .border_t_1()
                    .border_color(paint.outline_variant)
                    .child(quiet(
                        cx.text("admin.organization.departments.dropTopLevel"),
                        cx,
                    ))
                    .drag_over::<Dragged>(move |part, _, _, _| part.bg(over))
                    .on_drop(top)
                    .named("drop-top"),
            );
        let unit = board.sheet.unit.as_ref().map(|(_, unit)| unit.clone());
        let none = unit.is_none().then(|| {
            let prompt = cx.text("admin.organization.departments.selectPrompt");
            ows_ui::parts::empty("account_tree", prompt, None, cx)
        });
        Body::Whole(
            row()
                .size_full()
                .items_stretch()
                .child(tree)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .children(unit)
                        .children(none),
                )
                .into_any_element(),
        )
    }
    /// The address names the department and the tab of it.
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let Some(id) = board.at.part(0).map(str::to_owned) else {
            return;
        };
        let rest = Route {
            path: board.at.path.get(1..).unwrap_or_default().to_vec(),
            ..Default::default()
        };
        if board
            .sheet
            .unit
            .as_ref()
            .is_none_or(|(open, _)| *open != id)
        {
            let (outer, telling) = (cx.weak_entity(), cx.weak_entity());
            let made = id.clone();
            let unit = cx.new(|cx| {
                let mut unit = Board::new(window, cx, |_, _| Unit::new(made, outer));
                unit.tells(telling);
                unit
            });
            board.sheet.unit = Some((id, unit));
        }
        if let Some((_, unit)) = &board.sheet.unit {
            unit.update(cx, |unit, cx| unit.turn_to(rest, window, cx));
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        Known::refresh(cx);
        if let Some((_, unit)) = &self.unit {
            unit.update(cx, |unit, cx| unit.again(cx));
        }
    }
}

/// The path of a department in words.
pub fn path_of(unit: &Department) -> String {
    path_words(unit.display_path.as_ref().unwrap_or(&unit.name))
}

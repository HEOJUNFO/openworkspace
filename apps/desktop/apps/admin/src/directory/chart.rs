//! Directory, Org chart: a person, whom they report to, who reports to them, and who stands beside them.

use crate::{common::*, known::path_words};
use gpui::Role;
use ows_api::organization::{
    OrgchartGet, OrgchartGetInput, OrgchartGetOutput, orgchart_get::Focus as Person,
};

/// The address names who, or which department, is in the middle.
pub struct Chart;

impl Made for Chart {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

fn to(kind: &str, id: &str, window: &mut Window, cx: &mut App) {
    let route = Route::of(["admin", "p", "organization.orgchart", kind, id]);
    open(route, window, cx);
}

impl Sheet for Chart {
    type Read = OrgchartGetOutput;
    const FOLLOWS: &'static [&'static str] = &["organization.member", "organization.department"];

    fn read(&self, at: &Route, _: &App) -> Reading<Self::Read> {
        let id = at.part(1).map(str::to_owned);
        let (user_id, department_id) = match at.part(0) {
            Some("department") => (None, id),
            Some("person") => (id, None),
            // An address of the page, which names the person alone.
            other => (other.map(str::to_owned), None),
        };
        reading(move |api| {
            api.call::<OrgchartGet>(&OrgchartGetInput {
                user_id,
                department_id,
            })
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.orgchart")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.organization.orgchart.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn actions(_: &Board<Self>, _: &Self::Read, cx: &mut Context<Board<Self>>) -> Parts {
        let find = press("focus", "admin.organization.orgchart.jumpPerson", cx).on_click(
            cx.listener(|board, _, window, cx| {
                let people = Known::colleagues("", cx);
                let departments = Known::of(cx).departments.clone();
                let form = Form::new(window, cx, |form| {
                    form.pick(
                        "person",
                        "admin.organization.orgchart.jumpPerson",
                        "",
                        people,
                    );
                    if !departments.is_empty() {
                        form.pick(
                            "department",
                            "admin.organization.orgchart.filterDepartment",
                            "",
                            departments,
                        )
                        .help("admin.chart.department");
                    }
                });
                let ask = asking("admin.organization.orgchart.jumpPerson", "admin.open", cx);
                let work =
                    |_: &Api, given: &Given| Ok((given.some("person"), given.some("department")));
                board.ask_then(ask, form, window, cx, work, |_, asked, window, cx| {
                    window.defer(cx, move |window, cx| match asked {
                        (Some(id), _) => to("person", &id, window, cx),
                        (_, Some(id)) => to("department", &id, window, cx),
                        _ => {}
                    });
                });
            }),
        );
        vec![
            press("top", "admin.chart.top", cx)
                .on_click(|_, window, cx| go("organization.orgchart", window, cx))
                .into_any_element(),
            find.into_any_element(),
        ]
    }
    fn draw(
        _: &Board<Self>,
        chart: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts: Parts = vec![];
        if let Some(department) = &chart.department {
            let name = department.display_path.as_ref().unwrap_or(&department.name);
            let title = cx.text("admin.organization.orgchart.departmentHeads");
            let title = format!("{title} \u{b7} {}", path_words(name));
            parts.push(group(title.into(), &department.heads, cx));
        }
        if let Some(focus) = &chart.focus {
            // From the top down to the person, each a step further in.
            let line: Vec<_> = chart.managers.iter().rev().collect();
            let count = line.len();
            let over = line
                .into_iter()
                .enumerate()
                .map(|(at, manager)| div().pl(px(at as f32 * 24.)).child(tile(manager, cx)));
            let here = div().pl(px(count as f32 * 24.)).child(centre(focus, cx));
            let top =
                (count == 0).then(|| quiet(cx.text("admin.organization.orgchart.topOfOrg"), cx));
            parts.push(
                block(
                    cx.text("admin.organization.orgchart.reportingChain"),
                    None,
                    vec![],
                    cx,
                )
                .child(
                    column()
                        .gap(px(8.))
                        .children(top)
                        .children(over)
                        .child(here),
                )
                .into_any_element(),
            );
            let title = cx.text("admin.organization.orgchart.directReports");
            parts.push(group(title, &chart.direct_reports, cx));
            if !chart.peers.is_empty() {
                let title = cx.text("admin.organization.orgchart.peers");
                parts.push(group(title, &chart.peers, cx));
            }
        }
        if !chart.roots.is_empty() {
            let title = cx.text("admin.organization.orgchart.roots");
            parts.push(group(title, &chart.roots, cx));
        }
        if chart.focus.is_none() && chart.roots.is_empty() && chart.department.is_none() {
            let none = cx.text("admin.organization.orgchart.empty");
            return Body::Whole(ows_ui::parts::empty("group", none, None, cx).into_any_element());
        }
        Body::Parts(parts)
    }
}

/// People beside each other, with how many they are.
fn group(title: SharedString, people: &[Person], cx: &App) -> AnyElement {
    let title = format!("{title} ({})", people.len());
    let none = people.is_empty();
    block(title, None, vec![], cx)
        .child(
            row()
                .flex_wrap()
                .gap(px(10.))
                .children(people.iter().map(|person| tile(person, cx))),
        )
        .children(none.then(|| quiet(cx.text("admin.organization.orgchart.noDirectReports"), cx)))
        .into_any_element()
}

/// Someone in the chart. A click puts them in the middle.
fn tile(person: &Person, cx: &App) -> AnyElement {
    let paint = cx.paint();
    let id = person.user_id.clone();
    let under = person.title.clone().or_else(|| {
        let department = person.primary_department.as_ref()?;
        Some(
            department
                .display_path
                .clone()
                .map_or_else(|| department.name.clone(), |path| path_words(&path)),
        )
    });
    let count = person.direct_report_count as usize;
    let reports = (count > 0).then(|| {
        quiet(
            counted("admin.organization.orgchart.reportsCount", count, cx),
            cx,
        )
    });
    let head = (person.is_department_head == Some(true)).then(|| {
        state(
            cx.text("admin.organization.orgchart.headBadge"),
            Tone::Plain,
            cx,
        )
    });
    row()
        .id(SharedString::from(format!("person {id}")))
        .role(Role::Button)
        .aria_label(person.name.clone())
        .relative()
        .w(px(320.))
        .p(px(10.))
        .gap(px(8.))
        .rounded(px(8.))
        .border_1()
        .border_color(paint.outline_variant)
        .cursor_pointer()
        .hover(|tile| tile.bg(paint.surface_hover))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(4.))
                .child(who(
                    &id,
                    &person.name,
                    person.picture.as_ref(),
                    under.as_ref(),
                    cx,
                ))
                .children(reports.map(|reports| reports.pl(px(38.)).text_size(px(12.)))),
        )
        .children(head)
        .on_click(move |_, window, cx| to("person", &id, window, cx))
        .named(format!("tile {}", person.name))
        .into_any_element()
}

/// The person in the middle, with what the directory says of them.
fn centre(person: &Person, cx: &App) -> AnyElement {
    let paint = cx.paint();
    let department = |department: &ows_api::organization::orgchart_get::PrimaryDepartment| {
        department
            .display_path
            .as_deref()
            .map_or_else(|| department.name.clone(), path_words)
    };
    let others = person.secondary_departments.iter().flatten();
    let others: Vec<_> = others.map(department).collect();
    let text = |text: &Option<String>| SharedString::from(text.clone().unwrap_or_default());
    let id = person.user_id.clone();
    column()
        .w(px(560.))
        .p(px(14.))
        .gap(px(12.))
        .rounded(px(10.))
        .border_2()
        .border_color(paint.primary)
        .child(
            row()
                .child(div().flex_1().child(who(
                    &person.user_id,
                    &person.name,
                    person.picture.as_ref(),
                    person.title.as_ref(),
                    cx,
                )))
                .child(press("details", "admin.open", cx).small().on_click(
                    move |_, window, cx| {
                        let route = Route::of(["admin", "p", "organization.users"]);
                        open(route.with("user", id.clone()), window, cx);
                    },
                )),
        )
        .child(facts(
            vec![
                (cx.text("admin.organization.email"), text(&person.email)),
                (
                    cx.text("admin.organization.departments.primaryDepartment"),
                    person
                        .primary_department
                        .as_ref()
                        .map(department)
                        .unwrap_or_default()
                        .into(),
                ),
                (
                    cx.text("admin.organization.departments.secondaryDepartments"),
                    others.join(", ").into(),
                ),
                (
                    cx.text("admin.people.employeeId"),
                    text(&person.employee_id),
                ),
                (
                    cx.text("admin.people.costCenter"),
                    text(&person.cost_center),
                ),
            ],
            cx,
        ))
        .into_any_element()
}

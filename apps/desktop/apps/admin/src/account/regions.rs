//! Account, Data regions: where the organization's data is kept and where it may go, the services and departments that
//! keep to it, the regions of the deployment, and moving the organization to another one.

use crate::common::*;
use ows_api::region::{
    AssignmentGet, AssignmentGetInput, AssignmentGetOutput as Assignment, ComplianceReport,
    ComplianceReportInput, ComplianceReportOutput as Compliance, DepartmentClear,
    DepartmentClearInput, DepartmentSet, DepartmentSetInput, MigrationCancel, MigrationCancelInput,
    MigrationExecute, MigrationExecuteInput, MigrationList, MigrationListInput, MigrationPlan,
    MigrationPlanInput, RegionList, RegionListInput, RegionRegister, RegionRegisterInput,
    RegionRemove, RegionRemoveInput, ResidencyCheck, ResidencyCheckInput,
    assignment_get::{Region, Store},
    department_list::Department,
    migration_get::Migration as Move,
};

const SAVED: &str = "ui.saved";
/// The states in which a move can still be given up.
const STOPPABLE: [&str; 4] = ["planned", "queued", "checking", "copying"];
const ENDED: [&str; 3] = ["completed", "failed", "cancelled"];

pub struct Regions {
    limits: Entity<Settings>,
}
impl Made for Regions {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            limits: Settings::of_module("region", &[], window, cx),
        }
    }
}

pub struct Read {
    assignment: Assignment,
    regions: Vec<Region>,
    moves: Vec<Move>,
    /// None where the report could not be made; the rest stands without it.
    compliance: Option<Compliance>,
}

/// Where data may go under one line of the policy.
fn limit(line: &Store, own: Option<&str>, cx: &App) -> SharedString {
    if !line.limited {
        return cx.text("admin.regions.noLimit");
    }
    let others = line
        .permitted
        .iter()
        .filter(|region| own != Some(region.as_str()));
    let others: Vec<_> = others.cloned().collect();
    match (own.is_some(), others.is_empty()) {
        (true, true) => cx.text("admin.regions.ownOnly"),
        (true, false) => with("admin.regions.ownAnd", "regions", others.join(", "), cx),
        (false, true) => cx.text("admin.regions.nowhere"),
        (false, false) => others.join(", ").into(),
    }
}
fn region_choices(regions: &[Region]) -> Vec<Choice> {
    let regions = regions.iter();
    let choice = |region: &Region| {
        Choice::from((region.id.clone(), region.name.clone())).with(region.id.clone())
    };
    regions.map(choice).collect()
}
fn apart(text: &str) -> Vec<String> {
    let parts = text.split(',').map(str::trim);
    parts
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn assign(
    board: &mut Board<Regions>,
    department: &Department,
    regions: &[Region],
    window: &mut Window,
    cx: &mut Context<Board<Regions>>,
) {
    let now = department.assigned_region_id.clone().unwrap_or_default();
    let regions = region_choices(regions);
    let written = department.note.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        form.pick("region", "admin.regions.region", &now, regions)
            .needed()
            .line("note", "admin.regions.note", &written);
    });
    let ask = Ask::new(
        department.display_path.clone(),
        cx.text("admin.regions.departments.save"),
    );
    let id = department.department_id.clone();
    board.ask(
        ask.width(520.),
        form,
        SAVED,
        window,
        cx,
        move |api, given| {
            api.call::<DepartmentSet>(&DepartmentSetInput {
                department_id: id.clone(),
                region: given.text("region"),
                note: given.some("note"),
            })
        },
    );
}
fn test(board: &mut Board<Regions>, window: &mut Window, cx: &mut Context<Board<Regions>>) {
    let actions = choices(
        "admin.regions.tester.action.",
        ["store", "process", "send"],
        cx,
    );
    let mut departments = vec![Choice::from(("", cx.text("admin.regions.tester.orgWide")))];
    departments.extend(Known::of(cx).departments.clone());
    let hint = cx.text("admin.regions.tester.destinationHint");
    let form = Form::new(window, cx, |form| {
        form.one("action", "admin.regions.tester.action", "store", actions)
            .line("region", "admin.regions.tester.region", "")
            .line("destination", "admin.regions.tester.destination", "")
            .hint(hint)
            .when("action", &["send"])
            .pick(
                "department",
                "admin.regions.departments.department",
                "",
                departments,
            );
    });
    let ask = asking("admin.regions.tester.title", "admin.regions.tester.run", cx);
    let work = |api: &Api, given: &Given| {
        let action = given.text("action");
        api.call::<ResidencyCheck>(&ResidencyCheckInput {
            region: given.some("region"),
            destination: given.some("destination").filter(|_| action == "send"),
            department_id: given.some("department"),
            action,
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, answer, window, cx| {
        let (title, tone) = if answer.allowed {
            ("admin.regions.tester.allowed", Tone::Good)
        } else {
            ("admin.regions.tester.refused", Tone::Bad)
        };
        let region = answer.region.unwrap_or(answer.organization_region);
        let words = answer
            .reason
            .map(SharedString::from)
            .unwrap_or_else(|| with("admin.regions.tester.allowedDetail", "region", region, cx));
        let draw = move |_: &mut Window, cx: &mut App| {
            note("info", words.clone(), tone, cx).into_any_element()
        };
        tell(cx.text(title), 480., draw, window, cx);
    });
}
fn register(board: &mut Board<Regions>, window: &mut Window, cx: &mut Context<Board<Regions>>) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.regions.registerHint")
            .line("id", "admin.regions.id", "")
            .needed()
            .line("name", "admin.regions.name", "")
            .needed()
            .line("place", "admin.regions.where", "")
            .line("storage", "admin.regions.keeps", "database, objects")
            .line("processing", "admin.regions.computes", "api, worker");
    });
    let ask = asking("admin.regions.register", "admin.regions.registerAction", cx);
    board.ask(ask, form, SAVED, window, cx, |api, given| {
        api.call::<RegionRegister>(&RegionRegisterInput {
            id: given.text("id"),
            name: given.text("name"),
            place: given.some("place"),
            storage: Some(apart(&given.text("storage"))),
            processing: Some(apart(&given.text("processing"))),
            expected_version: 0,
        })
    });
}
fn plan(
    board: &mut Board<Regions>,
    others: Vec<Choice>,
    window: &mut Window,
    cx: &mut Context<Board<Regions>>,
) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.regions.moveLead")
            .pick("target", "admin.regions.target", "", others)
            .needed()
            .line("note", "admin.regions.note", "");
    });
    let ask = asking("admin.regions.move", "admin.regions.plan", cx);
    board.ask(ask, form, SAVED, window, cx, |api, given| {
        api.call::<MigrationPlan>(&MigrationPlanInput {
            target: given.text("target"),
            note: given.some("note"),
        })
    });
}

impl Sheet for Regions {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["region."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            Ok(Read {
                assignment: api.call::<AssignmentGet>(&AssignmentGetInput {})?,
                regions: api.call::<RegionList>(&RegionListInput {})?.regions,
                moves: api.call::<MigrationList>(&MigrationListInput { limit: Some(5) })?,
                compliance: api.call::<ComplianceReport>(&ComplianceReportInput {}).ok(),
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.regions.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.regions.lead"))
    }
    fn tabs(&self, read: &Read) -> Vec<(&'static str, &'static str)> {
        let mut tabs = vec![("where", "admin.regions.yours")];
        if read.compliance.is_some() {
            tabs.push(("services", "admin.regions.compliance.title"));
            tabs.push(("departments", "admin.regions.departments.title"));
        }
        tabs.push(("regions", "admin.regions.all"));
        tabs.push(("move", "admin.regions.move"));
        tabs
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let parts = match (board.tab(), &read.compliance) {
            ("services", Some(compliance)) => vec![draw_services(compliance, cx)],
            ("departments", Some(compliance)) => {
                vec![draw_departments(
                    board,
                    &compliance.departments,
                    &read.regions,
                    cx,
                )]
            }
            ("regions", _) => vec![draw_regions(&read.regions, cx)],
            ("move", _) => vec![draw_move(board, read, cx)],
            _ => draw_where(board, &read.assignment, cx),
        };
        Body::Parts(parts)
    }
}
fn draw_where(
    board: &Board<Regions>,
    assignment: &Assignment,
    cx: &mut Context<Board<Regions>>,
) -> Parts {
    let (region, policy) = (&assignment.region, &assignment.policy);
    let mut name = format!("{} ({})", region.name, region.id);
    if let Some(place) = &region.place {
        name = format!("{name}, {place}");
    }
    let note_of = if region.home {
        Some("admin.regions.thisDeployment")
    } else if !region.registered {
        Some("admin.regions.notRegistered")
    } else {
        None
    };
    if let Some(id) = note_of {
        name = format!("{name} \u{b7} {}", cx.text(id));
    }
    let since = match &assignment.since {
        Some(since) => at(since, cx),
        None => cx.text("admin.regions.always"),
    };
    let own = Some(region.id.as_str());
    let rows = vec![
        (cx.text("admin.regions.region"), name.into()),
        (cx.text("admin.regions.since"), since),
        (
            cx.text("admin.regions.stored"),
            limit(&policy.store, own, cx),
        ),
        (
            cx.text("admin.regions.processed"),
            limit(&policy.process, own, cx),
        ),
        (cx.text("admin.regions.sent"), limit(&policy.send, None, cx)),
    ];
    let unknown = (!assignment.unknown.is_empty()).then(|| {
        let regions = assignment.unknown.join(", ");
        note(
            "warning",
            with("admin.regions.unknown", "regions", regions, cx),
            Tone::Look,
            cx,
        )
    });
    let test = also("test-policy", "admin.regions.tester.title", cx, test);
    let place = block(cx.text("admin.regions.yours"), None, vec![test], cx)
        .child(facts(rows, cx))
        .children(unknown)
        .child(quiet(cx.text("admin.regions.notLaw"), cx))
        .into_any_element();
    let audit = also("to-audit", "admin.audit.title", cx, |_, window, cx| {
        go("console.audit", window, cx);
    });
    let limits = block(
        cx.text("admin.regions.policy"),
        Some(cx.text("admin.regions.policyLead")),
        vec![audit],
        cx,
    )
    .child(board.sheet.limits.clone())
    .into_any_element();
    vec![place, limits]
}
fn draw_services(compliance: &Compliance, cx: &App) -> AnyElement {
    let summary = &compliance.summary;
    let given = [
        ("compliant", summary.compliant_services.into()),
        ("total", summary.total_services.into()),
        ("overrides", summary.department_overrides.into()),
    ];
    let tone = |status: &str| match status {
        "compliant" => Tone::Good,
        "not_installed" => Tone::Plain,
        _ => Tone::Bad,
    };
    let status = format!("admin.regions.compliance.status.{}", summary.status);
    let columns = [
        ("admin.regions.compliance.service", Some(160.)),
        ("admin.regions.compliance.providers", None),
        ("admin.regions.compliance.region", Some(170.)),
        ("admin.regions.result", Some(150.)),
    ];
    let rows = compliance.services.iter().map(|service| {
        let said = |provider: &Value, part: &str| provider[part].as_str().map(str::to_owned);
        let names = service.providers.iter().filter_map(|one| said(one, "name"));
        let names: Vec<_> = names.collect();
        let undeclared = cx.text("admin.regions.compliance.undeclared").to_string();
        let mut places: Vec<_> = service
            .providers
            .iter()
            .map(|one| said(one, "region").unwrap_or_else(|| undeclared.clone()))
            .collect();
        places.sort();
        places.dedup();
        let names = if names.is_empty() {
            cx.text("admin.regions.compliance.none")
        } else {
            names.join(", ").into()
        };
        let result = format!("admin.regions.compliance.serviceStatus.{}", service.status);
        vec![
            words(service.label.clone()),
            words(names),
            words(places.join(", ")),
            chip_in(cx.text(&result), tone(&service.status), cx),
        ]
    });
    let rows = rows.collect();
    block(
        cx.text("admin.regions.compliance.title"),
        Some(cx.text("admin.regions.compliance.lead")),
        vec![],
        cx,
    )
    .child(
        row()
            .gap(px(10.))
            .child(state(cx.text(&status), tone(&summary.status), cx))
            .child(cx.text_with("admin.regions.compliance.summary", &given)),
    )
    .child(table(heads(&columns, cx), rows, cx))
    .into_any_element()
}
fn draw_departments(
    board: &Board<Regions>,
    departments: &[Department],
    regions: &[Region],
    cx: &mut Context<Board<Regions>>,
) -> AnyElement {
    let rows = departments.iter().map(|department| {
        let source = if department.inherited {
            "admin.regions.departments.inherited"
        } else {
            "admin.regions.departments.override"
        };
        let mut under = vec![
            department.effective_region_id.clone().into(),
            cx.text(source),
        ];
        under.extend(department.note.clone().map(SharedString::from));
        let (one, all) = (department.clone(), regions.to_vec());
        let name = SharedString::from(format!("assign {}", department.name));
        let change = icon_button(
            name.clone(),
            "edit",
            cx.text("admin.regions.departments.assign"),
        )
        .on_click(cx.listener(move |board, _, window, cx| {
            assign(board, &one, &all, window, cx);
        }))
        .named(name)
        .into_any_element();
        let mut back = vec![change];
        if !department.inherited {
            let id = department.department_id.clone();
            let name = SharedString::from(format!("inherit {}", department.name));
            let clear = Button::new(name.clone())
                .outline()
                .small()
                .disabled(board.busy)
                .label(cx.text("admin.regions.departments.clear"))
                .on_click(cx.listener(move |board, _, window, cx| {
                    let department_id = id.clone();
                    board.act(SAVED, window, cx, move |api| {
                        let department_id = department_id.clone();
                        api.call::<DepartmentClear>(&DepartmentClearInput { department_id })
                    });
                }))
                .named(name)
                .into_any_element();
            back.insert(0, clear);
        }
        line(None, department.display_path.clone(), under, back, cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("admin.regions.departments.empty"), cx));
    block(
        cx.text("admin.regions.departments.title"),
        Some(cx.text("admin.regions.departments.lead")),
        vec![],
        cx,
    )
    .children(none)
    .child(lines(rows, cx))
    .into_any_element()
}
fn draw_regions(regions: &[Region], cx: &mut Context<Board<Regions>>) -> AnyElement {
    let operates = Known::is_deployment(cx);
    let columns = [
        ("admin.regions.region", None),
        ("admin.regions.where", Some(150.)),
        ("admin.regions.keeps", Some(140.)),
        ("admin.regions.computes", Some(120.)),
        ("admin.regions.organizations", Some(100.)),
        ("admin.tasks.actions", Some(80.)),
    ];
    let rows = regions.iter().map(|region| {
        let mut id = region.id.clone();
        if region.home {
            id = format!("{id} \u{b7} {}", cx.text("admin.regions.thisDeployment"));
        }
        let removable = region.registered && !region.home && region.organizations == 0;
        let remove = (operates && removable).then(|| {
            let one = region.clone();
            let name = SharedString::from(format!("remove {}", region.id));
            icon_button(name.clone(), "delete", cx.text("admin.regions.remove"))
                .on_click(cx.listener(move |board, _, window, cx| {
                    let words = (
                        with("admin.regions.removeTitle", "region", &one.name, cx),
                        cx.text("admin.regions.removeLead"),
                        cx.text("admin.regions.remove"),
                    );
                    let input = RegionRemoveInput {
                        id: one.id.clone(),
                        expected_version: one.version,
                    };
                    board.sure(words, true, SAVED, window, cx, move |api| {
                        api.call::<RegionRemove>(&input)
                    });
                }))
                .named(name)
                .into_any_element()
        });
        vec![
            two(region.name.clone(), id, cx),
            words(region.place.clone().unwrap_or_default()),
            words(region.storage.join(", ")),
            words(region.processing.join(", ")),
            words(region.organizations.to_string()),
            remove.unwrap_or_else(|| div().into_any_element()),
        ]
    });
    let rows = rows.collect();
    let mut actions = vec![];
    if operates {
        actions.push(also("register", "admin.regions.register", cx, register));
    }
    let lead = if operates {
        "admin.regions.registerHint"
    } else {
        "admin.regions.registerOperators"
    };
    block(
        cx.text("admin.regions.all"),
        Some(cx.text(lead)),
        actions,
        cx,
    )
    .child(table(heads(&columns, cx), rows, cx))
    .into_any_element()
}
fn draw_move(board: &Board<Regions>, read: &Read, cx: &mut Context<Board<Regions>>) -> AnyElement {
    let last = read.moves.first();
    let moving = last.is_some_and(|last| !ENDED.contains(&last.state.as_str()));
    let here = &read.assignment.region.id;
    let others: Vec<_> = read
        .regions
        .iter()
        .filter(|region| region.id != *here)
        .cloned()
        .collect();
    let others = region_choices(&others);
    let alone = (!moving && others.is_empty())
        .then(|| note("info", cx.text("admin.regions.noOther"), Tone::Plain, cx));
    let mut actions = vec![];
    if !moving && !others.is_empty() {
        actions.push(also(
            "plan",
            "admin.regions.plan",
            cx,
            move |board, window, cx| {
                plan(board, others.clone(), window, cx);
            },
        ));
    }
    block(
        cx.text("admin.regions.move"),
        Some(cx.text("admin.regions.moveLead")),
        actions,
        cx,
    )
    .children(alone)
    .children(last.map(|last| draw_one_move(board, last, cx)))
    .into_any_element()
}
/// The last move: what was checked, how far it is, and what happened.
fn draw_one_move(board: &Board<Regions>, last: &Move, cx: &mut Context<Board<Regions>>) -> Div {
    let state_text = |state: &str| cx.text(&format!("admin.regions.state.{state}"));
    let tone = match last.state.as_str() {
        "completed" => Tone::Good,
        "failed" => Tone::Bad,
        _ => Tone::Plain,
    };
    let asked = [
        ("person", last.requested_by.name.clone().into()),
        ("when", at(&last.requested_at, cx).to_string().into()),
    ];
    let mut about = vec![cx.text_with("admin.regions.asked", &asked).to_string()];
    if let Some(by) = &last.authorized_by {
        about.push(with("admin.regions.authorized", "person", &by.name, cx).to_string());
    }
    about.extend(last.note.clone());
    let columns = [
        ("admin.regions.check", Some(200.)),
        ("admin.regions.result", Some(120.)),
        ("admin.regions.found", None),
    ];
    let findings = last.findings.iter().map(|finding| {
        let key = format!("admin.regions.check.{}", finding.check);
        let name = cx.text(&key);
        let name = if name == key {
            finding.check.clone().into()
        } else {
            name
        };
        let tone = match finding.state.as_str() {
            "passed" => Tone::Good,
            "warning" => Tone::Look,
            _ => Tone::Bad,
        };
        let result = cx.text(&format!("admin.regions.finding.{}", finding.state));
        vec![
            words(name),
            chip_in(result, tone, cx),
            words(finding.message.clone()),
        ]
    });
    let findings: Vec<_> = findings.collect();
    let copied = last.inventory.iter().map(|entry| {
        let done = last
            .copied
            .as_ref()
            .and_then(|copied| copied.get(&entry.kind));
        format!(
            "{}/{} {}",
            done.copied().unwrap_or(0),
            entry.items,
            entry.kind
        )
    });
    let copied: Vec<_> = copied.collect();
    let copied = (!copied.is_empty()).then(|| {
        quiet(
            with("admin.regions.inventory", "items", copied.join(", "), cx),
            cx,
        )
    });
    let kept = last.old_copies.as_ref().map(|copies| {
        let when = copies.until.as_ref().or(copies.removed_at.as_ref());
        let when = when.map(|when| at(when, cx)).unwrap_or_default();
        let given = [
            ("region", last.source.clone().into()),
            ("when", when.to_string().into()),
        ];
        let words = if copies.state == "kept" {
            "admin.regions.oldKept"
        } else {
            "admin.regions.oldRemoved"
        };
        quiet(cx.text_with(words, &given), cx)
    });
    let history = last.history.iter().map(|entry| {
        let mut words = format!("{}  {}", at(&entry.at, cx), state_text(&entry.state));
        if let Some(by) = &entry.by {
            words = format!("{words} \u{b7} {}", by.name);
        }
        if let Some(note) = &entry.note {
            words = format!("{words} \u{b7} {note}");
        }
        quiet(words, cx)
    });
    let history: Vec<_> = history.collect();
    let planned = last.state == "planned";
    let operates = Known::is_deployment(cx);
    let blocked = (planned && !last.ready)
        .then(|| note("warning", cx.text("admin.regions.blocked"), Tone::Bad, cx));
    let start = (planned && operates).then(|| {
        let input = MigrationExecuteInput {
            id: last.id.clone(),
            expected_version: last.version,
        };
        let target = last.target.clone();
        press_first("start-move", "admin.regions.start", cx)
            .disabled(board.busy || !last.ready)
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = input.clone();
                let words = (
                    with("admin.regions.moveTo", "region", &target, cx),
                    cx.text("admin.regions.startLead"),
                    cx.text("admin.regions.start"),
                );
                board.sure(words, true, SAVED, window, cx, move |api| {
                    api.call::<MigrationExecute>(&input)
                });
            }))
    });
    let waits = (planned && !operates).then(|| quiet(cx.text("admin.regions.startOperators"), cx));
    let stop = STOPPABLE.contains(&last.state.as_str()).then(|| {
        let id = last.id.clone();
        press("cancel-move", "admin.regions.cancelMove", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                let id = id.clone();
                board.act(SAVED, window, cx, move |api| {
                    api.call::<MigrationCancel>(&MigrationCancelInput { id: id.clone() })
                });
            }))
    });
    let error = last.error.as_ref();
    column()
        .gap(px(10.))
        .child(
            row()
                .gap(px(10.))
                .child(div().font_weight(FontWeight::MEDIUM).child(with(
                    "admin.regions.moveTo",
                    "region",
                    &last.target,
                    cx,
                )))
                .child(state(state_text(&last.state), tone, cx)),
        )
        .child(quiet(about.join(" \u{b7} "), cx))
        .children(error.map(|error| note("warning", error.message.clone(), Tone::Bad, cx)))
        .children(kept)
        .child(table(heads(&columns, cx), findings, cx))
        .children(copied)
        .child(column().gap(px(3.)).children(history))
        .children(blocked)
        .children(waits)
        .child(row().gap(px(8.)).children(stop).children(start))
}

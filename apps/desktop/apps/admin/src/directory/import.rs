//! Directory, CSV import: people, or departments with their people. What a file would change is shown first, and
//! nothing is changed before the person applies it.

use super::ways_in::activate;
use crate::common::*;
use ows_api::organization::{
    DepartmentImportCsv, DepartmentImportCsvInput, DepartmentImportCsvOutput, MemberImportCsv,
    MemberImportCsvInput, MemberImportCsvOutput,
};

const PEOPLE: &str = "email,name,role,status,title,department,groups,employee_id,cost_center,manager_email\n\
alice@example.com,Alice Chen,member,active,Staff Engineer,/Engineering/Platform,Platform;Security,E-1001,CC-ENG,\n\
bob@example.com,Bob Rivera,member,active,Product Designer,/Design,Design,E-1002,CC-DES,alice@example.com\n";
const DEPARTMENTS: &str = "department_path,department_code,email,title,manager_email,employee_id,cost_center\n\
/Sales/East,SALES-E,alice@example.com,Account Executive,,E-1001,CC-SALES\n";

pub struct Import {
    people: Entity<Form>,
    departments: Entity<Form>,
    found: Option<Found>,
}
/// What the workspace said to a file: what it would do, or what it did.
enum Found {
    People(MemberImportCsvOutput),
    Departments(DepartmentImportCsvOutput),
}

impl Made for Import {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let people = Form::new(window, cx, |form| {
            form.file("file", "admin.organization.csv.uploadFile")
                .lines("text", "admin.organization.csv.pasteLabel", "")
                .hint(PEOPLE)
                .yes(
                    "departments",
                    "admin.organization.csv.createDepartments",
                    true,
                )
                .yes("groups", "admin.organization.csv.createGroups", true);
        });
        let departments = Form::new(window, cx, |form| {
            form.file("file", "admin.organization.departments.importFile")
                .lines("text", "admin.organization.departments.importInput", "")
                .hint(DEPARTMENTS);
        });
        Self {
            people,
            departments,
            found: None,
        }
    }
}

/// The table: the file where one was chosen, and otherwise what was pasted.
pub fn table_of(given: &Given) -> Answer<String> {
    let Some(path) = given.file("file") else {
        return Ok(given.text("text"));
    };
    std::fs::read_to_string(path).map_err(|error| gone(error.to_string().into()))
}

fn run(board: &mut Board<Import>, dry: bool, window: &mut Window, cx: &mut Context<Board<Import>>) {
    if board.tab() == "departments" {
        let form = board.sheet.departments.clone();
        let work = move |api: &Api, given: &Given| {
            api.call::<DepartmentImportCsv>(&DepartmentImportCsvInput {
                csv: table_of(given)?,
                dry_run: Some(dry),
            })
        };
        return board.send(&form, window, cx, work, |board, answer, _, cx| {
            Known::refresh(cx);
            board.sheet.found = Some(Found::Departments(answer));
        });
    }
    let form = board.sheet.people.clone();
    let work = move |api: &Api, given: &Given| {
        api.call::<MemberImportCsv>(&MemberImportCsvInput {
            csv: table_of(given)?,
            dry_run: Some(dry),
            create_departments: Some(given.yes("departments")),
            create_groups: Some(given.yes("groups")),
        })
    };
    board.send(&form, window, cx, work, |board, answer, _, cx| {
        Known::refresh(cx);
        board.sheet.found = Some(Found::People(answer));
    });
}

impl Sheet for Import {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.csvImport")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("people", "admin.import.people"),
            ("departments", "admin.import.departments"),
        ]
    }
    fn went(board: &mut Board<Self>, _: &mut Window, _: &mut Context<Board<Self>>) {
        board.sheet.found = None;
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let departments = board.tab() == "departments";
        let (form, name, content, lead) = if departments {
            let lead = "admin.organization.departments.importLead";
            (
                &board.sheet.departments,
                "departments.csv",
                DEPARTMENTS,
                lead,
            )
        } else {
            let lead = "admin.organization.csv.columnsHint";
            (&board.sheet.people, "people.csv", PEOPLE, lead)
        };
        let template = press("template", "admin.organization.csv.downloadTemplate", cx).on_click(
            cx.listener(move |_, _, window, cx| {
                files::keep(name, format!("\u{feff}{content}").into_bytes(), window, cx);
            }),
        );
        // It can be applied once the workspace has read all of it and found nothing wrong.
        let changes = match &board.sheet.found {
            Some(Found::People(found)) if found.dry_run => {
                found.created + found.updated + found.suspended + found.reactivated
            }
            Some(Found::Departments(found)) if !found.applied && found.errors.is_empty() => {
                let sum = &found.summary;
                sum.departments_created
                    + sum.departments_updated
                    + sum.departments_moved
                    + sum.members_updated
            }
            _ => 0,
        };
        let apply = (changes > 0).then(|| {
            let label = counted("admin.organization.csv.applyButton", changes as usize, cx);
            Button::new("apply")
                .primary()
                .label(label)
                .on_click(cx.listener(|board, _, window, cx| run(board, false, window, cx)))
                .named("apply")
        });
        let preview = press("preview", "admin.organization.csv.previewButton", cx)
            .on_click(cx.listener(|board, _, window, cx| run(board, true, window, cx)));
        let mut parts = vec![
            block(
                cx.text("admin.organization.csv.stepInput"),
                Some(cx.text(lead)),
                vec![template.into_any_element()],
                cx,
            )
            .child(form.clone())
            .child(row().gap(px(8.)).child(preview).children(apply))
            .into_any_element(),
        ];
        match &board.sheet.found {
            Some(Found::People(found)) => parts.push(draw_people(found, cx)),
            Some(Found::Departments(found)) => parts.push(draw_departments(found, cx)),
            None => {}
        }
        Body::Parts(parts)
    }
}

fn draw_people(found: &MemberImportCsvOutput, cx: &mut Context<Board<Import>>) -> AnyElement {
    let summary = if found.dry_run {
        "admin.organization.csv.previewSummary"
    } else {
        "admin.organization.csv.appliedSummary"
    };
    let given = [
        ("total", found.total_rows.into()),
        ("created", found.created.into()),
        ("updated", found.updated.into()),
        ("suspended", found.suspended.into()),
        ("reactivated", found.reactivated.into()),
        ("errors", found.errors.into()),
    ];
    let new = [
        (
            "admin.organization.csv.newDepartments",
            &found.departments_created,
        ),
        ("admin.organization.csv.newGroups", &found.groups_created),
    ];
    let new = new
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(id, names)| quiet(with(id, "list", names.join(", "), cx), cx));
    let new: Vec<_> = new.collect();
    let titles = vec![
        (cx.text("admin.organization.csv.colRow"), Some(44.)),
        (cx.text("admin.organization.email"), Some(230.)),
        (cx.text("admin.organization.name"), Some(140.)),
        (cx.text("admin.organization.csv.colAction"), Some(110.)),
        (cx.text("admin.organization.csv.colDetails"), None),
    ];
    let rows = found.rows.iter().map(|row| {
        let tone = match row.action.as_str() {
            "error" => Tone::Bad,
            "create" | "reactivate" => Tone::Good,
            "suspend" => Tone::Look,
            _ => Tone::Plain,
        };
        let action = cx.text(&format!("admin.organization.csv.action.{}", row.action));
        vec![
            words(row.row.to_string()),
            words(row.email.clone()),
            words(row.name.clone().unwrap_or_default()),
            chip_in(action, tone, cx),
            words(row.error.clone().unwrap_or_else(|| row.changes.join("; "))),
        ]
    });
    let rows = rows.collect();
    // Whoever is new needs a code to take the account with.
    let created = found
        .rows
        .iter()
        .filter(|row| !found.dry_run && row.action == "create");
    let created: Vec<_> = created.filter_map(|row| row.user_id.clone()).collect();
    let codes = (!created.is_empty() && Known::may("identity.activations.manage", cx)).then(|| {
        press(
            "activate",
            "admin.organization.csv.activation.generateButton",
            cx,
        )
        .on_click(cx.listener(move |board, _, window, cx| {
            let known = Known::of(cx).people.clone();
            let people = created.iter().filter_map(|id| known.get(id).cloned());
            activate(board, people.collect(), window, cx);
        }))
    });
    let title = if found.dry_run {
        "admin.organization.csv.previewHeading"
    } else {
        "admin.organization.csv.appliedHeading"
    };
    block(
        cx.text(title),
        Some(cx.text_with(summary, &given)),
        codes
            .map(IntoElement::into_any_element)
            .into_iter()
            .collect(),
        cx,
    )
    .children(new)
    .child(table(titles, rows, cx))
    .into_any_element()
}

fn draw_departments(found: &DepartmentImportCsvOutput, cx: &App) -> AnyElement {
    let sum = &found.summary;
    let given = [
        ("created", sum.departments_created.into()),
        ("updated", sum.departments_updated.into()),
        ("moved", sum.departments_moved.into()),
        ("unchanged", sum.departments_unchanged.into()),
        ("members", sum.members_updated.into()),
        ("errors", sum.error_count.into()),
        ("warnings", sum.warning_count.into()),
    ];
    let (title, summary) = if found.applied {
        (
            "admin.organization.csv.appliedHeading",
            "admin.organization.departments.importApplied",
        )
    } else {
        (
            "admin.organization.csv.previewHeading",
            "admin.organization.departments.importSummary",
        )
    };
    let issues = |issues: &[ows_api::organization::department_import_csv::Warning], tone: Tone| {
        issues
            .iter()
            .map(|issue| {
                let words = format!("{}: {}", issue.row, issue.message);
                note("error", words, tone, cx).into_any_element()
            })
            .collect::<Parts>()
    };
    let titles = vec![
        (cx.text("admin.organization.departments.membership"), None),
        (cx.text("admin.organization.csv.colAction"), Some(130.)),
        (cx.text("admin.units.code"), Some(120.)),
    ];
    let rows = found.departments.iter().map(|change| {
        let action = format!(
            "admin.organization.departments.importAction.{}",
            change.action
        );
        vec![
            words(crate::known::path_words(&change.display_path)),
            chip_in(cx.text(&action), Tone::Plain, cx),
            words(change.code.clone().unwrap_or_default()),
        ]
    });
    let rows = rows.collect();
    block(
        cx.text(title),
        Some(cx.text_with(summary, &given)),
        vec![],
        cx,
    )
    .children(issues(&found.errors, Tone::Bad))
    .children(issues(&found.warnings, Tone::Look))
    .child(table(titles, rows, cx))
    .into_any_element()
}

//! Apps, Files: any file of the organization, whoever owns it: where it is, who has it, what is allowed, and giving it
//! to another person. Its content is not shown here.

use crate::common::*;
use ows_api::drive::{
    AdminAccessRevoke, AdminAccessRevokeInput, AdminFileGet, AdminFileGetInput, AdminFileGetOutput,
    AdminFileSearch, AdminFileSearchInput, AdminFileTransfer, AdminFileTransferInput,
    AdminSettingChange, AdminSettingChangeInput, admin_access_grant::Subject, admin_file_get::File,
};
use ows_ui::when::size;
use serde::Deserialize;

const KINDS: [&str; 12] = [
    "folder", "project", "doc", "sheet", "slide", "base", "board", "pdf", "flow", "site", "form",
    "file",
];
/// What a file's rules are about, in the page's order.
const SETTINGS: [&str; 5] = [
    "collaborators.view",
    "collaborators.invite",
    "copy",
    "take_out",
    "comment",
];
const SAVED: &str = "ui.saved";
/// The most the search gives at once.
const MOST: i64 = 100;

pub fn kind_name(kind: &str, cx: &App) -> SharedString {
    if KINDS.contains(&kind) {
        cx.text(&format!("admin.kind.{kind}"))
    } else {
        kind.to_owned().into()
    }
}
fn place_of(file: &File, cx: &App) -> SharedString {
    let path = file.path.iter().filter_map(|folder| folder.name.clone());
    let path: Vec<_> = path.collect();
    if path.is_empty() {
        cx.text("admin.drive.adminFiles.top")
    } else {
        path.join(" \u{203a} ").into()
    }
}
fn person_name(id: &str, cx: &App) -> SharedString {
    let person = Known::of(cx).people.get(id);
    person.map_or(id, |person| &person.name).to_owned().into()
}
fn owner_name(file: &File, cx: &App) -> SharedString {
    let name = file.owner.name.clone().map(SharedString::from);
    name.unwrap_or_else(|| person_name(&file.owner.id, cx))
}

pub struct Files {
    list: Entity<Records<File>>,
}
impl Made for Files {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, file: File, window, cx| {
            let list = board.sheet.list.clone();
            list.update(cx, |list, cx| list.mark(Some(file.id.clone()), cx));
            board.beside::<One>(file.id.clone(), window, cx, |_, _| One { id: file.id });
        });
        let states = vec![
            (String::new(), cx.text("admin.files.anywhere")),
            ("yes".into(), cx.text("admin.drive.adminFiles.inTrash")),
            ("no".into(), cx.text("admin.files.notInTrash")),
        ];
        let kinds = choices("admin.kind.", KINDS, cx);
        let list = cx.new(|cx| {
            Records::<File>::new(
                |file| file.id.clone(),
                |api, query| {
                    let input = AdminFileSearchInput {
                        query: query.words(),
                        kind: query.get("kind"),
                        trashed: query.get("trashed").map(|trashed| trashed == "yes"),
                        owner: query.get("owner"),
                        limit: Some(MOST),
                        after: query.after.clone(),
                    };
                    let files = api.call::<AdminFileSearch>(&input)?;
                    // A full page may have another after it, which begins after its last file.
                    let more = files.len() as i64 == MOST;
                    let next = files.last().filter(|_| more).map(|last| last.id.clone());
                    Ok(Batch { rows: files, next })
                },
                window,
                cx,
            )
            .column("admin.drive.adminFiles.name", |file, _| {
                file.name.clone().into()
            })
            .drawn(|file, cx| {
                let mut under = kind_name(&file.kind, cx).to_string();
                if file.trashed {
                    under = format!(
                        "{under} \u{b7} {}",
                        cx.text("admin.drive.adminFiles.inTrash")
                    );
                }
                two(file.name.clone(), under, cx)
            })
            .column("admin.drive.adminFiles.owner", owner_name)
            .wide(170.)
            .column("admin.drive.adminFiles.location", place_of)
            .column("admin.drive.adminFiles.modified", |file, cx| {
                when(Some(file.modified_at), cx)
            })
            .by(|file| file.modified_at)
            .wide(150.)
            .asked("admin.files.search", window, cx)
            .filtered("kind", all_and("admin.files.allKinds", kinds, cx))
            .filtered("trashed", states)
            .opens(move |file, window, cx| opened(file.clone(), window, cx))
            .saves("files.csv")
            .says("description", "admin.drive.adminFiles.none", None)
        });
        Self { list }
    }
}
impl Sheet for Files {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.drive.files")
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let above = vec![lead("admin.drive.adminFiles.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn went(board: &mut Board<Self>, _: &mut Window, cx: &mut Context<Board<Self>>) {
        if board.is_beside().is_none() {
            let list = board.sheet.list.clone();
            list.update(cx, |list, cx| list.mark(None, cx));
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

/// One file, beside the list.
struct One {
    id: String,
}
/// Who has a file, and how: the description of the capability leaves these open.
#[derive(Clone, Deserialize)]
struct Grant {
    subject: Subject,
    role: String,
    inherited: Option<String>,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rule {
    key: String,
    value: String,
    version: i64,
    #[serde(default)]
    from: String,
    locked: Option<Locked>,
    by_administrator: Option<By>,
    #[serde(default)]
    choices: Vec<Offer>,
}
#[derive(Clone, Deserialize)]
struct Locked {
    by: String,
    reason: String,
}
#[derive(Clone, Deserialize)]
struct By {
    id: String,
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Offer {
    value: String,
    available: bool,
    excluded_by: Option<String>,
}
fn read_as<T: for<'a> Deserialize<'a>>(values: &[Value]) -> Vec<T> {
    let values = values.iter().cloned();
    values
        .filter_map(|value| serde_json::from_value(value).ok())
        .collect()
}

/// Whom a grant names.
fn subject_name(subject: &Subject, cx: &App) -> SharedString {
    let id = subject.id.as_deref().unwrap_or_default();
    match subject.kind.as_str() {
        "members" => cx.text("admin.drive.adminFiles.everyone"),
        "group" => Known::group(id, cx),
        _ => person_name(id, cx),
    }
}

fn change_rule(
    board: &mut Board<One>,
    rule: &Rule,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let choices = rule
        .choices
        .iter()
        .filter(|choice| choice.available || choice.value == rule.value);
    let choices = choices.map(|choice| {
        let name = cx.text(&format!("admin.drive.adminFiles.atLeast.{}", choice.value));
        let shut = choice.excluded_by.as_ref();
        let shut = shut.map(|by| cx.text(&format!("admin.drive.adminFiles.excludedBy.{by}")));
        Choice::from((choice.value.clone(), name)).with(shut.unwrap_or_default())
    });
    let choices: Vec<_> = choices.collect();
    let locked = rule.locked.as_ref();
    let reason = locked
        .map(|locked| locked.reason.clone())
        .unwrap_or_default();
    let is_locked = locked.is_some();
    let form = Form::new(window, cx, |form| {
        form.one(
            "value",
            "admin.drive.adminFiles.value",
            &rule.value,
            choices,
        )
        .yes("lock", "admin.drive.adminFiles.lock", is_locked)
        .line("reason", "admin.drive.adminFiles.reason", &reason)
        .when("lock", &["true"])
        .needed();
    });
    let ask = Ask::new(rule_name(&rule.key, cx), cx.text("admin.save")).width(500.);
    let (id, rule) = (board.sheet.id.clone(), rule.clone());
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let lock = given.yes("lock").then(|| given.text("reason"));
        let lock =
            (lock != rule.locked.as_ref().map(|locked| locked.reason.clone())).then_some(lock);
        api.call::<AdminSettingChange>(&AdminSettingChangeInput {
            id: id.clone(),
            key: rule.key.clone(),
            value: given.text("value"),
            expected_version: rule.version,
            lock,
        })
    });
}
fn rule_name(key: &str, cx: &App) -> SharedString {
    let key = key.replace('.', "_");
    cx.text(&format!("admin.drive.adminFiles.setting.{key}"))
}
fn rule_source(rule: &Rule, cx: &App) -> SharedString {
    if let Some(locked) = &rule.locked {
        let given = [
            ("name", person_name(&locked.by, cx).to_string().into()),
            ("reason", locked.reason.clone().into()),
        ];
        return cx.text_with("admin.drive.adminFiles.lockedBy", &given);
    }
    if let Some(by) = &rule.by_administrator {
        return with(
            "admin.drive.adminFiles.setBy",
            "name",
            person_name(&by.id, cx),
            cx,
        );
    }
    cx.text(&format!("admin.drive.adminFiles.from.{}", rule.from))
}
fn transfer(
    board: &mut Board<One>,
    file: &File,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let owner = file.owner.id.clone();
    let form = Form::new(window, cx, |form| {
        form.note("admin.drive.adminFiles.transferLead")
            .people("to", "admin.drive.adminFiles.newOwner", |people| {
                people
                    .finds(&["person"], &["directory"])
                    .without([owner])
                    .one()
            })
            .needed();
    });
    let ask = asking(
        "admin.drive.adminFiles.transfer",
        "admin.drive.adminFiles.transferButton",
        cx,
    );
    let id = file.id.clone();
    board.ask(
        ask,
        form,
        "admin.files.transferred",
        window,
        cx,
        move |api, given| {
            api.call::<AdminFileTransfer>(&AdminFileTransferInput {
                id: id.clone(),
                to: given.person("to").unwrap_or_default(),
            })
        },
    );
}
impl Sheet for One {
    type Read = AdminFileGetOutput;
    const FOLLOWS: &'static [&'static str] = &["files.", "authorization."];

    fn read(&self, _: &Route, _: &App) -> Reading<AdminFileGetOutput> {
        let id = self.id.clone();
        reading(move |api| api.call::<AdminFileGet>(&AdminFileGetInput { id }))
    }
    fn title(&self, read: Option<&AdminFileGetOutput>, _: &App) -> SharedString {
        read.map(|read| read.file.name.clone().into())
            .unwrap_or_default()
    }
    fn actions(_: &Board<Self>, read: &AdminFileGetOutput, cx: &mut Context<Board<Self>>) -> Parts {
        let file = read.file.clone();
        if file.drive_id.is_some() || file.kind == "project" {
            return vec![];
        }
        let label = "admin.drive.adminFiles.transfer";
        vec![also("transfer", label, cx, move |board, window, cx| {
            transfer(board, &file, window, cx);
        })]
    }
    fn draw(
        board: &Board<Self>,
        read: &AdminFileGetOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let file = &read.file;
        let mut rows = vec![
            (
                cx.text("admin.drive.adminFiles.owner"),
                owner_name(file, cx),
            ),
            (
                cx.text("admin.drive.adminFiles.type"),
                kind_name(&file.kind, cx),
            ),
            (
                cx.text("admin.drive.adminFiles.location"),
                place_of(file, cx),
            ),
            (
                cx.text("admin.drive.adminFiles.created"),
                when(Some(file.created_at), cx),
            ),
            (
                cx.text("admin.drive.adminFiles.modified"),
                when(Some(file.modified_at), cx),
            ),
        ];
        if let Some(bytes) = file.size {
            rows.push((cx.text("admin.files.size"), size(bytes as i64).into()));
        }
        if file.trashed {
            rows.push((
                cx.text("admin.drive.adminFiles.inTrash"),
                cx.text("admin.drive.adminFiles.yes"),
            ));
        }
        let about = block(
            cx.text("admin.files.about"),
            Some(cx.text("admin.drive.adminFiles.detailsLead")),
            vec![],
            cx,
        )
        .child(facts(rows, cx))
        .into_any_element();
        Body::Parts(vec![
            about,
            draw_grants(board, read, cx),
            draw_rules(board, &read_as(&read.access.settings), cx),
        ])
    }
}
fn draw_grants(
    board: &Board<One>,
    read: &AdminFileGetOutput,
    cx: &mut Context<Board<One>>,
) -> AnyElement {
    let owner = line(
        None,
        owner_name(&read.file, cx),
        [cx.text("admin.drive.adminFiles.ownership")],
        vec![quiet(cx.text("admin.drive.adminFiles.ownerRole"), cx).into_any_element()],
        cx,
    );
    let mut rows = vec![owner.into_any_element()];
    let grants: Vec<Grant> = read_as(&read.access.grants);
    for (at, grant) in grants.into_iter().enumerate() {
        let through = match &grant.inherited {
            Some(from) if read.file.drive_id.as_ref() == Some(from) => {
                "admin.drive.adminFiles.from.drive"
            }
            Some(_) => "admin.drive.adminFiles.fromFolder",
            None => "admin.drive.adminFiles.onThisFile",
        };
        let role = cx.text(&format!("admin.drive.adminFiles.roles.{}", grant.role));
        let mut back = vec![quiet(role, cx).into_any_element()];
        let name = subject_name(&grant.subject, cx);
        if grant.inherited.is_none() {
            let (id, subject, title) = (read.file.id.clone(), grant.subject.clone(), name.clone());
            let label = "admin.drive.adminFiles.remove";
            back.push(tool(
                format!("revoke {at}"),
                "close",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let words = (
                        with("admin.files.revokeTitle", "name", title.clone(), cx),
                        cx.text("admin.files.revokeLead"),
                        cx.text("admin.drive.adminFiles.remove"),
                    );
                    let input = AdminAccessRevokeInput {
                        id: id.clone(),
                        subject: subject.clone(),
                    };
                    board.sure(words, true, SAVED, window, cx, move |api| {
                        api.call::<AdminAccessRevoke>(&input)
                    });
                },
            ));
        }
        rows.push(line(None, name, [cx.text(through)], back, cx).into_any_element());
    }
    block(cx.text("admin.drive.adminFiles.access"), None, vec![], cx)
        .child(lines(rows, cx))
        .into_any_element()
}
fn draw_rules(board: &Board<One>, rules: &[Rule], cx: &mut Context<Board<One>>) -> AnyElement {
    let ordered = SETTINGS
        .iter()
        .filter_map(|key| rules.iter().find(|rule| rule.key == *key));
    let rows = ordered.map(|rule| {
        let value = cx.text(&format!("admin.drive.adminFiles.atLeast.{}", rule.value));
        let one = rule.clone();
        let id = format!("rule {}", rule.key);
        let edit = tool(
            id,
            "edit",
            "admin.change",
            board,
            cx,
            move |board, window, cx| {
                change_rule(board, &one, window, cx);
            },
        );
        let front = rule.locked.is_some().then(|| front("lock", cx));
        let under = [value, rule_source(rule, cx)];
        line(front, rule_name(&rule.key, cx), under, vec![edit], cx).into_any_element()
    });
    let rows = rows.collect();
    block(cx.text("admin.drive.adminFiles.settings"), None, vec![], cx)
        .child(lines(rows, cx))
        .into_any_element()
}

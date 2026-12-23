//! Apps, Classification labels: what files can be marked with, the fields of each label, and what a label forbids.

use crate::common::*;
use ows_api::drive::{
    LabelDefinitionArchive, LabelDefinitionArchiveInput, LabelDefinitionCreate,
    LabelDefinitionCreateInput, LabelDefinitionList, LabelDefinitionListInput,
    LabelDefinitionUpdate, LabelDefinitionUpdateInput,
    label_definition_create::{Field, Option2 as Offer, Rules},
    label_definition_list::Definition,
};
use serde_json::json;

const COLORS: [&str; 7] = ["gray", "blue", "green", "yellow", "orange", "red", "purple"];
const TYPES: [&str; 5] = ["selection", "text", "integer", "date", "boolean"];
/// The rows of a label's dialog for its fields: those it has, and room for more.
const ROOM: usize = 3;
const FIELD: [[&str; 4]; 8] = [
    ["field0", "type0", "needed0", "options0"],
    ["field1", "type1", "needed1", "options1"],
    ["field2", "type2", "needed2", "options2"],
    ["field3", "type3", "needed3", "options3"],
    ["field4", "type4", "needed4", "options4"],
    ["field5", "type5", "needed5", "options5"],
    ["field6", "type6", "needed6", "options6"],
    ["field7", "type7", "needed7", "options7"],
];

pub struct Labels {
    list: Entity<Records<Definition>>,
}
impl Made for Labels {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let edit = on_one(
            cx,
            |board: &mut Board<Self>, label: Definition, window, cx| {
                ask(board, Some(label), window, cx);
            },
        );
        let opened = on(
            cx,
            |board: &mut Board<Self>, label: Definition, window, cx| {
                ask(board, Some(label), window, cx);
            },
        );
        let archive = on_one(
            cx,
            |board: &mut Board<Self>, label: Definition, window, cx| {
                let words = (
                    with("admin.labels.archiveTitle", "name", &label.name, cx),
                    cx.text("admin.labels.archiveLead"),
                    cx.text("admin.drive.labels.admin.archive"),
                );
                let input = LabelDefinitionArchiveInput {
                    id: label.id,
                    expected_version: label.version,
                };
                let said = "admin.drive.labels.admin.archived";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<LabelDefinitionArchive>(&input)
                });
            },
        );
        let states = vec![
            ("active".into(), cx.text("admin.drive.labels.state.active")),
            (
                String::new(),
                cx.text("admin.drive.labels.admin.showArchived"),
            ),
        ];
        let list = cx.new(|cx| {
            Records::<Definition>::new(
                |label| label.id.clone(),
                |api, query| {
                    let archived = query.get("state").is_none();
                    let input = LabelDefinitionListInput {
                        include_archived: Some(archived),
                    };
                    Ok(api.call::<LabelDefinitionList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.drive.labels.admin.name", |label, _| {
                label.name.clone().into()
            })
            .drawn(|label, cx| two(label.name.clone(), label.description.clone(), cx))
            .column("admin.drive.labels.admin.fields", |label, cx| {
                let fields = label.fields.iter().map(|field| {
                    let kind = cx.text(&format!("admin.drive.labels.fieldType.{}", field.r#type));
                    let needed = if field.required == Some(true) {
                        "*"
                    } else {
                        ""
                    };
                    format!("{} ({kind}{needed})", field.name)
                });
                fields.collect::<Vec<_>>().join(", ").into()
            })
            .column("admin.drive.labels.admin.rules", |label, cx| {
                let rules = label.rules.clone().unwrap_or_default();
                let outside = (rules.no_external_sharing == Some(true)).then(|| {
                    cx.text("admin.drive.labels.admin.ruleNoExternalSharing")
                        .to_string()
                });
                let taken = (rules.no_download == Some(true)).then(|| {
                    cx.text("admin.drive.labels.admin.ruleNoDownload")
                        .to_string()
                });
                let rules: Vec<_> = outside.into_iter().chain(taken).collect();
                rules.join(", ").into()
            })
            .column("admin.drive.labels.admin.state", |label, cx| {
                cx.text(&format!("admin.drive.labels.state.{}", label.state))
            })
            .wide(100.)
            .filtered("state", states)
            .searched("admin.labels.search", window, cx)
            .act("edit", "edit", "admin.drive.labels.admin.edit", edit)
            .act(
                "archive",
                "archive",
                "admin.drive.labels.admin.archive",
                archive,
            )
            .may(|label, _| label.state == "active")
            .opens(move |label, window, cx| opened(label.clone(), window, cx))
            .says("label", "admin.labels.none", None)
            .follows(&["drive.label"], cx)
        });
        Self { list }
    }
}

fn ask(
    board: &mut Board<Labels>,
    label: Option<Definition>,
    window: &mut Window,
    cx: &mut Context<Board<Labels>>,
) {
    let is_new = label.is_none();
    let now = label.unwrap_or_default();
    let mut colors = vec![Choice::from(("", cx.text("admin.drive.labels.color.none")))];
    colors.extend(choices("admin.drive.labels.color.", COLORS, cx));
    let color = if is_new {
        "blue"
    } else {
        now.color.as_deref().unwrap_or_default()
    }
    .to_owned();
    let rules = now.rules.clone().unwrap_or_default();
    let types = choices("admin.drive.labels.fieldType.", TYPES, cx);
    let hints = [
        cx.text("admin.drive.labels.admin.namePlaceholder"),
        cx.text("admin.drive.labels.admin.descriptionPlaceholder"),
        cx.text("admin.drive.labels.admin.optionsPlaceholder"),
    ];
    let [name_hint, description_hint, options_hint] = hints;
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.drive.labels.admin.name", &now.name)
            .needed()
            .hint(name_hint)
            .line(
                "description",
                "admin.drive.labels.admin.description",
                &now.description,
            )
            .hint(description_hint)
            .one("color", "admin.drive.labels.admin.color", &color, colors)
            .heading("admin.drive.labels.admin.rules")
            .yes(
                "outside",
                "admin.drive.labels.admin.ruleNoExternalSharing",
                rules.no_external_sharing == Some(true),
            )
            .yes(
                "taken",
                "admin.drive.labels.admin.ruleNoDownload",
                rules.no_download == Some(true),
            )
            .heading("admin.drive.labels.admin.fields")
            .note("admin.labels.fieldsLead");
        for (at, names) in FIELD.iter().enumerate().take(now.fields.len() + ROOM) {
            let [name, kind, needed, options] = *names;
            let field = now.fields.get(at);
            let offers = field.and_then(|field| field.options.as_ref());
            let offers = offers
                .into_iter()
                .flatten()
                .map(|offer| offer.label.clone());
            let offers: Vec<_> = offers.collect();
            form.line(
                name,
                "admin.drive.labels.admin.fieldName",
                field.map_or("", |field| &field.name),
            )
            .one(
                kind,
                "admin.labels.fieldType",
                field.map_or("text", |field| &field.r#type),
                types.clone(),
            )
            .line(options, "admin.labels.options", &offers.join(", "))
            .hint(options_hint.clone())
            .when(kind, &["selection"])
            .yes(
                needed,
                "admin.drive.labels.admin.required",
                field.is_some_and(|field| field.required == Some(true)),
            );
        }
    });
    let (ask, said) = if is_new {
        (
            asking(
                "admin.drive.labels.admin.createHeading",
                "admin.drive.labels.admin.create",
                cx,
            ),
            "admin.drive.labels.admin.created",
        )
    } else {
        (
            asking(
                "admin.drive.labels.admin.editHeading",
                "admin.drive.labels.admin.save",
                cx,
            ),
            "admin.drive.labels.admin.updated",
        )
    };
    board.ask(
        ask.width(600.),
        form,
        said,
        window,
        cx,
        move |api, given| {
            let fields = FIELD.iter().enumerate().filter_map(|(at, names)| {
                let [name, kind, needed, options] = *names;
                let title = given.some(name)?;
                // A field keeps its id, and an option its own, so that files marked with them keep what they say.
                let before = now.fields.get(at);
                let kind = given.text(kind);
                let offers = (kind == "selection").then(|| {
                    let offers = given.text(options);
                    let known = before.and_then(|field| field.options.as_ref());
                    let offers = offers.split([',', '\u{ff0c}']).map(str::trim);
                    let offers = offers.filter(|offer| !offer.is_empty()).map(|label| {
                        let known =
                            known.and_then(|known| known.iter().find(|one| one.label == label));
                        Offer {
                            id: known.and_then(|known| known.id.clone()),
                            label: label.to_owned(),
                            color: known.and_then(|known| known.color.clone()),
                        }
                    });
                    offers.collect()
                });
                Some(Field {
                    id: before.and_then(|field| field.id.clone()),
                    name: title,
                    r#type: kind,
                    required: Some(given.yes(needed)),
                    options: offers,
                })
            });
            let fields: Vec<_> = fields.collect();
            let (outside, taken) = (given.yes("outside"), given.yes("taken"));
            let rules = (outside || taken).then(|| Rules {
                no_external_sharing: outside.then_some(true),
                no_download: taken.then_some(true),
            });
            let color = given.some("color");
            if is_new {
                return api.call::<LabelDefinitionCreate>(&LabelDefinitionCreateInput {
                    name: given.text("name"),
                    description: Some(given.text("description")),
                    color,
                    fields: Some(fields),
                    rules,
                });
            }
            api.call::<LabelDefinitionUpdate>(&LabelDefinitionUpdateInput {
                id: now.id.clone(),
                expected_version: now.version,
                name: Some(given.text("name")),
                description: Some(given.text("description")),
                color: Some(json!(color)),
                fields: Some(fields),
                rules: Some(json!(rules)),
                state: None,
            })
        },
    );
}

impl Sheet for Labels {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.drive.labels.admin.title")
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        let label = "admin.drive.labels.admin.create";
        vec![first("create-label", label, cx, |board, window, cx| {
            ask(board, None, window, cx);
        })]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let above = vec![lead("admin.drive.labels.admin.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

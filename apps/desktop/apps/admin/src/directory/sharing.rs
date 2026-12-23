//! Directory, Directory settings: who finds whom in the directory, what is shown of people and what they change
//! themselves, the organization's own fields, and the smallest group a report names.

use crate::common::*;
use ows_api::organization::{
    DirectoryAttributeDelete, DirectoryAttributeDeleteInput, DirectoryAttributeSave,
    DirectoryAttributeSaveInput, DirectorySettingsGet, DirectorySettingsGetInput,
    DirectorySettingsGetOutput as Now, DirectorySettingsUpdate, DirectorySettingsUpdateInput,
    PrivacyGet, PrivacyGetInput, PrivacyGetOutput, PrivacyUpdate, PrivacyUpdateInput,
    directory_settings_get::CustomAttribute,
};

const SHARING: [&str; 2] = ["enabled", "disabled"];
const SCOPES: [&str; 3] = ["everyone", "own_and_descendants", "selected_departments"];
const EXTERNAL: [&str; 3] = ["none", "organization_users", "all_contacts"];
const FIELDS: [&str; 8] = [
    "title",
    "department",
    "manager",
    "phone",
    "location",
    "employeeId",
    "costCenter",
    "customAttributes",
];
const OWN_FIELDS: [&str; 4] = ["reading", "title", "phone", "location"];
/// What members change of their account, and the picture of those who have none.
const ACCOUNT: &[&str] = &[
    "identity.memberCanEditName",
    "identity.memberCanEditAvatar",
    "identity.defaultAvatarStyle",
];

pub struct Sharing {
    account: Entity<Settings>,
}
impl Made for Sharing {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            account: Settings::named(ACCOUNT, window, cx),
        }
    }
}

/// A list of fields by their names, or the word for none.
fn fields(values: &[String], cx: &App) -> SharedString {
    let names = values
        .iter()
        .map(|value| cx.text(&format!("admin.organization.dirAdmin.field.{value}")));
    let names: Vec<_> = names.map(|name| name.to_string()).collect();
    if names.is_empty() {
        cx.text("admin.none")
    } else {
        names.join(", ").into()
    }
}
fn change(
    board: &mut Board<Sharing>,
    now: &Now,
    window: &mut Window,
    cx: &mut Context<Board<Sharing>>,
) {
    let explained = |prefix: &str, values: &[&'static str], cx: &App| {
        let values = values.iter().map(|value| {
            let lead = cx.text(&format!("{prefix}{value}.lead"));
            Choice::from((*value, cx.text(&format!("{prefix}{value}")))).with(lead)
        });
        values.collect::<Vec<_>>()
    };
    let sharing = explained("admin.organization.dirAdmin.sharing.", &SHARING, cx);
    let external = explained("admin.organization.dirAdmin.external.", &EXTERNAL, cx);
    let scopes = choices("admin.organization.dirAdmin.deptScope.", SCOPES, cx);
    let visible = choices("admin.organization.dirAdmin.field.", FIELDS, cx);
    let own = choices("admin.organization.dirAdmin.field.", OWN_FIELDS, cx);
    let units = Known::of(cx).departments.clone();
    let form = Form::new(window, cx, |form| {
        form.open(
            "sharing",
            "admin.organization.dirAdmin.sharing",
            &now.sharing,
            sharing,
        )
        .open(
            "scope",
            "admin.organization.dirAdmin.departmentScope",
            &now.directory_visibility,
            scopes,
        )
        .ticks(
            "units",
            "admin.organization.orgRoles.department",
            now.directory_visible_departments.clone(),
            units,
        )
        .when("scope", &["selected_departments"])
        .open(
            "external",
            "admin.organization.dirAdmin.external",
            &now.external_sharing,
            external,
        )
        .ticks(
            "visible",
            "admin.organization.dirAdmin.visibleFields",
            now.visible_fields.clone(),
            visible,
        )
        .ticks(
            "own",
            "admin.organization.dirAdmin.editableFields",
            now.editable_fields.clone(),
            own,
        );
    });
    let ask = Ask::new(
        cx.text("admin.organization.dirAdmin.title"),
        cx.text("admin.organization.save"),
    )
    .width(620.);
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        |api, given| {
            api.call::<DirectorySettingsUpdate>(&DirectorySettingsUpdateInput {
                sharing: given.some("sharing"),
                external_sharing: given.some("external"),
                directory_visibility: given.some("scope"),
                directory_visible_departments: Some(given.many("units")),
                visible_fields: Some(given.many("visible")),
                editable_fields: Some(given.many("own")),
            })
        },
    );
}
fn add_field(board: &mut Board<Sharing>, window: &mut Window, cx: &mut Context<Board<Sharing>>) {
    let kinds = choices(
        "admin.organization.dirAdmin.attrType.",
        ["text", "number", "boolean", "date"],
        cx,
    );
    let seen = choices(
        "admin.organization.dirAdmin.attrVis.",
        ["organization", "admins_only"],
        cx,
    );
    let hints = [
        cx.text("admin.organization.dirAdmin.attributes.keyPlaceholder"),
        cx.text("admin.organization.dirAdmin.attributes.labelPlaceholder"),
    ];
    let [key, label] = hints;
    let form = Form::new(window, cx, |form| {
        form.line("key", "admin.organization.dirAdmin.attributes.key", "")
            .needed()
            .hint(key)
            .line("label", "admin.organization.dirAdmin.attributes.label", "")
            .needed()
            .hint(label)
            .one(
                "kind",
                "admin.organization.dirAdmin.attributes.type",
                "text",
                kinds,
            )
            .one(
                "seen",
                "admin.organization.dirAdmin.attributes.visibility",
                "organization",
                seen,
            )
            .yes(
                "own",
                "admin.organization.dirAdmin.attributes.selfEditableHint",
                false,
            );
    });
    let ask = asking(
        "admin.organization.dirAdmin.attributes.add",
        "admin.organization.dirAdmin.attributes.save",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        |api, given| {
            api.call::<DirectoryAttributeSave>(&DirectoryAttributeSaveInput {
                key: given.text("key").to_lowercase(),
                label: given.text("label"),
                value_type: given.some("kind"),
                visibility: given.some("seen"),
                self_editable: Some(given.yes("own")),
            })
        },
    );
}
fn change_smallest(
    board: &mut Board<Sharing>,
    now: i64,
    window: &mut Window,
    cx: &mut Context<Board<Sharing>>,
) {
    let form = Form::new(window, cx, |form| {
        let label = "admin.organization.privacy.minimumGroupSizeLabel";
        form.number("size", label, Some(now)).needed();
    });
    let ask = asking(
        "admin.organization.privacy.title",
        "admin.organization.save",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        |api, given| {
            api.call::<PrivacyUpdate>(&PrivacyUpdateInput {
                minimum_group_size: given.whole("size").unwrap_or_default(),
            })
        },
    );
}

impl Sheet for Sharing {
    type Read = (Now, PrivacyGetOutput);
    const FOLLOWS: &'static [&'static str] = &["organization.directory", "organization.privacy"];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| {
            Ok((
                api.call::<DirectorySettingsGet>(&DirectorySettingsGetInput {})?,
                api.call::<PrivacyGet>(&PrivacyGetInput {})?,
            ))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.organization.dirAdmin.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.organization.dirAdmin.lead"))
    }
    fn draw(
        board: &Board<Self>,
        (now, privacy): &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let whole = now.clone();
        let edit = also("change", "admin.change", cx, move |board, window, cx| {
            change(board, &whole, window, cx);
        });
        let units = now.directory_visible_departments.iter();
        let units: Vec<_> = units
            .map(|id| Known::department(id, cx).to_string())
            .collect();
        let scope = format!(
            "admin.organization.dirAdmin.deptScope.{}",
            now.directory_visibility
        );
        let scope = match now.directory_visibility.as_str() {
            "selected_departments" => units.join(", ").into(),
            _ => cx.text(&scope),
        };
        let named = |prefix: &str, value: &str| cx.text(&format!("{prefix}{value}"));
        let rows = vec![
            (
                cx.text("admin.organization.dirAdmin.sharing"),
                named("admin.organization.dirAdmin.sharing.", &now.sharing),
            ),
            (
                cx.text("admin.organization.dirAdmin.departmentScope"),
                scope,
            ),
            (
                cx.text("admin.organization.dirAdmin.external"),
                named(
                    "admin.organization.dirAdmin.external.",
                    &now.external_sharing,
                ),
            ),
            (
                cx.text("admin.organization.dirAdmin.visibleFields"),
                fields(&now.visible_fields, cx),
            ),
            (
                cx.text("admin.organization.dirAdmin.editableFields"),
                fields(&now.editable_fields, cx),
            ),
        ];
        let sharing = block(
            cx.text("admin.organization.dirAdmin.sharing"),
            Some(cx.text("admin.organization.dirAdmin.sharingLead")),
            vec![edit],
            cx,
        )
        .child(facts(rows, cx))
        .into_any_element();
        let account = block(
            cx.text("admin.organization.dirAdmin.identityEditing.title"),
            Some(cx.text("admin.organization.dirAdmin.identityEditing.lead")),
            vec![],
            cx,
        )
        .child(board.sheet.account.clone())
        .into_any_element();
        let smallest = privacy.minimum_group_size;
        let edit = also(
            "change-smallest",
            "admin.change",
            cx,
            move |board, window, cx| {
                change_smallest(board, smallest, window, cx);
            },
        );
        let floor = [("floor", privacy.hard_floor.into())];
        let words = cx.text_with("admin.organization.privacy.minimumGroupSizeLead", &floor);
        let privacy = block(
            cx.text("admin.organization.privacy.title"),
            Some(words),
            vec![edit],
            cx,
        )
        .child(facts(
            vec![(
                cx.text("admin.organization.privacy.minimumGroupSize"),
                smallest.to_string().into(),
            )],
            cx,
        ))
        .into_any_element();
        Body::Parts(vec![
            sharing,
            account,
            draw_fields(&now.custom_attributes, cx),
            privacy,
        ])
    }
}
fn draw_fields(fields: &[CustomAttribute], cx: &mut Context<Board<Sharing>>) -> AnyElement {
    let add = also(
        "add-field",
        "admin.organization.dirAdmin.attributes.add",
        cx,
        |board, window, cx| add_field(board, window, cx),
    );
    let rows = fields.iter().map(|field| {
        let kind = format!("admin.organization.dirAdmin.attrType.{}", field.value_type);
        let seen = format!("admin.organization.dirAdmin.attrVis.{}", field.visibility);
        let own = field
            .self_editable
            .then(|| cx.text("admin.organization.dirAdmin.attributes.selfEditable"));
        let mut under = vec![
            format!("{} \u{b7} {}", field.key, cx.text(&kind)).into(),
            cx.text(&seen),
        ];
        under.extend(own);
        let one = field.clone();
        let id = SharedString::from(format!("delete-field-{}", field.key));
        let label = "admin.organization.dirAdmin.attributes.delete";
        let delete = icon_button(id, "delete", cx.text(label))
            .on_click(cx.listener(move |board, _, window, cx| {
                let key = one.key.clone();
                let words = (
                    with("admin.field.deleteTitle", "name", &one.label, cx),
                    cx.text("admin.field.deleteLead"),
                    cx.text("admin.organization.dirAdmin.attributes.delete"),
                );
                board.sure(words, true, "admin.field.deleted", window, cx, move |api| {
                    let key = key.clone();
                    api.call::<DirectoryAttributeDelete>(&DirectoryAttributeDeleteInput { key })
                });
            }))
            .named(format!("delete field {}", field.key))
            .into_any_element();
        line(None, field.label.clone(), under, vec![delete], cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("admin.organization.dirAdmin.attributes.none"), cx));
    block(
        cx.text("admin.organization.dirAdmin.attributes.title"),
        Some(cx.text("admin.organization.dirAdmin.attributes.lead")),
        vec![add],
        cx,
    )
    .children(none)
    .child(lines(rows, cx))
    .into_any_element()
}

//! Data, Published nodes: a query or a call that is written once by who knows the data, and used by others through a
//! few fields, each version kept, and given to departments, groups, roles and people.

use super::data::{Data, enabled};
use crate::common::*;
use ows_api::{
    automation::{
        DatanodeAdminList, DatanodeAdminListInput, DatanodeCreate, DatanodeCreateInput,
        DatanodeGrantCreate, DatanodeGrantCreateInput, DatanodeGrantList, DatanodeGrantListInput,
        DatanodeGrantRevoke, DatanodeGrantRevokeInput, DatanodeUpdate, DatanodeUpdateInput,
        DatanodeVersions, DatanodeVersionsInput,
        datanode_admin_list::Node,
        datanode_create::{ParameterSchemaItem as NewParameter, Spec as NewSpec},
        datanode_grant_list::Grant,
        datanode_list::ParameterSchemaItem as Parameter,
        datanode_versions::Version,
    },
    organization::{RoleList, RoleListInput},
};
use std::collections::BTreeMap;

type Page = Board<Data>;
const TYPES: [&str; 4] = ["string", "number", "integer", "boolean"];
/// What the server fills in of the person who runs it, so that nobody can ask for someone else's.
const OF_CALLER: [&str; 4] = [
    "caller.id",
    "caller.email",
    "caller.department",
    "caller.departmentPath",
];

/// The fields of a node as the form takes them, one in a line: a name, a type and what the person reads.
fn write_parameters(parameters: &[Parameter]) -> String {
    let lines = parameters.iter().map(|one| {
        let label = one.label.as_deref().unwrap_or(&one.name);
        format!("{}:{}:{label}", one.name, one.r#type)
    });
    lines.collect::<Vec<_>>().join("\n")
}
fn read_parameters(written: &str) -> Vec<NewParameter> {
    let lines = written
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let read = |line: &str| {
        let mut parts = line.splitn(3, ':').map(|part| part.trim().to_owned());
        let name = parts.next().unwrap_or_default();
        let kind = parts.next().filter(|kind| TYPES.contains(&kind.as_str()));
        let label = parts.next().filter(|label| !label.is_empty());
        NewParameter {
            label: Some(label.unwrap_or_else(|| name.clone())),
            r#type: kind.unwrap_or_else(|| "string".into()),
            required: Some(true),
            name,
            ..Default::default()
        }
    };
    lines.map(read).collect()
}
fn write_bindings(bindings: &BTreeMap<String, String>) -> String {
    let lines = bindings
        .iter()
        .map(|(name, value)| format!("{name}={value}"));
    lines.collect::<Vec<_>>().join("\n")
}
fn read_bindings(written: &str) -> BTreeMap<String, String> {
    let lines = written.lines().filter_map(|line| line.split_once('='));
    let lines = lines.map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()));
    let known =
        lines.filter(|(name, value)| !name.is_empty() && OF_CALLER.contains(&value.as_str()));
    known.collect()
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Node>> {
    let (grants, opened) = (on_one(cx, show_grants), on(cx, show_grants));
    let versions = on_one(cx, |board: &mut Page, node: Node, window, cx| {
        let input = DatanodeVersionsInput { node_id: node.id };
        let work = move |api: &Api| api.call::<DatanodeVersions>(&input);
        board.act_then(window, cx, work, move |_, found, window, cx| {
            let title = with("admin.flows.datasync.versionsTitle", "name", node.name, cx);
            tell(
                title,
                520.,
                move |_, cx| draw_versions(&found.versions, cx),
                window,
                cx,
            );
        });
    });
    let change = on_one(cx, |board: &mut Page, node: Node, window, cx| {
        publish(board, Some(node), window, cx);
    });
    let turn = on_one(cx, |board: &mut Page, node: Node, window, cx| {
        let input = DatanodeUpdateInput {
            id: node.id,
            enabled: Some(!node.enabled),
            ..Default::default()
        };
        let work = move |api: &Api| api.call::<DatanodeUpdate>(&input);
        if !node.enabled {
            return board.act("admin.data.on", window, cx, work);
        }
        let words = (
            with("admin.connectors.offTitle", "name", node.name, cx),
            cx.text("admin.data.nodeOffLead"),
            cx.text("admin.flows.connectors.turnOff"),
        );
        board.sure(words, true, "admin.data.off", window, cx, work);
    });
    cx.new(|cx| {
        Records::<Node>::new(
            |node| node.id.clone(),
            |api, _| {
                let input = DatanodeAdminListInput::default();
                Ok(api.call::<DatanodeAdminList>(&input)?.nodes.into())
            },
            window,
            cx,
        )
        .column("admin.flows.mine.name", |node, _| node.name.clone().into())
        .drawn(|node, cx| two(node.name.clone(), node.description.clone(), cx))
        .column("admin.flows.datasync.layer", |node, cx| {
            let layer = cx.text(&format!("admin.flows.datasync.layer.{}", node.layer));
            let mode = cx.text(&format!(
                "admin.flows.datasync.accessMode.{}",
                node.access_mode
            ));
            format!("{layer} \u{b7} {mode}").into()
        })
        .wide(160.)
        .column("admin.flows.datasync.version", |node, _| {
            format!("v{}", node.current_version).into()
        })
        .wide(80.)
        .column("admin.flows.datasync.protections", |node, cx| {
            let rows = node.row_limit.to_string();
            let mut said = vec![with(
                "admin.flows.datasync.rowLimitSummary",
                "limit",
                rows,
                cx,
            )];
            if let Some(label) = &node.sensitivity_label_name {
                said.push(with(
                    "admin.flows.datasync.labelBadge",
                    "name",
                    label.clone(),
                    cx,
                ));
            }
            said.join(" \u{b7} ").into()
        })
        .column("admin.flows.connectors.state", |_, _| {
            SharedString::default()
        })
        .drawn(|node, cx| enabled(node.enabled, cx))
        .wide(110.)
        .searched("ui.search", window, cx)
        .opens(move |node, window, cx| opened(node.clone(), window, cx))
        .act("grants", "group", "admin.flows.datasync.grants", grants)
        .act(
            "versions",
            "history",
            "admin.flows.datasync.versions",
            versions,
        )
        .act("edit", "edit", "admin.flows.datasync.edit", change)
        .act("turn", "power_settings_new", "admin.connectors.turn", turn)
        .says("dataset", "admin.flows.datasync.emptyNodes", None)
    })
}
fn draw_versions(versions: &[Version], cx: &App) -> AnyElement {
    let rows = versions.iter().map(|one| {
        let limit = one.row_limit.to_string();
        let under = [
            with("admin.flows.datasync.rowLimitSummary", "limit", limit, cx),
            one.sensitivity_label_name
                .clone()
                .unwrap_or_default()
                .into(),
        ];
        let title = format!("v{} \u{b7} {}", one.version, cx.long(one.created_at as i64));
        line(None, title, under, vec![], cx).into_any_element()
    });
    lines(rows.collect(), cx).into_any_element()
}
pub fn publish(board: &mut Page, now: Option<Node>, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    // An operation of a service and a query of a database are asked for in other fields: the choice carries which.
    let sources = read.sources.iter().map(|source| {
        let kind = cx.text(&format!("admin.flows.datasync.kind.{}", source.kind));
        Choice::from((source.id.clone(), source.name.clone())).with(kind.to_string())
    });
    let sources: Vec<_> = sources.collect();
    let http = |id: &str| {
        read.sources
            .iter()
            .any(|one| one.id == id && one.kind == "http")
    };
    let services: Vec<String> = read
        .sources
        .iter()
        .filter(|one| one.kind == "http")
        .map(|one| one.id.clone())
        .collect();
    let first = sources
        .first()
        .map(|one| one.value.clone())
        .unwrap_or_default();
    let is_http = match &now {
        Some(node) => node.kind == "http_operation",
        None => http(&first),
    };
    let none = cx.text("admin.flows.datasync.noLabel");
    let mut labels = vec![Choice::from((String::new(), none))];
    labels.extend(read.labels.iter().cloned());
    let modes = choices("admin.flows.datasync.accessMode.", ["read", "write"], cx);
    let kinds = choices(
        "admin.data.nodeKind.",
        ["database_query", "http_operation"],
        cx,
    );
    let node = now.clone().unwrap_or_default();
    let spec = node.spec.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        const QUERY: &[&str] = &["database_query"];
        const HTTP: &[&str] = &["http_operation"];
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let hint = |form: &Making, name: &str| {
            form.app()
                .text(&format!("admin.flows.datasync.placeholder.{name}"))
        };
        let kind = if is_http { HTTP[0] } else { QUERY[0] };
        if now.is_none() {
            form.pick("source", "admin.flows.datasync.connection", &first, sources)
                .needed();
        }
        form.one("kind", "admin.data.nodeKind", kind, kinds)
            .line("name", "admin.flows.mine.name", &node.name)
            .needed()
            .line(
                "about",
                "admin.flows.connectors.description",
                &node.description,
            )
            .needed();
        let mode = if node.access_mode.is_empty() {
            "read"
        } else {
            &node.access_mode
        };
        form.one("mode", "admin.flows.datasync.accessModeLabel", mode, modes);
        let query = spec.query_template.clone();
        let query =
            query.unwrap_or_else(|| "SELECT * FROM records WHERE department = :dept".into());
        let methods = ["GET", "POST", "PUT", "PATCH", "DELETE"];
        let methods = methods.map(|method| Choice::from((method, method)));
        let method = spec.method.clone().unwrap_or_else(|| "GET".into());
        form.lines("query", "admin.flows.datasync.queryTemplate", &query)
            .needed()
            .when("kind", QUERY)
            .pick(
                "method",
                "admin.flows.datasync.httpMethod",
                &method,
                methods.into(),
            )
            .when("kind", HTTP)
            .line("path", "admin.flows.datasync.httpPath", &text(&spec.path))
            .needed()
            .hint("/")
            .when("kind", HTTP);
        let rows = hint(form, "rowsPath");
        form.line(
            "rows-at",
            "admin.flows.datasync.rowsPath",
            &text(&spec.rows_path),
        )
        .hint(rows)
        .when("kind", HTTP);
        let written = write_parameters(&node.parameter_schema);
        let example = hint(form, "parameterSchema");
        form.lines("fields", "admin.flows.datasync.parameterSchema", &written)
            .hint(example);
        let bound = write_bindings(&node.caller_bindings);
        let example = hint(form, "callerBindings");
        form.lines("bound", "admin.flows.datasync.callerBindings", &bound)
            .hint(example);
        let limit = if node.row_limit > 0 {
            node.row_limit
        } else {
            1000
        };
        form.heading("admin.flows.datasync.protections").number(
            "limit",
            "admin.flows.datasync.rowLimit",
            Some(limit),
        );
        let example = hint(form, "allowedTables");
        form.line(
            "tables",
            "admin.flows.datasync.allowedTables",
            &node.allowed_tables.join(", "),
        )
        .hint(example)
        .when("kind", QUERY);
        let example = hint(form, "allowedColumns");
        form.line(
            "columns",
            "admin.flows.datasync.allowedColumns",
            &node.allowed_columns.join(", "),
        )
        .hint(example)
        .when("kind", QUERY)
        .pick(
            "label",
            "admin.flows.datasync.sensitivityLabel",
            node.sensitivity_label_id.as_deref().unwrap_or_default(),
            labels,
        )
        .line(
            "contact",
            "admin.flows.datasync.adminContact",
            &text(&node.admin_contact),
        );
    });
    let ask = match &now {
        Some(node) => {
            let version = (node.current_version + 1).to_string();
            Ask::new(
                with("admin.flows.datasync.editNodeTitle", "version", version, cx),
                cx.text("admin.flows.datasync.publishNewVersion"),
            )
        }
        None => asking(
            "admin.flows.datasync.publishNode",
            "admin.flows.datasync.publishNode",
            cx,
        ),
    };
    let id = now.map(|node| node.id);
    let ask = ask.width(620.);
    board.ask(
        ask,
        form,
        "admin.data.published",
        window,
        cx,
        move |api, given| {
            let source = given.text("source");
            // A connection to a service is only called, whatever was chosen for the kind.
            let service = services.contains(&source);
            let http = if id.is_some() { is_http } else { service };
            let spec = if http {
                NewSpec {
                    method: given.some("method").or_else(|| Some("GET".into())),
                    path: given.some("path"),
                    rows_path: given.some("rows-at"),
                    ..Default::default()
                }
            } else {
                NewSpec {
                    query_template: given.some("query"),
                    ..Default::default()
                }
            };
            let fields = read_parameters(&given.text("fields"));
            let bound = read_bindings(&given.text("bound"));
            let limit = given.whole("limit").map(|limit| limit.clamp(1, 10_000));
            if let Some(id) = id.clone() {
                api.call::<DatanodeUpdate>(&DatanodeUpdateInput {
                    id,
                    name: given.some("name"),
                    description: given.some("about"),
                    spec: Some(spec),
                    parameter_schema: Some(fields),
                    caller_bindings: Some(bound),
                    allowed_tables: Some(given.apart("tables")),
                    allowed_columns: Some(given.apart("columns")),
                    row_limit: limit,
                    sensitivity_label_id: Some(given.some("label")),
                    admin_contact: Some(given.some("contact")),
                    ..Default::default()
                })?;
                return Ok(());
            }
            api.call::<DatanodeCreate>(&DatanodeCreateInput {
                connection_id: source,
                name: given.text("name"),
                description: given.text("about"),
                kind: if http {
                    "http_operation"
                } else {
                    "database_query"
                }
                .into(),
                access_mode: given.some("mode"),
                spec,
                parameter_schema: Some(fields),
                caller_bindings: Some(bound),
                allowed_tables: Some(given.apart("tables")),
                allowed_columns: Some(given.apart("columns")),
                row_limit: limit,
                sensitivity_label_id: given.some("label"),
                admin_contact: given.some("contact"),
                ..Default::default()
            })?;
            Ok(())
        },
    );
}

fn show_grants(board: &mut Page, node: Node, window: &mut Window, cx: &mut Context<Page>) {
    board.beside::<Grants>(node.id.clone(), window, cx, |_, _| Grants { node });
}
/// Who may use a node.
struct Grants {
    node: Node,
}
impl Sheet for Grants {
    type Read = Vec<Grant>;
    const FOLLOWS: &'static [&'static str] = &["automation."];

    fn read(&self, _: &Route, _: &App) -> Reading<Vec<Grant>> {
        let input = DatanodeGrantListInput {
            node_id: self.node.id.clone(),
        };
        reading(move |api| Ok(api.call::<DatanodeGrantList>(&input)?.grants))
    }
    fn title(&self, _: Option<&Vec<Grant>>, cx: &App) -> SharedString {
        with(
            "admin.flows.datasync.grantsTitle",
            "name",
            self.node.name.clone(),
            cx,
        )
    }
    fn actions(_: &Board<Self>, _: &Vec<Grant>, cx: &mut Context<Board<Self>>) -> Parts {
        vec![first(
            "grant",
            "admin.flows.datasync.grantAccess",
            cx,
            grant,
        )]
    }
    fn draw(
        board: &Board<Self>,
        grants: &Vec<Grant>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        if grants.is_empty() {
            let none = quiet(cx.text("admin.data.noGrants"), cx);
            return Body::Parts(vec![none.into_any_element()]);
        }
        let rows = grants.iter().map(|grant| {
            let kind = &grant.subject_kind;
            let name = grant.subject_name.clone().map(SharedString::from);
            let name = name.unwrap_or_else(|| match kind.as_str() {
                "department" => Known::department(&grant.subject_id, cx),
                "group" => Known::group(&grant.subject_id, cx),
                _ => Known::person(&grant.subject_id, cx),
            });
            let mut under = vec![cx.text(&format!("admin.flows.datasync.principal.{kind}"))];
            for (yes, words) in [
                (grant.include_descendants, "admin.flows.datasync.andBelow"),
                (grant.can_regrant, "admin.flows.datasync.regrantBadge"),
                (
                    grant.parent_grant_id.is_some(),
                    "admin.flows.datasync.delegatedGrant",
                ),
                (grant.allow_adhoc_sql, "admin.flows.datasync.adhocEnabled"),
            ] {
                if yes {
                    under.push(cx.text(words));
                }
            }
            let (id, whom) = (grant.id.clone(), name.clone());
            let label = "admin.flows.datasync.revoke";
            let revoke = tool(
                format!("revoke {id}"),
                "close",
                label,
                board,
                cx,
                move |board, window, cx| {
                    let words = (
                        with("admin.data.revokeTitle", "name", whom.to_string(), cx),
                        cx.text("admin.data.revokeLead"),
                        cx.text("admin.flows.datasync.revoke"),
                    );
                    let input = DatanodeGrantRevokeInput {
                        grant_id: id.clone(),
                    };
                    board.sure(words, true, "admin.data.revoked", window, cx, move |api| {
                        api.call::<DatanodeGrantRevoke>(&input)
                    });
                },
            );
            let under = [SharedString::from(under.join(" \u{b7} "))];
            line(None, name, under, vec![revoke], cx).into_any_element()
        });
        let rows = rows.collect();
        Body::Parts(vec![lines(rows, cx).into_any_element()])
    }
}
fn grant(board: &mut Board<Grants>, window: &mut Window, cx: &mut Context<Board<Grants>>) {
    // Groups and roles reach over the whole organization, which who holds only a department may not.
    if !Known::may("automation.connections.manage", cx) {
        return ask_grant(board, vec![], false, window, cx);
    }
    let work = |api: &Api| {
        let roles = api.call::<RoleList>(&RoleListInput::default());
        Ok(super::services::or_none(roles)?.roles)
    };
    board.act_then(window, cx, work, |board, roles, window, cx| {
        let roles = roles
            .into_iter()
            .map(|role| Choice::from((role.id, role.name)));
        ask_grant(board, roles.collect(), true, window, cx);
    });
}
fn ask_grant(
    board: &mut Board<Grants>,
    roles: Vec<Choice>,
    whole: bool,
    window: &mut Window,
    cx: &mut Context<Board<Grants>>,
) {
    let kinds = ["department", "user", "group", "organization.role"];
    let mut kinds = choices("admin.flows.datasync.principal.", kinds, cx);
    kinds.retain(|kind| whole || matches!(kind.value.as_str(), "department" | "user"));
    let departments = Known::of(cx).departments.clone();
    let database = board.sheet.node.kind == "database_query";
    let form = Form::new(window, cx, |form| {
        const DEPARTMENT: &[&str] = &["department"];
        form.one(
            "kind",
            "admin.flows.datasync.principalType",
            "department",
            kinds,
        )
        .pick(
            "department",
            "admin.flows.datasync.principalTarget",
            "",
            departments,
        )
        .needed()
        .when("kind", DEPARTMENT)
        .people("who", "admin.flows.datasync.principalTarget", |people| {
            people
        })
        .needed()
        .when("kind", &["user"])
        .people("group", "admin.flows.datasync.principalTarget", |people| {
            people.finds(&["group"], &["group"]).one()
        })
        .needed()
        .when("kind", &["group"])
        .pick("role", "admin.flows.datasync.principalTarget", "", roles)
        .needed()
        .when("kind", &["organization.role"])
        .yes("below", "admin.flows.datasync.includeDescendants", true)
        .when("kind", DEPARTMENT)
        .yes("onward", "admin.flows.datasync.canRegrant", false)
        .when("kind", DEPARTMENT);
        if database {
            form.yes("adhoc", "admin.flows.datasync.grantAdhocSql", false);
        }
    });
    let label = "admin.flows.datasync.grantAccess";
    let node = board.sheet.node.id.clone();
    board.ask(
        asking(label, label, cx),
        form,
        "admin.data.granted",
        window,
        cx,
        move |api, given| {
            let kind = given.text("kind");
            let subjects = match kind.as_str() {
                "department" => given.some("department").into_iter().collect(),
                "organization.role" => given.some("role").into_iter().collect(),
                "group" => given.many("group"),
                _ => given.many("who"),
            };
            let department = kind == "department";
            for subject in subjects {
                api.call::<DatanodeGrantCreate>(&DatanodeGrantCreateInput {
                    node_id: node.clone(),
                    subject_kind: kind.clone(),
                    subject_id: subject,
                    include_descendants: Some(department && given.yes("below")),
                    can_regrant: Some(department && given.yes("onward")),
                    allow_adhoc_sql: Some(database && given.yes("adhoc")),
                    parent_grant_id: None,
                })?;
            }
            Ok(())
        },
    );
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fields_of_a_node_are_read_as_they_are_written() {
        let read = read_parameters("status:string:Order status\ncount:integer\n\nodd:thing:Odd");
        let read: Vec<_> = read
            .iter()
            .map(|one| (one.name.as_str(), one.r#type.as_str()))
            .collect();
        assert_eq!(
            read,
            [
                ("status", "string"),
                ("count", "integer"),
                ("odd", "string")
            ]
        );
    }
    #[test]
    fn only_what_is_known_of_the_caller_is_bound() {
        let read = read_bindings("dept = caller.department\nsecret=caller.password\nbroken");
        let read: Vec<_> = read.into_iter().collect();
        assert_eq!(read, [("dept".to_owned(), "caller.department".to_owned())]);
    }
}

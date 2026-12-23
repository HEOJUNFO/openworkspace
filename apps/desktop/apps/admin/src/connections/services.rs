//! Connections, Connections for flows: the outside services the flows may call, the flows that wait for an
//! administrator, how the services answer, and what outside agents did.

use super::health;
use crate::common::*;
use ows_api::automation::{
    AdminApprovalDecide, AdminApprovalDecideInput, AdminApprovalList, AdminApprovalListInput,
    AdminConnectionCreate, AdminConnectionCreateInput, AdminConnectionList,
    AdminConnectionListInput, AdminConnectionRemove, AdminConnectionRemoveInput,
    AdminConnectionRotate, AdminConnectionRotateInput, AdminConnectionTest,
    AdminConnectionTestInput, AdminConnectionUpdate, AdminConnectionUpdateInput, HealthList,
    HealthListInput, OutsideAgentsTelemetrySummary, OutsideAgentsTelemetrySummaryInput,
    admin_approval_list::Approval as Waiting,
    admin_connection_create::{
        Approval as NewApproval, Operation as NewOperation, Proof as NewProof, Users as NewUsers,
    },
    admin_connection_list::Connection as Service,
    admin_connector_create::Data as NewData,
    connection_list::Operation,
    health_list::Connection as Health,
    outside_agents_telemetry_summary::Agent,
};
use ows_client::CallError;

type Page = Board<ServicesForFlows>;

pub struct ServicesForFlows {
    list: Entity<Records<Service>>,
}
pub struct Read {
    waiting: Vec<Waiting>,
    pub(super) health: Vec<Health>,
    pub(super) agents: Vec<Agent>,
}

fn proof(service: &Service, cx: &App) -> SharedString {
    let kind = format!("admin.flows.connections.proofKind.{}", service.proof.kind);
    let kind = cx.text(&kind);
    if service.proof.kind == "signed" {
        return kind;
    }
    let secret = cx.text(if service.secret_set {
        "admin.flows.connections.secretSet"
    } else {
        "admin.flows.connections.secretNotSet"
    });
    format!("{kind} \u{b7} {secret}").into()
}
fn users(service: &Service, cx: &App) -> SharedString {
    let users = &service.users;
    let count = |all: &Option<Vec<String>>| all.as_ref().map_or(0, Vec::len);
    let everyone = users.everyone.unwrap_or_default();
    whom_in_short(everyone, count(&users.people), count(&users.groups), cx)
}
fn data(service: &Service, cx: &App) -> SharedString {
    let kinds = service.data.kinds.as_deref().unwrap_or_default();
    let kinds = if kinds.iter().any(|kind| kind == "*") {
        cx.text("admin.flows.connections.anyData")
    } else if kinds.is_empty() {
        cx.text("admin.flows.connections.noData")
    } else {
        kinds.join(", ").into()
    };
    let place = cx.text(if service.data.private == Some(true) {
        "admin.flows.connections.stays"
    } else {
        "admin.flows.connections.leaves"
    });
    format!("{kinds} \u{b7} {place}").into()
}
fn works(service: &Service, cx: &App) -> (SharedString, Tone) {
    let (words, tone) = match &service.health {
        _ if !service.enabled => ("admin.flows.editor.off", Tone::Plain),
        None => ("admin.flows.connections.untested", Tone::Look),
        Some(health) if health.ok => ("admin.flows.connections.working", Tone::Good),
        Some(_) => ("admin.flows.connections.failing", Tone::Bad),
    };
    (cx.text(words), tone)
}
/// The operations as the form takes them, one in a line: a name, a method and a path.
fn written(operations: &[Operation]) -> String {
    let operations = operations.iter();
    let operations = operations.map(|one| format!("{} {} {}", one.name, one.method, one.path));
    operations.collect::<Vec<_>>().join("\n")
}
fn read_operations(written: &str, before: &[Operation]) -> Vec<NewOperation> {
    let lines = written.lines().filter(|line| !line.trim().is_empty());
    let read = |line: &str| {
        let mut words = line.split_whitespace();
        let mut next = || words.next().unwrap_or_default().to_owned();
        let (name, method, path) = (next(), next().to_uppercase(), next());
        // What the form does not ask for stays as it is, as long as the operation is the same.
        let mut same = before.iter();
        let same = same.find(|one| one.name == name && one.method == method && one.path == path);
        NewOperation {
            description: same.and_then(|one| one.description.clone()),
            writes: same.and_then(|one| one.writes),
            confirmation_method: same.and_then(|one| one.confirmation_method.clone()),
            query_parameters: same.and_then(|one| one.query_parameters.clone()),
            secretary_read: same.and_then(|one| one.secretary_read),
            name,
            method,
            path,
        }
    };
    lines.map(read).collect()
}

fn edit(now: Option<Service>, board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let is_new = now.is_none();
    let it = now.unwrap_or_else(|| Service {
        enabled: true,
        signed_callbacks: true,
        proof: ows_api::automation::admin_connection_list::Proof {
            kind: "key".into(),
            ..Default::default()
        },
        approval: ows_api::automation::admin_connection_list::Approval {
            first_use: Some(true),
            kinds: None,
        },
        ..Default::default()
    });
    let given_to = it.users.everyone.unwrap_or_default();
    let people = it.users.people.clone().unwrap_or_default();
    let groups = it.users.groups.clone().unwrap_or_default();
    let chosen = whom(&people, &groups, cx);
    let proofs = choices(
        "admin.flows.connections.proofKind.",
        ["key", "signed", "oauth"],
        cx,
    );
    let reads: Vec<_> = it
        .operations
        .iter()
        .filter(|one| one.method == "GET")
        .cloned()
        .collect();
    let fields = |one: &Operation| one.query_parameters.clone().unwrap_or_default().join(", ");
    let asked = reads.iter().filter(|one| one.secretary_read == Some(true));
    let asked = asked.map(|one| format!("{}: {}", one.name, fields(one)));
    let asked = asked.collect::<Vec<_>>().join("\n");
    let secret_help = if is_new {
        "admin.flows.connections.secretHint"
    } else if it.secret_set {
        "admin.flows.connections.secretKept"
    } else {
        "admin.flows.connections.secretNotSet"
    };
    let form = Form::new(window, cx, |form| {
        const KEY: &[&str] = &["key"];
        const OAUTH: &[&str] = &["oauth"];
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let example = form.app().text("admin.flows.connections.operationsExample");
        let header = form.app().text("admin.flows.connections.headerDefault");
        if is_new {
            form.note("admin.flows.connections.addLead");
        }
        form.line("name", "admin.flows.mine.name", &it.name)
            .needed()
            .line("address", "admin.flows.connections.address", &it.address)
            .needed()
            .hint("https://")
            .line(
                "about",
                "admin.flows.connections.description",
                &text(&it.description),
            )
            .one(
                "proof",
                "admin.flows.connections.proof",
                &it.proof.kind,
                proofs,
            )
            .line(
                "header",
                "admin.flows.connections.header",
                &text(&it.proof.header),
            )
            .hint(header)
            .when("proof", KEY)
            .line(
                "token",
                "admin.flows.connections.tokenUrl",
                &text(&it.proof.token_url),
            )
            .needed()
            .when("proof", OAUTH)
            .line(
                "client",
                "admin.flows.connections.clientId",
                &text(&it.proof.client_id),
            )
            .needed()
            .when("proof", OAUTH)
            .line(
                "scope",
                "admin.flows.connections.scope",
                &text(&it.proof.scope),
            )
            .when("proof", OAUTH)
            .secret("secret", "admin.services.secret")
            .help(secret_help)
            .when("proof", &["key", "oauth"])
            .lines(
                "operations",
                "admin.flows.connections.operations",
                &written(&it.operations),
            )
            .hint(example)
            .help("admin.flows.connections.operationsHint")
            .lines("questions", "admin.flows.connections.questionReads", &asked)
            .help("admin.services.questionReadsHelp")
            .heading("admin.flows.connections.who")
            .yes(
                "everyone",
                "admin.flows.connections.everyoneChoice",
                given_to,
            )
            .people("who", "admin.services.some", |people| {
                people
                    .finds(&["person", "group"], &["directory", "group"])
                    .having(chosen)
            })
            .heading("admin.flows.connections.data");
        let kinds = it.data.kinds.clone().unwrap_or_default().join(", ");
        form.line("kinds", "admin.flows.connections.kinds", &kinds)
            .help("admin.flows.connections.kindsHint")
            .yes(
                "private",
                "admin.flows.connections.private",
                it.data.private == Some(true),
            )
            .line(
                "region",
                "admin.flows.connections.region",
                &text(&it.data.region),
            )
            .heading("admin.flows.connections.approval")
            .yes(
                "first",
                "admin.flows.connections.firstUseChoice",
                it.approval.first_use == Some(true),
            );
        let kinds = it.approval.kinds.clone().unwrap_or_default().join(", ");
        form.line("approved", "admin.flows.connections.approvalKinds", &kinds)
            .yes(
                "signed",
                "admin.flows.connections.signedCallbacks",
                it.signed_callbacks,
            )
            .yes("enabled", "admin.flows.connections.enabled", it.enabled);
    });
    let ask = if is_new {
        asking(
            "admin.flows.connections.add",
            "admin.flows.connectors.add",
            cx,
        )
    } else {
        let title = with(
            "admin.flows.connections.editTitle",
            "name",
            it.name.clone(),
            cx,
        );
        Ask::new(title, cx.text("ui.save"))
    };
    let before = it;
    let work = move |api: &Api, given: &Given| {
        let kind = given.text("proof");
        let only = |of: &str, name: &str| given.some(name).filter(|_| kind == of);
        let proof = NewProof {
            header: only("key", "header"),
            token_url: only("oauth", "token"),
            client_id: only("oauth", "client"),
            scope: only("oauth", "scope"),
            kind: kind.clone(),
        };
        let secret = given.some("secret").filter(|_| kind != "signed");
        let mut operations = read_operations(&given.text("operations"), &before.operations);
        // Reads for questions: `name: the fields a question has to fill`.
        let asked = given.text("questions");
        let asked: Vec<_> = asked
            .lines()
            .map(|line| line.split_once(':').unwrap_or((line, "")))
            .collect();
        for one in operations.iter_mut().filter(|one| one.method == "GET") {
            let found = asked.iter().find(|(name, _)| name.trim() == one.name);
            one.secretary_read = found.map(|_| true);
            one.query_parameters = found.map(|(_, fields)| {
                let fields = fields.split([',', ' ']).filter(|field| !field.is_empty());
                fields.map(str::to_owned).collect()
            });
        }
        let everyone = given.yes("everyone");
        let (people, groups) = people_and_groups(given.people("who"));
        let users = NewUsers {
            everyone: Some(everyone),
            people: Some(people),
            groups: Some(groups),
        };
        let data = NewData {
            kinds: Some(given.apart("kinds")),
            private: Some(given.yes("private")),
            region: Some(given.text("region")),
        };
        let approval = NewApproval {
            first_use: Some(given.yes("first")),
            kinds: Some(given.apart("approved")),
        };
        if is_new {
            let made = api.call::<AdminConnectionCreate>(&AdminConnectionCreateInput {
                name: given.text("name"),
                description: given.some("about"),
                address: given.text("address"),
                proof,
                secret,
                operations: Some(operations),
                users: Some(users),
                data: Some(data),
                approval: Some(approval),
                signed_callbacks: Some(given.yes("signed")),
                enabled: Some(given.yes("enabled")),
                ..Default::default()
            })?;
            return Ok(Some((made.name, made.signing_secret)));
        }
        api.call::<AdminConnectionUpdate>(&AdminConnectionUpdateInput {
            id: before.id.clone(),
            expected_version: before.version,
            name: given.some("name"),
            description: Some(given.some("about")),
            address: given.some("address"),
            proof: Some(proof),
            secret: secret.map(Some),
            operations: Some(operations),
            users: Some(users),
            data: Some(data),
            approval: Some(approval),
            signed_callbacks: Some(given.yes("signed")),
            enabled: Some(given.yes("enabled")),
            ..Default::default()
        })?;
        Ok(None)
    };
    board.ask_then(
        ask.width(600.),
        form,
        window,
        cx,
        work,
        |board, made, window, cx| {
            board.touched(cx);
            match made {
                Some((name, secret)) if !secret.is_empty() => {
                    show_secret(&name, secret, window, cx)
                }
                _ => toast(cx.text("ui.saved"), window, cx),
            }
        },
    );
}
fn show_secret(name: &str, signing: String, window: &mut Window, cx: &mut App) {
    let title = with("admin.flows.connections.secretTitle", "name", name, cx);
    secret(
        title,
        cx.text("admin.flows.connections.secretLead"),
        signing,
        window,
        cx,
    );
}
/// Asks a service whether it answers, and says what it said.
fn test(board: &mut Page, id: String, window: &mut Window, cx: &mut Context<Page>) {
    let work = move |api: &Api| {
        let input = AdminConnectionTestInput {
            id,
            operation: None,
        };
        api.call::<AdminConnectionTest>(&input)
    };
    board.act_then(window, cx, work, |board, answer, window, cx| {
        let said = if answer.ok {
            cx.text("admin.flows.connections.working")
        } else {
            let why = answer.message.unwrap_or_default();
            format!("{} {why}", cx.text("admin.flows.connections.failing")).into()
        };
        toast(said, window, cx);
        board.touched(cx);
    });
}

fn edit_one(board: &mut Page, service: Service, window: &mut Window, cx: &mut Context<Page>) {
    edit(Some(service), board, window, cx);
}
impl Made for ServicesForFlows {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let (change, opened) = (on_one(cx, edit_one), on(cx, edit_one));
        let try_it = on_one(cx, |board: &mut Page, service: Service, window, cx| {
            test(board, service.id, window, cx);
        });
        let rotate = on_one(cx, |board: &mut Page, service: Service, window, cx| {
            let title = "admin.flows.connections.rotateTitle";
            let ask = Ask::new(
                with(title, "name", service.name, cx),
                cx.text("admin.flows.connections.rotate"),
            );
            let form = Form::new(window, cx, |form| {
                form.note("admin.flows.connections.rotateLead");
            });
            let input = AdminConnectionRotateInput { id: service.id };
            let work = move |api: &Api, _: &Given| api.call::<AdminConnectionRotate>(&input);
            board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
                board.touched(cx);
                show_secret(&made.name, made.signing_secret, window, cx);
            });
        });
        let remove = on_one(cx, |board: &mut Page, service: Service, window, cx| {
            let words = (
                with(
                    "admin.flows.connections.removeTitle",
                    "name",
                    service.name,
                    cx,
                ),
                cx.text("admin.flows.connections.removeLead"),
                cx.text("admin.flows.connections.remove"),
            );
            let input = AdminConnectionRemoveInput { id: service.id };
            let said = "admin.services.removed";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<AdminConnectionRemove>(&input)
            });
        });
        let list = cx.new(|cx| {
            Records::<Service>::new(
                |service| service.id.clone(),
                |api, _| {
                    let all = api.call::<AdminConnectionList>(&AdminConnectionListInput {})?;
                    Ok(all.into())
                },
                window,
                cx,
            )
            .column("admin.flows.mine.name", |service, _| {
                service.name.clone().into()
            })
            .drawn(|service, cx| two(service.name.clone(), service.address.clone(), cx))
            .column("admin.flows.connections.proof", proof)
            .wide(200.)
            .column("admin.flows.connections.who", users)
            .wide(150.)
            .column("admin.flows.connections.data", data)
            .column("admin.flows.admin.status", |service, cx| {
                works(service, cx).0
            })
            .drawn(|service, cx| {
                let (words, tone) = works(service, cx);
                chip_in(words, tone, cx)
            })
            .wide(120.)
            .searched("ui.search", window, cx)
            .opens(move |service, window, cx| opened(service.clone(), window, cx))
            .act("test", "sync", "admin.flows.connections.test", try_it)
            .act("edit", "edit", "admin.flows.connections.edit", change)
            .act("rotate", "key", "admin.flows.connections.rotate", rotate)
            .act("remove", "delete", "admin.flows.connections.remove", remove)
            .says("link", "admin.flows.connections.none", None)
        });
        Self { list }
    }
}
/// What only an administrator of the whole organization may read is left out for the others.
pub(super) fn or_none<T: Default>(answer: Answer<T>) -> Answer<T> {
    match answer {
        Err(CallError::Refused(refused)) if refused.code == "forbidden" => Ok(T::default()),
        answer => answer,
    }
}

impl Sheet for ServicesForFlows {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["automation."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            let waiting = AdminApprovalListInput {
                state: Some("pending".into()),
                ..Default::default()
            };
            let agents = OutsideAgentsTelemetrySummaryInput::default();
            let agents = api.call::<OutsideAgentsTelemetrySummary>(&agents);
            Ok(Read {
                waiting: api.call::<AdminApprovalList>(&waiting)?,
                health: or_none(api.call::<HealthList>(&HealthListInput::default()))?.connections,
                agents: or_none(agents)?.agents,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.automation.connections")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("services", "admin.flows.connections.services"),
            ("waiting", "admin.flows.connections.approvals"),
            ("health", "admin.services.health"),
            ("agents", "admin.services.agents"),
        ]
    }
    fn actions(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
        if board.tab() != "services" {
            return vec![];
        }
        let add = |board: &mut Page, window: &mut Window, cx: &mut Context<Page>| {
            edit(None, board, window, cx);
        };
        vec![first("add", "admin.flows.connections.add", cx, add)]
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        match board.tab() {
            "waiting" => Body::Parts(vec![draw_waiting(board, &read.waiting, cx)]),
            "health" => Body::Parts(health::draw(board, &read.health, cx)),
            "agents" => Body::Parts(health::draw_agents(&read.agents, cx)),
            _ => filling(
                vec![lead("admin.flows.connections.lead", cx)],
                board.sheet.list.clone(),
            ),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_waiting(board: &Page, waiting: &[Waiting], cx: &mut Context<Page>) -> AnyElement {
    if waiting.is_empty() {
        return quiet(cx.text("admin.flows.connections.noApprovals"), cx).into_any_element();
    }
    let rows = waiting.iter().map(|one| {
        let asks = if one.scope == "flow" {
            cx.text("admin.flows.connections.forFlow")
        } else {
            let kinds = one.kinds.clone().unwrap_or_default().join(", ");
            with("admin.flows.connections.forRun", "kinds", kinds, cx)
        };
        let under = [
            SharedString::from(format!("{} \u{b7} {}", one.connection.name, one.owner.name)),
            asks,
            cx.long(one.requested_at as i64),
        ];
        let id = one.id.clone();
        let label = "admin.flows.connections.approve";
        let approve = tool(format!("approve {id}"), "check", label, board, cx, {
            let id = id.clone();
            move |board, window, cx| {
                let input = AdminApprovalDecideInput {
                    id: id.clone(),
                    decision: "approve".into(),
                    note: None,
                };
                board.act("admin.services.approved", window, cx, move |api| {
                    api.call::<AdminApprovalDecide>(&input)
                });
            }
        });
        let one = one.clone();
        let label = "admin.flows.connections.decline";
        let decline = tool(
            format!("decline {id}"),
            "close",
            label,
            board,
            cx,
            move |board, window, cx| {
                decline(board, &one, window, cx);
            },
        );
        let name = waiting.iter().find(|waiting| waiting.id == id);
        let name = name
            .map(|waiting| waiting.flow.name.clone())
            .unwrap_or_default();
        line(None, name, under, vec![approve, decline], cx).into_any_element()
    });
    let rows = rows.collect();
    lines(rows, cx).into_any_element()
}
fn decline(board: &mut Page, waiting: &Waiting, window: &mut Window, cx: &mut Context<Page>) {
    let given = [
        ("flow", waiting.flow.name.clone().into()),
        ("connection", waiting.connection.name.clone().into()),
    ];
    let title = cx.text_with("admin.flows.connections.declineTitle", &given);
    let owner = waiting.owner.name.clone();
    let lead = with("admin.flows.connections.declineLead", "owner", owner, cx);
    let form = Form::new(window, cx, |form| {
        form.note_of(lead)
            .line("note", "admin.flows.admin.reason", "");
    });
    let ask = Ask {
        danger: true,
        ..Ask::new(title, cx.text("admin.flows.connections.decline"))
    };
    let id = waiting.id.clone();
    let said = "admin.services.declined";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<AdminApprovalDecide>(&AdminApprovalDecideInput {
            id: id.clone(),
            decision: "decline".into(),
            note: given.some("note"),
        })
    });
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations_are_read_as_they_are_written() {
        let before = vec![Operation {
            name: "orders.create".into(),
            method: "POST".into(),
            path: "/orders".into(),
            description: Some("Makes an order".into()),
            writes: Some(true),
            ..Default::default()
        }];
        let read = read_operations(
            "orders.create post /orders\n\norders.list GET /orders",
            &before,
        );
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].method, "POST");
        assert_eq!(read[0].description.as_deref(), Some("Makes an order"));
        assert_eq!(
            (read[1].name.as_str(), read[1].writes),
            ("orders.list", None)
        );
    }
}

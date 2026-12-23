//! One connector: what it says of itself, whom it is offered to, its tools and what changed in them, and the accounts
//! it is used with.

use super::connectors::{Connectors, audience, kind, state_of, waits};
use crate::common::*;
use ows_api::automation::{
    AdminConnectorConnectionCreate, AdminConnectorConnectionCreateInput,
    AdminConnectorConnectionRemove, AdminConnectorConnectionRemoveInput,
    AdminConnectorConnectionUpdate, AdminConnectorConnectionUpdateInput, AdminConnectorConnections,
    AdminConnectorConnectionsInput, AdminConnectorCreate, AdminConnectorCreateInput,
    AdminConnectorGet, AdminConnectorGetInput, AdminConnectorRefresh, AdminConnectorRefreshInput,
    AdminConnectorUpdate, AdminConnectorUpdateInput, AdminFlowList, AdminFlowListInput,
    ConnectorConnect, ConnectorConnectInput,
    admin_connector_connection_create::Users as NewUsers,
    admin_connector_create::{Audience as NewAudience, Data as NewData},
    admin_connector_get::{Connector, Operation},
    admin_connector_presets::Connector as Preset,
    connector_add::SignIn,
    connector_finish::Connection as Account,
};

/// Where the browser goes back to when a person signed in to a service for the organization.
const BACK: &str = "/#/admin/p/automation.connectors";
const CONTENT: [&str; 3] = ["none", "titles", "excerpts"];

pub fn is_flagged(operation: &Operation) -> bool {
    operation
        .injection_scan
        .as_ref()
        .is_some_and(|scan| scan.flagged)
}
pub fn reads_or_writes(operation: &Operation, cx: &App) -> SharedString {
    cx.text(if operation.reads {
        "admin.flows.connectors.reads"
    } else {
        "admin.flows.connectors.writes"
    })
}
/// What a person has to see before they allow a tool: what its description says now and said before, what else changed,
/// and whether it tries to steer a model.
pub fn draw_review(operation: &Operation, cx: &App) -> Parts {
    let mut parts: Parts = Vec::new();
    let changes = operation.description_diff.as_deref().unwrap_or_default();
    if changes.iter().any(|line| line.kind != "same") {
        let paint = cx.paint();
        parts.extend(changes.iter().map(|line| {
            let (sign, ink) = match line.kind.as_str() {
                "added" => ("+", paint.success),
                "removed" => ("\u{2212}", paint.error),
                _ => (" ", paint.on_surface_variant),
            };
            let said = format!("{sign} {}", line.text);
            div().text_color(ink).child(said).into_any_element()
        }));
    } else {
        parts.extend(operation.description.clone().map(words));
    }
    if let Some(changed) = &operation.read_only_changed {
        let (words, tone) = if changed.before && !changed.after {
            ("admin.flows.connectors.readOnlyDowngrade", Tone::Bad)
        } else {
            ("admin.flows.connectors.readOnlyUpgrade", Tone::Plain)
        };
        parts.push(note("warning", cx.text(words), tone, cx).into_any_element());
    }
    let changes = operation.schema_changes.as_deref().unwrap_or_default();
    if !changes.is_empty() {
        parts.push(words(cx.text("admin.flows.connectors.schemaChangesTitle")));
        parts.extend(changes.iter().map(|one| {
            let change = cx.text(&format!(
                "admin.flows.connectors.schemaChange.{}",
                one.change
            ));
            let values = [&one.before, &one.after];
            let values = values.into_iter().flatten().cloned().collect::<Vec<_>>();
            let said = format!("{change}: {} {}", one.field, values.join(" \u{2192} "));
            quiet(said, cx).into_any_element()
        }));
    }
    if let Some(scan) = operation
        .injection_scan
        .as_ref()
        .filter(|scan| scan.flagged)
    {
        let severity = format!("admin.flows.connectors.injectionSeverity.{}", scan.severity);
        let said = format!(
            "{} ({}). {}",
            cx.text("admin.flows.connectors.injectionAlertTitle"),
            cx.text(&severity),
            cx.text("admin.flows.connectors.injectionAlertBody")
        );
        parts.push(note("warning", said, Tone::Bad, cx).into_any_element());
        parts.extend(scan.findings.iter().map(|one| {
            let said = format!("{} \u{b7} {}: {}", one.field, one.rule, one.excerpt);
            quiet(said, cx).into_any_element()
        }));
    }
    parts
}
/// Allows a tool. One whose words may steer a model is allowed only after the person says they read them.
pub fn allow<S: Sheet>(
    board: &mut Board<S>,
    connector: &Connector,
    name: &str,
    flagged: bool,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let input = AdminConnectorUpdateInput {
        id: connector.id.clone(),
        expected_version: connector.version,
        allow: Some(vec![name.to_owned()]),
        acknowledge_injection_risk: flagged.then_some(true),
        ..Default::default()
    };
    let work = move |api: &Api| api.call::<AdminConnectorUpdate>(&input);
    if !flagged {
        return board.act("admin.connectors.allowed", window, cx, work);
    }
    let words = (
        with("admin.connectors.allowTitle", "name", name, cx),
        cx.text("admin.flows.connectors.injectionAckLabel"),
        cx.text("admin.flows.connectors.allow"),
    );
    board.sure(words, true, "admin.connectors.allowed", window, cx, work);
}

/// The fields for whom something is offered to, which more than one form asks for.
fn offered(form: &mut Making, everyone: bool, chosen: Vec<ows_ui::pick::Someone>) {
    form.yes(
        "everyone",
        "admin.flows.connections.everyoneChoice",
        everyone,
    )
    .people("who", "admin.services.some", |people| {
        people
            .finds(&["person", "group"], &["directory", "group"])
            .having(chosen)
    });
}
fn audience_of(given: &Given, places: Option<Vec<String>>) -> NewAudience {
    let (people, groups) = people_and_groups(given.people("who"));
    NewAudience {
        everyone: Some(given.yes("everyone")),
        people: Some(people),
        groups: Some(groups),
        places,
    }
}
fn limits(form: &mut Making, now: Option<&Connector>, content: &str) {
    let data = now.map(|one| one.data.clone()).unwrap_or_default();
    let modes = CONTENT.map(|mode| {
        let id = format!("admin.flows.connectors.outboundWorkspaceContent.{mode}");
        Choice::from((mode, form.app().text(&id)))
    });
    let cap = now.and_then(|one| one.monthly_call_limit);
    let region = data.region.unwrap_or_default();
    form.heading("admin.flows.connectors.advanced")
        .yes(
            "private",
            "admin.flows.connections.private",
            data.private == Some(true),
        )
        .line("region", "admin.flows.connections.region", &region)
        .one(
            "content",
            "admin.flows.connectors.outboundWorkspaceContent",
            content,
            modes.into(),
        )
        .number("cap", "admin.flows.connectors.monthlyCallLimit", cap);
}
fn sign_in_of(given: &Given) -> SignIn {
    let kind = given.text("sign");
    let only = |of: &str, name: &str| given.some(name).filter(|_| kind == of);
    SignIn {
        client_id: only("oauth", "client"),
        scope: only("oauth", "scope"),
        header: only("key", "header"),
        kind,
    }
}
fn sign_in(form: &mut Making, now: &SignIn, is_new: bool) {
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let kinds = ["oauth", "key", "none"].map(|kind| {
        let id = format!("admin.flows.connectors.signInKind.{kind}");
        Choice::from((kind, form.app().text(&id)))
    });
    let hint = form
        .app()
        .text("admin.flows.connectors.keyHeaderPlaceholder");
    const KEY: &[&str] = &["key"];
    const OAUTH: &[&str] = &["oauth"];
    form.one(
        "sign",
        "admin.flows.connectors.signIn",
        &now.kind,
        kinds.into(),
    )
    .line(
        "header",
        "admin.flows.connectors.keyHeader",
        &text(&now.header),
    )
    .hint(hint)
    .when("sign", KEY);
    if is_new {
        form.secret("key", "admin.flows.connectors.orgApiKey")
            .when("sign", KEY);
    }
    form.line(
        "client",
        "admin.flows.connections.clientId",
        &text(&now.client_id),
    )
    .when("sign", OAUTH)
    .line("scope", "admin.flows.connections.scope", &text(&now.scope))
    .when("sign", OAUTH)
    .secret("secret", "admin.flows.connections.clientSecret")
    .when("sign", OAUTH);
}

pub fn add(
    preset: Option<Preset>,
    board: &mut Board<Connectors>,
    window: &mut Window,
    cx: &mut Context<Board<Connectors>>,
) {
    let of = preset.clone().unwrap_or_default();
    let now = if preset.is_some() {
        of.protocol.as_str()
    } else {
        "mcp"
    };
    let kinds = ["mcp", "http", "agent"].map(|one| Choice::from((one, kind(one, cx))));
    let kinds = kinds
        .into_iter()
        .filter(|one| preset.is_none() || one.value != "agent");
    let kinds = kinds.collect();
    let sign = SignIn {
        kind: if preset.is_some() { "key" } else { "oauth" }.into(),
        header: of.auth_header.clone(),
        ..Default::default()
    };
    let content = of.default_outbound_workspace_content.clone();
    let content = if content.is_empty() {
        "titles".to_owned()
    } else {
        content
    };
    let form = Form::new(window, cx, |form| {
        // An agent is known by its address alone: its card says the rest, and is read before anyone may use it.
        form.one("kind", "admin.flows.connectors.kind", now, kinds)
            .note("admin.flows.connectors.agentAddLead")
            .when("kind", &["agent"])
            .line("address", "admin.flows.connections.address", &of.address)
            .needed()
            .hint("https://")
            .line("name", "admin.flows.mine.name", &of.name)
            .help("admin.connectors.nameHelp");
        sign_in(form, &sign, true);
        form.heading("admin.flows.connectors.offeredTo");
        offered(form, false, vec![]);
        limits(form, None, &content);
        form.yes("enabled", "admin.connectors.enabled", true);
    });
    let ask = asking(
        "admin.flows.connectors.addConnector",
        "admin.flows.connectors.add",
        cx,
    );
    let work = move |api: &Api, given: &Given| {
        let kind = given.text("kind");
        let mut address = given.text("address");
        if kind == "agent" {
            return api.call::<AdminConnectorCreate>(&AdminConnectorCreateInput {
                kind: Some(kind),
                address: Some(address),
                ..Default::default()
            });
        }
        // A preset is reached at another address over HTTP than over MCP.
        let rest = preset
            .as_ref()
            .and_then(|preset| preset.rest_address.clone());
        if let Some(rest) = rest.filter(|_| kind == "http" && address == of.address) {
            address = rest;
        }
        let sign_in = sign_in_of(given);
        api.call::<AdminConnectorCreate>(&AdminConnectorCreateInput {
            preset_id: preset.as_ref().map(|preset| preset.id.clone()),
            name: given.some("name"),
            address: Some(address),
            client_secret: given.some("secret").filter(|_| sign_in.kind == "oauth"),
            api_key: given.some("key").filter(|_| sign_in.kind == "key"),
            sign_in: Some(sign_in),
            audience: Some(audience_of(given, None)),
            data: Some(NewData {
                kinds: None,
                private: Some(given.yes("private")),
                region: Some(given.text("region")),
            }),
            outbound_workspace_content: given.some("content"),
            monthly_call_limit: given.whole("cap").filter(|cap| *cap > 0),
            enabled: Some(given.yes("enabled")),
            kind: Some(kind),
            ..Default::default()
        })
    };
    board.ask_then(
        ask.width(600.),
        form,
        window,
        cx,
        work,
        |board, made, window, cx| {
            board.touched(cx);
            let id = made.id;
            board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
        },
    );
}

pub struct One {
    pub id: String,
}
pub struct Read {
    connector: Connector,
    accounts: Vec<Account>,
}
type Page = Board<One>;

impl Sheet for One {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["automation."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        let id = self.id.clone();
        reading(move |api| {
            let connector =
                api.call::<AdminConnectorGet>(&AdminConnectorGetInput { id: id.clone() })?;
            let accounts = AdminConnectorConnectionsInput {
                connector: id.clone(),
            };
            Ok(Read {
                accounts: api.call::<AdminConnectorConnections>(&accounts)?,
                connector,
            })
        })
    }
    fn title(&self, read: Option<&Read>, _: &App) -> SharedString {
        read.map(|read| read.connector.name.clone())
            .unwrap_or_default()
            .into()
    }
    fn actions(_: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
        let mut actions = vec![
            also("again", "admin.flows.connectors.readAgain", cx, read_again),
            also("edit", "admin.flows.connections.edit", cx, edit),
        ];
        let held =
            read.connector.kind == "agent" && read.connector.review.as_deref() != Some("allowed");
        if held {
            actions.push(first(
                "allow",
                "admin.flows.connectors.allow",
                cx,
                allow_agent,
            ));
        }
        actions
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let connector = &read.connector;
        let mut parts = vec![draw_about(connector, cx)];
        parts.push(draw_offered(connector, cx));
        parts.push(draw_tools(board, connector, cx));
        if connector.kind != "agent" {
            parts.push(draw_accounts(board, read, cx));
        }
        Body::Parts(parts)
    }
}
fn update(
    board: &mut Page,
    said: &'static str,
    window: &mut Window,
    cx: &mut Context<Page>,
    change: impl FnOnce(&mut AdminConnectorUpdateInput),
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let mut input = AdminConnectorUpdateInput {
        id: read.connector.id.clone(),
        expected_version: read.connector.version,
        ..Default::default()
    };
    change(&mut input);
    board.act(said, window, cx, move |api| {
        api.call::<AdminConnectorUpdate>(&input)
    });
}
fn allow_agent(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    update(
        board,
        "admin.connectors.agentAllowed",
        window,
        cx,
        |input| {
            input.review = Some("allowed".into());
        },
    );
}
fn read_again(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let input = AdminConnectorRefreshInput {
        id: board.sheet.id.clone(),
    };
    let work = move |api: &Api| api.call::<AdminConnectorRefresh>(&input);
    board.act_then(window, cx, work, |board, answer, window, cx| {
        let said = if answer.ok {
            cx.text("admin.connectors.refreshed")
        } else {
            answer.message.unwrap_or_default().into()
        };
        toast(said, window, cx);
        board.touched(cx);
    });
}
fn draw_about(connector: &Connector, cx: &App) -> AnyElement {
    let (words, tone) = state_of(connector, cx);
    let status = state(words, tone, cx).into_any_element();
    let Some(card) = &connector.card else {
        let sign = match connector.sign_in.kind.as_str() {
            "none" => cx.text("admin.flows.connectors.signInKind.none"),
            kind => cx.text(&format!("admin.flows.connections.proofKind.{kind}")),
        };
        let told = vec![
            (
                cx.text("admin.flows.connectors.kind"),
                kind(&connector.kind, cx),
            ),
            (
                cx.text("admin.flows.connectors.addressColumn"),
                connector.address.clone().into(),
            ),
            (cx.text("admin.flows.connectors.signIn"), sign),
            (
                cx.text("admin.flows.connectors.connected"),
                connector.people.to_string().into(),
            ),
        ];
        let title = cx.text("admin.flows.connectors.mcpDetails");
        let mut part = block(title, None, vec![status], cx).child(facts(told, cx));
        let said = connector.health.as_ref().filter(|health| !health.ok);
        if let Some(said) = said.and_then(|health| health.message.clone()) {
            part = part.child(note("error", said, Tone::Bad, cx));
        }
        return part.into_any_element();
    };
    let title = cx.text("admin.flows.connectors.agentDetails");
    let mut part = block(title, None, vec![status], cx);
    if connector.review.as_deref() != Some("allowed") {
        let changed = connector.review.as_deref() == Some("changed");
        let why = cx.text(if changed {
            "admin.flows.connectors.heldReason"
        } else {
            "admin.flows.connectors.unreviewed"
        });
        part = part.child(note("warning", why, Tone::Look, cx));
    }
    let or_none = |value: Option<&String>| {
        let value = value.filter(|value| !value.is_empty()).cloned();
        let none = || cx.text("admin.flows.connectors.notReported");
        value.map_or_else(none, SharedString::from)
    };
    // What a card says is the agent's own word for it, and each line says so.
    let told = [
        ("admin.flows.mine.name", or_none(Some(&card.name))),
        (
            "admin.flows.connectors.provider",
            or_none(card.provider.as_ref()),
        ),
        (
            "admin.flows.connectors.version",
            or_none(card.version.as_ref()),
        ),
        (
            "admin.flows.connectors.description",
            or_none(Some(&card.description)),
        ),
    ];
    let told = told.map(|(label, value)| {
        let field = cx.text(label).to_string();
        (
            with("admin.flows.connectors.cardField", "field", field, cx),
            value,
        )
    });
    part = part.child(facts(told.into(), cx));
    let skills = card.skills.iter().map(|skill| {
        let under = [SharedString::from(skill.description.clone())];
        line(None, skill.name.clone(), under, vec![], cx).into_any_element()
    });
    let skills: Vec<_> = skills.collect();
    let part = if skills.is_empty() {
        part.child(quiet(cx.text("admin.flows.connectors.noSkills"), cx))
    } else {
        part.child(lines(skills, cx))
    };
    part.into_any_element()
}
fn draw_offered(connector: &Connector, cx: &mut Context<Page>) -> AnyElement {
    let label = "admin.flows.connectors.changeAudience";
    let change = also("audience", label, cx, change_audience);
    let chat = connector
        .audience
        .places
        .iter()
        .any(|place| place == "chat");
    let places = cx.text(if chat {
        "admin.flows.connectors.chat"
    } else {
        "admin.flows.connectors.noPlaces"
    });
    let told = vec![
        (
            cx.text("admin.flows.connectors.audience"),
            audience(connector, cx),
        ),
        (cx.text("admin.flows.connectors.places"), places),
    ];
    let title = cx.text("admin.flows.connectors.accessPlaces");
    block(title, None, vec![change], cx)
        .child(facts(told, cx))
        .into_any_element()
}
fn change_audience(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let now = read.connector.audience.clone();
    let agent = read.connector.kind == "agent";
    let chosen = whom(&now.people, &now.groups, cx);
    let chat = now.places.iter().any(|place| place == "chat");
    let form = Form::new(window, cx, |form| {
        if !agent {
            form.note("admin.flows.connectors.audienceNote");
        }
        offered(form, now.everyone, chosen);
        form.heading("admin.flows.connectors.mentionPlaces").yes(
            "chat",
            "admin.flows.connectors.chat",
            chat,
        );
    });
    let ask = asking(
        "admin.flows.connectors.setAccess",
        "admin.flows.connections.save",
        cx,
    );
    let (id, version) = (read.connector.id.clone(), read.connector.version);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let places = given.yes("chat").then(|| "chat".to_owned());
        api.call::<AdminConnectorUpdate>(&AdminConnectorUpdateInput {
            id: id.clone(),
            expected_version: version,
            audience: Some(audience_of(given, Some(places.into_iter().collect()))),
            ..Default::default()
        })
    });
}
fn edit(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let it = read.connector.clone();
    let sign = SignIn {
        kind: it.sign_in.kind.clone(),
        client_id: it.sign_in.client_id.clone(),
        scope: it.sign_in.scope.clone(),
        header: it.sign_in.header.clone(),
    };
    let content = it
        .outbound_workspace_content
        .clone()
        .unwrap_or_else(|| "titles".into());
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.flows.mine.name", &it.name)
            .needed()
            .line("address", "admin.flows.connections.address", &it.address)
            .needed();
        if it.kind != "agent" {
            sign_in(form, &sign, false);
        }
        limits(form, Some(&it), &content);
        form.yes("enabled", "admin.connectors.enabled", it.enabled);
    });
    let title = with(
        "admin.flows.connections.editTitle",
        "name",
        it.name.clone(),
        cx,
    );
    let ask = Ask::new(title, cx.text("ui.save")).width(560.);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let signs = it.kind != "agent";
        api.call::<AdminConnectorUpdate>(&AdminConnectorUpdateInput {
            id: it.id.clone(),
            expected_version: it.version,
            name: given.some("name"),
            address: given.some("address"),
            sign_in: signs.then(|| sign_in_of(given)),
            client_secret: given.some("secret").filter(|_| signs).map(Some),
            data: Some(NewData {
                kinds: None,
                private: Some(given.yes("private")),
                region: Some(given.text("region")),
            }),
            outbound_workspace_content: given.some("content"),
            monthly_call_limit: Some(given.whole("cap").filter(|cap| *cap > 0)),
            enabled: Some(given.yes("enabled")),
            ..Default::default()
        })
    });
}
fn draw_tools(board: &Page, connector: &Connector, cx: &mut Context<Page>) -> AnyElement {
    let part = block(
        cx.text("admin.flows.connections.operations"),
        None,
        vec![],
        cx,
    );
    let tools: Vec<_> = connector
        .operations
        .iter()
        .filter(|one| one.state != "gone")
        .collect();
    if tools.is_empty() {
        let none = quiet(cx.text("admin.flows.connectors.noToolsYet"), cx);
        return part.child(none).into_any_element();
    }
    let rows = tools.into_iter().map(|operation| {
        let (one, name) = (connector.clone(), operation.name.clone());
        let (on, flagged) = (operation.state == "allowed", is_flagged(operation));
        let id = SharedString::from(format!("tool {name}"));
        let switch = gpui_component::switch::Switch::new(id.clone())
            .checked(on)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, on: &bool, window, cx| {
                if *on {
                    return allow(board, &one, &name, flagged, window, cx);
                }
                let name = name.clone();
                update(board, "admin.connectors.disallowed", window, cx, |input| {
                    input.disallow = Some(vec![name]);
                });
            }));
        let switch = div().child(switch).named(id).into_any_element();
        let mut under = vec![reads_or_writes(operation, cx)];
        if waits(operation) {
            under.push(cx.text(if operation.state == "new" {
                "admin.flows.connectors.added"
            } else {
                "admin.flows.connectors.changed"
            }));
        }
        under.push(operation.description.clone().unwrap_or_default().into());
        line(None, operation.name.clone(), under, vec![switch], cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}

fn draw_accounts(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
    let label = "admin.flows.connectors.organizationNew";
    let add = also("account", label, cx, |board, window, cx| {
        change_account(board, None, window, cx);
    });
    let title = cx.text("admin.flows.connectors.people");
    let part = block(title, None, vec![add], cx);
    if read.accounts.is_empty() {
        let none = quiet(cx.text("admin.flows.connectors.nobodyConnected"), cx);
        return part.child(none).into_any_element();
    }
    let rows = read
        .accounts
        .iter()
        .map(|account| draw_account(board, read, account, cx));
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn account_name(account: &Account) -> String {
    let person = account
        .person
        .as_ref()
        .filter(|_| account.kind == "personal");
    let name = person
        .map(|person| person.name.clone())
        .or_else(|| account.name.clone());
    name.unwrap_or_else(|| account.id.clone())
}
fn draw_account(
    board: &Page,
    read: &Read,
    account: &Account,
    cx: &mut Context<Page>,
) -> AnyElement {
    let shared = account.kind == "organization";
    let (id, name) = (account.id.clone(), account_name(account));
    let tone = match account.state.as_str() {
        "connected" => Tone::Good,
        "off" => Tone::Plain,
        _ => Tone::Look,
    };
    let status = cx.text(&format!("admin.flows.connectors.state.{}", account.state));
    let mut back = vec![state(status, tone, cx).into_any_element()];
    if shared {
        let one = account.clone();
        let label = "admin.flows.connections.edit";
        back.push(tool(
            format!("edit {id}"),
            "edit",
            label,
            board,
            cx,
            move |board, window, cx| {
                change_account(board, Some(one.clone()), window, cx);
            },
        ));
    }
    if shared && account.state != "off" && read.connector.sign_in.kind == "oauth" {
        let one = id.clone();
        let label = "admin.connectors.signIn";
        back.push(tool(
            format!("sign {id}"),
            "open_in_new",
            label,
            board,
            cx,
            move |board, window, cx| {
                sign_in_in_browser(board, one.clone(), window, cx);
            },
        ));
    }
    if account.state != "off" {
        let (one, name) = (id.clone(), name.clone());
        let label = "admin.connectors.end";
        back.push(tool(
            format!("end {id}"),
            "delete",
            label,
            board,
            cx,
            move |board, window, cx| {
                let words = (
                    with("admin.connectors.endTitle", "name", name.clone(), cx),
                    cx.text("admin.connectors.endLead"),
                    cx.text("admin.connectors.end"),
                );
                let input = AdminConnectorConnectionRemoveInput { id: one.clone() };
                board.sure(
                    words,
                    true,
                    "admin.connectors.ended",
                    window,
                    cx,
                    move |api| api.call::<AdminConnectorConnectionRemove>(&input),
                );
            },
        ));
    }
    let count = |all: &Option<Vec<String>>| all.as_ref().map_or(0, Vec::len).to_string();
    let access = account.users.as_ref().map(|users| {
        if users.everyone == Some(true) {
            return cx.text("admin.flows.connections.everyone");
        }
        let given = [
            ("people", count(&users.people).into()),
            ("groups", count(&users.groups).into()),
            ("flows", count(&users.flows).into()),
        ];
        cx.text_with("admin.flows.connectors.accessCounts", &given)
    });
    let under = [
        account.account.clone().unwrap_or_default().into(),
        account.reason.clone().unwrap_or_default().into(),
        access.unwrap_or_default(),
    ];
    line(None, name, under, back, cx).into_any_element()
}
/// A service asks for its own sign-in, which only a browser can show. What it leads to is seen here by itself.
fn sign_in_in_browser(
    board: &mut Page,
    account: String,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let input = ConnectorConnectInput {
        connector: board.sheet.id.clone(),
        connection: Some(account),
        return_to: Some(BACK.into()),
        key: None,
    };
    let work = move |api: &Api| api.call::<ConnectorConnect>(&input);
    board.act_then(window, cx, work, |_, started, window, cx| {
        if let Some(address) = started.authorization_url {
            toast(cx.text("admin.connectors.inBrowser"), window, cx);
            cx.open_url(&address);
        }
    });
}
fn change_account(
    board: &mut Page,
    account: Option<Account>,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    // The flows an account may be used by are known only to whom manages the flows: the others leave them as they are.
    let work = |api: &Api| {
        let flows = api.call::<AdminFlowList>(&AdminFlowListInput {});
        super::services::or_none(flows)
    };
    board.act_then(window, cx, work, move |board, flows, window, cx| {
        let flows = flows
            .into_iter()
            .map(|flow| Choice::from((flow.id, flow.name)).with(flow.owner.name));
        ask_account(board, account, flows.collect(), window, cx);
    });
}
fn ask_account(
    board: &mut Page,
    account: Option<Account>,
    flows: Vec<Choice>,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let (is_new, connector) = (account.is_none(), read.connector.clone());
    let now = account.unwrap_or_default();
    let users = now.users.clone().unwrap_or_default();
    let chosen = whom(
        users.people.as_deref().unwrap_or_default(),
        users.groups.as_deref().unwrap_or_default(),
        cx,
    );
    let off = now.state == "off";
    let takes_key = connector.sign_in.kind == "key";
    let name = now.name.clone().unwrap_or_else(|| connector.name.clone());
    let had = users.flows.clone().unwrap_or_default();
    let any = !flows.is_empty();
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.flows.mine.name", &name).needed();
        if off {
            form.yes("again", "admin.connectors.turnOnAgain", false);
        }
        if takes_key {
            let label = if is_new || !now.secret_set {
                "admin.flows.connectors.key"
            } else {
                "admin.flows.connectors.replaceKey"
            };
            form.secret("key", label);
        }
        form.note("admin.flows.connectors.organizationHint");
        offered(form, users.everyone == Some(true), chosen);
        if any {
            form.ticks(
                "flows",
                "admin.flows.connectors.grant.flows",
                had.clone(),
                flows,
            );
        }
    });
    let ask = if is_new {
        asking(
            "admin.flows.connectors.organizationNew",
            "admin.flows.connections.save",
            cx,
        )
    } else {
        let title = with("admin.flows.connections.editTitle", "name", name, cx);
        Ask::new(title, cx.text("admin.flows.connections.save"))
    };
    let work = move |api: &Api, given: &Given| {
        let (people, groups) = people_and_groups(given.people("who"));
        let users = NewUsers {
            everyone: Some(given.yes("everyone")),
            people: Some(people),
            groups: Some(groups),
            flows: Some(if any {
                given.many("flows")
            } else {
                had.clone()
            }),
        };
        if is_new {
            return api.call::<AdminConnectorConnectionCreate>(
                &AdminConnectorConnectionCreateInput {
                    connector: connector.id.clone(),
                    name: given.text("name"),
                    users: Some(users),
                    key: given.some("key"),
                },
            );
        }
        api.call::<AdminConnectorConnectionUpdate>(&AdminConnectorConnectionUpdateInput {
            id: now.id.clone(),
            expected_version: now.version,
            name: given.some("name"),
            users: Some(users),
            key: given.some("key"),
            enabled: given.yes("again").then_some(true),
        })
    };
    board.ask(ask.width(560.), form, "ui.saved", window, cx, work);
}

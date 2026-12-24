//! The accounts the workspace signs in to a connector with.

use super::*;

pub(super) fn draw_accounts(board: &Page, read: &Read, cx: &mut Context<Page>) -> AnyElement {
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
pub(super) fn account_name(account: &Account) -> String {
    let person = account
        .person
        .as_ref()
        .filter(|_| account.kind == "personal");
    let name = person
        .map(|person| person.name.clone())
        .or_else(|| account.name.clone());
    name.unwrap_or_else(|| account.id.clone())
}
pub(super) fn draw_account(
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
pub(super) fn sign_in_in_browser(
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
pub(super) fn change_account(
    board: &mut Page,
    account: Option<Account>,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    // The flows an account may be used by are known only to whom manages the flows: the others leave them as they are.
    let work = |api: &Api| {
        let flows = api.call::<AdminFlowList>(&AdminFlowListInput {});
        crate::connections::services::or_none(flows)
    };
    board.act_then(window, cx, work, move |board, flows, window, cx| {
        let flows = flows
            .into_iter()
            .map(|flow| Choice::from((flow.id, flow.name)).with(flow.owner.name));
        ask_account(board, account, flows.collect(), window, cx);
    });
}
pub(super) fn ask_account(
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

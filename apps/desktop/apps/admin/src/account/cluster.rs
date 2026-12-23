//! Account, Cluster: the machines the workspace runs on, and the tokens new ones join with.

use crate::common::*;
use ows_api::workspace::{
    ClusterGet, ClusterGetInput, ClusterNodeRemove, ClusterNodeRemoveInput, ClusterTokenCreate,
    ClusterTokenCreateInput, ClusterTokenList, ClusterTokenListInput, ClusterTokenRevoke,
    ClusterTokenRevokeInput,
    cluster_get::{Cluster as State, Node},
    cluster_token_create::View as Token,
};

const ROLES: [&str; 13] = [
    "api", "collab", "worker", "search", "live", "exchange", "media", "recorder", "speech", "chat",
    "llm", "mail", "gateway",
];
/// The roles that need the database and the stores, which only a cluster that shares them can give to a second machine.
const WITH_STORES: [&str; 6] = ["api", "collab", "worker", "search", "live", "exchange"];
const SAVED: &str = "ui.saved";

pub struct Cluster;
impl Made for Cluster {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

fn make_token(
    board: &mut Board<Cluster>,
    shared: bool,
    window: &mut Window,
    cx: &mut Context<Board<Cluster>>,
) {
    let roles = ROLES
        .into_iter()
        .filter(|role| shared || !WITH_STORES.contains(role));
    let exchange = cx.text("admin.cluster.exchange");
    let roles = roles.map(|role| match role {
        "exchange" => Choice::from((role, role)).with(exchange.clone()),
        role => Choice::from((role, role)),
    });
    let roles: Vec<_> = roles.collect();
    let expiries = choices("admin.cluster.expiry.", ["60", "1440", "10080"], cx);
    let form = Form::new(window, cx, |form| {
        form.ticks("roles", "admin.cluster.roles", vec![], roles)
            .needed()
            .one("expires", "admin.cluster.expiresIn", "60", expiries)
            .number("uses", "admin.cluster.uses", Some(1))
            .needed()
            .line("note", "admin.cluster.note", "");
        if !shared {
            form.note("admin.cluster.needsShared");
        }
    });
    let ask = asking("admin.cluster.makeToken", "admin.cluster.make", cx);
    let alone = cx.text("admin.cluster.exchange");
    let work = move |api: &Api, given: &Given| {
        let roles = given.many("roles");
        if roles.len() > 1 && roles.iter().any(|role| role == "exchange") {
            return Err(gone(alone.clone()));
        }
        let input = ClusterTokenCreateInput {
            roles: roles.clone(),
            expires_in_minutes: given.whole("expires"),
            uses: given.whole("uses"),
            note: given.some("note"),
        };
        let made = api.call::<ClusterTokenCreate>(&input)?;
        Ok((made.token, roles))
    };
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        |board, (token, roles), window, cx| {
            let address = Workspace::of(cx).api.address().to_owned();
            let command = format!(
                "ows join {address} --token {token} --roles {}",
                roles.join(",")
            );
            secret(
                cx.text("admin.cluster.joinCommand"),
                cx.text("admin.cluster.madeNotice"),
                command,
                window,
                cx,
            );
            board.touched(cx);
        },
    );
}

impl Sheet for Cluster {
    type Read = (State, Vec<Token>);
    const FOLLOWS: &'static [&'static str] = &["workspace.cluster"];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| {
            Ok((
                api.call::<ClusterGet>(&ClusterGetInput {})?,
                api.call::<ClusterTokenList>(&ClusterTokenListInput::default())?,
            ))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.cluster.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.cluster.lead"))
    }
    fn actions(_: &Board<Self>, (cluster, _): &Self::Read, cx: &mut Context<Board<Self>>) -> Parts {
        let shared = cluster.stores.shared;
        vec![first(
            "make-token",
            "admin.cluster.makeToken",
            cx,
            move |board, window, cx| {
                make_token(board, shared, window, cx);
            },
        )]
    }
    fn draw(
        board: &Board<Self>,
        (cluster, tokens): &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        Body::Parts(vec![
            draw_about(cluster, cx),
            draw_nodes(board, &cluster.nodes, cx),
            draw_tokens(board, tokens, cx),
        ])
    }
}
fn draw_about(cluster: &State, cx: &App) -> AnyElement {
    let stores = &cluster.stores;
    let shared = cx.text(if stores.shared {
        "admin.cluster.shared"
    } else {
        "admin.cluster.oneMachine"
    });
    let rows = vec![
        (cx.text("admin.cluster.id"), cluster.id.clone().into()),
        (
            cx.text("admin.cluster.version"),
            cluster.version.clone().into(),
        ),
        (
            cx.text("admin.cluster.features"),
            cluster.features.join(", ").into(),
        ),
        (
            cx.text("admin.cluster.fingerprint"),
            cluster.fingerprint.clone().into(),
        ),
        (
            cx.text("admin.cluster.stores"),
            format!("{}, {} \u{b7} {shared}", stores.database, stores.objects).into(),
        ),
    ];
    block(cx.text("admin.cluster.about"), None, vec![], cx)
        .child(facts(rows, cx))
        .into_any_element()
}
fn draw_nodes(
    board: &Board<Cluster>,
    nodes: &[Node],
    cx: &mut Context<Board<Cluster>>,
) -> AnyElement {
    let rows = nodes.iter().map(|node| {
        let status = match node.state.as_str() {
            "active" if node.reachable => "running",
            "active" => "unreachable",
            other => other,
        };
        let tone = match status {
            "running" => Tone::Good,
            "unreachable" => Tone::Bad,
            _ => Tone::Plain,
        };
        let status = cx.text(&format!("admin.cluster.state.{status}"));
        let share = |name: &str, label: &str| {
            let value = node.load.get(name)?;
            let value = format!("{}%", (value * 100.).round());
            Some(with(label, "value", value, cx).to_string())
        };
        let heard = node
            .heartbeat_at
            .as_ref()
            .map(|when| at(when, cx).to_string());
        let mut under = vec![format!("{} \u{b7} {}", node.roles.join(", "), node.version)];
        under.push(node.address.clone());
        let load = [
            share("cpu", "admin.cluster.cpu"),
            share("memory", "admin.cluster.memory"),
        ];
        let heard = heard.map(|heard| format!("{}: {heard}", cx.text("admin.cluster.heartbeat")));
        let more: Vec<_> = load.into_iter().flatten().chain(heard).collect();
        under.push(more.join(" \u{b7} "));
        let mut back = vec![state(status, tone, cx).into_any_element()];
        if matches!(node.state.as_str(), "active" | "draining") {
            let one = node.clone();
            let name = SharedString::from(format!("remove {}", node.name));
            back.push(
                icon_button(name.clone(), "delete", cx.text("admin.cluster.remove"))
                    .disabled(board.busy)
                    .on_click(cx.listener(move |board, _, window, cx| {
                        let words = (
                            with("admin.cluster.removeTitle", "name", &one.name, cx),
                            cx.text("admin.cluster.removeNotice"),
                            cx.text("admin.cluster.remove"),
                        );
                        let id = one.id.clone();
                        board.sure(words, true, SAVED, window, cx, move |api| {
                            let id = id.clone();
                            api.call::<ClusterNodeRemove>(&ClusterNodeRemoveInput { id })
                        });
                    }))
                    .named(name)
                    .into_any_element(),
            );
        }
        let under = under.into_iter().map(SharedString::from);
        line(None, node.name.clone(), under, back, cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("admin.cluster.noNodes"), cx));
    block(cx.text("admin.cluster.nodes"), None, vec![], cx)
        .children(none)
        .child(lines(rows, cx))
        .into_any_element()
}
fn draw_tokens(
    board: &Board<Cluster>,
    tokens: &[Token],
    cx: &mut Context<Board<Cluster>>,
) -> AnyElement {
    let rows = tokens.iter().map(|token| {
        let tone = if token.state == "usable" {
            Tone::Good
        } else {
            Tone::Plain
        };
        let status = cx.text(&format!("admin.cluster.token.{}", token.state));
        let mut back = vec![state(status, tone, cx).into_any_element()];
        if token.state == "usable" {
            let id = token.id.clone();
            back.push(
                Button::new(SharedString::from(format!("revoke {}", token.id)))
                    .outline()
                    .small()
                    .disabled(board.busy)
                    .label(cx.text("admin.cluster.revoke"))
                    .on_click(cx.listener(move |board, _, window, cx| {
                        let id = id.clone();
                        board.act(SAVED, window, cx, move |api| {
                            let id = id.clone();
                            api.call::<ClusterTokenRevoke>(&ClusterTokenRevokeInput { id })
                        });
                    }))
                    .named("revoke token")
                    .into_any_element(),
            );
        }
        let fact = |label: &str, value: String| format!("{}: {value}", cx.text(label));
        let about = [
            fact("admin.cluster.madeBy", token.created_by.name.clone()),
            fact(
                "admin.cluster.expires",
                at(&token.expires_at, cx).to_string(),
            ),
            fact("admin.cluster.usesLeft", token.uses_left.to_string()),
        ];
        let mut under = vec![SharedString::from(about.join(" \u{b7} "))];
        under.extend(token.note.clone().map(SharedString::from));
        line(None, token.roles.join(", "), under, back, cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("admin.cluster.noTokens"), cx));
    block(
        cx.text("admin.cluster.tokens"),
        Some(cx.text("admin.cluster.tokensHint")),
        vec![],
        cx,
    )
    .children(none)
    .child(lines(rows, cx))
    .into_any_element()
}

//! Connecting an assistant or a program: the workspace's address for assistants, and the lines for a terminal.
//! Signing in and allowing happen where the assistant opens the workspace, in the browser.

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use ows_ui::{
    Named, Route, Words, Workspace,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{block, copied, line, lines},
    open,
    parts::{Parts, column, quiet, row},
    pick::choice_button,
};
use serde_json::{Value, json};

/// `routes.mcp` of platform/core/src/api.ts.
const ADDRESS: &str = "/workspace-api/mcp";
const TOOLS: [(&str, &str); 2] = [
    ("core", "agents.connect.toolsCore"),
    ("all", "agents.connect.toolsAll"),
];

pub struct Connect {
    tools: &'static str,
}
impl Default for Connect {
    fn default() -> Self {
        Self { tools: TOOLS[0].0 }
    }
}

/// Whether the workspace has accounts, as the page tells it: without them nobody signs in.
fn has_accounts(session: &Value) -> bool {
    let methods = session["methods"].as_array();
    methods.is_some_and(|methods| {
        let signs_in = |method: &Value| method["id"] == "account" || method["start"].is_string();
        methods.iter().any(signs_in)
    })
}

fn labelled(id: &str, line: AnyElement, cx: &App) -> AnyElement {
    column()
        .gap(px(6.))
        .child(quiet(cx.text(id), cx))
        .child(line)
        .into_any_element()
}

impl Sheet for Connect {
    type Read = bool;

    fn read(&self, _: &Route, _: &App) -> Reading<bool> {
        reading(|api| {
            let session = api.get::<Value>("/workspace-api/session")?;
            Ok(has_accounts(&session))
        })
    }
    fn title(&self, _: Option<&bool>, cx: &App) -> SharedString {
        cx.text("agents.connect.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("agents.connect.lead"))
    }
    fn actions(_: &Board<Self>, accounts: &bool, cx: &mut Context<Board<Self>>) -> Parts {
        let access = press("access", "agents.connect.agentsOpen", cx)
            .on_click(|_, window, cx| open(Route::of(["agents"]), window, cx));
        let access = accounts.then(|| access.into_any_element());
        access.into_iter().collect()
    }

    fn draw(
        board: &Board<Self>,
        accounts: &bool,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let workspace = Workspace::of(cx);
        let origin = workspace.api.address().to_string();
        let origin = origin.trim_end_matches('/').to_owned();
        let administers = workspace.me.administers();
        let tools = board.sheet.tools;
        let asked = match tools {
            "core" => String::new(),
            tools => format!("?toolsets={tools}"),
        };
        let address = format!("{origin}{ADDRESS}{asked}");
        let view = cx.entity();
        let choices = TOOLS.map(|(tools, id)| (tools, cx.text(id))).to_vec();
        let choose = choice_button("tools", &tools, choices, move |tools, _, cx| {
            view.update(cx, |board, cx| {
                board.sheet.tools = tools;
                cx.notify();
            });
        });
        let editor = json!({ "servers": { "workspace": { "type": "http", "url": address } } });
        let editor = serde_json::to_string_pretty(&editor).unwrap_or_default();
        let terminal = format!("claude mcp add --transport http workspace '{address}'");
        let mcp = block(
            cx.text("agents.connect.mcpTitle"),
            Some(cx.text("agents.connect.mcpLead")),
            vec![],
            cx,
        )
        .child(copied("address", address, cx))
        .child(labelled(
            "agents.connect.tools",
            row().child(choose).into_any_element(),
            cx,
        ))
        .child(quiet(cx.text("agents.connect.toolAccess"), cx))
        .child(labelled(
            "agents.connect.vscode",
            copied("editor", editor, cx).into_any_element(),
            cx,
        ))
        .child(labelled(
            "agents.connect.claudeCode",
            copied("terminal", terminal, cx).into_any_element(),
            cx,
        ));

        let signs = if *accounts {
            "signInAccounts"
        } else {
            "signInLocal"
        };
        let lead = Some(cx.text(&format!("agents.connect.{signs}")));
        let mut sign_in = block(cx.text("agents.connect.signIn"), lead, vec![], cx);
        if *accounts {
            let scopes = [
                ("read", "agents.scopeCanRead"),
                ("write", "agents.scopeCanWrite"),
            ];
            let administers = administers.then_some(("administer", "agents.scopeCanAdminister"));
            let scopes = scopes.into_iter().chain(administers);
            let scopes = scopes.map(|(scope, id)| {
                line(
                    None,
                    cx.text(id),
                    None,
                    vec![quiet(scope, cx).into_any_element()],
                    cx,
                )
                .into_any_element()
            });
            sign_in = sign_in.child(lines(scopes.collect(), cx));
        }

        let mut program = block(
            cx.text("agents.connect.cliTitle"),
            Some(cx.text("agents.connect.cliLead")),
            vec![],
            cx,
        )
        .child(quiet(cx.text("agents.connect.installLater"), cx));
        let skills = "pnpm cli skills get core";
        let skills = if *accounts {
            let login = format!("pnpm cli login --server {origin} --scope read");
            program = program
                .child(labelled(
                    "agents.connect.fromCopy",
                    copied("login", login, cx).into_any_element(),
                    cx,
                ))
                .child(quiet(cx.text("agents.connect.deviceCode"), cx));
            skills.to_owned()
        } else {
            program = program.child(quiet(cx.text("agents.connect.localCli"), cx));
            format!("WORKSPACE_SERVER={origin} {skills}")
        };
        let learned = block(
            cx.text("agents.connect.skills"),
            Some(cx.text("agents.connect.skillsLead")),
            vec![],
            cx,
        )
        .child(copied("skills", skills, cx));
        let mut parts: Parts = vec![
            div().relative().child(mcp).named("mcp").into_any_element(),
            sign_in.into_any_element(),
            div()
                .relative()
                .child(program)
                .named("program")
                .into_any_element(),
            learned.into_any_element(),
        ];
        if !accounts {
            let none = cx.text("agents.connect.noTokens");
            parts.push(quiet(none, cx).into_any_element());
        }
        Body::Parts(parts)
    }
}

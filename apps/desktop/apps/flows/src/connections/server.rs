//! Adding a service of the person's own: one of those the workspace knows, or any server that speaks MCP.

use super::Connections;
use crate::draw::{code, typed};
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, Role, SharedString, Window,
    div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::InputState,
};
use ows_api::automation::ConnectorAdd;
use ows_ui::{
    Calls, Named, Paints, Words, Workspace, open_link,
    parts::{Ask, avatar, card, column, field, quiet, row, symbol},
    pick::choice_button,
};
use serde_json::json;

/// Where a service sends the browser back to, by `contracts/connectors.ts`.
const SIGNED_IN: &str = "/workspace-api/automation/connectors/signed-in";

/// A service the workspace knows the address of, by the page's `mcpProviders`.
struct Provider {
    id: &'static str,
    name: &'static str,
    address: &'static str,
    /// Whether the workspace registers itself there, so that the person only signs in.
    registers: bool,
    /// How to get a token, where the service takes one.
    token: Option<&'static str>,
    /// How to register an app, where the service wants one.
    app: Option<&'static str>,
}
const fn provider(
    id: &'static str,
    name: &'static str,
    address: &'static str,
    registers: bool,
) -> Provider {
    Provider {
        id,
        name,
        address,
        registers,
        token: None,
        app: None,
    }
}
const PROVIDERS: [Provider; 11] = [
    Provider {
        app: Some("https://developers.asana.com/docs/integrating-with-asanas-mcp-server"),
        ..provider("asana", "Asana", "https://mcp.asana.com/v2", false)
    },
    provider(
        "atlassian",
        "Atlassian (Jira, Confluence)",
        "https://mcp.atlassian.com/v2/mcp",
        true,
    ),
    Provider {
        token: Some("https://github.com/settings/personal-access-tokens/new"),
        app: Some("https://github.com/github/github-mcp-server/blob/main/docs/host-integration.md"),
        ..provider(
            "github",
            "GitHub",
            "https://api.githubcopilot.com/mcp/",
            false,
        )
    },
    Provider {
        app: Some("https://developers.hubspot.com/ai-tools/mcp"),
        ..provider("hubspot", "HubSpot", "https://mcp.hubspot.com/", false)
    },
    Provider {
        token: Some("https://developers.intercom.com/docs/guides/mcp"),
        ..provider("intercom", "Intercom", "https://mcp.intercom.com/mcp", true)
    },
    Provider {
        token: Some("https://linear.app/docs/mcp"),
        ..provider("linear", "Linear", "https://mcp.linear.app/mcp", true)
    },
    Provider {
        token: Some("https://developer.monday.com/api-reference/docs/integrate-with-monday-mcp"),
        ..provider("monday", "monday.com", "https://mcp.monday.com/mcp", true)
    },
    Provider {
        token: Some("https://developers.notion.com/docs/get-started-with-mcp"),
        ..provider("notion", "Notion", "https://mcp.notion.com/mcp", true)
    },
    Provider {
        app: Some(
            "https://developer.salesforce.com/docs/platform/hosted-mcp-servers/guide/setup-overview.html",
        ),
        ..provider(
            "salesforce",
            "Salesforce",
            "https://api.salesforce.com/platform/mcp/v1/platform/sobject-reads",
            false,
        )
    },
    provider("sentry", "Sentry", "https://mcp.sentry.dev/mcp", true),
    Provider {
        token: Some("https://docs.stripe.com/mcp"),
        ..provider("stripe", "Stripe", "https://mcp.stripe.com/", true)
    },
];

impl Connections {
    pub(super) fn providers(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let tiles = PROVIDERS.iter().map(|provider| {
            let how = if provider.registers {
                "flows.connectors.login"
            } else if provider.id == "github" {
                "flows.connectors.personalToken"
            } else {
                "flows.connectors.appRequired"
            };
            row()
                .id(provider.id)
                .role(Role::Button)
                .relative()
                .w(px(236.))
                .gap(px(10.))
                .p(px(10.))
                .rounded(px(10.))
                .border_1()
                .border_color(paint.outline_variant)
                .cursor_pointer()
                .hover(|tile| tile.bg(paint.surface_hover))
                .on_click(cx.listener(move |_, _, window, cx| add(Some(provider), window, cx)))
                .child(avatar(provider.name, None::<String>, 32.).square())
                .child(
                    column()
                        .min_w_0()
                        .child(div().truncate().child(provider.name))
                        .child(quiet(cx.text(how), cx).text_size(px(12.)).truncate()),
                )
                .named(format!("provider {}", provider.id))
        });
        let tiles: Vec<_> = tiles.collect();
        card(cx)
            .p(px(16.))
            .gap(px(12.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(cx.text("flows.connectors.ownTitle")),
            )
            .child(quiet(cx.text("flows.connectors.ownLead"), cx))
            .child(row().flex_wrap().gap(px(8.)).children(tiles))
            .child(
                row().child(
                    Button::new("add-server")
                        .outline()
                        .icon(symbol("add"))
                        .label(cx.text("flows.connectors.addServer"))
                        .on_click(cx.listener(|_, _, window, cx| add(None, window, cx)))
                        .named("add-server"),
                ),
            )
    }
}

struct Form {
    provider: Option<&'static Provider>,
    kind: &'static str,
    /// The workspace registers itself with the service.
    automatic: bool,
    more: bool,
    name: Entity<InputState>,
    address: Entity<InputState>,
    client: Entity<InputState>,
    secret: Entity<InputState>,
    scope: Entity<InputState>,
    key: Entity<InputState>,
    busy: bool,
    problem: Option<SharedString>,
    page: Entity<Connections>,
}

fn add(provider: Option<&'static Provider>, window: &mut Window, cx: &mut Context<Connections>) {
    let page = cx.entity();
    let form = cx.new(|cx| {
        let mut input = |text: &'static str, hidden: bool| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(text)
                    .masked(hidden)
            })
        };
        Form {
            provider,
            kind: if provider.is_some_and(|one| one.id == "github") {
                "key"
            } else {
                "oauth"
            },
            automatic: provider.is_some_and(|one| one.registers),
            more: false,
            name: input(provider.map_or("", |one| one.name), false),
            address: input(provider.map_or("", |one| one.address), false),
            client: input("", false),
            secret: input("", true),
            scope: input("", false),
            key: input("", true),
            busy: false,
            problem: None,
            page,
        }
    });
    let (title, action) = match provider {
        Some(provider) => {
            let given = [("name", provider.name.into())];
            let action = if provider.id == "github" {
                cx.text("flows.connectors.verifyKey")
            } else {
                cx.text_with("flows.connectors.continue", &given)
            };
            (cx.text_with("flows.connectors.connectTo", &given), action)
        }
        None => (
            cx.text("flows.connectors.addServer"),
            cx.text("flows.connectors.add"),
        ),
    };
    let shown = form.clone();
    Ask::new(title, action).width(560.).open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
            false
        },
        window,
        cx,
    );
}

impl Form {
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        let (name, address, client) = (text(&self.name), text(&self.address), text(&self.client));
        let (secret, scope, key) = (text(&self.secret), text(&self.scope), text(&self.key));
        let by_hand = self.kind == "oauth" && !self.automatic;
        if self.busy
            || name.is_empty()
            || address.is_empty()
            || by_hand && client.is_empty()
            || self.kind == "key" && key.is_empty()
        {
            return;
        }
        let mut input =
            json!({ "name": name, "address": address, "signIn": { "kind": self.kind } });
        if by_hand {
            input["signIn"]["clientId"] = client.into();
            if !scope.is_empty() {
                input["signIn"]["scope"] = scope.into();
            }
            if !secret.is_empty() {
                input["clientSecret"] = secret.into();
            }
        }
        if self.kind == "key" {
            input["key"] = key.into();
        }
        self.busy = true;
        self.problem = None;
        cx.call_in::<crate::flow::Plain<ConnectorAdd>>(
            window,
            input,
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(made) => {
                        window.close_dialog(cx);
                        let signs_in = made["signIn"]["kind"] == "oauth";
                        let id = made["id"].as_str().unwrap_or_default().to_owned();
                        this.page.update(cx, |page, cx| {
                            page.read(cx);
                            if signs_in {
                                page.authorize(id, window, cx);
                            }
                        });
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn turn(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.kind = kind;
        self.automatic = self.provider.is_some_and(|one| one.registers);
        for input in [&self.client, &self.secret, &self.scope, &self.key] {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }
    fn link(
        &self,
        label: SharedString,
        address: &'static str,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        row()
            .id(address)
            .gap(px(4.))
            .text_color(cx.paint().primary)
            .cursor_pointer()
            .on_click(move |_, window, cx| open_link(address, window, cx))
            .child(label)
            .child(symbol("open_in_new").size(px(14.)))
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let this = cx.entity();
        let name = |cx: &Context<Self>| {
            field(
                cx.text("flows.mine.name"),
                typed("server-name", &self.name),
                cx,
            )
        };
        let mut form = column()
            .gap(px(12.))
            .child(quiet(cx.text("flows.connectors.addLead"), cx));
        let named = [("name", self.provider.map_or("", |one| one.name).into())];
        if self.provider.is_none() {
            let kinds = ["oauth", "key", "none"];
            let kinds = kinds.map(|kind| {
                (
                    kind,
                    cx.text(&format!("flows.connectors.signInKind.{kind}")),
                )
            });
            let chosen = this.clone();
            form = form
                .child(name(cx))
                .child(field(
                    cx.text("flows.connectors.address"),
                    typed("server-address", &self.address),
                    cx,
                ))
                .child(field(
                    cx.text("flows.connectors.signIn"),
                    row().child(choice_button(
                        "sign-in",
                        &self.kind,
                        kinds.into(),
                        move |kind, window, cx| {
                            chosen.update(cx, |form, cx| form.turn(kind, window, cx));
                        },
                    )),
                    cx,
                ));
        }
        if self.kind == "oauth" && self.automatic {
            form = form.child(cx.text_with("flows.connectors.loginHint", &named));
        }
        if self.kind == "oauth" && !self.automatic {
            let back = format!("{}{SIGNED_IN}", Workspace::of(cx).api.address());
            let guide = self.provider.and_then(|one| one.app);
            form = form
                .children(guide.map(|guide| {
                    self.link(
                        cx.text_with("flows.connectors.setupGuide", &named),
                        guide,
                        cx,
                    )
                }))
                .child(field(
                    cx.text("flows.connectors.redirectUri"),
                    code(back, cx),
                    cx,
                ))
                .child(field(
                    cx.text("flows.connections.clientId"),
                    typed("client-id", &self.client),
                    cx,
                ))
                .child(field(
                    cx.text("flows.connectors.optionalSecret"),
                    typed("client-secret", &self.secret),
                    cx,
                ))
                .child(field(
                    cx.text("flows.connectors.optionalScope"),
                    typed("scope", &self.scope),
                    cx,
                ));
        }
        if self.kind == "key" {
            let label = match self.provider.map(|one| one.id) {
                None => "flows.connectors.key",
                Some("github") => "flows.connectors.personalToken",
                Some("notion") => "flows.connectors.notionToken",
                Some("stripe") => "flows.connectors.agentKey",
                Some(_) => "flows.connectors.accessToken",
            };
            let is_github = self.provider.is_some_and(|one| one.id == "github");
            let guide = self.provider.and_then(|one| one.token);
            form = form
                .when(is_github, |form| {
                    form.child(cx.text("flows.connectors.githubHint"))
                })
                .children(guide.map(|guide| {
                    let words = if is_github {
                        "flows.connectors.createToken"
                    } else {
                        "flows.connectors.tokenGuide"
                    };
                    self.link(cx.text(words), guide, cx)
                }))
                .child(field(cx.text(label), typed("key", &self.key), cx))
                .when(self.provider.is_some(), |form| {
                    form.child(
                        quiet(cx.text_with("flows.connectors.tokenHint", &named), cx)
                            .text_size(px(12.)),
                    )
                });
        }
        if let Some(provider) = self.provider {
            form = form.child(
                row().child(
                    Button::new("more-options")
                        .ghost()
                        .icon(symbol(if self.more {
                            "keyboard_arrow_up"
                        } else {
                            "keyboard_arrow_down"
                        }))
                        .label(cx.text("flows.connectors.moreOptions"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.more = !this.more;
                            cx.notify();
                        }))
                        .named("more-options"),
                ),
            );
            if self.more {
                let other = if self.kind == "key" { "oauth" } else { "key" };
                let words = if self.kind == "key" {
                    "flows.connectors.useOAuth"
                } else {
                    "flows.connectors.useToken"
                };
                form = form
                    .child(name(cx))
                    .when(self.kind == "oauth" && provider.registers, |form| {
                        form.child(
                            Checkbox::new("automatic")
                                .label(cx.text("flows.connectors.autoRegister"))
                                .checked(self.automatic)
                                .on_click(cx.listener(|this, on: &bool, _, cx| {
                                    this.automatic = *on;
                                    cx.notify();
                                })),
                        )
                    })
                    .when(provider.token.is_some(), |form| {
                        form.child(
                            row().child(
                                Button::new("other-way")
                                    .outline()
                                    .label(cx.text(words))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.turn(other, window, cx)
                                    }))
                                    .named("other-way"),
                            ),
                        )
                    });
            }
        }
        form.children(self.problem.clone().map(|problem| {
            div()
                .text_color(paint.error)
                .child(problem)
                .named("problem")
        }))
    }
}

//! The accounts and services flows may use: the person's own, those shared with them, those they could connect, and the
//! data nodes the organization published. What only an administrator does stands in Admin.

pub mod data;
mod server;

use crate::draw::{page, typed};
use data::Data;
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Task, Window, div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::InputState,
};
use ows_api::automation::{
    ConnectionList, ConnectionListInput, ConnectorCheck, ConnectorCheckInput, ConnectorConnect,
    ConnectorConnectInput, ConnectorDelete, ConnectorDeleteInput, ConnectorDisconnect,
    ConnectorDisconnectInput, ConnectorList, ConnectorListInput, ConnectorListOutput, DatanodeList,
    DatanodeListInput, connection_list::Connection, connector_list::Connector, datanode_list::Node,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, open_link,
    parts::{
        Ask, avatar, card, chip, column, confirm, empty, failed, field, quiet, row, symbol,
        toast_problem, waiting_rows,
    },
};
use std::{collections::HashMap, time::Duration};

pub const TABS: [(&str, &str); 4] = [
    ("mine", "link"),
    ("shared", "group"),
    ("catalog", "add"),
    ("nodes", "database"),
];
/// The tab an address names; the person's own otherwise.
pub fn tab(name: &str) -> &'static str {
    let tab = TABS.iter().find(|(tab, _)| *tab == name);
    tab.map_or("mine", |(tab, _)| tab)
}

/// How long the page looks whether a sign-in that goes on in the browser has ended.
const SIGN_IN: Duration = Duration::from_secs(600);

pub struct Connections {
    tab: &'static str,
    listed: Loaded<ConnectorListOutput>,
    services: Loaded<Vec<Connection>>,
    nodes: Loaded<Vec<Node>>,
    /// The person's own databases and services, which stand under their accounts.
    data: Option<Entity<Data>>,
    checked: HashMap<String, SharedString>,
    busy: Option<String>,
    /// The connector that is signed in to in the browser now.
    signing_in: Option<(String, Task<()>)>,
    _changed: Subscription,
}

impl Connections {
    pub fn new(tab: &'static str, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            tab,
            listed: Loaded::Waiting,
            services: Loaded::Waiting,
            nodes: Loaded::Waiting,
            data: (tab == "mine").then(|| cx.new(Data::new)),
            checked: HashMap::new(),
            busy: None,
            signing_in: None,
            _changed: cx.follow(&["automation."], Self::read),
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        if self.tab != "nodes" {
            cx.read::<ConnectorList>("connectors", ConnectorListInput {}, |this, answer, cx| {
                this.listed.take(answer);
                this.settle(cx);
            });
        }
        if self.tab == "shared" {
            cx.read::<ConnectionList>("services", ConnectionListInput {}, |this, answer, _| {
                this.services.take(answer);
            });
        }
        if matches!(self.tab, "shared" | "nodes") {
            cx.read::<DatanodeList>("nodes", DatanodeListInput {}, |this, answer, _| {
                this.nodes.take(answer.map(|answer| answer.nodes));
            });
        }
    }
    /// Ends the wait for the browser once the service has answered.
    fn settle(&mut self, cx: &mut Context<Self>) {
        let Some((id, _)) = &self.signing_in else {
            return;
        };
        let connectors = self
            .listed
            .ready()
            .into_iter()
            .flat_map(|listed| &listed.connectors);
        let state = connectors
            .filter(|connector| connector.id == *id)
            .find_map(|connector| Some(connector.connection.as_ref()?.state.as_str()));
        if state.is_some_and(|state| state != "pending") {
            self.signing_in = None;
            cx.notify();
        }
    }

    fn connect(&mut self, connector: &Connector, window: &mut Window, cx: &mut Context<Self>) {
        if connector.sign_in == "key" {
            return self.ask_key(connector, window, cx);
        }
        self.authorize(connector.id.clone(), window, cx);
    }
    /// The service asks the person to sign in on its own page, in their browser.
    fn authorize(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = ConnectorConnectInput {
            connector: id.clone(),
            return_to: Some("/#/flows/connections".into()),
            ..Default::default()
        };
        self.busy = Some(id.clone());
        cx.call_in::<ConnectorConnect>(window, input, move |this, answer, window, cx| {
            this.busy = None;
            match answer {
                Ok(answer) => {
                    if let Some(address) = answer.authorization_url {
                        open_link(&address, window, cx);
                        this.signing_in = Some((id, this.look(cx)));
                    }
                    this.read(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }
    fn look(&self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let pause = Duration::from_secs(2);
            for _ in 0..SIGN_IN.as_secs() / pause.as_secs() {
                cx.background_executor().timer(pause).await;
                if this.update(cx, Self::read).is_err() {
                    return;
                }
            }
            let ended = this.update(cx, |this, cx| {
                this.signing_in = None;
                cx.notify();
            });
            ended.ok();
        })
    }
    fn ask_key(&mut self, connector: &Connector, window: &mut Window, cx: &mut Context<Self>) {
        let key = cx.new(|cx| InputState::new(window, cx).masked(true));
        let title = cx.text_with(
            "flows.connectors.connectTo",
            &[("name", (&connector.name).into())],
        );
        let (lead, label) = (
            cx.text("flows.connectors.keyLead"),
            cx.text("flows.connectors.key"),
        );
        let (id, this, shown) = (connector.id.clone(), cx.entity(), key.clone());
        Ask::new(title, cx.text("flows.connectors.connect")).open(
            move |_, cx| {
                column()
                    .gap(px(12.))
                    .child(quiet(lead.clone(), cx))
                    .child(field(label.clone(), typed("key", &shown), cx))
                    .into_any_element()
            },
            move |window, cx| {
                let key = key.read(cx).value().trim().to_owned();
                if key.is_empty() {
                    return false;
                }
                let input = ConnectorConnectInput {
                    connector: id.clone(),
                    key: Some(key),
                    ..Default::default()
                };
                this.update(cx, |_, cx| {
                    cx.call_in::<ConnectorConnect>(window, input, |this, answer, window, cx| {
                        if let Err(error) = answer {
                            toast_problem(&error, window, cx);
                        }
                        this.read(cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }
    fn check(
        &mut self,
        connector: String,
        connection: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = Some(connector.clone());
        self.checked.remove(&connector);
        let input = ConnectorCheckInput {
            connector: connector.clone(),
            connection: Some(connection),
        };
        cx.call_in::<ConnectorCheck>(window, input, move |this, answer, window, cx| {
            this.busy = None;
            match answer {
                Ok(answer) => {
                    let at = cx.clock().long(answer.checked_at as i64);
                    let given = [("reads", answer.reads.into()), ("at", at.into())];
                    let said = cx.text_with("flows.connectors.checked", &given);
                    this.checked.insert(connector, said);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
            cx.notify();
        });
        cx.notify();
    }
    fn disconnect(&mut self, connector: &Connector, window: &mut Window, cx: &mut Context<Self>) {
        let given = [("name", (&connector.name).into())];
        let title = cx.text_with("flows.connectors.disconnectFrom", &given);
        let used = connector
            .connection
            .as_ref()
            .map(|connection| &connection.uses.flows);
        let used: Vec<_> = used
            .into_iter()
            .flatten()
            .map(|flow| flow.name.clone())
            .collect();
        let lead = if used.is_empty() {
            SharedString::default()
        } else {
            format!(
                "{}: {}",
                cx.text("flows.connectors.usedBy"),
                used.join(", ")
            )
            .into()
        };
        let (id, this) = (connector.id.clone(), cx.entity());
        confirm(
            title,
            lead,
            cx.text("flows.connectors.disconnect"),
            true,
            move |window, cx| {
                let input = ConnectorDisconnectInput {
                    connector: id.clone(),
                };
                this.update(cx, |_, cx| {
                    cx.call_in::<ConnectorDisconnect>(window, input, |this, answer, window, cx| {
                        if let Err(error) = answer {
                            toast_problem(&error, window, cx);
                        }
                        this.read(cx);
                    });
                });
            },
            window,
            cx,
        );
    }
    fn remove(&mut self, connector: &Connector, window: &mut Window, cx: &mut Context<Self>) {
        let given = [("name", (&connector.name).into())];
        let title = cx.text_with("flows.connectors.removeServerNamed", &given);
        let (id, this) = (connector.id.clone(), cx.entity());
        let (lead, action) = (
            cx.text("flows.connectors.removeLead"),
            cx.text("flows.connectors.removeServer"),
        );
        confirm(
            title,
            lead,
            action,
            true,
            move |window, cx| {
                let input = ConnectorDeleteInput { id: id.clone() };
                this.update(cx, |_, cx| {
                    cx.call_in::<ConnectorDelete>(window, input, |this, answer, window, cx| {
                        if let Err(error) = answer {
                            toast_problem(&error, window, cx);
                        }
                        this.read(cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn actions(&self, connector: &Connector, cx: &mut Context<Self>) -> Div {
        let id = connector.id.clone();
        let own = connector
            .connection
            .as_ref()
            .filter(|_| self.tab != "shared");
        let state = own.map(|connection| connection.state.as_str());
        let is_server = connector.enabled && connector.kind == "mcp";
        let busy = self.busy.as_ref() == Some(&id);
        let mut actions = row().flex_wrap().gap(px(8.));
        if self.tab != "shared" {
            if is_server
                && (state == Some("connected") || connector.sign_in == "none" && state.is_none())
            {
                let connection = own.map_or_else(|| id.clone(), |connection| connection.id.clone());
                let of = id.clone();
                actions = actions.child(
                    Button::new(SharedString::from(format!("check {id}")))
                        .outline()
                        .loading(busy)
                        .label(cx.text("flows.connectors.checkConnection"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.check(of.clone(), connection.clone(), window, cx);
                        }))
                        .named(format!("check {}", connector.name)),
                );
            }
            if connector.enabled && connector.sign_in != "none" && state != Some("off") {
                let again = matches!(state, Some("connected" | "lapsed"));
                let words = if again {
                    "flows.connectors.signInAgain"
                } else {
                    "flows.connectors.connect"
                };
                let button = Button::new(SharedString::from(format!("connect {id}")));
                let button = if again {
                    button.outline()
                } else {
                    button.primary()
                };
                let of = connector.clone();
                actions = actions.child(
                    button
                        .loading(busy)
                        .label(cx.text(words))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.connect(&of, window, cx)),
                        )
                        .named(format!("connect {}", connector.name)),
                );
            }
        }
        if is_server && self.tab != "mine" {
            for link in &connector.organization {
                let (of, connection) = (id.clone(), link.id.clone());
                let given = [("name", (&link.name).into())];
                actions = actions.child(
                    Button::new(SharedString::from(format!("check {}", link.id)))
                        .outline()
                        .loading(busy)
                        .label(cx.text_with("flows.connectors.checkNamed", &given))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.check(of.clone(), connection.clone(), window, cx);
                        }))
                        .named(format!("check {}", link.name)),
                );
            }
        }
        if own.is_some() {
            let of = connector.clone();
            actions = actions.child(
                Button::new(SharedString::from(format!("disconnect {id}")))
                    .ghost()
                    .label(cx.text("flows.connectors.disconnect"))
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.disconnect(&of, window, cx)),
                    )
                    .named(format!("disconnect {}", connector.name)),
            );
        }
        if connector.own && self.tab != "shared" {
            let of = connector.clone();
            actions = actions.child(
                Button::new(SharedString::from(format!("remove {id}")))
                    .ghost()
                    .label(cx.text("flows.connectors.removeServer"))
                    .on_click(cx.listener(move |this, _, window, cx| this.remove(&of, window, cx)))
                    .named(format!("remove {}", connector.name)),
            );
        }
        actions
    }

    fn connector(&self, connector: &Connector, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let own = connector
            .connection
            .as_ref()
            .filter(|_| self.tab != "shared");
        let shared = connector.organization.iter().map(|link| link.name.clone());
        let shared: Vec<_> = shared.filter(|_| self.tab != "mine").collect();
        let state = match own {
            _ if !connector.enabled => cx.text("flows.connectors.serverOff"),
            Some(connection) => cx.text(&format!("flows.connectors.state.{}", connection.state)),
            None if !connector.organization.is_empty() => cx.text("flows.connectors.orgReady"),
            None if connector.sign_in == "none" => cx.text("flows.connectors.signInKind.none"),
            None => cx.text("flows.connectors.notConnected"),
        };
        let (ground, ink) = match own.map(|connection| connection.state.as_str()) {
            _ if !connector.enabled => (paint.surface_container_high, paint.on_surface_variant),
            Some("connected") => (paint.success_container, paint.on_success_container),
            Some("lapsed" | "refused" | "off") => (paint.error_container, paint.on_error_container),
            Some(_) => (paint.warning_container, paint.on_warning_container),
            None => (paint.surface_container_high, paint.on_surface_variant),
        };
        let account = own.and_then(|connection| connection.account.clone());
        let plain = |text: SharedString| quiet(text, cx).text_size(px(13.));
        let head = row()
            .gap(px(12.))
            .child(avatar(connector.name.clone(), None::<String>, 36.).square())
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(8.))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .child(connector.name.clone()),
                            )
                            .child(chip(state, ground, ink))
                            .when(connector.own, |line| {
                                line.child(plain(cx.text("flows.connectors.ownServer")))
                            }),
                    )
                    .children(account.map(|account| plain(account.into())))
                    .children(connector.description.clone().map(|text| plain(text.into()))),
            );
        let reason = own.and_then(|connection| connection.reason.clone());
        let operations = connector.operations.iter().map(|operation| {
            let (words, ground, ink) = if operation.reads {
                (
                    "flows.connectors.reads",
                    paint.surface_container_high,
                    paint.on_surface_variant,
                )
            } else {
                (
                    "flows.connectors.writes",
                    paint.warning_container,
                    paint.on_warning_container,
                )
            };
            let name = operation
                .title
                .clone()
                .unwrap_or_else(|| operation.name.clone());
            chip(format!("{name} \u{b7} {}", cx.text(words)), ground, ink)
        });
        let operations = column()
            .gap(px(4.))
            .child(plain(cx.text("flows.connectors.operations")))
            .child(if connector.operations.is_empty() {
                plain(cx.text("flows.connectors.noOperations"))
            } else {
                row().flex_wrap().gap(px(6.)).children(operations)
            });
        let uses = own.map(|connection| {
            let mut names: Vec<_> = connection
                .uses
                .flows
                .iter()
                .map(|flow| flow.name.clone())
                .collect();
            names.extend(connection.uses.assistant.map(|at| {
                let at = cx.clock().long(at as i64);
                cx.text_with("flows.connectors.assistantAt", &[("at", at.into())])
                    .to_string()
            }));
            let names = if names.is_empty() {
                cx.text("flows.connectors.notUsed").to_string()
            } else {
                names.join(", ")
            };
            plain(format!("{}: {names}", cx.text("flows.connectors.usedBy")).into())
        });
        card(cx)
            .p(px(16.))
            .gap(px(12.))
            .child(head)
            .children(reason.map(|reason| div().text_color(paint.error).child(reason)))
            .child(operations)
            .children(uses)
            .when(!shared.is_empty(), |card| {
                let given = [("names", shared.join(", ").into())];
                card.child(plain(
                    cx.text_with("flows.connectors.organizationToo", &given),
                ))
            })
            .children(self.checked.get(&connector.id).cloned().map(|said| {
                row()
                    .gap(px(6.))
                    .child(
                        symbol("check_circle")
                            .size(px(18.))
                            .text_color(paint.success),
                    )
                    .child(said)
                    .named("checked")
            }))
            .child(self.actions(connector, cx))
            .named(format!("connector {}", connector.name))
    }

    /// A service or a data node the organization shares: what it is, and what may be asked of it.
    fn resource(
        &self,
        name: &str,
        line: String,
        about: &str,
        parts: Vec<String>,
        cx: &Context<Self>,
    ) -> Div {
        card(cx)
            .p(px(16.))
            .gap(px(8.))
            .child(
                row()
                    .gap(px(12.))
                    .child(symbol("link").size(px(22.)))
                    .child(
                        column()
                            .min_w_0()
                            .child(div().font_weight(FontWeight::BOLD).child(name.to_owned()))
                            .child(quiet(line, cx).text_size(px(13.))),
                    ),
            )
            .when(!about.is_empty(), |card| card.child(about.to_owned()))
            .when(!parts.is_empty(), |card| {
                card.child(quiet(parts.join(" \u{b7} "), cx))
            })
            .named(format!("resource {name}"))
    }
    fn services(&self, cx: &mut Context<Self>) -> Div {
        let head = section(cx.text("flows.hub.http"));
        let services = match &self.services {
            Loaded::Waiting => return head.child(waiting_rows(2)),
            Loaded::Failed(error) => {
                return head.child(failed(
                    error,
                    cx.listener(|this, _, _, cx| this.read(cx)),
                    cx,
                ));
            }
            Loaded::Ready(services) => services,
        };
        if services.is_empty() {
            return head.child(quiet(cx.text("flows.panel.noConnections"), cx));
        }
        head.children(services.iter().map(|service| {
            let line = cx.text(if service.needs_approval {
                "flows.panel.connectionApproval"
            } else {
                "flows.hub.http"
            });
            let parts = service
                .operations
                .iter()
                .map(|operation| operation.name.clone());
            let about = service.description.as_deref().unwrap_or_default();
            self.resource(&service.name, line.into(), about, parts.collect(), cx)
        }))
    }
    fn nodes(&self, cx: &mut Context<Self>) -> Div {
        let head = section(cx.text("flows.hub.nodes"));
        let nodes = match &self.nodes {
            Loaded::Waiting => return head.child(waiting_rows(2)),
            Loaded::Failed(error) => {
                return head.child(failed(
                    error,
                    cx.listener(|this, _, _, cx| this.read(cx)),
                    cx,
                ));
            }
            Loaded::Ready(nodes) => nodes,
        };
        if nodes.is_empty() {
            return head.child(quiet(cx.text("flows.datasync.step.noNodes"), cx));
        }
        head.children(nodes.iter().map(|node| {
            let mode = cx.text(&format!("flows.datasync.accessMode.{}", node.access_mode));
            let line = format!("{mode} \u{b7} v{}", node.current_version);
            let parts = node.parameter_schema.iter();
            let parts = parts.map(|part| part.label.clone().unwrap_or_else(|| part.name.clone()));
            self.resource(&node.name, line, &node.description, parts.collect(), cx)
        }))
    }
}

fn section(title: SharedString) -> Div {
    let title = div().pt(px(8.)).font_weight(FontWeight::BOLD).child(title);
    column().gap(px(12.)).child(title)
}

impl Render for Connections {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = cx.text(&format!("flows.hub.tabs.{}", self.tab));
        let head = column()
            .gap(px(6.))
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
            .child(quiet(cx.text("flows.connectors.lead"), cx));
        let body = column().gap(px(16.)).child(head);
        let body = body.when(self.signing_in.is_some(), |body| {
            body.child(
                ows_ui::parts::banner("open_in_new", cx.text("flows.connectors.inBrowser"), cx)
                    .named("signing-in"),
            )
        });
        if self.tab == "nodes" {
            return column().size_full().child(page(body.child(self.nodes(cx))));
        }
        let listed = match &self.listed {
            Loaded::Waiting => {
                return column()
                    .size_full()
                    .child(page(body.child(waiting_rows(5))));
            }
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                return column()
                    .size_full()
                    .child(page(body.child(failed(error, again, cx))));
            }
            Loaded::Ready(listed) => listed.clone(),
        };
        let shown: Vec<_> = listed
            .connectors
            .iter()
            .filter(|connector| match self.tab {
                "mine" => connector.own || connector.connection.is_some(),
                "shared" => !connector.organization.is_empty(),
                _ => !connector.own,
            })
            .collect();
        let none = shown.is_empty().then(|| {
            let words = cx.text(match self.tab {
                "mine" => "flows.hub.emptyMine",
                "shared" => "flows.hub.emptyShared",
                _ => "flows.connectors.noneOffered",
            });
            empty("link", words, None, cx)
        });
        let cards: Vec<_> = shown
            .into_iter()
            .map(|one| self.connector(one, cx))
            .collect();
        let offer = (listed.may_add && self.tab != "shared").then(|| self.providers(cx));
        let body = body.children(none).children(cards);
        let body = body.when(self.tab == "shared", |body| {
            body.child(self.services(cx)).child(self.nodes(cx))
        });
        column()
            .size_full()
            .child(page(body.children(offer).children(self.data.clone())))
    }
}

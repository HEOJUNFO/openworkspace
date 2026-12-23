//! The person's own databases and services, for their own flows: read-only unless a step asks for more.

use crate::draw::typed;
use gpui::{
    AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    button::{Button, ButtonVariants},
    input::InputState,
    switch::Switch,
};
use ows_api::automation::{
    DataconnectionCreate, DataconnectionDelete, DataconnectionDeleteInput, DataconnectionList,
    DataconnectionListInput, DataconnectionPersonalPolicy, DataconnectionPersonalPolicyInput,
    DataconnectionPersonalPolicyOutput, DataconnectionTest, DataconnectionTestInput,
    DataconnectionUpdate, DataconnectionUpdateInput,
    dataconnection_list::Connection as DataConnection,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{
        Ask, card, chip, column, confirm, failed, field, quiet, row, symbol, toast_problem,
        waiting_rows,
    },
    pick::choice_button,
};
use serde_json::{Value, json};
use std::collections::HashMap;

pub struct Data {
    policy: Option<DataconnectionPersonalPolicyOutput>,
    list: Loaded<Vec<DataConnection>>,
    /// What the last test of each said.
    tested: HashMap<String, bool>,
    busy: Option<String>,
    _changed: Subscription,
}

impl Data {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            policy: None,
            list: Loaded::Waiting,
            tested: HashMap::new(),
            busy: None,
            _changed: cx.follow(&["automation."], Self::read),
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = DataconnectionPersonalPolicyInput {};
        cx.read::<DataconnectionPersonalPolicy>("policy", input, |this, answer, _| {
            this.policy = answer.ok().or(this.policy.take());
        });
        let input = DataconnectionListInput {
            layer: Some("personal".into()),
            ..Default::default()
        };
        cx.read::<DataconnectionList>("list", input, |this, answer, _| {
            this.list.take(answer.map(|answer| answer.connections));
        });
    }
    fn test(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = Some(id.clone());
        self.tested.remove(&id);
        let input = DataconnectionTestInput { id: id.clone() };
        cx.call_in::<DataconnectionTest>(window, input, move |this, answer, window, cx| {
            this.busy = None;
            match answer {
                Ok(answer) => {
                    this.tested.insert(id, answer.ok);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
            cx.notify();
        });
        cx.notify();
    }
    fn remove(&mut self, one: &DataConnection, window: &mut Window, cx: &mut Context<Self>) {
        let lead = cx.text_with("flows.hub.remove", &[("name", (&one.name).into())]);
        let (id, this, title) = (
            one.id.clone(),
            cx.entity(),
            cx.text("flows.datasync.remove"),
        );
        confirm(
            title.clone(),
            lead,
            title,
            true,
            move |window, cx| {
                let input = DataconnectionDeleteInput { id: id.clone() };
                this.update(cx, |_, cx| {
                    cx.call_in::<DataconnectionDelete>(
                        window,
                        input,
                        |this, answer, window, cx| {
                            if let Err(error) = answer {
                                toast_problem(&error, window, cx);
                            }
                            this.read(cx);
                        },
                    );
                });
            },
            window,
            cx,
        );
    }
    fn edit(&mut self, one: &DataConnection, window: &mut Window, cx: &mut Context<Self>) {
        let (id, version) = (one.id.clone(), one.version);
        let name = cx.new(|cx| InputState::new(window, cx).default_value(one.name.clone()));
        let secret = cx.new(|cx| InputState::new(window, cx).masked(true));
        let asks = one.kind != "http"
            || one
                .config
                .auth_kind
                .as_deref()
                .is_some_and(|kind| kind != "none");
        let (address, this) = (one.address.clone(), cx.entity());
        let (shown, hidden) = (name.clone(), secret.clone());
        Ask::new(cx.text("flows.hub.edit"), cx.text("flows.connections.save")).open(
            move |_, cx| {
                column()
                    .gap(px(12.))
                    .child(quiet(address.clone(), cx))
                    .child(field(
                        cx.text("flows.mine.name"),
                        typed("data-name", &shown),
                        cx,
                    ))
                    .when(asks, |form| {
                        form.child(field(
                            cx.text("flows.hub.replace"),
                            typed("data-secret", &hidden),
                            cx,
                        ))
                    })
                    .into_any_element()
            },
            move |window, cx| {
                let name = name.read(cx).value().trim().to_owned();
                if name.is_empty() {
                    return false;
                }
                let secret = secret.read(cx).value().to_string();
                let input = DataconnectionUpdateInput {
                    id: id.clone(),
                    expected_version: Some(version),
                    name: Some(name),
                    secret: (!secret.trim().is_empty()).then_some(Some(secret)),
                    ..Default::default()
                };
                this.update(cx, |_, cx| {
                    cx.call_in::<DataconnectionUpdate>(
                        window,
                        input,
                        |this, answer, window, cx| {
                            if let Err(error) = answer {
                                toast_problem(&error, window, cx);
                            }
                            this.tested.clear();
                            this.read(cx);
                        },
                    );
                });
                true
            },
            window,
            cx,
        );
    }

    fn line(&self, one: &DataConnection, allowed: bool, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let plain =
            |text: SharedString| chip(text, paint.surface_container_high, paint.on_surface_variant);
        let small = |text: SharedString| quiet(text, cx).text_size(px(13.));
        let used = one.last_used_at.map(|at| {
            let given = [
                ("when", cx.clock().long(at as i64).into()),
                ("count", one.run_count.into()),
            ];
            small(cx.text_with("flows.datasync.lastUsed", &given))
        });
        let said = self.tested.get(&one.id).map(|ok| {
            let (icon, ink) = if *ok {
                ("check_circle", paint.success)
            } else {
                ("error", paint.error)
            };
            row()
                .gap(px(6.))
                .child(symbol(icon).size(px(18.)).text_color(ink))
                .child(cx.text(if *ok {
                    "flows.hub.success"
                } else {
                    "flows.hub.failed"
                }))
                .named("tested")
        });
        let busy = self.busy.as_ref() == Some(&one.id);
        let id = |what: &str| SharedString::from(format!("{what} {}", one.id));
        let (of, edited, removed) = (one.id.clone(), one.clone(), one.clone());
        row()
            .items_start()
            .gap(px(12.))
            .py(px(10.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.))
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(6.))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(one.name.clone()),
                            )
                            .child(plain(cx.text(&format!("flows.datasync.kind.{}", one.kind))))
                            .child(plain(
                                cx.text(&format!("flows.datasync.mode.{}", one.access_mode)),
                            ))
                            .when(!one.enabled, |line| {
                                let words = cx.text("flows.datasync.disabled");
                                line.child(chip(
                                    words,
                                    paint.error_container,
                                    paint.on_error_container,
                                ))
                            }),
                    )
                    .child(small(one.address.clone().into()))
                    .children(used)
                    .children(
                        one.disabled_reason
                            .clone()
                            .map(|reason| small(reason.into())),
                    )
                    .children(said),
            )
            .when(allowed && one.enabled, |line| {
                line.child(
                    Button::new(id("test"))
                        .outline()
                        .loading(busy)
                        .label(cx.text("flows.datasync.test"))
                        .on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.test(of.clone(), window, cx)
                            }),
                        )
                        .named(format!("test {}", one.name)),
                )
                .child(
                    Button::new(id("edit"))
                        .outline()
                        .label(cx.text("flows.connections.edit"))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.edit(&edited, window, cx)),
                        )
                        .named(format!("edit {}", one.name)),
                )
            })
            .child(
                Button::new(id("delete"))
                    .ghost()
                    .label(cx.text("flows.datasync.remove"))
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.remove(&removed, window, cx)),
                    )
                    .named(format!("delete {}", one.name)),
            )
            .named(format!("data {}", one.name))
    }
}

impl Render for Data {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let allowed = self.policy.as_ref().is_some_and(|policy| policy.allowed);
        let rule = self.policy.as_ref().map(|policy| {
            if !policy.allowed {
                return cx.text("flows.datasync.personal.policyBlocked");
            }
            let outbound = cx.text(&format!(
                "flows.datasync.outbound.{}",
                policy.outbound_write_policy
            ));
            cx.text_with(
                "flows.datasync.personal.policyAllowed",
                &[("outbound", outbound.into())],
            )
        });
        let list = match &self.list {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(list) if list.is_empty() => {
                quiet(cx.text("flows.datasync.personal.empty"), cx).into_any_element()
            }
            Loaded::Ready(list) => {
                let list = list.clone();
                let lines: Vec<_> = list.iter().map(|one| self.line(one, allowed, cx)).collect();
                column().children(lines).into_any_element()
            }
        };
        card(cx)
            .p(px(16.))
            .gap(px(10.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .child(cx.text("flows.datasync.personal.title")),
            )
            .child(quiet(cx.text("flows.datasync.personal.lead"), cx))
            .children(rule.map(|rule| quiet(rule, cx).text_size(px(13.))))
            .child(list)
            .when(allowed, |card| {
                card.child(
                    row().child(
                        Button::new("add-data")
                            .outline()
                            .icon(symbol("add"))
                            .label(cx.text("flows.datasync.personal.add"))
                            .on_click(cx.listener(|_, _, window, cx| {
                                let this = cx.entity();
                                add(
                                    false,
                                    false,
                                    move |_, _, cx| this.update(cx, |this, cx| this.read(cx)),
                                    window,
                                    cx,
                                );
                            }))
                            .named("add-data"),
                    ),
                )
            })
    }
}

type Made = Box<dyn Fn(String, &mut Window, &mut gpui::App)>;

/// Where a connection leads: its kind, and the fields that kind has. The page's `useDataTarget`.
struct Target {
    kind: &'static str,
    write: bool,
    sql_only: bool,
    auth: &'static str,
    tls: bool,
    fields: Vec<(&'static str, Entity<InputState>)>,
    name: Entity<InputState>,
    busy: bool,
    problem: Option<SharedString>,
    made: Made,
}

const KINDS: [&str; 7] = [
    "postgres",
    "http",
    "mysql",
    "oracle",
    "clickhouse",
    "databricks",
    "snowflake",
];

/// Whether a database is reached over HTTPS and only read.
fn is_service(kind: &str) -> bool {
    matches!(kind, "oracle" | "clickhouse" | "databricks" | "snowflake")
}

/// Asks for a new connection of the person's own; `made` gets its id.
pub fn add(
    write: bool,
    sql_only: bool,
    made: impl Fn(String, &mut Window, &mut gpui::App) + 'static,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let form = cx.new(|cx| {
        let name = cx.new(|cx| InputState::new(window, cx));
        let mut form = Target {
            kind: "http",
            write,
            sql_only,
            auth: "none",
            tls: false,
            fields: vec![],
            name,
            busy: false,
            problem: None,
            made: Box::new(made),
        };
        form.turn(if sql_only { "postgres" } else { "http" }, window, cx);
        form
    });
    let shown = form.clone();
    Ask::new(
        cx.text("flows.datasync.personal.add"),
        cx.text("flows.connectors.add"),
    )
    .width(560.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
            false
        },
        window,
        cx,
    );
}

impl Target {
    /// Another kind begins with empty fields: what one service took is nothing for the next.
    fn turn(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        (self.kind, self.auth, self.tls) = (kind, "none", false);
        let names = [
            "address",
            "host",
            "port",
            "database",
            "schema",
            "warehouse",
            "user",
            "authHeader",
            "username",
            "secret",
        ];
        self.fields = names
            .into_iter()
            .map(|name| {
                let begin = match name {
                    "port" if kind == "mysql" => "3306",
                    "port" => "5432",
                    "authHeader" => "X-API-Key",
                    _ => "",
                };
                let hidden = name == "secret";
                let input = cx.new(|cx| {
                    InputState::new(window, cx)
                        .default_value(begin)
                        .masked(hidden)
                });
                (name, input)
            })
            .collect();
        cx.notify();
    }
    fn value(&self, name: &str, cx: &gpui::App) -> String {
        let field = self.fields.iter().find(|(field, _)| *field == name);
        field
            .map(|(_, input)| input.read(cx).value().trim().to_owned())
            .unwrap_or_default()
    }
    fn is_native(&self) -> bool {
        matches!(self.kind, "postgres" | "mysql")
    }
    fn is_cloud(&self) -> bool {
        matches!(self.kind, "databricks" | "snowflake")
    }

    /// What is sent, once everything the kind needs is there.
    fn target(&self, cx: &gpui::App) -> Option<Value> {
        let get = |name| self.value(name, cx);
        let secret = get("secret");
        let mut config = json!({});
        let mut address = get("address");
        if self.is_native() {
            let port: u16 = get("port").parse().ok().filter(|port| *port > 0)?;
            let (host, database) = (get("host"), get("database"));
            if host.is_empty() || database.is_empty() {
                return None;
            }
            address = format!("{host}:{port}/{database}");
            config["host"] = host.into();
            config["port"] = port.into();
            config["ssl"] = (self.kind == "mysql" || self.tls).into();
        } else if self.kind == "http" {
            config["authKind"] = self.auth.into();
            match self.auth {
                "header" => config["headerName"] = get("authHeader").into(),
                "basic" => config["username"] = get("username").into(),
                _ => {}
            }
            let lacks_name = self.auth == "basic" && get("username").is_empty();
            if self.auth != "none" && secret.is_empty() || lacks_name {
                return None;
            }
        }
        if self.is_native() || is_service(self.kind) {
            for name in ["database", "warehouse", "schema", "user"] {
                let value = get(name);
                if !value.is_empty() {
                    config[name] = value.into();
                }
            }
        }
        let needs = if self.is_cloud() { "warehouse" } else { "user" };
        let strict = is_service(self.kind) || self.kind == "mysql";
        let lacks = secret.is_empty() && self.kind != "clickhouse" || config.get(needs).is_none();
        if address.is_empty() || strict && lacks {
            return None;
        }
        let mut target = json!({ "kind": self.kind, "address": address, "config": config });
        if !secret.is_empty() {
            target["secret"] = secret.into();
        }
        Some(target)
    }
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        let Some(mut input) = self.target(cx).filter(|_| !name.is_empty() && !self.busy) else {
            return;
        };
        input["layer"] = "personal".into();
        input["name"] = name.into();
        input["accessMode"] = if self.write {
            "read_write"
        } else {
            "read_only"
        }
        .into();
        self.busy = true;
        self.problem = None;
        cx.call_in::<crate::flow::Plain<DataconnectionCreate>>(
            window,
            input,
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(made) => {
                        window.close_dialog(cx);
                        let id = made["id"].as_str().unwrap_or_default().to_owned();
                        (this.made)(id, window, cx);
                    }
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    fn part(&self, name: &str, label: &str, cx: &Context<Self>) -> Div {
        let input = self.fields.iter().find(|(field, _)| *field == name);
        field(
            cx.text(label),
            div().children(input.map(|(name, input)| typed(&format!("data-{name}"), input))),
            cx,
        )
        .flex_1()
    }
}

impl Render for Target {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let kinds = KINDS.into_iter().filter(|kind| {
            (!self.sql_only || *kind != "http") && (!self.write || !is_service(kind))
        });
        let kinds = kinds
            .map(|kind| (kind, cx.text(&format!("flows.datasync.kind.{kind}"))))
            .collect();
        let this = cx.entity();
        let lead = if self.write {
            "flows.hub.personalWrite"
        } else {
            "flows.datasync.personal.addLead"
        };
        let pair = || row().items_start().gap(px(12.));
        let mut form = column()
            .gap(px(12.))
            .child(quiet(cx.text(lead), cx))
            .child(field(
                cx.text("flows.mine.name"),
                typed("data-name", &self.name),
                cx,
            ))
            .child(field(
                cx.text("flows.datasync.kindLabel"),
                row().child(choice_button("data-kind", &self.kind, kinds, {
                    let this = this.clone();
                    move |kind, window, cx| this.update(cx, |form, cx| form.turn(kind, window, cx))
                })),
                cx,
            ));
        form = if self.is_native() {
            form.child(
                pair()
                    .child(self.part("host", "flows.datasync.pgHost", cx))
                    .child(self.part("port", "flows.datasync.pgPort", cx)),
            )
        } else {
            form.child(self.part("address", "flows.datasync.baseUrl", cx))
        };
        if is_service(self.kind) {
            form = form.child(
                quiet(cx.text(&format!("flows.hub.hint.{}", self.kind)), cx).text_size(px(12.)),
            );
        }
        if self.is_native() || is_service(self.kind) {
            let database = if self.kind == "databricks" {
                "flows.hub.catalog"
            } else {
                "flows.datasync.pgDatabase"
            };
            let warehouse = if self.kind == "databricks" {
                "flows.hub.warehouseId"
            } else {
                "flows.hub.warehouse"
            };
            form = form.child(
                pair()
                    .when(self.kind != "oracle", |line| {
                        line.child(self.part("database", database, cx))
                    })
                    .when(!self.is_cloud(), |line| {
                        line.child(self.part("user", "flows.datasync.pgUser", cx))
                    }),
            );
            if self.is_cloud() {
                form = form.child(
                    pair()
                        .child(self.part("schema", "flows.hub.schema", cx))
                        .child(self.part("warehouse", warehouse, cx)),
                );
            }
        }
        if self.kind == "mysql" {
            form = form.child(quiet(cx.text("flows.hub.mysqlTls"), cx));
        }
        if self.kind == "postgres" {
            form = form.child(
                Switch::new("tls")
                    .label(cx.text("flows.hub.tls"))
                    .checked(self.tls)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.tls = *on;
                        cx.notify();
                    })),
            );
        }
        if self.kind == "http" {
            let ways = ["none", "bearer", "basic", "header"];
            let ways = ways.map(|way| (way, cx.text(&format!("flows.hub.auth.{way}"))));
            form = form.child(field(
                cx.text("flows.datasync.authScheme"),
                row().child(choice_button(
                    "data-auth",
                    &self.auth,
                    ways.into(),
                    move |way, _, cx| {
                        this.update(cx, |form, cx| {
                            form.auth = way;
                            cx.notify();
                        });
                    },
                )),
                cx,
            ));
            form = match self.auth {
                "header" => form.child(self.part("authHeader", "flows.datasync.authHeader", cx)),
                "basic" => form.child(self.part("username", "flows.datasync.pgUser", cx)),
                _ => form,
            };
        }
        let secret = match (self.kind, self.auth) {
            ("http", "none") => None,
            ("http", "bearer") => Some("flows.hub.token"),
            ("http", "header") => Some("flows.hub.key"),
            ("postgres" | "clickhouse", _) => Some("flows.hub.optionalPassword"),
            _ if self.is_cloud() => Some("flows.hub.token"),
            _ => Some("flows.hub.password"),
        };
        form.children(secret.map(|label| self.part("secret", label, cx)))
            .child(quiet(cx.text("flows.datasync.secretHint"), cx).text_size(px(12.)))
            .children(self.problem.clone().map(|problem| {
                div()
                    .text_color(paint.error)
                    .child(problem)
                    .named("problem")
            }))
    }
}

//! Connections, Data: the databases and services flows and people read from, the nodes that are published of them for
//! everyone who builds a flow, and the connections people made themselves.

use super::nodes;
use crate::common::*;
use ows_api::{
    automation::{
        DataconnectionAdminCreate, DataconnectionAdminCreateInput, DataconnectionAdminDelete,
        DataconnectionAdminDeleteInput, DataconnectionAdminUpdate, DataconnectionAdminUpdateInput,
        DataconnectionList, DataconnectionListInput, DataconnectionPersonalDisable,
        DataconnectionPersonalDisableInput, DataconnectionPersonalList,
        DataconnectionPersonalListInput, DataconnectionTest, DataconnectionTestInput, RunsPrune,
        RunsPruneInput,
        dataconnection_create::{AllowedRunWindow as Hours, Config},
        dataconnection_list::Connection as Source,
        datanode_admin_list::Node,
    },
    drive::{LabelDefinitionList, LabelDefinitionListInput},
};

type Page = Board<Data>;
/// What a connection reads from. The services answer to SQL over HTTPS, and can only be read.
const KINDS: [&str; 8] = [
    "sqlite",
    "postgres",
    "http",
    "mysql",
    "oracle",
    "clickhouse",
    "databricks",
    "snowflake",
];
const SERVICES: &[&str] = &["oracle", "clickhouse", "databricks", "snowflake"];

pub struct Data {
    list: Entity<Records<Source>>,
    nodes: Entity<Records<Node>>,
    theirs: Entity<Records<Source>>,
}
pub struct Read {
    pub(super) sources: Vec<Source>,
    pub(super) labels: Vec<Choice>,
}

fn sources(api: &Api) -> Answer<Vec<Source>> {
    Ok(api
        .call::<DataconnectionList>(&DataconnectionListInput::default())?
        .connections)
}
fn kind(source: &Source, cx: &App) -> SharedString {
    let kind = cx.text(&format!("admin.flows.datasync.kind.{}", source.kind));
    let mode = cx.text(&format!("admin.flows.datasync.mode.{}", source.access_mode));
    format!("{kind} \u{b7} {mode}").into()
}
pub fn enabled(on: bool, cx: &App) -> AnyElement {
    let (words, tone) = if on {
        ("admin.flows.datasync.enabled", Tone::Good)
    } else {
        ("admin.flows.datasync.disabled", Tone::Plain)
    };
    chip_in(cx.text(words), tone, cx).into_any_element()
}
fn limits(source: &Source, cx: &App) -> SharedString {
    let most = source.max_concurrent_queries.to_string();
    let mut limits = vec![with(
        "admin.flows.datasync.concurrencySummary",
        "max",
        most,
        cx,
    )];
    if let Some(hours) = &source.allowed_run_window {
        let given = [
            ("start", hours.start_hour.to_string().into()),
            ("end", hours.end_hour.to_string().into()),
            ("tz", hours.timezone.clone().into()),
        ];
        limits.push(cx.text_with("admin.flows.datasync.windowSummary", &given));
    }
    if source.allow_adhoc_sql {
        limits.push(cx.text("admin.flows.datasync.adhocEnabled"));
    }
    limits.join(" \u{b7} ").into()
}
/// Turns a connection off for everyone who reads through it, after asking, or on again.
fn turn(board: &mut Page, source: Source, window: &mut Window, cx: &mut Context<Page>) {
    let input = DataconnectionAdminUpdateInput {
        id: source.id,
        enabled: Some(!source.enabled),
        ..Default::default()
    };
    let work = move |api: &Api| api.call::<DataconnectionAdminUpdate>(&input);
    if !source.enabled {
        return board.act("admin.data.on", window, cx, work);
    }
    let words = (
        with("admin.connectors.offTitle", "name", source.name, cx),
        cx.text("admin.data.offLead"),
        cx.text("admin.flows.connectors.turnOff"),
    );
    board.sure(words, true, "admin.data.off", window, cx, work);
}
fn list_of_sources(window: &mut Window, cx: &mut Context<Board<Data>>) -> Entity<Records<Source>> {
    let test = on_one(cx, |board: &mut Page, source: Source, window, cx| {
        let input = DataconnectionTestInput { id: source.id };
        let work = move |api: &Api| api.call::<DataconnectionTest>(&input);
        board.act_then(window, cx, work, |board, answer, window, cx| {
            let said = if answer.ok && answer.message.is_empty() {
                cx.text("admin.flows.connections.working")
            } else {
                answer.message.into()
            };
            toast(said, window, cx);
            board.touched(cx);
        });
    });
    let (change, opened) = (on_one(cx, edit_one), on(cx, edit_one));
    let power = on_one(cx, turn);
    let delete = on_one(cx, |board: &mut Page, source: Source, window, cx| {
        let words = (
            with("admin.data.deleteTitle", "name", source.name, cx),
            cx.text("admin.data.deleteLead"),
            cx.text("admin.data.delete"),
        );
        let input = DataconnectionAdminDeleteInput { id: source.id };
        board.sure(words, true, "admin.data.deleted", window, cx, move |api| {
            api.call::<DataconnectionAdminDelete>(&input)
        });
    });
    cx.new(|cx| {
        Records::<Source>::new(
            |source| source.id.clone(),
            |api, _| Ok(sources(api)?.into()),
            window,
            cx,
        )
        .column("admin.flows.mine.name", |source, _| {
            source.name.clone().into()
        })
        .drawn(|source, cx| two(source.name.clone(), source.address.clone(), cx))
        .column("admin.flows.datasync.layer", |source, cx| {
            let layer = cx.text(&format!("admin.flows.datasync.layer.{}", source.layer));
            match &source.department_name {
                Some(name) => format!("{layer} \u{b7} {name}").into(),
                None => layer,
            }
        })
        .wide(170.)
        .column("admin.flows.datasync.kindLabel", kind)
        .wide(190.)
        .column("admin.flows.datasync.limits", limits)
        .column("admin.flows.connectors.state", |source, cx| {
            cx.text(if source.enabled {
                "admin.flows.datasync.enabled"
            } else {
                "admin.flows.datasync.disabled"
            })
        })
        .drawn(|source, cx| enabled(source.enabled, cx))
        .wide(110.)
        .searched("ui.search", window, cx)
        .opens(move |source, window, cx| opened(source.clone(), window, cx))
        .act("test", "sync", "admin.flows.datasync.test", test)
        .act("edit", "edit", "admin.flows.connections.edit", change)
        .act("turn", "power_settings_new", "admin.connectors.turn", power)
        .act("delete", "delete", "admin.data.delete", delete)
        .says("database", "admin.flows.datasync.emptyConnections", None)
    })
}
fn list_of_theirs(window: &mut Window, cx: &mut Context<Board<Data>>) -> Entity<Records<Source>> {
    let stop = on_one(cx, |board: &mut Page, source: Source, window, cx| {
        let form = Form::new(window, cx, |form| {
            form.note("admin.data.stopLead")
                .line("reason", "admin.flows.admin.reason", "");
        });
        let title = with("admin.connectors.offTitle", "name", source.name, cx);
        let ask = Ask {
            danger: true,
            ..Ask::new(title, cx.text("admin.flows.datasync.killSwitch"))
        };
        let id = source.id;
        board.ask(
            ask,
            form,
            "admin.data.off",
            window,
            cx,
            move |api, given| {
                api.call::<DataconnectionPersonalDisable>(&DataconnectionPersonalDisableInput {
                    id: id.clone(),
                    enabled: Some(false),
                    reason: given.some("reason"),
                })
            },
        );
    });
    cx.new(|cx| {
        Records::<Source>::new(
            |source| source.id.clone(),
            |api, _| {
                let input = DataconnectionPersonalListInput::default();
                let answer = api.call::<DataconnectionPersonalList>(&input);
                Ok(super::services::or_none(answer)?.connections.into())
            },
            window,
            cx,
        )
        .column("admin.flows.datasync.owner", |source, _| {
            source.owner_name.clone().unwrap_or_default().into()
        })
        .wide(170.)
        .column("admin.flows.mine.name", |source, _| {
            source.name.clone().into()
        })
        .drawn(|source, cx| two(source.name.clone(), source.address.clone(), cx))
        .column("admin.flows.datasync.kindLabel", kind)
        .wide(190.)
        .column("admin.flows.datasync.usage", |source, cx| {
            let Some(at) = source.last_used_at else {
                return cx.text("admin.flows.connectors.notUsed");
            };
            let given = [
                ("when", when(Some(at), cx).to_string().into()),
                ("count", source.run_count.to_string().into()),
            ];
            cx.text_with("admin.flows.datasync.lastUsed", &given)
        })
        .column("admin.flows.connectors.state", |_, _| {
            SharedString::default()
        })
        .drawn(|source, cx| enabled(source.enabled, cx))
        .wide(110.)
        .searched("ui.search", window, cx)
        .act("stop", "block", "admin.flows.datasync.killSwitch", stop)
        .may(|source, _| source.enabled)
        .says(
            "database",
            "admin.flows.datasync.personalOversightEmpty",
            None,
        )
    })
}
impl Made for Data {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            list: list_of_sources(window, cx),
            nodes: nodes::list(window, cx),
            theirs: list_of_theirs(window, cx),
        }
    }
}
impl Sheet for Data {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["automation."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            let labels = LabelDefinitionListInput {
                include_archived: Some(false),
            };
            let labels = api.call::<LabelDefinitionList>(&labels);
            let labels = super::services::or_none(labels)?.into_iter();
            Ok(Read {
                sources: sources(api)?,
                labels: labels
                    .map(|label| Choice::from((label.id, label.name)))
                    .collect(),
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.automation.datasync")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("sources", "admin.flows.datasync.tab.connections"),
            ("nodes", "admin.flows.datasync.tab.nodes"),
            ("personal", "admin.flows.datasync.tab.personal"),
        ]
    }
    fn actions(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
        match board.tab() {
            "nodes" if read.sources.is_empty() => vec![],
            "nodes" => {
                let label = "admin.flows.datasync.publishNode";
                vec![first("publish", label, cx, |board, window, cx| {
                    nodes::publish(board, None, window, cx);
                })]
            }
            "personal" => {
                let label = "admin.flows.datasync.pruneNow";
                vec![also("prune", label, cx, prune)]
            }
            _ => {
                let label = "admin.flows.datasync.addConnection";
                vec![first("add", label, cx, |board, window, cx| {
                    edit(board, None, window, cx);
                })]
            }
        }
    }
    fn draw(board: &Page, _: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        match board.tab() {
            "nodes" => filling(
                vec![lead("admin.flows.datasync.nodesLead", cx)],
                board.sheet.nodes.clone(),
            ),
            "personal" => filling(
                vec![lead("admin.flows.datasync.personalOversightLead", cx)],
                board.sheet.theirs.clone(),
            ),
            _ => filling(
                vec![lead("admin.flows.datasync.readReplicaHint", cx)],
                board.sheet.list.clone(),
            ),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
        self.nodes.update(cx, |list, cx| list.again(cx));
        self.theirs.update(cx, |list, cx| list.again(cx));
    }
}
/// Takes away what is kept of runs longer than the workspace keeps it, which it does by itself every night too.
fn prune(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let words = (
        cx.text("admin.flows.datasync.pruneNow"),
        cx.text("admin.data.pruneLead"),
        cx.text("admin.data.prune"),
    );
    board.sure(words, true, "admin.data.pruned", window, cx, |api| {
        api.call::<RunsPrune>(&RunsPruneInput::default())
    });
}

/// The fields of what a connection reads from, by its kind. A change keeps the kind.
fn target(form: &mut Making, now: Option<&Source>) {
    const NATIVE: &[&str] = &["postgres", "mysql"];
    const CLOUD: &[&str] = &["databricks", "snowflake"];
    let config = now.map(|source| source.config.clone()).unwrap_or_default();
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let address = now.map(|source| source.address.clone()).unwrap_or_default();
    let auth = config.auth_kind.clone().unwrap_or_else(|| "none".into());
    let ways = ["none", "bearer", "basic", "header"];
    let ways = ways.map(|way| {
        let id = format!("admin.flows.hub.auth.{way}");
        Choice::from((way, form.app().text(&id)))
    });
    form.line("path", "admin.flows.datasync.sqlitePath", &address)
        .needed()
        .hint("/path/to/database.db")
        .when("kind", &["sqlite"])
        .line("host", "admin.flows.datasync.pgHost", &text(&config.host))
        .needed()
        .when("kind", NATIVE)
        .number("port", "admin.flows.datasync.pgPort", config.port)
        .help("admin.data.portHelp")
        .when("kind", NATIVE)
        .line("address", "admin.flows.datasync.baseUrl", &address)
        .needed()
        .hint("https://api.example.com")
        .when(
            "kind",
            &["http", "oracle", "clickhouse", "databricks", "snowflake"],
        )
        .line(
            "database",
            "admin.flows.datasync.pgDatabase",
            &text(&config.database),
        )
        .when(
            "kind",
            &["postgres", "mysql", "clickhouse", "databricks", "snowflake"],
        )
        .line("schema", "admin.flows.hub.schema", &text(&config.schema))
        .when("kind", CLOUD)
        .line(
            "warehouse",
            "admin.flows.hub.warehouse",
            &text(&config.warehouse),
        )
        .needed()
        .when("kind", CLOUD)
        .line("user", "admin.flows.datasync.pgUser", &text(&config.user))
        .when("kind", &["postgres", "mysql", "oracle", "clickhouse"])
        .yes("tls", "admin.flows.hub.tls", config.ssl == Some(true))
        .when("kind", &["postgres"])
        .one(
            "auth",
            "admin.flows.datasync.authScheme",
            &auth,
            ways.into(),
        )
        .when("kind", &["http"])
        .line(
            "header",
            "admin.flows.datasync.authHeader",
            &text(&config.header_name),
        )
        .hint("X-API-Key")
        .when("auth", &["header"])
        .line("name-there", "admin.data.httpUser", &text(&config.username))
        .when("auth", &["basic"])
        .secret("secret", "admin.data.secret")
        .help("admin.data.secretHelp")
        .when(
            "kind",
            &[
                "postgres",
                "http",
                "mysql",
                "oracle",
                "clickhouse",
                "databricks",
                "snowflake",
            ],
        );
}
/// Where a connection leads and how it signs in, of what the form holds.
fn read_target(given: &Given, kind: &str) -> (String, Config) {
    let mut config = Config::default();
    let address = match kind {
        "sqlite" => {
            config.sqlite_path = given.some("path");
            given.text("path")
        }
        "postgres" | "mysql" => {
            let usual = if kind == "mysql" { 3306 } else { 5432 };
            let port = given.whole("port").unwrap_or(usual);
            let (host, database) = (given.text("host"), given.text("database"));
            let address = format!("{host}:{port}/{database}");
            config.host = Some(host);
            config.port = Some(port);
            // MySQL is spoken to over TLS alone.
            config.ssl = Some(kind == "mysql" || given.yes("tls"));
            address
        }
        _ => given.text("address"),
    };
    if kind == "http" {
        let auth = given.text("auth");
        let header = || given.some("header").unwrap_or_else(|| "X-API-Key".into());
        config.header_name = (auth == "header").then(header);
        config.username = given.some("name-there").filter(|_| auth == "basic");
        config.auth_kind = Some(auth);
        return (address, config);
    }
    if kind != "sqlite" {
        config.database = given.some("database");
        config.schema = given.some("schema");
        config.warehouse = given.some("warehouse");
        config.user = given.some("user");
    }
    (address, config)
}
fn edit_one(board: &mut Page, source: Source, window: &mut Window, cx: &mut Context<Page>) {
    edit(board, Some(source), window, cx);
}
fn edit(board: &mut Page, now: Option<Source>, window: &mut Window, cx: &mut Context<Page>) {
    let whole = Known::may("automation.connections.manage", cx);
    let kinds = choices("admin.flows.datasync.kind.", KINDS, cx);
    let mut layers = choices(
        "admin.flows.datasync.layer.",
        ["organization", "department"],
        cx,
    );
    layers.retain(|layer| whole || layer.value == "department");
    let departments = Known::of(cx).departments.clone();
    let modes = choices(
        "admin.flows.datasync.mode.",
        ["read_only", "read_write"],
        cx,
    );
    let hours = now
        .as_ref()
        .and_then(|source| source.allowed_run_window.clone());
    let zone = cx.clock().zone.iana_name().unwrap_or("UTC").to_owned();
    let form = Form::new(window, cx, |form| {
        let is_new = now.is_none();
        let kind = now
            .as_ref()
            .map_or("postgres", |source| source.kind.as_str());
        let of = |read: fn(&Source) -> String| now.as_ref().map(read).unwrap_or_default();
        if is_new {
            form.one(
                "layer",
                "admin.flows.datasync.layer",
                &layers[0].value.clone(),
                layers,
            )
            .pick(
                "department",
                "admin.flows.datasync.department",
                "",
                departments,
            )
            .needed()
            .when("layer", &["department"])
            .pick("kind", "admin.flows.datasync.kindLabel", kind, kinds);
        } else {
            // The kind stays, and the fields below ask for what belongs to it.
            let only = kinds.into_iter().filter(|one| one.value == kind).collect();
            form.one("kind", "admin.flows.datasync.kindLabel", kind, only);
        }
        form.line(
            "name",
            "admin.flows.mine.name",
            &of(|source| source.name.clone()),
        )
        .needed()
        .line(
            "about",
            "admin.flows.connectors.description",
            &of(|source| source.description.clone()),
        );
        target(form, now.as_ref());
        let mode = now
            .as_ref()
            .map_or("read_only", |source| source.access_mode.as_str());
        let most = now
            .as_ref()
            .map_or(5, |source| source.max_concurrent_queries);
        form.heading("admin.flows.datasync.limits")
            .one("mode", "admin.flows.datasync.modeLabel", mode, modes)
            .when("kind", &["sqlite", "postgres", "http", "mysql"])
            .number(
                "most",
                "admin.flows.datasync.maxConcurrentQueries",
                Some(most),
            )
            .yes(
                "window",
                "admin.flows.datasync.enableRunWindow",
                hours.is_some(),
            )
            .number(
                "start",
                "admin.flows.datasync.startHour",
                Some(hours.as_ref().map_or(0, |hours| hours.start_hour)),
            )
            .when("window", &["true"])
            .number(
                "end",
                "admin.flows.datasync.endHour",
                Some(hours.as_ref().map_or(23, |hours| hours.end_hour)),
            )
            .when("window", &["true"])
            .line(
                "zone",
                "admin.flows.datasync.timezone",
                hours.as_ref().map_or(&zone, |hours| &hours.timezone),
            )
            .when("window", &["true"])
            .yes(
                "adhoc",
                "admin.flows.datasync.allowAdhocSql",
                now.as_ref().is_some_and(|source| source.allow_adhoc_sql),
            );
    });
    let ask = match &now {
        Some(source) => {
            let name = source.name.clone();
            let title = with("admin.flows.connections.editTitle", "name", name, cx);
            Ask::new(title, cx.text("ui.save"))
        }
        None => asking(
            "admin.flows.datasync.addConnection",
            "admin.flows.connectors.add",
            cx,
        ),
    };
    let of = now
        .as_ref()
        .map(|source| (source.id.clone(), source.version));
    board.ask(
        ask.width(580.),
        form,
        "ui.saved",
        window,
        cx,
        move |api, given| {
            let kind = given.text("kind");
            let (address, config) = read_target(given, &kind);
            let mode = if SERVICES.contains(&kind.as_str()) {
                "read_only".into()
            } else {
                given.text("mode")
            };
            let hours = given.yes("window").then(|| Hours {
                start_hour: given.whole("start").unwrap_or(0).clamp(0, 23),
                end_hour: given.whole("end").unwrap_or(23).clamp(0, 24),
                timezone: given.some("zone").unwrap_or_else(|| "UTC".into()),
                days_of_week: None,
            });
            let most = given.whole("most").map(|most| most.clamp(1, 100));
            if let Some((id, version)) = of.clone() {
                api.call::<DataconnectionAdminUpdate>(&DataconnectionAdminUpdateInput {
                    id,
                    expected_version: Some(version),
                    name: given.some("name"),
                    description: Some(given.text("about")),
                    address: Some(address),
                    config: Some(config),
                    secret: given.some("secret").map(Some),
                    access_mode: Some(mode),
                    allow_adhoc_sql: Some(given.yes("adhoc")),
                    max_concurrent_queries: most,
                    allowed_run_window: Some(hours),
                    ..Default::default()
                })?;
                return Ok(());
            }
            let layer = given.text("layer");
            api.call::<DataconnectionAdminCreate>(&DataconnectionAdminCreateInput {
                department_id: given.some("department").filter(|_| layer == "department"),
                layer,
                name: given.text("name"),
                description: given.some("about"),
                allow_adhoc_sql: Some(kind != "http" && given.yes("adhoc")),
                kind,
                address,
                config: Some(config),
                secret: given.some("secret"),
                access_mode: Some(mode),
                max_concurrent_queries: most,
                allowed_run_window: hours,
            })?;
            Ok(())
        },
    );
}

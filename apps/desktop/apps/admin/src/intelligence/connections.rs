//! AI models, Connections: the providers, relays and own servers whose models the workspace may call.

use super::page::{Intelligence, Read};
use crate::common::*;
use ows_api::models::{
    ConnectionCreate, ConnectionCreateInput, ConnectionRemove, ConnectionRemoveInput,
    ConnectionTest, ConnectionTestInput, ConnectionUpdate, ConnectionUpdateInput,
    connection_create::Limits, connection_list::Connection, preset_list::Preset,
};

type Page = Board<Intelligence>;
const SAVED: &str = "ui.saved";

/// A preset in the reader's language where the texts have it, or the server's words.
fn preset_text(preset: &Preset, part: &str, server: &str, cx: &App) -> SharedString {
    let key = format!("admin.models.preset.{}.{part}", preset.id);
    let words = cx.text(&key);
    if words == key {
        server.to_owned().into()
    } else {
        words
    }
}
fn preset_name(preset: &Preset, cx: &App) -> SharedString {
    preset_text(preset, "name", &preset.name, cx)
}
/// How the server reaches a provider: by itself, or through a proxy that was set up on it.
fn route_name(route: &str, cx: &App) -> SharedString {
    match route {
        "default" => cx.text("admin.models.network.default"),
        "direct" => cx.text("admin.models.network.direct"),
        "macos" => cx.text("admin.models.network.macos"),
        "system" => cx.text("admin.models.network.system"),
        name => with("admin.models.network.profile", "name", name, cx),
    }
}
fn routes(presets: &[Preset], cx: &App) -> Vec<Choice> {
    let mut routes = vec!["default".to_owned(), "direct".to_owned()];
    for route in presets
        .iter()
        .flat_map(|preset| preset.routes.iter().flatten())
    {
        if !routes.contains(route) {
            routes.push(route.clone());
        }
    }
    let routes = routes.into_iter().map(|route| {
        let name = route_name(&route, cx);
        Choice::from((route, name))
    });
    routes.collect()
}

pub fn add(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let presets = read.presets.iter().map(|preset| {
        let about = preset_text(preset, "description", &preset.description, cx);
        Choice::from((preset.id.clone(), preset_name(preset, cx))).with(about)
    });
    let presets: Vec<_> = presets.collect();
    let first = presets
        .first()
        .map(|preset| preset.value.clone())
        .unwrap_or_default();
    let routes = routes(&read.presets, cx);
    let form = Form::new(window, cx, |form| {
        form.pick("preset", "admin.models.connections.kind", &first, presets)
            .needed()
            .secret("key", "admin.models.connections.key")
            .help("admin.models.connections.keyHint")
            .heading("admin.models.connections.advanced")
            .line("name", "admin.models.name", "")
            .line("address", "admin.models.connections.address", "")
            .hint("https://models.example.com/v1")
            .help("admin.intelligence.addressHelp")
            .lines("models", "admin.models.connections.models", "")
            .help("admin.models.connections.modelsHint")
            .one("route", "admin.models.network.label", "default", routes)
            .help("admin.models.network.help")
            .line("region", "admin.models.connections.region", "")
            .yes("own", "admin.models.connections.private", false);
    });
    let ask = asking(
        "admin.models.connections.add",
        "admin.models.connections.addAction",
        cx,
    );
    board.ask_then(
        ask.width(580.),
        form,
        window,
        cx,
        |api, given| {
            let models = Some(given.apart("models")).filter(|models| !models.is_empty());
            api.call::<ConnectionCreate>(&ConnectionCreateInput {
                preset: given.text("preset"),
                name: given.some("name"),
                address: given.some("address"),
                key: given.some("key"),
                region: given.some("region"),
                private: Some(given.yes("own")),
                route: given.some("route"),
                limits: None,
                models,
            })
        },
        // Whether it answers is the first thing to know of it.
        |board, connection, window, cx| test(board, &connection.id, window, cx),
    );
}
fn test(board: &mut Page, id: &str, window: &mut Window, cx: &mut Context<Page>) {
    let input = ConnectionTestInput { id: id.to_owned() };
    let work = move |api: &Api| api.call::<ConnectionTest>(&input);
    board.act_then(window, cx, work, |board, answer, window, cx| {
        let words = if answer.ok {
            let count = answer.models.unwrap_or(answer.connection.models);
            counted(
                "admin.models.connections.working",
                count.max(0) as usize,
                cx,
            )
        } else {
            let failing = cx.text("admin.models.connections.failing");
            match answer.message {
                Some(why) => format!("{failing}: {why}").into(),
                None => failing,
            }
        };
        toast(words, window, cx);
        board.touched(cx);
    });
}
fn edit(board: &mut Page, connection: &Connection, window: &mut Window, cx: &mut Context<Page>) {
    let presets = board.read.ready().map(|read| read.presets.clone());
    let routes = routes(&presets.unwrap_or_default(), cx);
    let now = connection.clone();
    let key = if now.key_set {
        "admin.models.connections.keyKept"
    } else {
        "admin.models.connections.keyNotSet"
    };
    let route = now.route.clone().unwrap_or_else(|| "default".into());
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.models.name", &now.name)
            .needed()
            .line(
                "address",
                "admin.models.connections.address",
                now.address.as_deref().unwrap_or_default(),
            )
            .secret("key", "admin.models.connections.newKey")
            .help(key)
            .one("route", "admin.models.network.label", &route, routes)
            .line(
                "region",
                "admin.models.connections.region",
                now.region.as_deref().unwrap_or_default(),
            )
            .number(
                "concurrency",
                "admin.models.connections.concurrency",
                Some(now.limits.concurrency),
            )
            .number(
                "minute",
                "admin.models.connections.perMinute",
                now.limits.requests_per_minute,
            )
            .number(
                "seconds",
                "admin.models.connections.timeout",
                Some(now.limits.timeout_ms / 1000),
            )
            .yes("own", "admin.models.connections.private", now.private)
            .yes("on", "admin.models.connections.enabled", now.enabled);
    });
    let title = with(
        "admin.models.connections.editTitle",
        "name",
        now.name.clone(),
        cx,
    );
    let ask = Ask::new(title, cx.text("admin.models.save")).width(580.);
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        api.call::<ConnectionUpdate>(&ConnectionUpdateInput {
            id: now.id.clone(),
            expected_version: now.version,
            name: given.some("name"),
            address: Some(given.some("address")),
            key: given.some("key").map(Some),
            region: Some(given.some("region")),
            private: Some(given.yes("own")),
            route: given.some("route"),
            limits: Some(Limits {
                concurrency: given.whole("concurrency").unwrap_or(1),
                requests_per_minute: given.whole("minute"),
                timeout_ms: given.whole("seconds").unwrap_or(60) * 1000,
            }),
            enabled: Some(given.yes("on")),
        })
    });
}
fn remove(board: &mut Page, connection: &Connection, window: &mut Window, cx: &mut Context<Page>) {
    let name = connection.name.clone();
    let words = (
        with("admin.models.connections.removeTitle", "name", name, cx),
        cx.text("admin.models.connections.removeLead"),
        cx.text("admin.models.remove"),
    );
    let input = ConnectionRemoveInput {
        id: connection.id.clone(),
    };
    let said = "admin.intelligence.connectionRemoved";
    board.sure(words, true, said, window, cx, move |api| {
        api.call::<ConnectionRemove>(&input)
    });
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let runs_it = Known::is_deployment(cx);
    let mut parts = vec![lead("admin.models.connections.lead", cx)];
    if !runs_it {
        parts.push(quiet(cx.text("admin.models.deploymentOnly"), cx).into_any_element());
    }
    if read.connections.is_empty() {
        let none = cx.text("admin.models.connections.none");
        parts.push(note("smart_toy", none, Tone::Look, cx).into_any_element());
        return parts;
    }
    let rows = read
        .connections
        .iter()
        .map(|connection| draw_connection(board, connection, read, runs_it, cx));
    let rows = rows.collect();
    let title = cx.text("admin.models.tab.connections");
    parts.push(
        block(title, None, vec![], cx)
            .child(lines(rows, cx))
            .into_any_element(),
    );
    if read.connections.iter().any(|one| works(one)) {
        parts.push(quiet(cx.text("admin.models.setup.offer"), cx).into_any_element());
    }
    parts
}
fn works(connection: &Connection) -> bool {
    let health = connection.health.as_ref();
    health.is_some_and(|health| health.ok == Some(true))
}
fn draw_connection(
    board: &Page,
    connection: &Connection,
    read: &Read,
    runs_it: bool,
    cx: &mut Context<Page>,
) -> AnyElement {
    let mut presets = read.presets.iter();
    let preset = presets.find(|preset| preset.id == connection.preset);
    let preset = preset.map_or_else(
        || connection.preset.clone().into(),
        |one| preset_name(one, cx),
    );
    let data = if connection.private {
        "admin.models.connections.stays"
    } else {
        "admin.models.connections.leaves"
    };
    let key = if connection.key_set {
        "admin.intelligence.keySet"
    } else {
        "admin.intelligence.keyNotSet"
    };
    let mut about = vec![preset, cx.text(data), cx.text(key)];
    about.extend(connection.region.clone().map(SharedString::from));
    if runs_it {
        about.push(route_name(
            connection.route.as_deref().unwrap_or("default"),
            cx,
        ));
    }
    let mut under = vec![SharedString::from(about.join(" \u{b7} "))];
    under.extend(connection.address.clone().map(SharedString::from));
    let health = connection.health.clone().unwrap_or_default();
    let (words, tone) = match (connection.enabled, health.ok) {
        (false, _) => (cx.text("admin.models.off"), Tone::Plain),
        (_, None) => (cx.text("admin.models.connections.untested"), Tone::Look),
        (_, Some(true)) => {
            let count = connection.models.max(0) as usize;
            let words = counted("admin.models.connections.working", count, cx);
            (words, Tone::Good)
        }
        (_, Some(false)) => {
            under.extend(health.message.map(SharedString::from));
            (cx.text("admin.models.connections.failing"), Tone::Bad)
        }
    };
    let mut back = vec![state(words, tone, cx).into_any_element()];
    if runs_it {
        let id = connection.id.clone();
        let label = "admin.models.connections.test";
        let name = format!("test {id}");
        back.push(tool(
            name,
            "sync",
            label,
            board,
            cx,
            move |board, window, cx| {
                test(board, &id, window, cx);
            },
        ));
        let one = connection.clone();
        let name = format!("edit {}", one.id);
        back.push(tool(
            name,
            "edit",
            "admin.models.edit",
            board,
            cx,
            move |board, window, cx| {
                edit(board, &one, window, cx);
            },
        ));
        let one = connection.clone();
        let name = format!("remove {}", one.id);
        let label = "admin.models.remove";
        back.push(tool(
            name,
            "delete",
            label,
            board,
            cx,
            move |board, window, cx| {
                remove(board, &one, window, cx);
            },
        ));
    }
    let front = front("smart_toy", cx);
    line(Some(front), connection.name.clone(), under, back, cx).into_any_element()
}

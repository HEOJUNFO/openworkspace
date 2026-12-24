//! Connections, Outside services and agents: the servers and agents people may use, what waits to be allowed, what
//! people added themselves, the search services known to work, and how much each is called.

use super::connector::{self, One};
use crate::{common::*, settings};
use ows_api::automation::{
    AdminConnectorList, AdminConnectorListInput, AdminConnectorPresets, AdminConnectorPresetsInput,
    AdminConnectorRefresh, AdminConnectorRefreshInput, AdminConnectorRemove,
    AdminConnectorRemoveInput, AdminConnectorUpdate, AdminConnectorUpdateInput,
    AdminConnectorUsage, AdminConnectorUsageInput, AdminConnectorUsageOutput as Usage,
    admin_connector_get::{Connector, Operation},
    admin_connector_presets::Connector as Preset,
};
use serde_json::json;

type Page = Board<Connectors>;
const PEOPLE_ADD: &str = "automation.peopleAddServers";

pub struct Connectors {
    list: Entity<Records<Connector>>,
    added: Entity<Records<Connector>>,
}
pub struct Read {
    all: Vec<Connector>,
    presets: Vec<Preset>,
    usage: Usage,
}

/// Whether a connector may be used, in a word.
pub fn state_of(connector: &Connector, cx: &App) -> (SharedString, Tone) {
    let (words, tone) = match (&connector.review, &connector.health) {
        (Some(review), _) if connector.kind == "agent" && review != "allowed" => {
            ("admin.connectors.review", Tone::Look)
        }
        _ if !connector.enabled => ("admin.flows.editor.off", Tone::Plain),
        (_, Some(health)) if !health.ok => ("admin.flows.connections.failing", Tone::Bad),
        _ => ("admin.flows.editor.on", Tone::Good),
    };
    (cx.text(words), tone)
}
pub fn kind(kind: &str, cx: &App) -> SharedString {
    cx.text(match kind {
        "agent" => "admin.flows.connectors.agent",
        "http" => "admin.flows.connectors.http",
        _ => "admin.flows.connectors.mcp",
    })
}
pub fn audience(connector: &Connector, cx: &App) -> SharedString {
    let audience = &connector.audience;
    whom_in_short(
        audience.everyone,
        audience.people.len(),
        audience.groups.len(),
        cx,
    )
}
fn all(api: &Api) -> Answer<Vec<Connector>> {
    api.call::<AdminConnectorList>(&AdminConnectorListInput {})
}
pub fn waits(operation: &Operation) -> bool {
    matches!(operation.state.as_str(), "new" | "changed")
}
fn turn(board: &mut Page, connector: Connector, window: &mut Window, cx: &mut Context<Page>) {
    let input = AdminConnectorUpdateInput {
        id: connector.id,
        expected_version: connector.version,
        enabled: Some(!connector.enabled),
        ..Default::default()
    };
    if !connector.enabled {
        return board.act("admin.connectors.on", window, cx, move |api| {
            api.call::<AdminConnectorUpdate>(&input)
        });
    }
    let words = (
        with("admin.connectors.offTitle", "name", connector.name, cx),
        cx.text("admin.connectors.offLead"),
        cx.text("admin.flows.connectors.turnOff"),
    );
    board.sure(
        words,
        true,
        "admin.connectors.off",
        window,
        cx,
        move |api| api.call::<AdminConnectorUpdate>(&input),
    );
}

impl Made for Connectors {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, open_one);
        let refresh = on_one(cx, |board: &mut Page, connector: Connector, window, cx| {
            let input = AdminConnectorRefreshInput { id: connector.id };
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
        });
        let (power, theirs_power) = (on_one(cx, turn), on_one(cx, turn));
        let remove = on_one(cx, |board: &mut Page, connector: Connector, window, cx| {
            let words = (
                with(
                    "admin.flows.connections.removeTitle",
                    "name",
                    connector.name,
                    cx,
                ),
                cx.text("admin.flows.connectors.removeLead"),
                cx.text("admin.flows.connections.remove"),
            );
            let input = AdminConnectorRemoveInput { id: connector.id };
            board.sure(
                words,
                true,
                "admin.connectors.removed",
                window,
                cx,
                move |api| api.call::<AdminConnectorRemove>(&input),
            );
        });
        let list = cx.new(|cx| {
            let own = |connector: &Connector| connector.added_by.is_none();
            Records::<Connector>::new(
                |connector| connector.id.clone(),
                move |api, _| Ok(all(api)?.into_iter().filter(own).collect::<Vec<_>>().into()),
                window,
                cx,
            )
            .column("admin.flows.mine.name", |one, _| one.name.clone().into())
            .drawn(|one, cx| two(one.name.clone(), one.address.clone(), cx))
            .column("admin.flows.connectors.kind", |one, cx| kind(&one.kind, cx))
            .wide(130.)
            .column("admin.flows.connectors.offeredTo", audience)
            .wide(170.)
            .column("admin.flows.connections.operations", |one, cx| {
                let allowed = one
                    .operations
                    .iter()
                    .filter(|one| one.state == "allowed")
                    .count();
                let given = [
                    ("allowed", allowed.to_string().into()),
                    ("all", one.operations.len().to_string().into()),
                ];
                cx.text_with("admin.connectors.tools", &given)
            })
            .wide(130.)
            .column("admin.flows.admin.status", |one, cx| state_of(one, cx).0)
            .drawn(|one, cx| {
                let (words, tone) = state_of(one, cx);
                chip_in(words, tone, cx)
            })
            .wide(120.)
            .searched("ui.search", window, cx)
            .opens(move |connector, window, cx| opened(connector.clone(), window, cx))
            .act(
                "refresh",
                "sync",
                "admin.flows.connectors.readAgain",
                refresh,
            )
            .act("turn", "power_settings_new", "admin.connectors.turn", power)
            .act("remove", "delete", "admin.flows.connections.remove", remove)
            .says(
                "extension",
                "admin.connectors.none",
                Some("admin.connectors.noneLead"),
            )
        });
        let added = cx.new(|cx| {
            let theirs = |connector: &Connector| connector.added_by.is_some();
            Records::<Connector>::new(
                |connector| connector.id.clone(),
                move |api, _| {
                    Ok(all(api)?
                        .into_iter()
                        .filter(theirs)
                        .collect::<Vec<_>>()
                        .into())
                },
                window,
                cx,
            )
            .column("admin.flows.mine.name", |one, _| one.name.clone().into())
            .drawn(|one, cx| two(one.name.clone(), one.address.clone(), cx))
            .column("admin.flows.admin.owner", |one, _| {
                let by = one.added_by.as_ref();
                by.map(|by| by.name.clone()).unwrap_or_default().into()
            })
            .wide(170.)
            .column("admin.flows.admin.status", |one, cx| state_of(one, cx).0)
            .drawn(|one, cx| {
                let (words, tone) = state_of(one, cx);
                chip_in(words, tone, cx)
            })
            .wide(120.)
            .act(
                "turn",
                "power_settings_new",
                "admin.connectors.turn",
                theirs_power,
            )
            .says("extension", "admin.flows.connectors.noneAdded", None)
        });
        Self { list, added }
    }
}
fn open_one(board: &mut Page, connector: Connector, window: &mut Window, cx: &mut Context<Page>) {
    let id = connector.id;
    let marked = Some(id.clone());
    board
        .sheet
        .list
        .update(cx, |list, cx| list.mark(marked, cx));
    board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
}

impl Sheet for Connectors {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["automation.", admin!("setting")];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            Ok(Read {
                all: all(api)?,
                presets: api.call::<AdminConnectorPresets>(&AdminConnectorPresetsInput {})?,
                usage: api.call::<AdminConnectorUsage>(&AdminConnectorUsageInput::default())?,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.automation.connectors")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("services", "admin.flows.connections.services"),
            ("waiting", "admin.connectors.waiting"),
            ("added", "admin.flows.connectors.addedTitle"),
            ("presets", "admin.connectors.presets"),
            ("usage", "admin.connectors.usage"),
        ]
    }
    fn actions(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
        if board.tab() != "services" {
            return vec![];
        }
        let add = |board: &mut Page, window: &mut Window, cx: &mut Context<Page>| {
            connector::add(None, board, window, cx);
        };
        vec![first("add", "admin.flows.connectors.addConnector", cx, add)]
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        match board.tab() {
            "waiting" => Body::Parts(draw_waiting(board, &read.all, cx)),
            "added" => filling(draw_may_add(board, cx), board.sheet.added.clone()),
            "presets" => Body::Parts(draw_presets(&read.presets, cx)),
            "usage" => Body::Parts(draw_usage(&read.usage, cx)),
            _ => filling(
                vec![lead("admin.flows.connectors.reviewLead", cx)],
                board.sheet.list.clone(),
            ),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
        self.added.update(cx, |list, cx| list.again(cx));
    }
}
/// Whether people may add servers of their own, which is a setting of the organization.
fn draw_may_add(board: &Page, cx: &mut Context<Page>) -> Parts {
    let Some(setting) = settings::find(PEOPLE_ADD, cx) else {
        return vec![];
    };
    let on = setting.effective.value == Some(json!(true));
    let switch = gpui_component::switch::Switch::new("people-add")
        .checked(on)
        .disabled(board.busy || setting.effective.locked.is_some())
        .on_click(cx.listener(|board, on: &bool, window, cx| {
            let Some(setting) = settings::find(PEOPLE_ADD, cx) else {
                return;
            };
            let on = *on;
            board.act("ui.saved", window, cx, move |api| {
                settings::set(api, &setting, json!(on))
            });
        }));
    let switch = div().child(switch).named("people-add").into_any_element();
    let words = cx.text("admin.flows.connectors.peopleAdd");
    vec![line(None, words, [], vec![switch], cx).into_any_element()]
}
fn draw_waiting(board: &Page, all: &[Connector], cx: &mut Context<Page>) -> Parts {
    let waiting = all.iter().flat_map(|connector| {
        let operations = connector.operations.iter().filter(|one| waits(one));
        operations.map(move |operation| (connector, operation))
    });
    let waiting: Vec<_> = waiting.collect();
    if waiting.is_empty() {
        let none = quiet(cx.text("admin.flows.connectors.noneWaiting"), cx);
        return vec![none.into_any_element()];
    }
    let parts = waiting.into_iter().map(|(connector, operation)| {
        let (one, name) = (connector.clone(), operation.name.clone());
        let flagged = connector::is_flagged(operation);
        let label = "admin.flows.connectors.allow";
        let id = SharedString::from(format!("allow {} {name}", connector.id));
        let allow = Button::new(id.clone())
            .small()
            .outline()
            .label(cx.text(label))
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                connector::allow(board, &one, &name, flagged, window, cx);
            }))
            .named(id)
            .into_any_element();
        let why = cx.text(if operation.state == "new" {
            "admin.flows.connectors.added"
        } else {
            "admin.flows.connectors.changed"
        });
        let what = connector::reads_or_writes(operation, cx);
        let about = format!("{} \u{b7} {what} \u{b7} {why}", connector.name);
        block(operation.name.clone(), Some(about.into()), vec![allow], cx)
            .children(connector::draw_review(operation, cx))
            .into_any_element()
    });
    parts.collect()
}
/// The texts of a preset are named by its id, whose words are joined as in a name of code.
fn preset_text(id: &str, part: &str) -> String {
    let id = if id == "alibaba-iqs" {
        "alibabaIqs"
    } else {
        id
    };
    format!("admin.flows.connectors.preset.{id}.{part}")
}
fn draw_presets(presets: &[Preset], cx: &mut Context<Page>) -> Parts {
    let lead = lead("admin.flows.connectors.presetsLead", cx);
    let rows = presets.iter().map(|preset| {
        let text = |part: &str, other: &str| {
            let found = cx.language().text_if(&preset_text(&preset.id, part));
            SharedString::from(found.map_or_else(|| other.to_owned(), |text| text.to_string()))
        };
        let name = text("name", &preset.name);
        let regions = preset
            .data_regions
            .iter()
            .map(|region| region_name(region, cx));
        let regions = regions.collect::<Vec<_>>().join(" / ");
        let residency = &preset.residency;
        let own = residency.organization_region.as_deref();
        let warning = residency.warning.as_ref().map(|warning| {
            let own = own.map(|region| region_name(region, cx));
            if residency.blocked_by_policy == Some(true) {
                let none = || cx.text("admin.flows.connectors.preset.restricted");
                let given = [("orgRegion", own.unwrap_or_else(none).to_string().into())];
                return cx.text_with("admin.flows.connectors.preset.warningBlocked", &given);
            }
            let Some(own) = own else {
                return warning.clone().into();
            };
            let given = [
                ("regions", regions.clone().into()),
                ("orgRegion", own.to_string().into()),
                (
                    "note",
                    text("regionNote", &preset.region_note).to_string().into(),
                ),
            ];
            cx.text_with("admin.flows.connectors.preset.warningCrossRegion", &given)
        });
        let one = preset.clone();
        let label = with("admin.flows.connectors.usePreset", "name", name.clone(), cx);
        let id = SharedString::from(format!("preset {}", preset.id));
        let connect = Button::new(id.clone())
            .small()
            .outline()
            .label(label)
            .disabled(!residency.allowed)
            .on_click(cx.listener(move |board, _, window, cx| {
                connector::add(Some(one.clone()), board, window, cx);
            }));
        let under = [
            text("description", &preset.description),
            regions.clone().into(),
            warning.unwrap_or_default(),
        ];
        let back = vec![connect.named(id).into_any_element()];
        line(None, name, under, back, cx).into_any_element()
    });
    let rows = rows.collect();
    vec![lead, lines(rows, cx).into_any_element()]
}
fn region_name(region: &str, cx: &App) -> SharedString {
    let id = match region.to_lowercase().as_str() {
        "us" => "us",
        "eu" => "eu",
        "cn" => "cn",
        "local-primary" => "localPrimary",
        _ => return region.to_owned().into(),
    };
    cx.text(&format!("admin.flows.connectors.region.{id}"))
}
fn draw_usage(usage: &Usage, cx: &App) -> Parts {
    let given = [
        ("month", usage.month.clone().into()),
        ("min", usage.minimum_group_size.to_string().into()),
    ];
    let lead = quiet(cx.text_with("admin.flows.connectors.usageLead", &given), cx);
    if usage.connections.is_empty() {
        let none = quiet(cx.text("admin.flows.connectors.usageNone"), cx);
        return vec![lead.into_any_element(), none.into_any_element()];
    }
    let few = || cx.text("admin.flows.connectors.suppressed");
    let rows = usage.connections.iter().map(|one| {
        let total = one
            .total_calls
            .filter(|_| one.total_suppressed != Some(true));
        let total = total.map_or_else(few, |total| total.to_string().into());
        let cap = one.monthly_call_limit.map(|cap| cap.to_string().into());
        let cap = cap.unwrap_or_else(|| cx.text("admin.flows.connectors.noCap"));
        let departments = one.departments.iter().map(|department| {
            let calls = department.call_count.unwrap_or_default().to_string();
            let hidden = department.suppressed == Some(true);
            let calls = if hidden { few() } else { calls.into() };
            words(format!("{}: {calls}", department.department_name))
        });
        let departments: Vec<_> = departments.collect();
        let departments = if departments.is_empty() {
            words(cx.text("admin.flows.connectors.usageZero"))
        } else {
            column().children(departments).into_any_element()
        };
        vec![
            words(one.connection_name.clone()),
            words(total),
            words(cap),
            departments,
        ]
    });
    let columns = [
        ("admin.flows.connectors.connector", None),
        ("admin.flows.connectors.usageTotal", Some(140.)),
        ("admin.flows.connectors.usageCap", Some(120.)),
        ("admin.flows.connectors.usageByDept", None),
    ];
    let rows = table(heads(&columns, cx), rows.collect(), cx);
    vec![lead.into_any_element(), rows.into_any_element()]
}

//! Developer tools: what programs can call here, the events they can hear of, the apps that people let in, and the
//! subscriptions to which events are sent.

mod apps;
mod subscriptions;

use crate::common::*;
use apps::Letting;
use ows_api::{
    identity::client_list::Client,
    workspace::{
        EventtypeList, EventtypeListInput, eventtype_list::Eventtype,
        subscription_get::Subscription,
    },
};
use serde::Deserialize;
use std::collections::BTreeMap;

type Page = Board<Developer>;
const CHANNELS: [&str; 4] = ["http", "mcp", "cli", "automation"];

/// What the workspace says of something that can be done in it.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    id: String,
    description: String,
    channels: Vec<String>,
    #[serde(default)]
    left_out: BTreeMap<String, String>,
    availability: Availability,
    #[serde(default)]
    input: Value,
    #[serde(default)]
    output: Value,
}
#[derive(Clone, Deserialize)]
struct Availability {
    state: String,
    reason: Option<String>,
}

pub struct Developer {
    capabilities: Entity<Records<Listed>>,
    events: Entity<Records<Eventtype>>,
    apps: Entity<Records<Client>>,
    subscriptions: Entity<Records<Subscription>>,
}

fn can(state: &str, cx: &App) -> AnyElement {
    let tone = match state {
        "ready" => Tone::Good,
        "not_configured" => Tone::Look,
        _ => Tone::Plain,
    };
    chip_in(cx.text(&format!("admin.developer.state.{state}")), tone, cx)
}
/// A description of data as programs read it.
fn schema(title: &str, value: &Value, cx: &App) -> AnyElement {
    use gpui_component::ActiveTheme;
    let written = serde_json::to_string_pretty(value).unwrap_or_default();
    let written = div()
        .w_full()
        .overflow_hidden()
        .text_size(px(12.))
        .font_family(cx.theme().mono_font_family.clone())
        .child(written);
    block(cx.text(title), None, vec![], cx)
        .child(written)
        .into_any_element()
}

impl Made for Developer {
    fn new(window: &mut Window, cx: &mut Context<Page>) -> Self {
        let opened = on(cx, |board: &mut Page, one: Listed, window, cx| {
            let id = one.id.clone();
            let list = &board.sheet.capabilities;
            list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
            board.beside::<Capability>(id, window, cx, |_, _| Capability { one });
        });
        let capabilities = cx.new(|cx| {
            Records::<Listed>::new(
                |one| one.id.clone(),
                |api, _| {
                    Ok(api
                        .get::<Vec<Listed>>("/workspace-api/capabilities")?
                        .into())
                },
                window,
                cx,
            )
            .column("admin.audit.capability", |one, _| one.id.clone().into())
            .drawn(|one, cx| two(one.id.clone(), one.description.clone(), cx))
            .found_by(|one, _| one.description.clone().into())
            .column("admin.developer.availability", |one, _| {
                one.availability.state.clone().into()
            })
            .drawn(|one, cx| can(&one.availability.state, cx))
            .wide(150.)
            .searched("admin.developer.search", window, cx)
            .opens(move |one, window, cx| opened(one.clone(), window, cx))
            .says("bolt", "admin.developer.noCapabilities", None)
        });
        let opened = on(cx, |board: &mut Page, one: Eventtype, window, cx| {
            let id = one.r#type.clone();
            let list = &board.sheet.events;
            list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
            board.beside::<Event>(id, window, cx, |_, _| Event { one });
        });
        let events = cx.new(|cx| {
            let on = |one: &Eventtype| if one.on { "ready" } else { "not_enabled" };
            Records::<Eventtype>::new(
                |one| one.r#type.clone(),
                |api, _| {
                    Ok(api
                        .call::<EventtypeList>(&EventtypeListInput::default())?
                        .into())
                },
                window,
                cx,
            )
            .column("admin.developer.eventType", |one, _| {
                one.r#type.clone().into()
            })
            .drawn(|one, cx| two(one.r#type.clone(), one.description.clone(), cx))
            .found_by(|one, _| format!("{} {}", one.module, one.description).into())
            .column("admin.developer.availability", move |one, cx| {
                cx.text(&format!("admin.developer.state.{}", on(one)))
            })
            .drawn(move |one, cx| can(on(one), cx))
            .wide(150.)
            .searched("admin.developer.findEvent", window, cx)
            .opens(move |one, window, cx| opened(one.clone(), window, cx))
            .says("notifications", "admin.developer.noEvents", None)
        });
        Self {
            capabilities,
            events,
            apps: apps::list(window, cx),
            subscriptions: subscriptions::list(window, cx),
        }
    }
}
impl Sheet for Developer {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.console.developers")
    }
    fn tabs(&self, (): &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("capabilities", "admin.developer.capabilities"),
            ("events", "admin.developer.events"),
            ("apps", "admin.developer.apps"),
            ("subscriptions", "admin.developer.subscriptions"),
        ]
    }
    fn draw(board: &Page, (): &(), _: &mut Window, cx: &mut Context<Page>) -> Body {
        let sheet = &board.sheet;
        match board.tab() {
            "events" => filling(vec![], sheet.events.clone()),
            "apps" if !Known::has_accounts(cx) => {
                let none = cx.text("admin.developer.noAccounts");
                Body::Whole(ows_ui::parts::empty("apps", none, None, cx).into_any_element())
            }
            "apps" => filling(vec![], sheet.apps.clone()),
            "subscriptions" => filling(vec![], sheet.subscriptions.clone()),
            _ => filling(vec![], sheet.capabilities.clone()),
        }
    }
    fn went(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
        // An address can name the app or the subscription that is meant.
        let Some(id) = board.at.part(1).map(str::to_owned) else {
            return;
        };
        let tab = board.tab().to_owned();
        // Once it is open, the page stands at its tab: closing it opens nothing again.
        board.at.path.truncate(1);
        match tab.as_str() {
            "apps" => {
                let name = id.clone();
                board.beside::<Letting>(id.clone(), window, cx, |window, cx| {
                    Letting::new(id, name, window, cx)
                });
            }
            "subscriptions" => subscriptions::open_one(board, id, window, cx),
            _ => {}
        }
    }
    fn again(&mut self, cx: &mut Context<Page>) {
        self.apps.update(cx, |list, cx| list.again(cx));
        self.subscriptions.update(cx, |list, cx| list.again(cx));
    }
}

/// Something that can be done here: the ways it is offered on, and what goes in and comes out.
struct Capability {
    one: Listed,
}
impl Sheet for Capability {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.one.id.clone().into()
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let one = &board.sheet.one;
        let ways = CHANNELS.iter().map(|channel| {
            let is = one.channels.iter().any(|own| own == channel);
            let why = one.left_out.get(*channel).cloned().map(SharedString::from);
            let said = match why {
                _ if is => cx.text("admin.developer.available"),
                Some(why) => why,
                None => cx.text("admin.developer.unavailable"),
            };
            (cx.text(&format!("admin.channel.{channel}")), said)
        });
        let ways = ways.collect();
        let mut head = column().items_start().gap_2();
        head = head.child(words(one.description.clone()));
        head = head.child(can(&one.availability.state, cx));
        if let Some(reason) = &one.availability.reason {
            head = head.child(quiet(reason.clone(), cx));
        }
        Body::Parts(vec![
            head.into_any_element(),
            block(cx.text("admin.developer.channels"), None, vec![], cx)
                .child(facts(ways, cx))
                .into_any_element(),
            schema("admin.developer.input", &one.input, cx),
            schema("admin.developer.output", &one.output, cx),
        ])
    }
}

struct Event {
    one: Eventtype,
}
impl Sheet for Event {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.one.r#type.clone().into()
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let one = &board.sheet.one;
        let of = [
            ("module", one.module.clone().into()),
            ("version", one.version.into()),
        ];
        let mut said = vec![
            words(one.description.clone()),
            words(cx.text_with("admin.developer.eventVersion", &of)),
        ];
        if let Some(resource) = &one.resource {
            let resource = with("admin.developer.resource", "resource", resource.clone(), cx);
            said.push(words(resource));
        }
        said.push(schema("admin.developer.eventSchema", &one.data, cx));
        Body::Parts(said)
    }
}

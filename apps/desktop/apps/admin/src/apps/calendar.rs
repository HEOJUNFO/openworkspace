//! Apps, Calendar and Calendar resources: the calendars of other services that members may connect, and the buildings,
//! rooms and equipment that can be booked with a meeting.

use crate::common::*;
use ows_api::calendar::{
    BuildingCreate, BuildingCreateInput, BuildingDelete, BuildingDeleteInput, BuildingList,
    BuildingListInput, BuildingUpdate, BuildingUpdateInput, ProviderCreate, ProviderCreateInput,
    ProviderDelete, ProviderDeleteInput, ProviderList, ProviderListInput, ProviderUpdate,
    ProviderUpdateInput, ResourceCreate, ResourceCreateInput, ResourceDelete, ResourceDeleteInput,
    ResourceList, ResourceListInput, ResourceUpdate, ResourceUpdateInput,
    building_list::Building,
    provider_list::{Abilities, Connection, Provider},
    resource_list::Resource,
};
use ows_ui::parts::symbol;
use std::sync::Arc;

const KINDS: [&str; 3] = ["microsoft", "google", "caldav"];
const ABILITIES: [&str; 6] = [
    "readEvents",
    "writeEvents",
    "freeBusy",
    "invitations",
    "rooms",
    "changeNotifications",
];
const OF_MODULE: &[&str] = &["calendar."];

fn has(abilities: &Abilities, ability: &str) -> bool {
    match ability {
        "readEvents" => abilities.read_events,
        "writeEvents" => abilities.write_events,
        "freeBusy" => abilities.free_busy,
        "invitations" => abilities.invitations,
        "rooms" => abilities.rooms,
        _ => abilities.change_notifications,
    }
}
fn provider_name(kind: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.calendar.coex.provider.{kind}"))
}

pub struct Providers {
    list: Entity<Records<Connection>>,
    settings: Entity<Settings>,
}
/// What the workspace can do with each family of calendars, and the address Google sends people back to.
pub struct Families {
    providers: Vec<Provider>,
    redirect: Option<String>,
}
impl Made for Providers {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(
            cx,
            |board: &mut Board<Self>, one: Connection, window, cx| {
                ask_provider(board, Some(one), window, cx);
            },
        );
        let edit = on_one(
            cx,
            |board: &mut Board<Self>, one: Connection, window, cx| {
                ask_provider(board, Some(one), window, cx);
            },
        );
        let turn = on_one(
            cx,
            |board: &mut Board<Self>, one: Connection, window, cx| {
                let input = ProviderUpdateInput {
                    id: one.id.clone(),
                    enabled: Some(!one.enabled),
                    ..Default::default()
                };
                let said = "admin.calendar.coex.admin.updated";
                if !one.enabled {
                    board.act(said, window, cx, move |api| {
                        api.call::<ProviderUpdate>(&input)
                    });
                    return;
                }
                let words = (
                    with("admin.calendars.offTitle", "name", &one.display_name, cx),
                    cx.text("admin.calendars.offLead"),
                    cx.text("admin.calendar.admin.deactivate"),
                );
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<ProviderUpdate>(&input)
                });
            },
        );
        let remove = on_one(
            cx,
            |board: &mut Board<Self>, one: Connection, window, cx| {
                let words = (
                    with("admin.calendars.removeTitle", "name", &one.display_name, cx),
                    cx.text("admin.calendars.removeLead"),
                    cx.text("admin.remove"),
                );
                let input = ProviderDeleteInput { id: one.id };
                let said = "admin.calendar.coex.admin.deleted";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<ProviderDelete>(&input)
                });
            },
        );
        let list = cx.new(|cx| {
            Records::<Connection>::new(
                |one| one.id.clone(),
                |api, _| {
                    let input = ProviderListInput {
                        include_disabled: Some(true),
                        ..Default::default()
                    };
                    Ok(api.call::<ProviderList>(&input)?.connections.into())
                },
                window,
                cx,
            )
            .column("admin.calendar.coex.admin.displayName", |one, _| {
                one.display_name.clone().into()
            })
            .drawn(|one, cx| {
                let address = one.endpoint_url.clone().unwrap_or_default();
                two(one.display_name.clone(), address, cx)
            })
            .column("admin.calendar.coex.admin.providerKind", |one, cx| {
                provider_name(&one.kind, cx)
            })
            .wide(150.)
            .column("admin.calendar.coex.admin.allowOrgWriteShort", |one, cx| {
                cx.text(if one.org_write_allowed {
                    "admin.on"
                } else {
                    "admin.off"
                })
            })
            .wide(130.)
            .column("admin.operations.state", |one, cx| {
                cx.text(if one.enabled {
                    "admin.calendar.coex.admin.enabled"
                } else {
                    "admin.calendar.admin.inactive"
                })
            })
            .wide(110.)
            .act("edit", "edit", "admin.change", edit)
            .act("turn", "power_settings_new", "admin.calendars.turn", turn)
            .act("remove", "delete", "admin.remove", remove)
            .opens(move |one, window, cx| opened(one.clone(), window, cx))
            .says(
                "calendar_month",
                "admin.calendar.coex.admin.empty",
                Some("admin.calendar.coex.admin.privacyBoundary"),
            )
            .follows(&["calendar.provider"], cx)
        });
        Self {
            list,
            settings: Settings::named(OF_MODULE, window, cx),
        }
    }
}
fn ask_provider(
    board: &mut Board<Providers>,
    now: Option<Connection>,
    window: &mut Window,
    cx: &mut Context<Board<Providers>>,
) {
    let redirect = board.read.ready().and_then(|read| read.redirect.clone());
    let is_new = now.is_none();
    let now = now.unwrap_or_else(|| Connection {
        kind: "microsoft".into(),
        enabled: true,
        ..Default::default()
    });
    let kinds = choices("admin.calendar.coex.provider.", KINDS, cx);
    let hint = cx.text("admin.calendar.coex.admin.displayNamePlaceholder");
    let sealed = if now.has_secret == Some(true) {
        "admin.calendars.secretKept"
    } else {
        "admin.calendars.secretNew"
    };
    let form = Form::new(window, cx, |form| {
        if is_new {
            form.one(
                "kind",
                "admin.calendar.coex.admin.providerKind",
                &now.kind,
                kinds,
            );
        }
        form.line(
            "name",
            "admin.calendar.coex.admin.displayName",
            &now.display_name,
        )
        .needed()
        .hint(hint)
        .line(
            "address",
            "admin.calendar.coex.admin.endpointUrl",
            now.endpoint_url.as_deref().unwrap_or_default(),
        )
        .help("admin.calendar.coex.admin.endpointOptionalPlaceholder");
        if let Some(redirect) = redirect.filter(|_| is_new || now.kind == "google") {
            let words = with("admin.calendars.redirect", "address", redirect, form.app());
            form.note_of(words);
            if is_new {
                form.when("kind", &["google"]);
            }
        }
        form.line(
            "client",
            "admin.calendar.coex.admin.clientId",
            now.client_id.as_deref().unwrap_or_default(),
        )
        .secret("secret", "admin.calendar.coex.admin.clientSecret")
        .help(sealed)
        .yes(
            "write",
            "admin.calendar.coex.admin.allowOrgWrite",
            now.org_write_allowed,
        )
        .yes("on", "admin.calendar.coex.admin.enabled", now.enabled);
    });
    let (title, action, said) = if is_new {
        (
            "admin.calendar.coex.admin.addProviderHeading",
            "admin.calendar.coex.admin.addProvider",
            "admin.calendar.coex.admin.created",
        )
    } else {
        (
            "admin.calendars.change",
            "admin.save",
            "admin.calendar.coex.admin.updated",
        )
    };
    let ask = asking(title, action, cx);
    board.ask(ask, form, said, window, cx, move |api, given| {
        let (display_name, secret) = (given.text("name"), given.some("secret"));
        if is_new {
            return api.call::<ProviderCreate>(&ProviderCreateInput {
                kind: given.text("kind"),
                display_name,
                endpoint_url: given.some("address"),
                client_id: given.some("client"),
                client_secret: secret,
                abilities: None,
                org_write_allowed: Some(given.yes("write")),
                enabled: Some(given.yes("on")),
            });
        }
        api.call::<ProviderUpdate>(&ProviderUpdateInput {
            id: now.id.clone(),
            display_name: Some(display_name),
            endpoint_url: Some(given.some("address")),
            client_id: Some(given.some("client")),
            // An empty field keeps the secret that is there.
            client_secret: secret.map(Some),
            abilities: None,
            org_write_allowed: Some(given.yes("write")),
            enabled: Some(given.yes("on")),
        })
    });
}
impl Sheet for Providers {
    type Read = Families;
    fn read(&self, _: &Route, _: &App) -> Reading<Families> {
        reading(|api| {
            let read = api.call::<ProviderList>(&ProviderListInput::default())?;
            Ok(Families {
                providers: read.providers,
                redirect: read.google_redirect_uri,
            })
        })
    }
    fn title(&self, _: Option<&Families>, cx: &App) -> SharedString {
        cx.text("admin.page.calendar.settings")
    }
    fn tabs(&self, _: &Families) -> Vec<(&'static str, &'static str)> {
        vec![
            ("providers", "admin.calendar.coex.admin.configuredHeading"),
            ("abilities", "admin.calendar.coex.admin.abilitiesHeading"),
            ("settings", "admin.settings.of"),
        ]
    }
    fn actions(_: &Board<Self>, _: &Families, cx: &mut Context<Board<Self>>) -> Parts {
        let label = "admin.calendar.coex.admin.addProvider";
        vec![first("add-provider", label, cx, |board, window, cx| {
            ask_provider(board, None, window, cx);
        })]
    }
    fn draw(
        board: &Board<Self>,
        read: &Families,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match board.tab() {
            "abilities" => Body::Parts(vec![draw_abilities(&read.providers, cx)]),
            "settings" => Body::Parts(vec![board.sheet.settings.clone().into_any_element()]),
            _ => {
                let above = vec![lead("admin.calendar.coex.admin.subtitle", cx)];
                filling(above, board.sheet.list.clone())
            }
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_abilities(providers: &[Provider], cx: &App) -> AnyElement {
    let mut titles = vec![(cx.text("admin.calendar.coex.admin.providerKind"), None)];
    titles.extend(ABILITIES.map(|ability| {
        let name = cx.text(&format!("admin.calendar.coex.ability.{ability}"));
        (name, Some(92.))
    }));
    let rows = providers.iter().map(|provider| {
        let built_in = provider
            .built_in
            .then(|| cx.text("admin.calendar.coex.admin.builtIn"));
        let name = two(
            provider_name(&provider.kind, cx),
            built_in.unwrap_or_default(),
            cx,
        );
        let mut parts = vec![name];
        parts.extend(ABILITIES.map(|ability| {
            if has(&provider.abilities, ability) {
                symbol("check").size(px(18.)).into_any_element()
            } else {
                words("\u{2014}").into_any_element()
            }
        }));
        parts
    });
    let title = cx.text("admin.calendar.coex.admin.abilitiesHeading");
    block(title, None, vec![], cx)
        .child(table(titles, rows.collect(), cx))
        .into_any_element()
}

pub struct Rooms {
    rooms: Entity<Records<Resource>>,
    buildings: Entity<Records<Building>>,
}
impl Made for Rooms {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, one: Resource, window, cx| {
            ask_room(board, Some(one), window, cx);
        });
        let edit = on_one(cx, |board: &mut Board<Self>, one: Resource, window, cx| {
            ask_room(board, Some(one), window, cx);
        });
        let turn = on_one(cx, |board: &mut Board<Self>, one: Resource, window, cx| {
            let input = ResourceUpdateInput {
                id: one.id.clone(),
                expected_version: one.version,
                active: Some(!one.active),
                ..Default::default()
            };
            let said = "admin.rooms.saved";
            if !one.active {
                board.act(said, window, cx, move |api| {
                    api.call::<ResourceUpdate>(&input)
                });
                return;
            }
            let words = (
                with("admin.rooms.offTitle", "name", &one.name, cx),
                cx.text("admin.rooms.offLead"),
                cx.text("admin.calendar.admin.deactivate"),
            );
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<ResourceUpdate>(&input)
            });
        });
        let remove = on_one(cx, |board: &mut Board<Self>, one: Resource, window, cx| {
            let words = (
                with("admin.rooms.removeTitle", "name", &one.name, cx),
                cx.text("admin.rooms.removeLead"),
                cx.text("admin.remove"),
            );
            let input = ResourceDeleteInput { id: one.id };
            let said = "admin.calendar.admin.resourceDeleted";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<ResourceDelete>(&input)
            });
        });
        let kinds = choices("admin.calendar.resource.kind.", ["room", "equipment"], cx);
        let rooms = cx.new(|cx| {
            Records::<Resource>::new(
                |one| one.id.clone(),
                |api, query| {
                    let input = ResourceListInput {
                        kind: query.get("kind"),
                        include_inactive: Some(true),
                        ..Default::default()
                    };
                    Ok(api.call::<ResourceList>(&input)?.resources.into())
                },
                window,
                cx,
            )
            .column("admin.calendar.admin.resourceName", |one, _| {
                one.name.clone().into()
            })
            .drawn(|one, cx| two(one.name.clone(), one.features.join(", "), cx))
            .column("admin.calendar.admin.resourceKind", |one, cx| {
                cx.text(&format!("admin.calendar.resource.kind.{}", one.kind))
            })
            .wide(110.)
            .column("admin.calendar.admin.building", |one, _| {
                let place = [&one.building_name, &one.floor];
                let place = place.into_iter().flatten().cloned();
                place.collect::<Vec<_>>().join(" \u{b7} ").into()
            })
            .column("admin.calendar.admin.capacity", |one, _| {
                one.capacity
                    .map(|seats| seats.to_string())
                    .unwrap_or_default()
                    .into()
            })
            .by(|one| one.capacity.unwrap_or_default() as f64)
            .wide(90.)
            .column("admin.operations.state", |one, cx| {
                cx.text(if one.active {
                    "admin.calendar.coex.admin.enabled"
                } else {
                    "admin.calendar.admin.inactive"
                })
            })
            .wide(100.)
            .searched("admin.rooms.search", window, cx)
            .filtered("kind", all_and("admin.rooms.all", kinds, cx))
            .act("edit", "edit", "admin.change", edit)
            .act("turn", "power_settings_new", "admin.calendars.turn", turn)
            .act("remove", "delete", "admin.remove", remove)
            .opens(move |one, window, cx| opened(one.clone(), window, cx))
            .saves("rooms.csv")
            .says("meeting_room", "admin.calendar.admin.noResources", None)
            .follows(&["calendar.resource"], cx)
        });
        let opened = on(cx, |board: &mut Board<Self>, one: Building, window, cx| {
            ask_building(board, Some(one), window, cx);
        });
        let edit = on_one(cx, |board: &mut Board<Self>, one: Building, window, cx| {
            ask_building(board, Some(one), window, cx);
        });
        let remove = on_one(cx, |board: &mut Board<Self>, one: Building, window, cx| {
            let words = (
                with("admin.rooms.removeTitle", "name", &one.name, cx),
                cx.text("admin.rooms.buildingLead"),
                cx.text("admin.remove"),
            );
            let input = BuildingDeleteInput { id: one.id };
            let said = "admin.calendar.admin.buildingDeleted";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<BuildingDelete>(&input)
            });
        });
        let buildings = cx.new(|cx| {
            Records::<Building>::new(
                |one| one.id.clone(),
                |api, _| {
                    Ok(api
                        .call::<BuildingList>(&BuildingListInput {})?
                        .buildings
                        .into())
                },
                window,
                cx,
            )
            .column("admin.calendar.admin.buildingName", |one, _| {
                one.name.clone().into()
            })
            .column("admin.calendar.admin.address", |one, _| {
                one.address.clone().unwrap_or_default().into()
            })
            .column("admin.rooms.floors", |one, _| one.floors.join(", ").into())
            .act("edit", "edit", "admin.change", edit)
            .act("remove", "delete", "admin.remove", remove)
            .opens(move |one, window, cx| opened(one.clone(), window, cx))
            .says("domain", "admin.calendar.admin.noBuildings", None)
            .follows(&["calendar.building", "calendar.resource"], cx)
        });
        Self { rooms, buildings }
    }
}
fn ask_room(
    board: &mut Board<Rooms>,
    now: Option<Resource>,
    window: &mut Window,
    cx: &mut Context<Board<Rooms>>,
) {
    let buildings = board.read.ready().cloned().unwrap_or_default();
    let mut places = vec![Choice::from((
        "",
        cx.text("admin.calendar.admin.noBuildingOption"),
    ))];
    places.extend(buildings.iter().cloned());
    let kinds = choices("admin.calendar.resource.kind.", ["room", "equipment"], cx);
    let is_new = now.is_none();
    let now = now.unwrap_or_else(|| Resource {
        kind: "room".into(),
        ..Default::default()
    });
    let hints = [
        cx.text("admin.calendar.admin.resourceNamePlaceholder"),
        cx.text("admin.calendar.admin.floorPlaceholder"),
        cx.text("admin.calendar.admin.featuresPlaceholder"),
    ];
    let [name_hint, floor_hint, features_hint] = hints;
    let form = Form::new(window, cx, |form| {
        form.one(
            "kind",
            "admin.calendar.admin.resourceKind",
            &now.kind,
            kinds,
        )
        .line("name", "admin.calendar.admin.resourceName", &now.name)
        .needed()
        .hint(name_hint)
        .pick(
            "building",
            "admin.calendar.admin.building",
            now.building_id.as_deref().unwrap_or_default(),
            places,
        )
        .line(
            "floor",
            "admin.calendar.admin.floor",
            now.floor.as_deref().unwrap_or_default(),
        )
        .hint(floor_hint)
        .number("seats", "admin.calendar.admin.capacity", now.capacity)
        .when("kind", &["room"])
        .line(
            "features",
            "admin.calendar.admin.features",
            &now.features.join(", "),
        )
        .hint(features_hint);
    });
    let (title, action, said) = if is_new {
        (
            "admin.rooms.add",
            "admin.calendar.admin.addResource",
            "admin.calendar.admin.resourceCreated",
        )
    } else {
        ("admin.rooms.change", "admin.save", "admin.rooms.saved")
    };
    let ask = asking(title, action, cx);
    board.ask(ask, form, said, window, cx, move |api, given| {
        let seats = given.whole("seats").filter(|seats| *seats > 0);
        let features = given.apart("features");
        if is_new {
            return api.call::<ResourceCreate>(&ResourceCreateInput {
                kind: given.text("kind"),
                name: given.text("name"),
                building_id: given.some("building"),
                floor: given.some("floor"),
                capacity: seats,
                features: Some(features),
                ..Default::default()
            });
        }
        api.call::<ResourceUpdate>(&ResourceUpdateInput {
            id: now.id.clone(),
            expected_version: now.version,
            kind: given.some("kind"),
            name: given.some("name"),
            building_id: Some(given.some("building")),
            floor: Some(given.some("floor")),
            capacity: Some(seats),
            features: Some(features),
            ..Default::default()
        })
    });
}
fn ask_building(
    board: &mut Board<Rooms>,
    now: Option<Building>,
    window: &mut Window,
    cx: &mut Context<Board<Rooms>>,
) {
    let is_new = now.is_none();
    let now = now.unwrap_or_default();
    let hints = [
        cx.text("admin.calendar.admin.buildingNamePlaceholder"),
        cx.text("admin.calendar.admin.floorsPlaceholder"),
        cx.text("admin.calendar.admin.addressPlaceholder"),
    ];
    let [name_hint, floors_hint, address_hint] = hints;
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.calendar.admin.buildingName", &now.name)
            .needed()
            .hint(name_hint)
            .line(
                "floors",
                "admin.calendar.admin.floors",
                &now.floors.join(", "),
            )
            .hint(floors_hint)
            .line(
                "address",
                "admin.calendar.admin.address",
                now.address.as_deref().unwrap_or_default(),
            )
            .hint(address_hint);
    });
    let (title, action, said) = if is_new {
        (
            "admin.calendar.admin.addBuilding",
            "admin.calendar.admin.addBuilding",
            "admin.calendar.admin.buildingCreated",
        )
    } else {
        (
            "admin.rooms.changeBuilding",
            "admin.save",
            "admin.rooms.saved",
        )
    };
    let ask = asking(title, action, cx);
    board.ask(ask, form, said, window, cx, move |api, given| {
        if is_new {
            return api.call::<BuildingCreate>(&BuildingCreateInput {
                name: given.text("name"),
                floors: Some(given.apart("floors")),
                address: given.some("address"),
                description: None,
            });
        }
        api.call::<BuildingUpdate>(&BuildingUpdateInput {
            id: now.id.clone(),
            expected_version: now.version,
            name: given.some("name"),
            floors: Some(given.apart("floors")),
            address: Some(given.text("address")),
            description: None,
        })
    });
}
impl Sheet for Rooms {
    /// The buildings a room can be in.
    type Read = Arc<Vec<Choice>>;
    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| {
            let buildings = api.call::<BuildingList>(&BuildingListInput {})?.buildings;
            let buildings = buildings.into_iter().map(|one| (one.id, one.name).into());
            Ok(Arc::new(buildings.collect()))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.calendar.admin.resourcesTitle")
    }
    fn tabs(&self, _: &Self::Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("rooms", "admin.calendar.admin.roomsAndEquipment"),
            ("buildings", "admin.calendar.admin.buildings"),
        ]
    }
    fn actions(board: &Board<Self>, _: &Self::Read, cx: &mut Context<Board<Self>>) -> Parts {
        if board.tab() == "buildings" {
            let label = "admin.calendar.admin.addBuilding";
            return vec![first("add-building", label, cx, |board, window, cx| {
                ask_building(board, None, window, cx);
            })];
        }
        let label = "admin.calendar.admin.addResource";
        vec![first("add-room", label, cx, |board, window, cx| {
            ask_room(board, None, window, cx);
        })]
    }
    fn draw(
        board: &Board<Self>,
        _: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let above = vec![lead("admin.calendar.admin.resourcesSubtitle", cx)];
        match board.tab() {
            "buildings" => filling(above, board.sheet.buildings.clone()),
            _ => filling(above, board.sheet.rooms.clone()),
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.rooms.update(cx, |list, cx| list.again(cx));
        self.buildings.update(cx, |list, cx| list.again(cx));
    }
}

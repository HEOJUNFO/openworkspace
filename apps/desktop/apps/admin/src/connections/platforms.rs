//! Connections, Chat platforms: the products the organization talks in, the apps it installed there with their
//! credentials, and the conversations people may send to.

use super::targets::{self, Target};
use crate::common::*;
use ows_api::identity::{
    PlatformInstallationCreate, PlatformInstallationCreateInput, PlatformInstallationList,
    PlatformInstallationListInput, PlatformInstallationRemove, PlatformInstallationRemoveInput,
    PlatformInstallationUpdate, PlatformInstallationUpdateInput, PlatformList, PlatformListInput,
    platform_installation_list::{Credential, Installation},
    platform_list::Platform,
};
use std::collections::BTreeMap;

pub const FOLLOWS: &[&str] = &["identity.platform", "identity.chat"];

pub struct Platforms {
    pub installations: Entity<Records<Installation>>,
    pub targets: Entity<Records<Target>>,
}

pub fn platform_name(platform: &str, cx: &App) -> SharedString {
    let known = format!("admin.identity.platformName.{platform}");
    let known = cx.language().text_if(&known);
    known.unwrap_or_else(|| platform.to_owned().into())
}
fn credential_name(platform: &str, field: &str, cx: &App) -> SharedString {
    let known = format!("admin.identity.platformCredential.{platform}.{field}");
    let known = cx.language().text_if(&known);
    known.unwrap_or_else(|| field.to_owned().into())
}
fn name_of(one: &Installation) -> String {
    one.installation
        .clone()
        .unwrap_or_else(|| one.app_name.clone())
}
fn standing(one: &Installation, cx: &App) -> (SharedString, Tone) {
    let (id, tone) = match (one.state.as_str(), one.verified_at) {
        ("active", None) => ("waiting", Tone::Look),
        ("active", _) => ("active", Tone::Good),
        ("pending", _) => ("pending", Tone::Look),
        (state, _) => (state, Tone::Plain),
    };
    (cx.text(&format!("admin.identity.platformSetup.{id}")), tone)
}

impl Made for Platforms {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, id: String, window, cx| {
            open_installation(board, id, window, cx);
        });
        let installations = cx.new(|cx| {
            Records::<Installation>::new(
                |one| one.id.clone(),
                |api, _| {
                    let input = PlatformInstallationListInput::default();
                    Ok(api.call::<PlatformInstallationList>(&input)?.into())
                },
                window,
                cx,
            )
            .column("admin.identity.platformSetup.installation", |one, _| {
                name_of(one).into()
            })
            .drawn(|one, cx| two(name_of(one), one.app_name.clone(), cx))
            .column("admin.identity.platformSetup.platform", |one, cx| {
                platform_name(&one.platform, cx)
            })
            .wide(170.)
            .column("admin.identity.platformSetup.status", |one, cx| {
                standing(one, cx).0
            })
            .drawn(|one, cx| {
                let (words, tone) = standing(one, cx);
                chip_in(words, tone, cx)
            })
            .wide(150.)
            .opens(move |one, window, cx| opened(one.id.clone(), window, cx))
            .says("chat", "admin.identity.platformSetup.empty", None)
            .follows(FOLLOWS, cx)
        });
        Self {
            installations,
            targets: targets::list(window, cx),
        }
    }
}
fn open_installation(
    board: &mut Board<Platforms>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<Platforms>>,
) {
    let list = &board.sheet.installations;
    list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
    board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
}

fn set_up(
    board: &mut Board<Platforms>,
    platform: &Platform,
    window: &mut Window,
    cx: &mut Context<Board<Platforms>>,
) {
    let name = platform_name(&platform.platform, cx);
    let form = Form::new(window, cx, |form| {
        form.line(
            "name",
            "admin.identity.platformSetup.appName",
            "Open Workspace",
        )
        .needed();
        if let Some(field) = &platform.installation_from {
            let field = credential_name(&platform.platform, field, form.app());
            let words = "admin.identity.platformSetup.installationLater";
            let words = with(words, "field", field, form.app());
            form.note_of(words);
        } else {
            let own = format!("admin.identity.platformInstallation.{}", platform.platform);
            let own = form.app().language().text_if(&own);
            form.line(
                "installation",
                "admin.identity.platformSetup.installation",
                "",
            )
            .needed();
            if let Some(own) = own {
                form.called(own);
            }
        }
    });
    let title = with(
        "admin.identity.platformSetup.setupFor",
        "platform",
        name,
        cx,
    );
    let ask = Ask::new(title, cx.text("admin.identity.platformSetup.create"));
    let platform = platform.platform.clone();
    let work = move |api: &Api, given: &Given| {
        api.call::<PlatformInstallationCreate>(&PlatformInstallationCreateInput {
            platform: platform.clone(),
            app_name: given.some("name"),
            installation: given.some("installation"),
            bot_user_id: None,
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        open_installation(board, made.installation.id, window, cx);
    });
}

impl Sheet for Platforms {
    type Read = Vec<Platform>;

    fn read(&self, _: &Route, _: &App) -> Reading<Vec<Platform>> {
        reading(|api| api.call::<PlatformList>(&PlatformListInput::default()))
    }
    fn title(&self, _: Option<&Vec<Platform>>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.platforms")
    }
    fn tabs(&self, _: &Vec<Platform>) -> Vec<(&'static str, &'static str)> {
        vec![
            (
                "installations",
                "admin.identity.platformSetup.installations",
            ),
            ("targets", "admin.identity.platformTarget.title"),
            ("platforms", "admin.identity.platformSetup.registered"),
        ]
    }
    fn actions(board: &Board<Self>, _: &Vec<Platform>, cx: &mut Context<Board<Self>>) -> Parts {
        if board.tab() != "targets" {
            return vec![];
        }
        let list = board.sheet.installations.read(cx).rows().iter();
        let active: Vec<_> = list.filter(|one| one.state == "active").cloned().collect();
        let mut actions: Parts = vec![];
        if !active.is_empty() {
            let label = "admin.identity.platformTarget.addConversation";
            actions.push(also(
                "add-conversation",
                label,
                cx,
                move |board, window, cx| {
                    targets::add_conversation(board, &active, window, cx);
                },
            ));
        }
        let label = "admin.identity.platformTarget.addWebhook";
        actions.push(first("add-webhook", label, cx, targets::add_webhook));
        actions
    }
    fn draw(
        board: &Board<Self>,
        platforms: &Vec<Platform>,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match board.tab() {
            "platforms" => Body::Parts(
                platforms
                    .iter()
                    .map(|platform| draw_platform(platform, cx))
                    .collect(),
            ),
            "targets" => {
                let above = vec![lead("admin.identity.platformTarget.lead", cx)];
                filling(above, board.sheet.targets.clone())
            }
            _ => {
                let above = vec![lead("admin.identity.platformSetup.lead", cx)];
                filling(above, board.sheet.installations.clone())
            }
        }
    }
    /// `targets/<id>` opens a target, and any other word an installation.
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let (kind, id) = (board.at.part(0), board.at.part(1).map(str::to_owned));
        match (kind.map(str::to_owned).as_deref(), id) {
            (Some("targets"), Some(id)) if board.is_beside() != Some(id.as_str()) => {
                targets::open_target(board, id, window, cx);
            }
            (Some("installations" | "targets" | "platforms"), None) => {}
            (Some(id), None) if board.is_beside() != Some(id) => {
                open_installation(board, id.to_owned(), window, cx);
            }
            _ => {}
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.installations.update(cx, |list, cx| list.again(cx));
        self.targets.update(cx, |list, cx| list.again(cx));
    }
}

/// A platform the workspace can talk to, and what works there.
fn draw_platform(platform: &Platform, cx: &mut Context<Board<Platforms>>) -> AnyElement {
    let supports = &platform.supports;
    let can = [
        ("identify", supports.identify),
        ("privateReplies", supports.private_replies),
        ("threads", supports.threads),
        ("editAnswer", supports.edit_answer),
        ("states", supports.states),
        ("directMessages", supports.direct_messages),
        ("files", supports.files),
        ("links", supports.links),
    ];
    let chips = can.into_iter().filter(|(_, can)| *can).map(|(id, _)| {
        state(
            cx.text(&format!("admin.identity.platformSetup.{id}")),
            Tone::Plain,
            cx,
        )
    });
    let fields = platform.credentials.iter();
    let fields = fields.map(|field| credential_name(&platform.platform, &field.id, cx).to_string());
    let fields = fields.collect::<Vec<_>>().join(", ");
    let fields = format!(
        "{}: {fields}",
        cx.text("admin.identity.platformSetup.credentials")
    );
    let one = platform.clone();
    let start = Button::new(SharedString::from(format!("set-up {}", platform.platform)))
        .outline()
        .label(cx.text("admin.identity.platformSetup.setUp"))
        .on_click(cx.listener(move |board, _, window, cx| set_up(board, &one, window, cx)))
        .named(format!("set-up {}", platform.platform));
    let name = platform_name(&platform.platform, cx);
    block(
        name,
        Some(fields.into()),
        vec![start.into_any_element()],
        cx,
    )
    .child(row().flex_wrap().gap(px(6.)).children(chips))
    .into_any_element()
}

/// An installation, beside the list: how it stands, what to enter on the platform, and its credentials.
struct One {
    id: String,
}
struct Whole {
    one: Installation,
    platform: Option<Platform>,
}

fn update(one: &Installation) -> PlatformInstallationUpdateInput {
    PlatformInstallationUpdateInput {
        id: one.id.clone(),
        ..Default::default()
    }
}

impl Sheet for One {
    type Read = Whole;
    const FOLLOWS: &'static [&'static str] = FOLLOWS;

    fn read(&self, _: &Route, cx: &App) -> Reading<Whole> {
        let (id, lost) = (
            self.id.clone(),
            cx.text("admin.identity.platformSetup.missing"),
        );
        reading(move |api| {
            let input = PlatformInstallationListInput::default();
            let all = api.call::<PlatformInstallationList>(&input)?;
            let one = all
                .into_iter()
                .find(|one| one.id == id)
                .ok_or_else(|| gone(lost))?;
            let platforms = api.call::<PlatformList>(&PlatformListInput::default())?;
            Ok(Whole {
                platform: platforms
                    .into_iter()
                    .find(|entry| entry.platform == one.platform),
                one,
            })
        })
    }
    fn title(&self, read: Option<&Whole>, _: &App) -> SharedString {
        read.map(|read| name_of(&read.one).into())
            .unwrap_or_default()
    }
    fn draw(_: &Board<Self>, read: &Whole, _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        Body::Parts(vec![
            draw_standing(read, cx),
            draw_configuration(read, cx),
            draw_credentials(read, cx),
            draw_ending(&read.one, cx),
        ])
    }
}

fn draw_standing(read: &Whole, cx: &mut Context<Board<One>>) -> AnyElement {
    let one = &read.one;
    let (words, tone) = standing(one, cx);
    let mut rows = vec![
        (
            cx.text("admin.identity.platformSetup.appName"),
            one.app_name.clone().into(),
        ),
        (
            cx.text("admin.identity.platformSetup.platform"),
            platform_name(&one.platform, cx),
        ),
    ];
    if let Some(connection) = &one.connection {
        let said = match connection.state.as_str() {
            "connected" => {
                let since = when(connection.since.map(|at| at as f64), cx);
                with("admin.identity.platformSetup.connected", "time", since, cx)
            }
            "reconnecting" => {
                let reason = connection.reason.as_deref().unwrap_or("unknown");
                let reason = format!("admin.identity.platformSetup.reason.{reason}");
                let reason = cx.text(&reason).to_string();
                with(
                    "admin.identity.platformSetup.reconnecting",
                    "reason",
                    reason,
                    cx,
                )
            }
            _ => cx.text("admin.identity.platformSetup.connectionOff"),
        };
        rows.push((cx.text("admin.identity.platformSetup.connection"), said));
    }
    let notes = one
        .connection
        .as_ref()
        .and_then(|connection| connection.notes.as_ref());
    let notes = notes.into_iter().flatten().map(|id| {
        let words = cx.text(&format!("admin.identity.platformSetup.note.{id}"));
        note("info", words, Tone::Look, cx)
    });
    let revoked = (one.reason.as_deref() == Some("revoked")).then(|| {
        let time = when(one.revoked_at.map(|at| at as f64), cx);
        let words = with("admin.identity.platformSetup.revoked", "time", time, cx);
        note("warning", words, Tone::Bad, cx)
    });
    let bot = match &one.bot_user_id {
        Some(id) => with("admin.identity.platformSetup.identified", "id", id, cx),
        None => cx.text("admin.identity.platformSetup.unidentified"),
    };
    let chip = state(words, tone, cx).into_any_element();
    block(
        cx.text("admin.identity.platformSetup.status"),
        Some(bot),
        vec![chip],
        cx,
    )
    .children(revoked)
    .child(facts(rows, cx))
    .children(notes)
    .into_any_element()
}

/// What is entered on the platform, so that it knows the workspace.
fn draw_configuration(read: &Whole, cx: &mut Context<Board<One>>) -> AnyElement {
    let one = &read.one;
    let platform = read.platform.as_ref();
    let mut actions: Parts = vec![];
    if platform.is_some_and(|platform| platform.private_pairing == Some(true)) {
        let (on, input) = (one.private_channel_messages == Some(true), update(one));
        let label = if on {
            "admin.platforms.private.stop"
        } else {
            "admin.platforms.private.start"
        };
        actions.push(also("private", label, cx, move |board, window, cx| {
            let mut input = input.clone();
            input.private_channel_messages = Some(!on);
            board.act("ui.saved", window, cx, move |api| {
                api.call::<PlatformInstallationUpdate>(&input)
            });
        }));
    }
    let manifest = serde_json::to_string_pretty(&one.manifest).unwrap_or_default();
    let address = match (&one.request_url, platform) {
        (Some(address), _) => column()
            .gap(px(4.))
            .child(quiet(cx.text("admin.identity.platformSetup.address"), cx))
            .child(copied("copy-address", address.clone(), cx))
            .into_any_element(),
        (None, Some(platform)) if platform.kept_connection == Some(true) => {
            let name = platform_name(&platform.platform, cx);
            let words = "admin.identity.platformSetup.keptConnection";
            quiet(with(words, "platform", name, cx), cx).into_any_element()
        }
        (None, _) => {
            let field = platform.and_then(|platform| platform.installation_from.as_ref());
            let field = field.map(|field| credential_name(&one.platform, field, cx));
            let words = "admin.identity.platformSetup.addressLater";
            quiet(with(words, "field", field.unwrap_or_default(), cx), cx).into_any_element()
        }
    };
    let words = cx.text("admin.identity.platformSetup.copyInstructions");
    block(
        cx.text("admin.identity.platformSetup.configuration"),
        Some(words),
        actions,
        cx,
    )
    .child(address)
    .child(quiet(cx.text("admin.identity.platformSetup.manifest"), cx))
    .child(copied("copy-manifest", manifest, cx))
    .into_any_element()
}

fn draw_credentials(read: &Whole, cx: &mut Context<Board<One>>) -> AnyElement {
    let one = &read.one;
    let rows = one.credentials.iter().map(|field| {
        let value = match (field.set, &field.value) {
            (true, Some(value)) => with("admin.identity.platformSetup.setTo", "value", value, cx),
            (true, None) => cx.text("admin.identity.platformSetup.set"),
            (false, _) => cx.text("admin.identity.platformSetup.notSet"),
        };
        (credential_name(&one.platform, &field.id, cx), value)
    });
    let rows = rows.collect();
    let (fields, input) = (one.credentials.clone(), update(one));
    let platform = one.platform.clone();
    let identifies = read
        .platform
        .as_ref()
        .is_some_and(|entry| entry.supports.identify);
    let enter = first(
        "credentials",
        "admin.platforms.enter",
        cx,
        move |board, window, cx| {
            ask_credentials(
                board,
                &platform,
                &fields,
                identifies,
                input.clone(),
                window,
                cx,
            );
        },
    );
    let name = platform_name(&one.platform, cx);
    let words = with(
        "admin.identity.platformSetup.identifyOnSave",
        "platform",
        name,
        cx,
    );
    let words = Some(words).filter(|_| identifies);
    block(
        cx.text("admin.identity.platformSetup.credentials"),
        words,
        vec![enter],
        cx,
    )
    .child(facts(rows, cx))
    .into_any_element()
}
/// A secret is entered and never shown: a field left empty keeps what is held.
fn ask_credentials(
    board: &mut Board<One>,
    platform: &str,
    fields: &[Credential],
    identifies: bool,
    input: PlatformInstallationUpdateInput,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    // A form's fields are named in the code, and a platform's in what the workspace answers.
    const NAMES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let ids: Vec<_> = NAMES
        .into_iter()
        .zip(fields.iter().map(|field| field.id.clone()))
        .collect();
    let form = Form::new(window, cx, |form| {
        form.note("admin.platforms.keep");
        for (name, field) in NAMES.into_iter().zip(fields) {
            if field.secret {
                form.secret(name, "");
            } else {
                form.line(name, "", field.value.as_deref().unwrap_or_default());
            }
            let label = credential_name(platform, &field.id, form.app());
            form.called(label);
        }
        if !identifies {
            form.line("bot", "admin.platforms.bot", "");
        }
    });
    let ask = asking(
        "admin.identity.platformSetup.credentials",
        "admin.identity.platformSetup.save",
        cx,
    );
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let entered = ids.iter();
        let entered = entered.filter_map(|(name, id)| Some((id.clone(), given.some(name)?)));
        let entered: BTreeMap<_, _> = entered.collect();
        let mut input = input.clone();
        input.credentials = Some(entered).filter(|entered| !entered.is_empty());
        input.bot_user_id = given.some("bot");
        api.call::<PlatformInstallationUpdate>(&input)
    });
}

fn draw_ending(one: &Installation, cx: &mut Context<Board<One>>) -> AnyElement {
    let off = one.state == "off";
    let input = update(one);
    let turn = if off {
        "admin.identity.platformSetup.turnOn"
    } else {
        "admin.identity.platformSetup.turnOff"
    };
    let turn = also("turn", turn, cx, move |board, window, cx| {
        let mut input = input.clone();
        input.state = Some(if off { "on" } else { "off" }.into());
        board.act("ui.saved", window, cx, move |api| {
            api.call::<PlatformInstallationUpdate>(&input)
        });
    });
    let (id, name) = (one.id.clone(), name_of(one));
    let remove = also(
        "remove",
        "admin.identity.platformSetup.remove",
        cx,
        move |board, window, cx| {
            let words = (
                with("admin.identity.sso.removeTitle", "name", &name, cx),
                cx.text("admin.identity.platformSetup.removeNote"),
                cx.text("admin.identity.platformSetup.remove"),
            );
            let id = id.clone();
            board.sure(words, true, "admin.deleted", window, cx, move |api| {
                let id = id.clone();
                api.call::<PlatformInstallationRemove>(&PlatformInstallationRemoveInput { id })
            });
        },
    );
    row()
        .gap(px(8.))
        .child(turn)
        .child(remove)
        .into_any_element()
}

//! Apps, Web and mobile apps: the organization's other tools that sign its members in with the workspace.

use crate::{
    common::*,
    security::sso::{on_chip, on_words},
};
use ows_api::identity::{
    SsoappCreate, SsoappCreateInput, SsoappList, SsoappListInput, SsoappListOutput, SsoappRemove,
    SsoappRemoveInput, SsoappRotate, SsoappRotateInput, SsoappRotateOutput, SsoappUpdate,
    SsoappUpdateInput, ssoapp_list::App as Tool,
};

const CLAIMS: [(&str, &str); 3] = [
    ("profile", "admin.identity.sso.claimProfile"),
    ("email", "admin.identity.sso.claimEmail"),
    ("groups", "admin.identity.sso.claimGroups"),
];
/// Tools that are known: what each is called, whether it wants the groups too, and where it takes members back to.
const KNOWN: [(&str, bool, &str); 6] = [
    (
        "GitLab",
        true,
        "https://gitlab.example.com/users/auth/openid_connect/callback",
    ),
    (
        "Grafana",
        true,
        "https://grafana.example.com/login/generic_oauth",
    ),
    (
        "Gitea / Forgejo",
        true,
        "https://git.example.com/user/oauth2/OpenWorkspace/callback",
    ),
    (
        "Outline",
        false,
        "https://wiki.example.com/auth/oidc.callback",
    ),
    (
        "Nextcloud",
        true,
        "https://cloud.example.com/apps/user_oidc/code",
    ),
    ("Sentry", false, "https://sentry.example.com/auth/sso/"),
];

pub struct WebApps {
    list: Entity<Records<Tool>>,
}
fn receives(tool: &Tool, cx: &App) -> SharedString {
    let names = CLAIMS
        .iter()
        .filter(|(claim, _)| tool.claims.iter().any(|one| one == claim));
    let names = names.map(|(_, name)| cx.text(name).to_string());
    let names = names.collect::<Vec<_>>().join(" \u{b7} ");
    if names.is_empty() {
        cx.text("admin.identity.sso.onlyWho")
    } else {
        names.into()
    }
}

impl Made for WebApps {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let edit = on_one(cx, |board, one, window, cx| {
            ask_tool(board, Some(one), window, cx)
        });
        let (stop, start) = (on_one(cx, turn), on_one(cx, turn));
        let (rotate, remove) = (on_one(cx, rotate), on_one(cx, remove));
        let list = cx.new(|cx| {
            Records::<Tool>::new(
                |tool| tool.id.clone(),
                |api, _| {
                    Ok(api
                        .call::<SsoappList>(&SsoappListInput::default())?
                        .apps
                        .into())
                },
                window,
                cx,
            )
            .column("admin.identity.sso.name", |one, _| one.name.clone().into())
            .drawn(|one, cx| {
                two(
                    one.name.clone(),
                    one.redirect_uris.first().cloned().unwrap_or_default(),
                    cx,
                )
            })
            .column("admin.identity.sso.receives", receives)
            .wide(230.)
            .column("admin.identity.sso.kind", |one, cx| {
                cx.text(if one.kind == "public" {
                    "admin.identity.sso.public"
                } else {
                    "admin.identity.sso.confidential"
                })
            })
            .wide(170.)
            .column("admin.identity.sso.lastSignIn", |one, cx| {
                one.used_at.map_or_else(
                    || cx.text("admin.identity.sa.never"),
                    |at| when(Some(at), cx),
                )
            })
            .by(|one| one.used_at.unwrap_or_default())
            .wide(140.)
            .column("admin.identity.sso.people", |one, _| {
                one.people.to_string().into()
            })
            .by(|one| one.people as f64)
            .wide(70.)
            .column("admin.identity.sa.state", |one, cx| {
                on_words(one.state == "active", cx)
            })
            .drawn(|one, cx| on_chip(one.state == "active", cx))
            .wide(80.)
            .act("edit", "edit", "admin.identity.sa.edit", edit)
            .act("rotate", "key", "admin.identity.sso.rotate", rotate)
            .may(|one, _| one.kind == "confidential")
            .act("turn-off", "block", "admin.identity.sso.turnOff", stop)
            .may(|one, _| one.state == "active")
            .act(
                "turn-on",
                "check_circle",
                "admin.identity.sso.turnOn",
                start,
            )
            .may(|one, _| one.state != "active")
            .act("remove", "delete", "admin.identity.sso.remove", remove)
            .says(
                "apps",
                "admin.identity.sso.none",
                Some("admin.identity.sso.lead"),
            )
            .follows(&["identity.sso"], cx)
        });
        Self { list }
    }
}

fn turn(
    board: &mut Board<WebApps>,
    one: Tool,
    window: &mut Window,
    cx: &mut Context<Board<WebApps>>,
) {
    let (name, stops) = (one.name.clone(), one.state == "active");
    let work = move |api: &Api| {
        api.call::<SsoappUpdate>(&SsoappUpdateInput {
            id: one.id.clone(),
            expected_version: one.version,
            state: Some(if stops { "disabled" } else { "active" }.into()),
            ..Default::default()
        })
    };
    if !stops {
        return board.act("ui.saved", window, cx, work);
    }
    let words = (
        with("admin.webApps.off.title", "name", &name, cx),
        cx.text("admin.webApps.off.lead"),
        cx.text("admin.identity.sso.turnOff"),
    );
    board.sure(words, true, "ui.saved", window, cx, work);
}
fn remove(
    board: &mut Board<WebApps>,
    one: Tool,
    window: &mut Window,
    cx: &mut Context<Board<WebApps>>,
) {
    let words = (
        with("admin.identity.sso.removeTitle", "name", &one.name, cx),
        with("admin.identity.sso.removeNotice", "name", &one.name, cx),
        cx.text("admin.identity.sso.remove"),
    );
    board.sure(words, true, "admin.deleted", window, cx, move |api| {
        api.call::<SsoappRemove>(&SsoappRemoveInput { id: one.id.clone() })
    });
}
fn rotate(
    board: &mut Board<WebApps>,
    one: Tool,
    window: &mut Window,
    cx: &mut Context<Board<WebApps>>,
) {
    let title = with("admin.identity.sso.rotateTitle", "name", &one.name, cx);
    let words = with("admin.identity.sso.rotateNotice", "name", &one.name, cx);
    let form = Form::new(window, cx, |form| {
        form.note_of(words);
    });
    let ask = asking_twice(title, "admin.identity.sso.rotate", cx);
    let work = move |api: &Api, _: &Given| {
        api.call::<SsoappRotate>(&SsoappRotateInput { id: one.id.clone() })
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        show_issued(made, window, cx);
    });
}
/// What has to be entered in the tool.
fn show_issued(made: SsoappRotateOutput, window: &mut Window, cx: &mut App) {
    let title = with("admin.identity.sso.issuedTitle", "name", &made.app.name, cx);
    let once = cx.text(if made.secret.is_some() {
        "admin.identity.sso.secretOnce"
    } else {
        "admin.identity.sso.publicIssued"
    });
    let how = cx.text("admin.identity.sso.howToConfigure");
    let secret = made.secret.unwrap_or_default();
    let values = vec![
        ("copy-id", "admin.identity.sa.clientId", made.app.id),
        ("copy-secret", "admin.identity.sa.clientSecret", secret),
        ("copy-issuer", "admin.identity.sso.issuerLabel", made.issuer),
        (
            "copy-discovery",
            "admin.identity.sso.discoveryUrl",
            made.discovery,
        ),
    ];
    handed(title, format!("{once} {how}"), values, window, cx);
}

/// A new tool begins with one that is known, or with nothing.
fn choose_tool(board: &mut Board<WebApps>, window: &mut Window, cx: &mut Context<Board<WebApps>>) {
    let form = Form::new(window, cx, |form| {
        let custom = form.app().text("admin.identity.sso.templateCustom");
        let mut tools = vec![Choice::from(("custom", custom))];
        tools.extend(KNOWN.iter().map(|(name, ..)| Choice::from((*name, *name))));
        form.open("tool", "admin.identity.sso.template", "custom", tools);
    });
    let ask = asking("admin.identity.sso.add", "admin.next", cx);
    let work = |_: &Api, given: &Given| Ok(given.text("tool"));
    board.ask_then(ask, form, window, cx, work, |board, tool, window, cx| {
        let known = KNOWN.iter().find(|(name, ..)| *name == tool);
        let mut claims = vec!["profile".to_owned(), "email".to_owned()];
        if known.is_some_and(|(_, groups, _)| *groups) {
            claims.push("groups".into());
        }
        let begin = Tool {
            name: known
                .map(|(name, ..)| (*name).to_owned())
                .unwrap_or_default(),
            claims,
            kind: "confidential".into(),
            ..Default::default()
        };
        let hint = known.map_or("https://", |(.., address)| address);
        ask_details(board, None, &begin, hint, window, cx);
    });
}
fn ask_tool(
    board: &mut Board<WebApps>,
    one: Option<Tool>,
    window: &mut Window,
    cx: &mut Context<Board<WebApps>>,
) {
    match one {
        Some(one) => ask_details(board, Some(one.clone()), &one, "https://", window, cx),
        None => choose_tool(board, window, cx),
    }
}
fn ask_details(
    board: &mut Board<WebApps>,
    one: Option<Tool>,
    begin: &Tool,
    hint: &'static str,
    window: &mut Window,
    cx: &mut Context<Board<WebApps>>,
) {
    let form = Form::new(window, cx, |form| {
        let claims = CLAIMS.map(|(claim, name)| Choice::from((claim, form.app().text(name))));
        form.line("name", "admin.identity.sso.name", &begin.name)
            .needed()
            .line(
                "home",
                "admin.identity.sso.homePage",
                begin.uri.as_deref().unwrap_or_default(),
            )
            .lines(
                "back",
                "admin.identity.sso.redirectUris",
                &begin.redirect_uris.join("\n"),
            )
            .needed()
            .hint(hint)
            .help("admin.identity.sso.addressesNote")
            .lines(
                "out",
                "admin.identity.sso.logoutUris",
                &begin.logout_uris.join("\n"),
            )
            .ticks(
                "claims",
                "admin.identity.sso.receives",
                begin.claims.clone(),
                claims.into(),
            )
            .help("admin.identity.sso.receivesNote");
        if one.is_none() {
            let kinds = ["confidential", "public"].map(|kind| {
                let id = format!("admin.identity.sso.{kind}");
                let note = form.app().text(&format!("{id}Note"));
                Choice::from((kind, form.app().text(&id))).with(note)
            });
            form.open("kind", "admin.identity.sso.kind", &begin.kind, kinds.into());
        }
    });
    let (title, action) = match &one {
        Some(one) => (
            with("admin.identity.sa.editTitle", "name", &one.name, cx),
            "admin.save",
        ),
        None => (cx.text("admin.identity.sso.add"), "admin.identity.sso.add"),
    };
    let ask = Ask::new(title, cx.text(action)).width(580.);
    let work = move |api: &Api, given: &Given| {
        let addresses = |name: &str| -> Vec<String> {
            given
                .text(name)
                .split_whitespace()
                .map(Into::into)
                .collect()
        };
        match &one {
            Some(one) => api
                .call::<SsoappUpdate>(&SsoappUpdateInput {
                    id: one.id.clone(),
                    expected_version: one.version,
                    name: given.some("name"),
                    uri: Some(given.text("home")),
                    redirect_uris: Some(addresses("back")),
                    logout_uris: Some(addresses("out")),
                    claims: Some(given.many("claims")),
                    state: None,
                })
                .map(|_| None),
            None => {
                let made = api.call::<SsoappCreate>(&SsoappCreateInput {
                    name: given.text("name"),
                    uri: given.some("home"),
                    redirect_uris: addresses("back"),
                    logout_uris: Some(addresses("out")),
                    claims: Some(given.many("claims")),
                    kind: given.some("kind"),
                })?;
                Ok(Some(SsoappRotateOutput {
                    app: made.app,
                    secret: made.secret,
                    issuer: made.issuer,
                    discovery: made.discovery,
                }))
            }
        }
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        toast(cx.text("ui.saved"), window, cx);
        if let Some(made) = made {
            show_issued(made, window, cx);
        }
    });
}

impl Sheet for WebApps {
    type Read = SsoappListOutput;

    fn read(&self, _: &Route, _: &App) -> Reading<SsoappListOutput> {
        reading(|api| api.call::<SsoappList>(&SsoappListInput::default()))
    }
    fn title(&self, _: Option<&SsoappListOutput>, cx: &App) -> SharedString {
        cx.text("admin.page.apps.web")
    }
    fn actions(_: &Board<Self>, _: &SsoappListOutput, cx: &mut Context<Board<Self>>) -> Parts {
        vec![first("add", "admin.identity.sso.add", cx, choose_tool)]
    }
    fn draw(
        board: &Board<Self>,
        found: &SsoappListOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let discovery = format!("{}/.well-known/openid-configuration", found.issuer);
        let above = vec![
            lead("admin.identity.sso.lead", cx),
            quiet(cx.text("admin.identity.sso.discoveryUrl"), cx).into_any_element(),
            copied("copy-discovery", discovery, cx).into_any_element(),
        ];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

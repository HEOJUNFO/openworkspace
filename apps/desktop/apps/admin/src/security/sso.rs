//! Security, Single sign-on: the organization's own services that sign its members in, and what each of them is told.

use crate::common::*;
use ows_api::identity::{
    SsoProviderCreate, SsoProviderCreateInput, SsoProviderList, SsoProviderListInput,
    SsoProviderRemove, SsoProviderRemoveInput, SsoProviderUpdate, SsoProviderUpdateInput,
    sso_provider_get::Provider,
};

pub struct Providers {
    list: Entity<Records<Provider>>,
}

fn protocol(provider: &Provider, cx: &App) -> SharedString {
    cx.text(if provider.protocol == "saml" {
        "admin.identity.ssoPage.protocolSaml"
    } else {
        "admin.identity.ssoPage.protocolOidc"
    })
}

impl Made for Providers {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let show = |provider: &Provider, window: &mut Window, cx: &mut App| {
            show_setup(provider, window, cx);
        };
        let change = on_one(cx, |board, one, window, cx| {
            ask_provider(board, Some(one), window, cx)
        });
        let (stop, start) = (on_one(cx, turn), on_one(cx, turn));
        let remove = on_one(cx, remove);
        let list = cx.new(|cx| {
            Records::<Provider>::new(
                |provider| provider.id.clone(),
                |api, _| {
                    let answer = api.call::<SsoProviderList>(&SsoProviderListInput::default())?;
                    Ok(answer.providers.into())
                },
                window,
                cx,
            )
            .column("admin.identity.sso.name", |one, _| one.name.clone().into())
            .drawn(|one, cx| {
                let from = one.issuer.as_ref().or(one.idp_entity_id.as_ref());
                two(one.name.clone(), from.cloned().unwrap_or_default(), cx)
            })
            .column("admin.identity.ssoPage.protocol", protocol)
            .wide(140.)
            .column("admin.identity.ssoPage.domains", |one, _| {
                one.domains.join(", ").into()
            })
            .wide(200.)
            .column("admin.identity.sa.state", |one, cx| {
                on_words(one.enabled, cx)
            })
            .drawn(|one, cx| on_chip(one.enabled, cx))
            .wide(90.)
            .opens(show)
            .act(
                "setup",
                "info",
                "admin.identity.ssoPage.setup",
                |all, window, cx| {
                    for one in all {
                        show_setup(&one, window, cx);
                    }
                },
            )
            .act("edit", "edit", "admin.identity.sa.edit", change)
            .act("turn-off", "block", "admin.identity.sso.turnOff", stop)
            .may(|one, _| one.enabled)
            .act(
                "turn-on",
                "check_circle",
                "admin.identity.sso.turnOn",
                start,
            )
            .may(|one, _| !one.enabled)
            .act("remove", "delete", "admin.identity.sso.remove", remove)
            .says(
                "login",
                "admin.identity.ssoPage.noneProviders",
                Some("admin.identity.ssoPage.providersLead"),
            )
            .follows(&["identity.sso"], cx)
        });
        Self { list }
    }
}

pub fn on_words(on: bool, cx: &App) -> SharedString {
    cx.text(if on {
        "admin.identity.sso.on"
    } else {
        "admin.identity.sso.off"
    })
}
pub fn on_chip(on: bool, cx: &App) -> AnyElement {
    chip_in(
        on_words(on, cx),
        if on { Tone::Good } else { Tone::Plain },
        cx,
    )
}

/// What the other side has to be told, to copy there.
fn show_setup(provider: &Provider, window: &mut Window, cx: &mut App) {
    let title = with(
        "admin.identity.ssoPage.setupTitle",
        "name",
        &provider.name,
        cx,
    );
    let saml = provider.protocol == "saml";
    let lead = cx.text(if saml {
        "admin.identity.ssoPage.samlSetupLead"
    } else {
        "admin.identity.ssoPage.oidcSetupLead"
    });
    let value = |value: &Option<String>| value.clone().unwrap_or_default();
    let values = vec![
        (
            "copy-entity",
            "admin.identity.ssoPage.spEntityId",
            value(&provider.sp_entity_id),
        ),
        (
            "copy-acs",
            "admin.identity.ssoPage.acsUrl",
            value(&provider.acs_url),
        ),
        (
            "copy-metadata",
            "admin.identity.ssoPage.metadataUrl",
            value(&provider.metadata_url),
        ),
        (
            "copy-callback",
            "admin.identity.ssoPage.callbackUrl",
            value(&provider.callback_url),
        ),
        (
            "copy-certificate",
            "admin.sso.certificate",
            value(&provider.certificate_fingerprint),
        ),
    ];
    handed(title, lead, values, window, cx);
}

fn turn(
    board: &mut Board<Providers>,
    one: Provider,
    window: &mut Window,
    cx: &mut Context<Board<Providers>>,
) {
    let (name, enabled) = (one.name.clone(), !one.enabled);
    let work = move |api: &Api| {
        api.call::<SsoProviderUpdate>(&SsoProviderUpdateInput {
            id: one.id.clone(),
            expected_version: one.version,
            enabled: Some(enabled),
            ..Default::default()
        })
    };
    if enabled {
        return board.act("ui.saved", window, cx, work);
    }
    let words = (
        with("admin.sso.off.title", "name", &name, cx),
        cx.text("admin.sso.off.lead"),
        cx.text("admin.identity.sso.turnOff"),
    );
    board.sure(words, true, "ui.saved", window, cx, work);
}
fn remove(
    board: &mut Board<Providers>,
    one: Provider,
    window: &mut Window,
    cx: &mut Context<Board<Providers>>,
) {
    let words = (
        with("admin.identity.sso.removeTitle", "name", &one.name, cx),
        with(
            "admin.identity.ssoPage.removeProviderNotice",
            "name",
            &one.name,
            cx,
        ),
        cx.text("admin.identity.sso.remove"),
    );
    board.sure(words, true, "admin.deleted", window, cx, move |api| {
        api.call::<SsoProviderRemove>(&SsoProviderRemoveInput { id: one.id.clone() })
    });
}

fn ask_provider(
    board: &mut Board<Providers>,
    one: Option<Provider>,
    window: &mut Window,
    cx: &mut Context<Board<Providers>>,
) {
    let before = one.clone().unwrap_or(Provider {
        protocol: "saml".into(),
        enabled: true,
        ..Default::default()
    });
    let held = before.has_client_secret == Some(true);
    let form = Form::new(window, cx, |form| {
        let protocols = [("saml", "Saml"), ("oidc", "Oidc")].map(|(protocol, name)| {
            let id = format!("admin.identity.ssoPage.protocol{name}");
            let lead = form.app().text(&format!("{id}Note"));
            Choice::from((protocol, form.app().text(&id))).with(lead)
        });
        if one.is_none() {
            let label = "admin.identity.ssoPage.protocol";
            form.open("protocol", label, "saml", protocols.into());
        }
        let scopes = before.scopes.clone();
        let scopes =
            scopes.unwrap_or_else(|| ["openid", "profile", "email"].map(Into::into).into());
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        form.line("name", "admin.identity.sso.name", &before.name)
            .needed()
            .line(
                "domains",
                "admin.identity.ssoPage.domains",
                &before.domains.join(", "),
            )
            .needed()
            .hint("acme.example")
            .help("admin.identity.ssoPage.domainsNote");
        // A provider keeps its protocol, so only the fields of that one are there.
        let oidc = one.is_none() || before.protocol == "oidc";
        let saml = one.is_none() || before.protocol == "saml";
        let asked = |form: &mut Making<'_, '_>, protocol: &'static [&'static str]| {
            if one.is_none() {
                form.when("protocol", protocol);
            }
        };
        if oidc {
            form.line(
                "issuer",
                "admin.identity.sso.issuerLabel",
                &text(&before.issuer),
            )
            .needed()
            .hint("https://idp.acme.example");
            asked(form, &["oidc"]);
            form.line(
                "client",
                "admin.identity.sa.clientId",
                &text(&before.client_id),
            )
            .needed();
            asked(form, &["oidc"]);
            form.secret("secret", "admin.identity.ssoPage.clientSecretOptional");
            if held {
                form.help("admin.identity.ssoPage.secretKeepHint");
            }
            asked(form, &["oidc"]);
            if held {
                form.yes("clear", "admin.identity.ssoPage.clearSecret", false);
            }
            form.line("scopes", "admin.identity.ssoPage.scopes", &scopes.join(" "));
            asked(form, &["oidc"]);
        }
        if saml {
            form.line(
                "entity",
                "admin.identity.ssoPage.idpEntityId",
                &text(&before.idp_entity_id),
            )
            .needed()
            .hint("https://idp.acme.example/metadata");
            asked(form, &["saml"]);
            form.line(
                "address",
                "admin.identity.ssoPage.ssoUrl",
                &text(&before.sso_url),
            )
            .needed()
            .hint("https://idp.acme.example/sso");
            asked(form, &["saml"]);
            form.lines("certificate", "admin.identity.ssoPage.certificate", "")
                .hint("-----BEGIN CERTIFICATE-----");
            if one.is_some() {
                form.help("admin.identity.ssoPage.certKeepHint");
            } else {
                form.needed();
            }
            asked(form, &["saml"]);
        }
        form.yes(
            "enabled",
            "admin.identity.ssoPage.enableNow",
            before.enabled,
        );
    });
    let title = match &one {
        Some(one) => with("admin.identity.sa.editTitle", "name", &one.name, cx),
        None => cx.text("admin.identity.ssoPage.addProvider"),
    };
    let ask = Ask::new(title, cx.text("admin.save")).width(560.);
    let new = one.is_none();
    let work = move |api: &Api, given: &Given| {
        let scopes = given.text("scopes");
        let scopes: Vec<String> = scopes.split_whitespace().map(Into::into).collect();
        let scopes = Some(scopes).filter(|scopes| !scopes.is_empty());
        let answer = match &one {
            Some(one) => {
                let clear = given.yes("clear").then_some(true);
                api.call::<SsoProviderUpdate>(&SsoProviderUpdateInput {
                    id: one.id.clone(),
                    expected_version: one.version,
                    name: given.some("name"),
                    domains: Some(given.apart("domains")),
                    enabled: Some(given.yes("enabled")),
                    issuer: given.some("issuer"),
                    client_id: given.some("client"),
                    client_secret: given.some("secret").filter(|_| clear.is_none()),
                    clear_client_secret: clear,
                    scopes,
                    idp_entity_id: given.some("entity"),
                    sso_url: given.some("address"),
                    certificate: given.some("certificate"),
                })?
            }
            None => api.call::<SsoProviderCreate>(&SsoProviderCreateInput {
                protocol: given.text("protocol"),
                name: given.text("name"),
                domains: given.apart("domains"),
                enabled: Some(given.yes("enabled")),
                issuer: given.some("issuer"),
                client_id: given.some("client"),
                client_secret: given.some("secret"),
                scopes,
                idp_entity_id: given.some("entity"),
                sso_url: given.some("address"),
                certificate: given.some("certificate"),
            })?,
        };
        Ok(answer)
    };
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        move |board, saved, window, cx| {
            board.touched(cx);
            toast(cx.text("ui.saved"), window, cx);
            if new {
                show_setup(&saved, window, cx);
            }
        },
    );
}

impl Sheet for Providers {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.sso")
    }
    fn actions(_: &Board<Self>, (): &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![
            also("apps", "admin.sso.apps", cx, |_, window, cx| {
                go("apps.web", window, cx)
            }),
            first(
                "add",
                "admin.identity.ssoPage.addProvider",
                cx,
                |board, window, cx| {
                    ask_provider(board, None, window, cx);
                },
            ),
        ]
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let above = vec![lead("admin.identity.ssoPage.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

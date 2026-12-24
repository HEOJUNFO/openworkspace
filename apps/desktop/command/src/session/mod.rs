//! Who the commands call as. The terminal signs in as an app does, with the device flow of RFC 8628, and keeps its
//! tokens in the same file as the other command line: whichever a person installs goes on with the other's sign-in.

pub mod send;

use crate::{
    arguments::Arguments,
    capability,
    outcome::{Outcome, Trouble, code},
    terminal::{Body, Terminal},
    value,
};
use send::{Answer, call, form, metadata, read};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::env;
use url::Url;

pub const SIGNED_IN: &str = "cli.json";
pub const SET_UP: &str = "setup.json";
const DEVICE: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// What `login` keeps between commands.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    server: String,
    client_id: String,
    access_token: String,
    refresh_token: String,
    /// When the access token runs out, in milliseconds since 1970.
    expires_at: i64,
    scope: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    organization: Option<String>,
}

/// The session a set-up link started, kept as the terminal's sign-in until `login` or `logout`.
#[derive(Clone, Serialize, Deserialize)]
pub struct SetUp {
    pub server: String,
    pub cookie: String,
}

/// A signed-in person, the set-up's administrator, or with neither the local person of a workspace of one's own.
pub struct Session {
    pub server: String,
    stored: Option<Stored>,
    set_up: Option<SetUp>,
}

impl Session {
    pub fn of(terminal: &Terminal) -> Outcome<Self> {
        if let Some(stored) = terminal.read::<Stored>(SIGNED_IN) {
            return Ok(Self::signed_in(stored));
        }
        if let Some(set_up) = terminal.read::<SetUp>(SET_UP) {
            return Ok(Self::setting_up(set_up));
        }
        let server = given_server();
        origin(&server)?;
        Ok(Self {
            server,
            stored: None,
            set_up: None,
        })
    }
    fn signed_in(stored: Stored) -> Self {
        Self {
            server: stored.server.clone(),
            stored: Some(stored),
            set_up: None,
        }
    }
    pub fn setting_up(set_up: SetUp) -> Self {
        Self {
            server: set_up.server.clone(),
            stored: None,
            set_up: Some(set_up),
        }
    }
    /// The organization this terminal signed in to, as it was named then.
    pub fn organization(&self) -> Option<&str> {
        self.stored.as_ref()?.organization.as_deref()
    }
    pub fn at(&self, path: &str) -> Url {
        at(&self.server, path)
    }
}

/// An address on a server whose own address was checked.
fn at(server: &str, path: &str) -> Url {
    Url::parse(server)
        .and_then(|server| server.join(path))
        .expect("a checked address")
}

fn given_server() -> String {
    env::var("WORKSPACE_SERVER")
        .ok()
        .filter(|server| !server.is_empty())
        .unwrap_or_else(|| "http://127.0.0.1:3010".into())
}

pub fn origin(server: &str) -> Outcome<String> {
    let url = Url::parse(server)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https") && url.has_host());
    url.map(|url| url.origin().ascii_serialization()).ok_or_else(|| {
        Trouble::usage(format!("\"{server}\" is not a valid server address. Use an http:// or https:// URL such as http://127.0.0.1:3010."))
    })
}

/// What OAuth says of a refusal.
fn reason(answer: &Answer) -> String {
    let said = [&answer.body["error_description"], &answer.body["error"]];
    said.into_iter()
        .find(|said| !said.is_null())
        .map_or_else(|| answer.status.to_string(), value::shown)
}

pub fn login(terminal: &Terminal, mut args: Arguments) -> Outcome<u8> {
    terminal.forget(SET_UP);
    let server = origin(&args.value("--server")?.unwrap_or_else(given_server))?;
    let scope = args
        .value("--scope")?
        .unwrap_or_else(|| "read write".into());
    let scope: Vec<_> = scope.split_whitespace().collect();
    let unknown: Vec<_> = scope
        .iter()
        .copied()
        .filter(|scope| !matches!(*scope, "read" | "write" | "administer"))
        .collect();
    if !unknown.is_empty() {
        return Err(Trouble::usage(format!(
            "{} is not a scope: choose among read, write and administer.",
            unknown.join(", ")
        )));
    }
    let scope = scope.join(" ");
    // Without items the terminal asks for its scopes alone, and may do all they cover for the person who approves;
    // with them, only the acts on the resources they name.
    let details = args.value("--authorization-details")?;
    args.nothing_else("Run ows login --help for usage.")?;
    let metadata = metadata(terminal, &server)?;
    let unanswered = |error: String| Trouble::failed(format!("{server} does not answer: {error}"));
    let post = |to: &Value, fields: &[(&str, &str)]| -> Outcome<Answer> {
        let to = Url::parse(value::text(to))
            .map_err(|_| Trouble::failed(format!("{server} did not say how to sign in.")))?;
        read(
            terminal
                .ask("POST", &to, &send::FORM, Body::Text(&form(fields)))
                .map_err(unanswered)?,
        )
    };

    // Registered as an app of its own on each server, the way any program registers (RFC 7591).
    let previous = terminal.read::<Stored>(SIGNED_IN);
    let (client, elsewhere) = match previous {
        Some(stored) if stored.server == server => (stored.client_id, None),
        elsewhere => {
            let app = json!({ "client_name": "Open Workspace CLI", "grant_types": [DEVICE, "refresh_token"], "token_endpoint_auth_method": "none" });
            let to = Url::parse(value::text(&metadata["registration_endpoint"]))
                .map_err(|_| Trouble::failed(format!("{server} did not say how to sign in.")))?;
            let registered = read(
                terminal
                    .ask(
                        "POST",
                        &to,
                        &[("Content-Type", "application/json")],
                        Body::Text(&app.to_string()),
                    )
                    .map_err(unanswered)?,
            )?;
            if !registered.ok() {
                return Err(Trouble::failed(format!(
                    "The server would not register this terminal: {}",
                    reason(&registered)
                )));
            }
            (value::shown(&registered.body["client_id"]), elsewhere)
        }
    };
    let mut fields = vec![("client_id", client.as_str()), ("scope", &scope)];
    fields.extend(
        details
            .as_deref()
            .map(|details| ("authorization_details", details)),
    );
    let device = post(&metadata["device_authorization_endpoint"], &fields)?;
    if !device.ok() {
        return Err(Trouble::failed(format!(
            "The server would not start signing in: {}",
            reason(&device)
        )));
    }
    let device = device.body;
    terminal.out(&format!(
        "To sign in, open {} and enter the code {}",
        value::shown(&device["verification_uri"]),
        value::shown(&device["user_code"])
    ));
    if let Some(address) = device["verification_uri_complete"].as_str() {
        terminal.out(&format!("or open {address}"));
    }
    terminal.out("Waiting for you to confirm it… There you may also trust this terminal for a while, so that what asks you first runs without asking.");

    let seconds =
        |value: &Value, otherwise: f64| (value.as_f64().unwrap_or(otherwise) * 1000.0) as i64;
    let mut interval = seconds(&device["interval"], 5.0);
    let until = terminal.now() + seconds(&device["expires_in"], 600.0);
    let code = value::shown(&device["device_code"]);
    while terminal.now() < until {
        terminal.sleep(interval);
        let polled = post(
            &metadata["token_endpoint"],
            &[
                ("grant_type", DEVICE),
                ("client_id", &client),
                ("device_code", &code),
            ],
        )?;
        if polled.ok() {
            let granted = polled.body;
            let stored = Stored {
                server: server.clone(),
                client_id: client,
                access_token: value::shown(&granted["access_token"]),
                refresh_token: value::shown(&granted["refresh_token"]),
                expires_at: terminal.now() + seconds(&granted["expires_in"], 3600.0),
                scope: granted["scope"].as_str().unwrap_or(&scope).to_owned(),
                organization: None,
            };
            let welcomed = welcome(terminal, stored);
            // One sign-in is kept, so one at another server would go on with nobody left to end it.
            if let Some(left) = elsewhere {
                revoke(terminal, &left);
            }
            return welcomed;
        }
        match polled.body["error"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => interval += 5000,
            Some("access_denied") => {
                return Err(Trouble::new(
                    "Signing in was declined, or your organization does not let this app in.",
                    code::FORBIDDEN,
                ));
            }
            Some("expired_token") => break,
            _ => {
                return Err(Trouble::failed(format!(
                    "Signing in failed: {}",
                    reason(&polled)
                )));
            }
        }
    }
    Err(Trouble::new(
        "The code ran out before it was confirmed. Run login again.",
        code::UNAUTHENTICATED,
    ))
}

/// Keeps a new sign-in and says where it leads.
fn welcome(terminal: &Terminal, stored: Stored) -> Outcome<u8> {
    // Kept at once: its tokens are given only this time.
    terminal.keep(SIGNED_IN, &stored)?;
    let mut session = Session::signed_in(stored);
    let ask = |session: &mut Session, id: &str| {
        call(
            terminal,
            session,
            &send::capability(id),
            Some(&json!({})),
            &[],
        )
        .ok()
        .filter(Answer::ok)
    };
    let organization = ask(&mut session, "organization.organization.get")
        .map(|answer| value::text(&answer.body["name"]).to_owned());
    let connection = ask(&mut session, "identity.connection.get");
    let stored = session.stored.as_mut().expect("signed in");
    stored.organization = organization;
    terminal.keep(SIGNED_IN, stored)?;
    let place = stored
        .organization
        .as_ref()
        .filter(|name| !name.is_empty())
        .map_or_else(String::new, |name| format!(", in {name}"));
    terminal.out(&format!(
        "Signed in to {}{place}, to {}.",
        stored.server,
        stored.scope.replace(' ', ", ")
    ));
    if let Some(until) = connection.and_then(|answer| answer.body["trustedUntil"].as_i64()) {
        terminal.out(&trusted(until));
    }
    Ok(code::OK)
}

fn trusted(until: i64) -> String {
    let until = jiff::Timestamp::from_millisecond(until)
        .unwrap_or_default()
        .strftime("%Y-%m-%dT%H:%M:%S%.3fZ");
    format!(
        "This terminal is trusted until {until}: what would ask you first runs without asking, and what is forbidden stays forbidden. Stop trusting it in My agents."
    )
}

/// Trades the refresh token for new tokens; the old one is spent.
fn refresh(terminal: &Terminal, stored: &mut Stored) -> Outcome {
    // Another command of this terminal may have done it while this one ran.
    if let Some(kept) = terminal.read::<Stored>(SIGNED_IN)
        && kept.server == stored.server
        && kept.refresh_token != stored.refresh_token
    {
        *stored = kept;
        return Ok(());
    }
    let metadata = metadata(terminal, &stored.server)?;
    let to = Url::parse(value::text(&metadata["token_endpoint"]))
        .map_err(|_| Trouble::failed(format!("{} did not say how to sign in.", stored.server)))?;
    let fields = [
        ("grant_type", "refresh_token"),
        ("client_id", &stored.client_id),
        ("refresh_token", &stored.refresh_token),
    ];
    let answer = terminal.ask("POST", &to, &send::FORM, Body::Text(&form(&fields)));
    let renewed = read(answer.map_err(|error| send::unanswered(&stored.server, &error))?)?;
    if !renewed.ok() {
        let said = "This terminal's access ran out or was taken back.";
        let hint = "Run ows login to sign in again.";
        return Err(Trouble::new(format!("unauthenticated: {said}"), code::UNAUTHENTICATED)
            .hint(hint)
            .body(json!({ "code": "unauthenticated", "message": said, "hint": hint, "retryable": false })));
    }
    stored.access_token = value::shown(&renewed.body["access_token"]);
    stored.refresh_token = value::shown(&renewed.body["refresh_token"]);
    stored.expires_at = terminal.now() + renewed.body["expires_in"].as_i64().unwrap_or(3600) * 1000;
    terminal.keep(SIGNED_IN, stored)
}

/// Gives a sign-in back to its server. Revoking the refresh token ends the grant's tokens with it (RFC 7009).
fn revoke(terminal: &Terminal, stored: &Stored) {
    let metadata = metadata(terminal, &stored.server).unwrap_or_default();
    if let Ok(to) = Url::parse(value::text(&metadata["revocation_endpoint"])) {
        let fields = [
            ("client_id", stored.client_id.as_str()),
            ("token", &stored.refresh_token),
            ("token_type_hint", "refresh_token"),
        ];
        let _ = terminal.ask("POST", &to, &send::FORM, Body::Text(&form(&fields)));
    }
}

pub fn logout(terminal: &Terminal, args: Arguments) -> Outcome<u8> {
    args.nothing_else("Run ows logout --help for usage.")?;
    let set_up = terminal.read::<SetUp>(SET_UP);
    if let Some(set_up) = &set_up {
        let origin = origin(&set_up.server)?;
        let headers = [
            ("Cookie", set_up.cookie.as_str()),
            ("Origin", &origin),
            send::CLIENT,
        ];
        let _ = terminal.ask(
            "POST",
            &at(&set_up.server, "/workspace-api/sign-out"),
            &headers,
            Body::None,
        );
    }
    terminal.forget(SET_UP);
    let Some(stored) = terminal.read::<Stored>(SIGNED_IN) else {
        terminal.out(&set_up.map_or_else(
            || "Not signed in.".into(),
            |set_up| format!("Signed out of {}.", set_up.server),
        ));
        return Ok(code::OK);
    };
    revoke(terminal, &stored);
    terminal.forget(SIGNED_IN);
    terminal.out(&format!("Signed out of {}.", stored.server));
    Ok(code::OK)
}

/// `status` and `whoami`: where this terminal is signed in, as whom, with what, and until when it is trusted.
pub fn status(terminal: &Terminal, session: &mut Session, json: bool) -> Outcome<u8> {
    let server = session.server.clone();
    if session.set_up.is_some() {
        return setting_up(terminal, session, json);
    }
    if session.stored.is_none() {
        terminal.out(&if json {
            json!({ "server": server, "signedIn": false }).to_string()
        } else {
            format!("Not signed in to {server}: commands act as the person of a workspace of one's own, or run ows login.")
        });
        return Ok(code::OK);
    }
    let connection = capability::run(
        terminal,
        session,
        "identity.connection.get",
        &json!({}),
        None,
        false,
    )?;
    if json {
        let mut shown = json!({ "server": server, "signedIn": true });
        shown
            .as_object_mut()
            .expect("an object")
            .extend(connection.as_object().cloned().unwrap_or_default());
        terminal.print(&shown);
        return Ok(code::OK);
    }
    let person = &connection["person"];
    let person = person["email"]
        .as_str()
        .unwrap_or(value::text(&person["name"]));
    let place = connection["workspace"]["name"]
        .as_str()
        .map_or_else(String::new, |name| format!(", in {name}"));
    terminal.out(&format!(
        "Signed in to {server} as {person}{place}, through {}.",
        value::text(&connection["name"])
    ));
    let scopes: Vec<_> = connection["scopes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(value::text)
        .collect();
    terminal.out(&format!("Allowed to: {}.", scopes.join(", ")));
    terminal.out(&connection["trustedUntil"].as_i64().map_or_else(
        || "Not trusted: acts that cannot be undone or that leave the workspace ask you first. Sign in again to trust this terminal for a while.".into(),
        trusted,
    ));
    Ok(code::OK)
}

fn setting_up(terminal: &Terminal, session: &mut Session, json: bool) -> Outcome<u8> {
    let server = session.server.clone();
    let answer = call(terminal, session, "/workspace-api/session", None, &[])?;
    let principal = &answer.body["principal"];
    let (user, workspace) = (&principal["user"], &principal["workspace"]);
    if !answer.ok() || !user.is_object() {
        let (said, hint) = (
            format!("The setup session at {server} has expired."),
            "Run ows login to sign in.",
        );
        return Err(Trouble::new(format!("unauthenticated: {said}"), code::UNAUTHENTICATED)
            .hint(hint)
            .body(json!({ "code": "unauthenticated", "message": said, "hint": hint, "retryable": false })));
    }
    if json {
        let some = |from: &Value, names: &[&str]| -> Value {
            names
                .iter()
                .filter(|name| !from[**name].is_null())
                .map(|name| ((*name).to_owned(), from[*name].clone()))
                .collect::<serde_json::Map<_, _>>()
                .into()
        };
        let mut shown = json!({ "server": server, "signedIn": true, "mode": "setup", "person": some(user, &["id", "name", "email"]) });
        if workspace.is_object() {
            shown["workspace"] = some(workspace, &["id", "name"]);
        }
        if !principal["scopes"].is_null() {
            shown["scopes"] = principal["scopes"].clone();
        }
        terminal.print(&shown);
        return Ok(code::OK);
    }
    let person = user["email"]
        .as_str()
        .or(user["name"].as_str())
        .unwrap_or("administrator");
    let place = workspace["name"]
        .as_str()
        .map_or_else(String::new, |name| format!(", in {name}"));
    terminal.out(&format!(
        "Signed in to {server} as {person}{place}, via setup session."
    ));
    terminal
        .out("Run ows login to switch to a regular terminal sign-in, or ows logout to sign out.");
    Ok(code::OK)
}

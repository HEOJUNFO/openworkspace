//! `setup <link> --name … --email … --organization …`: opens the set-up link the server printed and makes the first
//! administrator, as the set-up page does. The terminal then works as that administrator until `login` or `logout`.
//! `setup` alone lists the steps of the set-up with their states.

use crate::{
    arguments::Arguments,
    capability::run as run_capability,
    outcome::{Outcome, Trouble, code},
    pad,
    session::{
        SET_UP, Session, SetUp, origin,
        send::{CLIENT, read, send, unanswered},
    },
    terminal::{Body, Terminal},
    value::{shown, text},
};
use serde_json::{Value, json};
use url::Url;

const USAGE: &str = "Run ows setup --help for usage.";

pub fn run(terminal: &Terminal, mut args: Arguments, json: bool) -> Outcome<u8> {
    let link = args
        .first()
        .is_some_and(|word| !word.starts_with("--"))
        .then(|| args.next())
        .flatten();
    let with_password = args.flag("--password-stdin");
    let password = || {
        let text = terminal.stdin();
        text.strip_suffix('\n')
            .map_or(text.as_str(), |line| {
                line.strip_suffix('\r').unwrap_or(line)
            })
            .to_owned()
    };
    let Some(link) = link else {
        args.nothing_else(USAGE)?;
        if !with_password {
            return left(terminal, json);
        }
        // Going on where a set-up stopped: the account is made, and its password is chosen on the session kept.
        let kept = terminal.read::<SetUp>(SET_UP);
        let kept = kept.ok_or_else(|| Trouble::usage("No set-up is kept in this terminal. Give the link the server printed: setup <link> …"))?;
        let server = kept.server.clone();
        choose_password(terminal, &mut Session::setting_up(kept), &password())?;
        terminal.out(&format!("The administrator's password is chosen. This terminal works as them at {server} until ows login or logout."));
        return Ok(code::OK);
    };
    let (server, token) = parts(&link).ok_or_else(|| {
        Trouble::usage(
            "Give the link the server printed, such as http://127.0.0.1:3010/#/setup/<link>.",
        )
    })?;
    let server = origin(server)?;
    let (name, email, organization) = (
        args.value("--name")?,
        args.value("--email")?,
        args.value("--organization")?,
    );
    let (Some(name), Some(email), Some(organization)) = (name, email, organization) else {
        return Err(Trouble::usage(
            "setup <link> needs --name, --email and --organization.",
        ));
    };
    if !with_password {
        return Err(Trouble::usage(
            "Give the password on standard input with --password-stdin: it is never an argument, which other people on the machine could read.",
        ));
    }
    let mut administrator = json!({ "name": name, "email": email, "organization": organization });
    for (field, flag) in [
        ("uiLocale", "--ui-locale"),
        ("formatLocale", "--format-locale"),
        ("timeZone", "--time-zone"),
    ] {
        if let Some(value) = args.value(flag)? {
            administrator[field] = json!(value);
        }
    }
    args.nothing_else(USAGE)?;
    let password = password();

    let begin = Url::parse(&server)
        .and_then(|server| server.join("/workspace-api/setup/begin"))
        .expect("a checked address");
    let headers = [
        ("Content-Type", "application/json"),
        ("Accept", "application/json"),
        ("Origin", server.as_str()),
        CLIENT,
    ];
    let opened = terminal.ask(
        "POST",
        &begin,
        &headers,
        Body::Text(&json!({ "token": token }).to_string()),
    );
    let opened = opened.map_err(|error| unanswered(&server, &error))?;
    let cookie = opened
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok()?.split(';').next())
        .find_map(|cookie| {
            let value = cookie
                .strip_prefix("__Host-")
                .unwrap_or(cookie)
                .strip_prefix("ow_session=")?;
            (!value.is_empty()).then(|| cookie.to_owned())
        });
    if !opened.status().is_success() {
        let gone = opened.status() == 404;
        let said = read(opened)
            .ok()
            .and_then(|answer| answer.body["message"].as_str().map(str::to_owned))
            .unwrap_or_else(|| "The link was not taken.".into());
        let (kind, ended) = if gone {
            ("not_found", code::NOT_FOUND)
        } else {
            ("failed", code::FAILED)
        };
        return Err(Trouble::new(format!("{kind}: {said}"), ended)
            .hint("A link works once. Start the server again on its machine for a new one."));
    }
    let cookie = cookie
        .ok_or_else(|| Trouble::failed("failed: The server started no session for the set-up."))?;
    let kept = SetUp {
        server: server.clone(),
        cookie,
    };
    // Kept at once, so that the set-up goes on from this terminal whatever refuses next: the link works only once.
    terminal.keep(SET_UP, &kept)?;
    let session = &mut Session::setting_up(kept);
    let made = run_capability(
        terminal,
        session,
        "identity.setup.administrator",
        &administrator,
        None,
        false,
    )?;
    choose_password(terminal, session, &password)?;
    if json {
        terminal.print(&made);
    } else {
        let organization = text(&made["organization"]["name"]);
        terminal.out(&format!("{email} administers {organization} at {server}. This terminal works as them until ows login or logout; ows setup lists what is left."));
    }
    Ok(code::OK)
}

/// The server and the secret of a link such as `http://127.0.0.1:3010/#/setup/<secret>`.
fn parts(link: &str) -> Option<(&str, &str)> {
    let (server, token) = link.split_once("#/setup/")?;
    let secret = (20..=100).contains(&token.len())
        && token
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-'));
    (secret && (server.starts_with("http://") || server.starts_with("https://")))
        .then_some((server, token))
}

fn left(terminal: &Terminal, json: bool) -> Outcome<u8> {
    let view = run_capability(
        terminal,
        &mut Session::of(terminal)?,
        "admin.setup.get",
        &json!({}),
        None,
        false,
    )?;
    if json {
        terminal.print(&view);
        return Ok(code::OK);
    }
    for step in view["steps"].as_array().into_iter().flatten() {
        let waits: Vec<_> = step["waitingFor"]
            .as_array()
            .into_iter()
            .flatten()
            .map(shown)
            .collect();
        let waits = if waits.is_empty() {
            String::new()
        } else {
            format!(" (waits for {})", waits.join(", "))
        };
        terminal.out(&format!(
            "{} {} {}{waits}",
            pad(text(&step["state"]), 10),
            pad(text(&step["id"]), 24),
            text(&step["title"])
        ));
    }
    terminal.out(&match &view["left"] {
        Value::Number(left) if left.as_u64() != Some(0) => {
            format!("{left} left. Each step's capabilities are named in admin setup get; \"Later\" is admin setup step defer --step <id>.")
        }
        _ => "Nothing is left.".to_owned(),
    });
    Ok(code::OK)
}

/// The administrator's password, as the sign-in page chooses one: a route, so that it is no capability's input.
fn choose_password(terminal: &Terminal, session: &mut Session, password: &str) -> Outcome {
    let body = json!({ "password": password }).to_string();
    let headers = [
        ("Content-Type", "application/json"),
        ("Accept", "application/json"),
    ];
    let chosen = send(
        terminal,
        session,
        "PUT",
        "/workspace-api/account/password",
        &headers,
        || Body::Text(&body),
    )?;
    if chosen.status().is_success() {
        return Ok(());
    }
    let said = read(chosen)
        .ok()
        .and_then(|answer| answer.body["message"].as_str().map(str::to_owned));
    let said = said.unwrap_or_else(|| "The password was not taken.".into());
    let hint = "The account is made and kept in this terminal: choose another password with ows setup --password-stdin.";
    Err(Trouble::new(format!("invalid_input: {said}"), code::INVALID_INPUT).hint(hint))
}

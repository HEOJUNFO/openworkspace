//! One request as the session: with the person's token, renewed once when it ran out, or as the local person.

use super::{Session, origin, refresh};
use crate::{
    outcome::{Outcome, Trouble, code},
    terminal::{Body, Terminal},
    value,
};
use serde_json::{Value, json};
use ureq::http::Response;
use url::form_urlencoded::Serializer;

pub const CLIENT: (&str, &str) = ("X-Workspace-Client", "cli");
pub const FORM: [(&str, &str); 2] = [
    ("Content-Type", "application/x-www-form-urlencoded"),
    ("Accept", "application/json"),
];

pub struct Answer {
    pub status: u16,
    pub body: Value,
}
impl Answer {
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

pub fn capability(id: &str) -> String {
    format!("/workspace-api/capabilities/{id}")
}
pub fn form(fields: &[(&str, &str)]) -> String {
    Serializer::new(String::new()).extend_pairs(fields).finish()
}

pub fn read(mut response: Response<ureq::Body>) -> Outcome<Answer> {
    let status = response.status().as_u16();
    let bytes = response
        .body_mut()
        .with_config()
        .limit(u64::MAX)
        .read_to_vec();
    let bytes = bytes
        .map_err(|error| Trouble::failed(format!("The server's answer broke off: {error}")))?;
    let body = if bytes.is_empty() {
        Some(json!({}))
    } else {
        value::parse(&bytes)
    };
    let body = body.ok_or_else(|| {
        Trouble::failed(format!(
            "The server answered {status} with something that is not JSON."
        ))
    })?;
    Ok(Answer { status, body })
}

pub fn unanswered(server: &str, error: &str) -> Trouble {
    let hint = "Check the address (WORKSPACE_SERVER or login --server) and that the server runs, then run it again.";
    Trouble::unavailable(
        format!("{server} does not answer: {error}"),
        format!("{server} does not answer."),
        hint,
    )
}

/// How to sign in to a server, as its authorization server says.
pub fn metadata(terminal: &Terminal, server: &str) -> Outcome<Value> {
    let answer = terminal.ask(
        "GET",
        &super::at(server, "/.well-known/oauth-authorization-server"),
        &[],
        Body::None,
    );
    let answer = answer.map_err(|error| unanswered(server, &error))?;
    match answer.status().as_u16() {
        200..300 => Ok(read(answer)?.body),
        404 => Err(Trouble::new(
            format!(
                "{server} has no accounts to sign in to: a workspace of one's own needs no login."
            ),
            code::UNSUPPORTED,
        )),
        status => Err(Trouble::failed(format!(
            "{server} did not say how to sign in ({status})."
        ))),
    }
}

/// `body` is asked for again when the request goes a second time.
pub fn send<'a>(
    terminal: &Terminal,
    session: &mut Session,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: impl Fn() -> Body<'a>,
) -> Outcome<Response<ureq::Body>> {
    let attempt = |session: &Session| {
        let mut all = vec![CLIENT];
        let (bearer, from);
        if let Some(stored) = &session.stored {
            bearer = format!("Bearer {}", stored.access_token);
            all.push(("Authorization", &bearer));
        } else if let Some(set_up) = &session.set_up {
            from = origin(&set_up.server)?;
            all.extend([("Cookie", set_up.cookie.as_str()), ("Origin", &from)]);
        }
        all.extend(headers);
        terminal
            .ask(method, &session.at(path), &all, body())
            .map_err(|error| unanswered(&session.server, &error))
    };
    if let Some(stored) = &mut session.stored
        && stored.expires_at - 30_000 <= terminal.now()
    {
        refresh(terminal, stored)?;
    }
    let response = attempt(session)?;
    if response.status() != 401 {
        return Ok(response);
    }
    let Some(stored) = &mut session.stored else {
        let hint = "Run ows login first; a workspace of one's own needs none.";
        return Err(Trouble::new("unauthenticated: Not signed in.", code::UNAUTHENTICATED)
            .hint(hint)
            .body(json!({ "code": "unauthenticated", "message": "Not signed in.", "hint": hint, "retryable": false })));
    };
    refresh(terminal, stored)?;
    attempt(session)
}

/// A JSON call: GET without input, POST with it.
pub fn call(
    terminal: &Terminal,
    session: &mut Session,
    path: &str,
    input: Option<&Value>,
    headers: &[(&str, &str)],
) -> Outcome<Answer> {
    let mut all = vec![("Accept", "application/json")];
    let text = input.map(Value::to_string);
    all.extend(text.as_ref().map(|_| ("Content-Type", "application/json")));
    all.extend(headers);
    let method = if text.is_some() { "POST" } else { "GET" };
    read(send(terminal, session, method, path, &all, || {
        text.as_deref().map_or(Body::None, Body::Text)
    })?)
}

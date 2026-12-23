//! Acts a person must approve first. The command line is an app that acts for the person, so deleting or sending
//! outside is refused with a request until they decide on the page. A person at the terminal is waited for; a script is
//! not, and is told how to go on.

use crate::{
    arguments::Waiting,
    capability::run,
    outcome::{Outcome, Trouble, code},
    session::Session,
    terminal::Terminal,
    value::{shown, text},
};
use serde_json::{Value, json};

pub struct Approval {
    wait: bool,
    /// The longest wait in milliseconds; the request's own life when absent.
    within: Option<i64>,
    json: bool,
}
impl Approval {
    pub fn of(terminal: &Terminal, waiting: &Waiting, json: bool) -> Self {
        Self {
            wait: !waiting.no && (waiting.given || (terminal.interactive && !json)),
            within: waiting.seconds.map(|seconds| (seconds * 1000.0) as i64),
            json,
        }
    }
}

/// The request a refusal says the caller must approve themselves, if it is one.
fn to_approve(trouble: &Trouble) -> Option<Value> {
    let detail = &trouble.body.as_ref()?["detail"];
    let request = &detail["request"];
    let is = trouble.code == code::FORBIDDEN
        && detail["resolution"] == "approve_yourself"
        && request["id"].is_string()
        && request["link"].is_string();
    is.then(|| request.clone())
}

/// Follows a request until it is decided, it lapses, or the time given is over: 1, 2, 4, 8, then every 15 seconds.
pub fn decision(
    terminal: &Terminal,
    session: &mut Session,
    id: &str,
    until: Option<i64>,
) -> Outcome<Value> {
    let mut delay = 1000;
    loop {
        let mut request = run(
            terminal,
            session,
            "workspace.request.get",
            &json!({ "id": id }),
            None,
            false,
        )?;
        if request["state"] != "waiting" {
            return Ok(request);
        }
        let lapses = request["expiresAt"].as_i64().unwrap_or(i64::MAX);
        let now = terminal.now();
        if now >= lapses {
            request["state"] = json!("lapsed");
            return Ok(request);
        }
        let end = until.unwrap_or(i64::MAX).min(lapses);
        if now >= end {
            return Ok(request);
        }
        terminal.sleep(delay.min(end - now));
        delay = (delay * 2).min(15_000);
    }
}

/// A request that ended without approval, as the command's outcome.
fn unapproved(request: &Value, link: &str) -> Trouble {
    let id = shown(&request["id"]);
    let body = |message: &str| {
        json!({ "code": "forbidden", "message": message, "retryable": false,
            "detail": { "resolution": "approve_yourself", "request": { "id": id, "state": request["state"], "link": link } } })
    };
    if request["state"] == "lapsed" {
        let message =
            format!("Request {id} lapsed: nobody decided it within its life, so nothing was done.");
        let hint = "Run the command again to ask again.";
        let mut body = body(&message);
        body["hint"] = json!(hint);
        return Trouble::new(format!("lapsed: {message}"), code::LAPSED)
            .hint(hint)
            .body(body);
    }
    let message = if request["state"] == "declined" {
        let reason = Some(text(&request["reason"]))
            .filter(|reason| !reason.is_empty())
            .map_or_else(String::new, |reason| format!(": {reason}"));
        format!("Request {id} was declined{reason}, so nothing was done.")
    } else {
        format!("Request {id} was taken back, so nothing was done.")
    };
    Trouble::new(format!("declined: {message}"), code::DECLINED).body(body(&message))
}

/// Runs a change that may need its person's approval. It says where to approve it and, when it may, waits for the
/// decision and sends the same call again under the same key, which runs it once.
pub fn perform(
    terminal: &Terminal,
    session: &mut Session,
    id: &str,
    input: &Value,
    key: Option<&str>,
    approval: &Approval,
) -> Outcome<Value> {
    loop {
        let refusal = match run(terminal, session, id, input, key, true) {
            Err(trouble) => trouble,
            answer => return answer,
        };
        let Some(mut request) = to_approve(&refusal) else {
            return Err(refusal);
        };
        let link = session.at(text(&request["link"])).to_string();
        match text(&request["state"]) {
            "waiting" => {}
            "approved" => return Err(refusal),
            _ => return Err(unapproved(&request, &link)),
        }
        request["link"] = json!(link);
        let name = shown(&request["id"]);
        let again = format!(
            "run the same command again{}: it runs once",
            key.map_or_else(String::new, |key| format!(" with --key {key}"))
        );
        let said =
            format!("You must approve this yourself before it runs: open {link} (request {name}).");
        let mut detail = json!({ "resolution": "approve_yourself", "request": request });
        if let Some(key) = key {
            detail["idempotencyKey"] = json!(key);
        }
        if !approval.wait {
            let hint = format!(
                "Once you approved it, {again}. ows request wait {name} waits for the decision."
            );
            let mut body = refusal.body.map_or(Value::Null, |body| *body);
            body["detail"] = detail;
            body["hint"] = json!(hint);
            return Err(Trouble::new(
                format!("{}\n{said}", refusal.message),
                code::AWAITING_APPROVAL,
            )
            .hint(hint)
            .body(body));
        }
        if !approval.json {
            terminal.err(&refusal.message);
            terminal.err(&said);
            terminal.err(&format!(
                "Waiting for your decision. To stop, press Ctrl-C; to go on later, {again}."
            ));
        }
        let until = approval.within.map(|within| terminal.now() + within);
        let decided = decision(terminal, session, &name, until)?;
        match text(&decided["state"]) {
            "waiting" => {
                let hint = format!("Once you approved it, {again}.");
                let message = format!("Request {name} still waits for your decision at {link}.");
                let body = json!({ "code": "forbidden", "message": message, "detail": detail, "hint": hint, "retryable": true });
                return Err(Trouble::new(
                    format!("awaiting approval: {message}"),
                    code::AWAITING_APPROVAL,
                )
                .hint(hint)
                .body(body));
            }
            "approved" if !approval.json => terminal.err("Approved. Running it now."),
            "approved" => {}
            _ => return Err(unapproved(&decided, &link)),
        }
    }
}

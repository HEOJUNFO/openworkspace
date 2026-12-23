//! What a command ends with: its exit code, and for a refusal what is said about it.

use crate::value;
use serde_json::{Map, Value, json};
use std::fmt;

pub type Outcome<T = ()> = Result<T, Trouble>;

/// One per kind of refusal, so that a script tells "not allowed" from "not there" from "try again later".
pub mod code {
    pub const OK: u8 = 0;
    pub const FAILED: u8 = 1;
    pub const USAGE: u8 = 2;
    pub const UNAUTHENTICATED: u8 = 3;
    pub const FORBIDDEN: u8 = 4;
    pub const NOT_FOUND: u8 = 5;
    pub const CONFLICT: u8 = 6;
    pub const INVALID_INPUT: u8 = 8;
    pub const UNSUPPORTED: u8 = 9;
    pub const UNAVAILABLE: u8 = 12;
    /// A task that `--wait` followed ended failed or cancelled.
    pub const TASK_FAILED: u8 = 15;
    /// The person must approve the act first, and the command did not wait, or stopped waiting, for the decision.
    pub const AWAITING_APPROVAL: u8 = 16;
    /// The person declined the act, or the request was taken back.
    pub const DECLINED: u8 = 17;
    /// Nobody decided within the request's life.
    pub const LAPSED: u8 = 18;

    /// The code of a refusal's kind, by its name on the wire.
    pub fn of(kind: &str) -> Option<u8> {
        Some(match kind {
            "unauthenticated" => UNAUTHENTICATED,
            "forbidden" => FORBIDDEN,
            "not_found" => NOT_FOUND,
            "conflict" => CONFLICT,
            "precondition_failed" => 7,
            "invalid_input" => INVALID_INPUT,
            "unsupported" => UNSUPPORTED,
            "not_enabled" => 10,
            "not_configured" => 11,
            "unavailable" => UNAVAILABLE,
            "rate_limited" => 13,
            "internal" => 14,
            _ => return None,
        })
    }
}

#[derive(Debug)]
pub struct Trouble {
    pub message: String,
    pub code: u8,
    /// What to do next, in the terms of the command line.
    pub hint: Option<String>,
    /// The refusal as the server sent it, or as the command line makes one, for `--json`.
    pub body: Option<Box<Value>>,
}

impl Trouble {
    pub fn new(message: impl Into<String>, code: u8) -> Self {
        Self {
            message: message.into(),
            code,
            hint: None,
            body: None,
        }
    }
    pub fn failed(message: impl Into<String>) -> Self {
        Self::new(message, code::FAILED)
    }
    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(message, code::USAGE)
    }
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    pub fn body(mut self, body: Value) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Nothing answered, or no longer.
    pub fn unavailable(message: String, said: String, hint: impl Into<String>) -> Self {
        let hint = hint.into();
        Self::new(format!("unavailable: {message}"), code::UNAVAILABLE)
            .body(
                json!({ "code": "unavailable", "message": said, "hint": hint, "retryable": true }),
            )
            .hint(hint)
    }

    /// A refusal, with the exit code of its kind, said as `code: message` with what to do next: the server's hint with
    /// the capabilities it names as commands, or this command line's own where it knows better.
    pub fn refused(what: &str, status: u16, body: &Value) -> Self {
        let kind = body["code"]
            .as_str()
            .filter(|kind| code::of(kind).is_some())
            .or(match status {
                401 => Some("unauthenticated"),
                403 => Some("forbidden"),
                404 => Some("not_found"),
                _ => None,
            });
        let message = body["message"].as_str().map_or_else(
            || format!("{what} was refused with {status}."),
            str::to_owned,
        );
        let scopes: Vec<_> = body["detail"]["scopes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(value::shown)
            .collect();
        let hint = if !scopes.is_empty() {
            let mut all = vec!["read".to_owned(), "write".to_owned()];
            all.extend(
                scopes
                    .iter()
                    .filter(|scope| !matches!(scope.as_str(), "read" | "write"))
                    .cloned(),
            );
            Some(format!(
                "Run ows login --scope \"{}\" to sign in again with {}.",
                all.join(" "),
                scopes.join(" and ")
            ))
        } else if kind == Some("unauthenticated") {
            Some("Run ows login to sign in again.".to_owned())
        } else {
            body["hint"]
                .as_str()
                .map(|hint| as_commands(hint, &body["hintCapabilities"]))
        };
        let mut given = body.as_object().cloned().unwrap_or_else(Map::new);
        given.insert("code".into(), json!(kind.unwrap_or("internal")));
        given.insert("message".into(), json!(message));
        if let Some(hint) = &hint {
            given.insert("hint".into(), json!(hint));
        }
        Self {
            message: format!("{}: {message}", kind.unwrap_or("failed")),
            code: kind.and_then(code::of).unwrap_or(code::FAILED),
            hint,
            body: Some(Box::new(given.into())),
        }
    }

    pub fn as_json(&self) -> Value {
        self.body.as_deref().cloned().unwrap_or_else(|| {
            let kind = if self.code == code::USAGE {
                "invalid_input"
            } else {
                "internal"
            };
            let mut body = json!({ "code": kind, "message": self.message });
            if let Some(hint) = &self.hint {
                body["hint"] = json!(hint);
            }
            body
        })
    }
}

impl fmt::Display for Trouble {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        to.write_str(&self.message)?;
        self.hint
            .as_ref()
            .map_or(Ok(()), |hint| write!(to, "\nhint: {hint}"))
    }
}

/// A hint whose capabilities, named between backticks, become commands: `drive.file.list` is `ows drive file list`.
fn as_commands(hint: &str, named: &Value) -> String {
    named
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .fold(hint.to_owned(), |hint, id| {
            hint.replace(
                &format!("`{id}`"),
                &format!("`ows {}`", id.replace('.', " ")),
            )
        })
}

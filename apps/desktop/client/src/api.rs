//! Calls as the person who is signed in. Each blocks; the application makes them off its main thread. The session's
//! cookie goes to its own address alone, and a path never leaves that address.

use crate::{Address, Client, Session};
use ows_api::Capability;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{fmt, io::Read, sync::Arc, time::Duration};
use ureq::{
    Agent, Body, SendBody,
    http::{Request, Response},
};

/// The most a JSON answer may hold. A list is asked for in pages; whatever is larger is a file.
const MOST: u64 = 64 * 1024 * 1024;

/// Why a call has no answer, for the application to say in the person's language.
#[derive(Clone, Debug, PartialEq)]
pub enum CallError {
    /// Nothing answered. What was shown last still can be.
    Offline,
    /// The session ended, or the organization no longer lets the desktop in.
    SignedOut,
    Refused(Box<Refused>),
    /// An answer this client cannot read.
    Unreadable(String),
}

/// The workspace's refusal: `WorkspaceErrorBody` of platform/core/src/errors.ts.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Refused {
    #[serde(skip)]
    pub status: u16,
    pub code: String,
    /// In the person's language where the server has it, and English otherwise.
    pub message: String,
    pub detail: Value,
    pub retryable: bool,
}

impl CallError {
    pub fn code(&self) -> &str {
        match self {
            Self::Refused(refused) => &refused.code,
            _ => "",
        }
    }
    /// Whether the same call may work later without anyone changing anything.
    pub fn passes(&self) -> bool {
        match self {
            Self::Offline => true,
            Self::Refused(refused) => refused.retryable || refused.status >= 502,
            _ => false,
        }
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Offline => out.write_str("the workspace does not answer"),
            Self::SignedOut => out.write_str("nobody is signed in"),
            Self::Refused(refused) => write!(out, "{}: {}", refused.code, refused.message),
            Self::Unreadable(what) => write!(out, "an answer that cannot be read: {what}"),
        }
    }
}

pub type Answer<T> = Result<T, CallError>;

/// The session's `Set-Cookie`. It has no `Debug`, so that no log can hold it.
pub struct ViewCookie(String);
impl ViewCookie {
    pub fn header(&self) -> &str {
        &self.0
    }
}

/// How long a connection may bring nothing before it counts as broken.
pub(crate) const STALLED: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 60 });

/// The workspace, as the person who is signed in. Cheap to clone.
#[derive(Clone)]
pub struct Api(Arc<Inner>);
struct Inner {
    agent: Agent,
    address: Address,
    cookie: Option<String>,
    language: String,
}

impl fmt::Debug for Api {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "Api({})", self.0.address)
    }
}

impl Api {
    /// `session` is none where the workspace has no accounts. `language` is the one the server answers in.
    pub fn new(
        client: &Client,
        address: Address,
        session: Option<&Session>,
        language: impl Into<String>,
    ) -> Self {
        Self(Arc::new(Inner {
            agent: client.agent().clone(),
            address,
            cookie: session.map(|session| session.cookie().to_owned()),
            language: language.into(),
        }))
    }

    /// For trying the client against a workspace of one's own, with a session made elsewhere.
    #[cfg(any(test, debug_assertions, feature = "testing"))]
    pub fn with_cookie(client: &Client, address: Address, cookie: &str, language: &str) -> Self {
        Self(Arc::new(Inner {
            agent: client.agent().clone(),
            address,
            cookie: Some(cookie.to_owned()),
            language: language.to_owned(),
        }))
    }

    /// The same, answered in another language.
    pub fn speaking(&self, language: &str) -> Self {
        let inner = &self.0;
        Self(Arc::new(Inner {
            agent: inner.agent.clone(),
            address: inner.address.clone(),
            cookie: inner.cookie.clone(),
            language: language.to_owned(),
        }))
    }

    pub fn address(&self) -> &Address {
        &self.0.address
    }
    pub(crate) fn cookie(&self) -> Option<&str> {
        self.0.cookie.as_deref()
    }
    /// The session as the cookie a server would set, for the cookie store of a web view that shows this workspace:
    /// kept from scripts, and gone with the store. It goes nowhere else.
    pub fn view_cookie(&self) -> Option<ViewCookie> {
        let encrypted = self.0.address.at("").starts_with("https:");
        let secure = if encrypted { "; Secure" } else { "" };
        self.cookie()
            .map(|cookie| ViewCookie(format!("{cookie}; Path=/; HttpOnly; SameSite=Lax{secure}")))
    }

    pub fn call<C: Capability>(&self, input: &C::Input) -> Answer<C::Output> {
        self.call_as(C::ID, input, None)
    }

    /// A call that may be sent again after a break: the server carries it out once for one `key`.
    pub fn call_once<C: Capability>(&self, input: &C::Input, key: &str) -> Answer<C::Output> {
        self.call_as(C::ID, input, Some(key))
    }

    /// A capability this client has no types for, as one a chat message or a flow names.
    pub fn call_value(&self, id: &str, input: &Value) -> Answer<Value> {
        let named = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
        };
        if !id.split('.').all(named) {
            return Err(CallError::Unreadable(format!("{id} names no capability")));
        }
        self.call_as(id, input, None)
    }

    fn call_as<T: DeserializeOwned>(
        &self,
        id: &str,
        input: &impl Serialize,
        key: Option<&str>,
    ) -> Answer<T> {
        let path = format!("/workspace-api/capabilities/{id}");
        let mut request = self
            .request("POST", &path)
            .header("Content-Type", "application/json");
        if let Some(key) = key {
            request = request.header("Idempotency-Key", key);
        }
        let body = serde_json::to_vec(input)
            .map_err(|error| CallError::Unreadable(format!("{id}: {error}")))?;
        json(
            id,
            self.send(request, SendBody::from_owned_reader(io_of(body)))?,
        )
    }

    /// One of the workspace's plain routes, such as `/workspace-api/session`.
    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Answer<T> {
        json(
            path,
            self.send(self.request("GET", path), SendBody::none())?,
        )
    }

    pub fn post<T: DeserializeOwned>(&self, path: &str, input: &impl Serialize) -> Answer<T> {
        self.plain("POST", path, input)
    }
    /// Changes what a plain route holds, and leaves what `input` does not name.
    pub fn patch<T: DeserializeOwned>(&self, path: &str, input: &impl Serialize) -> Answer<T> {
        self.plain("PATCH", path, input)
    }
    /// Puts what a plain route holds in the place of what it held.
    pub fn put<T: DeserializeOwned>(&self, path: &str, input: &impl Serialize) -> Answer<T> {
        self.plain("PUT", path, input)
    }
    pub fn delete<T: DeserializeOwned>(&self, path: &str) -> Answer<T> {
        json(
            path,
            self.send(self.request("DELETE", path), SendBody::none())?,
        )
    }

    /// Sends what is no JSON to a plain route, as a recording that is to become text.
    pub fn send_bytes<T: DeserializeOwned>(
        &self,
        path: &str,
        media_type: &str,
        bytes: Vec<u8>,
    ) -> Answer<T> {
        let request = self.request("POST", path);
        let request = request.header("Content-Type", media_type);
        json(
            path,
            self.send(request, SendBody::from_owned_reader(io_of(bytes)))?,
        )
    }

    fn plain<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        input: &impl Serialize,
    ) -> Answer<T> {
        let request = self
            .request(method, path)
            .header("Content-Type", "application/json");
        let body =
            serde_json::to_vec(input).map_err(|error| CallError::Unreadable(error.to_string()))?;
        json(
            path,
            self.send(request, SendBody::from_owned_reader(io_of(body)))?,
        )
    }

    /// A small file at once, such as a picture, and its media type. `most` is the most bytes that are taken.
    pub fn bytes(&self, path: &str, most: u64) -> Answer<(String, Vec<u8>)> {
        let mut response = self.send(self.request("GET", path), SendBody::none())?;
        let kind = header(&response, "content-type").unwrap_or_default();
        let bytes = response
            .body_mut()
            .with_config()
            .limit(most)
            .read_to_vec()
            .map_err(|_| CallError::Unreadable(path.to_owned()))?;
        Ok((kind, bytes))
    }

    /// A file as it arrives, and its length where the server says it.
    pub fn open(&self, path: &str) -> Answer<(Option<u64>, Box<dyn Read + Send>)> {
        let request = self.request("GET", path);
        let request = request.header("Accept-Encoding", "identity");
        let response = self.send(request, SendBody::none())?;
        let length = header(&response, "content-length").and_then(|length| length.parse().ok());
        Ok((length, Box::new(response.into_body().into_reader())))
    }

    pub(crate) fn request(&self, method: &str, path: &str) -> ureq::http::request::Builder {
        // A path of the workspace, never an address: what a message or a file names cannot take the cookie elsewhere.
        let path = if path.starts_with('/') && !path.starts_with("//") {
            path
        } else {
            "/"
        };
        let request = Request::builder()
            .method(method)
            .uri(self.0.address.at(path))
            .header("Accept-Language", &self.0.language);
        match &self.0.cookie {
            Some(cookie) => request.header("Cookie", cookie),
            None => request,
        }
    }

    pub(crate) fn send(
        &self,
        request: ureq::http::request::Builder,
        body: SendBody<'static>,
    ) -> Answer<Response<Body>> {
        self.send_for(request, body, None)
    }

    /// The same with the longest its answer may take to arrive, for one that is silent in between.
    pub(crate) fn send_for(
        &self,
        request: ureq::http::request::Builder,
        body: SendBody<'static>,
        longest: Option<Duration>,
    ) -> Answer<Response<Body>> {
        let request = request
            .body(body)
            .map_err(|error| CallError::Unreadable(error.to_string()))?;
        // A file may take long; what must not is the wait for its next byte. A computer that slept finds its connections
        // dead, and nothing else would tell.
        let stalls = longest.is_none().then_some(STALLED);
        let request = self
            .0
            .agent
            .configure_request(request)
            .timeout_global(None)
            .timeout_recv_response(Some(STALLED))
            .timeout_recv_body(longest)
            .timeout_per_read(stalls)
            .timeout_per_write(Some(STALLED))
            .build();
        let mut response = self.0.agent.run(request).map_err(|_| CallError::Offline)?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let text = response
            .body_mut()
            .with_config()
            .limit(1024 * 1024)
            .read_to_string()
            .unwrap_or_default();
        let mut refused: Refused = serde_json::from_str(&text).unwrap_or_default();
        refused.status = status.as_u16();
        Err(if status == 401 || refused.code == "unauthenticated" {
            CallError::SignedOut
        } else {
            CallError::Refused(Box::new(refused))
        })
    }
}

pub(crate) fn header(response: &Response<Body>, name: &str) -> Option<String> {
    Some(response.headers().get(name)?.to_str().ok()?.to_owned())
}

fn io_of(bytes: Vec<u8>) -> std::io::Cursor<Vec<u8>> {
    std::io::Cursor::new(bytes)
}

fn json<T: DeserializeOwned>(what: &str, mut response: Response<Body>) -> Answer<T> {
    let text = response
        .body_mut()
        .with_config()
        .limit(MOST)
        .read_to_string()
        .map_err(|_| CallError::Offline)?;
    let text = if text.is_empty() { "null" } else { &text };
    serde_json::from_str(text).map_err(|error| CallError::Unreadable(format!("{what}: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{answer, workspace};
    use ows_api::notifications::{NotificationCount, NotificationCountInput};

    fn api(answers: Vec<String>) -> (Api, std::sync::mpsc::Receiver<String>) {
        let (address, asked) = workspace(answers);
        let person =
            serde_json::from_str(r#"{"user":{"id":"ada","name":"Ada"},"endsAt":1}"#).unwrap();
        let session = Session::new(address.clone(), "ow_session=token".into(), person);
        (
            Api::new(&Client::default(), address, Some(&session), "zh-CN"),
            asked,
        )
    }

    #[test]
    fn a_capability_is_called_as_the_person_and_later_fields_are_ignored() {
        let (api, asked) = api(vec![answer("200 OK", "", r#"{"unread":3,"later":[1]}"#)]);
        let answer = api
            .call::<NotificationCount>(&NotificationCountInput::default())
            .unwrap();
        assert_eq!(answer.unread, 3);
        let asked = asked.recv().unwrap();
        assert!(
            asked.starts_with("POST /workspace-api/capabilities/notifications.notification.count "),
            "{asked}"
        );
        for header in ["cookie: ow_session=token\r\n", "accept-language: zh-CN\r\n"] {
            assert!(asked.contains(header), "{asked}");
        }
    }

    #[test]
    fn an_answer_that_stalls_is_given_up() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address::parse(&listener.local_addr().unwrap().to_string()).unwrap();
        let held = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let begun = "HTTP/1.1 200 OK\r\nContent-Length: 90\r\n\r\n{\"unread\"";
            std::io::Write::write_all(&mut stream, begun.as_bytes()).unwrap();
            stream
        });
        let api = Api::new(&Client::default(), address, None, "en-US");
        let answer = api.call::<NotificationCount>(&NotificationCountInput::default());
        assert!(answer.is_err());
        drop(held.join());
    }

    #[test]
    fn a_refusal_says_what_and_an_ended_session_is_told_apart() {
        let (api, _asked) = api(vec![
            answer(
                "409 Conflict",
                "",
                r#"{"code":"conflict","message":"Someone was faster.","retryable":true}"#,
            ),
            answer("401 Unauthorized", "", r#"{"code":"unauthenticated"}"#),
            answer("502 Bad Gateway", "", "<html>"),
        ]);
        let ask = || {
            api.call::<NotificationCount>(&Default::default())
                .unwrap_err()
        };
        let refused = ask();
        assert!(
            refused.code() == "conflict" && refused.passes(),
            "{refused}"
        );
        assert_eq!(ask(), CallError::SignedOut);
        assert!(ask().passes());
        assert_eq!(ask(), CallError::Offline);
    }

    #[test]
    fn bytes_are_sent_as_what_they_are() {
        let (api, asked) = api(vec![answer("200 OK", "", r#"{"text":"hello"}"#)]);
        let path = "/workspace-api/models/voice/transcriptions?use=a";
        let text: Value = api
            .send_bytes(path, "audio/L16;rate=16000", vec![1, 2, 3, 4])
            .unwrap();
        assert_eq!(text["text"], "hello");
        let asked = asked.recv().unwrap().to_ascii_lowercase();
        assert!(
            asked.contains("content-type: audio/l16;rate=16000"),
            "{asked}"
        );
        assert!(
            asked.contains("content-length: 4") || asked.contains("chunked"),
            "{asked}"
        );
    }

    #[test]
    fn a_plain_route_is_changed_and_deleted() {
        let (api, asked) = api(vec![
            answer("200 OK", "", r#"{"ok":true}"#),
            answer("204 No Content", "", ""),
        ]);
        let changed: Value = api
            .patch(
                "/workspace-api/files/a",
                &serde_json::json!({"starred": true}),
            )
            .unwrap();
        assert_eq!(changed["ok"], true);
        api.delete::<Value>("/workspace-api/files/a").unwrap();
        let (changed, deleted) = (asked.recv().unwrap(), asked.recv().unwrap());
        assert!(
            changed.starts_with("PATCH /workspace-api/files/a ")
                && changed.contains(r#"{"starred":true}"#),
            "{changed}"
        );
        assert!(
            deleted.starts_with("DELETE /workspace-api/files/a "),
            "{deleted}"
        );
    }

    #[test]
    fn a_view_gets_the_session_as_a_cookie_no_script_reads() {
        for (typed, header) in [
            (
                "https://work.example.com",
                "ow_session=token; Path=/; HttpOnly; SameSite=Lax; Secure",
            ),
            (
                "localhost:3010",
                "ow_session=token; Path=/; HttpOnly; SameSite=Lax",
            ),
        ] {
            let address = Address::parse(typed).unwrap();
            let api = Api::with_cookie(&Client::default(), address, "ow_session=token", "en-US");
            assert_eq!(api.view_cookie().unwrap().header(), header);
        }
    }

    #[test]
    fn a_path_never_leaves_the_address() {
        let (api, asked) = api(vec![answer("200 OK", "", "{}")]);
        let _ = api.bytes("//elsewhere.example/picture", 10);
        assert!(asked.recv().unwrap().starts_with("GET / "));
        assert!(matches!(
            api.call_value("../session", &Value::Null),
            Err(CallError::Unreadable(_))
        ));
    }
}

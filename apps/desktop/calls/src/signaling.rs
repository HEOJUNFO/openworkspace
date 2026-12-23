//! This device's end of a call's signaling: one socket, on which every request is answered by its id, and the server
//! says what changed in the call's media.
//!
//! - A request carries an operation of its own. An answer that does not come in time fails it as `unavailable`:
//!   whether the server did the thing is not known.
//! - A refusal keeps the server's code and reason. Nothing here guesses at what it meant.

use crate::{
    contract::{Change, LiveMessage, Refused, each},
    run::{Timer, Turns},
};
use futures_channel::{mpsc, oneshot};
use futures_util::StreamExt;
use ows_client::{
    Api, random,
    socket::{Conversation, Heard, converse},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::Future,
    pin::Pin,
    rc::Rc,
    time::Duration,
};

const ROUTE: &str = "/workspace-api/rtc/signaling";
/// The newest first: the server takes the first it speaks.
const PROTOCOLS: &[&str] = &["open-workspace.rtc.v2", "open-workspace.rtc.v1"];
pub const ANSWER: Duration = Duration::from_secs(10);

/// What is answered later, on the thread of the call.
pub type Soon<T> = Pin<Box<dyn Future<Output = T>>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Open,
    Sync,
    Leave,
    CreateTransport,
    ConnectTransport,
    RestartIce,
    CreateProducer,
    PauseProducer,
    ResumeProducer,
    CloseProducer,
    CreateConsumer,
    ResumeConsumer,
    CloseConsumer,
}
impl Method {
    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "session.open",
            Self::Sync => "session.sync",
            Self::Leave => "session.leave",
            Self::CreateTransport => "transport.create",
            Self::ConnectTransport => "transport.connect",
            Self::RestartIce => "transport.restartIce",
            Self::CreateProducer => "producer.create",
            Self::PauseProducer => "producer.pause",
            Self::ResumeProducer => "producer.resume",
            Self::CloseProducer => "producer.close",
            Self::CreateConsumer => "consumer.create",
            Self::ResumeConsumer => "consumer.resume",
            Self::CloseConsumer => "consumer.close",
        }
    }
}

/// What the server says without being asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Changes {
        version: u64,
        changes: Vec<Change>,
    },
    Live(Vec<LiveMessage>),
    /// The connection ended: with the server's reason when it ended the session, without one when it was lost.
    Closed(Option<Refused>),
}

/// The call, the endpoint and the media epoch the join answered.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub call: String,
    pub endpoint: String,
    pub epoch: u64,
}

/// An open session's requests. A test gives its own.
pub trait Line {
    fn request(&self, method: Method, payload: Value) -> Soon<Result<Value, Refused>>;
    /// Requests are sent under this epoch from now on: the server placed the media again.
    fn follow(&self, epoch: u64);
    /// Ends it, without telling whoever listens why.
    fn close(&self);
}
/// Opens the line of a call. What the server says is handed to `tell`, in order.
pub type Dial = Rc<dyn Fn(Place, Rc<dyn Fn(Said)>) -> Rc<dyn Line>>;

/// The line of a workspace, over the session of the person who is signed in.
pub fn dial(api: Api, turns: Turns) -> Dial {
    Rc::new(move |place, tell| {
        let (hear, heard) = mpsc::unbounded();
        let conversation = converse(api.clone(), ROUTE, PROTOCOLS, move |said| {
            let _ = hear.unbounded_send(said);
        });
        let line = Rc::new(Session::new(
            turns.clone(),
            place,
            tell,
            Box::new(conversation),
        ));
        let (weak, mut heard) = (Rc::downgrade(&line), heard);
        turns.spawn(async move {
            while let Some(said) = heard.next().await {
                let Some(line) = weak.upgrade() else { return };
                line.hear(said);
            }
        });
        line
    })
}

/// What a session needs of a socket.
trait Speak {
    fn say(&self, text: String);
}
impl Speak for Conversation {
    fn say(&self, text: String) {
        self.send(text);
    }
}

type Answer = Result<Value, Refused>;

struct Session(Rc<Inner>);
struct Inner {
    turns: Turns,
    place: Place,
    epoch: Cell<u64>,
    tell: Rc<dyn Fn(Said)>,
    socket: RefCell<Option<Box<dyn Speak>>>,
    /// The version of the protocol, once the socket is open.
    version: Cell<Option<u32>>,
    /// What was asked before the socket was open.
    early: RefCell<Vec<oneshot::Sender<()>>>,
    waiting: RefCell<HashMap<String, (oneshot::Sender<Answer>, Timer)>>,
    /// Why the server said it ends the session.
    ended: RefCell<Option<Refused>>,
    closed: Cell<bool>,
}

fn lost() -> Refused {
    Refused {
        retryable: Some(true),
        ..Refused::new("unavailable", None, "The connection to the call was lost.")
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    event: Option<String>,
    #[serde(default)]
    request_id: String,
    #[serde(default)]
    result: Value,
    #[serde(default)]
    error: Option<Refused>,
    #[serde(default)]
    media_version: u64,
    #[serde(default)]
    changes: Value,
    #[serde(default)]
    messages: Value,
}

impl Session {
    fn new(turns: Turns, place: Place, tell: Rc<dyn Fn(Said)>, socket: Box<dyn Speak>) -> Self {
        Self(Rc::new(Inner {
            turns,
            epoch: Cell::new(place.epoch),
            place,
            tell,
            socket: RefCell::new(Some(socket)),
            version: Cell::new(None),
            early: RefCell::default(),
            waiting: RefCell::default(),
            ended: RefCell::default(),
            closed: Cell::new(false),
        }))
    }

    fn hear(&self, said: Heard) {
        match said {
            Heard::Opened(protocol) => {
                self.0
                    .version
                    .set(Some(if protocol == PROTOCOLS[0] { 2 } else { 1 }));
                for early in self.0.early.take() {
                    let _ = early.send(());
                }
            }
            Heard::Text(text) => self.read(&text),
            Heard::Closed => {
                let ended = self.0.ended.borrow().clone();
                self.0.finish(ended);
            }
        }
    }

    fn read(&self, text: &str) {
        let Ok(message) = serde_json::from_str::<Message>(text) else {
            return;
        };
        if self.0.closed.get() || Some(message.version) != self.0.version.get() {
            return;
        }
        match message.event.as_deref() {
            Some("closed") => *self.0.ended.borrow_mut() = message.error,
            Some("changes") if message.changes.is_array() => (self.0.tell)(Said::Changes {
                version: message.media_version,
                changes: each(&message.changes),
            }),
            Some("live") => (self.0.tell)(Said::Live(each(&message.messages))),
            // A message this version does not know is passed over, as the protocol says of additions.
            Some(_) => {}
            None => {
                let waited = self.0.waiting.borrow_mut().remove(&message.request_id);
                if let Some((answer, limit)) = waited {
                    self.0.turns.stop(limit);
                    let _ = answer.send(match message.error {
                        Some(refused) => Err(refused),
                        None => Ok(message.result),
                    });
                }
            }
        }
    }
}

impl Inner {
    fn finish(&self, ended: Option<Refused>) {
        if self.closed.replace(true) {
            return;
        }
        self.socket.take();
        self.early.take();
        for (_, (answer, limit)) in self.waiting.take() {
            self.turns.stop(limit);
            let _ = answer.send(Err(ended.clone().unwrap_or_else(lost)));
        }
        (self.tell)(Said::Closed(ended));
    }

    fn gone(&self) -> Refused {
        self.ended.borrow().clone().unwrap_or_else(lost)
    }

    async fn ask(self: Rc<Self>, method: Method, payload: Value) -> Answer {
        if self.version.get().is_none() && !self.closed.get() {
            let (open, opened) = oneshot::channel();
            self.early.borrow_mut().push(open);
            let _ = opened.await;
        }
        let version = self.version.get();
        let (Some(version), false) = (version, self.closed.get()) else {
            return Err(self.gone());
        };
        let request = random::<16>();
        let (answer, answered) = oneshot::channel();
        let limit = self.turns.after(ANSWER, {
            let (inner, request) = (Rc::downgrade(&self), request.clone());
            move || {
                let late = inner
                    .upgrade()
                    .and_then(|inner| inner.waiting.borrow_mut().remove(&request));
                if let Some((answer, _)) = late {
                    let _ = answer.send(Err(Refused {
                        retryable: Some(true),
                        ..Refused::new("unavailable", None, "The call did not answer in time.")
                    }));
                }
            }
        });
        self.waiting
            .borrow_mut()
            .insert(request.clone(), (answer, limit));
        let text = json!({
            "version": version,
            "requestId": request,
            "operationId": random::<16>(),
            "callId": self.place.call,
            "endpointId": self.place.endpoint,
            "mediaEpoch": self.epoch.get(),
            "method": method.name(),
            "payload": payload,
        });
        if let Some(socket) = &*self.socket.borrow() {
            socket.say(text.to_string());
        }
        answered.await.unwrap_or_else(|_| Err(self.gone()))
    }
}

impl Line for Session {
    fn request(&self, method: Method, payload: Value) -> Soon<Answer> {
        Box::pin(self.0.clone().ask(method, payload))
    }
    fn follow(&self, epoch: u64) {
        self.0.epoch.set(epoch);
    }
    fn close(&self) {
        self.0.finish(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Wire(Rc<RefCell<Vec<Value>>>);
    impl Speak for Wire {
        fn say(&self, text: String) {
            self.0
                .borrow_mut()
                .push(serde_json::from_str(&text).unwrap());
        }
    }

    struct Test {
        turns: Turns,
        line: Session,
        sent: Rc<RefCell<Vec<Value>>>,
        said: Rc<RefCell<Vec<Said>>>,
        answers: Rc<RefCell<Vec<Answer>>>,
    }
    impl Test {
        fn new() -> Self {
            let (turns, wire) = (Turns::played(), Wire::default());
            let (sent, said) = (wire.0.clone(), Rc::new(RefCell::new(vec![])));
            let place = Place {
                call: "call-1".into(),
                endpoint: "desk".into(),
                epoch: 3,
            };
            let tell = said.clone();
            let line = Session::new(
                turns.clone(),
                place,
                Rc::new(move |heard| tell.borrow_mut().push(heard)),
                Box::new(wire),
            );
            Self {
                turns,
                line,
                sent,
                said,
                answers: Rc::default(),
            }
        }
        fn ask(&self, method: Method, payload: Value) {
            let (asked, answers) = (self.line.request(method, payload), self.answers.clone());
            self.turns.spawn(async move {
                let answer = asked.await;
                answers.borrow_mut().push(answer);
            });
            self.turns.settle();
        }
        fn hear(&self, said: Value) {
            self.line.hear(Heard::Text(said.to_string()));
            self.turns.settle();
        }
        fn id(&self, at: usize) -> String {
            self.sent.borrow()[at]["requestId"].as_str().unwrap().into()
        }
    }

    #[test]
    fn requests_wait_for_the_socket_and_are_answered_by_their_ids() {
        let test = Test::new();
        test.ask(Method::Open, json!({ "grant": "g" }));
        assert!(
            test.sent.borrow().is_empty(),
            "nothing is said before it is open"
        );
        test.line
            .hear(Heard::Opened("open-workspace.rtc.v2".into()));
        test.turns.settle();
        test.line.follow(4);
        test.ask(Method::Sync, json!({}));
        let (first, second) = (test.id(0), test.id(1));
        {
            let sent = test.sent.borrow();
            assert_eq!(sent[0]["method"], "session.open");
            assert_eq!(sent[0]["payload"], json!({ "grant": "g" }));
            assert_eq!(
                (&sent[0]["version"], &sent[0]["mediaEpoch"]),
                (&json!(2), &json!(3))
            );
            assert_eq!(
                (&sent[0]["callId"], &sent[0]["endpointId"]),
                (&json!("call-1"), &json!("desk"))
            );
            assert_eq!(sent[1]["mediaEpoch"], 4);
            assert_ne!(sent[0]["operationId"], sent[1]["operationId"]);
        }
        // Another version, no JSON and what nobody asked are passed over.
        test.hear(json!({ "version": 1, "requestId": second, "result": 0 }));
        test.line.hear(Heard::Text("{".into()));
        test.hear(json!({ "version": 2, "requestId": "nobody", "result": 0 }));
        assert!(test.answers.borrow().is_empty());
        test.hear(json!({ "version": 2, "requestId": second, "error": { "code": "conflict", "reason": "stale_epoch", "message": "Old." } }));
        test.hear(json!({ "version": 2, "requestId": first, "result": { "a": 1 } }));
        let answers = test.answers.borrow();
        assert!(answers[0].as_ref().unwrap_err().because("stale_epoch"));
        assert_eq!(answers[1], Ok(json!({ "a": 1 })));
    }

    #[test]
    fn a_request_without_an_answer_fails_in_time_and_with_the_connection() {
        let test = Test::new();
        test.line
            .hear(Heard::Opened("open-workspace.rtc.v1".into()));
        test.ask(Method::Sync, json!({}));
        assert_eq!(test.sent.borrow()[0]["version"], 1);
        test.turns.pass(ANSWER);
        let late = test.answers.borrow_mut().pop().unwrap().unwrap_err();
        assert_eq!(
            (late.code.as_str(), late.retryable),
            ("unavailable", Some(true))
        );
        test.ask(Method::Sync, json!({}));
        test.hear(json!({ "version": 1, "event": "closed", "error": { "code": "forbidden", "reason": "stale_session", "message": "Taken over." } }));
        test.line.hear(Heard::Closed);
        test.turns.settle();
        test.ask(Method::Sync, json!({}));
        for answer in &*test.answers.borrow() {
            assert_eq!(answer.as_ref().unwrap_err().message, "Taken over.");
        }
        assert_eq!(test.sent.borrow().len(), 2, "nothing is said after the end");
        let said = test.said.borrow();
        assert!(matches!(&said[..], [Said::Closed(Some(why))] if why.because("stale_session")));
    }

    #[test]
    fn what_changed_is_told_in_order_and_what_is_not_known_is_left_out() {
        let test = Test::new();
        test.line
            .hear(Heard::Opened("open-workspace.rtc.v2".into()));
        test.hear(json!({ "version": 2, "event": "changes", "mediaVersion": 9, "changes": [
            { "type": "producer.changed", "producer": { "id": "p", "participant": "a", "endpoint": "e", "source": "screen-audio", "kind": "audio", "paused": true } },
            { "type": "later", "x": 1 }, { "type": "media.epoch", "mediaEpoch": 5, "reason": "placed_again" },
        ] }));
        test.hear(json!({ "version": 2, "event": "live", "messages": [
            { "type": "caption", "caption": { "id": "c", "participant": "a", "text": "Hello", "final": false, "startAt": 4 } },
            { "type": "reaction", "reaction": { "id": "r", "emoji": "🎉", "at": 5 } }, { "type": "sources.updated", "answer": "x", "at": 1 },
        ] }));
        test.hear(json!({ "version": 2, "event": "later" }));
        test.line.close();
        test.line.hear(Heard::Closed);
        let said = test.said.borrow();
        let Said::Changes {
            version: 9,
            changes,
        } = &said[0]
        else {
            panic!("{said:?}")
        };
        assert!(
            matches!(&changes[0], Change::Producer { producer } if producer.source == Source::ScreenAudio && producer.paused)
        );
        assert_eq!(
            changes[1..],
            [Change::Later, Change::Epoch { media_epoch: 5 }]
        );
        let Said::Live(live) = &said[1] else {
            panic!("{said:?}")
        };
        assert!(
            matches!(&live[0], LiveMessage::Caption { caption } if caption.text == "Hello" && !caption.whole)
        );
        assert!(matches!(&live[1], LiveMessage::Reaction { reaction } if reaction.emoji == "🎉"));
        assert_eq!(said[2..], [Said::Closed(None)], "the end is told once");
    }

    use crate::contract::Source;
}

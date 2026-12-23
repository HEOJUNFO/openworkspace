//! How a call is entered: from the lobby of a meeting, by answering a ring, on another of the person's devices, and
//! again after the connection was lost.

use ows_api::{
    meet::{SessionJoin, SessionJoinInput},
    rtc::{
        CallAnswer, CallAnswerInput, CallGet, CallGetInput, CallJoin, CallJoinInput,
        CallRingingInput,
    },
};
use ows_calls::contract::{IceServer, Refused};
use ows_client::{Api, CallError, api::Answer};
use ows_ui::Route;
use serde::{Deserialize, Serialize};

/// What this client says it is. The server knows pages and phones, and gives each of them the same call.
const KIND: &str = "page";

/// A meeting, or a call of people who ring each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    /// By the meeting's code.
    Meeting(String),
    /// By the call's id.
    Call(String),
}
impl At {
    pub fn route(&self) -> Route {
        match self {
            Self::Meeting(code) => Route::of(["meet", code]),
            Self::Call(call) => Route::of(["meet", "call", call]),
        }
    }
}

/// How a person comes in.
#[derive(Clone, Debug, Default)]
pub struct Way {
    /// The place this client has in the call already.
    pub endpoint: Option<String>,
    /// The person was rung, and says yes.
    pub answers: bool,
    /// Only listens and looks on, while another device of the person speaks.
    pub listens: bool,
    /// Takes the place of the person's other device.
    pub handover: bool,
}

/// The server's `JoinAnswer`, whichever capability gave it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Joined {
    pub admission: Admission,
    pub call: Entered,
    pub participant: String,
    pub endpoint: Option<String>,
    pub grant: Option<String>,
    pub ice_servers: Option<Vec<IceServer>>,
    pub media: Media,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Admission {
    /// `admit`, `wait` or `deny`.
    pub outcome: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Entered {
    pub id: String,
    pub mode: String,
    pub media_epoch: u64,
}
/// Whether the workspace has a media service for the call: `ready`, `not_configured` or `unavailable`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Media {
    pub state: String,
}

fn read(answer: impl Serialize) -> Answer<Joined> {
    let read = serde_json::to_value(answer).and_then(serde_json::from_value);
    read.map_err(|error| CallError::Unreadable(error.to_string()))
}

/// Enters. It may take its time.
pub fn enter(api: &Api, at: &At, way: &Way) -> Answer<Joined> {
    let client_kind = Some(KIND.to_owned());
    let mode = way.listens.then(|| "listen".to_owned());
    let handover = way.handover.then_some(true);
    let endpoint = way.endpoint.clone();
    match at {
        At::Meeting(code) => {
            let answer = api.call::<SessionJoin>(&SessionJoinInput {
                code: Some(code.clone()),
                client_kind,
                mode,
                handover,
                endpoint,
                ..Default::default()
            })?;
            read(answer.join)
        }
        At::Call(call) if way.answers => read(api.call::<CallAnswer>(&CallAnswerInput {
            call: call.clone(),
            accept: true,
            client_kind,
            mode,
            handover,
            endpoint,
        })?),
        At::Call(call) => read(api.call::<CallJoin>(&CallJoinInput {
            call: call.clone(),
            client_kind,
            mode,
            handover,
            endpoint,
        })?),
    }
}

/// Whether another device of the person speaks for them in this call, which is why the server does not let this one in
/// just so.
pub fn is_elsewhere(api: &Api, call: &str) -> bool {
    let input = CallGetInput {
        call: call.to_owned(),
        ..Default::default()
    };
    let Ok(answer) = api.call::<CallGet>(&input) else {
        return false;
    };
    let you = answer.you.participant;
    let mut people = answer.participants.into_iter();
    let own = people.find(|person| Some(&person.id) == you.as_ref());
    own.is_some_and(|own| own.endpoints.iter().any(|device| device.mode == "publish"))
}

/// A new grant for the place this client has, for `ows_calls::call::Again`.
pub fn again(api: &Api, at: &At, endpoint: &str) -> Result<Option<(String, u64)>, Refused> {
    let way = Way {
        endpoint: Some(endpoint.to_owned()),
        ..Default::default()
    };
    let joined = enter(api, at, &way).map_err(|error| match error {
        CallError::Refused(said) => Refused {
            reason: said.detail["reason"].as_str().map(str::to_owned),
            retryable: Some(said.retryable),
            code: said.code,
            message: said.message,
        },
        error => Refused {
            retryable: Some(true),
            ..Refused::new("unavailable", None, &error.to_string())
        },
    })?;
    let epoch = joined.call.media_epoch;
    Ok(joined.grant.map(|grant| (grant, epoch)))
}

/// Nothing is asked of who rings.
pub fn ringing() -> CallRingingInput {
    CallRingingInput {}
}

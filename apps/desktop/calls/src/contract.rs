//! What a client and the server say to each other about a call's media, as `platform/core/src/call-signaling.ts`,
//! `call.ts` and `call-agent.ts` have it. A field or a message that is not known here is passed over: the server may
//! be newer than the client.

use crate::rtp::{Capabilities, Kind, Sent};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Videos of one source a device receives at a time (`CALL_DEFAULTS.videos`).
pub const VIDEOS: usize = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    Microphone,
    Camera,
    Screen,
    ScreenAudio,
}
impl Source {
    pub const ALL: [Self; 4] = [
        Self::Microphone,
        Self::Camera,
        Self::Screen,
        Self::ScreenAudio,
    ];
    pub fn kind(self) -> Kind {
        match self {
            Self::Microphone | Self::ScreenAudio => Kind::Audio,
            Self::Camera | Self::Screen => Kind::Video,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Microphone => "microphone",
            Self::Camera => "camera",
            Self::Screen => "screen",
            Self::ScreenAudio => "screen-audio",
        }
    }
    /// What the call's rules call publishing it.
    pub fn action(self) -> &'static str {
        match self {
            Self::Microphone => "media.publishAudio",
            Self::Camera => "media.publishVideo",
            Self::Screen | Self::ScreenAudio => "media.publishScreen",
        }
    }
}

/// A track of the call, as the server lists it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Producer {
    pub id: String,
    pub participant: String,
    pub endpoint: String,
    pub source: Source,
    pub kind: Kind,
    #[serde(default)]
    pub paused: bool,
}

/// How a transport is reached.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ice {
    pub username_fragment: String,
    pub password: String,
    pub ice_lite: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Candidate {
    pub foundation: String,
    pub priority: u64,
    /// The older name of `address`.
    pub ip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    pub protocol: String,
    pub port: u16,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_type: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fingerprint {
    pub algorithm: String,
    pub value: String,
}

/// How a side proves who it is when the connection is made.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dtls {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    pub fingerprints: Vec<Fingerprint>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Transport {
    pub id: String,
    pub ice_parameters: Ice,
    pub ice_candidates: Vec<Candidate>,
    pub dtls_parameters: Dtls,
}

/// A track that is received, as the server sends it to this device.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Consumer {
    pub id: String,
    pub producer: String,
    pub source: Source,
    pub kind: Kind,
    #[serde(default)]
    pub rtp_parameters: Sent,
}

/// STUN and TURN servers, with credentials that expire.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IceServer {
    pub urls: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}
impl IceServer {
    /// Whether media can be sent through it, not only looked for with it.
    pub fn relays(&self) -> bool {
        self.urls.iter().any(|url| {
            let scheme = url.trim().split(':').next().unwrap_or_default();
            ["turn", "turns"]
                .iter()
                .any(|name| scheme.eq_ignore_ascii_case(name))
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct You {
    pub actions: Vec<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Own {
    pub transports: Vec<OwnTransport>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct OwnTransport {
    pub id: String,
}

/// The formats every device that receives in the call can use, as `video/vp8`. A server that does not say names none.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Formats {
    pub audio: Vec<String>,
    pub video: Vec<String>,
}

/// The call's media as the server has it: what a device sets itself up from, and catches up with.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Snapshot {
    pub you: You,
    pub producers: Vec<Producer>,
    pub own: Own,
    pub media_epoch: u64,
    pub media_version: u64,
    pub router_rtp_capabilities: Capabilities,
    pub codecs: Formats,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type")]
pub enum Change {
    #[serde(rename = "producer.added", alias = "producer.changed")]
    Producer { producer: Producer },
    #[serde(rename = "producer.removed")]
    Removed { producer: String, reason: String },
    #[serde(rename = "transport.closed")]
    TransportClosed { transport: String, reason: String },
    #[serde(rename = "consumer.closed")]
    ConsumerClosed { consumer: String, producer: String },
    #[serde(rename = "media.epoch", rename_all = "camelCase")]
    Epoch { media_epoch: u64 },
    #[serde(rename = "codecs.changed")]
    Formats { codecs: Formats },
    #[serde(rename = "call.changed")]
    Call,
    #[serde(other)]
    Later,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    #[serde(default)]
    pub media_version: u64,
    pub changes: Vec<Change>,
}

/// Why the server refused, or why nothing was answered.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Refused {
    pub code: String,
    pub reason: Option<String>,
    /// In the person's language, where the server wrote it.
    pub message: String,
    pub retryable: Option<bool>,
}
impl Refused {
    pub fn new(code: &str, reason: Option<&str>, message: &str) -> Self {
        Self {
            code: code.into(),
            reason: reason.map(str::to_owned),
            message: message.into(),
            retryable: None,
        }
    }
    pub fn because(&self, reason: &str) -> bool {
        self.reason.as_deref() == Some(reason)
    }
}

/// What is told while a call runs and kept nowhere.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum LiveMessage {
    /// Who hears the room now: an agent and its person, for as long as the list is not empty.
    #[serde(rename = "listening")]
    Listening { listening: Vec<Value> },
    #[serde(rename = "caption")]
    Caption { caption: Caption },
    #[serde(rename = "agent.state")]
    AgentState { participant: String, state: String },
    #[serde(rename = "reaction")]
    Reaction { reaction: Reaction },
    #[serde(rename = "reactions.state")]
    Reactions { enabled: bool },
    #[serde(other)]
    Later,
}

/// One piece of what was said on one microphone. A later one of the same id takes its place.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Caption {
    pub id: String,
    pub participant: String,
    pub by_agent: bool,
    pub text: String,
    #[serde(rename = "final")]
    pub whole: bool,
    pub translation: Option<Translation>,
    pub start_at: i64,
    pub end_at: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Translation {
    pub language: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Reaction {
    pub id: String,
    pub emoji: String,
    pub at: i64,
    pub sender_name: Option<String>,
}

/// The formats of a call this device has, in lower case: the matrix of `supportedCodecs`.
pub fn carries(capabilities: &Capabilities, kind: Kind) -> bool {
    let known: &[&str] = match kind {
        Kind::Audio => &["audio/opus"],
        Kind::Video => &["video/vp8", "video/h264"],
    };
    capabilities
        .codecs
        .iter()
        .any(|codec| known.contains(&codec.mime_type.to_ascii_lowercase().as_str()))
}

/// Messages one after the other: what is not known or not readable is left out, the rest is kept.
pub(crate) fn each<T: serde::de::DeserializeOwned>(list: &Value) -> Vec<T> {
    let rows = list.as_array().into_iter().flatten();
    rows.filter_map(|row| T::deserialize(row).ok()).collect()
}

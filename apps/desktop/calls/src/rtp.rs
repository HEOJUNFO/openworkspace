//! What a device and a call can send each other: the rules mediasoup-client's `ortc` applies, in Rust. The device
//! says what it can do, the call's router says what it speaks, and from the two follow what is sent, what is received
//! and what the other side is told. `tests/negotiation` holds the two implementations together.

use crate::h264;
use serde::{Deserialize, Serialize, de};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Audio,
    Video,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Audio => "audio",
            Self::Video => "video",
        }
    }
}

/// What a parameter of a format says: a number where its text is one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Parameter {
    Number(serde_json::Number),
    Text(String),
}
impl Parameter {
    /// A text is a number where writing the number gives the same text.
    pub fn read(text: &str) -> Self {
        let whole = text.parse::<i64>().ok().map(serde_json::Number::from);
        let number = whole.or_else(|| serde_json::Number::from_f64(text.parse().ok()?));
        match number {
            Some(number) if number.to_string() == text => Self::Number(number),
            _ => Self::Text(text.to_owned()),
        }
    }
    pub fn number(&self) -> Option<u64> {
        match self {
            Self::Number(number) => number.as_u64(),
            Self::Text(_) => None,
        }
    }
}
impl From<i64> for Parameter {
    fn from(number: i64) -> Self {
        Self::Number(number.into())
    }
}
impl From<&str> for Parameter {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}
impl fmt::Display for Parameter {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Number(number) => number.fmt(to),
            Self::Text(text) => to.write_str(text),
        }
    }
}

/// The parameters of a format in the order they were given, which is the order they are written in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parameters(Vec<(String, Parameter)>);
impl Parameters {
    /// `a=1;b=x`, as a description has them. A name alone has an empty text.
    pub fn read(text: &str) -> Self {
        let mut parameters = Self::default();
        for part in text.split(';') {
            let part = part.strip_prefix(char::is_whitespace).unwrap_or(part);
            match part.split_once('=') {
                Some((name, value)) if !value.is_empty() => {
                    parameters.set(name, Parameter::read(value))
                }
                _ if part.len() > 1 => parameters.set(part, "".into()),
                _ => {}
            }
        }
        parameters
    }
    pub fn get(&self, name: &str) -> Option<&Parameter> {
        let found = self.0.iter().find(|(known, _)| known == name)?;
        Some(&found.1)
    }
    pub fn set(&mut self, name: &str, value: Parameter) {
        match self.0.iter_mut().find(|(known, _)| known == name) {
            Some((_, known)) => *known = value,
            None => self.0.push((name.to_owned(), value)),
        }
    }
    pub fn remove(&mut self, name: &str) {
        self.0.retain(|(known, _)| known != name);
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Parameter)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }
}
impl fmt::Display for Parameters {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        for (index, (name, value)) in self.0.iter().enumerate() {
            write!(to, "{}{name}={value}", if index == 0 { "" } else { ";" })?;
        }
        Ok(())
    }
}
impl Serialize for Parameters {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_map(self.0.iter().map(|(name, value)| (name, value)))
    }
}
impl<'de> Deserialize<'de> for Parameters {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> de::Visitor<'de> for Read {
            type Value = Parameters;
            fn expecting(&self, to: &mut fmt::Formatter) -> fmt::Result {
                to.write_str("the parameters of a format")
            }
            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Parameters, A::Error> {
                let mut parameters = Parameters::default();
                while let Some((name, value)) = map.next_entry::<String, Option<Parameter>>()? {
                    parameters.set(&name, value.unwrap_or_else(|| "".into()));
                }
                Ok(parameters)
            }
            fn visit_unit<E: de::Error>(self) -> Result<Parameters, E> {
                Ok(Parameters::default())
            }
        }
        from.deserialize_any(Read)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Feedback {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub parameter: String,
}

/// A format a device or a router has.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Codec {
    pub kind: Kind,
    pub mime_type: String,
    pub preferred_payload_type: u8,
    pub clock_rate: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u8>,
    pub parameters: Parameters,
    pub rtcp_feedback: Vec<Feedback>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    SendRecv,
    SendOnly,
    RecvOnly,
    Inactive,
}
impl Direction {
    pub fn name(self) -> &'static str {
        match self {
            Self::SendRecv => "sendrecv",
            Self::SendOnly => "sendonly",
            Self::RecvOnly => "recvonly",
            Self::Inactive => "inactive",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Extension {
    pub kind: Kind,
    pub uri: String,
    pub preferred_id: u16,
    pub preferred_encrypt: bool,
    pub direction: Direction,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Capabilities {
    pub codecs: Vec<Codec>,
    pub header_extensions: Vec<Extension>,
}

/// A format as one track is sent in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SentCodec {
    pub mime_type: String,
    pub payload_type: u8,
    pub clock_rate: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u8>,
    pub parameters: Parameters,
    pub rtcp_feedback: Vec<Feedback>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentExtension {
    pub uri: String,
    pub id: u16,
    pub encrypt: bool,
    pub parameters: Parameters,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repair {
    pub ssrc: u32,
}

/// One size a track is sent in, with what the sender keeps to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Encoding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssrc: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtx: Option<Repair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scalability_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale_resolution_down_by: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_bitrate: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_framerate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_priority: Option<Priority>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Priority {
    VeryLow,
    Low,
    Medium,
    High,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Rtcp {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cname: Option<String>,
    pub reduced_size: bool,
}
impl Default for Rtcp {
    fn default() -> Self {
        Self {
            cname: None,
            reduced_size: true,
        }
    }
}

/// How one track is sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mid: Option<String>,
    pub codecs: Vec<SentCodec>,
    pub header_extensions: Vec<SentExtension>,
    pub encodings: Vec<Encoding>,
    pub rtcp: Rtcp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msid: Option<String>,
}

/// A format both sides have, with what each calls it.
#[derive(Clone, Debug)]
struct SharedCodec {
    kind: Kind,
    mime_type: String,
    clock_rate: u32,
    channels: Option<u8>,
    local: u8,
    local_rtx: Option<u8>,
    remote: u8,
    remote_rtx: Option<u8>,
    local_parameters: Parameters,
    remote_parameters: Parameters,
    feedback: Vec<Feedback>,
}
#[derive(Clone, Debug)]
struct SharedExtension {
    kind: Kind,
    uri: String,
    send: u16,
    receive: u16,
    encrypt: bool,
    direction: Direction,
}

/// What a device and the call's router have in common.
#[derive(Clone, Debug, Default)]
pub struct Shared {
    codecs: Vec<SharedCodec>,
    extensions: Vec<SharedExtension>,
}

pub(crate) fn repairs(mime_type: &str) -> bool {
    mime_type
        .split_once('/')
        .is_some_and(|(_, name)| name.eq_ignore_ascii_case("rtx"))
}

/// Fills in what a description may leave out. A format whose name is none is refused.
pub fn normalize(capabilities: &mut Capabilities) -> Result<(), String> {
    for codec in &mut capabilities.codecs {
        codec.kind = kind_of(&codec.mime_type)?;
        codec.channels = match codec.kind {
            Kind::Audio => Some(codec.channels.unwrap_or(1)),
            Kind::Video => None,
        };
    }
    Ok(())
}

pub(crate) fn normalize_sent(sent: &mut Sent) -> Result<(), String> {
    for codec in &mut sent.codecs {
        codec.channels = match kind_of(&codec.mime_type)? {
            Kind::Audio => Some(codec.channels.unwrap_or(1)),
            Kind::Video => None,
        };
    }
    Ok(())
}

pub(crate) fn kind_of(mime_type: &str) -> Result<Kind, String> {
    match mime_type.split_once('/') {
        Some((kind, name)) if !name.is_empty() && kind.eq_ignore_ascii_case("audio") => {
            Ok(Kind::Audio)
        }
        Some((kind, name)) if !name.is_empty() && kind.eq_ignore_ascii_case("video") => {
            Ok(Kind::Video)
        }
        _ => Err(format!("{mime_type:?} is no format of sound or pictures")),
    }
}

/// Whether two formats are the same one, and the H.264 profile they agree on, where they are H.264.
fn same(
    (one, one_rate, one_channels, own): (&str, u32, Option<u8>, &Parameters),
    (other, other_rate, other_channels, theirs): (&str, u32, Option<u8>, &Parameters),
) -> Option<Option<Option<String>>> {
    if !one.eq_ignore_ascii_case(other) || one_rate != other_rate || one_channels != other_channels
    {
        return None;
    }
    let equal = |name: &str| {
        let nothing = Parameter::from(0);
        own.get(name).unwrap_or(&nothing) == theirs.get(name).unwrap_or(&nothing)
    };
    match one.to_ascii_lowercase().as_str() {
        "video/h264" if equal("packetization-mode") => h264::agreed(own, theirs).map(Some),
        "video/vp9" if equal("profile-id") => Some(None),
        "video/h264" | "video/vp9" => None,
        _ => Some(None),
    }
}
fn facts(codec: &Codec) -> (&str, u32, Option<u8>, &Parameters) {
    (
        &codec.mime_type,
        codec.clock_rate,
        codec.channels,
        &codec.parameters,
    )
}
fn set_profile(parameters: &mut Parameters, profile: &Option<String>) {
    match profile {
        Some(profile) => parameters.set("profile-level-id", profile.as_str().into()),
        None => parameters.remove("profile-level-id"),
    }
}

/// What both have, in the order the router prefers. The two H.264 descriptions are changed to the profile they agree
/// on, as mediasoup-client does: a later description of this device is matched against the router's changed one.
pub fn shared(local: &mut Capabilities, remote: &mut Capabilities) -> Shared {
    let mut shared = Shared::default();
    for theirs in &mut remote.codecs {
        if repairs(&theirs.mime_type) {
            continue;
        }
        let Some((own, profile)) = local.codecs.iter_mut().find_map(|own| {
            let agreed = same(facts(own), facts(theirs))?;
            Some((own, agreed))
        }) else {
            continue;
        };
        if let Some(profile) = profile {
            set_profile(&mut own.parameters, &profile);
            set_profile(&mut theirs.parameters, &profile);
        }
        shared.codecs.push(SharedCodec {
            kind: own.kind,
            mime_type: own.mime_type.clone(),
            clock_rate: own.clock_rate,
            channels: own.channels,
            local: own.preferred_payload_type,
            local_rtx: None,
            remote: theirs.preferred_payload_type,
            remote_rtx: None,
            local_parameters: own.parameters.clone(),
            remote_parameters: theirs.parameters.clone(),
            feedback: own
                .rtcp_feedback
                .iter()
                .filter(|feedback| theirs.rtcp_feedback.contains(feedback))
                .cloned()
                .collect(),
        });
    }
    let repair = |codecs: &[Codec], of: u8| {
        codecs
            .iter()
            .find(|codec| {
                repairs(&codec.mime_type)
                    && codec.parameters.get("apt").and_then(Parameter::number) == Some(of.into())
            })
            .map(|codec| codec.preferred_payload_type)
    };
    for codec in &mut shared.codecs {
        let (own, theirs) = (
            repair(&local.codecs, codec.local),
            repair(&remote.codecs, codec.remote),
        );
        if own.is_some() && theirs.is_some() {
            (codec.local_rtx, codec.remote_rtx) = (own, theirs);
        }
    }
    for theirs in &remote.header_extensions {
        let found = |own: &&Extension| own.kind == theirs.kind && own.uri == theirs.uri;
        let Some(own) = local.header_extensions.iter().find(found) else {
            continue;
        };
        shared.extensions.push(SharedExtension {
            kind: theirs.kind,
            uri: theirs.uri.clone(),
            send: own.preferred_id,
            receive: theirs.preferred_id,
            encrypt: own.preferred_encrypt,
            // What the router receives is what this device sends.
            direction: match theirs.direction {
                Direction::RecvOnly => Direction::SendOnly,
                Direction::SendOnly => Direction::RecvOnly,
                direction => direction,
            },
        });
    }
    shared
}

const TRANSPORT_WIDE: &str =
    "http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01";
const SEND_TIME: &str = "http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time";

impl Shared {
    /// What this device can receive, or send, in the call.
    pub fn capabilities(&self, sending: bool) -> Capabilities {
        let mut capabilities = Capabilities::default();
        for codec in &self.codecs {
            let (payload, rtx) = if sending {
                (codec.local, codec.local_rtx)
            } else {
                (codec.remote, codec.remote_rtx)
            };
            capabilities.codecs.push(Codec {
                kind: codec.kind,
                mime_type: codec.mime_type.clone(),
                preferred_payload_type: payload,
                clock_rate: codec.clock_rate,
                channels: codec.channels,
                parameters: codec.local_parameters.clone(),
                rtcp_feedback: codec.feedback.clone(),
            });
            if let Some(rtx) = rtx {
                capabilities.codecs.push(Codec {
                    kind: codec.kind,
                    mime_type: format!("{}/rtx", codec.kind.name()),
                    preferred_payload_type: rtx,
                    clock_rate: codec.clock_rate,
                    channels: None,
                    parameters: Parameters(vec![("apt".into(), i64::from(payload).into())]),
                    rtcp_feedback: vec![],
                });
            }
        }
        let way = if sending {
            Direction::SendOnly
        } else {
            Direction::RecvOnly
        };
        for extension in &self.extensions {
            if extension.direction == Direction::SendRecv || extension.direction == way {
                capabilities.header_extensions.push(Extension {
                    kind: extension.kind,
                    uri: extension.uri.clone(),
                    preferred_id: if sending {
                        extension.send
                    } else {
                        extension.receive
                    },
                    preferred_encrypt: extension.encrypt,
                    direction: extension.direction,
                });
            }
        }
        capabilities
    }

    /// How a track of this kind is sent, in every format both have. Where it is sent and in which sizes is not in it.
    pub fn sending(&self, kind: Kind) -> Sent {
        self.sent(kind, |codec| &codec.local_parameters)
    }

    /// The same as the answer to this device's offer says it: with the router's parameters, and with one way of
    /// telling how much the network carries.
    pub fn answering(&self, kind: Kind) -> Sent {
        let mut sent = self.sent(kind, |codec| &codec.remote_parameters);
        let has = |uri: &str| {
            sent.header_extensions
                .iter()
                .any(|extension| extension.uri == uri)
        };
        let unused: &[&str] = if has(TRANSPORT_WIDE) {
            &["goog-remb"]
        } else if has(SEND_TIME) {
            &["transport-cc"]
        } else {
            &["transport-cc", "goog-remb"]
        };
        for codec in &mut sent.codecs {
            codec
                .rtcp_feedback
                .retain(|feedback| !unused.contains(&feedback.kind.as_str()));
        }
        sent
    }

    fn sent(&self, kind: Kind, parameters: impl Fn(&SharedCodec) -> &Parameters) -> Sent {
        let mut sent = Sent::default();
        for codec in self.codecs.iter().filter(|codec| codec.kind == kind) {
            sent.codecs.push(SentCodec {
                mime_type: codec.mime_type.clone(),
                payload_type: codec.local,
                clock_rate: codec.clock_rate,
                channels: codec.channels,
                parameters: parameters(codec).clone(),
                rtcp_feedback: codec.feedback.clone(),
            });
            if let Some(rtx) = codec.local_rtx {
                sent.codecs.push(SentCodec {
                    mime_type: format!("{}/rtx", kind.name()),
                    payload_type: rtx,
                    clock_rate: codec.clock_rate,
                    channels: None,
                    parameters: Parameters(vec![("apt".into(), i64::from(codec.local).into())]),
                    rtcp_feedback: vec![],
                });
            }
        }
        for extension in &self.extensions {
            if extension.kind == kind
                && matches!(
                    extension.direction,
                    Direction::SendRecv | Direction::SendOnly
                )
            {
                sent.header_extensions.push(SentExtension {
                    uri: extension.uri.clone(),
                    id: extension.send,
                    encrypt: extension.encrypt,
                    parameters: Parameters::default(),
                });
            }
        }
        sent
    }
}

/// The one format a track is sent in, with its repair: the wished one, or the first.
pub fn chosen(codecs: Vec<SentCodec>, wish: Option<&Codec>) -> Option<Vec<SentCodec>> {
    let first = match wish {
        None => 0,
        Some(wish) => codecs.iter().position(|codec| {
            let facts = (
                codec.mime_type.as_str(),
                codec.clock_rate,
                codec.channels,
                &codec.parameters,
            );
            same(facts, self::facts(wish)).is_some()
        })?,
    };
    let mut from = codecs.into_iter().skip(first);
    let mut chosen = vec![from.next()?];
    chosen.extend(from.next().filter(|codec| repairs(&codec.mime_type)));
    Some(chosen)
}

pub fn can_send(kind: Kind, capabilities: &Capabilities) -> bool {
    capabilities.codecs.iter().any(|codec| codec.kind == kind)
}

/// Whether a track sent like this can be received: its first format is one this device receives.
pub fn can_receive(sent: &Sent, capabilities: &Capabilities) -> bool {
    sent.codecs.first().is_some_and(|first| {
        capabilities
            .codecs
            .iter()
            .any(|codec| codec.preferred_payload_type == first.payload_type)
    })
}

/// The empty track the server measures the network with, in the format of a track that is received.
pub(crate) fn probe(video: &Sent) -> Option<Sent> {
    let mut codec = video.codecs.first()?.clone();
    codec.payload_type = 127;
    Some(Sent {
        mid: Some("probator".into()),
        codecs: vec![codec],
        header_extensions: video.header_extensions.clone(),
        encodings: vec![Encoding {
            ssrc: Some(1234),
            ..Encoding::default()
        }],
        rtcp: Rtcp {
            cname: Some("probator".into()),
            reduced_size: true,
        },
        msid: None,
    })
}

/// The media library answers a request for a sound that was lost and does not say so in its description.
pub(crate) fn repeat_opus(capabilities: &mut Capabilities) {
    for codec in &mut capabilities.codecs {
        let nack = Feedback {
            kind: "nack".into(),
            parameter: String::new(),
        };
        let opus = ["audio/opus", "audio/multiopus"]
            .iter()
            .any(|name| codec.mime_type.eq_ignore_ascii_case(name));
        if opus && !codec.rtcp_feedback.contains(&nack) {
            codec.rtcp_feedback.push(nack);
        }
    }
}

/// How many pictures of a second may be left out in steps: the number after `T` in `L1T3`.
pub(crate) fn temporal_layers(mode: &str) -> u32 {
    let read = |mode: &str| {
        let rest = mode.strip_prefix(['L', 'S'])?;
        let (_, temporal) = rest.split_once('T')?;
        let digits: String = temporal
            .chars()
            .take_while(char::is_ascii_digit)
            .take(2)
            .collect();
        digits.parse().ok()
    };
    read(mode).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameters_keep_their_order_and_know_numbers() {
        let read = Parameters::read("minptime=10; useinbandfec=1;x=01;profile-level-id=42e01f;cbr");
        assert_eq!(read.get("minptime"), Some(&Parameter::from(10)));
        assert_eq!(read.get("x"), Some(&Parameter::from("01")));
        assert_eq!(
            read.to_string(),
            "minptime=10;useinbandfec=1;x=01;profile-level-id=42e01f;cbr="
        );
        assert_eq!(temporal_layers("L1T3"), 3);
        assert_eq!(temporal_layers("S2T2h"), 2);
        assert_eq!(temporal_layers(""), 1);
    }
}

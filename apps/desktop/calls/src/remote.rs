//! The other side's descriptions, which nobody sends: the server speaks of transports and formats, and this writes
//! them down as the media library wants them, as mediasoup-client's `RemoteSdp` does.
//!
//! - For a sending connection it is the answer to each offer of this device, for a receiving one the offer.
//! - A section that ends is closed and its place taken by the next one. The first stays for as long as the connection
//!   does, because everything goes over the way that was found for it: it is only silenced.

use crate::{
    contract::{Candidate, Dtls, Ice},
    rtp::{Direction, Kind, Sent, SentCodec},
    sdp::Section,
};
use std::fmt::Write;

/// Named in every description, so that a trace of a call says who wrote it.
const WRITER: &str = concat!("ows-calls-", env!("CARGO_PKG_VERSION"));
const DEPENDENCIES: &str =
    "https://aomediacodec.github.io/av1-rtp-spec/#dependency-descriptor-rtp-header-extension";

pub struct Remote {
    ice: Ice,
    candidates: Vec<Candidate>,
    dtls: Dtls,
    version: u32,
    mixes_extensions: bool,
    parts: Vec<Part>,
    first: Option<String>,
}

/// One section of the description.
#[derive(Clone, Debug)]
struct Part {
    mid: String,
    kind: Kind,
    protocol: String,
    closed: bool,
    direction: Direction,
    setup: Option<&'static str>,
    codecs: Vec<SentCodec>,
    payloads: String,
    extensions: Vec<(u16, String)>,
    mixes_extensions: bool,
    msid: Option<(String, String)>,
    ssrcs: Vec<(u32, String)>,
    /// A track's packets and those that repair it.
    group: Option<(u32, u32)>,
    /// The sizes that are received, as the offer names them.
    sizes: Option<(Vec<String>, String)>,
}

/// What a track is received as.
pub struct Offered<'a> {
    pub mid: &'a str,
    pub kind: Kind,
    pub sent: &'a Sent,
    pub stream: &'a str,
    pub track: &'a str,
}

impl Remote {
    pub fn new(ice: Ice, candidates: Vec<Candidate>, dtls: Dtls) -> Self {
        Self {
            ice,
            candidates,
            dtls,
            version: 0,
            mixes_extensions: false,
            parts: vec![],
            first: None,
        }
    }

    pub fn restart(&mut self, ice: Ice) {
        self.ice = ice;
    }

    /// The part the server's side takes when the connection is made: the other one than this device's.
    pub fn take_role(&mut self, role: &str) {
        self.dtls.role = Some(role.to_owned());
        for part in &mut self.parts {
            if part.setup != Some("actpass") {
                part.setup = setup(role);
            }
        }
    }

    pub fn mix_extensions(&mut self) {
        self.mixes_extensions = true;
    }

    /// Where the next track that is sent comes to stand, and the section it takes the place of.
    pub fn next(&self) -> (usize, Option<String>) {
        match self.parts.iter().position(|part| part.closed) {
            Some(at) => (at, Some(self.parts[at].mid.clone())),
            None => (self.parts.len(), None),
        }
    }

    /// Takes a track this device offered to send. `start` is how much of the network a picture begins with, in kbit/s.
    pub fn send(
        &mut self,
        offer: &Section,
        reuses: Option<&str>,
        answer: &Sent,
        start: Option<u32>,
    ) {
        let mid = offer.one("mid").unwrap_or_default().to_owned();
        let kind = if offer.kind == "audio" {
            Kind::Audio
        } else {
            Kind::Video
        };
        let mut codecs = answer.codecs.clone();
        if let Some(start) = start {
            for codec in &mut codecs {
                if known_video(&codec.mime_type) {
                    codec
                        .parameters
                        .set("x-google-start-bitrate", i64::from(start).into());
                }
            }
        }
        let offered: Vec<&str> = offer
            .all("extmap")
            .filter_map(|line| line.split(' ').nth(1))
            .collect();
        // What the pictures of a stream need of each other is only told in formats the server forwards by it.
        let tells = codecs.iter().any(|codec| {
            ["video/av1", "video/h264"]
                .iter()
                .any(|name| codec.mime_type.eq_ignore_ascii_case(name))
        });
        let sizes = offer
            .one("simulcast")
            .and_then(|line| line.strip_prefix("send "))
            .map(|list| {
                let rids = offer
                    .all("rid")
                    .filter_map(|line| line.split_once(' '))
                    .filter(|(_, way)| way.split(' ').next() == Some("send"))
                    .map(|(rid, _)| rid.to_owned());
                let list = list.split(' ').next().unwrap_or_default();
                (rids.collect(), list.to_owned())
            });
        let part = Part {
            mid,
            kind,
            protocol: offer.protocol.clone(),
            closed: false,
            direction: Direction::RecvOnly,
            setup: self.dtls.role.as_deref().and_then(setup),
            payloads: payloads(&codecs),
            codecs,
            extensions: answer
                .header_extensions
                .iter()
                .filter(|extension| offered.contains(&extension.uri.as_str()))
                .filter(|extension| tells || extension.uri != DEPENDENCIES)
                .map(|extension| (extension.id, extension.uri.clone()))
                .collect(),
            mixes_extensions: offer.mixes_extensions(),
            msid: None,
            ssrcs: vec![],
            group: None,
            sizes,
        };
        self.place(part, reuses);
    }

    /// Offers this device a track of the call.
    pub fn receive(&mut self, offered: &Offered) {
        self.mix_extensions();
        let sent = offered.sent;
        let encoding = sent.encodings.first();
        let (ssrc, repair) = (
            encoding.and_then(|encoding| encoding.ssrc),
            encoding
                .and_then(|encoding| encoding.rtx)
                .map(|rtx| rtx.ssrc),
        );
        let part = Part {
            mid: offered.mid.to_owned(),
            kind: offered.kind,
            protocol: "UDP/TLS/RTP/SAVPF".into(),
            closed: false,
            direction: Direction::SendOnly,
            setup: Some("actpass"),
            codecs: sent.codecs.clone(),
            payloads: payloads(&sent.codecs),
            extensions: sent
                .header_extensions
                .iter()
                .map(|extension| (extension.id, extension.uri.clone()))
                .collect(),
            mixes_extensions: true,
            msid: Some((offered.stream.to_owned(), offered.track.to_owned())),
            ssrcs: match sent.rtcp.cname.as_deref() {
                Some(cname) if !cname.is_empty() => [ssrc, repair]
                    .into_iter()
                    .flatten()
                    .map(|number| (number, cname.to_owned()))
                    .collect(),
                _ => vec![],
            },
            group: ssrc.zip(repair),
            sizes: None,
        };
        // A place is taken again by the same kind only: some libraries refuse a section that changes from sound to
        // pictures.
        let old = self
            .parts
            .iter()
            .find(|old| old.closed && old.kind == part.kind)
            .map(|old| old.mid.clone());
        self.place(part, old.as_deref());
    }

    /// Ends a section. Answers whether it is closed: the first is only silenced.
    pub fn close(&mut self, mid: &str) -> Result<bool, String> {
        let first = self.first.as_deref() == Some(mid);
        let part = self
            .parts
            .iter_mut()
            .find(|part| part.mid == mid)
            .ok_or_else(|| format!("no section {mid:?}"))?;
        part.direction = Direction::Inactive;
        if first {
            return Ok(false);
        }
        part.closed = true;
        part.codecs.clear();
        part.ssrcs.clear();
        part.group = None;
        part.sizes = None;
        part.mixes_extensions = false;
        Ok(true)
    }

    fn place(&mut self, part: Part, over: Option<&str>) {
        self.first.get_or_insert_with(|| part.mid.clone());
        let known = over.unwrap_or(&part.mid);
        match self.parts.iter_mut().find(|old| old.mid == known) {
            Some(old) => *old = part,
            None => self.parts.push(part),
        }
    }

    /// The description as it is now. Each has a higher number than the one before.
    pub fn write(&mut self) -> String {
        self.version += 1;
        let mut text = String::new();
        self.lines(&mut text).expect("a text takes every line");
        text
    }

    fn lines(&self, to: &mut String) -> std::fmt::Result {
        write!(
            to,
            "v=0\r\no={WRITER} 10000 {} IN IP4 0.0.0.0\r\n",
            self.version
        )?;
        write!(to, "s=-\r\nt=0 0\r\n")?;
        if self.mixes_extensions {
            write!(to, "a=extmap-allow-mixed\r\n")?;
        }
        if self.ice.ice_lite {
            write!(to, "a=ice-lite\r\n")?;
        }
        if let Some(print) = self.dtls.fingerprints.last() {
            write!(to, "a=fingerprint:{} {}\r\n", print.algorithm, print.value)?;
        }
        write!(to, "a=ice-options:ice2\r\na=msid-semantic: WMS *\r\n")?;
        let open: Vec<&str> = self
            .parts
            .iter()
            .filter(|part| !part.closed)
            .map(|part| part.mid.as_str())
            .collect();
        write!(to, "a=group:BUNDLE {}\r\n", open.join(" "))?;
        for part in &self.parts {
            self.part(part, to)?;
        }
        Ok(())
    }

    fn part(&self, part: &Part, to: &mut String) -> std::fmt::Result {
        let port = if part.closed { 0 } else { 7 };
        let kind = part.kind.name();
        write!(
            to,
            "m={kind} {port} {} {}\r\n",
            part.protocol, part.payloads
        )?;
        write!(to, "c=IN IP4 127.0.0.1\r\n")?;
        for codec in &part.codecs {
            let name = codec.mime_type.split_once('/').map_or("", |(_, name)| name);
            write!(
                to,
                "a=rtpmap:{} {name}/{}",
                codec.payload_type, codec.clock_rate
            )?;
            match codec.channels {
                Some(channels) if channels > 1 => write!(to, "/{channels}\r\n")?,
                _ => write!(to, "\r\n")?,
            }
        }
        for codec in &part.codecs {
            let parameters = codec.parameters.to_string();
            if !parameters.is_empty() {
                write!(to, "a=fmtp:{} {parameters}\r\n", codec.payload_type)?;
            }
        }
        for codec in &part.codecs {
            for feedback in &codec.rtcp_feedback {
                let (payload, kind) = (codec.payload_type, &feedback.kind);
                write!(to, "a=rtcp-fb:{payload} {kind} {}\r\n", feedback.parameter)?;
            }
        }
        for (id, uri) in &part.extensions {
            write!(to, "a=extmap:{id} {uri}\r\n")?;
        }
        if part.mixes_extensions {
            write!(to, "a=extmap-allow-mixed\r\n")?;
        }
        if let Some(setup) = part.setup {
            write!(to, "a=setup:{setup}\r\n")?;
        }
        write!(to, "a=mid:{}\r\n", part.mid)?;
        if let Some((stream, track)) = &part.msid {
            write!(to, "a=msid:{stream} {track}\r\n")?;
        }
        write!(to, "a={}\r\n", part.direction.name())?;
        if !part.closed {
            write!(to, "a=ice-ufrag:{}\r\n", self.ice.username_fragment)?;
            write!(to, "a=ice-pwd:{}\r\n", self.ice.password)?;
            for candidate in &self.candidates {
                candidate.write(to)?;
            }
            write!(to, "a=end-of-candidates\r\na=ice-options:renomination\r\n")?;
        }
        for (number, cname) in &part.ssrcs {
            write!(to, "a=ssrc:{number} cname:{cname}\r\n")?;
        }
        if let Some((track, repair)) = part.group {
            write!(to, "a=ssrc-group:FID {track} {repair}\r\n")?;
        }
        write!(to, "a=rtcp-mux\r\na=rtcp-rsize\r\n")?;
        if let Some((rids, list)) = &part.sizes {
            for rid in rids {
                write!(to, "a=rid:{rid} recv\r\n")?;
            }
            write!(to, "a=simulcast:recv {list}\r\n")?;
        }
        Ok(())
    }
}

impl Candidate {
    fn write(&self, to: &mut String) -> std::fmt::Result {
        let address = self.address.as_ref().unwrap_or(&self.ip);
        write!(
            to,
            "a=candidate:{} 1 {} {} {address} {} typ {}",
            self.foundation, self.protocol, self.priority, self.port, self.kind
        )?;
        match &self.tcp_type {
            Some(kind) => write!(to, " tcptype {kind}\r\n"),
            None => write!(to, "\r\n"),
        }
    }
}

fn setup(role: &str) -> Option<&'static str> {
    match role {
        "client" => Some("active"),
        "server" => Some("passive"),
        "auto" => Some("actpass"),
        _ => None,
    }
}

fn payloads(codecs: &[SentCodec]) -> String {
    let numbers = codecs.iter().map(|codec| codec.payload_type.to_string());
    numbers.collect::<Vec<_>>().join(" ")
}

fn known_video(mime_type: &str) -> bool {
    ["vp8", "vp9", "h264", "h265", "av1"].contains(
        &mime_type
            .to_ascii_lowercase()
            .strip_prefix("video/")
            .unwrap_or_default(),
    )
}

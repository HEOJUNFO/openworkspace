//! What this device's own descriptions say. The media library writes them and reads the ones of the other side
//! (`remote`); what the server is told in between is taken from here.

use crate::{
    contract::{Dtls, Fingerprint},
    rtp::{
        self, Capabilities, Codec, Direction, Encoding, Extension, Feedback, Kind, Parameter,
        Parameters, Repair, Sent, SentCodec,
    },
};

/// A description, line by line, in the parts it has: the session's lines and those of each section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Description {
    pub session: Section,
    pub sections: Vec<Section>,
}

/// The lines of the session, or of one section after its first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    /// `audio`, `video` or `application`. Nothing for the session.
    pub kind: String,
    /// A section with port 0 is closed.
    pub port: u16,
    pub protocol: String,
    lines: Vec<String>,
    first: String,
}

impl Description {
    pub fn read(text: &str) -> Self {
        let mut description = Self::default();
        for line in text.lines().filter(|line| !line.is_empty()) {
            if let Some(rest) = line.strip_prefix("m=") {
                let mut words = rest.split(' ');
                let mut word = || words.next().unwrap_or_default();
                description.sections.push(Section {
                    kind: word().to_owned(),
                    port: word().parse().unwrap_or_default(),
                    protocol: word().to_owned(),
                    lines: vec![],
                    first: line.to_owned(),
                });
            } else {
                description
                    .sections
                    .last_mut()
                    .unwrap_or(&mut description.session)
                    .lines
                    .push(line.to_owned());
            }
        }
        description
    }

    pub fn write(&self) -> String {
        let mut text = String::new();
        for section in std::iter::once(&self.session).chain(&self.sections) {
            for line in std::iter::once(&section.first).chain(&section.lines) {
                if !line.is_empty() {
                    text.push_str(line);
                    text.push_str("\r\n");
                }
            }
        }
        text
    }

    pub fn section(&self, mid: &str) -> Option<&Section> {
        self.sections
            .iter()
            .find(|section| section.one("mid") == Some(mid))
    }

    pub(crate) fn section_mut(&mut self, mid: &str) -> Option<&mut Section> {
        self.sections
            .iter_mut()
            .find(|section| section.one("mid") == Some(mid))
    }

    /// Extensions of one and of two bytes may stand beside each other.
    pub fn mixes_extensions(&self) -> bool {
        self.session.has("extmap-allow-mixed")
    }

    /// The formats and extensions of a description, which are the device's where it offered all it has.
    pub fn capabilities(&self) -> Result<Capabilities, String> {
        let mut found = Capabilities::default();
        for section in &self.sections {
            let kind = match section.kind.as_str() {
                "audio" => Kind::Audio,
                "video" => Kind::Video,
                _ => continue,
            };
            section.formats(kind, &mut found.codecs);
            for line in section.all("extmap") {
                let mut words = line.split(' ');
                let id = words
                    .next()
                    .and_then(|id| id.split('/').next()?.parse().ok());
                let (Some(id), Some(uri)) = (id, words.next()) else {
                    continue;
                };
                // Encrypted extensions are none the call's router speaks.
                if uri == "urn:ietf:params:rtp-hdrext:encrypt" && words.next().is_some() {
                    continue;
                }
                let extension = Extension {
                    kind,
                    uri: uri.to_owned(),
                    preferred_id: id,
                    preferred_encrypt: false,
                    direction: Direction::SendRecv,
                };
                // An id is one extension of a kind: the last section that names it says which.
                match found
                    .header_extensions
                    .iter_mut()
                    .find(|known| known.kind == kind && known.preferred_id == id)
                {
                    Some(known) => *known = extension,
                    None => found.header_extensions.push(extension),
                }
            }
        }
        rtp::normalize(&mut found)?;
        rtp::repeat_opus(&mut found);
        Ok(found)
    }

    /// How this device proves who it is when the connection is made, in the role it takes there.
    pub fn dtls(&self, role: &str) -> Result<Dtls, String> {
        let open = self.sections.iter().find(|section| section.port != 0);
        let fact = |name: &str| {
            self.session
                .one(name)
                .or_else(|| open.and_then(|section| section.one(name)))
        };
        fact("setup").ok_or("the description names no role for the connection")?;
        let (algorithm, value) = fact("fingerprint")
            .and_then(|line| line.split_once(' '))
            .ok_or("the description has no fingerprint")?;
        Ok(Dtls {
            role: Some(role.to_owned()),
            fingerprints: vec![Fingerprint {
                algorithm: algorithm.to_owned(),
                value: value.to_owned(),
            }],
        })
    }
}

impl Section {
    fn has(&self, attribute: &str) -> bool {
        self.lines
            .iter()
            .any(|line| line.strip_prefix("a=") == Some(attribute))
    }
    /// The lines `a=<name>:<value>`, by their values.
    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.lines.iter().filter_map(move |line| {
            line.strip_prefix("a=")?
                .strip_prefix(name)?
                .strip_prefix(':')
        })
    }
    pub fn one(&self, name: &str) -> Option<&str> {
        self.lines.iter().find_map(|line| {
            line.strip_prefix("a=")?
                .strip_prefix(name)?
                .strip_prefix(':')
        })
    }
    pub(crate) fn mixes_extensions(&self) -> bool {
        self.has("extmap-allow-mixed")
    }

    fn formats(&self, kind: Kind, codecs: &mut Vec<Codec>) {
        for line in self.all("rtpmap") {
            let Some((payload, format)) = numbered(line) else {
                continue;
            };
            let mut parts = format.split('/');
            let codec = Codec {
                kind,
                mime_type: format!("{}/{}", kind.name(), parts.next().unwrap_or_default()),
                preferred_payload_type: payload,
                clock_rate: parts.next().and_then(|rate| rate.parse().ok()).unwrap_or(0),
                channels: parts.next().and_then(|channels| channels.parse().ok()),
                ..Codec::default()
            };
            match codecs
                .iter_mut()
                .find(|known| known.preferred_payload_type == payload)
            {
                Some(known) => *known = codec,
                None => codecs.push(codec),
            }
        }
        for line in self.all("fmtp") {
            let Some((payload, config)) = numbered(line) else {
                continue;
            };
            let mut parameters = Parameters::read(config);
            // Six digits that happen to be a number are still a name.
            if let Some(profile) = parameters.get("profile-level-id").map(Parameter::to_string) {
                parameters.set("profile-level-id", profile.as_str().into());
            }
            if let Some(codec) = codecs
                .iter_mut()
                .find(|codec| codec.preferred_payload_type == payload)
            {
                codec.parameters = parameters;
            }
        }
        for line in self.all("rtcp-fb") {
            let mut words = line.split(' ');
            let (Some(payload), Some(name)) = (words.next(), words.next()) else {
                continue;
            };
            let feedback = Feedback {
                kind: name.to_owned(),
                parameter: words.next().unwrap_or_default().to_owned(),
            };
            let every = payload == "*";
            let payload = payload.parse().ok();
            for codec in codecs.iter_mut() {
                let meant = if every {
                    codec.kind == kind && !rtp::repairs(&codec.mime_type)
                } else {
                    Some(codec.preferred_payload_type) == payload
                };
                if meant {
                    codec.rtcp_feedback.push(feedback.clone());
                }
            }
        }
    }

    /// The name the sender's tracks go by, so that sound and picture are known to belong together.
    pub fn cname(&self) -> String {
        self.all("ssrc")
            .find_map(|line| line.split_once(' ')?.1.strip_prefix("cname:"))
            .unwrap_or_default()
            .to_owned()
    }

    /// The numbers a section's packets carry, with those of their repair where the format has one.
    pub fn encodings(&self, codecs: &[SentCodec]) -> Result<Vec<Encoding>, String> {
        let mut numbers: Vec<u32> = vec![];
        for line in self.all("ssrc") {
            if let Some((number, _)) = line
                .split_once(' ')
                .and_then(|(number, rest)| Some((number.parse().ok()?, rest)))
                && !numbers.contains(&number)
            {
                numbers.push(number);
            }
        }
        if numbers.is_empty() {
            return Err("the description names no packets of this track".into());
        }
        let mut found: Vec<(u32, Option<u32>)> = vec![];
        for line in self.all("ssrc-group") {
            let mut words = line.split_whitespace();
            if words.next() != Some("FID") {
                continue;
            }
            let mut number = || words.next().and_then(|number| number.parse::<u32>().ok());
            let (Some(first), repair) = (number(), number()) else {
                continue;
            };
            if numbers.contains(&first) {
                numbers.retain(|number| *number != first && Some(*number) != repair);
                found.push((first, repair));
            }
        }
        found.extend(numbers.into_iter().map(|number| (number, None)));
        Ok(found
            .into_iter()
            .map(|(ssrc, repair)| Encoding {
                ssrc: Some(ssrc),
                rtx: repair
                    .filter(|_| codecs.len() > 1)
                    .map(|ssrc| Repair { ssrc }),
                ..Encoding::default()
            })
            .collect())
    }

    /// Sound in stereo is only played in stereo where the answer asks for it.
    pub(crate) fn answer_stereo(&mut self, offered: &Sent) {
        for codec in &offered.codecs {
            let Some(stereo) = codec.parameters.get("sprop-stereo") else {
                continue;
            };
            if !codec.mime_type.eq_ignore_ascii_case("audio/opus") {
                continue;
            }
            let own = |line: &str, name: &str| {
                let rest = line.strip_prefix(name)?;
                let (payload, config) = numbered(rest)?;
                (payload == codec.payload_type).then(|| config.to_owned())
            };
            let Some(at) = self
                .lines
                .iter()
                .rposition(|line| own(line, "a=rtpmap:").is_some())
            else {
                continue;
            };
            let known = self
                .lines
                .iter()
                .enumerate()
                .find_map(|(at, line)| Some((at, own(line, "a=fmtp:")?)));
            let mut parameters =
                Parameters::read(known.as_ref().map_or("", |(_, config)| config.as_str()));
            let two = stereo.number().is_some_and(|number| number != 0);
            parameters.set("stereo", i64::from(two).into());
            let line = format!("a=fmtp:{} {parameters}", codec.payload_type);
            match known {
                Some((at, _)) => self.lines[at] = line,
                None => self.lines.insert(at + 1, line),
            }
        }
    }
}

/// `111 opus/48000/2`: a format's number and what is said of it.
fn numbered(line: &str) -> Option<(u8, &str)> {
    let (number, rest) = line.split_once(' ')?;
    Some((number.parse().ok()?, rest))
}

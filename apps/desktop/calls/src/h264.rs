//! Which H.264 a device and the call have in common: the rules of RFC 6184, section 8.1, as the library
//! `h264-profile-level-id` has them. A profile must be the same on both sides, and the level may differ.

use crate::rtp::{Parameter, Parameters};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    ConstrainedBaseline,
    Baseline,
    Main,
    ConstrainedHigh,
    High,
    PredictiveHigh444,
}

/// Level 1b has a number of its own here: it stands between 1 and 1.1.
const LEVEL_1B: u8 = 0;
const LEVELS: [u8; 16] = [
    10, 11, 12, 13, 20, 21, 22, 30, 31, 32, 40, 41, 42, 50, 51, 52,
];

/// The first byte, the bits of the second that count, what they are, and the profile that makes.
const PATTERNS: [(u8, u8, u8, Profile); 9] = [
    (0x42, 0b0100_1111, 0b0100_0000, Profile::ConstrainedBaseline),
    (0x4d, 0b1000_1111, 0b1000_0000, Profile::ConstrainedBaseline),
    (0x58, 0b1100_1111, 0b1100_0000, Profile::ConstrainedBaseline),
    (0x42, 0b0100_1111, 0b0000_0000, Profile::Baseline),
    (0x58, 0b1100_1111, 0b1000_0000, Profile::Baseline),
    (0x4d, 0b1010_1111, 0b0000_0000, Profile::Main),
    (0x64, 0b1111_1111, 0b0000_0000, Profile::High),
    (0x64, 0b1111_1111, 0b0000_1100, Profile::ConstrainedHigh),
    (0xf4, 0b1111_1111, 0b0000_0000, Profile::PredictiveHigh444),
];

fn parse(text: &str) -> Option<(Profile, u8)> {
    if text.len() != 6 {
        return None;
    }
    let number = u32::from_str_radix(text, 16).ok()?;
    let [_, idc, constraints, level] = number.to_be_bytes();
    let level = match level {
        11 if constraints & 0x10 != 0 => LEVEL_1B,
        level if LEVELS.contains(&level) => level,
        _ => return None,
    };
    PATTERNS
        .iter()
        .find(|(first, mask, value, _)| *first == idc && constraints & mask == *value)
        .map(|(.., profile)| (*profile, level))
}

fn text((profile, level): (Profile, u8)) -> Option<String> {
    let known = match profile {
        Profile::ConstrainedBaseline => ("42e0", Some("42f00b")),
        Profile::Baseline => ("4200", Some("42100b")),
        Profile::Main => ("4d00", Some("4d100b")),
        Profile::ConstrainedHigh => ("640c", None),
        Profile::High => ("6400", None),
        Profile::PredictiveHigh444 => ("f400", None),
    };
    if level == LEVEL_1B {
        return known.1.map(str::to_owned);
    }
    Some(format!("{}{level:02x}", known.0))
}

/// A format that names no profile is in the constrained baseline of level 3.1.
fn of(parameters: &Parameters) -> Option<(Profile, u8)> {
    match parameters.get("profile-level-id") {
        None => Some((Profile::ConstrainedBaseline, 31)),
        Some(named) => parse(&named.to_string()),
    }
}

fn lower(one: u8, other: u8) -> u8 {
    let less = match (one, other) {
        (LEVEL_1B, other) => other != 10 && other != LEVEL_1B,
        (one, LEVEL_1B) => one != 10,
        (one, other) => one < other,
    };
    if less { one } else { other }
}

/// The profile and level both sides use from here on, or nothing where their profiles differ. Inside is nothing
/// where neither names one.
pub(crate) fn agreed(local: &Parameters, remote: &Parameters) -> Option<Option<String>> {
    let (own, theirs) = (of(local)?, of(remote)?);
    if own.0 != theirs.0 {
        return None;
    }
    let named = |parameters: &Parameters| parameters.get("profile-level-id").is_some();
    if !named(local) && !named(remote) {
        return Some(None);
    }
    let differ = |parameters: &Parameters| {
        parameters.get("level-asymmetry-allowed") == Some(&Parameter::from(1))
    };
    let level = if differ(local) && differ(remote) {
        own.1
    } else {
        lower(own.1, theirs.1)
    };
    Some(text((own.0, level)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_are_read_from_their_three_bytes() {
        for (name, profile, level) in [
            ("42e01f", Profile::ConstrainedBaseline, 31),
            ("42001f", Profile::Baseline, 31),
            ("4d001f", Profile::Main, 31),
            ("640c1f", Profile::ConstrainedHigh, 31),
            ("64001f", Profile::High, 31),
            ("f4001f", Profile::PredictiveHigh444, 31),
            ("42f00b", Profile::ConstrainedBaseline, LEVEL_1B),
        ] {
            assert_eq!(parse(name), Some((profile, level)), "{name}");
            assert_eq!(text((profile, level)).as_deref(), Some(name));
        }
        for unknown in ["", "42e0", "42e0ff", "gggggg", "000000", "ff0c1f"] {
            assert_eq!(parse(unknown), None, "{unknown}");
        }
        assert_eq!(lower(LEVEL_1B, 11), LEVEL_1B);
        assert_eq!(lower(10, LEVEL_1B), LEVEL_1B);
        assert_eq!(lower(31, 30), 30);
    }
}

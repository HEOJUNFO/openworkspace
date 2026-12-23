//! Names here and names in Drive. Drive takes any name, twice in one folder too; a computer does not. What a system
//! refuses is written as `%` and two digits, which reads back to the same name, and what cannot be told apart gets a
//! number. The number is not part of the name in Drive: what an entry is called on both sides is kept (`known.rs`).

use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
use sha2::{Digest, Sha256};

/// Whose rules a name on this computer follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Mac,
    Windows,
    Linux,
}

impl System {
    pub const HERE: Self = if cfg!(target_os = "macos") {
        Self::Mac
    } else if cfg!(windows) {
        Self::Windows
    } else {
        Self::Linux
    };

    fn refuses(self, letter: char) -> bool {
        match letter {
            '/' | '\0'..='\x1f' | '\x7f' => true,
            ':' => self != Self::Linux,
            '\\' | '*' | '?' | '"' | '<' | '>' | '|' => self == Self::Windows,
            _ => false,
        }
    }

    /// How long a name is, in what the system counts, and how long it may be: units of UTF-16, or bytes on Linux.
    fn length(self, name: &str) -> usize {
        match self {
            Self::Linux => name.len(),
            _ => name.encode_utf16().count(),
        }
    }
}

const LONGEST: usize = 255;
const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// The names Windows keeps for devices, with any ending.
fn device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    ["COM", "LPT"].iter().any(|port| {
        stem.strip_prefix(port).is_some_and(|number| {
            matches!(number, "\u{b9}" | "\u{b2}" | "\u{b3}")
                || (number.len() == 1 && ("0"..="9").contains(&number))
        })
    })
}

fn code(letter: char, out: &mut String) {
    for byte in letter.encode_utf8(&mut [0; 4]).bytes() {
        out.push('%');
        out.push(HEX[usize::from(byte >> 4)] as char);
        out.push(HEX[usize::from(byte & 15)] as char);
    }
}

/// The byte that `%XX` at the start of `rest` stands for. Only capital digits count: what others write as `%3a` stays.
fn coded(rest: &[char]) -> Option<char> {
    let digit = |at: usize| {
        let letter = *rest.get(at)?;
        (letter.is_ascii_digit() || ('A'..='F').contains(&letter)).then(|| letter.to_digit(16))?
    };
    (*rest.first()? == '%')
        .then(|| char::from_u32(digit(1)? * 16 + digit(2)?))
        .flatten()
}
fn hex_follows(rest: &[char]) -> bool {
    rest.len() >= 2 && rest[..2].iter().all(char::is_ascii_hexdigit)
}

/// What an entry of Drive is called on a computer of this system.
pub fn encode(name: &str, system: System) -> String {
    let encoded = |escape: bool| {
        let letters: Vec<char> = name.chars().collect();
        let dots = letters.iter().all(|letter| *letter == '.');
        let mut out = String::with_capacity(name.len());
        for (at, letter) in letters.iter().enumerate() {
            let last = at + 1 == letters.len();
            let trailing = last && system == System::Windows && matches!(letter, '.' | ' ');
            let percent = escape && *letter == '%' && hex_follows(&letters[at + 1..]);
            if system.refuses(*letter) || trailing || percent || (dots && letters.len() < 3) {
                code(*letter, &mut out);
            } else {
                out.push(*letter);
            }
        }
        if system == System::Windows && device(&out) {
            // The last letter of the device's name, which `CO%4E.txt` then no longer is.
            let stem = out.split('.').next().unwrap_or_default().trim_end().len();
            let (start, letter) = out[..stem].char_indices().next_back().expect("a name");
            let mut other = out[..start].to_owned();
            code(letter, &mut other);
            other.push_str(&out[stem..]);
            out = other;
        }
        out
    };
    // A `%` of the name itself is written differently only where it would be read as one of ours.
    let plain = encoded(false);
    if decode(&plain) == name {
        plain
    } else {
        encoded(true)
    }
}

/// What a name on this computer is in Drive. It reads what `encode` writes on every system, and nothing else: the
/// `%20` of a file from the web stays as it is.
pub fn decode(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len());
    let mut at = 0;
    while at < letters.len() {
        let rest = &letters[at..];
        let Some(meant) = coded(rest) else {
            out.push(letters[at]);
            at += 1;
            continue;
        };
        let last = rest.len() == 3;
        let taken = match meant {
            '%' => hex_follows(&rest[3..]),
            '.' => last || matches!(name, "%2E%2E"),
            ' ' => last,
            meant if System::Windows.refuses(meant) => true,
            meant => {
                let after: String = rest[3..].iter().collect();
                let ends = after.trim_start().is_empty() || after.trim_start().starts_with('.');
                ends && !out.contains('.') && device(&format!("{out}{meant}"))
            }
        };
        if taken {
            out.push(meant);
            at += 3;
        } else {
            out.push('%');
            at += 1;
        }
    }
    out
}

/// Names with the same key are one name to the system. Linux tells capitals apart; an accent written in two ways looks
/// the same to people everywhere.
pub fn key(name: &str, system: System) -> String {
    let composed = ComposingNormalizerBorrowed::new_nfc();
    if system == System::Linux {
        return composed.normalize(name).into_owned();
    }
    let apart = DecomposingNormalizerBorrowed::new_nfd().normalize(name);
    let folded = apart.to_uppercase().to_lowercase();
    composed.normalize(&folded).into_owned()
}

/// The way a name is written in Drive: letters and accents composed, as other systems type them.
pub fn composed(name: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(name)
        .into_owned()
}

/// A name and its ending, the dot with the ending. A folder has none.
fn parts(name: &str, folder: bool) -> (&str, &str) {
    match name.rfind('.') {
        Some(at) if !folder && at > 0 && name.len() - at <= 24 => name.split_at(at),
        _ => (name, ""),
    }
}

/// The same name with `words` before its ending, as short as the system wants it. A name that had to be cut says so
/// with a mark of the whole, so that two long names that begin alike stay two.
pub fn with(name: &str, words: &str, folder: bool, system: System) -> String {
    let (stem, ending) = parts(name, folder);
    let whole = format!("{stem}{words}{ending}");
    if system.length(&whole) <= LONGEST {
        return whole;
    }
    let digest = Sha256::digest(name.as_bytes());
    let mark: String = digest[..4].iter().map(|b| format!("{b:02x}")).collect();
    let tail = format!("~{mark}{words}{ending}");
    let room = LONGEST.saturating_sub(system.length(&tail));
    let mut cut = String::new();
    for letter in stem.chars() {
        cut.push(letter);
        if system.length(&cut) > room {
            cut.pop();
            break;
        }
    }
    format!("{}{tail}", cut.trim_end())
}

/// The first name for an entry that `taken` does not hold, and whether it is another than its own.
pub fn free(
    name: &str,
    folder: bool,
    system: System,
    mut taken: impl FnMut(&str) -> bool,
) -> (String, bool) {
    let encoded = encode(name, system);
    let plain = with(&encoded, "", folder, system);
    if !taken(&plain) {
        let changed = plain != encoded;
        return (plain, changed);
    }
    let numbered = (2..)
        .map(|number| with(&encoded, &format!(" ({number})"), folder, system))
        .find(|name| !taken(name));
    (numbered.expect("numbers do not end"), true)
}

/// Files of the system and of programs that are at work: neither sent nor missed. Nobody means to share them.
pub fn passed_over(name: &str) -> bool {
    const NAMES: [&str; 14] = [
        ".ds_store",
        ".localized",
        ".directory",
        ".apdisk",
        ".fseventsd",
        ".spotlight-v100",
        ".temporaryitems",
        ".trashes",
        "$recycle.bin",
        "desktop.ini",
        "ehthumbs.db",
        "icon\r",
        "system volume information",
        "thumbs.db",
    ];
    const STARTS: [&str; 5] = ["~$", "._", ".~lock.", ".nfs", ".trash-"];
    const ENDS: [&str; 7] = [
        ".tmp",
        ".part",
        ".partial",
        ".crdownload",
        ".swp",
        ".swo",
        ".swx",
    ];
    let small = name.to_lowercase();
    // `report.docx.sb-1a2b3c4d-Xy9zQ1` is how a Mac's own programs write a file before they put it in place.
    let sandboxed = small
        .rsplit_once(".sb-")
        .is_some_and(|(_, mark)| mark.len() == 15 && mark.as_bytes()[8] == b'-' && mark.is_ascii());
    small == HOLD
        || NAMES.contains(&small.as_str())
        || STARTS.iter().any(|start| small.starts_with(start))
        || ENDS.iter().any(|end| small.ends_with(end))
        || sandboxed
}

/// The folder in the synced folder where files arrive before they are put in place. Being on the same disk, a file
/// takes its place in one step.
pub const HOLD: &str = ".open-workspace";

/// The files by which Office and LibreOffice say that they have a document open.
pub fn open_marks(name: &str) -> [String; 3] {
    let letters: Vec<char> = name.chars().collect();
    // Office leaves out the first two letters of a longer name.
    let short: String = letters.iter().skip(2).collect();
    [
        format!("~${short}"),
        format!("~${name}"),
        format!(".~lock.{name}#"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use System::{Linux, Mac, Windows};

    #[test]
    fn a_name_is_what_the_system_takes_and_reads_back() {
        for (name, mac, windows, linux) in [
            ("Plan.docx", "Plan.docx", "Plan.docx", "Plan.docx"),
            (
                "Q3: why?.pdf",
                "Q3%3A why?.pdf",
                "Q3%3A why%3F.pdf",
                "Q3: why?.pdf",
            ),
            ("in/out", "in%2Fout", "in%2Fout", "in%2Fout"),
            ("..", "%2E%2E", "%2E%2E", "%2E%2E"),
            (".", "%2E", "%2E", "%2E"),
            ("ends.", "ends.", "ends%2E", "ends."),
            ("con", "con", "co%6E", "con"),
            ("AUX.tar.gz", "AUX.tar.gz", "AU%58.tar.gz", "AUX.tar.gz"),
            ("console", "console", "console", "console"),
            ("LPT1 .txt", "LPT1 .txt", "LPT%31 .txt", "LPT1 .txt"),
            ("100%", "100%", "100%", "100%"),
            ("My%20File", "My%20File", "My%20File", "My%20File"),
            ("a%3Ab", "a%253Ab", "a%253Ab", "a%253Ab"),
            (
                "line\nbreak",
                "line%0Abreak",
                "line%0Abreak",
                "line%0Abreak",
            ),
            (
                "\u{4f1a}\u{8bae}\u{ff1a}\u{7eaa}\u{8981}.docx",
                "\u{4f1a}\u{8bae}\u{ff1a}\u{7eaa}\u{8981}.docx",
                "\u{4f1a}\u{8bae}\u{ff1a}\u{7eaa}\u{8981}.docx",
                "\u{4f1a}\u{8bae}\u{ff1a}\u{7eaa}\u{8981}.docx",
            ),
        ] {
            for (system, expected) in [(Mac, mac), (Windows, windows), (Linux, linux)] {
                assert_eq!(encode(name, system), expected, "{name:?} on {system:?}");
                assert_eq!(decode(expected), name, "{expected:?} from {system:?}");
            }
        }
    }

    #[test]
    fn every_name_reads_back_and_stays_in_its_folder() {
        let mut random = fastrand::Rng::with_seed(7);
        let letters: Vec<char> = "%%%%25201AEFacdnoupxCONUX.. /\\:*?\"<>|\u{e9}\u{4e2d}\n\u{b9}"
            .chars()
            .collect();
        for _ in 0..200_000 {
            let name: String = (0..random.usize(1..9))
                .map(|_| *random.choice(&letters).unwrap())
                .collect();
            for system in [Mac, Windows, Linux] {
                let here = encode(&name, system);
                assert_eq!(decode(&here), name, "{name:?} on {system:?} is {here:?}");
                assert!(!here.contains('/') && here != "." && here != "..");
                if system == Windows {
                    assert!(!here.contains(['\\', ':', '*', '?', '"', '<', '>', '|']));
                    assert!(!here.ends_with(['.', ' ']) && !device(&here), "{here:?}");
                }
            }
        }
    }

    #[test]
    fn names_the_system_cannot_tell_apart_get_a_number() {
        let taken = [key("Report.pdf", Mac), key("r\u{e9}sum\u{e9}.txt", Mac)];
        let on = |name: &str, system: System| {
            free(name, false, system, |name| {
                taken.contains(&key(name, system))
            })
        };
        assert_eq!(on("REPORT.pdf", Mac), ("REPORT (2).pdf".into(), true));
        assert_eq!(on("REPORT.pdf", Linux), ("REPORT.pdf".into(), false));
        let decomposed = "re\u{301}sume\u{301}.txt";
        assert_eq!(on(decomposed, Mac).0, "re\u{301}sume\u{301} (2).txt");
        assert_eq!(on(decomposed, Linux).0, "re\u{301}sume\u{301} (2).txt");
        assert_eq!(on("new.txt", Mac), ("new.txt".into(), false));
        assert_eq!(with("v1.2 plan", " (2)", true, Mac), "v1.2 plan (2)");
    }

    #[test]
    fn a_long_name_is_cut_and_keeps_its_ending() {
        let long = format!("{}.docx", "\u{4e2d}".repeat(300));
        for system in [Mac, Windows, Linux] {
            let (here, changed) = free(&long, false, system, |_| false);
            assert!(changed && here.ends_with(".docx") && system.length(&here) <= LONGEST);
            let other = format!("{}x.docx", "\u{4e2d}".repeat(299));
            assert_ne!(free(&other, false, system, |_| false).0, here);
        }
    }

    #[test]
    fn what_programs_leave_is_passed_over() {
        for name in [
            ".DS_Store",
            "~$report.docx",
            "download.crdownload",
            "Letter.pages.sb-1a2b3c4d-Xy9zQ1",
            "Thumbs.db",
            ".open-workspace",
        ] {
            assert!(passed_over(name), "{name}");
        }
        for name in [".gitignore", "tmp", "Report.docx", "a.sb-notes", "~draft"] {
            assert!(!passed_over(name), "{name}");
        }
    }
}

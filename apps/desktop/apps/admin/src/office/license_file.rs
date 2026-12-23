//! Reads the pair a license of the editors is made of, from the file its maker gives: a JSON file with both, or a ZIP
//! archive with one text file for each. Nothing of it is ever written anywhere, not even when it cannot be read.

use flate2::read::DeflateDecoder;
use std::io::Read;

pub struct Pair {
    pub license: String,
    pub key: String,
}

/// What the maker's files are far below, so that a wrong choice cannot fill the memory.
const LARGEST: usize = 256 * 1024;
const LARGEST_ENTRY: u64 = 64 * 1024;
const END: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const ENTRY: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const LOCAL: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];

pub fn read(file: &[u8]) -> Option<Pair> {
    if file.len() > LARGEST {
        return None;
    }
    if file.starts_with(b"PK") {
        return read_archive(file);
    }
    let file: serde_json::Value = serde_json::from_slice(file).ok()?;
    let text = |name: &str| {
        let text = file.get(name)?.as_str()?.trim();
        (!text.is_empty()).then(|| text.to_owned())
    };
    Some(Pair {
        license: text("license")?,
        key: text("licenseKey")?,
    })
}

fn short(file: &[u8], at: usize) -> Option<usize> {
    let bytes = file.get(at..at + 2)?.try_into().ok()?;
    Some(u16::from_le_bytes(bytes) as usize)
}
fn long(file: &[u8], at: usize) -> Option<usize> {
    let bytes = file.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes) as usize)
}
/// An archive ends with where its list of files begins. Each entry of the list names a file and says where it is.
fn read_archive(file: &[u8]) -> Option<Pair> {
    let end = file.windows(4).rposition(|bytes| bytes == END)?;
    let (count, mut at) = (short(file, end + 10)?, long(file, end + 16)?);
    let (mut license, mut key) = (None, None);
    for _ in 0..count {
        if file.get(at..at + 4)? != ENTRY {
            return None;
        }
        let method = short(file, at + 10)?;
        let (packed, whole) = (long(file, at + 20)?, long(file, at + 24)?);
        let length = short(file, at + 28)?;
        let rest = short(file, at + 30)? + short(file, at + 32)?;
        let place = long(file, at + 42)?;
        let name = std::str::from_utf8(file.get(at + 46..at + 46 + length)?).ok()?;
        at += 46 + length + rest;
        // What a Mac adds to an archive stands beside the real files under the same names.
        if name.starts_with("__MACOSX") {
            continue;
        }
        let name = name.rsplit('/').next()?.to_lowercase();
        let kept = match name.as_str() {
            "license.txt" => &mut license,
            "licensekey.txt" => &mut key,
            _ => continue,
        };
        *kept = Some(read_entry(file, place, method, packed, whole)?);
    }
    Some(Pair {
        license: license?,
        key: key?,
    })
}
fn read_entry(
    file: &[u8],
    place: usize,
    method: usize,
    packed: usize,
    whole: usize,
) -> Option<String> {
    if file.get(place..place + 4)? != LOCAL || whole as u64 > LARGEST_ENTRY {
        return None;
    }
    let start = place + 30 + short(file, place + 26)? + short(file, place + 28)?;
    let content = file.get(start..start + packed)?;
    let mut text = String::new();
    match method {
        0 => text.push_str(std::str::from_utf8(content).ok()?),
        8 => {
            let mut content = DeflateDecoder::new(content).take(LARGEST_ENTRY + 1);
            content.read_to_string(&mut text).ok()?;
        }
        _ => return None,
    }
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::DeflateEncoder};
    use std::io::Write;

    fn archive(files: &[(&str, &str, bool)]) -> Vec<u8> {
        let (mut body, mut list) = (vec![], vec![]);
        for (name, text, packs) in files {
            let content = if *packs {
                let mut packed = DeflateEncoder::new(vec![], Compression::default());
                packed.write_all(text.as_bytes()).unwrap();
                packed.finish().unwrap()
            } else {
                text.as_bytes().to_vec()
            };
            let method = if *packs { 8u16 } else { 0 };
            let place = body.len() as u32;
            let sizes = [content.len() as u32, text.len() as u32];
            let sizes: Vec<u8> = sizes.iter().flat_map(|size| size.to_le_bytes()).collect();
            let length = (name.len() as u16).to_le_bytes();
            body.extend(LOCAL);
            body.extend([20, 0, 0, 0]);
            body.extend(method.to_le_bytes());
            body.extend([0; 8]);
            body.extend(&sizes);
            body.extend(length);
            body.extend([0, 0]);
            body.extend(name.as_bytes());
            body.extend(content);
            list.extend(ENTRY);
            list.extend([20, 0, 20, 0, 0, 0]);
            list.extend(method.to_le_bytes());
            list.extend([0; 8]);
            list.extend(&sizes);
            list.extend(length);
            list.extend([0; 12]);
            list.extend(place.to_le_bytes());
            list.extend(name.as_bytes());
        }
        let count = (files.len() as u16).to_le_bytes();
        let (size, start) = (list.len() as u32, body.len() as u32);
        body.extend(list);
        body.extend(END);
        body.extend([0; 4]);
        body.extend(count);
        body.extend(count);
        body.extend(size.to_le_bytes());
        body.extend(start.to_le_bytes());
        body.extend([0, 0]);
        body
    }

    #[test]
    fn a_pair_is_read_from_both_kinds_of_files() {
        let file = br#"{"license": " one ", "licenseKey": "two"}"#;
        let pair = read(file).unwrap();
        assert_eq!((pair.license.as_str(), pair.key.as_str()), ("one", "two"));

        let long = "a".repeat(5000);
        let file = archive(&[
            ("__MACOSX/license.txt", "no", false),
            ("univer/license.txt", &long, true),
            ("univer/licenseKey.txt", "two\n", false),
        ]);
        let pair = read(&file).unwrap();
        assert_eq!((pair.license.len(), pair.key.as_str()), (5000, "two"));
    }
    #[test]
    fn what_is_no_license_is_refused() {
        assert!(read(b"").is_none());
        assert!(read(br#"{"license": "one"}"#).is_none());
        assert!(read(&archive(&[("license.txt", "one", false)])).is_none());
        let mut broken = archive(&[
            ("license.txt", "one", true),
            ("licenseKey.txt", "two", true),
        ]);
        broken.truncate(60);
        assert!(read(&broken).is_none());
    }
}

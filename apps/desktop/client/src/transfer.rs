//! Files on their way: up in parts that go on after a break, down through a partial file that becomes the file only
//! when it is whole.

use crate::{
    Api,
    api::{Answer, CallError, header},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    thread,
    time::Duration,
};
use ureq::SendBody;

/// What one part carries, in the server's part sizes.
const PART: u64 = 8 * 1024 * 1024;
const TRIES: u32 = 6;

/// Where a file goes: a new one in a folder, or new bytes of one that is there.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Destination {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The kind of document an Office file becomes, and the name it had. The bytes alone stay an uploaded file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub import_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Upload {
    url: String,
    size: u64,
    offset: u64,
    part_size: u64,
    finished: bool,
    file_id: String,
}

pub fn sha256(path: &Path) -> io::Result<(u64, String)> {
    let (mut file, mut hash, mut part) = (File::open(path)?, Sha256::new(), vec![0u8; 1024 * 1024]);
    let mut size = 0;
    loop {
        let read = file.read(&mut part)?;
        if read == 0 {
            let digest = hash.finalize();
            return Ok((
                size,
                digest.iter().map(|byte| format!("{byte:02x}")).collect(),
            ));
        }
        size += read as u64;
        hash.update(&part[..read]);
    }
}

/// Sends a file and answers its id in Drive. `progress` hears how many bytes the server has and says whether to go on.
pub fn upload(
    api: &Api,
    path: &Path,
    to: &Destination,
    mut progress: impl FnMut(u64, u64) -> bool,
) -> Answer<Option<String>> {
    let unreadable =
        |error: io::Error| CallError::Unreadable(format!("{}: {error}", path.display()));
    let (size, sha256) = sha256(path).map_err(unreadable)?;
    let mut input = serde_json::to_value(to).expect("a destination is plain data");
    input["size"] = size.into();
    input["sha256"] = sha256.into();
    let begun: Upload = serde_json::from_value(api.call_value("drive.upload.start", &input)?)
        .map_err(|error| CallError::Unreadable(error.to_string()))?;
    if begun.finished {
        return Ok(Some(begun.file_id));
    }
    // The address is a path of this workspace, whatever origin it was written with.
    let route = url::Url::parse(&begun.url).map_or(begun.url.clone(), |url| url.path().to_owned());
    let mut file = File::open(path).map_err(unreadable)?;
    let part = PART.next_multiple_of(begun.part_size.max(1));
    let (mut offset, mut failures) = (begun.offset, 0);
    loop {
        if !progress(offset, begun.size) {
            let _ = api.send(api.request("DELETE", &route), SendBody::none());
            return Ok(None);
        }
        let length = part.min(begun.size - offset);
        file.seek(SeekFrom::Start(offset)).map_err(unreadable)?;
        let mut bytes = vec![0; length as usize];
        file.read_exact(&mut bytes).map_err(unreadable)?;
        let request = api
            .request("PATCH", &route)
            .header("Upload-Offset", offset)
            .header("Content-Type", "application/offset+octet-stream")
            .header("Content-Length", length);
        let sent = api.send(request, SendBody::from_owned_reader(io::Cursor::new(bytes)));
        match sent {
            Ok(_) if offset + length >= begun.size => {
                progress(begun.size, begun.size);
                return Ok(Some(begun.file_id));
            }
            Ok(response) => {
                offset = header(&response, "upload-offset")
                    .and_then(|offset| offset.parse().ok())
                    .unwrap_or(offset + length);
                failures = 0;
            }
            Err(error) => {
                failures += 1;
                let moved = matches!(&error, CallError::Refused(refused) if refused.status == 409);
                if failures > TRIES || !(error.passes() || moved) {
                    return Err(error);
                }
                if !moved {
                    thread::sleep(Duration::from_millis(500) * 2u32.pow(failures));
                }
                // How far it came is the server's to say.
                if let Ok(kept) = api.send(api.request("HEAD", &route), SendBody::none())
                    && let Some(at) = header(&kept, "upload-offset").and_then(|at| at.parse().ok())
                {
                    offset = at;
                }
            }
        }
    }
}

/// The media type of a file by its name, for those the workspace and its previews tell apart.
pub fn media_type(name: &str) -> Option<&'static str> {
    let (_, extension) = name.rsplit_once('.')?;
    let extension = extension.to_ascii_lowercase();
    Some(match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "heic" => "image/heic",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "m4a" => "audio/mp4",
        "flac" => "audio/flac",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "json" => "application/json",
        "csv" => "text/csv",
        "tsv" => "text/tab-separated-values",
        "md" => "text/markdown",
        "html" | "htm" => "text/html",
        "txt" | "log" => "text/plain",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "doc" => "application/msword",
        "xls" => "application/vnd.ms-excel",
        "ppt" => "application/vnd.ms-powerpoint",
        _ => return None,
    })
}

/// Fetches a path of the workspace into a file. A file that is there is replaced only by a whole one.
pub fn download(
    api: &Api,
    route: &str,
    to: &Path,
    progress: impl FnMut(u64, Option<u64>) -> bool,
) -> Answer<bool> {
    let (length, from) = api.open(route)?;
    save(from, length, to, progress)
}

/// Writes what arrives into a file. False where `progress` wanted no more of it: nothing is then left.
pub(crate) fn save(
    mut from: impl Read,
    length: Option<u64>,
    to: &Path,
    mut progress: impl FnMut(u64, Option<u64>) -> bool,
) -> Answer<bool> {
    let failed = |error: io::Error| CallError::Unreadable(format!("{}: {error}", to.display()));
    let folder = to.parent().unwrap_or(Path::new("."));
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    let partial = folder.join(format!(".{name}.{}.part", crate::random::<6>()));
    let copied = (|| {
        let mut out = File::create_new(&partial).map_err(failed)?;
        let (mut part, mut had) = (vec![0u8; 256 * 1024], 0u64);
        loop {
            let read = from.read(&mut part).map_err(|_| CallError::Offline)?;
            if read == 0 {
                break;
            }
            out.write_all(&part[..read]).map_err(failed)?;
            had += read as u64;
            if !progress(had, length) {
                return Ok(false);
            }
        }
        if length.is_some_and(|length| length != had) {
            return Err(CallError::Offline);
        }
        out.sync_all().map_err(failed)?;
        Ok(true)
    })();
    if matches!(copied, Ok(true)) {
        std::fs::rename(&partial, to).map_err(failed)?;
    } else {
        let _ = std::fs::remove_file(&partial);
    }
    copied
}

/// The path of a file's bytes, for its owner to save or a viewer to show.
pub fn content_of(file: &str) -> String {
    let file: String = file
        .chars()
        .filter(|letter| letter.is_ascii_alphanumeric() || "-_".contains(*letter))
        .collect();
    format!("/workspace-api/files/{file}/content")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Client,
        testing::{answer, workspace},
    };

    fn folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("ows-{name}-{}", crate::random::<6>()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn an_upload_goes_on_where_it_stopped() {
        let folder = folder("upload");
        let path = folder.join("note.txt");
        std::fs::write(&path, "0123456789").unwrap();
        let begun = r#"{"id":"u","url":"/workspace-api/uploads/u","size":10,"offset":0,"partSize":1,"expiresAt":1,"finished":false,"fileId":"f"}"#;
        let (address, asked) = workspace(vec![
            answer("200 OK", "", begun),
            answer(
                "409 Conflict",
                "Upload-Offset: 4\r\n",
                r#"{"code":"conflict"}"#,
            ),
            answer("200 OK", "Upload-Offset: 4\r\n", ""),
            answer("200 OK", "", "{}"),
        ]);
        let api = Api::new(&Client::default(), address, None, "en-US");
        let to = Destination {
            name: Some("note.txt".into()),
            ..Default::default()
        };
        assert_eq!(
            upload(&api, &path, &to, |_, _| true),
            Ok(Some("f".to_owned()))
        );
        let asked: Vec<_> = asked.try_iter().collect();
        assert!(
            asked[0].contains("84d89877f0d4041efb6bf91a16f0248f2fd573e6af05c19f96bedb9f882f7882")
        );
        assert!(asked[3].contains("upload-offset: 4") && asked[3].ends_with("456789"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_broken_download_leaves_the_file_that_was_there() {
        let folder = folder("download");
        let path = folder.join("report.txt");
        std::fs::write(&path, "before").unwrap();
        let (address, _asked) = workspace(vec![
            "HTTP/1.1 200 OK\r\nContent-Length: 20\r\nConnection: close\r\n\r\nhalf".into(),
            answer("200 OK", "", "after"),
        ]);
        let api = Api::new(&Client::default(), address, None, "en-US");
        let fetch = || download(&api, &content_of("f"), &path, |_, _| true);
        assert_eq!(fetch(), Err(CallError::Offline));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "before");
        assert_eq!(fetch(), Ok(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "after");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }
}

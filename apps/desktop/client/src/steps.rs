//! Files on their way in steps that the caller holds, for one who has to look before the last of them: an upload that
//! outlives the program and changes nothing in Drive until its last part, and a download that begins anywhere.
//! `transfer.rs` does both in one go.

use crate::{
    Api,
    api::{Answer, CallError, header},
    transfer::Destination,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{Cursor, Read, Seek, SeekFrom},
    thread,
    time::Duration,
};
use ureq::SendBody;

/// What one part carries at most, in the server's part sizes.
const PART: u64 = 8 * 1024 * 1024;
const TRIES: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Upload {
    pub id: String,
    pub size: u64,
    pub offset: u64,
    pub part_size: u64,
    pub finished: bool,
    pub file_id: String,
}

impl Upload {
    pub fn begin(api: &Api, to: &Destination, size: u64, sha256: &str) -> Answer<Self> {
        let mut input = serde_json::to_value(to).expect("a destination is plain data");
        input["size"] = size.into();
        input["sha256"] = sha256.into();
        Self::read(api.call_value("drive.upload.start", &input)?)
    }

    /// One that was begun before, as far as the server has it.
    pub fn again(api: &Api, id: &str) -> Answer<Self> {
        Self::read(api.call_value("drive.upload.get", &json!({ "upload": id }))?)
    }

    pub fn give_up(api: &Api, id: &str) -> Answer<Value> {
        api.call_value("drive.upload.cancel", &json!({ "upload": id }))
    }

    fn read(answer: Value) -> Answer<Self> {
        serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))
    }

    /// Where the last part can begin at the latest. Before it is sent, the file in Drive is as it was. Its size is
    /// what the server takes as the smallest: a byte, or a part of its store.
    pub fn last(&self) -> u64 {
        match self.size {
            0 => 0,
            size => (size - 1) / self.part_size.max(1) * self.part_size.max(1),
        }
    }

    /// Sends what is missing up to `until`, which is `last()` or the whole size. `go_on` hears how much the server
    /// has; the answer is false where it said no. A part that did not arrive is sent again from where the server is.
    pub fn send(
        &mut self,
        api: &Api,
        file: &mut (impl Read + Seek + ?Sized),
        until: u64,
        go_on: &mut dyn FnMut(u64) -> bool,
    ) -> Answer<bool> {
        let unreadable = |error: std::io::Error| CallError::Unreadable(error.to_string());
        let route = format!("/workspace-api/uploads/{}", self.id);
        let part = PART.next_multiple_of(self.part_size.max(1));
        let mut failures = 0;
        while !self.finished && (self.offset < until || self.size == 0) {
            if !go_on(self.offset) {
                return Ok(false);
            }
            let length = part.min(until - self.offset);
            file.seek(SeekFrom::Start(self.offset))
                .map_err(unreadable)?;
            let mut bytes = vec![0; length as usize];
            file.read_exact(&mut bytes).map_err(unreadable)?;
            let request = api
                .request("PATCH", &route)
                .header("Upload-Offset", self.offset)
                .header("Content-Type", "application/offset+octet-stream")
                .header("Content-Length", length);
            match api.send(request, SendBody::from_owned_reader(Cursor::new(bytes))) {
                Ok(response) => {
                    self.offset = header(&response, "upload-offset")
                        .and_then(|offset| offset.parse().ok())
                        .unwrap_or(self.offset + length);
                    self.finished = self.offset >= self.size;
                    failures = 0;
                }
                Err(error) => {
                    failures += 1;
                    let moved =
                        matches!(&error, CallError::Refused(refused) if refused.status == 409);
                    if failures > TRIES || !(error.passes() || moved) {
                        return Err(error);
                    }
                    if !moved {
                        thread::sleep(Duration::from_millis(250) * 2u32.pow(failures));
                    }
                    // How far it came, and whether it is done, is the server's to say.
                    if let Ok(kept) = Self::again(api, &self.id) {
                        *self = kept;
                    }
                }
            }
        }
        Ok(true)
    }
}

/// A file's content as it arrives.
pub struct Content {
    /// The version of the content, as the server counts it. The bytes are of this one or, where it was replaced at
    /// that moment, of a later one.
    pub revision: Option<i64>,
    /// The length of the whole.
    pub length: Option<u64>,
    /// Where the bytes begin: at zero where the server does not give a part.
    pub from: u64,
    pub bytes: Box<dyn Read + Send>,
}

/// Opens a file's bytes from `from` on. None where nothing was saved in it yet, or where it is no longer than `from`.
pub fn content(api: &Api, file: &str, from: u64) -> Answer<Option<Content>> {
    let mut request = api
        .request("GET", &crate::transfer::content_of(file))
        .header("Accept-Encoding", "identity");
    if from > 0 {
        request = request.header("Range", format!("bytes={from}-"));
    }
    let response = match api.send(request, SendBody::none()) {
        Err(CallError::Refused(refused)) if refused.status == 416 => return Ok(None),
        response => response?,
    };
    let status = response.status().as_u16();
    if status == 204 {
        return Ok(None);
    }
    let number = |name: &str| header(&response, name).and_then(|value| value.parse().ok());
    let from = if status == 206 { from } else { 0 };
    let left: Option<u64> = number("content-length");
    Ok(Some(Content {
        revision: number("x-content-revision").map(|revision: u64| revision as i64),
        length: left.map(|left| left + from),
        from,
        bytes: Box::new(response.into_body().into_reader()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Client,
        testing::{answer, workspace},
    };

    #[test]
    fn the_last_part_waits_for_the_caller() {
        let begun = r#"{"id":"u","url":"/workspace-api/uploads/u","size":10,"offset":0,"partSize":4,"expiresAt":1,"finished":false,"fileId":"f"}"#;
        let kept = begun.replace("\"offset\":0", "\"offset\":4");
        let (address, asked) = workspace(vec![
            answer("200 OK", "", begun),
            answer("204 No Content", "Upload-Offset: 4\r\n", ""),
            answer("409 Conflict", "", r#"{"code":"conflict"}"#),
            answer("200 OK", "", &kept),
            answer("204 No Content", "Upload-Offset: 8\r\n", ""),
            answer("200 OK", "Upload-Offset: 10\r\n", "{}"),
        ]);
        let api = Api::new(&Client::default(), address, None, "en-US");
        let to = Destination {
            file: Some("f".into()),
            ..Default::default()
        };
        let mut upload = Upload::begin(&api, &to, 10, "00").unwrap();
        assert_eq!(upload.last(), 8);
        let mut file = Cursor::new(b"0123456789".to_vec());
        // The server keeps less than was sent, is asked where it stands, and gets the rest.
        assert_eq!(upload.send(&api, &mut file, 8, &mut |_| true), Ok(true));
        assert!(upload.offset == 8 && !upload.finished);
        assert_eq!(upload.send(&api, &mut file, 10, &mut |_| true), Ok(true));
        assert!(upload.finished);
        let asked: Vec<_> = asked.try_iter().collect();
        assert!(asked[1].ends_with("\r\n\r\n01234567"), "{}", asked[1]);
        assert!(asked[4].ends_with("\r\n\r\n4567"), "{}", asked[4]);
        assert!(asked[5].ends_with("\r\n\r\n89"), "{}", asked[5]);
        let whole = |size| Upload {
            size,
            ..upload.clone()
        };
        assert_eq!([0, 1, 4, 5].map(|size| whole(size).last()), [0, 0, 0, 4]);
    }

    #[test]
    fn a_download_begins_where_it_is_told_and_says_its_version() {
        let (address, asked) = workspace(vec![
            answer(
                "206 Partial Content",
                "X-Content-Revision: 7\r\nContent-Range: bytes 4-9/10\r\n",
                "456789",
            ),
            answer("200 OK", "X-Content-Revision: 8\r\n", "whole"),
            answer("204 No Content", "", ""),
        ]);
        let api = Api::new(&Client::default(), address, None, "en-US");
        let mut rest = content(&api, "f", 4).unwrap().unwrap();
        let mut text = String::new();
        rest.bytes.read_to_string(&mut text).unwrap();
        assert_eq!(
            (rest.revision, rest.length, rest.from),
            (Some(7), Some(10), 4)
        );
        assert_eq!(text, "456789");
        assert!(asked.recv().unwrap().contains("range: bytes=4-\r\n"));
        let whole = content(&api, "f", 4).unwrap().unwrap();
        assert_eq!(
            (whole.revision, whole.length, whole.from),
            (Some(8), Some(5), 0)
        );
        assert!(content(&api, "f", 0).unwrap().is_none());
    }
}

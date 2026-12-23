//! What the workspace tells while it happens: a plain route that answers with server-sent events, such as an
//! assistant's answer as it is written. The live channel says that something changed; this carries the thing itself.

use crate::{
    Api,
    api::{Answer, CallError},
};
use std::{
    io::{BufRead, BufReader},
    time::Duration,
};
use ureq::SendBody;

/// How long one connection is used. One that died without a word is given up after this, and whoever follows does so
/// again from the last message.
const LONGEST: Duration = Duration::from_secs(120);

impl Api {
    /// Hands each message of `path` to `take` as it arrives, until the workspace ends them or `take` answers false. An
    /// empty message is the workspace saying that it is still there. A connection that breaks is `Offline`.
    pub fn follow(&self, path: &str, mut take: impl FnMut(&str) -> bool) -> Answer<()> {
        let request = self
            .request("GET", path)
            .header("Accept", "text/event-stream")
            .header("Accept-Encoding", "identity");
        let response = self.send_for(request, SendBody::none(), Some(LONGEST))?;
        let mut lines = BufReader::new(response.into_body().into_reader());
        let (mut line, mut message) = (String::new(), String::new());
        loop {
            line.clear();
            if lines.read_line(&mut line).map_err(|_| CallError::Offline)? == 0 {
                return Ok(());
            }
            let text = line.trim_end_matches(['\n', '\r']);
            let goes_on = if text.is_empty() {
                let whole = std::mem::take(&mut message);
                whole.is_empty() || take(&whole)
            } else if text.starts_with(':') {
                take("")
            } else {
                if let Some(data) = text.strip_prefix("data:") {
                    if !message.is_empty() {
                        message.push('\n');
                    }
                    message.push_str(data.strip_prefix(' ').unwrap_or(data));
                }
                true
            };
            if !goes_on {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Address, Client,
        testing::{answer, session, workspace},
    };
    use std::{
        io::{Read, Write},
        net::TcpListener,
        sync::mpsc::channel,
        thread,
    };

    fn api(address: Address) -> Api {
        let session = session(address.clone(), "ow_session=token");
        Api::new(&Client::default(), address, Some(&session), "en-US")
    }

    #[test]
    fn messages_are_read_as_they_are_written() {
        let told = ": following\n\nid: 1\ndata: {\"seq\":1}\n\nevent: later\ndata: two\r\ndata: lines\r\n\r\n";
        let (address, asked) = workspace(vec![answer("200 OK", "", told)]);
        let mut taken = vec![];
        api(address)
            .follow("/workspace-api/run?after=3", |message| {
                taken.push(message.to_owned());
                true
            })
            .unwrap();
        assert_eq!(taken, ["", "{\"seq\":1}", "two\nlines"]);
        let asked = asked.recv().unwrap();
        assert!(
            asked.starts_with("GET /workspace-api/run?after=3 ")
                && asked.contains("cookie: ow_session=token\r\n"),
            "{asked}"
        );
    }

    #[test]
    fn a_message_is_handed_on_before_the_next_one_is_there_and_a_break_is_told() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address::parse(&listener.local_addr().unwrap().to_string()).unwrap();
        let (seen, waits) = channel();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]).unwrap();
            let chunk = |text: &str| format!("{:x}\r\n{text}\r\n", text.len());
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n")
                .unwrap();
            stream
                .write_all(chunk("data: first\n\n").as_bytes())
                .unwrap();
            waits.recv().unwrap();
            stream
                .write_all(chunk("data: second\n\n").as_bytes())
                .unwrap();
        });
        let mut taken = vec![];
        let ended = api(address).follow("/workspace-api/run", |message| {
            taken.push(message.to_owned());
            let _ = seen.send(());
            true
        });
        assert_eq!(taken, ["first", "second"]);
        assert_eq!(ended, Err(CallError::Offline));
    }

    #[test]
    fn who_has_heard_enough_stops() {
        let told = "data: 1\n\ndata: 2\n\ndata: 3\n\n";
        let (address, _asked) = workspace(vec![
            answer("200 OK", "", told),
            answer("404 Not Found", "", r#"{"code":"not_found"}"#),
        ]);
        let (api, mut taken) = (api(address), 0);
        api.follow("/workspace-api/run", |_| {
            taken += 1;
            taken < 2
        })
        .unwrap();
        assert_eq!(taken, 2);
        let refused = api.follow("/workspace-api/run", |_| true).unwrap_err();
        assert_eq!(refused.code(), "not_found");
    }
}

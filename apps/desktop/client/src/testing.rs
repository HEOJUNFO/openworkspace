//! A stand-in for a workspace, for the tests of this crate and of the application.

use crate::{Address, Session};
use std::{
    io::{Read, Write, copy},
    net::{Shutdown, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, channel},
    },
    thread,
};

pub const CODE: &str = "0123456789012345678901234567890123456789abc";
pub const INFO: &str = r#"{"product":"open-workspace","version":"0.9.0","desktop":1,"signIn":true,"protocols":["open-workspace.live.v1"],"later":true}"#;
pub const PERSON: &str = r#"{"user":{"id":"grace","name":"Grace Hopper","email":"grace@example.com"},"workspace":{"id":"default","name":"Example","role":"member"},"endsAt":1790000000000}"#;

/// A stand-in for a workspace that gives these answers in turn, and hands on what it was asked.
pub fn workspace(answers: Vec<String>) -> (Address, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = Address::parse(&listener.local_addr().unwrap().to_string()).unwrap();
    let (asked, requests) = channel();
    thread::spawn(move || {
        for answer in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let (mut request, mut part) = (String::new(), [0u8; 4096]);
            loop {
                let read = stream.read(&mut part).unwrap();
                request.push_str(&String::from_utf8_lossy(&part[..read]));
                let Some((head, body)) = request.split_once("\r\n\r\n") else {
                    // No HTTP: a client that begins TLS. It gets the same answer.
                    if read == 0 || !request.starts_with(['G', 'P']) {
                        break;
                    } else {
                        continue;
                    }
                };
                let length = head.lines().find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|length| length.trim().parse::<usize>().unwrap())
                });
                // A body whose length is not told beforehand comes in chunks and ends with an empty one.
                let whole = match length {
                    Some(length) => body.len() >= length,
                    None if head
                        .to_ascii_lowercase()
                        .contains("transfer-encoding: chunked") =>
                    {
                        body.ends_with("0\r\n\r\n")
                    }
                    None => true,
                };
                if read == 0 || whole {
                    break;
                }
            }
            stream.write_all(answer.as_bytes()).unwrap();
            asked.send(request).unwrap();
        }
    });
    (address, requests)
}

pub fn answer(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// The session of whoever the cookie signs in, without connecting.
pub fn session(address: Address, cookie: &str) -> Session {
    let person = serde_json::from_str(PERSON).unwrap();
    Session::new(address, cookie.to_owned(), person)
}

/// A way to a workspace that runs, which can be cut and mended: what a computer without a network sees.
pub struct Relay {
    pub address: Address,
    /// The connections that are open, and nothing while the way is cut.
    open: Arc<Mutex<Option<Vec<TcpStream>>>>,
}

impl Relay {
    /// `to` is the host and port of the workspace.
    pub fn to(to: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address::parse(&listener.local_addr().unwrap().to_string()).unwrap();
        let open = Arc::new(Mutex::new(Some(vec![])));
        let (to, streams) = (to.to_owned(), open.clone());
        thread::spawn(move || {
            for near in listener.incoming().flatten() {
                let mut streams = streams.lock().unwrap();
                let Some(streams) = streams.as_mut() else {
                    continue;
                };
                let far = TcpStream::connect(&to).unwrap();
                streams.push(near.try_clone().unwrap());
                streams.push(far.try_clone().unwrap());
                let back = (far.try_clone().unwrap(), near.try_clone().unwrap());
                for (mut from, mut to) in [(near, far), back] {
                    thread::spawn(move || {
                        let _ = copy(&mut from, &mut to);
                        let _ = to.shutdown(Shutdown::Write);
                    });
                }
            }
        });
        Self {
            address: address.unencrypted(),
            open,
        }
    }

    pub fn cut(&self) {
        for stream in self.open.lock().unwrap().take().unwrap_or_default() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    pub fn mend(&self) {
        self.open.lock().unwrap().get_or_insert_default();
    }
}

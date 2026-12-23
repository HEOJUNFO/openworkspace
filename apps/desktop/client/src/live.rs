//! The live channel (platform/core/src/live.ts): one WebSocket on which the changes the person may read arrive as they
//! happen. After a break the client says the last event it received and is sent what it missed.

use crate::Api;
use rustls::{ClientConnection, StreamOwned, pki_types::ServerName};
use rustls_platform_verifier::ConfigVerifierExt;
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::VecDeque,
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, client::IntoClientRequest, error::Error, http::HeaderValue};

const ROUTE: &str = "/workspace-api/live";
const PROTOCOL: &str = "open-workspace.live.v1";
/// A quiet channel is asked whether it is still there, and given up when it does not answer.
const QUIET: Duration = Duration::from_secs(6);
const REPLY: Duration = Duration::from_secs(4);
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(30);
const REMEMBERED: usize = 500;

/// A change, in the envelope of platform/core/src/event.ts.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Event {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub subject: Option<String>,
    pub time: String,
    #[serde(rename = "actorid")]
    pub actor: String,
    pub data: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Live {
    /// Events arrive from here on. What is shown is read again, unless what was missed follows by itself.
    Connected {
        resumed: bool,
    },
    Event(Box<Event>),
    /// More was missed than the server keeps: what is shown is read again.
    Reset,
    /// The channel broke. It comes back by itself.
    Lost,
    /// The server refuses the person: the session ended.
    Refused,
}

/// Ends the channel when it is dropped.
pub struct Channel {
    ended: Arc<AtomicBool>,
}
impl Drop for Channel {
    fn drop(&mut self) {
        self.ended.store(true, Ordering::Relaxed);
    }
}

/// Listens to every change the person may read, on a thread of its own, and hands each to `tell` until it answers false.
pub fn listen(api: Api, tell: impl FnMut(Live) -> bool + Send + 'static) -> Channel {
    let ended = Arc::new(AtomicBool::new(false));
    let mut listener = Listener {
        api,
        ended: ended.clone(),
        tell: Box::new(tell),
        cursor: None,
        seen: VecDeque::new(),
    };
    thread::Builder::new()
        .name("live".into())
        .spawn(move || listener.run())
        .expect("a thread starts");
    Channel { ended }
}

struct Listener {
    api: Api,
    ended: Arc<AtomicBool>,
    tell: Box<dyn FnMut(Live) -> bool + Send>,
    cursor: Option<String>,
    seen: VecDeque<String>,
}

enum End {
    /// The client no longer listens.
    Over,
    Lost,
    Refused,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Said {
    Event {
        event: Box<Event>,
    },
    Reset,
    Error {
        code: String,
    },
    Pong,
    #[serde(other)]
    Later,
}

impl Listener {
    fn run(&mut self) {
        let mut failures = 0u32;
        loop {
            let begun = Instant::now();
            let end = match self.connect() {
                Ok(socket) => self.follow(socket),
                Err(_) => End::Lost,
            };
            let told = match end {
                End::Over => return,
                End::Lost => Live::Lost,
                End::Refused => Live::Refused,
            };
            // Asking again at once would be refused again.
            failures = match told {
                Live::Refused => 16,
                _ if begun.elapsed() > LONGEST_PAUSE => 0,
                _ => (failures + 1).min(16),
            };
            if !(self.tell)(told) {
                return;
            }
            let pause = (FIRST_PAUSE * 2u32.pow(failures.min(5))).min(LONGEST_PAUSE);
            let share = Instant::now().elapsed().subsec_nanos() % 500;
            let until = Instant::now() + pause / 2 + pause * share / 1000;
            while Instant::now() < until {
                if self.ended.load(Ordering::Relaxed) {
                    return;
                }
                thread::sleep(Duration::from_millis(100));
            }
        }
    }

    fn connect(&self) -> Result<WebSocket<Stream>, Box<dyn std::error::Error>> {
        let address = self.api.address().at(ROUTE);
        let url = url::Url::parse(&address)?;
        let (host, port) = (
            url.host_str().ok_or("no host")?.trim_matches(['[', ']']),
            url.port_or_known_default().ok_or("no port")?,
        );
        let mut last = None;
        let tcp = (host, port)
            .to_socket_addrs()?
            .find_map(|to| {
                TcpStream::connect_timeout(&to, Duration::from_secs(8))
                    .map_err(|error| last = Some(error))
                    .ok()
            })
            .ok_or_else(|| last.unwrap_or(io::ErrorKind::NotFound.into()))?;
        tcp.set_nodelay(true)?;
        tcp.set_read_timeout(Some(Duration::from_secs(10)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(10)))?;
        let secure = url.scheme() == "https";
        let stream = if secure {
            let config = rustls::ClientConfig::with_platform_verifier()?;
            let name = ServerName::try_from(host.to_owned())?;
            Stream::Secure(Box::new(StreamOwned::new(
                ClientConnection::new(Arc::new(config), name)?,
                tcp,
            )))
        } else {
            Stream::Plain(tcp)
        };
        let mut request = address
            .replacen("http", "ws", 1)
            .as_str()
            .into_client_request()?;
        let headers = request.headers_mut();
        headers.insert("Sec-WebSocket-Protocol", HeaderValue::from_static(PROTOCOL));
        headers.insert("User-Agent", HeaderValue::from_static(crate::AGENT));
        if let Some(cookie) = self.api.cookie() {
            headers.insert("Cookie", HeaderValue::from_str(cookie)?);
        }
        let (socket, _) =
            tungstenite::client(request, stream).map_err(|error| error.to_string())?;
        // Short, so that ending the channel and asking whether it is there do not wait for the next event.
        socket
            .get_ref()
            .tcp()
            .set_read_timeout(Some(Duration::from_millis(500)))?;
        Ok(socket)
    }

    fn follow(&mut self, mut socket: WebSocket<Stream>) -> End {
        let after = self.cursor.clone();
        let mut subscribe = serde_json::json!({ "type": "subscribe", "types": ["*"] });
        if let Some(after) = &after {
            subscribe["after"] = after.as_str().into();
        }
        if socket.send(Message::text(subscribe.to_string())).is_err() {
            return End::Lost;
        }
        if !(self.tell)(Live::Connected {
            resumed: after.is_some(),
        }) {
            return End::Over;
        }
        let (mut heard, mut asked, mut sequence) = (Instant::now(), None::<Instant>, 0u64);
        loop {
            if self.ended.load(Ordering::Relaxed) {
                let _ = socket.close(None);
                let _ = socket.flush();
                return End::Over;
            }
            match socket.read() {
                Ok(message) => {
                    (heard, asked) = (Instant::now(), None);
                    match message {
                        Message::Text(text) => {
                            if let Some(end) = self.hear(&text) {
                                return end;
                            }
                        }
                        Message::Close(_) => return End::Lost,
                        _ => {}
                    }
                }
                Err(Error::Io(error))
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    match asked {
                        Some(at) if at.elapsed() > REPLY => return End::Lost,
                        None if heard.elapsed() > QUIET => {
                            sequence += 1;
                            asked = Some(Instant::now());
                            let ping = format!(r#"{{"type":"ping","sequence":{sequence}}}"#);
                            if socket.send(Message::text(ping)).is_err() {
                                return End::Lost;
                            }
                        }
                        _ => {}
                    }
                }
                Err(_) => return End::Lost,
            }
        }
    }

    /// One message of the server. A message of a later version is passed over.
    fn hear(&mut self, text: &str) -> Option<End> {
        let told = match serde_json::from_str(text).unwrap_or(Said::Later) {
            Said::Event { event } => {
                if event.id.is_empty() || self.seen.contains(&event.id) {
                    return None;
                }
                self.seen.push_back(event.id.clone());
                if self.seen.len() > REMEMBERED {
                    self.seen.pop_front();
                }
                self.cursor = Some(event.id.clone());
                Live::Event(event)
            }
            Said::Reset => {
                self.cursor = None;
                self.seen.clear();
                Live::Reset
            }
            Said::Error { code } if code == "unauthenticated" || code == "forbidden" => {
                self.cursor = None;
                return Some(End::Refused);
            }
            _ => return None,
        };
        (!(self.tell)(told)).then_some(End::Over)
    }
}

enum Stream {
    Plain(TcpStream),
    Secure(Box<StreamOwned<ClientConnection, TcpStream>>),
}
impl Stream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Self::Plain(tcp) => tcp,
            Self::Secure(stream) => &stream.sock,
        }
    }
}
impl Read for Stream {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.read(into),
            Self::Secure(stream) => stream.read(into),
        }
    }
}
impl Write for Stream {
    fn write(&mut self, from: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.write(from),
            Self::Secure(stream) => stream.write(from),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(tcp) => tcp.flush(),
            Self::Secure(stream) => stream.flush(),
        }
    }
}

/// The channel's messages through a queue, for whoever does not want to be called on its thread.
pub fn queue(api: Api) -> (Channel, mpsc::Receiver<Live>) {
    let (tell, heard) = mpsc::channel();
    (listen(api, move |live| tell.send(live).is_ok()), heard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Address, Client};
    use std::net::TcpListener;
    use tungstenite::handshake::server::{Request, Response};

    #[test]
    fn a_broken_channel_resumes_after_the_last_event() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address::parse(&server.local_addr().unwrap().to_string()).unwrap();
        let events = |id: &str| {
            Message::text(format!(
                r#"{{"type":"event","event":{{"id":"{id}","type":"chat.message.sent","data":{{"n":1}}}}}}"#
            ))
        };
        let served = thread::spawn(move || {
            let mut asked = vec![];
            for turn in 0..2 {
                let mut socket = tungstenite::accept_hdr(
                    server.accept().unwrap().0,
                    |request: &Request, mut response: Response| {
                        let protocol = request.headers()["Sec-WebSocket-Protocol"].clone();
                        response
                            .headers_mut()
                            .insert("Sec-WebSocket-Protocol", protocol);
                        Ok(response)
                    },
                )
                .unwrap();
                asked.push(socket.read().unwrap().into_text().unwrap().to_string());
                socket.send(events("one")).unwrap();
                socket
                    .send(Message::text(r#"{"type":"later","x":1}"#))
                    .unwrap();
                if turn == 1 {
                    socket.send(events("two")).unwrap();
                    socket
                        .send(Message::text(r#"{"type":"reset","reason":"old"}"#))
                        .unwrap();
                    let _ = socket.read();
                }
            }
            asked
        });
        let (channel, heard) = queue(Api::new(&Client::default(), address, None, "en-US"));
        let mut told = vec![];
        while told.last() != Some(&Live::Reset) {
            told.push(heard.recv_timeout(Duration::from_secs(10)).unwrap());
        }
        drop(channel);
        let names: Vec<_> = told
            .iter()
            .map(|live| match live {
                Live::Event(event) => event.id.clone(),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(
            names,
            [
                "Connected { resumed: false }",
                "one",
                "Lost",
                "Connected { resumed: true }",
                "two",
                "Reset"
            ]
        );
        let asked = served.join().unwrap();
        assert!(asked[1].contains(r#""after":"one""#), "{asked:?}");
    }
}

//! A WebSocket to the workspace, over the TLS, the trust store and the session of the calls.

use crate::Api;
use rustls::{ClientConnection, StreamOwned, pki_types::ServerName};
use rustls_platform_verifier::ConfigVerifierExt;
use std::{
    io::{self, Read, Write},
    net::{Shutdown, TcpStream, ToSocketAddrs},
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};
use tungstenite::{Message, WebSocket, client::IntoClientRequest, error::Error, http::HeaderValue};

const CONNECT: Duration = Duration::from_secs(8);
const ANSWER: Duration = Duration::from_secs(10);

/// Opens a socket at a route of the workspace, and answers it with the protocol the server chose. Reading and
/// writing give up after ten seconds.
pub fn open(
    api: &Api,
    route: &str,
    protocols: &[&str],
) -> Result<(WebSocket<Stream>, String), Box<dyn std::error::Error>> {
    let address = api.address().at(route);
    let url = url::Url::parse(&address)?;
    let (host, port) = (
        url.host_str().ok_or("no host")?.trim_matches(['[', ']']),
        url.port_or_known_default().ok_or("no port")?,
    );
    let mut last = None;
    let tcp = (host, port)
        .to_socket_addrs()?
        .find_map(|to| {
            TcpStream::connect_timeout(&to, CONNECT)
                .map_err(|error| last = Some(error))
                .ok()
        })
        .ok_or_else(|| last.unwrap_or(io::ErrorKind::NotFound.into()))?;
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(ANSWER))?;
    tcp.set_write_timeout(Some(ANSWER))?;
    let stream = if url.scheme() == "https" {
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
    headers.insert(
        "Sec-WebSocket-Protocol",
        HeaderValue::from_str(&protocols.join(", "))?,
    );
    headers.insert("User-Agent", HeaderValue::from_static(crate::AGENT));
    if let Some(cookie) = api.cookie() {
        headers.insert("Cookie", HeaderValue::from_str(cookie)?);
    }
    let (socket, response) =
        tungstenite::client(request, stream).map_err(|error| error.to_string())?;
    let chosen = response.headers().get("Sec-WebSocket-Protocol");
    let chosen = chosen.and_then(|protocol| protocol.to_str().ok());
    Ok((socket, chosen.unwrap_or_default().to_owned()))
}

pub enum Stream {
    Plain(TcpStream),
    Secure(Box<StreamOwned<ClientConnection, TcpStream>>),
}
impl Stream {
    pub fn tcp(&self) -> &TcpStream {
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

/// What is heard on a conversation, in order. After `Closed` there is nothing more.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// The socket is open, in this protocol.
    Opened(String),
    Text(String),
    Closed,
}

enum Do {
    Send(String),
    Close,
    /// Something arrived, or the connection ended.
    Look,
}

/// A socket both sides speak on at any time. It is closed when this is dropped.
pub struct Conversation(mpsc::Sender<Do>);
impl Conversation {
    pub fn send(&self, text: String) {
        let _ = self.0.send(Do::Send(text));
    }
}
impl Drop for Conversation {
    fn drop(&mut self) {
        let _ = self.0.send(Do::Close);
    }
}

/// Opens a socket on a thread of its own and hands on what is heard. What is sent leaves at once: a second thread
/// waits for the server, so that the first never does.
pub fn converse(
    api: Api,
    route: &'static str,
    protocols: &'static [&'static str],
    mut tell: impl FnMut(Heard) + Send + 'static,
) -> Conversation {
    let (ask, asked) = mpsc::channel();
    let looks = ask.clone();
    thread::Builder::new()
        .name("socket".into())
        .spawn(move || {
            if let Ok((socket, protocol)) = open(&api, route, protocols) {
                tell(Heard::Opened(protocol));
                let _ = speak(socket, &asked, looks, &mut tell);
            }
            tell(Heard::Closed);
        })
        .expect("a thread starts");
    Conversation(ask)
}

fn speak(
    mut socket: WebSocket<Stream>,
    asked: &mpsc::Receiver<Do>,
    looks: mpsc::Sender<Do>,
    tell: &mut impl FnMut(Heard),
) -> Result<(), Box<dyn std::error::Error>> {
    let tcp = socket.get_ref().tcp();
    tcp.set_read_timeout(None)?;
    // It looks without taking anything, and only while nobody reads: whether a socket waits is one setting for all.
    let watched = tcp.try_clone()?;
    let (again, turn) = mpsc::channel::<()>();
    thread::Builder::new()
        .name("socket watch".into())
        .spawn(move || {
            while turn.recv().is_ok() {
                let ended = !matches!(watched.peek(&mut [0]), Ok(1..));
                if looks.send(Do::Look).is_err() || ended {
                    return;
                }
            }
        })?;
    let done = |socket: &WebSocket<Stream>| {
        let _ = socket.get_ref().tcp().shutdown(Shutdown::Both);
    };
    // What came with the server's answer is in the socket already.
    let mut look = true;
    loop {
        if look {
            socket.get_ref().tcp().set_nonblocking(true)?;
            loop {
                match socket.read() {
                    Ok(Message::Text(text)) => tell(Heard::Text(text.to_string())),
                    Ok(_) => {}
                    Err(Error::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) => {
                        done(&socket);
                        return Err(error.into());
                    }
                }
            }
            socket.get_ref().tcp().set_nonblocking(false)?;
            // An answer to the server's own question may still wait to leave.
            socket.flush()?;
            again.send(())?;
        }
        match asked.recv()? {
            Do::Look => look = true,
            Do::Send(text) => {
                look = false;
                if let Err(error) = socket.send(Message::text(text)) {
                    done(&socket);
                    return Err(error.into());
                }
            }
            Do::Close => {
                let _ = socket.close(None);
                let _ = socket.flush();
                done(&socket);
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Address, Client};
    use std::net::TcpListener;
    use tungstenite::handshake::server::{Request, Response};

    #[test]
    fn both_sides_speak_at_any_time() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = Address::parse(&server.local_addr().unwrap().to_string()).unwrap();
        let served = thread::spawn(move || {
            let mut offered = String::new();
            let mut socket = tungstenite::accept_hdr(
                server.accept().unwrap().0,
                |request: &Request, mut response: Response| {
                    offered = request.headers()["Sec-WebSocket-Protocol"]
                        .to_str()
                        .unwrap()
                        .to_owned();
                    let chosen = HeaderValue::from_static("two");
                    response
                        .headers_mut()
                        .insert("Sec-WebSocket-Protocol", chosen);
                    Ok(response)
                },
            )
            .unwrap();
            socket.send(Message::text("first")).unwrap();
            let asked = socket.read().unwrap().into_text().unwrap().to_string();
            thread::sleep(Duration::from_millis(50));
            socket.send(Message::text(format!("{asked}!"))).unwrap();
            socket.send(Message::text("last")).unwrap();
            assert!(socket.read().unwrap().is_close());
            offered
        });
        let (tell, heard) = mpsc::channel();
        let api = Api::new(&Client::default(), address.unencrypted(), None, "en-US");
        let conversation = converse(api, "/talk", &["one", "two"], move |said| {
            let _ = tell.send(said);
        });
        let next = || heard.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(next(), Heard::Opened("two".into()));
        assert_eq!(next(), Heard::Text("first".into()));
        conversation.send("asked".into());
        assert_eq!(next(), Heard::Text("asked!".into()));
        assert_eq!(next(), Heard::Text("last".into()));
        drop(conversation);
        assert_eq!(next(), Heard::Closed);
        assert_eq!(served.join().unwrap(), "one, two");
    }
}

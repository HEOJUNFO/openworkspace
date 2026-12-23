//! The desktop's own request for a session: it listens on this computer, the browser shows the page's question, and
//! the page sends the browser back here with a one-time code (RFC 8252, bound with PKCE, RFC 7636).

use crate::{Address, random};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use url::Url;

/// How long the page's question may stay open. The code itself lasts five minutes once it is made.
pub const PATIENCE: Duration = Duration::from_secs(15 * 60);

pub struct Handover {
    listener: TcpListener,
    address: Address,
    state: String,
    verifier: String,
    stopped: Arc<AtomicBool>,
}

/// What came back from the browser.
#[derive(PartialEq, Eq)]
pub enum Answer {
    /// The code, and the secret it is bound to.
    Approved {
        code: String,
        verifier: String,
    },
    Declined,
    /// Nobody answered in time, or the person stopped waiting in the application.
    Stopped,
}

/// Stops a hand-over that is being waited for.
#[derive(Clone)]
pub struct Stop(Arc<AtomicBool>);
impl Stop {
    pub fn stop(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub(crate) fn is_code(code: &str) -> bool {
    code.len() == 43
        && code
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
}

impl Handover {
    pub fn begin(address: Address) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            address,
            state: random::<16>(),
            verifier: random::<32>(),
            stopped: Arc::default(),
        })
    }

    pub fn stop(&self) -> Stop {
        Stop(self.stopped.clone())
    }

    /// The page to open in the browser. `device` is how the page names this computer.
    pub fn page(&self, device: &str) -> io::Result<String> {
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        query
            .append_pair(
                "challenge",
                &URL_SAFE_NO_PAD.encode(Sha256::digest(&self.verifier)),
            )
            .append_pair("state", &self.state)
            .append_pair("port", &self.listener.local_addr()?.port().to_string())
            .append_pair("device", &device.chars().take(64).collect::<String>());
        Ok(format!("{}/#/desktop?{}", self.address, query.finish()))
    }

    /// Waits for the browser. Whatever does not carry this request's state is answered and changes nothing.
    pub fn wait(self, patience: Duration) -> io::Result<Answer> {
        let until = Instant::now() + patience;
        while Instant::now() < until && !self.stopped.load(Ordering::Relaxed) {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    if let Some(answer) = self.answer(stream) {
                        return Ok(answer);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50))
                }
                Err(error) => return Err(error),
            }
        }
        Ok(Answer::Stopped)
    }

    fn answer(&self, mut stream: TcpStream) -> Option<Answer> {
        let target = request_target(&mut stream).ok().flatten();
        let read = target.as_deref().and_then(|target| self.read(target));
        let response = match &read {
            Some(answer) => {
                let ended = if matches!(answer, Answer::Approved { .. }) {
                    "connected"
                } else {
                    "declined"
                };
                format!(
                    "HTTP/1.1 302 Found\r\nLocation: {}/#/desktop?ended={ended}\r\n",
                    self.address
                )
            }
            None => "HTTP/1.1 404 Not Found\r\n".to_owned(),
        };
        // The browser may be gone already. The answer it brought counts all the same.
        let _ = stream.write_all(
            format!("{response}Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        );
        read
    }

    fn read(&self, target: &str) -> Option<Answer> {
        let url = Url::parse("http://127.0.0.1").ok()?.join(target).ok()?;
        let value = |name: &str| {
            url.query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
        };
        if url.path() != "/connected" || value("state").as_deref() != Some(&self.state) {
            return None;
        }
        match value("code") {
            Some(code) if is_code(&code) => Some(Answer::Approved {
                code,
                verifier: self.verifier.clone(),
            }),
            Some(_) => None,
            None => value("error").map(|_| Answer::Declined),
        }
    }
}

/// The target of a `GET` line. One slow or endless request must not hold the others up for long.
fn request_target(stream: &mut TcpStream) -> io::Result<Option<String>> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let (mut head, mut part) = (Vec::new(), [0u8; 1024]);
    while head.len() < 8 * 1024 && !head.windows(4).any(|end| end == b"\r\n\r\n") {
        match stream.read(&mut part)? {
            0 => break,
            read => head.extend_from_slice(&part[..read]),
        }
    }
    let line = head.split(|byte| *byte == b'\r').next().unwrap_or_default();
    let mut words = std::str::from_utf8(line).unwrap_or_default().split(' ');
    Ok(match (words.next(), words.next()) {
        (Some("GET"), Some(target)) if target.starts_with('/') => Some(target.to_owned()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "0123456789012345678901234567890123456789abc";

    fn get(port: u16, target: &str) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream
            .write_all(format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes())
            .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    fn begun() -> (Handover, u16, String) {
        let handover =
            Handover::begin(Address::parse("https://work.example.com").unwrap()).unwrap();
        let page = handover.page("Grace's laptop").unwrap();
        let query = page
            .strip_prefix("https://work.example.com/#/desktop?")
            .expect(&page)
            .to_owned();
        let read = |name: &str| {
            url::form_urlencoded::parse(query.as_bytes())
                .find(|(key, _)| key == name)
                .unwrap()
                .1
                .into_owned()
        };
        assert_eq!(read("device"), "Grace's laptop");
        assert_eq!(
            read("challenge"),
            URL_SAFE_NO_PAD.encode(Sha256::digest(&handover.verifier))
        );
        assert!(!page.contains(&handover.verifier), "the secret stays here");
        let (port, state) = (read("port").parse().unwrap(), read("state"));
        (handover, port, state)
    }

    #[test]
    fn only_the_answer_to_this_request_is_taken() {
        let (handover, port, state) = begun();
        let verifier = handover.verifier.clone();
        let waiting = thread::spawn(move || handover.wait(Duration::from_secs(20)).unwrap());
        for target in [
            "/",
            "/connected",
            &format!("/connected?code={CODE}&state=another"),
            &format!("/connected?code=short&state={state}"),
            &format!("/other?code={CODE}&state={state}"),
        ] {
            assert!(get(port, target).starts_with("HTTP/1.1 404"), "{target}");
        }
        let answer = get(port, &format!("/connected?code={CODE}&state={state}"));
        assert!(
            answer.contains("Location: https://work.example.com/#/desktop?ended=connected\r\n"),
            "{answer}"
        );
        assert!(!answer.contains(CODE));
        assert!(
            waiting.join().unwrap()
                == Answer::Approved {
                    code: CODE.into(),
                    verifier
                }
        );
    }

    #[test]
    fn a_person_declines_or_stops_waiting() {
        let (handover, port, state) = begun();
        let waiting = thread::spawn(move || handover.wait(Duration::from_secs(20)).unwrap());
        assert!(
            get(port, &format!("/connected?error=declined&state={state}"))
                .contains("ended=declined")
        );
        assert!(waiting.join().unwrap() == Answer::Declined);

        let (handover, ..) = begun();
        let stop = handover.stop();
        let waiting = thread::spawn(move || handover.wait(Duration::from_secs(20)).unwrap());
        stop.stop();
        assert!(waiting.join().unwrap() == Answer::Stopped);
        assert!(begun().0.wait(Duration::ZERO).unwrap() == Answer::Stopped);
    }
}

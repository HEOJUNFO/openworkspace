//! As much of a workspace as a page needs: one document that says what it finds, and who asked for it.

use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
};

/// What the page says of itself. Its title goes to the client through the client's own script, as every page's does.
const PAGE: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Not yet</title></head>
<body style="margin:0;padding:32px;background:#e8f0fe;font:18px sans-serif">
<h1>A page of the trial</h1>
<p>It stands where the client leaves room for it.</p>
<p><a id="out" href="https://elsewhere.example/link">A link out of the workspace</a></p>
<p><a id="window" href="https://elsewhere.example/window" target="_blank">A link that wants a window</a></p>
<p id="notice">Nothing was asked yet.</p>
<script>
document.title = "cookie: " + (document.cookie || "none");
fetch("/workspace-api/capabilities/notifications.attention.nextcard").then((answer) => answer.json()).then((next) => {
  document.getElementById("notice").textContent = next.item ? "A card stands here." : `${next.waitingCount} waits, and no card stands here.`;
});
</script>
</body></html>"#;

pub struct Server {
    pub port: u16,
    /// The `Cookie` header of each request for the page.
    cookies: Arc<Mutex<Vec<String>>>,
}

impl Server {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port of its own");
        let port = listener.local_addr().expect("the port").port();
        let cookies = Arc::new(Mutex::new(vec![]));
        let noted = cookies.clone();
        std::thread::spawn(move || {
            for wire in listener.incoming().flatten() {
                let noted = noted.clone();
                // What breaks off on the way is asked for again, or is not missed.
                std::thread::spawn(move || answer(wire, &noted));
            }
        });
        Self { port, cookies }
    }

    pub fn cookies(&self) -> Vec<String> {
        self.cookies.lock().unwrap().clone()
    }
}

fn answer(mut wire: TcpStream, cookies: &Mutex<Vec<String>>) -> std::io::Result<()> {
    let mut asked = vec![];
    let mut part = [0; 4096];
    while !asked.windows(4).any(|end| end == b"\r\n\r\n") {
        let read = wire.read(&mut part)?;
        if read == 0 {
            return Ok(());
        }
        asked.extend_from_slice(&part[..read]);
    }
    let asked = String::from_utf8_lossy(&asked);
    let target = asked.split(' ').nth(1).unwrap_or_default();
    let (status, kind, body) = match target.split('?').next().unwrap_or_default() {
        "/" => {
            let cookie = asked.lines().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("cookie")
                    .then(|| value.trim().to_owned())
            });
            cookies.lock().unwrap().push(cookie.unwrap_or_default());
            ("200 OK", "text/html; charset=utf-8", PAGE)
        }
        "/workspace-api/session" => ("200 OK", "application/json", "{}"),
        "/workspace-api/capabilities/notifications.attention.nextcard" => (
            "200 OK",
            "application/json",
            r#"{"item":{"id":"one"},"waitingCount":1}"#,
        ),
        _ => ("404 Not Found", "text/plain", "Not here"),
    };
    write!(
        wire,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

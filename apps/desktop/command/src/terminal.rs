//! What the command line reaches outside of itself: the network, the clock, the terminal and the folder it keeps its
//! sign-in in.

use crate::outcome::{Outcome, Trouble};
use ows_client::named_folder;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    env,
    fs::{self, File},
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    process::exit,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use ureq::{
    Agent, SendBody,
    http::{Request, Response},
};
use url::Url;

pub struct Terminal {
    agent: Agent,
    folder: PathBuf,
    /// Whether a person is there, who can approve on the page while a command waits.
    pub interactive: bool,
    /// Where the tests of `apps/cli` stand in for the network and the clock. A release knows nothing of it.
    #[cfg(debug_assertions)]
    testing: Option<String>,
}

pub enum Body<'a> {
    None,
    Text(&'a str),
    Bytes(&'a [u8]),
    File(&'a Path),
}

impl Terminal {
    pub fn here() -> Self {
        let folder = named_folder("XDG_CONFIG_HOME")
            .unwrap_or_else(|| env::home_dir().unwrap_or_default().join(".config"));
        let agent = ows_client::agent()
            .user_agent(concat!("ows/", env!("CARGO_PKG_VERSION")))
            .timeout_connect(Some(Duration::from_secs(10)))
            // A capability may take its time before it answers.
            .timeout_recv_response(Some(Duration::from_secs(300)))
            .build();
        Self {
            agent: agent.into(),
            folder: folder.join("open-workspace"),
            interactive: io::stdin().is_terminal() && io::stderr().is_terminal(),
            #[cfg(debug_assertions)]
            testing: env::var("OWS_TESTING").ok(),
        }
        .for_tests()
    }

    pub fn out(&self, text: &str) {
        self.say(io::stdout().lock(), text);
    }
    pub fn err(&self, text: &str) {
        self.say(io::stderr().lock(), text);
    }
    pub fn print(&self, value: &Value) {
        let text = serde_json::to_string_pretty(value).expect("JSON");
        // JSON leaves these as they are, and they are orders to a terminal too.
        let orders = |mark: char| matches!(mark, '\u{7f}'..='\u{9f}');
        if !text.contains(orders) {
            return self.out(&text);
        }
        let mut shown = String::with_capacity(text.len());
        for mark in text.chars() {
            if orders(mark) {
                shown += &format!("\\u{:04x}", mark as u32);
            } else {
                shown.push(mark);
            }
        }
        self.out(&shown);
    }
    fn say(&self, mut to: impl Write, text: &str) {
        // Whoever reads has gone, as `head` does once it has enough.
        if writeln!(to, "{}{}", plain(text), self.mark())
            .and_then(|()| to.flush())
            .is_err()
        {
            exit(0);
        }
    }

    pub fn stdin(&self) -> String {
        let mut bytes = Vec::new();
        let _ = io::stdin().read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Sends one request to exactly this address. An answer that leads elsewhere is none: a sign-in is sent to its own
    /// server alone.
    pub fn ask(
        &self,
        method: &str,
        url: &Url,
        headers: &[(&str, &str)],
        body: Body,
    ) -> Result<Response<ureq::Body>, String> {
        let mut request = Request::builder().method(method).uri(self.target(url));
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        #[cfg(debug_assertions)]
        if self.testing.is_some() {
            request = request.header("x-testing-url", url.as_str());
        }
        let body = match body {
            Body::None => SendBody::none(),
            Body::Text(text) => return self.send(request.body(text)),
            Body::Bytes(bytes) => return self.send(request.body(bytes)),
            Body::File(path) => {
                return self
                    .send(request.body(File::open(path).map_err(|error| error.to_string())?));
            }
        };
        self.send(request.body(body))
    }
    fn send(
        &self,
        request: ureq::http::Result<Request<impl ureq::AsSendBody>>,
    ) -> Result<Response<ureq::Body>, String> {
        let request = request.map_err(|error| error.to_string())?;
        let answer = self.agent.run(request).map_err(|error| error.to_string())?;
        match answer
            .headers()
            .get("location")
            .and_then(|to| to.to_str().ok())
        {
            Some(to) if answer.status().is_redirection() => {
                Err(format!("it leads to {to}. Give that address instead"))
            }
            _ => Ok(answer),
        }
    }

    pub fn read<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_slice(&fs::read(self.folder.join(name)).ok()?).ok()
    }

    /// Keeps a sign-in where only the person can read it.
    pub fn keep(&self, name: &str, value: &impl Serialize) -> Outcome {
        let text = serde_json::to_string_pretty(value).expect("JSON");
        let kept = private_folder(&self.folder)
            .and_then(|()| replace(&self.folder.join(name), text.as_bytes()));
        kept.map_err(|error| {
            Trouble::failed(format!(
                "The sign-in cannot be kept in {}: {error}",
                self.folder.display()
            ))
        })
    }
    pub fn forget(&self, name: &str) {
        let _ = fs::remove_file(self.folder.join(name));
    }
}

#[cfg(not(debug_assertions))]
impl Terminal {
    fn for_tests(self) -> Self {
        self
    }
    fn mark(&self) -> &str {
        ""
    }
    fn target(&self, url: &Url) -> String {
        url.to_string()
    }
    /// Milliseconds since 1970.
    pub fn now(&self) -> i64 {
        clock()
    }
    pub fn sleep(&self, milliseconds: i64) {
        std::thread::sleep(Duration::from_millis(milliseconds.max(0) as u64));
    }
}

/// With `OWS_TESTING` every request goes to the tests, which know from a header where it was meant to go, and so do
/// waiting and the time. What is said ends with a mark, since one thing said can be many lines.
#[cfg(debug_assertions)]
impl Terminal {
    fn for_tests(mut self) -> Self {
        if self.testing.is_some() {
            self.interactive = env::var_os("OWS_TESTING_INTERACTIVE").is_some();
        }
        self
    }
    fn mark(&self) -> &str {
        if self.testing.is_some() { "\u{1e}" } else { "" }
    }
    fn target(&self, url: &Url) -> String {
        self.testing.clone().unwrap_or_else(|| url.to_string())
    }
    pub fn now(&self) -> i64 {
        self.testing
            .as_ref()
            .map_or_else(clock, |at| self.tested(at, 0))
    }
    pub fn sleep(&self, milliseconds: i64) {
        match &self.testing {
            Some(at) => drop(self.tested(at, milliseconds)),
            None => std::thread::sleep(Duration::from_millis(milliseconds.max(0) as u64)),
        }
    }
    fn tested(&self, at: &str, sleep: i64) -> i64 {
        let mut answer = self
            .agent
            .get(at)
            .header("x-testing-sleep", sleep.to_string())
            .call()
            .expect("the tests' clock");
        answer
            .body_mut()
            .read_to_string()
            .expect("the time")
            .parse()
            .expect("a time")
    }
}

/// What others wrote, such as a file's name, is text to the terminal and never an order to it.
pub fn plain(text: &str) -> String {
    text.replace("\r\n", "\n").replace(
        |mark: char| mark.is_control() && !matches!(mark, '\n' | '\t'),
        "\u{fffd}",
    )
}

fn clock() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

/// As `randomUUID` makes them.
pub fn uuid() -> String {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).expect("random numbers");
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-")
}

fn private_folder(folder: &Path) -> io::Result<()> {
    let mut make = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.recursive(true).create(folder)
}

/// Writes a file of the person's own in one step: whoever reads it finds the old one or the new one.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}", uuid()));
    let temporary = path.with_file_name(name);
    let written = private_file(&temporary)
        .and_then(|mut file| file.write_all(bytes))
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

#[cfg(unix)]
fn private_file(path: &Path) -> io::Result<File> {
    std::os::unix::fs::OpenOptionsExt::mode(File::options().write(true).create_new(true), 0o600)
        .open(path)
}

/// Windows knows no such mode, and a file takes the rights of its folder. It is made with the person's alone, before
/// anything is written to it.
#[cfg(windows)]
fn private_file(path: &Path) -> io::Result<File> {
    use std::os::windows::process::CommandExt;
    const WITHOUT_A_WINDOW: u32 = 0x0800_0000;
    let system = env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| r"C:\Windows".into());
    let made =
        std::process::Command::new(system.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
            .args(["-NoProfile", "-NonInteractive", "-Command", PRIVATE_FILE])
            .env("OW_SESSION_FILE", path)
            .creation_flags(WITHOUT_A_WINDOW)
            .output()?;
    if !made.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&made.stderr).trim().to_owned(),
        ));
    }
    File::options().write(true).open(path)
}
#[cfg(windows)]
const PRIVATE_FILE: &str = "
    $ErrorActionPreference = 'Stop'
    $user = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $acl = [Security.AccessControl.FileSecurity]::new()
    $acl.SetAccessRuleProtection($true, $false)
    $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new($user, 'FullControl', 'Allow'))
    [IO.FileStream]::new($env:OW_SESSION_FILE, 'CreateNew', 'Write', 'None', 4096, 'None', $acl).Dispose()
";

//! One client runs for a person. A second start, which is how Windows and Linux hand over a link, gives what it was
//! started with to the one that runs and ends. The lock is the system's, so that a client that ended without tidying
//! up is in nobody's way.

use crate::write_own;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, TryLockError},
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::Path,
    thread,
    time::{Duration, Instant},
};

const LOCK: &str = "client.lock";
const DOOR: &str = "client.door";
/// The longest link, with its key.
const LONGEST: u64 = 16 * 1024;
const PATIENCE: Duration = Duration::from_secs(3);

/// Where the running client listens, on this computer alone, and what only this person can read.
#[derive(Serialize, Deserialize)]
struct Door {
    port: u16,
    key: String,
}

pub enum Start {
    /// This is the one that runs.
    First(First),
    /// Another runs and has taken what this one was started with.
    Handed,
}

pub struct First {
    _lock: File,
    listener: TcpListener,
    key: String,
}

/// Starts as the one client of `folder`, or hands `words` to the one that runs. An error is a computer that lets
/// neither happen: the client then runs as if it were alone.
pub fn start(folder: &Path, words: &str) -> io::Result<Start> {
    fs::create_dir_all(folder)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(LOCK))?;
    let until = Instant::now() + PATIENCE;
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(TryLockError::Error(error)) => return Err(error),
            Err(TryLockError::WouldBlock) => {}
        }
        match hand_over(folder, words) {
            Ok(()) => return Ok(Start::Handed),
            // It may be starting, or ending.
            Err(error) if Instant::now() > until => return Err(error),
            Err(_) => thread::sleep(Duration::from_millis(100)),
        }
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let mut random = [0u8; 32];
    getrandom::fill(&mut random)
        .map_err(|_| io::Error::other("the system gives no random bytes"))?;
    let key = random.map(|byte| format!("{byte:02x}")).concat();
    let door = Door {
        port: listener.local_addr()?.port(),
        key: key.clone(),
    };
    write_own(&folder.join(DOOR), &serde_json::to_string(&door)?)?;
    Ok(Start::First(First {
        _lock: lock,
        listener,
        key,
    }))
}

impl First {
    /// Tells what later starts were started with, for as long as `told` answers true.
    pub fn listen(self, told: impl Fn(String) -> bool + Send + 'static) {
        thread::spawn(move || {
            for stream in self.listener.incoming().flatten() {
                if let Ok(words) = self.words(stream)
                    && !told(words)
                {
                    break;
                }
            }
        });
    }

    fn words(&self, mut stream: TcpStream) -> io::Result<String> {
        stream.set_read_timeout(Some(PATIENCE))?;
        let mut lines = BufReader::new((&stream).take(LONGEST)).lines();
        let mut line = || {
            lines
                .next()
                .unwrap_or(Err(io::ErrorKind::InvalidData.into()))
        };
        // Any program of this computer reaches the port. Only the person's own can read the key.
        if line()? != self.key {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let words = line()?;
        stream.write_all(b"taken\n")?;
        Ok(words)
    }
}

fn hand_over(folder: &Path, words: &str) -> io::Result<()> {
    let door: Door = serde_json::from_str(&fs::read_to_string(folder.join(DOOR))?)?;
    let address = (Ipv4Addr::LOCALHOST, door.port).into();
    let mut stream = TcpStream::connect_timeout(&address, PATIENCE)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    let words = words.replace(['\r', '\n'], "");
    stream.write_all(format!("{}\n{words}\n", door.key).as_bytes())?;
    let mut answer = String::new();
    BufReader::new((&stream).take(16)).read_line(&mut answer)?;
    if answer == "taken\n" {
        Ok(())
    } else {
        Err(io::ErrorKind::PermissionDenied.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Folder;
    use std::sync::mpsc::channel;

    #[test]
    fn a_second_start_hands_its_link_to_the_first() {
        let folder = Folder::new("once");
        let Start::First(first) = start(&folder.0, "").unwrap() else {
            panic!("nothing runs yet");
        };
        let (tell, told) = channel();
        first.listen(move |words| tell.send(words).is_ok());
        for words in ["open-workspace://connect?server=x&code=y", ""] {
            assert!(matches!(start(&folder.0, words).unwrap(), Start::Handed));
            assert_eq!(told.recv_timeout(PATIENCE).unwrap(), words);
        }

        // Another program that found the port, and does not know the key, tells nothing.
        let door: Door =
            serde_json::from_str(&fs::read_to_string(folder.0.join(DOOR)).unwrap()).unwrap();
        let mut stranger = TcpStream::connect((Ipv4Addr::LOCALHOST, door.port)).unwrap();
        stranger.write_all(b"guess\nopen this\n").unwrap();
        let mut answer = String::new();
        let _ = stranger.read_to_string(&mut answer);
        assert_eq!(answer, "");
        assert!(told.recv_timeout(Duration::from_millis(200)).is_err());
    }

    #[test]
    fn a_client_that_ended_is_in_nobodys_way() {
        let folder = Folder::new("ended");
        drop(start(&folder.0, "").unwrap());
        assert!(folder.0.join(DOOR).exists());
        assert!(matches!(start(&folder.0, "").unwrap(), Start::First(_)));
    }
}

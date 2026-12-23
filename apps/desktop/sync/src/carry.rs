//! Files on their way, and files that are read to know what is in them. A job knows everything it needs, runs on any
//! thread, and changes neither the synced files nor what is kept about them: it answers an outcome, and the engine
//! decides what comes of it (`settle.rs`).

use crate::{
    files::{Files, Seen, Source},
    known::Going,
    names::HOLD,
    remote::{Entry, Remote, Sending, To},
    report::{Moving, Why},
    tree::{Inner, on_disk, split},
};
use ows_client::CallError;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

/// This much stays free on the disk, so that filling the folder does not stop everything else on the computer.
const LEFT_FREE: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Examine {
        path: Inner,
        seen: Seen,
    },
    Take {
        entry: Entry,
        /// The name of the file in the folder where it waits.
        name: String,
        /// Bytes of this very revision may be there from before.
        go_on: bool,
        to: Inner,
        /// The file that is there now, whose bytes may be replaced or have to step aside.
        there: Option<There>,
        read_only: bool,
    },
    Give {
        /// The id of the entry, or the path of a new file.
        key: String,
        path: Inner,
        seen: Seen,
        /// The hash of the bytes, where the file was read already.
        sha256: Option<String>,
        to: To,
        /// The revision both agreed on, for an entry that is there.
        agreed: Option<i64>,
        going: Option<Going>,
        /// `going` began a moment ago, and nothing was sent.
        begun: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct There {
    pub seen: Seen,
    /// Only for bytes that both sides changed.
    pub meets: Option<Meets>,
}
/// The hashes of the bytes that are no news to this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meets {
    pub here: String,
    /// What both agreed on.
    pub agreed: Option<String>,
}

impl Job {
    pub fn key(&self) -> &str {
        match self {
            Self::Examine { path, .. } => path,
            Self::Take { entry, .. } => &entry.id,
            Self::Give { key, .. } => key,
        }
    }
    fn meets(&self) -> Option<&Meets> {
        match self {
            Self::Take { there, .. } => there.as_ref()?.meets.as_ref(),
            _ => None,
        }
    }
    /// The hash of the bytes here that meet Drive's.
    pub fn here(&self) -> Option<&String> {
        Some(&self.meets()?.here)
    }
    /// Whether these are bytes that meet the ones here and are no news.
    pub fn is_ours(&self, sha256: &str) -> bool {
        self.meets()
            .is_some_and(|meets| meets.here == sha256 || meets.agreed.as_deref() == Some(sha256))
    }
    pub fn size(&self) -> u64 {
        match self {
            Self::Examine { seen, .. } | Self::Give { seen, .. } => seen.size,
            Self::Take { entry, .. } => entry.size,
        }
    }
}

#[derive(Debug)]
pub enum Outcome {
    Examined {
        path: Inner,
        seen: Seen,
        sha256: String,
    },
    /// The bytes wait in the folder for arriving files.
    Took {
        job: Job,
        revision: i64,
        sha256: String,
    },
    /// Drive's bytes are already the ones here, or the ones both agreed on.
    Equal {
        job: Job,
        revision: i64,
        sha256: String,
    },
    Gave {
        job: Job,
        entry: Entry,
        revision: i64,
        sha256: String,
        /// These bytes arrived before, and the file here has others by now.
        stale: bool,
        /// Someone else's version came in between and was replaced.
        replaced: bool,
    },
    /// An upload began. It is kept before any bytes go, so that a start after a break knows about it.
    Began {
        job: Job,
        going: Going,
    },
    /// Something moved on in the meantime, here or in Drive. Both are looked at again.
    Overtaken {
        job: Job,
        /// The upload is over. Another one has to begin.
        over: bool,
    },
    Failed {
        job: Job,
        why: Failure,
    },
}
#[derive(Debug)]
pub enum Failure {
    Remote(CallError),
    Here(io::Error),
    Why(Why),
}
impl From<CallError> for Failure {
    fn from(error: CallError) -> Self {
        Self::Remote(error)
    }
}
impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Here(error)
    }
}

/// What the jobs share. Cheap to clone.
#[derive(Clone)]
pub struct Carrier {
    pub files: Arc<dyn Files>,
    pub remote: Arc<dyn Remote>,
    pub root: PathBuf,
    /// Set while nothing may move: jobs end at their next part.
    pub halted: Arc<AtomicBool>,
    pub moving: Arc<Mutex<BTreeMap<String, Moving>>>,
}

pub fn lock<T>(shared: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a job ends with, besides an outcome.
enum End {
    Overtaken,
    /// Overtaken, and the upload with it.
    Over,
    Failed(Failure),
}
impl<T: Into<Failure>> From<T> for End {
    fn from(error: T) -> Self {
        Self::Failed(error.into())
    }
}

impl Carrier {
    pub fn new(files: Arc<dyn Files>, remote: Arc<dyn Remote>, root: PathBuf) -> Self {
        Self {
            files,
            remote,
            root,
            halted: Arc::default(),
            moving: Arc::default(),
        }
    }

    pub fn hold(&self, name: &str) -> PathBuf {
        self.root.join(HOLD).join(name)
    }

    pub fn run(&self, job: Job) -> Outcome {
        if !matches!(job, Job::Examine { .. }) {
            let name = match &job {
                Job::Take { to, .. } => split(to).1,
                Job::Give { path, .. } | Job::Examine { path, .. } => split(path).1,
            };
            let moving = Moving {
                name: name.to_owned(),
                up: matches!(job, Job::Give { .. }),
                done: 0,
                size: job.size(),
            };
            lock(&self.moving).insert(job.key().to_owned(), moving);
        }
        let end = match &job {
            Job::Examine { path, seen } => self.examine(path, seen),
            Job::Take { .. } => self.take(&job),
            Job::Give { .. } => self.give(&job),
        };
        lock(&self.moving).remove(job.key());
        match end {
            Ok(outcome) => outcome,
            Err(End::Overtaken) => Outcome::Overtaken { job, over: false },
            Err(End::Over) => Outcome::Overtaken { job, over: true },
            Err(End::Failed(why)) => Outcome::Failed { job, why },
        }
    }

    fn going_on(&self, key: &str, done: u64) -> bool {
        if let Some(moving) = lock(&self.moving).get_mut(key) {
            moving.done = done;
        }
        !self.halted.load(Ordering::Relaxed)
    }

    /// Reads a file and answers its hash, if it is the same file from the first byte to the last.
    fn read(&self, path: &Inner, seen: &Seen) -> Result<(String, Box<dyn Source>), End> {
        let on_disk = on_disk(&self.root, path);
        if self.files.look(&on_disk)? != *seen {
            return Err(End::Overtaken);
        }
        let mut file = self.files.read(&on_disk)?;
        let (mut hash, mut size) = (Sha256::new(), 0);
        let mut part = vec![0u8; 256 * 1024];
        loop {
            let read = file.read(&mut part)?;
            if read == 0 {
                break;
            }
            if self.halted.load(Ordering::Relaxed) {
                return Err(End::Overtaken);
            }
            size += read as u64;
            hash.update(&part[..read]);
        }
        if size != seen.size || self.files.look(&on_disk)? != *seen {
            return Err(End::Overtaken);
        }
        Ok((hex(hash), file))
    }

    fn examine(&self, path: &Inner, seen: &Seen) -> Result<Outcome, End> {
        let (sha256, _) = self.read(path, seen)?;
        Ok(Outcome::Examined {
            path: path.clone(),
            seen: *seen,
            sha256,
        })
    }

    fn take(&self, job: &Job) -> Result<Outcome, End> {
        let Job::Take {
            entry,
            name,
            go_on,
            to,
            there,
            read_only,
        } = job
        else {
            unreachable!("only for what is taken")
        };
        if job.meets().is_some()
            && let Some(hash) = self.remote.hash(&entry.id, entry.revision)?
            && job.is_ours(&hash)
        {
            return Ok(Outcome::Equal {
                job: job.clone(),
                revision: entry.revision,
                sha256: hash,
            });
        }
        let waits = self.hold(name);
        // Bytes from before are only good together with a hash that says so.
        let mut wanted = None;
        let (mut from, mut hash) = (0, Sha256::new());
        if let Ok(before) = self.files.look(&waits) {
            if *go_on && before.size > 0 && before.size <= entry.size {
                wanted = self.remote.hash(&entry.id, entry.revision)?;
            }
            if wanted.is_some() {
                let mut file = self.files.read(&waits)?;
                from = io::copy(&mut file, &mut Hashing(&mut hash))?;
            } else {
                self.files.remove(&waits)?;
            }
        }
        if let Some(room) = self.files.room(&self.root)
            && room < (entry.size - from.min(entry.size)).saturating_add(LEFT_FREE)
        {
            return Err(Failure::Why(Why::DiskFull).into());
        }
        let mut out = Arrival {
            file: self.files.write(&waits, from > 0)?,
            hash,
            fault: None,
        };
        let mut revision = entry.revision;
        // Where all of it was there already, nothing more is asked for.
        if from < entry.size || from == 0 {
            let mut begin = |arriving: crate::remote::Arriving| {
                // Bytes of two versions do not make a file.
                let fits = from == 0 || arriving.revision == entry.revision;
                revision = arriving.revision.max(entry.revision);
                fits
            };
            let mut heard = |done| self.going_on(&entry.id, done);
            let whole = self
                .remote
                .fetch(&entry.id, from, &mut begin, &mut out, &mut heard);
            if let Some(fault) = out.fault.take() {
                return Err(fault.into());
            }
            if !whole? {
                if self.halted.load(Ordering::Relaxed) {
                    // What came stays for the next time.
                    return Err(End::Overtaken);
                }
                drop(out);
                let empty = self.files.look(&waits).is_ok_and(|seen| seen.size == 0);
                self.files.remove(&waits)?;
                return Err(if from == 0 && empty {
                    Failure::Why(Why::NotThereYet).into()
                } else {
                    End::Overtaken
                });
            }
        }
        out.file.keep()?;
        let sha256 = hex(out.hash);
        drop(out.file);
        if wanted.is_some_and(|wanted| wanted != sha256) {
            self.files.remove(&waits)?;
            return Err(End::Overtaken);
        }
        let target = on_disk(&self.root, to);
        let like = there.as_ref().map(|_| target.as_path());
        self.files
            .dress(&waits, entry.modified_ms, *read_only, like)?;
        Ok(Outcome::Took {
            job: job.clone(),
            revision,
            sha256,
        })
    }

    /// An upload that began before, where it still leads somewhere. One that arrived did so with the bytes this file
    /// had then, and it gets the ones it has now next. Any other goes on where it has the same bytes and the same
    /// goal, and nobody else was at that.
    fn sent_before(
        &self,
        going: &Going,
        aim: &str,
        sha256: &str,
        agreed: Option<i64>,
    ) -> Result<Option<Sending>, End> {
        let sending = match self.remote.send_again(&going.sending.upload) {
            Err(error @ (CallError::Offline | CallError::SignedOut)) => return Err(error.into()),
            Err(_) => None,
            Ok(sending) if sending.finished => return Ok(Some(sending)),
            Ok(sending) => Some(sending),
        };
        let still = self.is_still(&going.sending.file, agreed)?;
        if let Some(sending) = sending {
            if still && going.to == aim && going.sha256 == sha256 {
                return Ok(Some(sending));
            }
            self.remote.send_end(&sending.upload);
        }
        if still { Ok(None) } else { Err(End::Over) }
    }

    /// Whether an entry in Drive is the one both agreed on. A new file has none.
    fn is_still(&self, id: &str, agreed: Option<i64>) -> Result<bool, End> {
        let Some(agreed) = agreed else {
            return Ok(true);
        };
        let now = self.remote.one(id)?;
        Ok(now.is_some_and(|now| !now.trashed && now.revision == agreed))
    }

    fn give(&self, job: &Job) -> Result<Outcome, End> {
        let Job::Give {
            key,
            path,
            seen,
            sha256,
            to,
            agreed,
            going,
            begun,
        } = job
        else {
            unreachable!("only for what is given")
        };
        let (sha256, mut file) = match sha256 {
            Some(sha256) => {
                let on_disk = on_disk(&self.root, path);
                if self.files.look(&on_disk)? != *seen {
                    return Err(End::Overtaken);
                }
                (sha256.clone(), self.files.read(&on_disk)?)
            }
            None => self.read(path, seen)?,
        };
        let aim = aim(to);
        let sent = match going {
            Some(going) if *begun => Some(going.sending.clone()),
            Some(going) => self.sent_before(going, &aim, &sha256, *agreed)?,
            None => None,
        };
        let (Some(mut sending), Some(going)) = (sent, going) else {
            let going = Going {
                sending: self.remote.send_begin(to, seen.size, &sha256)?,
                to: aim,
                sha256: sha256.clone(),
            };
            let mut job = job.clone();
            if let Job::Give {
                sha256: hash,
                going: kept,
                begun,
                ..
            } = &mut job
            {
                (*hash, *begun) = (Some(sha256), true);
                *kept = Some(going.clone());
            }
            return Ok(Outcome::Began { job, going });
        };
        let stale = going.sha256 != sha256;
        let sha256 = going.sha256.clone();
        let mut heard = |done| self.going_on(key, done);
        if !sending.finished {
            let last = sending.last;
            if !self
                .remote
                .send(&mut sending, file.as_mut(), last, &mut heard)?
            {
                return Err(End::Overtaken);
            }
            // Drive takes bytes over whatever is there. So the last moment is the one to look whether that is still
            // what both agreed on; what remains between this answer and the last part is Drive's to close.
            if !self.is_still(&sending.file, *agreed)? {
                self.remote.send_end(&sending.upload);
                return Err(End::Over);
            }
            let size = sending.size;
            if !self
                .remote
                .send(&mut sending, file.as_mut(), size, &mut heard)?
            {
                return Err(End::Overtaken);
            }
        }
        let Some(entry) = self.remote.one(&sending.file)? else {
            return Err(End::Over);
        };
        // The version these bytes are, which is not the newest where someone was at it right after.
        let revision = match self.remote.revision_of(&entry.id, &sha256)? {
            Some(revision) => revision,
            None => match self.remote.hash(&entry.id, entry.revision)? {
                // Drive keeps no versions of a file that is new.
                None => entry.revision,
                // Another's bytes are there. Zero is a revision nothing has, so they come here next.
                Some(_) => 0,
            },
        };
        let replaced = match agreed {
            Some(agreed) => !self.remote.follows(&entry.id, revision, *agreed)?,
            None => false,
        };
        Ok(Outcome::Gave {
            job: job.clone(),
            entry,
            revision,
            sha256,
            stale,
            replaced,
        })
    }
}

/// Where an upload goes, as it is kept (`Going::is_new` reads it).
fn aim(to: &To) -> String {
    match to {
        To::File(id) => format!("file {id}"),
        To::New { folder, name } => format!("new {folder} {name}"),
    }
}

/// Writes what arrives, and keeps why that did not work: the one who fetches it only hears that it did not.
struct Arrival {
    file: Box<dyn crate::files::Sink>,
    hash: Sha256,
    fault: Option<io::Error>,
}
impl Write for Arrival {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self.file.write(bytes) {
            Ok(written) => {
                self.hash.update(&bytes[..written]);
                Ok(written)
            }
            Err(error) => {
                let kind = error.kind();
                self.fault = Some(error);
                Err(kind.into())
            }
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

struct Hashing<'a>(&'a mut Sha256);
impl Write for Hashing<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn hex(hash: Sha256) -> String {
    let digest = hash.finalize();
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The hash of bytes in memory, or of a file, however large.
pub fn sha256_of(bytes: &[u8]) -> String {
    hex(Sha256::new_with_prefix(bytes))
}
pub fn sha256_at(files: &dyn Files, path: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut files.read(path)?, &mut Hashing(&mut hash))?;
    Ok(hex(hash))
}

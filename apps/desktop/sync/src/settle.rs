//! What comes of a job: files take their place, and both sides agree.
//!
//! The order is always the same. What is about to happen is written down, then it happens and is on the disk, then
//! both agree. A break in between leaves something `mend.rs` or the next plan can tell apart.

use crate::{
    act::why_here,
    carry::{Failure, Job, Outcome, There},
    engine::{Engine, Stop, hashed},
    files::{Seen, is_absent},
    known::{self, Agreed, Coming, Placing, What},
    remote::{Entry, Id, MINE, To},
    report::Why,
    tree::{Inner, on_disk, split, within},
};
use std::{io, path::Path};

/// Where the file that was in the place of another waits until it is known whose bytes it has.
pub(crate) fn aside(name: &str) -> String {
    format!("{}.old", name.trim_end_matches(".part"))
}

impl Engine {
    pub(crate) fn settle(&mut self, outcome: Outcome) -> Result<(), Stop> {
        match outcome {
            Outcome::Examined { path, seen, sha256 } => {
                self.hashes.insert(hashed(&path, &seen), sha256);
                self.later.remove(&path);
            }
            Outcome::Took {
                job,
                revision,
                sha256,
            } => {
                self.saw(&job, revision);
                self.took(&job, revision, sha256)?;
            }
            Outcome::Equal {
                job,
                revision,
                sha256,
            } => {
                self.saw(&job, revision);
                self.equal(&job, revision, sha256)?;
            }
            Outcome::Gave {
                job,
                entry,
                revision,
                sha256,
                stale,
                replaced,
            } => {
                if replaced && let Job::Give { path, .. } = &job {
                    self.note(What::Replaced, path)?;
                }
                self.gave(&job, entry, revision, sha256, stale)?;
            }
            Outcome::Began { job, going } => {
                self.known.goes(job.key(), &going)?;
                self.going.insert(job.key().to_owned(), going);
                self.go_on_with(job);
            }
            Outcome::Overtaken { job, over } => {
                if over {
                    self.gone_with(job.key())?;
                }
                self.overtaken(&job);
            }
            Outcome::Failed { job, why } => self.failed(&job, why)?,
        }
        Ok(())
    }

    /// Drive gave a newer version than the one that was asked for. Until the entry is read again this is what is known
    /// of it, so that the same bytes are not fetched once more.
    fn saw(&mut self, job: &Job, revision: i64) {
        if let Job::Take { entry, .. } = job
            && entry.revision != revision
            && let Some(now) = self.all.get_mut(&entry.id)
            && now.revision == entry.revision
        {
            now.revision = revision;
            self.changed_there(Some(&entry.id));
        }
    }

    /// Something changed under a job. Both ends are looked at again.
    fn overtaken(&mut self, job: &Job) {
        match job {
            Job::Examine { path, .. } => self.touched(path),
            Job::Take { entry, to, .. } => {
                self.changed_there(Some(&entry.id));
                self.touched(to);
            }
            Job::Give { path, to, .. } => {
                self.touched(path);
                match to {
                    To::File(id) => self.changed_there(Some(id)),
                    To::New { folder, .. } if folder != MINE => self.changed_there(Some(folder)),
                    To::New { .. } => {}
                }
            }
        }
    }

    fn failed(&mut self, job: &Job, why: Failure) -> Result<(), Stop> {
        let (path, id, here) = match job {
            Job::Examine { path, seen } => (path, None, Some(*seen)),
            Job::Take {
                entry, to, there, ..
            } => (to, Some(&entry.id), there.as_ref().map(|there| there.seen)),
            Job::Give {
                path,
                seen,
                key,
                agreed,
                ..
            } => (path, agreed.map(|_| key), Some(*seen)),
        };
        let why = match why {
            Failure::Why(why) => why,
            Failure::Here(error) if is_absent(&error) => {
                self.overtaken(job);
                return Ok(());
            }
            Failure::Here(error) => why_here(&error),
            Failure::Remote(error) => {
                let why = self.refused(error)?;
                // What is refused now was allowed when it was planned, so something about it changed.
                self.overtaken(job);
                why
            }
        };
        self.wait(job.key(), path, id.map(String::as_str), why, here);
        Ok(())
    }

    /// What both agree on once the bytes of an entry are at `to`. A file that was here before stays agreed to be where
    /// it was: where it is now, or is called in Drive by now, is looked at apart from its bytes.
    fn agreement(
        &self,
        entry: &Entry,
        parent: &str,
        to: &str,
        bytes: (i64, String),
        seen: Seen,
        read_only: bool,
    ) -> Agreed {
        let here = split(to).1.to_owned();
        Agreed {
            id: entry.id.clone(),
            parent: parent.to_owned(),
            sort: known::Kind::from(&entry.sort),
            name: entry.name.clone(),
            numbered: self.is_numbered(entry, &here),
            here,
            revision: bytes.0,
            sha256: bytes.1,
            seen,
            read_only,
        }
    }

    fn equal(&mut self, job: &Job, revision: i64, sha256: String) -> Result<(), Stop> {
        let Job::Take {
            entry, to, there, ..
        } = job
        else {
            return Ok(());
        };
        let known = self.known.entries().get(&entry.id).cloned();
        let same = there.as_ref().filter(|_| job.here() == Some(&sha256));
        if let Some(There { seen, .. }) = same {
            let read_only = seen.read_only && !entry.rights.edit;
            if let Some(known) = known {
                return self.agreed(Agreed {
                    revision,
                    sha256,
                    seen: *seen,
                    read_only,
                    ..known
                });
            }
            let Some(parent) = self.parent_there(&entry.id) else {
                return Ok(());
            };
            let bytes = (revision, sha256);
            let agreed = self.agreement(entry, &parent, to, bytes, *seen, read_only);
            return self.agreed(agreed);
        }
        // Drive has what both agreed on before, saved once more: only the bytes here are new.
        if let Some(mut known) = known {
            known.revision = revision;
            return self.agreed(known);
        }
        Ok(())
    }

    /// Both agree, and what brought the bytes here or there is done with.
    fn agreed(&mut self, entry: Agreed) -> Result<(), Stop> {
        let waits = self.carrier.hold(&Self::waits_as(&entry.id));
        self.going.remove(&entry.id);
        self.later.remove(&entry.id);
        self.known.agree_on_bytes(entry)?;
        let _ = self.files.remove(&waits);
        Ok(())
    }

    fn took(&mut self, job: &Job, revision: i64, sha256: String) -> Result<(), Stop> {
        let Job::Take {
            entry,
            name,
            to,
            there,
            read_only,
            ..
        } = job
        else {
            return Ok(());
        };
        let mut replaces = there.as_ref().map(|there| there.seen);
        let mut called = None;
        if replaces.is_some() && self.files.look(&on_disk(&self.root, to)).ok() != replaces {
            self.overtaken(job);
            return Ok(());
        }
        if there.as_ref().is_some_and(|there| there.meets.is_some()) {
            if job.is_ours(&sha256) {
                return self.equal(job, revision, sha256);
            }
            // Both sides wrote. The one here keeps its bytes under another name, and is a new file from now on.
            called = self
                .known
                .entries()
                .get(&entry.id)
                .map(|known| known.name.clone());
            self.known.forget(std::slice::from_ref(&entry.id))?;
            self.step_aside(to, What::Conflict)?;
            replaces = None;
        }
        let waits = self.carrier.hold(name);
        let known = self.known.entries().get(&entry.id);
        let before = known.filter(|_| replaces.is_some());
        let before = before.map(|known| known.sha256.clone());
        let bytes = (revision, sha256);
        let (to, agreed) = match (self.files.look(&waits), replaces, known.cloned()) {
            (Ok(seen), Some(_), Some(known)) => {
                let agreed = Agreed {
                    revision: bytes.0,
                    sha256: bytes.1,
                    seen,
                    read_only: *read_only,
                    ..known
                };
                (to.clone(), agreed)
            }
            (Ok(seen), None, _) if let Some((parent, folder)) = self.place_of(&entry.id) => {
                let to = within(&folder, split(to).1);
                let mut agreed = self.agreement(entry, &parent, &to, bytes, seen, *read_only);
                // It comes under the name that was agreed on. Another one in Drive is still to be looked at.
                agreed.name = called.unwrap_or(agreed.name);
                (to, agreed)
            }
            _ => {
                // The folder moved while the bytes were on their way. They wait for the next plan.
                self.overtaken(job);
                return Ok(());
            }
        };
        let target = on_disk(&self.root, &to);
        let old = self.carrier.hold(&aside(name));
        if replaces.is_some() && self.is_open(&to) {
            self.wait(&entry.id, &to, Some(&entry.id), Why::InUse, replaces);
            return Ok(());
        }
        self.known.comes(&Coming {
            id: entry.id.clone(),
            revision: entry.revision,
            name: name.clone(),
            placing: Some(Placing {
                entry: agreed.clone(),
                before,
                to: to.clone(),
            }),
        })?;
        self.touched(&to);
        match self.put_in_place(&waits, &target, &old, replaces) {
            Ok(None) => {}
            Ok(Some(())) => self.recover(&old, &to, What::Conflict)?,
            Err(error) => {
                // Whatever is where now, the note about it stands and is read before anything else happens.
                self.mend_at = Some(0);
                if error.kind() == io::ErrorKind::AlreadyExists {
                    self.overtaken(job);
                } else {
                    let id = Some(entry.id.as_str());
                    self.wait(&entry.id, &to, id, why_here(&error), replaces);
                }
                return Ok(());
            }
        }
        let seen = self.still(&target, &agreed.seen).unwrap_or(agreed.seen);
        self.hashes
            .insert(hashed(&to, &seen), agreed.sha256.clone());
        self.agreed(Agreed { seen, ..agreed })
    }

    /// The folder an entry is in, in Drive and here.
    fn place_of(&self, id: &str) -> Option<(Id, Inner)> {
        let parent = self.parent_there(id)?;
        let folder = self.folder_here(&parent)?;
        Some((parent, folder))
    }

    /// Answers something where the file that was replaced is not the one that was looked at: somebody wrote in the
    /// last moment, and what they wrote is at `old`.
    fn put_in_place(
        &self,
        waits: &Path,
        target: &Path,
        old: &Path,
        replaces: Option<Seen>,
    ) -> io::Result<Option<()>> {
        let Some(before) = replaces else {
            self.files.place(waits, target)?;
            self.keep_folder_of(target)?;
            return Ok(None);
        };
        self.files.replace(waits, target, old)?;
        self.keep_folder_of(target)?;
        self.keep_folder_of(old)?;
        if self.still(old, &before).is_none() {
            return Ok(Some(()));
        }
        self.files.remove(old)?;
        self.keep_folder_of(old)?;
        Ok(None)
    }

    /// An upload is over, one way or the other.
    pub(crate) fn gone_with(&mut self, key: &str) -> Result<(), Stop> {
        self.known.went(key)?;
        self.going.remove(key);
        Ok(())
    }

    fn gave(
        &mut self,
        job: &Job,
        entry: Entry,
        revision: i64,
        sha256: String,
        stale: bool,
    ) -> Result<(), Stop> {
        let Job::Give {
            key,
            path,
            seen,
            to,
            ..
        } = job
        else {
            return Ok(());
        };
        let mut seen = *seen;
        if stale {
            // Drive has the bytes this file had before, so what it has now is still to go.
            seen.modified = 0;
        }
        self.later.remove(key);
        self.all.insert(entry.id.clone(), entry.clone());
        match to {
            To::File(id) => {
                let Some(known) = self.known.entries().get(id) else {
                    return Ok(());
                };
                let known = Agreed {
                    revision,
                    sha256,
                    seen,
                    ..known.clone()
                };
                self.agreed(known)
            }
            To::New { folder, name } => {
                let bytes = (revision, sha256);
                let agreed = Agreed {
                    // The name it was sent with. Where it has another one by now, that is still to be brought here.
                    name: name.clone(),
                    numbered: false,
                    ..self.agreement(&entry, folder, path, bytes, seen, false)
                };
                self.agreed(agreed)?;
                self.gone_with(key)
            }
        }
    }
}

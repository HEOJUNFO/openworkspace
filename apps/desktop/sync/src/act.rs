//! What a plan says is done here, one act at a time. Each looks once more right before it changes something: between
//! the look at both sides and this moment anybody may have written. An act that finds something else does nothing, and
//! the next plan knows more.

use crate::{
    carry::{Job, Meets, Outcome, There, sha256_of},
    engine::{Engine, Later, Stop, hashed},
    files::{Kind, Seen},
    known::{self, Agreed, Coming, Placing, TOP, What},
    link::DocumentLink,
    names::{self, HOLD},
    plan::{Act, lacks_ending, name_here, name_there},
    remote::{Entry, Id, MINE, Sort, To},
    report::{Trouble, Why},
    settle::aside,
    tree::{Found, Inner, Nodes, on_disk, split, within},
};
use ows_client::CallError;
use std::{io, path::PathBuf};

/// What an act leaves behind for the rest of its plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// The rest of the plan holds.
    On,
    /// The rest holds, and another plan can do more.
    Again,
    /// Paths of this plan are no longer where they were.
    Anew,
    /// It did not go, and is tried again later.
    Waits,
}

/// Why something did not go, from what the system said.
pub(crate) fn why_here(error: &io::Error) -> Why {
    // Another program has the file open: how Windows says it.
    if cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33)) {
        return Why::InUse;
    }
    match error.kind() {
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => Why::Denied,
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Why::DiskFull,
        io::ErrorKind::InvalidFilename => Why::TooLong,
        io::ErrorKind::ResourceBusy | io::ErrorKind::ExecutableFileBusy => Why::InUse,
        _ => Why::System(error.to_string()),
    }
}

impl Engine {
    pub(crate) fn act(&mut self, act: Act, nodes: &Nodes, found: &Found) -> Result<Next, Stop> {
        let node = |id: &str| found.node_of.get(id).map(|at| &nodes.all[*at]);
        let key = match &act {
            Act::Touched { id }
            | Act::AgreeFolder { id, .. }
            | Act::AgreeShift { id, .. }
            | Act::Forget { id }
            | Act::MakeFolderHere { id, .. }
            | Act::ShiftThere { id }
            | Act::ShiftHere { id, .. }
            | Act::ReadOnly { id, .. }
            | Act::StepAside { id }
            | Act::Take { id, .. }
            | Act::Meet { id, .. }
            | Act::Give { id }
            | Act::TrashHere { id, .. }
            | Act::TrashThere { id, .. }
            | Act::RemoveProtected { id } => id.clone(),
            Act::MakeFolderThere { node, .. }
            | Act::Examine { node }
            | Act::GiveNew { node, .. } => nodes.all[*node].path.clone(),
        };
        let lines_up = matches!(
            act,
            Act::Examine { .. }
                | Act::Take { .. }
                | Act::Meet { .. }
                | Act::Give { .. }
                | Act::GiveNew { .. }
        );
        let next = match act {
            Act::Touched { id } => {
                let mut entry = self.known.entries()[&id].clone();
                entry.seen = node(&id).expect("it was seen here").seen;
                self.agree(entry)?;
                Next::On
            }
            Act::AgreeFolder { id, node } => {
                let node = &nodes.all[node];
                let Some(parent) = found.parent(node) else {
                    return Ok(Next::On);
                };
                self.agree_folder(&id, parent, &node.name, node.seen)?;
                Next::Again
            }
            Act::AgreeShift { id, numbered } => {
                let node = node(&id).expect("it was seen here");
                let (Some(parent), Some(there)) = (found.parent(node), self.entry(&id)) else {
                    return Ok(Next::On);
                };
                let mut entry = self.known.entries()[&id].clone();
                entry.parent = parent.to_owned();
                (entry.name, entry.here) = (there.name, node.name.clone());
                entry.numbered = numbered;
                self.agree(entry)?;
                Next::Again
            }
            Act::Forget { id } => {
                self.known.forget(&[id])?;
                Next::Again
            }
            Act::MakeFolderHere { id, name } => {
                self.make_folder_here(&id, &name, |id| node(id).map(|n| n.path.clone()))?
            }
            Act::MakeFolderThere { node, parent } => {
                self.make_folder_there(&nodes.all[node], &parent)?
            }
            Act::ShiftThere { id } => {
                let node = node(&id).expect("it was seen here");
                let Some(parent) = found.parent(node) else {
                    return Ok(Next::On);
                };
                self.shift_there(&id, &node.name, &node.path, parent)?
            }
            Act::ShiftHere { id, name, numbered } => {
                let from = node(&id).expect("it was seen here");
                let Some(parent) = self.parent_there(&id) else {
                    return Ok(Next::On);
                };
                let folder = match (parent.as_str(), node(&parent)) {
                    (TOP, _) => String::new(),
                    (_, Some(folder)) => folder.path.clone(),
                    (_, None) => return Ok(Next::On),
                };
                let to = within(&folder, &name);
                self.shift_here(&id, &from.path, &from.seen, to, parent, numbered)?
            }
            Act::ReadOnly { id, read_only } => {
                let node = node(&id).expect("it was seen here");
                let path = on_disk(&self.root, &node.path);
                if self.files.look(&path).ok() != Some(node.seen) {
                    self.touched(&node.path);
                    return Ok(Next::Again);
                }
                if let Err(error) = self.files.set_read_only(&path, read_only) {
                    self.wait(
                        &id,
                        &node.path,
                        Some(&id),
                        why_here(&error),
                        Some(node.seen),
                    );
                    return Ok(Next::Waits);
                }
                let mut entry = self.known.entries()[&id].clone();
                entry.seen = self.still(&path, &entry.seen).unwrap_or(entry.seen);
                entry.read_only = read_only;
                self.agree(entry)?;
                self.touched(&node.path);
                Next::Again
            }
            Act::StepAside { id } => {
                let node = node(&id).expect("it was seen here");
                self.known.forget(&[id])?;
                self.step_aside(&node.path, What::CopyOfReadOnly)?;
                Next::Again
            }
            Act::Examine { node } => {
                let node = &nodes.all[node];
                self.line_up(Job::Examine {
                    path: node.path.clone(),
                    seen: node.seen,
                });
                Next::On
            }
            Act::Take { id, name } => {
                let Some(parent) = self.parent_there(&id) else {
                    return Ok(Next::On);
                };
                let there = node(&id).map(|node| (node.path.clone(), node.seen));
                let to = match (&there, node(&parent)) {
                    (Some((path, _)), _) => path.clone(),
                    (None, Some(folder)) => within(&folder.path, &name),
                    (None, None) => return Ok(Next::On),
                };
                let there = there.map(|(_, seen)| There { seen, meets: None });
                self.take(&id, to, there)?
            }
            Act::Meet { id, node } => {
                let node = &nodes.all[node];
                let hash = self.hashes.get(&hashed(&node.path, &node.seen)).cloned();
                let Some(hash) = hash else {
                    return Ok(Next::Again);
                };
                let agreed = self.known.entries().get(&id);
                let there = There {
                    seen: node.seen,
                    meets: Some(Meets {
                        here: hash,
                        agreed: agreed.map(|entry| entry.sha256.clone()),
                    }),
                };
                self.take(&id, node.path.clone(), Some(there))?
            }
            Act::Give { id } => {
                let node = node(&id).expect("it was seen here");
                let agreed = self.known.entries()[&id].revision;
                self.give(
                    &id,
                    &node.path,
                    node.seen,
                    To::File(id.clone()),
                    Some(agreed),
                )
            }
            Act::GiveNew { node, parent } => {
                let node = &nodes.all[node];
                let name = names::composed(names::decode(&node.name).trim());
                if name.is_empty() {
                    self.wait(&node.path, &node.path, None, Why::NoName, Some(node.seen));
                    return Ok(Next::Waits);
                }
                let to = To::New {
                    folder: parent,
                    name,
                };
                self.give(&node.path, &node.path, node.seen, to, None)
            }
            Act::TrashHere { id, .. } => {
                let at = found.node_of[&id];
                let node = &nodes.all[at];
                if !self.as_it_was(at, nodes) {
                    self.touched(&node.path);
                    return Ok(Next::Again);
                }
                self.known.leaves(&id)?;
                let path = on_disk(&self.root, &node.path);
                let gone = self.files.trash(&path);
                if let Err(error) = gone.and_then(|()| self.keep_folder_of(&path)) {
                    self.touched(&node.path);
                    self.wait(
                        &id,
                        &node.path,
                        Some(&id),
                        why_here(&error),
                        Some(node.seen),
                    );
                    return Ok(Next::Waits);
                }
                let place = self.known.entries()[&id].parent == TOP && self.places.contains(&id);
                self.known.forget(std::slice::from_ref(&id))?;
                self.touched(&node.path);
                let what = if place {
                    What::PlaceGone
                } else {
                    What::TrashedHere
                };
                self.note(what, &node.path)?;
                Next::Anew
            }
            Act::TrashThere { id, with, .. } => self.trash_there(&id, &with, nodes)?,
            Act::RemoveProtected { id } => {
                let node = node(&id).expect("it was seen here");
                self.remove_protected(&id, &node.path, node.seen)?
            }
        };
        if next != Next::Waits && !lines_up {
            self.later.remove(&key);
        }
        Ok(next)
    }

    /// Tries something again later, and tells the person why.
    pub(crate) fn wait(
        &mut self,
        key: &str,
        path: &str,
        id: Option<&str>,
        why: Why,
        here: Option<Seen>,
    ) {
        let tries = self.later.get(key).map_or(0, |later| later.tries);
        // Five seconds at first, and ten minutes at most.
        let wait = (5_000i64 << tries.min(10)).min(600_000);
        let later = Later {
            until: self.now() + wait,
            tries: tries + 1,
            trouble: Trouble {
                path: path.to_owned(),
                id: id.map(Into::into),
                why,
            },
            here,
            there: self.all.get(key).cloned(),
        };
        self.later.insert(key.to_owned(), later);
    }

    /// The names in the folder an entry is in are on the disk when this returns. Asked before both agree on what was
    /// done there: what a power cut takes back would look like the person's doing.
    pub(crate) fn keep_folder_of(&self, path: &std::path::Path) -> io::Result<()> {
        self.files.keep_names(path.parent().unwrap_or(&self.root))
    }

    /// An entry of Drive, the top of the person's own one included.
    pub(crate) fn entry(&self, id: &str) -> Option<Entry> {
        if id == MINE {
            Some(crate::view::mine(&self.my_files))
        } else {
            self.all.get(id).cloned()
        }
    }
    /// The folder an entry is in, seen from the synced folder.
    pub(crate) fn parent_there(&self, id: &str) -> Option<Id> {
        if self.places.iter().any(|place| place == id) {
            return Some(TOP.to_owned());
        }
        self.all.get(id)?.parent.clone()
    }

    /// Where a folder both agreed on is, if what is there is still that folder: where it was at the last look, or
    /// where the engine has brought it since.
    pub(crate) fn folder_here(&self, id: &str) -> Option<Inner> {
        if id == TOP {
            return Some(Inner::new());
        }
        let entry = self.known.entries().get(id)?;
        let is_it = |path: &Inner| {
            let seen = self.files.look(&on_disk(&self.root, path));
            seen.is_ok_and(|seen| seen.kind == Kind::Folder && seen.identity == entry.seen.identity)
        };
        let last = self.folders.get(id).filter(|path| is_it(path));
        last.cloned().or_else(|| {
            let path = within(&self.folder_here(&entry.parent)?, &entry.here);
            is_it(&path).then_some(path)
        })
    }

    /// What the system says now about a file the engine itself renamed or dressed, if that is all that happened to
    /// it. Nothing where somebody wrote at the same moment.
    pub(crate) fn still(&self, path: &std::path::Path, before: &Seen) -> Option<Seen> {
        let now = self.files.look(path).ok()?;
        let bytes = |seen: &Seen| (seen.kind, seen.size, seen.modified, seen.identity);
        (bytes(&now) == bytes(before)).then_some(now)
    }

    /// Whether an entry, and for a folder everything in it, is as it was when the plan was made.
    fn as_it_was(&self, at: usize, nodes: &Nodes) -> bool {
        let mut waiting = vec![at];
        while let Some(at) = waiting.pop() {
            let node = &nodes.all[at];
            let path = on_disk(&self.root, &node.path);
            if node.seen.kind != Kind::Folder {
                if self.files.look(&path).ok() != Some(node.seen) {
                    return false;
                }
                continue;
            }
            let Ok(now) = self.files.list(&path) else {
                return false;
            };
            let then = nodes.of(Some(at));
            let known = |name: &std::ffi::OsStr, seen: &Seen| {
                then.iter().any(|at| {
                    let node = &nodes.all[*at];
                    // What a folder says about itself changes with everything in it, which is looked at itself.
                    let same =
                        node.seen.kind == Kind::Folder && seen.identity == node.seen.identity;
                    name == node.name.as_str() && (same || node.over || *seen == node.seen)
                })
            };
            if now.len() != then.len() || !now.iter().all(|(name, seen)| known(name, seen)) {
                return false;
            }
            let folders = then.iter().copied();
            waiting.extend(folders.filter(|at| {
                let node = &nodes.all[*at];
                node.seen.kind == Kind::Folder && !node.over
            }));
        }
        true
    }

    fn agree_folder(&mut self, id: &str, parent: &str, here: &str, seen: Seen) -> Result<(), Stop> {
        let Some(there) = self.entry(id) else {
            return Ok(());
        };
        self.agree(Agreed {
            id: id.to_owned(),
            parent: parent.to_owned(),
            sort: known::Kind::Folder,
            numbered: self.is_numbered(&there, here),
            name: there.name,
            here: here.to_owned(),
            revision: 0,
            sha256: String::new(),
            seen,
            read_only: false,
        })
    }

    fn make_folder_here(
        &mut self,
        id: &str,
        name: &str,
        path_of: impl Fn(&str) -> Option<Inner>,
    ) -> Result<Next, Stop> {
        let Some(parent) = self.parent_there(id) else {
            return Ok(Next::On);
        };
        let above = if parent == TOP {
            Some(Inner::new())
        } else {
            path_of(&parent)
        };
        let Some(above) = above else {
            return Ok(Next::On);
        };
        let inner = within(&above, name);
        let path = on_disk(&self.root, &inner);
        self.touched(&inner);
        let made = self.files.make_folder(&path).and_then(|()| {
            self.keep_folder_of(&path)?;
            self.files.look(&path)
        });
        match made {
            Ok(seen) => {
                self.agree_folder(id, &parent, name, seen)?;
                Ok(Next::Again)
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(Next::Again),
            Err(error) => {
                self.wait(id, &inner, Some(id), why_here(&error), None);
                Ok(Next::Waits)
            }
        }
    }

    fn make_folder_there(&mut self, node: &crate::tree::Node, parent: &str) -> Result<Next, Stop> {
        let name = names::composed(names::decode(&node.name).trim());
        if name.is_empty() {
            self.wait(&node.path, &node.path, None, Why::NoName, Some(node.seen));
            return Ok(Next::Waits);
        }
        match self.remote.make_folder(parent, &name) {
            Ok(entry) => {
                let id = entry.id.clone();
                self.all.insert(id.clone(), entry);
                self.agree_folder(&id, parent, &node.name, node.seen)?;
                let mut entry = self.known.entries()[&id].clone();
                // The name it has here is the person's, however Drive writes it.
                (entry.name, entry.numbered) = (name, false);
                self.agree(entry)?;
                Ok(Next::Again)
            }
            Err(error) => {
                let why = self.refused(error)?;
                // What the folder it goes to is now may say more.
                self.changed_there(Some(parent));
                self.wait(&node.path, &node.path, None, why, Some(node.seen));
                Ok(Next::Waits)
            }
        }
    }

    fn shift_there(
        &mut self,
        id: &str,
        here: &str,
        path: &str,
        parent: &str,
    ) -> Result<Next, Stop> {
        let (Some(there), Some(entry)) = (self.entry(id), self.known.entries().get(id)) else {
            return Ok(Next::On);
        };
        let mut entry = entry.clone();
        let name = (here != entry.here).then(|| name_there(here, &there));
        let folder = (parent != entry.parent).then_some(parent);
        if name.as_deref() == Some("") {
            self.not_shifted.insert(id.to_owned());
            return Ok(Next::Again);
        }
        match self.remote.shift(id, name.as_deref(), folder) {
            Ok(now) => {
                entry.name = now.name.clone();
                entry.here = here.to_owned();
                entry.parent = parent.to_owned();
                entry.numbered = lacks_ending(here, &now);
                self.all.insert(id.to_owned(), now);
                self.agree(entry)?;
                Ok(Next::Again)
            }
            Err(error) => {
                let passes = error.passes();
                let why = self.refused(error)?;
                self.changed_there(Some(id));
                if passes || why == Why::Locked {
                    self.wait(id, path, Some(id), why, None);
                    return Ok(Next::Waits);
                }
                // It goes back to where it is in Drive.
                self.not_shifted.insert(id.to_owned());
                self.note(What::PutBack, path)?;
                Ok(Next::Again)
            }
        }
    }

    fn shift_here(
        &mut self,
        id: &str,
        from: &str,
        seen: &Seen,
        to: Inner,
        parent: Id,
        numbered: bool,
    ) -> Result<Next, Stop> {
        let (old, new) = (on_disk(&self.root, from), on_disk(&self.root, &to));
        self.touched(from);
        self.touched(&to);
        let before = self.files.look(&old).ok();
        if before.is_none_or(|before| before.identity != seen.identity) {
            return Ok(Next::Again);
        }
        let moved = self.files.place(&old, &new).and_then(|()| {
            self.keep_folder_of(&new)?;
            self.keep_folder_of(&old)
        });
        match moved {
            Ok(()) => {
                let Some(there) = self.entry(id) else {
                    return Ok(Next::Anew);
                };
                let mut entry = self.known.entries()[id].clone();
                entry.seen = self.still(&new, &entry.seen).unwrap_or(entry.seen);
                (entry.name, entry.here) = (there.name, split(&to).1.to_owned());
                (entry.parent, entry.numbered) = (parent, numbered);
                self.agree(entry)?;
                Ok(Next::Anew)
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(Next::Again),
            Err(error) => {
                self.wait(id, from, Some(id), why_here(&error), None);
                Ok(Next::Waits)
            }
        }
    }

    /// Gives a changed file another name, so that Drive's version can have its place.
    pub(crate) fn step_aside(&mut self, path: &str, what: What) -> Result<(), Stop> {
        self.touched(path);
        self.copy_beside(&on_disk(&self.root, path), path, what)
    }

    /// The name under which a file waits until it is whole. An id comes from outside and is no name.
    pub(crate) fn waits_as(id: &str) -> String {
        format!("{}.part", &sha256_of(id.as_bytes())[..32])
    }

    fn take(&mut self, id: &str, to: Inner, there: Option<There>) -> Result<Next, Stop> {
        let Some(entry) = self.all.get(id).cloned() else {
            return Ok(Next::On);
        };
        if there.is_some() && self.is_open(&to) {
            let here = there.map(|there| there.seen);
            self.wait(id, &to, Some(id), Why::InUse, here);
            return Ok(Next::Waits);
        }
        let name = Self::waits_as(id);
        let coming = self.known.coming(id)?;
        let go_on = coming.is_some_and(|coming| coming.revision == entry.revision);
        let read_only = !entry.rights.edit;
        let Sort::Document(kind) = &entry.sort else {
            self.line_up(Job::Take {
                entry,
                name,
                go_on,
                to,
                there,
                read_only,
            });
            return Ok(Next::On);
        };

        // A document's link is written here, without asking anyone.
        let link = DocumentLink::new(&self.remote.address(), id, kind);
        let bytes = link.write();
        let sha256 = sha256_of(&bytes);
        let own = there
            .as_ref()
            .is_some_and(|there| there.meets.is_some() && self.reads_as(&to, &link));
        let job = |entry: Entry| Job::Take {
            entry,
            name: name.clone(),
            go_on: false,
            to,
            there,
            read_only: false,
        };
        if own {
            let job = job(entry);
            let sha256 = job.here().unwrap_or(&sha256).to_owned();
            self.settle(Outcome::Equal {
                job,
                revision: 0,
                sha256,
            })?;
            return Ok(Next::Again);
        }
        let waits = self.carrier.hold(&name);
        self.known.comes(&known::Coming {
            id: id.to_owned(),
            revision: 0,
            name: name.clone(),
            placing: None,
        })?;
        let written = match self.files.remove(&waits) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => self.files.write(&waits, false).and_then(|mut file| {
                file.write_all(&bytes)?;
                file.keep()
            }),
        };
        let written =
            written.and_then(|()| self.files.dress(&waits, entry.modified_ms, false, None));
        let job = job(entry);
        match written {
            Ok(()) => {
                self.settle(Outcome::Took {
                    job,
                    revision: 0,
                    sha256,
                })?;
                Ok(Next::Again)
            }
            Err(error) => {
                self.settle(Outcome::Failed {
                    job,
                    why: error.into(),
                })?;
                Ok(Next::Waits)
            }
        }
    }
    fn reads_as(&self, path: &str, link: &DocumentLink) -> bool {
        let mut bytes = vec![];
        let read = self.files.read(&on_disk(&self.root, path));
        read.and_then(|mut file| io::Read::read_to_end(&mut file, &mut bytes))
            .is_ok()
            && DocumentLink::read(&bytes)
                .is_some_and(|there| there.file == link.file && there.address == link.address)
    }

    /// Whether Office or LibreOffice says that it has a document open.
    pub(crate) fn is_open(&self, path: &str) -> bool {
        let (folder, name) = split(path);
        let marks = names::open_marks(name).into_iter();
        marks
            .map(|mark| on_disk(&self.root, &within(folder, &mark)))
            .any(|mark| self.files.look(&mark).is_ok())
    }

    fn give(&mut self, key: &str, path: &str, seen: Seen, to: To, agreed: Option<i64>) -> Next {
        let id = agreed.is_some().then_some(key);
        if self.largest.is_some_and(|largest| seen.size > largest) {
            self.wait(key, path, id, Why::TooLarge(self.largest), Some(seen));
            return Next::Waits;
        }
        let sha256 = self.hashes.get(&hashed(path, &seen)).cloned();
        self.line_up(Job::Give {
            key: key.to_owned(),
            path: path.to_owned(),
            seen,
            sha256,
            to,
            agreed,
            going: self.going.get(key).cloned(),
            begun: false,
        });
        Next::On
    }

    /// Takes a file away whose bytes Drive has, and that may be on no disk. So not to the trash. It steps out of the
    /// folder first, so that what somebody writes in the last moment is not removed with it.
    fn remove_protected(&mut self, id: &str, path: &str, seen: Seen) -> Result<Next, Stop> {
        let target = on_disk(&self.root, path);
        self.touched(path);
        if self.files.look(&target).ok() != Some(seen) {
            return Ok(Next::Again);
        }
        let entry = self.known.entries()[id].clone();
        let name = Self::waits_as(id);
        let old = self.carrier.hold(&aside(&name));
        // As if the same bytes came again: after a break they go back, and are removed once more.
        self.known.comes(&Coming {
            id: id.to_owned(),
            revision: entry.revision,
            name,
            placing: Some(Placing {
                before: Some(entry.sha256.clone()),
                entry,
                to: path.to_owned(),
            }),
        })?;
        if let Err(error) = self.files.place(&target, &old) {
            self.mended = false;
            self.wait(id, path, Some(id), why_here(&error), Some(seen));
            return Ok(Next::Waits);
        }
        let removed = self.keep_folder_of(&target).and_then(|()| {
            if self.still(&old, &seen).is_none() {
                return Ok(false);
            }
            self.files.remove(&old)?;
            self.keep_folder_of(&old)?;
            Ok(true)
        });
        match removed {
            Ok(true) => {}
            Ok(false) => self.recover(&old, path, What::Conflict)?,
            Err(error) => {
                self.mended = false;
                self.wait(id, path, Some(id), why_here(&error), None);
                return Ok(Next::Waits);
            }
        }
        self.known.forget(&[id.to_owned()])?;
        // The beginning of a version that was on its way goes too.
        let _ = self.files.remove(&self.carrier.hold(&Self::waits_as(id)));
        self.known.came(id)?;
        self.note(What::RemovedProtected, path)?;
        Ok(Next::Again)
    }

    fn trash_there(&mut self, id: &str, with: &[Id], nodes: &Nodes) -> Result<Next, Stop> {
        // Programs take a file away for a moment. Here it has to be gone still. Something else that had its name
        // already when the plan was made is another entry.
        let system = self.files.system();
        let others = nodes.all.iter().map(|node| names::key(&node.path, system));
        let others: std::collections::HashSet<String> = others.collect();
        for id in with {
            let entry = &self.known.entries()[id];
            let Some(folder) = self.folder_here(&entry.parent) else {
                continue;
            };
            let path = within(&folder, &entry.here);
            if !others.contains(&names::key(&path, system))
                && self.files.look(&on_disk(&self.root, &path)).is_ok()
            {
                self.touched(&path);
                return Ok(Next::Again);
            }
        }
        // What is moved to Drive's trash is what this computer knew, and nothing that anybody added since.
        if with.len() > 1 || self.known.entries()[id].sort == known::Kind::Folder {
            let entries = self.remote.list().map_err(|error| self.broken(error))?;
            let now: std::collections::HashMap<_, _> = entries
                .into_iter()
                .map(|entry| (entry.id.clone(), entry))
                .collect();
            if now != self.all {
                self.all = now;
                return Ok(Next::Again);
            }
        } else {
            let now = self.remote.one(id).map_err(|error| self.broken(error))?;
            if now.as_ref() != self.all.get(id) {
                self.changed_there(Some(id));
                return Ok(Next::Again);
            }
        }
        let path = self.known.entries()[id].here.clone();
        match self.remote.trash(id) {
            Ok(()) => {
                self.known.forget(&[id.to_owned()])?;
                if let Some(entry) = self.all.get_mut(id) {
                    entry.trashed = true;
                }
                self.note(What::TrashedThere, &path)?;
                Ok(Next::Anew)
            }
            Err(error) => {
                let passes = error.passes();
                let why = self.refused(error)?;
                self.changed_there(Some(id));
                if passes || why == Why::Locked {
                    self.wait(id, &path, Some(id), why, None);
                    return Ok(Next::Waits);
                }
                // Drive keeps it, so it comes here again.
                self.known.forget(&[id.to_owned()])?;
                self.note(What::PutBack, &path)?;
                Ok(Next::Again)
            }
        }
    }

    /// Why Drive refused something, or the end of this step where it cannot be asked at all.
    pub(crate) fn refused(&mut self, error: CallError) -> Result<Why, Stop> {
        let CallError::Refused(refused) = error else {
            return Err(self.broken(error));
        };
        let reason = refused.detail["reason"].as_str().unwrap_or_default();
        Ok(if refused.status == 413 || reason == "too_large" {
            let limit = refused.detail["limit"].as_u64();
            self.largest = limit.or(self.largest);
            Why::TooLarge(limit)
        } else if refused.status == 507 || reason == "STORAGE_QUOTA_EXCEEDED" {
            Why::StorageFull
        } else if refused.status == 423 {
            Why::Locked
        } else {
            Why::Refused(refused.message)
        })
    }

    pub(crate) fn hold_folder(&self) -> PathBuf {
        self.root.join(HOLD)
    }
    /// Whether an entry's file has another name here than the one its name in Drive stands for.
    pub(crate) fn is_numbered(&self, entry: &Entry, here: &str) -> bool {
        name_here(entry, self.files.system()) != here
    }
}

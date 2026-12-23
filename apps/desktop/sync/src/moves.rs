//! Names, folders and what goes away, on both sides. Nothing here carries bytes.

use crate::{
    act::{Next, why_here},
    engine::{Engine, Stop},
    files::Seen,
    known::{self, Agreed, Coming, Placing, TOP, What},
    names,
    plan::{lacks_ending, name_there},
    remote::Id,
    report::Why,
    settle::aside,
    tree::{Inner, Node, Nodes, on_disk, split, within},
};
use std::io;

impl Engine {
    pub(crate) fn agree_folder(
        &mut self,
        id: &str,
        parent: &str,
        here: &str,
        seen: Seen,
    ) -> Result<(), Stop> {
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

    pub(crate) fn make_folder_here(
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

    pub(crate) fn make_folder_there(&mut self, node: &Node, parent: &str) -> Result<Next, Stop> {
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

    pub(crate) fn shift_there(
        &mut self,
        id: &str,
        node: &Node,
        parent: &str,
    ) -> Result<Next, Stop> {
        let (here, path) = (node.name.as_str(), node.path.as_str());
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
                if name.is_some() {
                    entry.numbered = lacks_ending(here, &now);
                    (entry.name, entry.here) = (now.name.clone(), here.to_owned());
                }
                // Another name that somebody gave it in Drive just now is not what both agree on: it comes next.
                entry.parent = parent.to_owned();
                self.all.insert(id.to_owned(), now);
                self.agree(entry)?;
                Ok(Next::Again)
            }
            Err(error) => {
                let passes = error.passes();
                let why = self.refused(error)?;
                self.changed_there(Some(id));
                if passes || why == Why::Locked {
                    self.wait(id, path, Some(id), why, Some(node.seen));
                    return Ok(Next::Waits);
                }
                // It goes back to where it is in Drive.
                self.not_shifted.insert(id.to_owned());
                self.note(What::PutBack, path)?;
                Ok(Next::Again)
            }
        }
    }

    pub(crate) fn shift_here(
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
                self.wait(id, from, Some(id), why_here(&error), Some(*seen));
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
    /// Takes a file away whose bytes Drive has, and that may be on no disk. So not to the trash. It steps out of the
    /// folder first, so that what somebody writes in the last moment is not removed with it.
    pub(crate) fn remove_protected(
        &mut self,
        id: &str,
        path: &str,
        seen: Seen,
    ) -> Result<Next, Stop> {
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
            self.mend_at = Some(0);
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
                self.mend_at = Some(0);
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

    pub(crate) fn trash_there(
        &mut self,
        id: &str,
        with: &[Id],
        nodes: &Nodes,
    ) -> Result<Next, Stop> {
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
}

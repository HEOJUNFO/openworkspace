//! After a break: whose bytes are where. Before a file takes its place it is written down which bytes come, which
//! ones both agreed on before, and where it goes. With that, every file a break can leave is told from every other by
//! its bytes: Drive's are put in place or dropped, the ones agreed on before go back or are dropped, and anything
//! else is work nobody has seen, which is kept.

use crate::{
    act::why_here,
    carry::sha256_at,
    engine::{Engine, Stop},
    files::{Kind, Seen, is_absent},
    folder::MARK,
    known::{Agreed, Coming, What},
    names,
    remote::Id,
    settle::aside,
    tree::{on_disk, split, within},
};
use std::{collections::HashSet, io, path::Path};

/// Whether the folder that a file was to go to is gone, or its name is taken.
fn has_no_place(error: &io::Error) -> bool {
    is_absent(error) || error.kind() == io::ErrorKind::AlreadyExists
}

impl Engine {
    pub(crate) fn mend(&mut self) -> Result<(), Stop> {
        if let Some(id) = self.known.setting::<Id>("leaving")? {
            // It was on its way to the trash. Where it went, that was Drive's doing and no wish of the person's.
            let entry = self.known.entries().get(&id);
            let there = entry.is_some_and(|entry| {
                let folder = self.folder_here(&entry.parent);
                folder.is_some_and(|folder| {
                    let path = within(&folder, &entry.here);
                    self.files.look(&on_disk(&self.root, &path)).is_ok()
                })
            });
            if there {
                self.known.forget(&[])?;
            } else {
                self.known.forget(&[id])?;
            }
        }
        let mut named = HashSet::from([MARK.to_owned()]);
        for coming in self.known.comings()? {
            named.insert(coming.name.clone());
            if coming.placing.is_some() {
                named.insert(aside(&coming.name));
            }
            self.unmended.remove(&coming.id);
            self.mend_one(coming)?;
        }
        for (name, seen) in self.files.list(&self.hold_folder()).unwrap_or_default() {
            let name = name.to_string_lossy().into_owned();
            if named.contains(&name) || seen.kind != Kind::File {
                continue;
            }
            let path = self.carrier.hold(&name);
            if name.ends_with(".part") {
                let _ = self.files.remove(&path);
            } else {
                self.recover(&path, &name, What::Recovered)?;
            }
        }
        Ok(())
    }

    /// What the system says about a file and then the hash of its bytes, nothing where it is not there, and an error
    /// where that cannot be told. Whoever writes into it meanwhile makes the two differ, which shows later.
    fn bytes_at(&self, path: &Path) -> io::Result<Option<(Seen, String)>> {
        match self.files.look(path) {
            Err(error) if is_absent(&error) => Ok(None),
            Err(error) => Err(error),
            Ok(seen) if seen.kind != Kind::File => Ok(Some((seen, String::new()))),
            Ok(seen) => Ok(Some((seen, sha256_at(self.files.as_ref(), path)?))),
        }
    }

    /// The note stays, and everything is looked at once more in a while.
    fn mend_later(&mut self, id: &str, path: &str, error: &io::Error) {
        self.wait(id, path, Some(id), why_here(error), None);
        self.unmended.insert(id.to_owned());
        let until = self.later[id].until;
        self.mend_at = Some(self.mend_at.map_or(until, |at| at.min(until)));
    }

    fn mend_one(&mut self, coming: Coming) -> Result<(), Stop> {
        let Some(placing) = &coming.placing else {
            return Ok(());
        };
        let target = on_disk(&self.root, &placing.to);
        let waits = self.carrier.hold(&coming.name);
        let old = self.carrier.hold(&aside(&coming.name));
        let read = || -> io::Result<_> {
            let there = self.bytes_at(&target)?;
            Ok((there, self.bytes_at(&old)?, self.bytes_at(&waits)?))
        };
        let (there, old_bytes, waiting) = match read() {
            Ok(read) => read,
            Err(error) => {
                // What it cannot read, it does not touch.
                self.mend_later(&coming.id, &placing.to, &error);
                return Ok(());
            }
        };
        let new = Some(&placing.entry.sha256);
        let arrived = there.as_ref().filter(|(_, hash)| Some(hash) == new);
        let mut empty = there.is_none();
        for (path, bytes) in [(&old, &old_bytes), (&waits, &waiting)] {
            let Some((_, hash)) = bytes else { continue };
            if Some(hash) == new {
                if arrived.is_some() || path == &old {
                    let _ = self.files.remove(path);
                }
            } else if Some(hash) == placing.before.as_ref() {
                // Drive has these, so they go where there is no place for them any more.
                match empty.then(|| self.files.place(path, &target)) {
                    Some(Ok(())) => empty = false,
                    Some(Err(error)) if !has_no_place(&error) => {
                        self.mend_later(&coming.id, &placing.to, &error);
                        return Ok(());
                    }
                    _ => {
                        let _ = self.files.remove(path);
                    }
                }
            } else if empty && self.files.place(path, &target).is_ok() {
                empty = false;
                self.note(What::Recovered, &placing.to)?;
            } else {
                self.recover(path, &placing.to, What::Conflict)?;
            }
        }
        // Only what is on the disk may be struck from the notes: the next break may be the power's.
        let kept = [&target, &old].map(|path| self.keep_folder_of(path));
        if let Some(error) = kept
            .into_iter()
            .filter_map(Result::err)
            .find(|error| !is_absent(error))
        {
            self.mend_later(&coming.id, &placing.to, &error);
            return Ok(());
        }
        if let Some((seen, _)) = arrived {
            let entry = Agreed {
                seen: *seen,
                ..placing.entry.clone()
            };
            return Ok(self.known.agree_on_bytes(entry)?);
        }
        self.known.comes(&Coming {
            placing: None,
            ..coming
        })?;
        Ok(())
    }

    /// Puts a file with work nobody else has beside `to`, in the nearest folder that is there. Where that does not
    /// go, it stays where it is and is found again at the next start.
    pub(crate) fn recover(&mut self, from: &Path, to: &str, what: What) -> Result<(), Stop> {
        let (mut folder, name) = split(to);
        while !folder.is_empty() && self.files.look(&on_disk(&self.root, folder)).is_err() {
            folder = split(folder).0;
        }
        let beside = within(folder, name);
        self.copy_beside(from, &beside, what)
    }

    /// Gives the file at `from` a name beside `to` that says it is a copy. Whatever has that name stays.
    pub(crate) fn copy_beside(&mut self, from: &Path, to: &str, what: What) -> Result<(), Stop> {
        let (folder, name) = split(to);
        let words = match what {
            What::CopyOfReadOnly => &self.words.copy,
            _ => &self.words.conflict,
        };
        let now = jiff::Timestamp::from_millisecond(self.now()).unwrap_or_default();
        let now = now.to_zoned_datetime(jiff::tz::TimeZone::system());
        let words = words.replace("{date}", &now.strftime("%Y-%m-%d").to_string());
        // A person's name may have letters in it that a file's cannot.
        let words = words.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ");
        let mut number = 1;
        loop {
            let more = match number {
                1 => String::new(),
                number => format!(" ({number})"),
            };
            let copy = names::with(name, &format!("{words}{more}"), false, self.files.system());
            let copy = within(folder, &copy);
            let path = on_disk(&self.root, &copy);
            match self.files.place(from, &path) {
                Ok(()) => {
                    self.touched(&copy);
                    // It may have been one that can only be read. It is the person's own now.
                    let _ = self.files.set_read_only(&path, false);
                    let _ = self.keep_folder_of(&path);
                    return Ok(self.note(what, &copy)?);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                // It stays where it is, and is met again.
                Err(_) => return Ok(()),
            }
        }
    }
}

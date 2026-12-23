//! After a break: whose bytes are where. Before a file takes its place it is written down which bytes come, which
//! ones both agreed on before, and where it goes. With that, every file a break can leave is told from every other by
//! its bytes: Drive's are put in place or dropped, the ones agreed on before go back or are dropped, and anything
//! else is work nobody has seen, which is kept.

use crate::{
    act::why_here,
    carry::{lock, sha256_at},
    engine::{Engine, MARK, Stop},
    files::Kind,
    known::{Agreed, Coming, What},
    names,
    remote::Id,
    settle::aside,
    tree::{on_disk, split, within},
};
use std::{collections::HashSet, io, path::Path};

impl Engine {
    pub(crate) fn mend(&mut self) -> Result<(), Stop> {
        if let Some(id) = self.known.setting::<Id>("leaving") {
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
            named.extend([coming.name.clone(), aside(&coming.name)]);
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
        let mut becoming = lock(&self.carrier.becoming);
        for (_, going) in self.going.iter().filter(|(_, going)| going.is_new()) {
            becoming.insert(going.sending.file.clone());
        }
        Ok(())
    }

    /// The hash of a file, nothing where it is not there, and an error where that cannot be told.
    fn bytes_at(&self, path: &Path) -> io::Result<Option<String>> {
        match self.files.look(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
            Ok(seen) if seen.kind != Kind::File => Ok(Some(String::new())),
            Ok(_) => sha256_at(self.files.as_ref(), path).map(Some),
        }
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
                let id = Some(coming.id.as_str());
                self.wait(&coming.id, &placing.to, id, why_here(&error), None);
                return Ok(());
            }
        };
        let new = Some(&placing.entry.sha256);
        let arrived = there.as_ref() == new;
        let mut empty = there.is_none();
        for (path, bytes) in [(&old, &old_bytes), (&waits, &waiting)] {
            let Some(hash) = bytes else { continue };
            if Some(hash) == new {
                if arrived || path == &old {
                    let _ = self.files.remove(path);
                }
            } else if Some(hash) == placing.before.as_ref() {
                if empty && self.files.place(path, &target).is_ok() {
                    empty = false;
                } else if !empty {
                    let _ = self.files.remove(path);
                }
            } else if empty && self.files.place(path, &target).is_ok() {
                empty = false;
                self.note(What::Recovered, &placing.to)?;
            } else {
                self.recover(path, &placing.to, What::Conflict)?;
            }
        }
        if arrived && let Ok(seen) = self.files.look(&target) {
            self.files
                .keep_names(target.parent().unwrap_or(&target))
                .ok();
            let entry = Agreed {
                seen,
                ..placing.entry.clone()
            };
            return self.agree(entry);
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
                    let _ = self.files.keep_names(path.parent().unwrap_or(&self.root));
                    return Ok(self.note(what, &copy)?);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                // It stays where it is, and is met again.
                Err(_) => return Ok(()),
            }
        }
    }
}

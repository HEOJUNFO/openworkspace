//! What both sides last agreed on, and what the engine was in the middle of. One SQLite file per account, in the
//! application's own folder and never in the synced one. Losing it loses nothing: both sides are then compared anew.
//!
//! What it holds is in memory too. A change is written first, so that memory never says more than the file does.

use crate::{
    files::Seen,
    remote::{Id, Sending, Sort},
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::HashMap, path::Path, sync::Arc};

pub type Fault = rusqlite::Error;
type Done<T = ()> = Result<T, Fault>;

/// The synced folder itself, as the parent of the folders of Drive that are kept in it.
pub const TOP: &str = "/";

/// An entry both sides agreed on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreed {
    pub id: Id,
    pub parent: Id,
    pub sort: Kind,
    /// Its name in Drive.
    pub name: String,
    /// Its name on this computer.
    pub here: String,
    /// The name here is not the one the name in Drive stands for, since that one was taken or too long. It gets that
    /// one when it can.
    pub numbered: bool,
    pub revision: i64,
    pub sha256: String,
    /// What the system said about the file when both agreed.
    pub seen: Seen,
    /// The file here was made one that can only be read, since the person may not change it in Drive.
    pub read_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Folder,
    File,
    Link,
}
impl From<&Sort> for Kind {
    fn from(sort: &Sort) -> Self {
        match sort {
            Sort::Folder => Self::Folder,
            Sort::File => Self::File,
            Sort::Document(_) => Self::Link,
        }
    }
}

/// A file that is on its way here, by its name in the folder where it waits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coming {
    pub id: Id,
    pub revision: i64,
    /// Its name while it arrives. While it takes its place, what was there is at the same name with `.old`.
    pub name: String,
    pub placing: Option<Placing>,
}
/// Written before a file takes its place, so that a start after a break in between knows whose bytes are where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placing {
    /// What both agree on once the new bytes are in place.
    pub entry: Agreed,
    /// The bytes that both agreed on before.
    pub before: Option<String>,
    /// Where it goes, from the synced folder on.
    pub to: String,
}

/// A file that is on its way to Drive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Going {
    /// The file's id in Drive, or where a new one goes.
    pub to: String,
    pub sha256: String,
    pub sending: Sending,
}
impl Going {
    /// It makes a file in Drive, instead of changing one.
    pub fn is_new(&self) -> bool {
        self.to.starts_with("new ")
    }
}

/// Something the person may want to know afterwards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Happened {
    pub at_ms: i64,
    pub what: What,
    /// The entry's name, or its path in the synced folder.
    pub name: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum What {
    /// Both sides changed it. The one from this computer is the copy with this name.
    Conflict,
    /// It could only be read in Drive. What was changed here is the copy with this name.
    CopyOfReadOnly,
    /// A version that someone else saved at the same moment was replaced by the one from this computer.
    Replaced,
    TrashedHere,
    TrashedThere,
    /// It became protected in Drive, so that it may not be on this computer.
    RemovedProtected,
    /// Found where a break had left it, and put back.
    Recovered,
    /// Drive refused to move or rename it as it was done here, so it was put back.
    PutBack,
    /// A folder of Drive that was kept here is gone from it, or no longer shared.
    PlaceGone,
}
impl What {
    /// Whether the name is one of a file on this computer.
    pub fn leaves_a_file(self) -> bool {
        matches!(
            self,
            Self::Conflict
                | Self::CopyOfReadOnly
                | Self::Replaced
                | Self::Recovered
                | Self::PutBack
        )
    }
}

/// Which synced folder it is, and whose.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub path: String,
    /// Written into the folder too: an empty mount point is not the disk that was there.
    pub mark: String,
}

const LAYOUT: i64 = 1;
const MOST_HAPPENED: i64 = 500;

/// Asked before every change is written: a test ends the engine here.
pub type Before = Arc<dyn Fn() -> bool + Send + Sync>;

pub struct Known {
    store: Connection,
    entries: HashMap<Id, Agreed>,
    before: Option<Before>,
}

impl Known {
    pub fn open(path: &Path) -> Done<Self> {
        let store = Connection::open(path)?;
        store.busy_timeout(std::time::Duration::from_secs(1))?;
        Self::prepare(store)
    }

    pub fn in_memory() -> Self {
        Self::prepare(Connection::open_in_memory().expect("memory is there")).expect("a new store")
    }

    /// Reads everything anew from the store, as a start does.
    pub fn again(self) -> Done<Self> {
        Self::prepare(self.store)
    }

    #[cfg(feature = "testing")]
    pub fn ending_at(mut self, before: Before) -> Self {
        self.before = Some(before);
        self
    }

    fn prepare(store: Connection) -> Done<Self> {
        // Two clients at once would each undo what the other does: the second cannot open it.
        store.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
        store.pragma_update(None, "journal_mode", "WAL")?;
        // Every change is on the disk before the next step: a file that took its place and is not known here would
        // look like the person's own change.
        store.pragma_update(None, "synchronous", "FULL")?;
        let layout: i64 = store.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if layout != LAYOUT {
            store.execute_batch(
                "DROP TABLE IF EXISTS entries; DROP TABLE IF EXISTS coming; DROP TABLE IF EXISTS going;",
            )?;
        }
        store.execute_batch(
            "CREATE TABLE IF NOT EXISTS entries (id TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS coming (id TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS going (id TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS settings (id TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS happened (number INTEGER PRIMARY KEY, value TEXT NOT NULL);",
        )?;
        store.pragma_update(None, "user_version", LAYOUT)?;
        let entries = rows::<Agreed>(&store, "entries")?
            .into_iter()
            .map(|entry| (entry.id.clone(), entry))
            .collect();
        Ok(Self {
            store,
            entries,
            before: None,
        })
    }

    fn write<T>(&mut self, act: impl FnOnce(&Transaction) -> Done<T>) -> Done<T> {
        if self.before.as_ref().is_some_and(|before| !before()) {
            return Err(Fault::ExecuteReturnedResults);
        }
        let change = self.store.transaction()?;
        let answer = act(&change)?;
        change.commit()?;
        Ok(answer)
    }

    pub fn entries(&self) -> &HashMap<Id, Agreed> {
        &self.entries
    }

    /// Both agree on where an entry is and what it is called.
    pub fn agree(&mut self, entry: Agreed) -> Done {
        self.write(|store| put(store, "entries", &entry.id, &entry))?;
        self.entries.insert(entry.id.clone(), entry);
        Ok(())
    }

    /// Both agree on an entry's bytes too. What brought them here or there is done with.
    pub fn agree_on_bytes(&mut self, entry: Agreed) -> Done {
        self.write(|store| {
            put(store, "entries", &entry.id, &entry)?;
            store.execute("DELETE FROM coming WHERE id = ?1", [&entry.id])?;
            store.execute("DELETE FROM going WHERE id = ?1", [&entry.id])
        })?;
        self.entries.insert(entry.id.clone(), entry);
        Ok(())
    }

    /// Both no longer agree on these entries, nor on what was in them.
    pub fn forget(&mut self, ids: &[Id]) -> Done {
        let mut within: HashMap<&str, Vec<&Id>> = HashMap::new();
        for entry in self.entries.values() {
            within.entry(&entry.parent).or_default().push(&entry.id);
        }
        let mut all: Vec<Id> = ids.to_vec();
        let mut at = 0;
        while at < all.len() {
            let more = within.get(all[at].as_str()).into_iter().flatten();
            let more: Vec<Id> = more.map(|id| (*id).clone()).collect();
            all.extend(more);
            at += 1;
        }
        self.write(|store| {
            for id in &all {
                store.execute("DELETE FROM entries WHERE id = ?1", [id])?;
            }
            store.execute("DELETE FROM settings WHERE id = 'leaving'", [])
        })?;
        for id in &all {
            self.entries.remove(id);
        }
        Ok(())
    }

    /// An entry is about to go to this computer's trash, because it is gone in Drive. After a break, that it is not
    /// here must not look like the person's own doing.
    pub fn leaves(&mut self, id: &str) -> Done {
        self.set("leaving", &id)
    }

    pub fn coming(&self, id: &str) -> Done<Option<Coming>> {
        one(&self.store, "coming", id)
    }
    pub fn comings(&self) -> Done<Vec<Coming>> {
        rows(&self.store, "coming")
    }
    pub fn comes(&mut self, coming: &Coming) -> Done {
        self.write(|store| put(store, "coming", &coming.id, coming))
    }
    pub fn came(&mut self, id: &str) -> Done {
        self.write(|store| store.execute("DELETE FROM coming WHERE id = ?1", [id]))
            .map(drop)
    }

    /// `key` is what the file is here: its id, or its path while it is new.
    pub fn goings(&self) -> Done<HashMap<String, Going>> {
        let mut asked = self.store.prepare("SELECT id, value FROM going")?;
        let read = |row: &rusqlite::Row| Ok((row.get(0)?, row.get::<_, String>(1)?));
        let mut all = HashMap::new();
        for row in asked.query_map([], read)? {
            let (key, text) = row?;
            all.extend(serde_json::from_str(&text).ok().map(|going| (key, going)));
        }
        Ok(all)
    }
    pub fn goes(&mut self, key: &str, going: &Going) -> Done {
        self.write(|store| put(store, "going", key, going))
    }
    pub fn went(&mut self, key: &str) -> Done {
        self.write(|store| store.execute("DELETE FROM going WHERE id = ?1", [key]))
            .map(drop)
    }

    pub fn setting<T: DeserializeOwned>(&self, name: &str) -> Done<Option<T>> {
        one(&self.store, "settings", name)
    }
    pub fn set(&mut self, name: &str, value: &impl Serialize) -> Done {
        self.write(|store| put(store, "settings", name, value))
    }

    pub fn happened(&mut self, happened: &Happened) -> Done {
        let text = serde_json::to_string(happened).expect("plain data");
        self.write(|store| {
            store.execute("INSERT INTO happened (value) VALUES (?1)", [text])?;
            store.execute(
                "DELETE FROM happened WHERE number <= (SELECT MAX(number) FROM happened) - ?1",
                [MOST_HAPPENED],
            )
        })
        .map(drop)
    }

    /// The newest first.
    pub fn history(&self, most: usize) -> Vec<Happened> {
        let read = || -> Done<Vec<Happened>> {
            let mut asked = self
                .store
                .prepare("SELECT value FROM happened ORDER BY number DESC LIMIT ?1")?;
            let texts = asked.query_map([most as i64], |row| row.get::<_, String>(0))?;
            Ok(texts
                .flatten()
                .filter_map(|text| serde_json::from_str(&text).ok())
                .collect())
        };
        read().unwrap_or_default()
    }

    /// Forgets the folder and everything about it.
    pub fn clear(&mut self) -> Done {
        self.write(|store| {
            store.execute_batch(
                "DELETE FROM entries; DELETE FROM coming; DELETE FROM going; DELETE FROM settings; DELETE FROM happened;",
            )
        })?;
        self.entries.clear();
        Ok(())
    }
}

fn put(store: &Connection, table: &str, id: &str, value: &impl Serialize) -> Done {
    let text = serde_json::to_string(value).expect("what is kept is plain data");
    store
        .execute(
            &format!("INSERT INTO {table} VALUES (?1, ?2) ON CONFLICT DO UPDATE SET value = excluded.value"),
            params![id, text],
        )
        .map(drop)
}

fn one<T: DeserializeOwned>(store: &Connection, table: &str, id: &str) -> Done<Option<T>> {
    let text: Option<String> = store
        .query_row(
            &format!("SELECT value FROM {table} WHERE id = ?1"),
            [id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
}

fn rows<T: DeserializeOwned>(store: &Connection, table: &str) -> Done<Vec<T>> {
    let mut asked = store.prepare(&format!("SELECT value FROM {table}"))?;
    let texts = asked.query_map([], |row| row.get::<_, String>(0))?;
    let mut all = vec![];
    for text in texts {
        // An entry that cannot be read is one both do not agree on: it is compared anew.
        all.extend(serde_json::from_str(&text?).ok());
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    pub fn entry(id: &str, parent: &str) -> Agreed {
        Agreed {
            id: id.into(),
            parent: parent.into(),
            sort: Kind::Folder,
            name: id.into(),
            here: id.into(),
            numbered: false,
            revision: 0,
            sha256: String::new(),
            seen: Seen {
                kind: files::Kind::Folder,
                size: 0,
                modified: 1,
                changed: 1,
                identity: None,
                read_only: false,
            },
            read_only: false,
        }
    }

    #[test]
    fn what_both_agreed_on_is_there_after_a_start() {
        let path = std::env::temp_dir().join(format!("ows-known-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut known = Known::open(&path).unwrap();
        for (id, parent) in [("a", TOP), ("b", "a"), ("c", "b"), ("d", TOP)] {
            known.agree(entry(id, parent)).unwrap();
        }
        known.set("paused", &true).unwrap();
        for number in 0..MOST_HAPPENED + 20 {
            let happened = Happened {
                at_ms: number,
                what: What::Conflict,
                name: "a".into(),
            };
            known.happened(&happened).unwrap();
        }
        drop(known);
        let mut known = Known::open(&path).unwrap();
        assert_eq!(known.entries().len(), 4);
        known.forget(&["a".into()]).unwrap();
        assert_eq!(known.entries().keys().collect::<Vec<_>>(), ["d"]);
        assert_eq!(known.setting("paused").unwrap(), Some(true));
        assert_eq!(known.history(1)[0].at_ms, MOST_HAPPENED + 19);
        assert_eq!(known.history(9999).len() as i64, MOST_HAPPENED);
        // What a break keeps from being written is not in memory either.
        let mut known = known.ending_at(Arc::new(|| false));
        assert!(known.agree(entry("e", TOP)).is_err());
        assert!(known.forget(&["d".into()]).is_err());
        assert_eq!(known.entries().keys().collect::<Vec<_>>(), ["d"]);
        drop(known);
        for ending in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ending}", path.display()));
        }
    }
}

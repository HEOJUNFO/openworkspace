//! What the client keeps on the computer (decision 0138, item 12): the last answers, so that a start and a break in the
//! network show something at once, and the person's choices on this computer. Answers are a cache and may be thrown
//! away at any time. Protected files are never written here.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

/// A layout of another version is thrown away, except the choices.
const VERSION: i64 = 1;
/// Answers nobody asked for in this time go.
const KEPT_MS: i64 = 60 * 24 * 60 * 60 * 1000;

/// A folder the system names for this program. A name that holds nothing or no whole path counts as none, as the systems
/// have it.
pub fn named_folder(name: &str) -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os(name)?);
    folder.is_absolute().then_some(folder)
}

#[derive(Clone)]
pub struct Store(Arc<Mutex<Connection>>);

impl Store {
    /// The client's folder on this system.
    pub fn folder() -> PathBuf {
        let base = if cfg!(target_os = "macos") {
            named_folder("HOME").map(|home| home.join("Library/Application Support"))
        } else if cfg!(windows) {
            named_folder("LOCALAPPDATA")
        } else {
            named_folder("XDG_DATA_HOME")
                .or_else(|| named_folder("HOME").map(|home| home.join(".local/share")))
        };
        base.unwrap_or_else(std::env::temp_dir)
            .join("Open Workspace")
    }

    /// Opens the store in a folder. A file that is damaged is set aside and begun anew: it holds nothing that is lost.
    pub fn open(folder: &Path) -> rusqlite::Result<Self> {
        let _ = std::fs::create_dir_all(folder);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700));
        }
        let path = folder.join("client.sqlite");
        Self::prepare(Connection::open(&path)?).or_else(|_| {
            let _ = std::fs::rename(&path, folder.join("client.damaged.sqlite"));
            Self::prepare(Connection::open(&path)?)
        })
    }

    /// One that ends with the client, for the tests and where the folder cannot be written.
    pub fn in_memory() -> Self {
        Self::prepare(Connection::open_in_memory().expect("memory is there"))
            .expect("a new store has its tables")
    }

    fn prepare(connection: Connection) -> rusqlite::Result<Self> {
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version != VERSION {
            connection.execute_batch("DROP TABLE IF EXISTS answers;")?;
        }
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS answers (account TEXT NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL, at INTEGER NOT NULL, PRIMARY KEY (account, name)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS choices (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;",
        )?;
        connection.pragma_update(None, "user_version", VERSION)?;
        connection.execute("DELETE FROM answers WHERE at < ?1", [now() - KEPT_MS])?;
        Ok(Self(Arc::new(Mutex::new(connection))))
    }

    fn with<T>(&self, run: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Option<T> {
        run(&self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()))
        .ok()
    }

    /// The last answer kept under a name for an account, where it can still be read.
    pub fn answer<T: DeserializeOwned>(&self, account: &str, name: &str) -> Option<T> {
        let text: String = self.with(|store| {
            store
                .query_row(
                    "SELECT value FROM answers WHERE account = ?1 AND name = ?2",
                    [account, name],
                    |row| row.get(0),
                )
                .optional()
        })??;
        serde_json::from_str(&text).ok()
    }

    pub fn keep(&self, account: &str, name: &str, value: &impl Serialize) {
        let Ok(text) = serde_json::to_string(value) else {
            return;
        };
        self.with(|store| {
            store.execute(
                "INSERT INTO answers VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO UPDATE SET value = excluded.value, at = excluded.at",
                params![account, name, text, now()],
            )
        });
    }

    /// Forgets everything kept for an account: signing out leaves nothing of it.
    pub fn forget(&self, account: &str) {
        self.with(|store| store.execute("DELETE FROM answers WHERE account = ?1", [account]));
    }

    /// What the person chose on this computer, such as the palette. It holds for every account.
    pub fn choice<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        let text: String = self.with(|store| {
            store
                .query_row("SELECT value FROM choices WHERE name = ?1", [name], |row| {
                    row.get(0)
                })
                .optional()
        })??;
        serde_json::from_str(&text).ok()
    }

    pub fn choose(&self, name: &str, value: &impl Serialize) {
        let text = serde_json::to_string(value).expect("a choice is plain data");
        self.with(|store| {
            store.execute(
                "INSERT INTO choices VALUES (?1, ?2) ON CONFLICT DO UPDATE SET value = excluded.value",
                [name, &text],
            )
        });
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_kept_per_account_and_choices_stay() {
        let folder = std::env::temp_dir().join(format!("ows-store-{}", crate::random::<6>()));
        let store = Store::open(&folder).unwrap();
        store.keep("a", "list", &vec![1, 2]);
        store.keep("b", "list", &vec![3]);
        store.choose("palette", &"slack.plum");
        drop(store);
        let store = Store::open(&folder).unwrap();
        assert_eq!(store.answer("a", "list"), Some(vec![1, 2]));
        store.forget("a");
        assert_eq!(store.answer::<Vec<i32>>("a", "list"), None);
        assert_eq!(store.answer("b", "list"), Some(vec![3]));
        assert_eq!(store.choice("palette"), Some("slack.plum".to_owned()));
        drop(store);

        for name in ["client.sqlite-wal", "client.sqlite-shm"] {
            let _ = std::fs::remove_file(folder.join(name));
        }
        std::fs::write(
            folder.join("client.sqlite"),
            "damaged beyond reading, by whatever it was",
        )
        .unwrap();
        let store = Store::open(&folder).unwrap();
        assert_eq!(store.answer::<Vec<i32>>("b", "list"), None);
        store.keep("b", "list", &vec![4]);
        assert_eq!(store.answer("b", "list"), Some(vec![4]));
        drop(store);
        std::fs::remove_dir_all(folder).unwrap();
    }
}

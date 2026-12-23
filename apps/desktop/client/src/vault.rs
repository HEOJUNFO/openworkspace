//! Where the session is between two starts: the system's keychain (Keychain on macOS, Credential Manager on Windows,
//! the Secret Service on Linux). A computer without one keeps nothing, and the person connects again at the next start.

use crate::Session;
use keyring::{Entry, Error};

const SERVICE: &str = "Open Workspace";
const ACCOUNT: &str = "session";

/// The keychain did not take or give the session. Its own message may name an entry, so it is not passed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unavailable;

fn entry() -> Result<Entry, Unavailable> {
    Entry::new(SERVICE, ACCOUNT).map_err(|_| Unavailable)
}

/// Where a session is kept. The application asks it; a test gives it a place of its own.
pub trait Vault: Send + Sync {
    fn keep(&self, session: &Session) -> Result<(), Unavailable>;
    fn kept(&self) -> Result<Option<Session>, Unavailable>;
    fn forget(&self) -> Result<(), Unavailable>;
}

/// The keychain of the system the client runs on.
pub struct Keychain;

impl Vault for Keychain {
    fn keep(&self, session: &Session) -> Result<(), Unavailable> {
        entry()?
            .set_password(&session.to_kept())
            .map_err(|_| Unavailable)
    }

    /// One this version cannot read is none.
    fn kept(&self) -> Result<Option<Session>, Unavailable> {
        match entry()?.get_password() {
            Ok(kept) => Ok(Session::from_kept(&kept)),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(Unavailable),
        }
    }

    fn forget(&self) -> Result<(), Unavailable> {
        match entry()?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(Unavailable),
        }
    }
}

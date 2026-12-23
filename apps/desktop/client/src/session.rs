//! The person's session at one workspace. The token is inside the cookie and leaves this crate only for the keychain.

use crate::Address;
use serde::{Deserialize, Serialize};
use std::fmt;

/// `DesktopConnection` of the contract: who is connected, where, and until when.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    user: User,
    workspace: Option<Organization>,
    /// Milliseconds since 1970.
    pub ends_at: i64,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct User {
    id: String,
    name: String,
    email: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct Organization {
    id: String,
    name: String,
}

impl Person {
    pub fn name(&self) -> &str {
        &self.user.name
    }
    /// The address people know the account by, or its name.
    pub fn account(&self) -> &str {
        self.user.email.as_deref().unwrap_or(&self.user.name)
    }
    pub fn organization(&self) -> Option<&str> {
        self.workspace
            .as_ref()
            .map(|workspace| workspace.name.as_str())
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    address: Address,
    cookie: String,
    person: Person,
}

#[derive(Deserialize, Serialize)]
struct Kept {
    address: String,
    cookie: String,
    person: Person,
}

impl Session {
    pub(crate) fn new(address: Address, cookie: String, person: Person) -> Self {
        Self {
            address,
            cookie,
            person,
        }
    }
    pub fn address(&self) -> &Address {
        &self.address
    }
    pub fn person(&self) -> &Person {
        &self.person
    }
    pub(crate) fn cookie(&self) -> &str {
        &self.cookie
    }
    pub(crate) fn to_kept(&self) -> String {
        let kept = Kept {
            address: self.address.to_string(),
            cookie: self.cookie.clone(),
            person: self.person.clone(),
        };
        serde_json::to_string(&kept).expect("a session is plain data")
    }
    pub(crate) fn from_kept(kept: &str) -> Option<Self> {
        let kept: Kept = serde_json::from_str(kept).ok()?;
        Some(Self::new(
            Address::parse(&kept.address).ok()?,
            kept.cookie,
            kept.person,
        ))
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Session")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_comes_back_and_nothing_else_does() {
        let person =
            serde_json::from_str(r#"{"user":{"id":"ada","name":"Ada"},"endsAt":1}"#).unwrap();
        let session = Session::new(
            Address::parse("http://192.168.20.7:4999").unwrap(),
            "ow_session=secret".into(),
            person,
        );
        assert_eq!(
            Session::from_kept(&session.to_kept()),
            Some(session.clone())
        );
        assert_eq!(
            (session.person().account(), session.person().organization()),
            ("Ada", None)
        );
        assert_eq!(Session::from_kept("{}"), None);
    }
}

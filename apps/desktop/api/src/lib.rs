//! The capabilities the client uses, with the types of what they take and answer. `build.rs` writes them from
//! `schema/`, which `pnpm desktop:api` takes from the server's own description. Nothing here is written by hand.
//!
//! `chat.message.list` is `chat::MessageList`, a [`Capability`], and what is inside of its answer is in
//! `chat::message_list`. A field the server adds is ignored. One that is absent reads as empty, so that an older
//! workspace is still shown.

pub use serde_json::Value;

mod wire;

/// A capability of the workspace: `POST /workspace-api/capabilities/<ID>`.
pub trait Capability {
    const ID: &'static str;
    type Input: serde::Serialize + Send + 'static;
    type Output: serde::de::DeserializeOwned + Send + 'static;
}

/// Something in full, or its id where only that was asked for or given.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum OrId<T> {
    Id(String),
    Whole(T),
}
impl<T: wire::Wire> wire::Wire for OrId<T> {
    fn read(value: Value) -> Result<Self, serde_json::Error> {
        match value {
            Value::String(id) => Ok(Self::Id(id)),
            whole => T::read(whole).map(Self::Whole),
        }
    }
    fn write(&self) -> Value {
        match self {
            Self::Id(id) => Value::String(id.clone()),
            Self::Whole(whole) => whole.write(),
        }
    }
}
/// Absent, it reads as an empty id, as every other field reads as empty.
impl<T> Default for OrId<T> {
    fn default() -> Self {
        Self::Id(String::new())
    }
}
impl<T> OrId<T> {
    pub fn whole(self) -> Option<T> {
        match self {
            Self::Whole(whole) => Some(whole),
            Self::Id(_) => None,
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/api.rs"));

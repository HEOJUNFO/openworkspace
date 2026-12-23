//! The capabilities the client uses, with the types of what they take and answer. `build.rs` writes them from
//! `schema/`, which `pnpm desktop:api` takes from the server's own description. Nothing here is written by hand.
//!
//! `chat.message.list` is `chat::MessageList`, a [`Capability`], and its types are in `chat::message_list`. A field the
//! server adds is ignored. One that is absent reads as empty, so that an older workspace is still shown.

pub use serde_json::Value;

/// A capability of the workspace: `POST /workspace-api/capabilities/<ID>`.
pub trait Capability {
    const ID: &'static str;
    type Input: serde::Serialize + Send + 'static;
    type Output: serde::de::DeserializeOwned + Send + 'static;
}

include!(concat!(env!("OUT_DIR"), "/api.rs"));

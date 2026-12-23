//! What the desktop client is without a window: the workspace's address, the hand-over of a session from the page,
//! the session itself and calls to the workspace. The protocol is in `platform/core/src/desktop.ts` and its rules are
//! in `apps/desktop/DESIGN.md`. Calls block; the application makes them off its main thread.

pub mod address;
pub mod api;
pub mod follow;
pub mod handover;
pub mod http;
pub mod link;
pub mod live;
pub mod release;
pub mod session;
pub mod socket;
pub mod steps;
pub mod store;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod transfer;
pub mod vault;

pub use address::{Address, AddressError};
pub use api::{Api, CallError};
pub use handover::Handover;
pub use http::{Client, Failure, Found, Refusal, agent};
pub use link::Link;
pub use release::Release;
pub use session::Session;
pub use store::{Store, named_folder};
pub use vault::{Keychain, Unavailable, Vault};

/// How the client names itself. The server reads the part before the slash.
pub const AGENT: &str = concat!("OpenWorkspaceDesktop/", env!("OWS_VERSION"));
pub const VERSION: &str = env!("OWS_VERSION");
/// The version of what an address must speak: `DESKTOP_PROTOCOL` in the contract.
pub const PROTOCOL: u32 = 1;

/// The system's name in the contract.
pub const SYSTEM: &str = if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(target_os = "windows") {
    "windows"
} else {
    "linux"
};

/// Random bytes as base64url without padding.
pub fn random<const N: usize>() -> String {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    URL_SAFE_NO_PAD.encode(bytes)
}

/// A new id for something that is made here, as a random UUID: where the workspace takes the id from whoever makes
/// something, sending the same again makes it once.
pub fn new_id() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the system gives random bytes");
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let (one, two, three) = (&hex[..8], &hex[8..12], &hex[12..16]);
    format!("{one}-{two}-{three}-{}-{}", &hex[16..20], &hex[20..])
}

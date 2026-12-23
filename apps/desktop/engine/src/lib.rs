//! The media of a call on Google's WebRTC library, as LiveKit's crate `libwebrtc` brings it (decision 0138): the
//! device audio with echo cancellation, the system's own encoders, and the capture of screens. Everything about it
//! stays in this crate, behind the trait `ows_calls::engine::Engine`.
//!
//! Without the feature `webrtc` there is no library, and a call is followed without sound and pictures.

use ows_calls::engine::Engine;
use std::sync::Arc;

#[cfg(feature = "webrtc")]
mod library;
#[cfg(all(feature = "webrtc", any(test, feature = "testing")))]
pub use library::pretended;

/// What carries calls on this computer, or nothing where this build carries none.
pub fn engine() -> Option<Arc<dyn Engine>> {
    #[cfg(feature = "webrtc")]
    return Some(library::engine());
    #[cfg(not(feature = "webrtc"))]
    None
}

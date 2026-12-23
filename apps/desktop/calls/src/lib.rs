//! A call without a window: the server's side of its media, the negotiation of formats and connections, and the
//! device's own part in it, as the page has them in `modules/meet/client/call`. What captures, encodes, sends and
//! plays is behind `engine`, so that all of this is tested without a camera and without a network.

mod adapter;
pub mod contract;
pub mod device;
pub mod engine;
mod gallery;
mod h264;
pub mod layers;
mod remote;
pub mod rtp;
pub mod run;
pub mod sdp;
pub mod session;
pub mod signaling;
mod uplink;

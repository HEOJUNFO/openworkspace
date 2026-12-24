//! What the media library does for a call: it captures, encodes, sends, receives and plays. The rest of this crate
//! only decides what it is asked and when, so that another library, or the stand-in of the tests, takes its place.
//!
//! - The shape follows libwebrtc as the crate `libwebrtc` offers it: connections that are described with SDP, tracks,
//!   transceivers, statistics, and one device each for sound in and out.
//! - Everything here may be used from any thread. What takes time is answered later, and callbacks come on threads of
//!   the library: whoever is called hands on what it was told and returns.
//! - Nothing is captured before `microphone`, `camera` or `screen` is asked for, and nothing after its track stops.

use crate::{
    contract::IceServer,
    rtp::{Encoding, Kind},
};
use std::{
    any::Any,
    fmt,
    future::Future,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

/// What is answered later, on any thread.
pub type Later<T> = Pin<Box<dyn Future<Output = Result<T, Failure>> + Send>>;
/// Told each time something happens, until what it was given to is gone.
pub type Tell<T> = Box<dyn Fn(T) + Send + Sync>;

/// Why the library did not do something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The system does not let the application use the device.
    Denied,
    /// There is no such device.
    Missing,
    /// Another application has it.
    Busy,
    /// This computer, or this build of the client, cannot do it.
    Unsupported,
    /// The person chose nothing, as when a system's own choice of a screen is closed.
    Dismissed,
    /// Anything else, for the log.
    Other(String),
}
impl fmt::Display for Failure {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Other(why) => to.write_str(why),
            known => write!(to, "{known:?}"),
        }
    }
}
impl std::error::Error for Failure {}
impl From<String> for Failure {
    fn from(why: String) -> Self {
        Self::Other(why)
    }
}

pub trait Engine: Send + Sync {
    /// A connection that is not made yet. `told` hears how it is.
    fn connection(
        &self,
        servers: &[IceServer],
        relay_only: bool,
        told: Tell<State>,
    ) -> Result<Arc<dyn Connection>, Failure>;

    /// Formats the library names although this computer's system does not have them, as `video/h264`. They are neither
    /// sent nor received.
    fn without(&self) -> &[&str] {
        &[]
    }

    /// The cameras, microphones and speakers there are now, the system's choice first.
    fn devices(&self) -> Vec<Device>;
    /// Hears that a device came or went, until what is answered is dropped.
    fn on_devices(&self, told: Tell<()>) -> Watch;
    /// The screens and windows that can be shared, each with a small picture where the system gives one. None at all
    /// means that the system shows them itself when `screen` is asked for without one.
    fn screens(&self) -> Later<Vec<Shareable>>;

    fn microphone(&self, wish: Microphone) -> Later<Arc<dyn Track>>;
    fn camera(&self, wish: Camera) -> Later<Arc<dyn Track>>;
    fn screen(&self, wish: Screen) -> Later<Shared>;
    /// Plays what is received on this speaker, or on the system's choice.
    fn speaker(&self, device: Option<&str>) -> Result<(), Failure>;
    /// Plays a short tone, for whoever wants to know that they will hear the others.
    fn chime(&self, device: Option<&str>) -> Result<(), Failure>;
    /// Plays a sound there, until what is answered is dropped. `over` is told when it has come to its end.
    fn say(&self, sound: Sound, device: Option<&str>, over: Tell<()>) -> Result<Watch, Failure>;
    /// Says how loud a track is, in its `level`, although nobody is sent it yet, until what is answered is dropped.
    fn measure(&self, track: Arc<dyn Track>) -> Watch;
    /// Hears what a sound of this computer holds, [`HEARD`] samples a second, until what is answered is dropped. A few
    /// come at a time, and they go to nobody else.
    fn listen(&self, track: Arc<dyn Track>, told: Tell<Vec<i16>>) -> Watch;
}

/// How many samples a second `listen` gives: what speech models take.
pub const HEARD: u32 = 16_000;

/// One channel of sound, with so many samples a second.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sound {
    pub rate: u32,
    pub samples: Vec<i16>,
}
impl Sound {
    pub fn length(&self) -> Duration {
        Duration::from_secs_f64(self.samples.len() as f64 / f64::from(self.rate.max(1)))
    }
}

/// How a connection is. `Disconnected` may come back by itself, `Failed` does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    New,
    Connecting,
    Connected,
    Disconnected,
    Failed,
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Described {
    Offer(String),
    Answer(String),
    /// Takes back an offer of this side that nobody answered.
    Rollback,
}

/// What a sending section starts with.
#[derive(Clone)]
pub enum Sending {
    /// Nothing yet: only what the library can send is asked for.
    Any(Kind),
    Track(Arc<dyn Track>),
}

/// One peer connection.
pub trait Connection: Send + Sync {
    fn offer(&self, restart: bool) -> Later<String>;
    fn answer(&self) -> Later<String>;
    fn set_local(&self, description: Described) -> Later<()>;
    fn set_remote(&self, description: Described) -> Later<()>;
    /// This side's description as it is now.
    fn local(&self) -> Option<String>;
    /// Whether an offer of this side waits for its answer.
    fn waits_for_answer(&self) -> bool;
    /// Adds a section that sends, or one that receives. The track is told to belong to `stream`.
    fn add(
        &self,
        what: Sending,
        sends: bool,
        stream: &str,
        encodings: &[Encoding],
    ) -> Result<Arc<dyn Transceiver>, Failure>;
    fn transceivers(&self) -> Vec<Arc<dyn Transceiver>>;
    /// Stops sending on a section, which gives its track up. The section stays until it is stopped.
    fn remove(&self, transceiver: &dyn Transceiver) -> Result<(), Failure>;
    fn configure(&self, servers: &[IceServer], relay_only: bool) -> Result<(), Failure>;
    fn statistics(&self) -> Later<Statistics>;
    fn close(&self);
}

/// One section of a connection, with what is sent and what is received on it.
pub trait Transceiver: Send + Sync {
    /// Its name in the descriptions, once there is one.
    fn mid(&self) -> Option<String>;
    fn stop(&self);
    /// Sends another track in place of the one it has.
    fn replace(&self, track: Arc<dyn Track>) -> Result<(), Failure>;
    fn received(&self) -> Arc<dyn Track>;
    /// The sizes it sends now, with what each keeps to.
    fn encodings(&self) -> Vec<Encoding>;
    fn set_encodings(&self, encodings: Vec<Encoding>) -> Result<(), Failure>;
    /// Plays what is received this much later, so that a short gap in the network is not seen. A library that cannot
    /// leaves it.
    fn delay(&self, milliseconds: u32);
}

/// Sound or pictures: this computer's own, or received.
pub trait Track: Any + Send + Sync {
    fn id(&self) -> String;
    fn kind(&self) -> Kind;
    /// A track that is off goes on as silence, or as black.
    fn enabled(&self) -> bool;
    fn enable(&self, on: bool);
    /// The size of its pictures, once known.
    fn size(&self) -> Option<(u32, u32)>;
    /// How loud it is now, from 0 to 1.
    fn level(&self) -> f32;
    /// Ends the capture. A track that was received ends with its section.
    fn stop(&self);
    fn ended(&self) -> bool;
    /// Hears that the capture ended by itself: the device went, or the person stopped sharing in the system.
    fn on_ended(&self, told: Tell<()>);
    /// Shows its pictures to `sink` until what is answered is dropped. The newest counts: a sink that is slow misses
    /// the ones between.
    fn watch(&self, sink: Tell<Frame>) -> Watch;
}

/// Ends what it stands for when it is dropped.
#[derive(Default)]
pub struct Watch {
    most: Arc<AtomicU32>,
    end: Option<Box<dyn FnOnce() + Send>>,
}
impl Watch {
    /// `most` is where the widest picture that is wanted is read, or 0.
    pub fn new(most: Arc<AtomicU32>, end: impl FnOnce() + Send + 'static) -> Self {
        Self {
            most,
            end: Some(Box::new(end)),
        }
    }
    pub fn none() -> Self {
        Self::default()
    }
    /// Pictures are made at most this wide from now on: a small tile needs no large picture.
    pub fn fit(&self, width: u32) {
        self.most.store(width, Ordering::Relaxed);
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(end) = self.end.take() {
            end();
        }
    }
}

/// One picture: four bytes for each point, blue, green, red and opacity, row after row without a gap.
#[derive(Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub points: Arc<Vec<u8>>,
}
impl fmt::Debug for Frame {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        write!(to, "Frame({} × {})", self.width, self.height)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    Microphone,
    Camera,
    Speaker,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub kind: DeviceKind,
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Microphone {
    /// Nothing is the system's choice.
    pub device: Option<String>,
    /// Keeps a room's noise out of what is sent.
    pub quiet: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Camera {
    pub device: Option<String>,
}

/// A screen or a window that can be shared.
#[derive(Clone, Debug)]
pub struct Shareable {
    pub id: String,
    pub name: String,
    pub window: bool,
    pub picture: Option<Frame>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    /// Nothing asks the system to let the person choose, where it does that itself.
    pub id: Option<String>,
    pub sound: bool,
}
/// What sharing gives: the pictures, and the sound where it was asked for and the system lets it be heard.
#[derive(Clone)]
pub struct Shared {
    pub picture: Arc<dyn Track>,
    pub sound: Option<Arc<dyn Track>>,
}

/// A connection's counters. They only grow, and one that is missing proves nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Statistics {
    /// By the library's clock, in milliseconds.
    pub at: f64,
    pub sent: Vec<SentStatistics>,
    pub received: Vec<ReceivedStatistics>,
    /// What the network is thought to carry of this device, in bit/s.
    pub available: Option<f64>,
    /// How long the way to the server and back takes, in milliseconds.
    pub round_trip: Option<f64>,
}
/// One size of a picture that is sent, or a sound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SentStatistics {
    pub id: String,
    pub mid: String,
    pub rid: Option<String>,
    pub packets: Option<u64>,
    /// How long packets waited before they left, all together, in seconds.
    pub waited: Option<f64>,
    pub frames: Option<u64>,
    /// Pictures the camera gave.
    pub captured: Option<u64>,
    pub limit: Option<Limit>,
    /// What the other side answered of it: how many times, and how long all of it took, in seconds.
    pub answers: Option<(String, u64, f64)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    None,
    Computer,
    Network,
    Other,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReceivedStatistics {
    pub id: String,
    pub track: String,
    pub frames: Option<u64>,
    /// How often a picture stood still.
    pub freezes: Option<u64>,
    pub packets: Option<u64>,
    pub lost: Option<i64>,
    /// How long decoding took, all together, in seconds.
    pub decoding: Option<f64>,
    pub height: Option<u32>,
    /// How loud it is, from 0 to 1. Only sound has it.
    pub level: Option<f64>,
}

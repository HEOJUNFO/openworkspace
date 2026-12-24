//! Recording one's voice, and playing a recording: the button of a composer and the line in a message. What is
//! recorded is what the page records, 16-bit samples of one channel at 16 kHz in a WAV file, so every client and
//! every speech model reads it.
//!
//! The microphone and the speaker are behind [`Sound`]: the program names this computer's with [`use_sound`], and a
//! tour has a stand-in without asking, so that it never opens a real one.

mod player;
#[cfg(feature = "testing")]
pub mod pretended;
mod recorder;
mod wav;

pub use player::{Player, silence};
pub use recorder::{Recorded, Recorder};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures_channel::oneshot;
use gpui::{App, Global};
use std::{any::Any, sync::Arc, time::Duration};

/// How many values a second a recording has.
pub const RATE: u32 = 16_000;
/// How many bars a recording is drawn with at most, and how high one is, as the server keeps them.
pub const BARS: usize = 64;
pub const HIGHEST: i64 = 1024;

/// One channel of sound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Samples {
    pub rate: u32,
    pub values: Vec<i16>,
}
impl Samples {
    pub fn length(&self) -> Duration {
        Duration::from_secs_f64(self.values.len() as f64 / f64::from(self.rate.max(1)))
    }
}

/// A recording, as the server takes it. Its id stays the same when it is sent again, so nothing is sent twice.
#[derive(Clone, Debug)]
pub struct Clip {
    pub id: String,
    pub wav: Arc<Vec<u8>>,
    pub seconds: f64,
    /// How loud it was over time: up to [`BARS`] values from 0 to [`HIGHEST`].
    pub waveform: Vec<i64>,
    sound: Arc<Samples>,
}
impl Clip {
    /// The media type of `wav`.
    pub const KIND: &'static str = "audio/wav";

    /// `values` at [`RATE`].
    pub fn of(values: Vec<i16>) -> Self {
        let sound = Samples { rate: RATE, values };
        Self {
            id: ows_client::new_id(),
            wav: Arc::new(wav::write(&sound)),
            seconds: (sound.length().as_secs_f64() * 10.).round() / 10.,
            waveform: wav::bars(&sound),
            sound: Arc::new(sound),
        }
    }
    pub fn base64(&self) -> String {
        STANDARD.encode(self.wav.as_slice())
    }
}

/// Why there is no sound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mute {
    /// The system does not let the client use the microphone.
    Denied,
    /// There is no such device, or it went away.
    Missing,
    /// Anything else, for the log.
    Other(String),
}

pub enum Heard {
    /// What was said since the last time, at [`RATE`]. A piece may have any length.
    Values(Vec<i16>),
    /// The microphone went away. Nothing comes after it.
    Gone,
}

/// Ends what it stands for when it is dropped.
pub type Held = Box<dyn Any + Send>;
pub type Opened<T> = oneshot::Receiver<Result<T, Mute>>;

/// This computer's microphone and speaker.
pub trait Sound: Send + Sync {
    /// Opens the microphone, and asks the person for it where the system wants that. `told` hears what is said, on any
    /// thread, until what is answered is dropped.
    fn listen(&self, told: Box<dyn Fn(Heard) + Send + Sync>) -> Opened<Held>;
    /// Plays a recording from this moment of it.
    fn play(&self, sound: Arc<Samples>, from: Duration) -> Opened<Box<dyn Playing>>;
    /// Reads a recording that is not a WAV file, where this can.
    fn read(&self, _kind: &str, _bytes: &[u8]) -> Option<Samples> {
        None
    }
}
/// A recording that plays, until this is dropped.
pub trait Playing: Send {
    /// How far it is, and nothing once it is over.
    fn at(&self) -> Option<Duration>;
}

struct Used(Arc<dyn Sound>);
impl Global for Used {}

/// Records and plays with `sound` from now on.
pub fn use_sound(sound: Arc<dyn Sound>, cx: &mut App) {
    cx.set_global(Used(sound));
}
fn sound(cx: &App) -> Option<Arc<dyn Sound>> {
    let used = cx.try_global::<Used>().map(|used| used.0.clone());
    #[cfg(feature = "testing")]
    let used = used.or_else(|| Some(Arc::new(pretended::Pretended::default())));
    used
}

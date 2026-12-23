//! Two connections of this program with itself. The library measures and plays a sound only on a connection: one that
//! leads back here lets a person see that the microphone hears them, and hear the speaker, before there is a call.

use super::{audio::Hold, connection, levels};
use futures_util::FutureExt;
use libwebrtc::{
    RtcError,
    audio_frame::AudioFrame,
    audio_source::{AudioSourceOptions, native::NativeAudioSource},
    media_stream_track::MediaStreamTrack,
    peer_connection::{AnswerOptions, OfferOptions, PeerConnection},
    peer_connection_factory::PeerConnectionFactory,
};
use ows_calls::engine::{Track, Watch};
use std::{
    borrow::Cow,
    f32::consts::TAU,
    sync::mpsc::channel,
    time::{Duration, Instant},
};

struct Own {
    here: PeerConnection,
    there: PeerConnection,
}
impl Drop for Own {
    fn drop(&mut self) {
        self.here.close();
        self.there.close();
    }
}

impl Own {
    /// Sends a sound from here to here. Unless it is to be heard, it ends there in silence.
    async fn new(
        factory: &PeerConnectionFactory,
        track: MediaStreamTrack,
        heard: bool,
    ) -> Result<Self, RtcError> {
        let settings = connection::configuration(&[], false);
        let own = Self {
            here: factory.create_peer_connection(settings.clone())?,
            there: factory.create_peer_connection(settings)?,
        };
        for (from, to) in [(&own.here, &own.there), (&own.there, &own.here)] {
            let to = to.clone();
            from.on_ice_candidate(Some(Box::new(move |candidate| {
                // Asked once, it is on its way, and nobody waits for its answer.
                let _ = to.add_ice_candidate(candidate).now_or_never();
            })));
        }
        own.here.add_track(track, &["own"])?;
        // Each side knows the other before it says where it is reached.
        let offer = own.here.create_offer(OfferOptions::default()).await?;
        own.there.set_remote_description(offer.clone()).await?;
        own.here.set_local_description(offer).await?;
        let answer = own.there.create_answer(AnswerOptions::default()).await?;
        own.here.set_remote_description(answer.clone()).await?;
        for receiver in own.there.receivers() {
            if let Some(MediaStreamTrack::Audio(track)) = receiver.track() {
                track.set_enabled(heard);
            }
        }
        own.there.set_local_description(answer).await?;
        Ok(own)
    }
}

pub fn measure(
    factory: PeerConnectionFactory,
    hold: Hold,
    track: std::sync::Arc<dyn Track>,
) -> Watch {
    let Ok(track) = connection::theirs(&*track) else {
        return Watch::none();
    };
    let (end, ended) = channel::<()>();
    let thread = std::thread::Builder::new().name("call-measure".into());
    let spawned = thread.spawn(move || {
        let _hold = hold;
        match super::wait(Own::new(&factory, track, false)) {
            Ok(own) => {
                let _levels = levels::follow(own.here.clone());
                // Nothing is ever sent: this waits until the other end is given up.
                let _ = ended.recv();
            }
            Err(error) => eprintln!("the microphone cannot be measured: {error}"),
        }
    });
    if spawned.is_err() {
        return Watch::none();
    }
    Watch::new(std::sync::Arc::default(), move || drop(end))
}

const RATE: u32 = 48_000;
/// The library takes sound in pieces of ten milliseconds.
pub const PIECE: Duration = Duration::from_millis(10);

/// Ten milliseconds of a tone, from `start` on, counted in samples.
pub fn tone(hertz: f32, loud: f32, start: u32) -> AudioFrame<'static> {
    let long = RATE / 100;
    let sample = |at: u32| {
        let turn = (at as f32 * hertz / RATE as f32).fract();
        ((turn * TAU).sin() * loud * f32::from(i16::MAX)) as i16
    };
    AudioFrame {
        data: Cow::Owned((start..start + long).map(sample).collect()),
        sample_rate: RATE,
        num_channels: 1,
        samples_per_channel: long,
    }
}
pub fn source() -> NativeAudioSource {
    NativeAudioSource::new(AudioSourceOptions::default(), RATE, 1, 0)
}

/// Two notes, quietly, once there is a way to hear them.
pub fn chime(factory: PeerConnectionFactory, hold: Hold) {
    let thread = std::thread::Builder::new().name("call-chime".into());
    let spawned = thread.spawn(move || {
        let _hold = hold;
        let source = source();
        let track = super::sound(&factory, source.clone());
        let own = match super::wait(Own::new(&factory, track, true)) {
            Ok(own) => own,
            Err(error) => return eprintln!("no sound can be played: {error}"),
        };
        let began = Instant::now();
        for piece in 0_u32.. {
            // Silence first, while the two sides find each other, and at the end, for what is still on its way.
            let (hertz, loud) = match piece {
                30..55 => (660., 0.2),
                55..90 => (880., 0.2),
                0..130 => (0., 0.),
                _ => break,
            };
            let frame = tone(hertz, loud, piece * RATE / 100);
            let _ = super::wait(source.capture_frame(&frame));
            std::thread::sleep((began + PIECE * piece).saturating_duration_since(Instant::now()));
        }
        drop(own);
    });
    if let Err(error) = spawned {
        eprintln!("no sound can be played: {error}");
    }
}

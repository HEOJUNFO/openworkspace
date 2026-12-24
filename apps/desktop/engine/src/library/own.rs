//! Two connections of this program with itself. The library measures and plays a sound only on a connection: one that
//! leads back here lets a person see that the microphone hears them, and hear the speaker, before there is a call.

use super::{audio::Hold, connection, levels};
use futures_channel::oneshot;
use futures_util::{
    FutureExt, StreamExt,
    future::{Either, select},
};
use libwebrtc::{
    RtcError,
    audio_frame::AudioFrame,
    audio_source::{AudioSourceOptions, native::NativeAudioSource},
    audio_stream::native::NativeAudioStream,
    media_stream_track::MediaStreamTrack,
    peer_connection::{AnswerOptions, OfferOptions, PeerConnection},
    peer_connection_factory::PeerConnectionFactory,
};
use ows_calls::engine::{HEARD, Sound, Tell, Track, Watch};
use std::{
    borrow::Cow,
    f32::consts::TAU,
    sync::{
        Arc,
        mpsc::{TryRecvError, channel},
    },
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

pub fn measure(factory: PeerConnectionFactory, hold: Hold, track: Arc<dyn Track>) -> Watch {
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
    Watch::new(Arc::default(), move || drop(end))
}

/// Hands on what a sound of this computer holds, until what is answered is dropped. The library gives samples only of
/// what a connection receives.
pub fn listen(
    factory: PeerConnectionFactory,
    hold: Hold,
    track: Arc<dyn Track>,
    told: Tell<Vec<i16>>,
) -> Watch {
    let Ok(track) = connection::theirs(&*track) else {
        return Watch::none();
    };
    let (end, mut ended) = oneshot::channel::<()>();
    let thread = std::thread::Builder::new().name("call-listen".into());
    let spawned = thread.spawn(move || {
        let _hold = hold;
        let own = match super::wait(Own::new(&factory, track, false)) {
            Ok(own) => own,
            Err(error) => return eprintln!("the microphone cannot be heard: {error}"),
        };
        let tracks = own
            .there
            .receivers()
            .into_iter()
            .filter_map(|it| it.track());
        let sound = tracks.into_iter().find_map(|track| match track {
            MediaStreamTrack::Audio(track) => Some(track),
            MediaStreamTrack::Video(_) => None,
        });
        let Some(sound) = sound else { return };
        let mut heard = NativeAudioStream::new(sound, HEARD as i32, 1);
        while let Either::Left((Some(frame), _)) = super::wait(select(heard.next(), &mut ended)) {
            told(frame.data.into_owned());
        }
    });
    if spawned.is_err() {
        return Watch::none();
    }
    Watch::new(Arc::default(), move || drop(end))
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
#[cfg(any(test, feature = "testing"))]
pub fn source() -> NativeAudioSource {
    NativeAudioSource::new(AudioSourceOptions::default(), RATE, 1, 0)
}

/// Two notes, quietly, once there is a way to hear them.
pub fn chime(factory: PeerConnectionFactory, hold: Hold) {
    let note = |piece| if piece < 25 { 660. } else { 880. };
    let pieces = (0..60).map(|piece| tone(note(piece), 0.2, piece * RATE / 100));
    let sound = Sound {
        rate: RATE,
        samples: pieces.flat_map(|piece| piece.data.into_owned()).collect(),
    };
    play(factory, hold, sound, || false, || {});
}

/// Plays a sound until what is answered is dropped, and says when it is over.
pub fn say(factory: PeerConnectionFactory, hold: Hold, sound: Sound, over: Tell<()>) -> Watch {
    let (end, ended) = channel::<()>();
    let given_up = move || ended.try_recv() == Err(TryRecvError::Disconnected);
    play(factory, hold, sound, given_up, move || over(()));
    Watch::new(Arc::default(), move || drop(end))
}

fn play(
    factory: PeerConnectionFactory,
    hold: Hold,
    sound: Sound,
    given_up: impl Fn() -> bool + Send + 'static,
    over: impl FnOnce() + Send + 'static,
) {
    let thread = std::thread::Builder::new().name("call-sound".into());
    let spawned = thread.spawn(move || {
        let _hold = hold;
        let Sound { rate, samples } = in_pieces(sound);
        let source = NativeAudioSource::new(AudioSourceOptions::default(), rate, 1, 0);
        let track = super::sound(&factory, source.clone());
        let own = match super::wait(Own::new(&factory, track, true)) {
            Ok(own) => own,
            Err(error) => {
                eprintln!("no sound can be played: {error}");
                // Whoever waits for its end goes on.
                return over();
            }
        };
        let long = (rate / 100) as usize;
        let silence = |pieces| std::iter::repeat_n(&[][..], pieces);
        // Silence first, while the two sides find each other, and at the end, for what is still on its way.
        let pieces = silence(30).chain(samples.chunks(long)).chain(silence(40));
        let began = Instant::now();
        for (count, piece) in (0_u32..).zip(pieces) {
            if given_up() {
                return;
            }
            let mut data = piece.to_vec();
            data.resize(long, 0);
            let frame = AudioFrame {
                data: Cow::Owned(data),
                sample_rate: rate,
                num_channels: 1,
                samples_per_channel: long as u32,
            };
            let _ = super::wait(source.capture_frame(&frame));
            std::thread::sleep((began + PIECE * count).saturating_duration_since(Instant::now()));
        }
        drop(own);
        over();
    });
    if let Err(error) = spawned {
        eprintln!("no sound can be played: {error}");
    }
}

/// The library wants a whole number of samples in ten milliseconds, which 22,050 a second does not give: twice as many
/// do, each new one halfway between its neighbours.
fn in_pieces(sound: Sound) -> Sound {
    if sound.rate.is_multiple_of(100) {
        return sound;
    }
    let next = sound.samples.iter().skip(1).chain(sound.samples.last());
    let pairs = sound.samples.iter().zip(next);
    Sound {
        rate: sound.rate * 2,
        samples: pairs
            .flat_map(|(one, next)| [*one, one.midpoint(*next)])
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError::Timeout;

    /// Nothing is heard: this library has no speaker.
    #[test]
    fn a_sound_of_any_rate_says_when_it_is_over() {
        let library = super::super::Library::new(false);
        for rate in [16_000, 22_050, 24_000, 48_000] {
            let sound = Sound {
                rate,
                samples: vec![0; rate as usize / 5],
            };
            let began = Instant::now();
            let (told, over) = channel();
            let factory = library.factory.clone();
            let tell = Box::new(move |()| {
                let _ = told.send(());
            });
            let watch = say(factory, library.hold(), sound, tell);
            assert_eq!(over.recv_timeout(Duration::from_secs(10)), Ok(()), "{rate}");
            assert!(began.elapsed() >= Duration::from_millis(850), "{rate}");
            drop(watch);
        }
    }

    /// What the made-up microphone hums comes back as samples, and stops with what was answered.
    #[test]
    fn whoever_listens_hears_what_the_microphone_hears() {
        let engine = super::super::pretended([0; 3], 440.);
        let track = super::super::wait(engine.microphone(Default::default())).unwrap();
        let (told, heard) = channel();
        let watch = engine.listen(track.clone(), Box::new(move |some| drop(told.send(some))));
        let until = Instant::now() + Duration::from_secs(15);
        let mut all: Vec<i16> = vec![];
        let loud = |all: &[i16]| all.iter().filter(|it| it.unsigned_abs() > 5_000).count();
        while loud(&all) < 8_000 {
            let left = until.saturating_duration_since(Instant::now());
            all.extend(
                heard
                    .recv_timeout(left)
                    .expect("a sound within fifteen seconds"),
            );
        }
        drop(watch);
        // The channel closes, and so this comes to an end.
        assert!(
            heard.iter().count() < 1_600,
            "it goes on although nobody listens"
        );
    }

    #[test]
    fn a_sound_that_is_given_up_does_not_end_by_itself() {
        let library = super::super::Library::new(false);
        let sound = Sound {
            rate: RATE,
            samples: vec![0; RATE as usize],
        };
        let (told, over) = channel();
        let tell = Box::new(move |()| {
            let _ = told.send(());
        });
        drop(say(library.factory.clone(), library.hold(), sound, tell));
        // What it was given to goes with it.
        assert_ne!(over.recv_timeout(Duration::from_secs(3)), Err(Timeout));
        assert_ne!(over.try_recv(), Ok(()));
    }

    #[test]
    fn an_uneven_rate_is_doubled() {
        let sound = in_pieces(Sound {
            rate: 22_050,
            samples: vec![0, 10, -10],
        });
        assert_eq!(sound.rate, 44_100);
        assert_eq!(sound.samples, [0, 5, 10, 0, -10, -10]);
    }
}

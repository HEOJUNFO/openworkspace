//! The engine itself. One factory of the library serves the whole program, for as long as it runs.

mod access;
mod audio;
mod camera;
mod connection;
mod levels;
mod own;
#[cfg(any(test, feature = "testing"))]
mod pretended;
#[cfg(any(test, feature = "testing"))]
pub use pretended::pretended;
mod screen;
mod track;
mod without_ffmpeg;
mod without_openh264;

use audio::{Audio, Hold};
use libwebrtc::{
    audio_source::native::NativeAudioSource,
    media_stream_track::MediaStreamTrack,
    peer_connection_factory::{PeerConnectionFactory, native::PeerConnectionFactoryExt},
    video_source::{VideoResolution, native::NativeVideoSource},
};
use ows_calls::{
    contract::IceServer,
    engine::{
        Camera, Connection, Device, Engine, Failure, Later, Microphone, Screen, Shareable, Shared,
        Sound, State, Tell, Track, Watch,
    },
};
use std::{
    future::Future,
    pin::pin,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    task::{Context, Poll, Wake},
    thread::Thread,
};
use tokio::runtime::Runtime;

pub struct Library {
    factory: PeerConnectionFactory,
    audio: Arc<Audio>,
}

/// The engine of this program. It is made when it is first asked for: a person who joins no call loads nothing.
pub fn engine() -> Arc<dyn Engine> {
    static ENGINE: OnceLock<Arc<Library>> = OnceLock::new();
    ENGINE.get_or_init(|| Library::new(true)).clone()
}

impl Library {
    /// Whether it uses this computer's microphones and speakers, or only what is made up for a test.
    fn new(devices: bool) -> Arc<Self> {
        let factory = PeerConnectionFactory::default();
        Arc::new(Self {
            audio: Audio::new(factory.clone(), devices),
            factory,
        })
    }
    fn hold(&self) -> Hold {
        self.audio.hold()
    }
}

impl Engine for Library {
    fn connection(
        &self,
        servers: &[IceServer],
        relay_only: bool,
        told: Tell<State>,
    ) -> Result<Arc<dyn Connection>, Failure> {
        let line = connection::Line::new(&self.factory, self.hold(), servers, relay_only, told)?;
        Ok(Arc::new(line))
    }

    /// A Mac sends and shows H.264 by itself. The library would name it elsewhere too, for an encoder that is not here.
    fn without(&self) -> &[&str] {
        if cfg!(target_os = "macos") {
            &[]
        } else {
            &["video/h264"]
        }
    }

    fn devices(&self) -> Vec<Device> {
        self.audio.devices()
    }

    fn on_devices(&self, told: Tell<()>) -> Watch {
        self.audio.listen(told)
    }

    fn screens(&self) -> Later<Vec<Shareable>> {
        Box::pin(apart("call-screens", || Ok(screen::list())))
    }

    fn microphone(&self, wish: Microphone) -> Later<Arc<dyn Track>> {
        let audio = self.audio.clone();
        Box::pin(async move {
            access::microphone().await?;
            // The device takes a moment to open, and whoever asks waits for nobody.
            apart("call-microphone", move || {
                Ok(audio.microphone(wish)? as Arc<dyn Track>)
            })
            .await
        })
    }

    fn camera(&self, wish: Camera) -> Later<Arc<dyn Track>> {
        let factory = self.factory.clone();
        Box::pin(async move {
            access::camera().await?;
            Ok(camera::open(&factory, wish).await? as Arc<dyn Track>)
        })
    }

    fn screen(&self, wish: Screen) -> Later<Shared> {
        let factory = self.factory.clone();
        Box::pin(async move {
            let picture = screen::open(&factory, wish).await?;
            // The library reads no sound of a computer: a screen is shared without it, and the caller sees that.
            Ok(Shared {
                picture,
                sound: None,
            })
        })
    }

    fn speaker(&self, device: Option<&str>) -> Result<(), Failure> {
        self.audio.speaker(device)
    }

    fn chime(&self, device: Option<&str>) -> Result<(), Failure> {
        self.audio.speaker(device)?;
        own::chime(self.factory.clone(), self.hold());
        Ok(())
    }

    fn say(&self, sound: Sound, device: Option<&str>, over: Tell<()>) -> Result<Watch, Failure> {
        self.audio.speaker(device)?;
        Ok(own::say(self.factory.clone(), self.hold(), sound, over))
    }

    fn measure(&self, track: Arc<dyn Track>) -> Watch {
        own::measure(self.factory.clone(), self.hold(), track)
    }

    fn listen(&self, track: Arc<dyn Track>, told: Tell<Vec<i16>>) -> Watch {
        own::listen(self.factory.clone(), self.hold(), track, told)
    }
}

/// Where the library's own tasks run: until the first picture comes, it sends black ones by itself.
fn tasks() -> &'static Runtime {
    static TASKS: OnceLock<Runtime> = OnceLock::new();
    TASKS.get_or_init(|| {
        let mut tasks = tokio::runtime::Builder::new_multi_thread();
        let tasks = tasks.worker_threads(1).thread_name("call-library");
        tasks
            .enable_time()
            .build()
            .expect("a thread for the library")
    })
}

/// A track of pictures that are handed to `source`.
fn pictures(
    factory: &PeerConnectionFactory,
    (width, height): (u32, u32),
    screen: bool,
) -> (MediaStreamTrack, NativeVideoSource) {
    let _inside = tasks().enter();
    let source = NativeVideoSource::new(VideoResolution { width, height }, screen);
    let track = factory.create_video_track(&name("picture"), source.clone());
    (MediaStreamTrack::Video(track), source)
}

/// A track of sound that is handed to `source`.
fn sound(factory: &PeerConnectionFactory, source: NativeAudioSource) -> MediaStreamTrack {
    MediaStreamTrack::Audio(factory.create_audio_track(&name("sound"), source))
}

/// A name no other track of this program has: levels and statistics are found by it.
fn name(kind: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    format!("{kind}-{}-{number}", std::process::id())
}

/// Does work that takes a while on a thread of its own.
async fn apart<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> Result<T, Failure> + Send + 'static,
) -> Result<T, Failure> {
    let (answer, answered) = futures_channel::oneshot::channel();
    let thread = std::thread::Builder::new().name(name.into());
    thread
        .spawn(move || drop(answer.send(work())))
        .map_err(connection::failed)?;
    answered.await.map_err(connection::failed)?
}

/// Waits here for what is answered later. The library's answers come by themselves and need nobody to drive them.
fn wait<T>(work: impl Future<Output = T>) -> T {
    struct Here(Thread);
    impl Wake for Here {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Arc::new(Here(std::thread::current())).into();
    let mut context = Context::from_waker(&waker);
    let mut work = pin!(work);
    loop {
        if let Poll::Ready(done) = work.as_mut().poll(&mut context) {
            return done;
        }
        std::thread::park();
    }
}

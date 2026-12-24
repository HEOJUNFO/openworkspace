//! The library with a camera, a microphone and a screen that are made up: everything between two clients is real, and
//! nobody is asked for a device or hears a tone. For tests, and for a look at a call on one computer.

use super::{
    Library, own,
    track::{self, Captured, End},
};
use ows_calls::{
    contract::IceServer,
    engine::{
        Camera, Connection, Device, Engine, Failure, Later, Microphone, Screen, Shareable, Shared,
        Sound, State, Tell, Track, Watch,
    },
    stand_in::{self, StandIn},
};
use std::{
    future::ready,
    sync::{Arc, mpsc::channel},
    time::{Duration, Instant},
};

pub struct Pretended {
    library: Arc<Library>,
    devices: StandIn,
    colour: [u8; 3],
    hertz: f32,
}

/// Somebody before a wall of this colour, who hums this note.
pub fn pretended(colour: [u8; 3], hertz: f32) -> Arc<dyn Engine> {
    Arc::new(Pretended {
        library: Library::new(false),
        devices: StandIn::default(),
        colour,
        hertz,
    })
}

/// Does something each so often, until what is answered is called or given up.
fn each(every: Duration, mut act: impl FnMut(u32) + Send + 'static) -> impl FnOnce() + Send {
    let (stop, stopped) = channel::<()>();
    std::thread::spawn(move || {
        let began = Instant::now();
        for step in 0_u32.. {
            act(step);
            let next = (began + every * (step + 1)).saturating_duration_since(Instant::now());
            if stopped.recv_timeout(next) != Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                return;
            }
        }
    });
    move || drop(stop)
}

impl Pretended {
    fn picture(
        &self,
        size: (u32, u32),
        screen: bool,
        paint: impl Fn(u64) -> ows_calls::engine::Frame + Send + 'static,
    ) -> Arc<dyn Track> {
        let (track, source) = super::pictures(&self.library.factory, size, screen);
        let rate = if screen { 15 } else { 30 };
        let stop = each(Duration::from_secs(1) / rate, move |step| {
            let frame = paint(u64::from(step * 30 / rate));
            let stride = frame.width * 4;
            track::give(&source, &frame.points, stride, frame.width, frame.height);
        });
        let size = Arc::new(std::sync::Mutex::new(Some(size)));
        Arc::new(Captured::new(track, size, Arc::<End>::default(), stop))
    }
}

impl Engine for Pretended {
    fn connection(
        &self,
        servers: &[IceServer],
        relay_only: bool,
        told: Tell<State>,
    ) -> Result<Arc<dyn Connection>, Failure> {
        self.library.connection(servers, relay_only, told)
    }
    fn without(&self) -> &[&str] {
        self.library.without()
    }
    fn devices(&self) -> Vec<Device> {
        self.devices.devices()
    }
    fn on_devices(&self, told: Tell<()>) -> Watch {
        self.devices.on_devices(told)
    }
    fn screens(&self) -> Later<Vec<Shareable>> {
        self.devices.screens()
    }
    fn microphone(&self, _: Microphone) -> Later<Arc<dyn Track>> {
        let (source, hertz) = (own::source(), self.hertz);
        let track = super::sound(&self.library.factory, source.clone());
        let stop = each(own::PIECE, move |step| {
            // Two seconds of a tone twice, as somebody who speaks and pauses, and then four for the others.
            let loud = match step % 900 {
                0..200 | 300..500 => 0.3,
                _ => 0.,
            };
            let frame = own::tone(hertz, loud, step * 480);
            let _ = super::wait(source.capture_frame(&frame));
        });
        let end = Arc::<End>::default();
        let track = Captured::new(track, Arc::default(), end, stop);
        Box::pin(ready(Ok(Arc::new(track) as Arc<dyn Track>)))
    }
    fn camera(&self, _: Camera) -> Later<Arc<dyn Track>> {
        let colour = self.colour;
        let paint = move |step| stand_in::picture(step, 1280, 720, colour);
        Box::pin(ready(Ok(self.picture((1280, 720), false, paint))))
    }
    fn screen(&self, _: Screen) -> Later<Shared> {
        let paint = |step| stand_in::page(step, 1280, 800);
        Box::pin(ready(Ok(Shared {
            picture: self.picture((1280, 800), true, paint),
            sound: None,
        })))
    }
    fn speaker(&self, _: Option<&str>) -> Result<(), Failure> {
        Ok(())
    }
    fn chime(&self, _: Option<&str>) -> Result<(), Failure> {
        Ok(())
    }
    fn say(&self, sound: Sound, _: Option<&str>, over: Tell<()>) -> Result<Watch, Failure> {
        Ok(stand_in::silently(&sound, over))
    }
    fn measure(&self, track: Arc<dyn Track>) -> Watch {
        self.library.measure(track)
    }
    fn listen(&self, track: Arc<dyn Track>, told: Tell<Vec<i16>>) -> Watch {
        self.library.listen(track, told)
    }
}

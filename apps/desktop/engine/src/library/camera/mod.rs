//! This computer's cameras.
//!
//! - The library has no camera of its own for programs like this one. On a Mac this asks the system, by the bindings
//!   the rest of the client is built with; on Windows and Linux the crate `nokhwa` does, over Media Foundation and
//!   Video4Linux.
//! - A camera is open only while its track is not stopped: its light says so.

#[cfg(any(test, not(target_os = "macos")))]
mod points;
#[cfg_attr(target_os = "macos", path = "mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "other.rs")]
mod system;

use super::track::{Captured, End};
use libwebrtc::{
    peer_connection_factory::PeerConnectionFactory, video_source::native::NativeVideoSource,
};
use ows_calls::engine::{Camera, Device, Failure};
use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, channel},
};

/// What the page asks a browser for: the closest a camera has to it is taken.
const WISH: (u32, u32) = (1280, 720);

pub use system::list;

/// What a camera's pictures are handed to.
struct Taken {
    source: NativeVideoSource,
    size: Arc<Mutex<Option<(u32, u32)>>>,
}
impl Taken {
    fn sized(&self, width: u32, height: u32) {
        *self.size.lock().unwrap() = Some((width, height));
    }
}

/// Opens a camera and answers once it runs. It has a thread of its own, on which the system's objects stay.
pub async fn open(factory: &PeerConnectionFactory, wish: Camera) -> Result<Arc<Captured>, Failure> {
    let (track, source) = super::pictures(factory, WISH, false);
    let size: Arc<Mutex<Option<(u32, u32)>>> = Arc::default();
    let taken = Taken {
        source,
        size: size.clone(),
    };
    let end = Arc::<End>::default();
    let over = end.clone();
    let (stop, stopped) = channel::<()>();
    let (answer, answered) = futures_channel::oneshot::channel();
    let thread = std::thread::Builder::new().name("call-camera".into());
    let spawned = thread.spawn(move || {
        let running = match system::start(wish.device.as_deref(), taken) {
            Ok(running) => running,
            Err(failure) => return drop(answer.send(Err(failure))),
        };
        if answer.send(Ok(())).is_ok() && !running.until(&stopped) {
            over.tell();
        }
    });
    spawned.map_err(super::connection::failed)?;
    let captured = Captured::new(track, size, end, move || drop(stop));
    answered.await.map_err(super::connection::failed)??;
    Ok(Arc::new(captured))
}

/// Whether the other end was given up: what is captured is no longer wanted.
fn unwanted(stopped: &Receiver<()>) -> bool {
    use std::sync::mpsc::TryRecvError;
    stopped.try_recv() == Err(TryRecvError::Disconnected)
}

fn device(id: String, name: String) -> Device {
    Device {
        kind: ows_calls::engine::DeviceKind::Camera,
        id,
        name,
    }
}

//! This computer's microphones and speakers.
//!
//! - The library has one device for all sound in and one for all sound out, and cancels the echo of the second in the
//!   first. Both are taken when something first needs them, and given back after the last: a person who is in no call
//!   has no microphone open and no speaker held.
//! - What the system says of a device that came or went is not passed on by the library, so the lists are read again
//!   every few seconds while they are in use.

use super::{
    camera, name,
    track::{Captured, End},
};
use libwebrtc::{
    media_stream_track::MediaStreamTrack,
    peer_connection_factory::{PeerConnectionFactory, native::PeerConnectionFactoryExt},
};
use ows_calls::engine::{Device, DeviceKind, Failure, Microphone, Tell, Watch};
use std::{
    sync::{Arc, Mutex, Weak},
    time::Duration,
};

const LOOKED_AT: Duration = Duration::from_secs(3);

pub struct Audio {
    factory: PeerConnectionFactory,
    /// Whether this computer's devices are used at all.
    real: bool,
    held: Mutex<Held>,
}
#[derive(Default)]
struct Held {
    holds: usize,
    /// Whether a thread looks at the lists already.
    looked_at: bool,
    microphone: Option<Open>,
    /// The speaker that was chosen, or nothing for the system's choice.
    speaker: Option<String>,
    next: u64,
    listeners: Vec<(u64, Arc<Tell<()>>)>,
}
/// The microphone that is open.
struct Open {
    number: u64,
    device: Option<String>,
    end: Arc<End>,
}

/// Keeps the devices of sound taken.
pub struct Hold(Arc<Audio>);
impl Drop for Hold {
    fn drop(&mut self) {
        let mut held = self.0.held.lock().unwrap();
        held.holds -= 1;
        if self.0.real {
            self.0.factory.release_platform_adm();
        }
    }
}

/// One of the library's devices, as it counts them.
struct Counted {
    index: u16,
    /// What it is found by again: the library's own name of it where the system has one, else what people call it.
    id: String,
    name: String,
}

impl Audio {
    pub fn new(factory: PeerConnectionFactory, real: bool) -> Arc<Self> {
        Arc::new(Self {
            factory,
            real,
            held: Mutex::default(),
        })
    }

    pub fn hold(self: &Arc<Self>) -> Hold {
        let mut held = self.held.lock().unwrap();
        held.holds += 1;
        if self.real {
            // Without any device the library goes on in silence.
            self.factory.acquire_platform_adm();
            self.factory.set_adm_playout_enabled(true);
        }
        if !held.looked_at {
            held.looked_at = true;
            let audio = Arc::downgrade(self);
            let thread = std::thread::Builder::new().name("call-devices".into());
            if let Err(error) = thread.spawn(move || look(&audio)) {
                eprintln!("new microphones and cameras are not noticed: {error}");
            }
        }
        Hold(self.clone())
    }

    /// The system's own choice comes first where the library counts it as one more device; it is left out here.
    fn counted(&self, kind: DeviceKind) -> Vec<Counted> {
        let factory = &self.factory;
        let count = match kind {
            DeviceKind::Microphone => factory.recording_devices(),
            _ => factory.playout_devices(),
        };
        (0..u16::try_from(count).unwrap_or(0))
            .map(|index| {
                let (guid, name) = match kind {
                    DeviceKind::Microphone => (
                        factory.recording_device_guid(index),
                        factory.recording_device_name(index),
                    ),
                    _ => (
                        factory.playout_device_guid(index),
                        factory.playout_device_name(index),
                    ),
                };
                // A place in the list changes with every device that comes or goes.
                let known = !guid.is_empty() && !guid.starts_with("index:");
                Counted {
                    index,
                    id: if known { guid } else { name.clone() },
                    name,
                }
            })
            .collect()
    }
    fn system(name: &str) -> bool {
        name.starts_with("default")
    }

    pub fn devices(self: &Arc<Self>) -> Vec<Device> {
        let _hold = self.hold();
        let mut all = Vec::new();
        for kind in [DeviceKind::Microphone, DeviceKind::Speaker] {
            let own = self.counted(kind).into_iter();
            all.extend(
                own.filter(|device| !Self::system(&device.name))
                    .map(|device| Device {
                        kind,
                        id: device.id,
                        name: device.name,
                    }),
            );
        }
        all.extend(camera::list());
        all
    }

    pub fn listen(self: &Arc<Self>, told: Tell<()>) -> Watch {
        let hold = self.hold();
        let mut held = self.held.lock().unwrap();
        held.next += 1;
        let number = held.next;
        held.listeners.push((number, Arc::new(told)));
        drop(held);
        Watch::new(Arc::default(), move || {
            let mut held = hold.0.held.lock().unwrap();
            held.listeners.retain(|(other, _)| *other != number);
            drop(held);
            drop(hold);
        })
    }

    /// The device's place in the library's list, now.
    fn place(&self, kind: DeviceKind, wish: Option<&str>) -> Result<u16, Failure> {
        let all = self.counted(kind);
        let found = match wish {
            Some(id) => all.iter().find(|device| device.id == id),
            None => all.first(),
        };
        found.map(|device| device.index).ok_or(Failure::Missing)
    }

    pub fn microphone(self: &Arc<Self>, wish: Microphone) -> Result<Arc<Captured>, Failure> {
        if !self.real {
            return Err(Failure::Missing);
        }
        let hold = self.hold();
        self.record(wish.device.as_deref())?;
        let end = Arc::<End>::default();
        let mut held = self.held.lock().unwrap();
        held.next += 1;
        let number = held.next;
        held.microphone = Some(Open {
            number,
            device: wish.device,
            end: end.clone(),
        });
        drop(held);
        let track = self.factory.create_device_audio_track(&name("microphone"));
        let track = MediaStreamTrack::Audio(track);
        Ok(Arc::new(Captured::new(
            track,
            Arc::default(),
            end,
            move || {
                let mut held = hold.0.held.lock().unwrap();
                // Another one may have been opened since, on the same device of the library.
                if held
                    .microphone
                    .as_ref()
                    .is_some_and(|it| it.number == number)
                {
                    held.microphone = None;
                    hold.0.factory.stop_recording();
                    hold.0.factory.set_adm_recording_enabled(false);
                }
                drop(held);
                drop(hold);
            },
        )))
    }

    /// Opens a microphone. The library starts one by itself when something is sent, and here it is wanted before.
    fn record(&self, wish: Option<&str>) -> Result<(), Failure> {
        let factory = &self.factory;
        let place = self.place(DeviceKind::Microphone, wish)?;
        factory.set_adm_recording_enabled(true);
        factory.stop_recording();
        if factory.set_recording_device(place)
            && factory.init_recording()
            && factory.start_recording()
        {
            return Ok(());
        }
        factory.set_adm_recording_enabled(false);
        Err(Failure::Busy)
    }

    pub fn speaker(self: &Arc<Self>, wish: Option<&str>) -> Result<(), Failure> {
        let _hold = self.hold();
        self.play_on(wish)?;
        self.held.lock().unwrap().speaker = wish.map(str::to_owned);
        Ok(())
    }
    fn play_on(&self, wish: Option<&str>) -> Result<(), Failure> {
        if !self.real {
            return Ok(());
        }
        let factory = &self.factory;
        let place = self.place(DeviceKind::Speaker, wish)?;
        let playing = factory.playout_is_initialized();
        if playing {
            factory.stop_playout();
        }
        let chosen = factory.set_playout_device(place);
        let goes_on = !playing || (factory.init_playout() && factory.start_playout());
        if chosen && goes_on {
            Ok(())
        } else {
            Err(Failure::Busy)
        }
    }
}

/// Everything that can be chosen, and what the system chooses by itself.
fn seen(audio: &Audio) -> (Vec<String>, [Option<String>; 2]) {
    let mut names = Vec::new();
    let chosen = [DeviceKind::Microphone, DeviceKind::Speaker].map(|kind| {
        let all = audio.counted(kind);
        names.extend(all.iter().map(|device| device.id.clone()));
        all.into_iter().next().map(|device| device.name)
    });
    names.extend(camera::list().into_iter().map(|device| device.id));
    (names, chosen)
}

/// Notices the devices that come and go while somebody uses them.
fn look(audio: &Weak<Audio>) {
    let Some(mut before) = audio.upgrade().map(|audio| seen(&audio)) else {
        return;
    };
    loop {
        std::thread::sleep(LOOKED_AT);
        let Some(audio) = audio.upgrade() else { return };
        let mut held = audio.held.lock().unwrap();
        if held.holds == 0 {
            held.looked_at = false;
            return;
        }
        drop(held);
        let now = seen(&audio);
        if now == before {
            continue;
        }
        let held = audio.held.lock().unwrap();
        let listeners: Vec<_> = held
            .listeners
            .iter()
            .map(|(_, told)| told.clone())
            .collect();
        let open = held.microphone.as_ref();
        let microphone = open.map(|open| (open.device.clone(), open.end.clone()));
        let speaker = held.speaker.clone();
        drop(held);
        match microphone {
            // The one that was chosen is gone: whoever uses it is told, and closes it.
            Some((Some(device), end)) if !now.0.contains(&device) => end.tell(),
            // The system chose another one, and this goes with it.
            Some((None, end)) if now.1[0] != before.1[0] && audio.record(None).is_err() => {
                end.tell();
            }
            _ => {}
        }
        let gone = speaker.is_some_and(|device| !now.0.contains(&device));
        if gone {
            audio.held.lock().unwrap().speaker = None;
        }
        if gone || (audio.held.lock().unwrap().speaker.is_none() && now.1[1] != before.1[1]) {
            let _ = audio.play_on(None);
        }
        before = now;
        for told in listeners {
            told(());
        }
    }
}

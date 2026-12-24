//! The media device as a session wants it, with what looks after its pictures: which of the others' cameras are shown
//! when the computer cannot keep up, and how large one's own is sent when the network is narrow.

use crate::{
    contract::{Consumer, Ice, IceServer, Source, Transport},
    device::{Handlers, MediaDevice, MediaTransport, Produced, Received, Trouble},
    engine::Track,
    gallery::Gallery,
    rtp::{Capabilities, Kind},
    run::Turns,
    session::{Connects, Consumes, Device, Produces, Receives, Sends},
    signaling::Soon,
    uplink,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

/// Updates of a shared screen are few. A short hiccup must not lose a whole one, so it plays a little later.
const SCREEN_DELAY: u32 = 120;
const LOOK: Duration = Duration::from_millis(900);

struct Out(Rc<MediaTransport>, MediaDevice);
struct In {
    transport: Rc<MediaTransport>,
    /// Only a meeting has so many cameras.
    gallery: Option<Rc<Watched>>,
}
struct Watched {
    turns: Turns,
    gallery: RefCell<Gallery>,
    looking: Cell<bool>,
    next: Cell<u64>,
    changed: Rc<dyn Fn()>,
}
struct Playing {
    received: Received,
    place: Option<(u64, Rc<Watched>)>,
}
impl Drop for Playing {
    fn drop(&mut self) {
        self.leave();
    }
}
impl Playing {
    fn leave(&self) {
        if let Some((id, watched)) = &self.place {
            let changed = watched.gallery.borrow_mut().remove(*id);
            if changed {
                let tell = watched.changed.clone();
                watched.turns.spawn(async move { tell() });
            }
        }
    }
}

/// From 0 to 1. Only spreads what many devices would do at the same moment.
fn random() -> f64 {
    let bytes = ows_client::random::<2>();
    let sum = bytes
        .bytes()
        .fold(0u32, |sum, byte| sum * 31 + u32::from(byte));
    f64::from(sum % 1000) / 1000.
}

impl Watched {
    /// Looks at the first camera about once a second, for as long as there are several.
    fn look(self: &Rc<Self>, transport: &Rc<MediaTransport>) {
        if self.gallery.borrow().cameras() < 2 || self.looking.replace(true) {
            return;
        }
        let (watched, transport) = (self.clone(), transport.clone());
        self.turns.spawn(async move {
            let first = Duration::from_millis(500).mul_f64(1. + random());
            watched.turns.sleep(first).await;
            while !transport.closed() && watched.gallery.borrow().cameras() >= 2 {
                let statistics = transport.statistics().await.ok();
                if transport.closed() {
                    break;
                }
                let changed = watched.gallery.borrow_mut().update(statistics.as_ref());
                if changed {
                    (watched.changed)();
                }
                watched.turns.sleep(LOOK).await;
            }
            watched.looking.set(false);
        });
    }
}

impl Device for MediaDevice {
    fn load(&self, router: &Capabilities) -> Soon<Result<Capabilities, Trouble>> {
        let (device, router) = (self.clone(), router.clone());
        Box::pin(async move { MediaDevice::load(&device, &router).await })
    }
    fn can_send(&self, kind: Kind) -> bool {
        MediaDevice::can_send(self, kind)
    }
    fn sends(&self, format: &str) -> bool {
        MediaDevice::sends(self, format)
    }
    fn relay(&self) -> bool {
        MediaDevice::relay(self)
    }
    fn sending(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
    ) -> Result<Rc<dyn Sends>, Trouble> {
        let transport = self.transport(description, handlers)?;
        Ok(Rc::new(Out(transport, self.clone())))
    }
    fn receiving(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
        held: Rc<dyn Fn()>,
    ) -> Result<Rc<dyn Receives>, Trouble> {
        let gallery = self.meeting().then(|| {
            Rc::new(Watched {
                turns: self.turns().clone(),
                gallery: RefCell::default(),
                looking: Cell::new(false),
                next: Cell::new(0),
                changed: held,
            })
        });
        Ok(Rc::new(In {
            transport: self.transport(description, handlers)?,
            gallery,
        }))
    }
}

impl Connects for Out {
    fn restart(&self, ice: Ice, servers: Option<Vec<IceServer>>) -> Soon<Result<(), Trouble>> {
        let transport = self.0.clone();
        Box::pin(async move { transport.restart(ice, servers, true).await })
    }
    fn close(&self) {
        self.0.close();
    }
}
impl Sends for Out {
    fn produce(
        &self,
        track: Arc<dyn Track>,
        source: Source,
        formats: Vec<String>,
    ) -> Soon<Result<Rc<dyn Produces>, Trouble>> {
        let (transport, device) = (self.0.clone(), self.1.clone());
        Box::pin(async move {
            let produced = transport.produce(track, source, &formats).await?;
            if source == Source::Camera && device.meeting() {
                uplink::watch(device.turns(), &produced, random);
            }
            Ok(Rc::new(Going(produced)) as Rc<dyn Produces>)
        })
    }
}
struct Going(Rc<Produced>);
impl Produces for Going {
    fn format(&self) -> String {
        self.0.format().to_owned()
    }
    fn pause(&self) {
        self.0.pause();
    }
    fn resume(&self) {
        self.0.resume();
    }
    fn replace(&self, track: Arc<dyn Track>) -> Soon<Result<(), Trouble>> {
        let produced = self.0.clone();
        Box::pin(async move { produced.replace(track).await })
    }
    fn close(&self) {
        self.0.close();
    }
}

impl Connects for In {
    fn restart(&self, ice: Ice, servers: Option<Vec<IceServer>>) -> Soon<Result<(), Trouble>> {
        let transport = self.transport.clone();
        Box::pin(async move { transport.restart(ice, servers, false).await })
    }
    fn close(&self) {
        self.transport.close();
    }
}
impl Receives for In {
    fn consume(&self, consumer: Consumer) -> Soon<Result<Rc<dyn Consumes>, Trouble>> {
        let (transport, gallery) = (self.transport.clone(), self.gallery.clone());
        Box::pin(async move {
            let source = consumer.source;
            let received = transport.consume(consumer).await?;
            if source == Source::Screen && gallery.is_some() {
                received.delay(SCREEN_DELAY);
            }
            let place = gallery.filter(|_| source == Source::Camera).map(|watched| {
                let id = watched.next.replace(watched.next.get() + 1);
                let track = received.track.clone();
                watched.gallery.borrow_mut().add(id, track);
                watched.look(&transport);
                (id, watched)
            });
            Ok(Rc::new(Playing { received, place }) as Rc<dyn Consumes>)
        })
    }
}
impl Consumes for Playing {
    fn track(&self) -> Arc<dyn Track> {
        self.received.track.clone()
    }
    fn held(&self) -> bool {
        let place = self.place.as_ref();
        place.is_some_and(|(id, watched)| watched.gallery.borrow().held(*id))
    }
    fn close(&self) {
        self.leave();
        self.received.close();
    }
}

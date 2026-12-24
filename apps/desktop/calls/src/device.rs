//! The media device of a call: it turns what the server says of transports and formats into the media library's
//! connections. It is what mediasoup-client is for the page, with the page's own adapter
//! (`modules/meet/client/call/device.ts`) on top, and makes the same calls in the same order: `tests/negotiation.rs`
//! holds the two together.
//!
//! - There are two connections, one that sends and one that receives. Each asks the server to connect it when it is
//!   first used, and is negotiated one step after the other.
//! - A track that is handed in stays its owner's: nothing here stops one.

use crate::{
    contract::{Consumer, Dtls, Ice, IceServer, Source, Transport},
    engine::{
        Connection, Described, Engine, Failure, Later, Sending, State, Statistics, Track,
        Transceiver,
    },
    layers::{self, Profile},
    remote::{Offered, Remote},
    rtp::{self, Capabilities, Codec, Encoding, Kind, Sent, Shared},
    run::{Queue, Turns},
    sdp::Description,
    signaling::Soon,
};
use ows_client::random;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

/// Why a track is neither sent nor received.
#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    /// This device has no format for it.
    Unsupported,
    /// What the server answered.
    Refused(crate::contract::Refused),
    Failed(String),
}
impl From<Failure> for Trouble {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure.to_string())
    }
}
impl From<String> for Trouble {
    fn from(why: String) -> Self {
        Self::Failed(why)
    }
}

/// What a transport asks of the session, and what it tells it about itself.
pub trait Handlers {
    fn connect(&self, dtls: Dtls) -> Soon<Result<(), Trouble>>;
    /// Asks the server for a producer, and answers its id. A receiving transport never does.
    fn produce(&self, source: Source, sent: Sent) -> Soon<Result<String, Trouble>>;
    fn state(&self, state: State);
}

struct Loaded {
    /// What the router speaks, as the last matching left it.
    router: Capabilities,
    receives: Capabilities,
    sends: Capabilities,
}

/// This device in one call.
#[derive(Clone)]
pub struct MediaDevice(Rc<Inner>);
struct Inner {
    engine: Arc<dyn Engine>,
    turns: Turns,
    servers: Vec<IceServer>,
    relay_only: Cell<bool>,
    /// A meeting's cameras are sent in two sizes, and its voices before its pictures.
    meeting: bool,
    cores: usize,
    loaded: RefCell<Option<Loaded>>,
}

impl MediaDevice {
    pub fn new(
        engine: Arc<dyn Engine>,
        turns: Turns,
        servers: Vec<IceServer>,
        meeting: bool,
    ) -> Self {
        Self::with_cores(engine, turns, servers, meeting, cores())
    }

    pub fn with_cores(
        engine: Arc<dyn Engine>,
        turns: Turns,
        servers: Vec<IceServer>,
        meeting: bool,
        cores: usize,
    ) -> Self {
        Self(Rc::new(Inner {
            engine,
            turns,
            servers,
            relay_only: Cell::new(false),
            meeting,
            cores,
            loaded: RefCell::default(),
        }))
    }

    pub(crate) fn meeting(&self) -> bool {
        self.0.meeting
    }
    pub(crate) fn turns(&self) -> &Turns {
        &self.0.turns
    }

    /// Takes what the call's router speaks, and answers what this device can receive.
    pub async fn load(&self, router: &Capabilities) -> Result<Capabilities, Trouble> {
        if let Some(loaded) = &*self.0.loaded.borrow() {
            return Ok(loaded.receives.clone());
        }
        let mut router = router.clone();
        rtp::normalize(&mut router)?;
        let mut receives = self.native(false).await?;
        let mut sends = self.native(true).await?;
        let receives = rtp::shared(&mut receives, &mut router).capabilities(false);
        let sends = rtp::shared(&mut sends, &mut router).capabilities(true);
        *self.0.loaded.borrow_mut() = Some(Loaded {
            router,
            receives: receives.clone(),
            sends,
        });
        Ok(receives)
    }

    /// Everything the library can send, or receive, from an offer that is never used.
    async fn native(&self, sends: bool) -> Result<Capabilities, Trouble> {
        let connection = self.0.engine.connection(&[], false, Box::new(|_| {}))?;
        let every = Encoding {
            scalability_mode: Some("L3T3".into()),
            ..Encoding::default()
        };
        let offer = async {
            connection.add(Sending::Any(Kind::Audio), sends, "", &[])?;
            connection.add(Sending::Any(Kind::Video), sends, "", &[every])?;
            connection.offer(false).await
        };
        let offer = offer.await;
        connection.close();
        let mut own = Description::read(&offer?).capabilities()?;
        let without = self.0.engine.without();
        own.codecs.retain(|codec| {
            let mut without = without.iter();
            !without.any(|name| name.eq_ignore_ascii_case(&codec.mime_type))
        });
        Ok(own)
    }

    /// Whether this device can send in a format, as `video/vp8`.
    pub fn sends(&self, format: &str) -> bool {
        let loaded = self.0.loaded.borrow();
        let mut codecs = loaded.iter().flat_map(|loaded| &loaded.sends.codecs);
        codecs.any(|codec| codec.mime_type.eq_ignore_ascii_case(format))
    }
    pub fn can_send(&self, kind: Kind) -> bool {
        let loaded = self.0.loaded.borrow();
        loaded
            .as_ref()
            .is_some_and(|loaded| rtp::can_send(kind, &loaded.sends))
    }

    /// Goes through a relay from now on, where there is one and it did not already.
    pub fn relay(&self) -> bool {
        self.0.servers.iter().any(IceServer::relays) && !self.0.relay_only.replace(true)
    }

    fn shared(&self, offered: &mut Capabilities) -> Result<Shared, Trouble> {
        let mut loaded = self.0.loaded.borrow_mut();
        let loaded = loaded
            .as_mut()
            .ok_or("nothing is known of the call yet".to_owned())?;
        Ok(rtp::shared(offered, &mut loaded.router))
    }

    pub fn transport(
        &self,
        description: &Transport,
        handlers: Rc<dyn Handlers>,
    ) -> Result<Rc<MediaTransport>, Trouble> {
        let (tell, mut told) = futures_channel::mpsc::unbounded();
        let connection = self.0.engine.connection(
            &self.0.servers,
            self.0.relay_only.get(),
            Box::new(move |state| {
                let _ = tell.unbounded_send(state);
            }),
        )?;
        let hears = Rc::downgrade(&handlers);
        self.0.turns.spawn(async move {
            use futures_util::StreamExt;
            while let Some(state) = told.next().await {
                let Some(handlers) = hears.upgrade() else {
                    return;
                };
                handlers.state(state);
            }
        });
        let dtls = &description.dtls_parameters;
        Ok(Rc::new(MediaTransport {
            device: self.clone(),
            connection,
            handlers,
            role: match dtls.role.as_deref() {
                Some("client") => "server",
                _ => "client",
            },
            remote: RefCell::new(Remote::new(
                description.ice_parameters.clone(),
                description.ice_candidates.clone(),
                dtls.clone(),
            )),
            stream: random::<16>().replace('_', "-"),
            ready: Cell::new(false),
            closed: Cell::new(false),
            steps: Queue::default(),
            sections: RefCell::default(),
            waiting: RefCell::default(),
            ending: RefCell::default(),
            probed: Cell::new(false),
        }))
    }
}

/// The processors of this computer: with few of them a camera is sent in one size.
fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

type Section = (String, Arc<dyn Transceiver>);
type Wanted = (
    Consumer,
    futures_channel::oneshot::Sender<Result<Received, Trouble>>,
);

/// One connection of a call. It either sends or receives.
pub struct MediaTransport {
    device: MediaDevice,
    connection: Arc<dyn Connection>,
    handlers: Rc<dyn Handlers>,
    /// The part this side takes when the connection is made.
    role: &'static str,
    remote: RefCell<Remote>,
    /// The stream all tracks of this device belong to.
    stream: String,
    /// The server knows how this side proves who it is.
    ready: Cell<bool>,
    closed: Cell<bool>,
    steps: Queue,
    sections: RefCell<Vec<Section>>,
    /// Tracks that are asked for together are negotiated together.
    waiting: RefCell<Vec<Wanted>>,
    ending: RefCell<Vec<String>>,
    /// Whether the empty track the server measures the network with is there.
    probed: Cell<bool>,
}

/// A track that is sent.
pub struct Produced {
    pub id: String,
    pub sent: Sent,
    transport: Rc<MediaTransport>,
    mid: String,
    transceiver: Arc<dyn Transceiver>,
    track: RefCell<Arc<dyn Track>>,
    paused: Cell<bool>,
    closed: Cell<bool>,
}

/// A track that is received.
pub struct Received {
    pub track: Arc<dyn Track>,
    transport: Rc<MediaTransport>,
    mid: String,
    transceiver: Arc<dyn Transceiver>,
    closed: Cell<bool>,
}

impl MediaTransport {
    fn open(&self) -> Result<(), Trouble> {
        if self.closed.get() {
            return Err(Trouble::Failed("the connection was given up".into()));
        }
        Ok(())
    }

    pub fn close(&self) {
        if self.closed.replace(true) {
            return;
        }
        self.waiting.take();
        self.sections.take();
        self.connection.close();
    }
    pub fn closed(&self) -> bool {
        self.closed.get()
    }

    pub fn statistics(&self) -> Later<Statistics> {
        self.connection.statistics()
    }

    /// The server learns how this side proves who it is, once, before anything is sent.
    async fn connect(&self, local: &Description) -> Result<(), Trouble> {
        if self.ready.get() {
            return Ok(());
        }
        let dtls = local.dtls(self.role)?;
        let other = if self.role == "client" {
            "server"
        } else {
            "client"
        };
        self.remote.borrow_mut().take_role(other);
        self.handlers.connect(dtls).await?;
        self.ready.set(true);
        Ok(())
    }

    fn answer(&self) -> Described {
        Described::Answer(self.remote.borrow_mut().write())
    }
    fn offer(&self) -> Described {
        Described::Offer(self.remote.borrow_mut().write())
    }

    /// This side offers and the server's side answers.
    async fn offer_again(&self, restart: bool) -> Result<(), Trouble> {
        let offer = self.connection.offer(restart).await?;
        self.connection.set_local(Described::Offer(offer)).await?;
        self.connection.set_remote(self.answer()).await?;
        Ok(())
    }
    /// The server's side offers and this side answers.
    async fn answer_again(&self) -> Result<(), Trouble> {
        self.connection.set_remote(self.offer()).await?;
        let answer = self.connection.answer().await?;
        self.connection.set_local(Described::Answer(answer)).await?;
        Ok(())
    }

    /// Goes on over another way: the server's new parameters, and the servers to look for a way with from now on.
    pub async fn restart(
        &self,
        ice: Ice,
        servers: Option<Vec<IceServer>>,
        sends: bool,
    ) -> Result<(), Trouble> {
        self.open()?;
        self.steps
            .step(async {
                self.open()?;
                if let Some(servers) = servers.filter(|servers| !servers.is_empty()) {
                    let relay_only = self.device.0.relay_only.get();
                    self.connection.configure(&servers, relay_only)?;
                }
                self.remote.borrow_mut().restart(ice);
                match (self.ready.get(), sends) {
                    (false, _) => Ok(()),
                    (true, true) => self.offer_again(true).await,
                    (true, false) => self.answer_again().await,
                }
            })
            .await
    }

    /// Sends a track. The server is asked to connect the transport when it is first used, and for the producer.
    /// A picture goes out in one of `formats`, which every device of the call can show.
    pub async fn produce(
        self: &Rc<Self>,
        track: Arc<dyn Track>,
        source: Source,
        formats: &[String],
    ) -> Result<Rc<Produced>, Trouble> {
        self.open()?;
        let kind = track.kind();
        if !self.device.can_send(kind) {
            return Err(Trouble::Unsupported);
        }
        if track.ended() {
            return Err(Trouble::Failed("the track ended".into()));
        }
        let profile = {
            let loaded = self.device.0.loaded.borrow();
            let codecs = loaded
                .as_ref()
                .map_or(&[][..], |loaded| &loaded.sends.codecs);
            let codecs = layers::shared(codecs, formats);
            let size = track.size().unwrap_or_default();
            let profile = match source {
                _ if !self.device.0.meeting => None,
                Source::Camera => layers::camera(&codecs, size, self.device.0.cores),
                _ => Some(layers::first()),
            };
            let mut profile = profile.unwrap_or_default();
            if profile.codec.is_none() && kind == Kind::Video {
                profile.codec = codecs.into_iter().find(|codec| codec.kind == kind);
            }
            profile
        };
        let this = self.clone();
        self.steps
            .step(async move {
                this.open()?;
                let (mid, transceiver, sent) = this.send(&track, profile).await?;
                match this.handlers.produce(source, sent.clone()).await {
                    Ok(id) => Ok(Rc::new(Produced {
                        id,
                        sent,
                        transport: this.clone(),
                        mid,
                        transceiver,
                        track: RefCell::new(track),
                        paused: Cell::new(false),
                        closed: Cell::new(false),
                    })),
                    Err(trouble) => {
                        // What the server did not take is not sent. The reason that counts is the server's.
                        let _ = this.stop_sending(&mid).await;
                        Err(trouble)
                    }
                }
            })
            .await
    }

    async fn send(
        &self,
        track: &Arc<dyn Track>,
        profile: Profile,
    ) -> Result<(String, Arc<dyn Transceiver>, Sent), Trouble> {
        let mut encodings = profile.encodings;
        if encodings.len() > 1 {
            // The same steps in every size: the library would take three where none are named.
            let layers = encodings.iter().map(|encoding| {
                encoding
                    .scalability_mode
                    .as_deref()
                    .map_or(3, rtp::temporal_layers)
            });
            let layers = layers.max().unwrap_or(1).max(1);
            for (index, encoding) in encodings.iter_mut().enumerate() {
                encoding.rid = Some(format!("r{index}"));
                encoding.scalability_mode = Some(format!("L1T{layers}"));
            }
        }
        let what = Sending::Track(track.clone());
        let transceiver = self.connection.add(what, true, &self.stream, &encodings)?;
        let sent = self
            .describe(track, &transceiver, encodings, profile.codec, profile.start)
            .await;
        if sent.is_err() {
            // The connection goes back to what the other side knows, or every later track would fail.
            if self.connection.waits_for_answer() {
                let _ = self.connection.set_local(Described::Rollback).await;
            }
            transceiver.stop();
        }
        let (mid, sent) = sent?;
        self.sections
            .borrow_mut()
            .push((mid.clone(), transceiver.clone()));
        Ok((mid, transceiver, sent))
    }

    async fn describe(
        &self,
        track: &Arc<dyn Track>,
        transceiver: &Arc<dyn Transceiver>,
        given: Vec<Encoding>,
        codec: Option<Codec>,
        start: Option<u32>,
    ) -> Result<(String, Sent), Trouble> {
        let kind = track.kind();
        let (at, reuses) = self.remote.borrow().next();
        let offer = self.connection.offer(false).await?;
        let local = Description::read(&offer);
        if local.mixes_extensions() {
            self.remote.borrow_mut().mix_extensions();
        }
        let shared = self.device.shared(&mut local.capabilities()?)?;
        let (mut sent, mut answer) = (shared.sending(kind), shared.answering(kind));
        for formats in [&mut sent, &mut answer] {
            let all = std::mem::take(&mut formats.codecs);
            formats.codecs = rtp::chosen(all, codec.as_ref()).ok_or(Trouble::Unsupported)?;
        }
        self.connect(&local).await?;
        self.connection.set_local(Described::Offer(offer)).await?;
        let mid = transceiver
            .mid()
            .ok_or("the section has no name".to_owned())?;
        let local = Description::read(&self.connection.local().unwrap_or_default());
        let section = local
            .sections
            .get(at)
            .ok_or("the section is not in the description".to_owned())?;
        sent.mid = Some(mid.clone());
        sent.rtcp.cname = Some(section.cname());
        sent.msid = Some(format!("{} {}", self.stream, track.id()));
        sent.encodings = match given.len() {
            0 => section.encodings(&sent.codecs)?,
            1 => {
                let mut found = section.encodings(&sent.codecs)?;
                if let (Some(first), Some(given)) = (found.first_mut(), given.into_iter().next()) {
                    *first = Encoding {
                        ssrc: first.ssrc,
                        rtx: first.rtx,
                        ..given
                    };
                }
                found
            }
            _ => given,
        };
        self.remote
            .borrow_mut()
            .send(section, reuses.as_deref(), &answer, start);
        self.connection.set_remote(self.answer()).await?;
        rtp::normalize_sent(&mut sent)?;
        Ok((mid, sent))
    }

    async fn stop_sending(&self, mid: &str) -> Result<(), Trouble> {
        if self.closed.get() {
            return Ok(());
        }
        let at = self
            .sections
            .borrow()
            .iter()
            .position(|(known, _)| known == mid);
        let Some(at) = at else { return Ok(()) };
        let (_, transceiver) = self.sections.borrow_mut().remove(at);
        self.connection.remove(&*transceiver)?;
        if self.remote.borrow_mut().close(mid)? {
            transceiver.stop();
        }
        self.offer_again(false).await
    }

    /// Receives a track the server sends to this device. Several that are asked for at once are set up at once.
    pub async fn consume(self: &Rc<Self>, consumer: Consumer) -> Result<Received, Trouble> {
        self.open()?;
        {
            let loaded = self.device.0.loaded.borrow();
            let receives = loaded.as_ref().map(|loaded| &loaded.receives);
            if !receives.is_some_and(|own| rtp::can_receive(&consumer.rtp_parameters, own)) {
                return Err(Trouble::Unsupported);
            }
        }
        let (tell, told) = futures_channel::oneshot::channel();
        self.waiting.borrow_mut().push((consumer, tell));
        let this = self.clone();
        self.device.0.turns.spawn(async move {
            // Whoever else asks in this turn goes with it.
            crate::run::yielded().await;
            let step = this.steps.step(this.clone().take());
            step.await;
        });
        told.await
            .unwrap_or_else(|_| Err(Trouble::Failed("the connection was given up".into())))
    }

    async fn take(self: Rc<Self>) {
        let mut wanted = self.waiting.take();
        for (consumer, _) in &mut wanted {
            let sent = &mut consumer.rtp_parameters;
            if rtp::normalize_sent(sent).is_err() {
                sent.codecs.clear();
            }
        }
        if wanted.is_empty() || self.closed.get() {
            return;
        }
        let consumers: Vec<&Consumer> = wanted.iter().map(|(consumer, _)| consumer).collect();
        let offered: Vec<_> = consumers
            .iter()
            .map(|consumer| {
                (
                    consumer.id.as_str(),
                    consumer.kind,
                    &consumer.rtp_parameters,
                )
            })
            .collect();
        let video = consumers
            .iter()
            .find(|consumer| consumer.kind == Kind::Video)
            .and_then(|consumer| rtp::probe(&consumer.rtp_parameters));
        match self.receive(&offered).await {
            Ok(sections) => {
                for ((_, tell), (mid, transceiver)) in wanted.into_iter().zip(sections) {
                    let _ = tell.send(Ok(Received {
                        track: transceiver.received(),
                        transport: self.clone(),
                        mid,
                        transceiver,
                        closed: Cell::new(false),
                    }));
                }
            }
            Err(trouble) => {
                for (_, tell) in wanted {
                    let _ = tell.send(Err(trouble.clone()));
                }
                return;
            }
        }
        // The server measures what the network carries with packets of a track that shows nothing.
        if let Some(probe) = video.filter(|_| !self.probed.get())
            && self
                .receive(&[("probator", Kind::Video, &probe)])
                .await
                .is_ok()
        {
            self.probed.set(true);
        }
    }

    async fn receive(&self, offered: &[(&str, Kind, &Sent)]) -> Result<Vec<Section>, Trouble> {
        self.open()?;
        let mids: Vec<String> = offered
            .iter()
            .map(|(_, _, sent)| {
                let next = || self.sections.borrow().len().to_string();
                sent.mid.clone().unwrap_or_else(next)
            })
            .collect();
        for ((id, kind, sent), mid) in offered.iter().zip(&mids) {
            let stream = sent.msid.as_deref();
            let stream = stream.and_then(|msid| msid.split_whitespace().next());
            self.remote.borrow_mut().receive(&Offered {
                mid,
                kind: *kind,
                sent,
                stream: stream.or(sent.rtcp.cname.as_deref()).unwrap_or("-"),
                track: id,
            });
        }
        self.connection.set_remote(self.offer()).await?;
        let mut local = Description::read(&self.connection.answer().await?);
        for ((_, _, sent), mid) in offered.iter().zip(&mids) {
            if let Some(section) = local.section_mut(mid) {
                section.answer_stereo(sent);
            }
        }
        self.connect(&local).await?;
        self.connection
            .set_local(Described::Answer(local.write()))
            .await?;
        let all = self.connection.transceivers();
        let mut made = vec![];
        for mid in mids {
            let transceiver = all
                .iter()
                .find(|transceiver| transceiver.mid().as_ref() == Some(&mid))
                .ok_or("a track has no section".to_owned())?;
            made.push((mid, transceiver.clone()));
        }
        self.sections.borrow_mut().extend(made.iter().cloned());
        Ok(made)
    }

    /// Gives up a track that was received, with the others that end in this turn.
    fn stop_receiving(self: &Rc<Self>, mid: String) {
        if self.closed.get() {
            return;
        }
        self.ending.borrow_mut().push(mid);
        let this = self.clone();
        self.device.0.turns.spawn(async move {
            crate::run::yielded().await;
            let step = this.steps.step(async {
                let mids = this.ending.take();
                if mids.is_empty() || this.closed.get() {
                    return;
                }
                for mid in &mids {
                    let _ = this.remote.borrow_mut().close(mid);
                }
                let _ = this.answer_again().await;
                this.sections
                    .borrow_mut()
                    .retain(|(mid, _)| !mids.contains(mid));
            });
            step.await;
        });
    }
}

impl Produced {
    /// Sends silence, or black, from this moment.
    pub fn pause(&self) {
        self.paused.set(true);
        self.track.borrow().enable(false);
    }
    pub fn resume(&self) {
        self.paused.set(false);
        self.track.borrow().enable(true);
    }
    pub fn paused(&self) -> bool {
        self.paused.get()
    }

    /// Sends another track from the same place, as when another camera is chosen.
    pub async fn replace(&self, track: Arc<dyn Track>) -> Result<(), Trouble> {
        self.transport.open()?;
        if self.closed.get() || track.ended() {
            return Err(Trouble::Failed("the track ended".into()));
        }
        self.transport
            .steps
            .step(async {
                self.transport.open()?;
                self.transceiver.replace(track.clone())?;
                track.enable(!self.paused.get());
                *self.track.borrow_mut() = track;
                Ok(())
            })
            .await
    }

    pub fn close(&self) {
        if self.closed.replace(true) || self.transport.closed.get() {
            return;
        }
        let (transport, mid) = (self.transport.clone(), self.mid.clone());
        let step = transport.steps.step({
            let transport = transport.clone();
            async move {
                let _ = transport.stop_sending(&mid).await;
            }
        });
        transport.device.0.turns.spawn(step);
    }
    pub fn closed(&self) -> bool {
        self.closed.get() || self.transport.closed.get()
    }
    /// The format it goes out in, as `video/VP8`.
    pub fn format(&self) -> &str {
        let codec = self.sent.codecs.first();
        codec.map_or("", |codec| &codec.mime_type)
    }
    pub fn mid(&self) -> &str {
        &self.mid
    }
    pub fn encodings(&self) -> Vec<Encoding> {
        self.transceiver.encodings()
    }
    pub fn set_encodings(&self, encodings: Vec<Encoding>) -> Result<(), Failure> {
        self.transceiver.set_encodings(encodings)
    }
    pub fn statistics(&self) -> Later<Statistics> {
        self.transport.statistics()
    }
}

impl Received {
    pub fn close(&self) {
        if !self.closed.replace(true) {
            self.transport.stop_receiving(self.mid.clone());
        }
    }
    pub fn delay(&self, milliseconds: u32) {
        self.transceiver.delay(milliseconds);
    }
}

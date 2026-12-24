//! The line to the server and the connections of the media: opening them, and what is done when one is lost.

use super::*;

impl Inner {
    /// Whether this is still the line of the session.
    pub(super) fn on(&self, channel: &Channel) -> bool {
        let known = self.known.borrow();
        known
            .channel
            .as_ref()
            .is_some_and(|now| now.number == channel.number)
    }

    pub(super) async fn connect(
        self: &Rc<Self>,
        grant: String,
        epoch: u64,
        resume: bool,
    ) -> Result<(), Trouble> {
        let number = self.number();
        let weak = Rc::downgrade(self);
        let place = Place {
            epoch,
            ..self.options.place.clone()
        };
        let line = (self.options.dial)(
            place,
            Rc::new(move |said| {
                let Some(inner) = weak.upgrade() else { return };
                let current = inner.known.borrow().channel.as_ref().map(|it| it.number);
                if current != Some(number) {
                    return;
                }
                match said {
                    Said::Changes { version, changes } => inner.apply(version, changes),
                    Said::Live(messages) => (inner.options.tell)(Told::Live(messages)),
                    Said::Closed(refused) => inner.lost(refused),
                }
            }),
        );
        let channel = Channel { number, line };
        let kept = {
            let mut known = self.known.borrow_mut();
            known.channel = Some(channel.clone());
            resume && known.recv.is_some()
        };
        let payload = if kept {
            json!({ "grant": grant, "resume": true })
        } else {
            json!({ "grant": grant })
        };
        let snapshot: Snapshot = read(channel.line.request(Method::Open, payload).await?)?;
        let whole = {
            let known = self.known.borrow();
            let own = |id: &str| snapshot.own.transports.iter().any(|it| it.id == id);
            kept && !known.unfinished
                && snapshot.media_epoch == epoch
                && known.recv.as_ref().is_some_and(|recv| own(&recv.id))
                && known.send.as_ref().is_none_or(|send| own(&send.id))
        };
        if !whole {
            self.tear_down();
            return self.negotiate(snapshot).await;
        }
        // The server kept what this device has: only what changed meanwhile is caught up with.
        self.take(&snapshot);
        let gone: Vec<String> = {
            let known = self.known.borrow();
            let there = |id: &str| snapshot.producers.iter().any(|it| it.id == id);
            known
                .received
                .keys()
                .filter(|id| !there(id))
                .cloned()
                .collect()
        };
        for id in gone {
            self.forget(&id);
        }
        self.known.borrow_mut().phase = Phase::Live;
        self.changed();
        for producer in snapshot.producers {
            self.receive(producer, false).await;
        }
        // What failed while signaling was away is restarted now that the server can be asked.
        let broken: Vec<String> = {
            let known = self.known.borrow();
            let broken = known
                .links
                .iter()
                .filter(|(_, link)| **link != Link::Connected);
            broken.map(|(id, _)| id.clone()).collect()
        };
        for id in broken {
            self.renew(&id);
        }
        self.convert().await;
        Ok(())
    }

    pub(super) fn watching(self: &Rc<Self>, id: &str) -> Rc<dyn Handlers> {
        Rc::new(Watching {
            session: Rc::downgrade(self),
            transport: id.to_owned(),
        })
    }

    /// What a transport's own connection says of itself.
    pub(super) fn heard(self: &Rc<Self>, id: &str, link: Link) {
        // A transport that was given up has nothing left to say.
        if !self.known.borrow().current(id) {
            return;
        }
        match link {
            Link::Failed => {
                self.known.borrow_mut().links.insert(id.into(), link);
                self.renew(id);
            }
            Link::Disconnected => {
                let mut known = self.known.borrow_mut();
                known.links.insert(id.into(), link);
                if known.waiting.contains_key(id) || known.restarting.contains_key(id) {
                    return;
                }
                // It may come back by itself. If it does not, it is restarted.
                let (weak, transport) = (Rc::downgrade(self), id.to_owned());
                let timer = self.turns.after(self.options.waits.disconnected, move || {
                    let Some(inner) = weak.upgrade() else { return };
                    let still = {
                        let mut known = inner.known.borrow_mut();
                        known.waiting.remove(&transport);
                        known.links.get(&transport) == Some(&Link::Disconnected)
                    };
                    if still {
                        inner.renew(&transport);
                    }
                });
                known.waiting.insert(id.into(), timer);
            }
            Link::Connected => {
                let mut known = self.known.borrow_mut();
                known.links.insert(id.into(), link);
                if let Some(timer) = known.waiting.remove(id) {
                    self.turns.stop(timer);
                }
                let Some(limit) = known.restarting.remove(id) else {
                    return;
                };
                self.turns.stop(limit);
                let back = known.restarting.is_empty()
                    && known.phase == Phase::Reconnecting
                    && known.channel.is_some();
                if back {
                    known.phase = Phase::Live;
                    drop(known);
                    self.changed();
                }
            }
            Link::New | Link::Connecting | Link::Closed => {}
        }
    }

    /// The device's own connection failed while signaling went on, as when its network changed. ICE is restarted on the
    /// same transport first; where that is not possible or does not bring it back in time, everything is set up anew.
    pub(super) fn renew(self: &Rc<Self>, transport: &str) {
        let (target, channel) = {
            let mut known = self.known.borrow_mut();
            if known.left || known.phase == Phase::Ended || known.restarting.contains_key(transport)
            {
                return;
            }
            let Some(target) = known.connection(transport) else {
                return;
            };
            let at = self.turns.now();
            known
                .restarts
                .retain(|earlier| at - *earlier < RENEW_WINDOW);
            // Signaling is away too: it is restarted once the session is resumed.
            let Some(channel) = known.channel.clone() else {
                return;
            };
            if known.restarts.len() >= RETRIES.len() {
                drop(known);
                return self.rebuild(transport);
            }
            known.restarts.push(at);
            known.phase = Phase::Reconnecting;
            (target, channel)
        };
        self.changed();
        let (weak, id) = (Rc::downgrade(self), transport.to_owned());
        let limit = self.turns.after(self.options.waits.restart, move || {
            let Some(inner) = weak.upgrade() else { return };
            if inner.known.borrow_mut().restarting.remove(&id).is_some() {
                inner.rebuild(&id);
            }
        });
        let mut known = self.known.borrow_mut();
        known.restarting.insert(transport.to_owned(), limit);
        drop(known);
        let (inner, id) = (self.clone(), transport.to_owned());
        self.turns.spawn(async move {
            let restarted = async {
                let payload = json!({ "transport": id });
                let mut answer = channel.line.request(Method::RestartIce, payload).await?;
                let ice: Ice = read(answer["iceParameters"].take())?;
                let servers = answer["iceServers"].take();
                let servers = servers.is_array().then(|| read(servers)).transpose()?;
                target.restart(ice, servers).await
            };
            if restarted.await.is_err() {
                // It could not be restarted: set up anew, unless it was given up meanwhile.
                {
                    let mut known = inner.known.borrow_mut();
                    if known.restarting.get(&id) != Some(&limit) {
                        return;
                    }
                    known.restarting.remove(&id);
                }
                inner.turns.stop(limit);
                inner.rebuild(&id);
            }
        });
    }

    /// Sets the media up anew: the endpoint joins again and opens without `resume`, so that the server closes what it
    /// had, and everything is made again with the tracks that are still captured.
    pub(super) fn rebuild(self: &Rc<Self>, transport: &str) {
        let channel = {
            let mut known = self.known.borrow_mut();
            if known.left || known.phase == Phase::Ended || !known.current(transport) {
                return;
            }
            known.channel.take()
        };
        self.tear_down();
        if let Some(channel) = channel {
            channel.line.close();
        }
        // Where the media cannot be reached at all, setting it up again fails the same way: after as many tries in a
        // minute as a lost connection gets, the session says it is over.
        let at = self.turns.now();
        let over = {
            let mut known = self.known.borrow_mut();
            known
                .renewals
                .retain(|earlier| at - *earlier < RENEW_WINDOW);
            known.renewals.push(at);
            let over = known.renewals.len() > RETRIES.len();
            if over {
                known.phase = Phase::Ended;
                known.reason = None;
            }
            over
        };
        if over {
            return self.changed();
        }
        if let Some(device) = &self.options.device
            && device.relay()
        {
            (self.options.tell)(Told::Relayed);
        }
        self.lost(None);
    }

    pub(super) fn lost(self: &Rc<Self>, refused: Option<Refused>) {
        {
            let mut known = self.known.borrow_mut();
            known.channel = None;
            if known.left {
                return;
            }
            known.phase = match refused {
                Some(_) => Phase::Ended,
                None => Phase::Reconnecting,
            };
            if let Some(refused) = &refused {
                known.reason = Some(refused.message.clone());
            }
        }
        if refused.is_some() {
            self.tear_down();
            return self.changed();
        }
        self.changed();
        let inner = self.clone();
        self.turns.spawn(async move { inner.again().await });
    }

    /// Joins the call again with the same endpoint, after longer and longer waits.
    pub(super) async fn again(self: Rc<Self>) {
        for wait in RETRIES {
            self.turns.sleep(wait).await;
            if self.known.borrow().left {
                return;
            }
            let (grant, epoch) = match (self.options.rejoin)().await {
                Ok(Some(again)) => again,
                Ok(None) => break,
                Err(_) => continue,
            };
            let inner = self.clone();
            let connected = self
                .steps
                .step(async move { inner.connect(grant, epoch, true).await });
            if connected.await.is_ok() {
                return;
            }
        }
        {
            let mut known = self.known.borrow_mut();
            if known.left {
                return;
            }
            known.phase = Phase::Ended;
            known.reason = None;
        }
        self.tear_down();
        self.changed();
    }
}

/// What one transport asks of the session, and tells it.
struct Watching {
    session: Weak<Inner>,
    transport: String,
}
impl Handlers for Watching {
    fn connect(&self, dtls: Dtls) -> Soon<Result<(), Trouble>> {
        let (session, transport) = (self.session.clone(), self.transport.clone());
        Box::pin(async move {
            let session = session.upgrade().ok_or_else(lost)?;
            let payload = json!({ "transport": transport, "dtlsParameters": dtls });
            session.ask(Method::ConnectTransport, payload).await?;
            Ok(())
        })
    }

    fn produce(&self, source: Source, sent: Sent) -> Soon<Result<String, Trouble>> {
        let (session, transport) = (self.session.clone(), self.transport.clone());
        Box::pin(async move {
            let session = session.upgrade().ok_or_else(lost)?;
            let replaced = session.known.borrow_mut().replaced.remove(&source);
            if let Some(replaced) = replaced {
                let payload = json!({ "producer": replaced });
                session.known.borrow_mut().given_up.insert(replaced);
                let _ = session.ask(Method::CloseProducer, payload).await;
                // A host may have stopped it meanwhile: then it does not come back by itself.
                if !session.known.borrow().published.contains_key(&source) {
                    return Err(unavailable());
                }
            }
            let mut payload =
                json!({ "transport": transport, "source": source, "rtpParameters": sent });
            if session.known.borrow().start_paused.contains(&source) {
                payload["paused"] = true.into();
            }
            let mut answer = session.ask(Method::CreateProducer, payload).await?;
            let producer: String = read(answer["producer"].take())?;
            let mut known = session.known.borrow_mut();
            known.made.insert(source, producer.clone());
            Ok(producer)
        })
    }

    fn state(&self, link: Link) {
        if let Some(session) = self.session.upgrade() {
            session.heard(&self.transport, link);
        }
    }
}

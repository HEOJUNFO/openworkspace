//! What the others send: the changes the server tells, and the tracks this device receives because of them.

use super::*;

impl Inner {
    /// Receives a track: the consumer first, then its track from the device, and only then its resume.
    pub(super) async fn receive(&self, producer: Producer, initial: bool) {
        let (onto, channel, number) = {
            let mut known = self.known.borrow_mut();
            let (Some(onto), Some(channel)) = (known.recv.clone(), known.channel.clone()) else {
                return;
            };
            let previous = known.received.get(&producer.id);
            let again = previous.map(|entry| entry.problem);
            // A muted track is negotiated once it speaks. One that is subscribed stays so through short pauses.
            if producer.endpoint == self.options.place.endpoint
                || producer.paused
                || again.is_some_and(|problem| problem != Some(Problem::Limit))
            {
                return;
            }
            if producer.kind == Kind::Video && known.places(producer.source) >= VIDEOS {
                if again.is_none() {
                    let limited = Entry {
                        problem: Some(Problem::Limit),
                        ..Entry::default()
                    };
                    known.received.insert(producer.id.clone(), limited);
                    drop(known);
                    if !initial {
                        self.changed();
                    }
                }
                return;
            }
            let number = self.number();
            let begun = Entry {
                number,
                ..Entry::default()
            };
            known.received.insert(producer.id.clone(), begun);
            (onto, channel, number)
        };
        let (mut asked, mut made) = (None, None);
        let done: Result<(), Trouble> = async {
            let payload = json!({ "transport": onto.id, "producer": producer.id });
            let mut answer = channel
                .line
                .request(Method::CreateConsumer, payload)
                .await?;
            let consumer: Consumer = read(answer["consumer"].take())?;
            let id = consumer.id.clone();
            asked = Some(id.clone());
            let device = onto.transport.consume(consumer).await?;
            made = Some(device.clone());
            let payload = json!({ "consumer": id });
            channel
                .line
                .request(Method::ResumeConsumer, payload)
                .await?;
            // Only what is still wanted is kept: it may have ended, or the media been set up anew, meanwhile.
            let mut known = self.known.borrow_mut();
            if known.still(&producer.id, number) {
                let kept = Entry {
                    number,
                    consumer: asked.take(),
                    device: made.take(),
                    problem: None,
                };
                known.received.insert(producer.id.clone(), kept);
                if producer.kind == Kind::Video {
                    known.playing.insert(producer.id.clone(), producer.source);
                }
            }
            Ok(())
        }
        .await;
        if let Err(trouble) = done {
            let mut known = self.known.borrow_mut();
            // One whose place was taken or given up has nothing to say.
            if known.still(&producer.id, number) {
                let gone = trouble.because("stale_epoch")
                    || matches!(&trouble, Trouble::Refused(refused) if refused.code == "not_found");
                if gone {
                    known.received.remove(&producer.id);
                } else {
                    let problem = match &trouble {
                        Trouble::Unsupported => Problem::UnsupportedCodec,
                        it if it.because("unsupported_codec") => Problem::UnsupportedCodec,
                        it if it.because("limit") => Problem::Limit,
                        _ => Problem::Failed,
                    };
                    let failed = Entry {
                        problem: Some(problem),
                        ..Entry::default()
                    };
                    known.received.insert(producer.id.clone(), failed);
                }
            }
        }
        // What was made and is not kept is given up on both sides, so that no consumer stays behind.
        if let Some(made) = made {
            made.close();
        }
        if let Some(asked) = asked
            && self.on(&channel)
        {
            let payload = json!({ "consumer": asked });
            let _ = channel.line.request(Method::CloseConsumer, payload).await;
        }
        self.changed();
    }

    pub(super) fn apply(self: &Rc<Self>, version: u64, changes: Vec<Change>) {
        for change in changes {
            match change {
                Change::Epoch { media_epoch } => {
                    // Everything of the old epoch is gone at the server: it is set up again from what the call is now.
                    let channel = self.known.borrow().channel.clone();
                    if let Some(channel) = channel {
                        channel.line.follow(media_epoch);
                    }
                    self.tear_down();
                    if self.options.device.is_some() {
                        self.known.borrow_mut().phase = Phase::Reconnecting;
                    }
                    self.sync();
                }
                Change::Producer { producer } => self.listed(producer),
                Change::Removed { producer, reason } => self.removed(&producer, reason),
                Change::ConsumerClosed { consumer, producer } => {
                    let current = {
                        let known = self.known.borrow();
                        let entry = known.received.get(&producer);
                        entry.is_some_and(|entry| entry.consumer.as_ref() == Some(&consumer))
                    };
                    if current {
                        self.forget(&producer);
                    }
                }
                Change::TransportClosed { transport, reason } => {
                    self.transport_closed(&transport, &reason);
                }
                Change::Formats { codecs } => self.share(codecs),
                Change::Call => (self.options.tell)(Told::Call),
                Change::Later => {}
            }
        }
        {
            let mut known = self.known.borrow_mut();
            known.version = known.version.max(version);
        }
        self.changed();
    }

    /// A track that is new, or was muted or unmuted. It keeps its place, so that the grid does not move.
    pub(super) fn listed(self: &Rc<Self>, producer: Producer) {
        let own = {
            let mut known = self.known.borrow_mut();
            let place = known.producers.iter().position(|it| it.id == producer.id);
            match place {
                Some(at) => known.producers[at] = producer.clone(),
                None => known.producers.push(producer.clone()),
            }
            let mine = producer.endpoint == self.options.place.endpoint;
            known
                .published
                .get(&producer.source)
                .filter(|_| mine)
                .cloned()
        };
        // Whether one's own source is muted is this device's to say: the server's word of it may be an older one.
        match own {
            Some(own) => *own.producer.borrow_mut() = producer.id,
            None => self.step(move |inner| async move { inner.receive(producer, false).await }),
        }
    }

    pub(super) fn removed(self: &Rc<Self>, producer: &str, reason: String) {
        let (gone, freed, given_up) = {
            let mut known = self.known.borrow_mut();
            let place = known.producers.iter().position(|it| it.id == producer);
            let gone = place.map(|at| known.producers.remove(at));
            let entry = known.received.get(producer);
            let received = entry.is_some_and(|entry| entry.consumer.is_some());
            // This device closed it and sends the same track in another format. Whoever else stops it stops the track.
            let given_up = known.given_up.remove(producer) && reason == "closed";
            (gone, received, given_up)
        };
        self.forget(producer);
        let Some(gone) = gone else { return };
        if freed && gone.kind == Kind::Video {
            // Cameras and screens have their own places. One that waits may fit now.
            let source = gone.source;
            self.step(move |inner| async move {
                let waiting = inner.known.borrow().producers.clone();
                for candidate in waiting {
                    {
                        let known = inner.known.borrow();
                        let entry = known.received.get(&candidate.id);
                        let limited = entry.and_then(|it| it.problem) == Some(Problem::Limit);
                        if candidate.source != source || candidate.paused || !limited {
                            continue;
                        }
                        if known.places(source) >= VIDEOS {
                            break;
                        }
                    }
                    inner.receive(candidate, false).await;
                }
            });
        }
        let local = self
            .local(gone.source)
            .filter(|_| !given_up && gone.endpoint == self.options.place.endpoint)
            .filter(|local| {
                let producer = local.producer.borrow();
                *producer == gone.id || producer.is_empty()
            });
        if let Some(local) = local {
            // Not by this device's asking: a host stopped it, the rules changed, the seat moved.
            local.device.close();
            let mut known = self.known.borrow_mut();
            known.published.remove(&gone.source);
            if reason != "closed" {
                known.stopped.insert(gone.source, reason);
            }
        }
    }

    pub(super) fn transport_closed(self: &Rc<Self>, transport: &str, reason: &str) {
        let (recv, send) = {
            let mut known = self.known.borrow_mut();
            let recv = known.recv.take_if(|recv| recv.id == transport);
            let send = known.send.take_if(|send| send.id == transport);
            if recv.is_some() {
                known.received.clear();
                known.playing.clear();
                known.phase = Phase::Reconnecting;
            }
            if send.is_some() {
                for source in std::mem::take(&mut known.published).into_keys() {
                    known.stopped.insert(source, reason.to_owned());
                }
            }
            (recv, send)
        };
        if let Some(recv) = recv {
            recv.transport.close();
            self.sync();
        }
        if let Some(send) = send {
            send.transport.close();
        }
    }

    /// A track that is no longer received is given up at the device too.
    pub(super) fn forget(&self, producer: &str) {
        let entry = {
            let mut known = self.known.borrow_mut();
            known.playing.remove(producer);
            known.received.remove(producer)
        };
        if let Some(device) = entry.and_then(|entry| entry.device) {
            device.close();
        }
    }

    pub(super) fn take(&self, snapshot: &Snapshot) {
        let channel = {
            let mut known = self.known.borrow_mut();
            known.producers = snapshot.producers.clone();
            known.actions = snapshot.you.actions.clone();
            known.version = snapshot.media_version;
            known.formats = snapshot.codecs.video.clone();
            known.channel.clone()
        };
        if let Some(channel) = channel {
            channel.line.follow(snapshot.media_epoch);
        }
    }
}

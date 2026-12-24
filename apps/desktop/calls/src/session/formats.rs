//! The formats of the call. Nothing on the way converts a picture, so everyone sends what every device that receives
//! can show. When a running picture is in a format that is no longer among those, it goes out again in one that is:
//! the camera stays on, and nobody is told anything of it.

use super::*;

impl Inner {
    /// What is shared from now on. A format that comes back is for the tracks that are started later.
    pub(super) fn share(self: &Rc<Self>, formats: Formats) {
        self.known.borrow_mut().formats = formats.video;
        self.step(|inner| async move { inner.convert().await });
    }

    /// Sends every picture again whose format the call no longer shares.
    pub(super) async fn convert(self: &Rc<Self>) {
        let Some(device) = &self.options.device else {
            return;
        };
        let leaving: Vec<_> = {
            let known = self.known.borrow();
            let shared = |format: &str| {
                let mut all = known.formats.iter();
                all.any(|shared| shared.eq_ignore_ascii_case(format))
            };
            // Sent again it would be no better where this device has none of them.
            let able = known.formats.iter().any(|format| device.sends(format));
            let ready = able && known.channel.is_some() && known.send.is_some();
            let pictures = known.published.iter().filter(|(source, local)| {
                ready && source.kind() == Kind::Video && !shared(&local.device.format())
            });
            pictures
                .map(|(source, local)| (*source, local.clone()))
                .collect()
        };
        for (source, local) in leaving {
            self.convert_one(source, &local).await;
        }
    }

    async fn convert_one(self: &Rc<Self>, source: Source, local: &Rc<Published>) {
        let number = {
            let mut known = self.known.borrow_mut();
            let still = known.published.get(&source);
            if still.is_none_or(|still| !Rc::ptr_eq(still, local)) {
                return;
            }
            // A device has one producer of a source: the old one is closed right before the new one is asked for.
            let old = local.producer.borrow().clone();
            known.replaced.insert(source, old);
            known.channel.as_ref().map(|channel| channel.number)
        };
        let track = local.track.borrow().clone();
        let made = self.produce(source, track, local.paused.get()).await;
        let mut known = self.known.borrow_mut();
        let closed = known.replaced.remove(&source).is_none();
        if made.is_err() && !closed {
            // Nothing was asked of the server: the old one goes on for whoever can show it.
            return;
        }
        let still = known.published.get(&source);
        if made.is_err() && still.is_some_and(|still| Rc::ptr_eq(still, local)) {
            let same = known.channel.as_ref().map(|channel| channel.number) == number;
            if same && known.send.is_some() {
                known.published.remove(&source);
                known.stopped.insert(source, "failed".into());
            } else {
                // The connection was lost on the way. The track is kept and published when it is set up again.
                known.unfinished = true;
            }
        }
        drop(known);
        local.device.close();
        self.changed();
    }
}

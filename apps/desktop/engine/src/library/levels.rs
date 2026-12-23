//! How loud each sound is. The library says it in its statistics, so a thread reads them five times a second for as
//! long as somebody may look.

use libwebrtc::{peer_connection::PeerConnection, stats::RtcStats};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, Weak},
    time::Duration,
};

/// The sounds a connection receives, by their tracks.
pub type Levels = Mutex<HashMap<String, f32>>;

/// This computer's own sounds. A connection measures them, and the track itself is asked.
static OWN: LazyLock<Levels> = LazyLock::new(Mutex::default);

pub fn of(track: &str) -> f32 {
    OWN.lock().unwrap().get(track).copied().unwrap_or(0.)
}
pub fn forget(track: &str) {
    OWN.lock().unwrap().remove(track);
}

/// Reads the sounds of a connection until the levels are given up.
pub fn follow(peer: PeerConnection) -> Arc<Levels> {
    let levels = Arc::new(Levels::default());
    let kept = Arc::downgrade(&levels);
    let thread = std::thread::Builder::new().name("call-levels".into());
    if let Err(error) = thread.spawn(move || read(&peer, &kept)) {
        eprintln!("no level of a call's sound is shown: {error}");
    }
    levels
}

fn read(peer: &PeerConnection, levels: &Weak<Levels>) {
    while levels.strong_count() > 0 {
        std::thread::sleep(Duration::from_millis(200));
        let rows = super::wait(peer.get_stats()).unwrap_or_default();
        let Some(levels) = levels.upgrade() else {
            return;
        };
        for row in rows {
            match row {
                RtcStats::InboundRtp(row) if row.stream.kind == "audio" => {
                    let level = row.inbound.audio_level as f32;
                    let track = row.inbound.track_identifier;
                    levels.lock().unwrap().insert(track, level);
                }
                RtcStats::MediaSource(row) if row.source.kind == "audio" => {
                    let level = row.audio.audio_level as f32;
                    let track = row.source.track_identifier;
                    OWN.lock().unwrap().insert(track, level);
                }
                _ => {}
            }
        }
    }
}

//! The microphone and the speaker of a tour: somebody who hums, and a clock that says how far a recording is. No device
//! of the computer is opened.

use super::*;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Instant,
};

#[derive(Default)]
pub struct Pretended {
    mute: Option<Mute>,
    /// The microphone goes away after this long.
    goes: Option<Duration>,
}
impl Pretended {
    pub fn without(mute: Mute) -> Self {
        let mute = Some(mute);
        Self { mute, goes: None }
    }
    pub fn that_goes(after: Duration) -> Self {
        let goes = Some(after);
        Self { mute: None, goes }
    }
}

struct Until(Arc<AtomicBool>);
impl Drop for Until {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// A hum that swells and falls away like words do.
fn hum(at: usize) -> i16 {
    let time = at as f32 / RATE as f32;
    let word = (time * 7.).sin().max(0.) * (0.6 + 0.4 * (time * 1.3).sin());
    let tone = (time * 180. * std::f32::consts::TAU).sin();
    (tone * word * 9_000.) as i16
}

impl Sound for Pretended {
    fn listen(&self, told: Box<dyn Fn(Heard) + Send + Sync>) -> Opened<Held> {
        let (answer, opened) = oneshot::channel();
        if let Some(mute) = self.mute.clone() {
            let _ = answer.send(Err(mute));
            return opened;
        }
        let on = Arc::new(AtomicBool::new(true));
        let held: Held = Box::new(Until(on.clone()));
        let goes = self.goes;
        thread::spawn(move || {
            let _ = answer.send(Ok(held));
            let (began, mut at) = (Instant::now(), 0);
            while on.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(20));
                let to = (began.elapsed().as_secs_f32() * RATE as f32) as usize;
                told(Heard::Values((at..to).map(hum).collect()));
                at = to;
                if goes.is_some_and(|goes| began.elapsed() > goes) {
                    return told(Heard::Gone);
                }
            }
        });
        opened
    }

    fn play(&self, sound: Arc<Samples>, from: Duration) -> Opened<Box<dyn Playing>> {
        struct Clock(Instant, Duration, Duration);
        impl Playing for Clock {
            fn at(&self) -> Option<Duration> {
                let at = self.0.elapsed() + self.1;
                (at < self.2).then_some(at)
            }
        }
        let (answer, opened) = oneshot::channel();
        let playing: Box<dyn Playing> = Box::new(Clock(Instant::now(), from, sound.length()));
        let _ = answer.send(match self.mute.clone() {
            Some(Mute::Missing) => Err(Mute::Missing),
            _ => Ok(playing),
        });
        opened
    }
}

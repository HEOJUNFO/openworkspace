//! Which of the others' cameras are shown when this computer cannot keep up with all of them. The first camera is
//! watched: when it stutters for two looks in a row, half of the others are shown as pictures of the person, and then
//! all but the first. They come back in the same steps. Nothing is asked of the server for it, and speech and what is
//! shared are never touched. The numbers are the page's (`modules/meet/client/call/gallery.ts`).

use crate::engine::{ReceivedStatistics, Statistics, Track};
use std::{collections::HashSet, sync::Arc};

#[derive(Clone, Copy, PartialEq)]
enum Health {
    Pressure,
    Clear,
    Uncertain,
    Thumbnail,
}

/// A counter that is missing makes every comparison with it false: it proves nothing.
pub(crate) fn number(counter: Option<impl Into<f64>>) -> f64 {
    counter.map_or(f64::NAN, Into::into)
}
fn count(counter: Option<u64>) -> f64 {
    counter.map_or(f64::NAN, |counter| counter as f64)
}

type Look = (f64, ReceivedStatistics);

fn health(before: Option<&Look>, after: Option<&Look>, had_hd: bool, had_motion: bool) -> Health {
    let (Some((from, before)), Some((to, after))) = (before, after) else {
        return Health::Uncertain;
    };
    let ms = to - from;
    let frames = count(after.frames) - count(before.frames);
    let packets = count(after.packets) - count(before.packets);
    let whole = (400. ..=3000.).contains(&ms) && frames >= 0. && packets > 0.;
    if before.id != after.id || !whole {
        return Health::Uncertain;
    }
    let lost = after.lost.map_or(f64::NAN, |lost| lost as f64)
        - before.lost.map_or(f64::NAN, |lost| lost as f64);
    // Late packets can take a loss back.
    let lost = if lost < 0. { 0. } else { lost };
    let freezes = count(after.freezes) - count(before.freezes);
    let decode = 1000. * (number(after.decoding) - number(before.decoding)) / frames;
    let rate = 1000. * frames / ms;
    let height = number(after.height);
    // A low rate is normal of some cameras. A picture that is kept small on purpose is not stuttering.
    let economy = (360. ..720.).contains(&height);
    let small = height > 0. && height < 360.;
    let fell = (had_hd && small) || (had_motion && rate < if economy { 12. } else { 15. });
    if fell && small && rate >= 4. && freezes == 0. && lost == 0. && decode <= 25. {
        return Health::Thumbnail;
    }
    if frames == 0. || fell || freezes > 0. || lost > (packets + lost) * 0.03 || decode > 35. {
        return Health::Pressure;
    }
    let losing = lost > (packets + lost) * 0.01;
    // How long decoding takes is not always told, and is then no reason against it.
    let slow = decode > 25.;
    if rate >= if economy { 12. } else { 20. } && !losing && !slow {
        return Health::Clear;
    }
    Health::Uncertain
}

/// The cameras of one receiving connection, in the order they came.
#[derive(Default)]
pub struct Gallery {
    cameras: Vec<(u64, Arc<dyn Track>)>,
    held: HashSet<u64>,
    previous: Option<Look>,
    had_hd: bool,
    had_motion: bool,
    level: u8,
    pressure: u32,
    clear: u32,
    unknown: u32,
    stable_low: u32,
}

impl Gallery {
    /// Whether what is shown changed: the same goes for `remove` and `update`.
    pub fn add(&mut self, id: u64, track: Arc<dyn Track>) -> bool {
        self.cameras.push((id, track));
        self.apply(self.level)
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let first = self.cameras.first().is_some_and(|(it, _)| *it == id);
        self.cameras.retain(|(it, _)| *it != id);
        self.held.remove(&id);
        if first || self.cameras.len() < 2 {
            self.previous = None;
            (self.had_hd, self.had_motion) = (false, false);
            (self.pressure, self.clear, self.unknown, self.stable_low) = (0, 0, 0, 0);
        }
        let level = if self.cameras.len() < 2 {
            0
        } else {
            self.level
        };
        self.apply(level)
    }

    pub fn held(&self, id: u64) -> bool {
        self.held.contains(&id)
    }
    pub fn cameras(&self) -> usize {
        self.cameras.len()
    }

    fn apply(&mut self, level: u8) -> bool {
        self.level = level;
        let keep = match level {
            0 => self.cameras.len(),
            1 => self.cameras.len().div_ceil(2),
            _ => 1,
        };
        let mut changed = false;
        for (at, (id, track)) in self.cameras.iter().enumerate() {
            if at < keep {
                if self.held.remove(id) {
                    track.enable(true);
                    changed = true;
                }
            } else if track.enabled() && self.held.insert(*id) {
                // It is still received: asking the server to stop would negotiate every other track again.
                track.enable(false);
                changed = true;
            }
        }
        changed
    }

    /// A look at how the first camera does. None is what a connection answers that could not say.
    pub fn update(&mut self, statistics: Option<&Statistics>) -> bool {
        if self.cameras.len() < 2 {
            return false;
        }
        let first = self.cameras[0].1.id();
        let current = statistics.and_then(|all| {
            let row = all.received.iter().find(|row| row.track == first)?;
            Some((all.at, row.clone()))
        });
        let id = |look: &Option<Look>| look.as_ref().map(|(_, row)| row.id.clone());
        if id(&current) != id(&self.previous) {
            (self.had_hd, self.had_motion) = (false, false);
            (self.pressure, self.clear, self.stable_low) = (0, 0, 0);
        }
        let mut state = health(
            self.previous.as_ref(),
            current.as_ref(),
            self.had_hd,
            self.had_motion,
        );
        if state == Health::Clear {
            self.had_motion = true;
            let height = current.as_ref().and_then(|(_, row)| row.height);
            self.had_hd |= height.is_some_and(|height| height >= 720);
        }
        // Someone who goes on sending only the small picture does not keep every other one away.
        if state == Health::Thumbnail {
            self.stable_low += 1;
            state = if self.stable_low >= 8 {
                Health::Clear
            } else {
                Health::Pressure
            };
        } else {
            self.stable_low = 0;
        }
        self.previous = current;
        let next = |count: u32, is: Health| if state == is { count + 1 } else { 0 };
        self.pressure = next(self.pressure, Health::Pressure);
        self.clear = next(self.clear, Health::Clear);
        self.unknown = next(self.unknown, Health::Uncertain);
        let most = if self.cameras.len() == 2 { 1 } else { 2 };
        if self.pressure >= 2 && self.level < most {
            self.pressure = 0;
            return self.apply(self.level + 1);
        }
        if self.level > 0 && (self.clear >= 2 || self.unknown >= 5) {
            // One clean look counts for the next step too, so that a new loss is seen before the last ones return.
            self.clear = u32::from(self.level == 2 && self.clear >= 2);
            self.unknown = 0;
            return self.apply(self.level - 1);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::{Frame, Tell, Watch},
        rtp::Kind,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    struct Tile(String, AtomicBool);
    impl Track for Tile {
        fn id(&self) -> String {
            self.0.clone()
        }
        fn kind(&self) -> Kind {
            Kind::Video
        }
        fn enabled(&self) -> bool {
            self.1.load(Ordering::Relaxed)
        }
        fn enable(&self, on: bool) {
            self.1.store(on, Ordering::Relaxed);
        }
        fn size(&self) -> Option<(u32, u32)> {
            None
        }
        fn level(&self) -> f32 {
            0.
        }
        fn stop(&self) {}
        fn ended(&self) -> bool {
            false
        }
        fn on_ended(&self, _: Tell<()>) {}
        fn watch(&self, _: Tell<Frame>) -> Watch {
            Watch::none()
        }
    }

    /// Nine cameras, and what the connection says of the first of them, a second later each time.
    struct Grid {
        gallery: Gallery,
        row: ReceivedStatistics,
        at: f64,
        changes: u32,
    }
    impl Grid {
        fn new() -> Self {
            let mut gallery = Gallery::default();
            for at in 0..9 {
                let tile = Tile(format!("cam-{at}"), true.into());
                gallery.add(at, Arc::new(tile));
            }
            let row = ReceivedStatistics {
                id: "row".into(),
                track: "cam-0".into(),
                frames: Some(0),
                freezes: Some(0),
                packets: Some(0),
                lost: Some(0),
                decoding: Some(0.),
                height: Some(720),
                level: None,
            };
            Self {
                gallery,
                row,
                at: 0.,
                changes: 0,
            }
        }
        fn look(&mut self, rate: u64, height: u32, lost: i64, freezes: u64, decode: f64) {
            self.at += 1000.;
            let row = &mut self.row;
            *row.frames.as_mut().unwrap() += rate;
            *row.freezes.as_mut().unwrap() += freezes;
            *row.packets.as_mut().unwrap() += 100;
            *row.lost.as_mut().unwrap() += lost;
            *row.decoding.as_mut().unwrap() += rate as f64 * decode / 1000.;
            row.height = Some(height);
            let all = Statistics {
                at: self.at,
                received: vec![row.clone()],
                ..Statistics::default()
            };
            self.changes += u32::from(self.gallery.update(Some(&all)));
        }
        fn play(&mut self, rate: u64, height: u32) {
            self.look(rate, height, 0, 0, 8.);
        }
        fn held(&self) -> usize {
            self.gallery.held.len()
        }
    }

    #[test]
    fn the_others_yield_after_lasting_loss_and_come_back_in_steps() {
        let mut grid = Grid::new();
        for lost in [0, 8, 0, 8] {
            grid.look(30, 720, lost, 0, 8.);
        }
        assert_eq!(grid.held(), 0, "one bad look is nothing");
        grid.look(30, 720, 8, 0, 8.);
        assert_eq!(grid.held(), 4);
        grid.look(30, 720, 8, 0, 8.);
        grid.look(30, 720, 8, 0, 8.);
        assert_eq!(grid.held(), 8);
        let shown = grid
            .gallery
            .cameras
            .iter()
            .map(|(_, track)| track.enabled());
        assert_eq!(shown.collect::<Vec<_>>()[..2], [true, false]);
        for lost in [0, 8, 0] {
            grid.look(30, 720, lost, 0, 8.);
        }
        assert_eq!(grid.held(), 8);
        grid.play(30, 720);
        assert_eq!(grid.held(), 4);
        grid.play(30, 720);
        assert_eq!((grid.held(), grid.changes), (0, 4));
    }

    #[test]
    fn a_small_steady_picture_does_not_keep_the_others_away() {
        let mut grid = Grid::new();
        grid.play(30, 720);
        grid.play(30, 720);
        for _ in 0..8 {
            grid.play(5, 90);
        }
        assert_eq!(grid.held(), 8);
        grid.look(5, 90, 0, 1, 8.);
        for _ in 0..8 {
            grid.play(5, 90);
        }
        assert_eq!(grid.held(), 8, "a picture that stood still begins again");
        grid.play(5, 90);
        assert_eq!(grid.held(), 4);
        grid.play(5, 90);
        assert_eq!(grid.held(), 0);
    }

    #[test]
    fn a_slow_camera_is_no_trouble_and_silence_gives_the_others_back() {
        let mut grid = Grid::new();
        for _ in 0..5 {
            grid.play(5, 90);
        }
        assert_eq!(grid.held(), 0);
        grid.play(30, 720);
        grid.look(25, 720, 0, 0, 40.);
        grid.look(25, 720, 0, 0, 40.);
        assert_eq!(grid.held(), 4, "decoding takes too long");
        for _ in 0..5 {
            grid.gallery.update(None);
        }
        assert_eq!(grid.held(), 0);
        // The first leaves, and the next one takes its place and is shown.
        grid.gallery.apply(2);
        grid.gallery.remove(0);
        assert!(!grid.gallery.held(1) && grid.held() == 7);
        for id in 1..8 {
            grid.gallery.remove(id);
        }
        assert_eq!((grid.held(), grid.gallery.cameras()), (0, 1));
    }
}

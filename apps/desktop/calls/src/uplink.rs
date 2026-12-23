//! What this device sends of its camera when the way out is narrow. Only the large picture is made smaller or left
//! out for a while: the small one, speech and what is shared go on, and the library still measures the network itself.
//! The rules and numbers are the page's (`modules/meet/client/call/camera-uplink.ts`, `camera-feedback.ts`).

use crate::{
    device::Produced,
    engine::{Limit, SentStatistics, Statistics},
    rtp::Encoding,
    run::Turns,
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    time::Duration,
};

#[derive(Clone, Debug, Default)]
struct Layer {
    id: String,
    at: f64,
    packets: f64,
    waited: f64,
    frames: f64,
    limit: Option<Limit>,
}
#[derive(Clone, Debug, Default)]
struct Sample {
    small: Layer,
    large: Option<Layer>,
    captured: f64,
    available: Option<f64>,
    round_trip: Option<f64>,
}

/// What left between two looks, and how long it waited for it. Counters that do not fit together prove nothing.
fn sent(first: &Layer, last: &Layer) -> Option<(f64, f64)> {
    let elapsed = last.at - first.at;
    let (packets, waited) = (last.packets - first.packets, last.waited - first.waited);
    let whole = elapsed > 0. && elapsed < 3000. && packets >= 0. && waited >= 0.;
    (first.id == last.id && whole).then(|| {
        let queue = if packets > 0. {
            1000. * waited / packets
        } else {
            0.
        };
        (packets, queue)
    })
}

/// Whether the large picture is left out for a while.
struct Hold {
    recovery: u32,
    previous: Option<Sample>,
    pressure: u32,
    dormant: u32,
    clear: u32,
    progressing: u32,
    probed: bool,
    retry_at: Option<f64>,
    required: u32,
}
impl Hold {
    fn new(recovery: u32) -> Self {
        Self {
            recovery,
            previous: None,
            pressure: 0,
            dormant: 0,
            clear: 0,
            progressing: 0,
            probed: false,
            retry_at: None,
            required: recovery,
        }
    }

    /// Whether the large picture is to be sent from now on. Nothing is no change.
    fn decide(&mut self, current: Option<Sample>, limited: bool) -> Option<bool> {
        let first = std::mem::replace(&mut self.previous, current.clone());
        let pair = first.as_ref().zip(current.as_ref());
        let low = pair.and_then(|(first, now)| sent(&first.small, &now.small));
        let larges = pair.and_then(|(first, now)| first.large.as_ref().zip(now.large.as_ref()));
        let high = larges.and_then(|(first, now)| sent(first, now));
        let moving = pair.is_some_and(|(first, now)| now.captured > first.captured);
        let (Some((_, now)), Some(low), true) = (pair, low, moving && (limited || high.is_some()))
        else {
            (self.pressure, self.dormant, self.clear, self.progressing) = (0, 0, 0, 0);
            return None;
        };
        let queued = low.1.max(high.map_or(0., |high| high.1));
        let prompt = now.round_trip.is_none_or(|time| time < 100.);
        let next = |count: u32, holds: bool| if holds { count + 1 } else { 0 };
        if limited {
            // What really leaves decides: a trickle can hold the library's own measure down for ever.
            self.clear = next(self.clear, low.0 > 0. && queued < 40. && prompt);
            if self.clear >= self.required {
                self.clear = 0;
                return Some(true);
            }
            return None;
        }
        let (high, (before, large)) = high.zip(larges)?;
        let idle =
            high.0 == 0. && large.frames == before.frames && large.limit == Some(Limit::Network);
        self.pressure = next(self.pressure, queued >= 100.);
        self.dormant = next(self.dormant, idle && low.0 > 0. && queued < 40. && prompt);
        let flows = high.0 > 0. && queued < 40. && large.frames > before.frames;
        self.progressing = next(self.progressing, flows);
        if self.progressing >= 5 {
            self.probed = false;
            self.retry_at = None;
        }
        let available = now.available.unwrap_or(f64::NAN);
        if self.pressure >= 2 {
            self.required = self.recovery;
            self.retry_at = None;
        } else if !self.probed && self.dormant >= 5 {
            self.required = 1;
            self.retry_at = (available > 0.).then_some(available * 1.5);
        } else if self.dormant >= 20 && self.retry_at.is_some_and(|retry| available >= retry) {
            self.required = 1;
            self.retry_at = None;
        } else {
            return None;
        }
        (self.pressure, self.dormant, self.progressing) = (0, 0, 0);
        self.probed = true;
        Some(false)
    }
}

/// When a picture that was made small may be tried larger, although the network is not measured to be wide: what is
/// kept small keeps the measure small.
struct Recovery {
    required: u32,
    previous: Option<Sample>,
    ready: u32,
    recovered: u32,
    cooldown: u32,
    backoff: u32,
}
impl Recovery {
    fn new(required: u32) -> Self {
        Self {
            required,
            previous: None,
            ready: 0,
            recovered: 0,
            cooldown: 0,
            backoff: 30,
        }
    }

    fn decide(&mut self, level: u8, current: Option<Sample>) -> bool {
        let first = std::mem::replace(&mut self.previous, current.clone());
        let rate = current.as_ref().and_then(|it| it.available);
        let rate = rate.unwrap_or(f64::NAN);
        let flowing = first.zip(current).is_some_and(|(first, now)| {
            let (Some(before), Some(large)) = (&first.large, &now.large) else {
                return false;
            };
            let (Some(high), Some(low)) = (sent(before, large), sent(&first.small, &now.small))
            else {
                return false;
            };
            high.0 > 0.
                && low.0 > 0.
                && high.1.max(low.1) < 40.
                && now.round_trip.is_some_and(|time| time < 40.)
                && large.limit == Some(Limit::None)
                && now.captured > first.captured
                && large.frames > before.frames
        });
        let next = |count: u32, holds: bool| if holds { count + 1 } else { 0 };
        self.recovered = next(self.recovered, flowing && level < 2 && rate >= 900_000.);
        if self.recovered >= 5 {
            self.cooldown = 0;
            self.backoff = 30;
        }
        self.cooldown = self.cooldown.saturating_sub(1);
        let narrow = (450_000. ..900_000.).contains(&rate);
        let ready = self.cooldown == 0 && flowing && level == 2 && narrow;
        self.ready = next(self.ready, ready);
        if self.ready < self.required {
            return false;
        }
        self.ready = 0;
        self.cooldown = self.backoff;
        self.backoff = (self.backoff * 2).min(120);
        true
    }
}

/// How small the large picture is made: 0 as it is, 1 fewer pictures, 2 half the size too. What makes it smaller and
/// what makes it larger again are far apart, so that it does not go back and forth.
#[derive(Default)]
struct Budget {
    pressure: u32,
    relief: u32,
}
impl Budget {
    fn decide(
        &mut self,
        level: u8,
        available: Option<f64>,
        limit: Option<Limit>,
        feedback: Option<f64>,
    ) -> u8 {
        let rate = available.unwrap_or(f64::NAN);
        let busy = limit == Some(Limit::Computer);
        let delayed = feedback.is_some_and(|time| time >= 100.);
        let least = if level == 0 { 1_500_000. } else { 550_000. };
        let constrained = busy || (level == 0 && delayed) || (rate > 0. && rate < least);
        let enough = if level == 2 { 900_000. } else { 1_900_000. };
        let clear = rate >= enough && !busy;
        let next = |count: u32, holds: bool| if holds { count + 1 } else { 0 };
        self.pressure = next(self.pressure, level < 2 && constrained);
        self.relief = next(self.relief, level > 0 && clear && !delayed);
        let dwell = if level == 1 && !busy && rate >= 350_000. {
            4
        } else {
            2
        };
        if self.pressure >= dwell && level < 2 {
            self.pressure = 0;
            return level + 1;
        }
        if self.relief >= 2 && level > 0 {
            self.relief = 0;
            return level - 1;
        }
        level
    }
}

type Answers = Vec<(String, u64, f64)>;

/// How long what was sent took to be answered since the last look, in milliseconds.
fn answered(first: &Answers, last: &Answers) -> Option<f64> {
    let (mut count, mut seconds) = (0, 0.);
    for (id, answers, total) in last {
        let Some((_, before, earlier)) = first.iter().find(|(it, _, _)| it == id) else {
            continue;
        };
        if answers > before && total >= earlier {
            count += answers - before;
            seconds += total - earlier;
        }
    }
    (count > 0).then(|| 1000. * seconds / count as f64)
}

struct Watcher {
    hold: Hold,
    budget: Budget,
    recovery: Recovery,
    level: u8,
    limited: bool,
    release_at: Duration,
    answers: Answers,
    original: Option<Encoding>,
}

const LOOK: Duration = Duration::from_secs(1);

/// Looks after a camera that is sent in two sizes, for as long as it is sent. `random` answers from 0 to 1: devices
/// that recover at the same moment would fill the network again together.
pub fn watch(turns: &Turns, camera: &Rc<Produced>, random: impl Fn() -> f64) {
    let rids: Vec<_> = camera.sent.encodings.iter().map(|it| &it.rid).collect();
    let [Some(low), Some(high)] = rids[..] else {
        return;
    };
    let (low, high) = (low.clone(), high.clone());
    let some = |least: u32, most: f64| least + (random() * most) as u32;
    let watcher = RefCell::new(Watcher {
        hold: Hold::new(some(2, 3.)),
        budget: Budget::default(),
        recovery: Recovery::new(some(12, 12.)),
        level: 0,
        limited: false,
        release_at: Duration::ZERO,
        answers: vec![],
        original: None,
    });
    let first = LOOK + LOOK.mul_f64(random().clamp(0., 1.));
    let (clock, camera): (_, Weak<Produced>) = (turns.clone(), Rc::downgrade(camera));
    turns.spawn(async move {
        clock.sleep(first).await;
        while let Some(camera) = camera.upgrade().filter(|camera| !camera.closed()) {
            let statistics = if camera.paused() {
                None
            } else {
                camera.statistics().await.ok()
            };
            let statistics = statistics.filter(|_| !camera.closed() && !camera.paused());
            let mut watcher = watcher.borrow_mut();
            watcher.look(&camera, (&low, &high), statistics, clock.now());
            drop((watcher, camera));
            clock.sleep(LOOK).await;
        }
    });
}

impl Watcher {
    fn look(
        &mut self,
        camera: &Produced,
        (low, high): (&str, &str),
        statistics: Option<Statistics>,
        now: Duration,
    ) {
        // What is not sent can be missing from the statistics: a hold ends in time even if nothing is said.
        if self.limited && now >= self.release_at {
            self.hold(camera, high, true, now);
            return self.reset();
        }
        let Some(statistics) = statistics else {
            return self.reset();
        };
        let mine = statistics.sent.iter().filter(|row| row.mid == camera.mid());
        let mine: Vec<&SentStatistics> = mine.collect();
        let layer = |rid: &str| {
            let row = mine.iter().find(|row| row.rid.as_deref() == Some(rid))?;
            Some(Layer {
                id: row.id.clone(),
                at: statistics.at,
                packets: row.packets.map_or(f64::NAN, |count| count as f64),
                waited: row.waited.unwrap_or(f64::NAN),
                frames: row.frames.map_or(f64::NAN, |count| count as f64),
                limit: row.limit,
            })
        };
        let (large, small) = (layer(high), layer(low));
        let answers: Answers = mine.iter().filter_map(|row| row.answers.clone()).collect();
        let feedback = answered(&self.answers, &answers);
        self.answers = answers;
        let captured = mine.iter().find_map(|row| row.captured);
        let sample = small.map(|small| Sample {
            small,
            large: large.clone(),
            captured: captured.map_or(f64::NAN, |count| count as f64),
            available: statistics.available,
            round_trip: match statistics.round_trip {
                Some(time) => Some(time.max(feedback.unwrap_or(0.))),
                None => feedback,
            },
        });
        let there = sample.is_some();
        let next = self.hold.decide(sample.clone(), self.limited);
        let Some(large) = large.filter(|_| next.is_none() && !self.limited && there) else {
            self.budget.decide(self.level, None, None, None);
            self.recovery.decide(self.level, None);
            if let Some(send) = next {
                self.hold(camera, high, send, now);
            }
            return;
        };
        let target = self
            .budget
            .decide(self.level, statistics.available, large.limit, feedback);
        let target = if self.recovery.decide(self.level, sample) {
            1
        } else {
            target
        };
        self.adjust(camera, high, target);
    }

    fn reset(&mut self) {
        self.answers.clear();
        self.recovery.decide(self.level, None);
        self.budget.decide(self.level, None, None, None);
        self.hold.decide(None, self.limited);
    }

    /// Sends the large picture again, or leaves it out for at most ten seconds.
    fn hold(&mut self, camera: &Produced, high: &str, send: bool, now: Duration) {
        let mut encodings = camera.encodings();
        let two = encodings.len() == 2;
        let large = encodings
            .iter_mut()
            .find(|it| it.rid.as_deref() == Some(high));
        let Some(large) = large.filter(|_| two) else {
            return;
        };
        if !send && large.active == Some(false) {
            return;
        }
        large.active = Some(send);
        if camera.set_encodings(encodings).is_ok() {
            self.limited = !send;
            self.release_at = now + Duration::from_secs(10);
        }
    }

    fn adjust(&mut self, camera: &Produced, high: &str, level: u8) {
        if level == self.level {
            return;
        }
        let mut encodings = camera.encodings();
        let two = encodings.len() == 2;
        let large = encodings
            .iter_mut()
            .find(|it| it.rid.as_deref() == Some(high));
        let Some(large) = large.filter(|large| two && large.active != Some(false)) else {
            return;
        };
        *large = smaller(self.original.get_or_insert_with(|| large.clone()), level);
        if camera.set_encodings(encodings).is_ok() {
            self.level = level;
        }
    }
}

/// The large picture at a level, from how it was at first.
fn smaller(original: &Encoding, level: u8) -> Encoding {
    let mut now = original.clone();
    if level > 0 {
        let (most, frames) = if level == 1 {
            (780_000, 22.)
        } else {
            (350_000, 15.)
        };
        now.max_bitrate = Some(now.max_bitrate.map_or(most, |set| set.min(most)));
        now.max_framerate = Some(now.max_framerate.map_or(frames, |set| set.min(frames)));
    }
    if level == 2 {
        now.scale_resolution_down_by = Some(now.scale_resolution_down_by.unwrap_or(1.).max(2.));
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a device that sends 30 pictures a second says, a second later each time.
    #[derive(Default)]
    struct Sending {
        time: f64,
        packets: f64,
        frames: f64,
        waited: f64,
    }
    impl Sending {
        fn next(&mut self, queue: f64, idle: bool) -> Sample {
            self.time += 1.;
            if !idle {
                self.packets += 100.;
                self.frames += 30.;
                self.waited += queue / 10.;
            }
            Sample {
                captured: self.time * 30.,
                small: Layer {
                    id: "low".into(),
                    at: self.time * 1000.,
                    packets: self.time * 5.,
                    waited: self.time * 0.005,
                    ..Layer::default()
                },
                large: Some(Layer {
                    id: "hd".into(),
                    at: self.time * 1000.,
                    packets: self.packets,
                    waited: self.waited,
                    frames: self.frames,
                    limit: Some(if idle { Limit::Network } else { Limit::None }),
                }),
                ..Sample::default()
            }
        }
        fn measured(&mut self, available: f64, time: f64) -> Sample {
            Sample {
                available: Some(available),
                round_trip: Some(time),
                ..self.next(1., false)
            }
        }
    }

    #[test]
    fn a_queue_that_lasts_holds_the_large_picture_until_what_leaves_is_prompt() {
        let (mut next, mut hold) = (Sending::default(), Hold::new(3));
        for queue in [0., 150., 5., 150.] {
            assert_eq!(hold.decide(Some(next.next(queue, false)), false), None);
        }
        assert_eq!(
            hold.decide(Some(next.next(150., false)), false),
            Some(false)
        );
        assert_eq!(hold.decide(Some(next.next(1., true)), true), None);
        assert_eq!(
            hold.decide(None, true),
            None,
            "a look without an answer begins again"
        );
        for _ in 0..3 {
            assert_eq!(hold.decide(Some(next.next(1., true)), true), None);
        }
        // What is not sent may be missing from the statistics.
        let mut last = next.next(1., true);
        last.large = None;
        assert_eq!(hold.decide(Some(last), true), Some(true));
    }

    #[test]
    fn a_large_picture_that_stopped_gets_one_push_until_it_flowed_again() {
        let (mut next, mut hold) = (Sending::default(), Hold::new(2));
        hold.decide(Some(next.next(1., false)), false);
        let idle = |next: &mut Sending, hold: &mut Hold, times: usize| {
            for _ in 0..times {
                assert_eq!(hold.decide(Some(next.next(0., true)), false), None);
            }
        };
        idle(&mut next, &mut hold, 4);
        assert_eq!(hold.decide(Some(next.next(0., true)), false), Some(false));
        assert_eq!(hold.decide(Some(next.next(0., true)), true), Some(true));
        idle(&mut next, &mut hold, 12);
        for _ in 0..5 {
            hold.decide(Some(next.next(1., false)), false);
        }
        idle(&mut next, &mut hold, 4);
        assert_eq!(hold.decide(Some(next.next(0., true)), false), Some(false));
        // Counters that begin anew, or belong to something else, never decide anything.
        let mut hold = Hold::new(2);
        for _ in 0..8 {
            let mut other = next.next(150., false);
            other.large.as_mut().unwrap().id = "other".into();
            assert_eq!(hold.decide(Some(other), false), None);
            assert_eq!(hold.decide(Some(next.next(150., false)), false), None);
        }
    }

    #[test]
    fn a_picture_is_made_smaller_and_larger_only_after_several_looks_that_agree() {
        let mut budget = Budget::default();
        let mut look = |level, available, limit, feedback| {
            budget.decide(level, Some(available), limit, feedback)
        };
        assert_eq!(look(0, 800_000., None, None), 0);
        assert_eq!(look(0, f64::NAN, None, None), 0);
        assert_eq!(look(0, 800_000., None, None), 0);
        assert_eq!(look(0, 800_000., None, None), 1);
        for rate in [1_490_000., 1_510_000.].repeat(4) {
            assert_eq!(look(1, rate, None, None), 1);
        }
        let busy = Some(Limit::Computer);
        assert_eq!(look(1, 2_000_000., busy, None), 1);
        assert_eq!(look(1, 2_000_000., busy, None), 2);
        assert_eq!(look(2, 900_000., None, None), 2);
        assert_eq!(look(2, 900_000., None, None), 1);
        // Answers that take long stop it from growing, and shed load at the first size.
        assert_eq!(look(1, 2_000_000., None, Some(10.)), 1);
        assert_eq!(look(1, 2_000_000., None, Some(130.)), 1);
        assert_eq!(look(1, 2_000_000., None, Some(10.)), 1);
        assert_eq!(look(1, 2_000_000., None, Some(10.)), 0);
        assert_eq!(look(0, 2_000_000., None, Some(150.)), 0);
        assert_eq!(look(0, 2_000_000., None, Some(120.)), 1);
    }

    #[test]
    fn a_trial_that_did_not_help_waits_twice_as_long_for_the_next() {
        let (mut next, mut recovery) = (Sending::default(), Recovery::new(3));
        let trials: Vec<_> = (1..=100)
            .filter(|_| recovery.decide(2, Some(next.measured(490_000., 3.))))
            .collect();
        assert_eq!(trials, [4, 36, 98]);
        let mut recovery = Recovery::new(3);
        for _ in 0..10 {
            assert!(!recovery.decide(2, Some(next.measured(400_000., 10.))));
        }
    }

    #[test]
    fn only_new_answers_of_the_same_stream_are_counted() {
        let row = |id: &str, count, total| (id.to_owned(), count, total);
        let first = vec![row("a", 2, 0.2), row("b", 5, 1.)];
        assert_eq!(
            answered(&first, &vec![row("a", 2, 0.2), row("c", 9, 9.)]),
            None
        );
        assert_eq!(
            answered(&first, &vec![row("a", 4, 0.5), row("b", 5, 1.)]),
            Some(150.)
        );
        let original = Encoding {
            max_bitrate: Some(1_500_000),
            max_framerate: Some(30.),
            scale_resolution_down_by: Some(1.),
            ..Encoding::default()
        };
        let at = |level| {
            let now = smaller(&original, level);
            (
                now.max_bitrate,
                now.max_framerate,
                now.scale_resolution_down_by,
            )
        };
        assert_eq!(at(0), (Some(1_500_000), Some(30.), Some(1.)));
        assert_eq!(at(1), (Some(780_000), Some(22.), Some(1.)));
        assert_eq!(at(2), (Some(350_000), Some(15.), Some(2.)));
    }
}

//! A stand-in for the media library, for tests: devices that are made up, and a picture and a sound that move. It
//! carries no call: whatever a test wants to see of the others it is handed as one of these tracks.

use crate::{
    contract::IceServer,
    engine::{
        Camera, Connection, Device, DeviceKind, Engine, Failure, Frame, Later, Microphone, Screen,
        Shareable, Shared, Sound, State, Tell, Track, Watch,
    },
    rtp::Kind,
};
use futures_channel::oneshot;
use std::{
    future::ready,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
        mpsc::{RecvTimeoutError, channel},
    },
    thread,
    time::{Duration, Instant},
};

/// Takes as long as the sound would, without a speaker.
pub fn silently(sound: &Sound, over: Tell<()>) -> Watch {
    let (end, ended) = channel::<()>();
    let length = sound.length();
    thread::spawn(move || {
        if ended.recv_timeout(length) == Err(RecvTimeoutError::Timeout) {
            over(());
        }
    });
    Watch::new(Arc::default(), move || drop(end))
}

/// What the stand-in's camera shows, `step` thirtieths of a second after it began: somebody's head and shoulders,
/// swaying before a wall of this colour, and a mark that runs along the lower edge.
pub fn picture(step: u64, width: u32, height: u32, colour: [u8; 3]) -> Frame {
    let (across, down) = (width as f32, height as f32);
    let turn = step as f32 / 30.;
    let (x, y) = (
        across * (0.5 + 0.05 * (turn * 1.3).sin()),
        down * (0.42 + 0.015 * (turn * 2.1).sin()),
    );
    let head = down * 0.17;
    let mark = across * (turn * 0.2).fract();
    let mut points = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        let at = row as f32;
        let light = 1.15 - 0.45 * at / down;
        let wall = colour.map(|part| (f32::from(part) * light).min(255.) as u8);
        for column in 0..width {
            let from = (column as f32 - x, at - y);
            let shoulders = (from.0 / (head * 2.1), (at - y - head * 3.1) / (head * 1.9));
            let seen = if at > down * 0.97 && (column as f32 - mark).abs() < across * 0.04 {
                [255, 255, 255]
            } else if from.0 * from.0 * 1.3 + from.1 * from.1 < head * head {
                [226, 184, 160]
            } else if shoulders.0 * shoulders.0 + shoulders.1 * shoulders.1 < 1. {
                [60, 64, 67]
            } else {
                wall
            };
            points.extend_from_slice(&[seen[2], seen[1], seen[0], 255]);
        }
    }
    Frame {
        width,
        height,
        points: Arc::new(points),
    }
}

/// What the stand-in's screen shows: a page of lines, one of which is marked and moves on.
pub fn page(step: u64, width: u32, height: u32) -> Frame {
    let line = (height / 24).max(8);
    let marked = (step / 15 % 20) as u32 + 2;
    let mut points = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        let number = row / line;
        let written =
            number > 1 && number < 22 && row % line > line / 3 && row % line < line * 3 / 4;
        let long = width * (55 + number * 37 % 35) / 100;
        for column in 0..width {
            let seen: [u8; 3] = if row < line {
                [26, 115, 232]
            } else if written && column > width / 12 && column < long {
                if number == marked {
                    [26, 115, 232]
                } else {
                    [95, 99, 104]
                }
            } else {
                [255, 255, 255]
            };
            points.extend_from_slice(&[seen[2], seen[1], seen[0], 255]);
        }
    }
    Frame {
        width,
        height,
        points: Arc::new(points),
    }
}

/// What a stand-in shows, by the pictures that went before.
type Paint = Arc<dyn Fn(u64) -> Frame + Send + Sync>;

/// A track that is made up. Its picture moves only while somebody looks at it.
pub struct Moving {
    id: String,
    paint: Option<Paint>,
    size: Option<(u32, u32)>,
    enabled: AtomicBool,
    over: AtomicBool,
    told: Mutex<Option<Tell<()>>>,
    began: Instant,
}
impl Moving {
    pub fn new(paint: Option<Paint>) -> Arc<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let size = paint.as_ref().map(|paint| paint(0));
        Arc::new(Self {
            id: format!("made-up-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
            size: size.map(|frame| (frame.width, frame.height)),
            paint,
            enabled: AtomicBool::new(true),
            over: AtomicBool::new(false),
            told: Mutex::default(),
            began: Instant::now(),
        })
    }
    pub fn camera(colour: [u8; 3]) -> Arc<Self> {
        Self::new(Some(Arc::new(move |step| picture(step, 640, 360, colour))))
    }
    pub fn screen() -> Arc<Self> {
        Self::new(Some(Arc::new(|step| page(step, 960, 600))))
    }
    pub fn sound() -> Arc<Self> {
        Self::new(None)
    }
    /// As when the device is unplugged.
    pub fn gone(&self) {
        self.over.store(true, Ordering::Relaxed);
        if let Some(told) = &*self.told.lock().unwrap() {
            told(());
        }
    }
}
impl Track for Moving {
    fn id(&self) -> String {
        self.id.clone()
    }
    fn kind(&self) -> Kind {
        if self.paint.is_some() {
            Kind::Video
        } else {
            Kind::Audio
        }
    }
    fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }
    fn enable(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
    }
    fn size(&self) -> Option<(u32, u32)> {
        self.size
    }
    /// Somebody who speaks for a moment and pauses for a moment.
    fn level(&self) -> f32 {
        let turn = self.began.elapsed().as_secs_f32();
        if self.paint.is_some() || !self.enabled() || turn % 4. > 2.5 {
            return 0.;
        }
        0.2 + 0.15 * (turn * 9.).sin()
    }
    fn stop(&self) {
        self.over.store(true, Ordering::Relaxed);
    }
    fn ended(&self) -> bool {
        self.over.load(Ordering::Relaxed)
    }
    fn on_ended(&self, told: Tell<()>) {
        *self.told.lock().unwrap() = Some(told);
    }
    fn watch(&self, sink: Tell<Frame>) -> Watch {
        let Some(paint) = self.paint.clone() else {
            return Watch::none();
        };
        let (end, ended) = channel::<()>();
        let began = self.began;
        thread::spawn(move || {
            let mut shown = None;
            loop {
                let step = (began.elapsed().as_millis() * 30 / 1000) as u64;
                if shown != Some(step) {
                    sink(paint(step));
                    shown = Some(step);
                }
                let wait = ended.recv_timeout(Duration::from_millis(33));
                if wait != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        });
        Watch::new(Arc::<AtomicU32>::default(), move || drop(end))
    }
}

/// The engine that is made up.
#[derive(Default)]
pub struct StandIn {
    /// What opening a device ends with, where a test wants to see a failure.
    pub refuses: Mutex<Option<Failure>>,
    asked: Mutex<Vec<String>>,
    held: Mutex<Option<oneshot::Receiver<()>>>,
}
impl StandIn {
    /// Which devices were asked for since this was read last.
    pub fn asked(&self) -> Vec<String> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
    /// The next device opens only once this is answered or given up.
    pub fn hold(&self) -> oneshot::Sender<()> {
        let (go, held) = oneshot::channel();
        *self.held.lock().unwrap() = Some(held);
        go
    }
    fn open<T: Send + 'static>(&self, what: &str, device: Option<String>, opened: T) -> Later<T> {
        let device = device
            .map(|device| format!(" {device}"))
            .unwrap_or_default();
        self.asked.lock().unwrap().push(format!("{what}{device}"));
        let refused = self.refuses.lock().unwrap().clone();
        let held = self.held.lock().unwrap().take();
        Box::pin(async move {
            if let Some(held) = held {
                let _ = held.await;
            }
            refused.map_or(Ok(opened), Err)
        })
    }
}
/// The devices there are, by kind and name.
const DEVICES: [(DeviceKind, &str); 6] = [
    (DeviceKind::Microphone, "Built-in microphone"),
    (DeviceKind::Microphone, "Headset"),
    (DeviceKind::Camera, "Built-in camera"),
    (DeviceKind::Camera, "Desk camera"),
    (DeviceKind::Speaker, "Built-in speakers"),
    (DeviceKind::Speaker, "Headset"),
];
impl Engine for StandIn {
    fn connection(
        &self,
        _: &[IceServer],
        _: bool,
        _: Tell<State>,
    ) -> Result<Arc<dyn Connection>, Failure> {
        Err(Failure::Unsupported)
    }
    fn devices(&self) -> Vec<Device> {
        let all = DEVICES.iter();
        all.map(|(kind, name)| Device {
            kind: *kind,
            id: name.to_lowercase().replace(' ', "-"),
            name: (*name).to_owned(),
        })
        .collect()
    }
    fn on_devices(&self, _: Tell<()>) -> Watch {
        Watch::none()
    }
    fn screens(&self) -> Later<Vec<Shareable>> {
        let screen = |id: &str, name: &str, window| Shareable {
            id: id.to_owned(),
            name: name.to_owned(),
            window,
            picture: Some(page(0, 320, 200)),
        };
        Box::pin(ready(Ok(vec![
            screen("screen:1", "Screen 1", false),
            screen("window:1", "Notes", true),
            screen("window:2", "Budget", true),
        ])))
    }
    fn microphone(&self, wish: Microphone) -> Later<Arc<dyn Track>> {
        self.open("microphone", wish.device, Moving::sound())
    }
    fn camera(&self, wish: Camera) -> Later<Arc<dyn Track>> {
        let other = wish.device.as_deref() == Some("desk-camera");
        let wall = if other {
            [129, 201, 149]
        } else {
            [138, 180, 248]
        };
        self.open("camera", wish.device, Moving::camera(wall))
    }
    fn screen(&self, wish: Screen) -> Later<Shared> {
        let shared = Shared {
            picture: Moving::screen(),
            sound: None,
        };
        self.open("screen", wish.id, shared)
    }
    fn speaker(&self, _: Option<&str>) -> Result<(), Failure> {
        Ok(())
    }
    fn chime(&self, _: Option<&str>) -> Result<(), Failure> {
        Ok(())
    }
    fn say(&self, sound: Sound, _: Option<&str>, over: Tell<()>) -> Result<Watch, Failure> {
        Ok(silently(&sound, over))
    }
    fn measure(&self, _: Arc<dyn Track>) -> Watch {
        Watch::none()
    }
    fn listen(&self, _: Arc<dyn Track>, _: Tell<Vec<i16>>) -> Watch {
        Watch::none()
    }
}

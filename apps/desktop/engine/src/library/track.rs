//! Tracks of the library: what this computer captures, and what is received.

use super::levels::{self, Levels};
use futures_util::StreamExt;
use libwebrtc::{
    media_stream_track::{MediaStreamTrack, RtcTrackState},
    native::yuv_helper::{argb_to_i420, nv12_to_i420},
    video_frame::{
        I420Buffer, VideoBuffer, VideoFormatType, VideoFrame, VideoRotation,
        native::VideoFrameBufferExt,
    },
    video_source::native::NativeVideoSource,
    video_stream::native::NativeVideoStream,
    video_track::RtcVideoTrack,
};
use ows_calls::{
    engine::{Frame, Tell, Track, Watch},
    rtp::Kind,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

/// Something this computer captures. What captures it ends when it is stopped or given up.
pub struct Captured {
    track: MediaStreamTrack,
    size: Arc<Mutex<Option<(u32, u32)>>>,
    stop: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    end: Arc<End>,
}
/// How a capture says that it ended by itself.
#[derive(Default)]
pub struct End {
    over: AtomicBool,
    told: Mutex<Option<Tell<()>>>,
}
impl End {
    pub fn tell(&self) {
        if !self.over.swap(true, Ordering::Relaxed)
            && let Some(told) = &*self.told.lock().unwrap()
        {
            told(());
        }
    }
}

impl Captured {
    pub fn new(
        track: MediaStreamTrack,
        size: Arc<Mutex<Option<(u32, u32)>>>,
        end: Arc<End>,
        stop: impl FnOnce() + Send + 'static,
    ) -> Self {
        Self {
            track,
            size,
            stop: Mutex::new(Some(Box::new(stop))),
            end,
        }
    }
    pub fn theirs(&self) -> MediaStreamTrack {
        self.track.clone()
    }
}
impl Drop for Captured {
    fn drop(&mut self) {
        self.stop();
        levels::forget(&self.id());
    }
}

fn id(track: &MediaStreamTrack) -> String {
    match track {
        MediaStreamTrack::Audio(track) => track.id(),
        MediaStreamTrack::Video(track) => track.id(),
    }
}
fn enabled(track: &MediaStreamTrack) -> bool {
    match track {
        MediaStreamTrack::Audio(track) => track.enabled(),
        MediaStreamTrack::Video(track) => track.enabled(),
    }
}
fn enable(track: &MediaStreamTrack, on: bool) {
    match track {
        MediaStreamTrack::Audio(track) => track.set_enabled(on),
        MediaStreamTrack::Video(track) => track.set_enabled(on),
    };
}
fn kind(track: &MediaStreamTrack) -> Kind {
    match track {
        MediaStreamTrack::Audio(_) => Kind::Audio,
        MediaStreamTrack::Video(_) => Kind::Video,
    }
}
fn watch(track: &MediaStreamTrack, sink: Tell<Frame>) -> Watch {
    match track {
        MediaStreamTrack::Audio(_) => Watch::none(),
        MediaStreamTrack::Video(track) => show(track.clone(), sink),
    }
}

impl Track for Captured {
    fn id(&self) -> String {
        id(&self.track)
    }
    fn kind(&self) -> Kind {
        kind(&self.track)
    }
    fn enabled(&self) -> bool {
        enabled(&self.track)
    }
    fn enable(&self, on: bool) {
        enable(&self.track, on);
    }
    fn size(&self) -> Option<(u32, u32)> {
        *self.size.lock().unwrap()
    }
    fn level(&self) -> f32 {
        if !self.enabled() {
            return 0.;
        }
        levels::of(&self.id())
    }
    fn stop(&self) {
        // Its end is the person's own act: nobody is told of it.
        self.end.told.lock().unwrap().take();
        self.end.over.store(true, Ordering::Relaxed);
        let stop = self.stop.lock().unwrap().take();
        if let Some(stop) = stop {
            stop();
        }
    }
    fn ended(&self) -> bool {
        self.end.over.load(Ordering::Relaxed)
    }
    fn on_ended(&self, told: Tell<()>) {
        *self.end.told.lock().unwrap() = Some(told);
    }
    fn watch(&self, sink: Tell<Frame>) -> Watch {
        watch(&self.track, sink)
    }
}

/// Something the others send.
pub struct Received {
    /// Nothing where the section receives nothing.
    track: Option<MediaStreamTrack>,
    levels: Arc<Levels>,
}
impl Received {
    pub fn new(track: Option<MediaStreamTrack>, levels: Arc<Levels>) -> Self {
        Self { track, levels }
    }
}
impl Track for Received {
    fn id(&self) -> String {
        self.track.as_ref().map(id).unwrap_or_default()
    }
    fn kind(&self) -> Kind {
        self.track.as_ref().map_or(Kind::Audio, kind)
    }
    fn enabled(&self) -> bool {
        self.track.as_ref().is_some_and(enabled)
    }
    fn enable(&self, on: bool) {
        if let Some(track) = &self.track {
            enable(track, on);
        }
    }
    fn size(&self) -> Option<(u32, u32)> {
        None
    }
    fn level(&self) -> f32 {
        let levels = self.levels.lock().unwrap();
        levels.get(&self.id()).copied().unwrap_or(0.)
    }
    fn stop(&self) {}
    fn ended(&self) -> bool {
        let state = match &self.track {
            Some(MediaStreamTrack::Audio(track)) => track.state(),
            Some(MediaStreamTrack::Video(track)) => track.state(),
            None => RtcTrackState::Ended,
        };
        state == RtcTrackState::Ended
    }
    fn on_ended(&self, _: Tell<()>) {}
    fn watch(&self, sink: Tell<Frame>) -> Watch {
        match &self.track {
            Some(track) => watch(track, sink),
            None => Watch::none(),
        }
    }
}

/// Hands on the pictures of a track, on a thread of its own: making points of them is work, and the library's
/// decoder waits for nobody. Only the newest is kept.
fn show(track: RtcVideoTrack, sink: Tell<Frame>) -> Watch {
    let most = Arc::new(AtomicU32::new(0));
    let (end, ended) = futures_channel::oneshot::channel::<()>();
    let wish = most.clone();
    let spawned = std::thread::Builder::new().name("call-pictures".into());
    let spawned = spawned.spawn(move || {
        super::wait(async move {
            let mut pictures = NativeVideoStream::new(track);
            let mut ended = ended;
            loop {
                let next = futures_util::future::select(pictures.next(), &mut ended);
                let futures_util::future::Either::Left((Some(picture), _)) = next.await else {
                    return;
                };
                sink(points(&picture, wish.load(Ordering::Relaxed)));
            }
        });
    });
    if spawned.is_err() {
        return Watch::none();
    }
    Watch::new(most, move || drop(end))
}

/// The points of a picture, at most this wide, and upright.
fn points(picture: &VideoFrame<Box<dyn VideoBuffer>>, most: u32) -> Frame {
    let (width, height) = (picture.buffer.width(), picture.buffer.height());
    let mut planes = picture.buffer.to_i420();
    let (width, height) = if most > 0 && width > most {
        let size = (most, (height * most / width).max(1));
        // Making points of it alone would cut it to this size.
        planes = planes.scale(size.0 as i32, size.1 as i32);
        size
    } else {
        (width, height)
    };
    let mut points = vec![0; (width * height * 4) as usize];
    let (across, down) = (width as i32, height as i32);
    planes.to_argb(VideoFormatType::ARGB, &mut points, width * 4, across, down);
    let turns = match picture.rotation {
        VideoRotation::VideoRotation0 => 0,
        VideoRotation::VideoRotation90 => 1,
        VideoRotation::VideoRotation180 => 2,
        VideoRotation::VideoRotation270 => 3,
    };
    let frame = Frame {
        width,
        height,
        points: Arc::new(points),
    };
    (0..turns).fold(frame, |frame, _| turned(&frame))
}

/// A picture turned a quarter to the right.
fn turned(frame: &Frame) -> Frame {
    let (width, height) = (frame.width as usize, frame.height as usize);
    let mut points = Vec::with_capacity(frame.points.len());
    for x in 0..width {
        for y in (0..height).rev() {
            let at = (y * width + x) * 4;
            points.extend_from_slice(&frame.points[at..at + 4]);
        }
    }
    Frame {
        width: frame.height,
        height: frame.width,
        points: Arc::new(points),
    }
}

/// Hands a picture of this computer to the library, whose own planes `fill` writes: one of light and one of each colour,
/// with the length of their rows. One value of a colour is for four points, so the last of an odd number is left out.
///
/// Always these three planes: the crate takes a frame of any other kind for one it cannot be, and ends the program, as
/// soon as somebody looks at their own picture.
fn hand(
    source: &NativeVideoSource,
    (width, height): (u32, u32),
    fill: impl FnOnce([(&mut [u8], u32); 3], i32, i32),
) {
    let (width, height) = (width & !1, height & !1);
    if width == 0 || height == 0 {
        return;
    }
    let mut buffer = I420Buffer::new(width, height);
    let (light, blue, red) = buffer.strides();
    let (y, u, v) = buffer.data_mut();
    fill(
        [(y, light), (u, blue), (v, red)],
        width as i32,
        height as i32,
    );
    source.capture_frame(&VideoFrame::new(VideoRotation::VideoRotation0, buffer));
}

/// Hands over points: blue, green, red and one byte that says nothing.
pub fn give(source: &NativeVideoSource, points: &[u8], stride: u32, width: u32, height: u32) {
    hand(source, (width, height), |[y, u, v], width, height| {
        argb_to_i420(points, stride, y.0, y.1, u.0, u.1, v.0, v.1, width, height);
    });
}

/// Hands over light, and both colours in turn, each with the length of its rows.
pub fn give_planes(
    source: &NativeVideoSource,
    light: (&[u8], u32),
    colour: (&[u8], u32),
    size: (u32, u32),
) {
    hand(source, size, |[y, u, v], width, height| {
        nv12_to_i420(
            light.0, light.1, colour.0, colour.1, y.0, y.1, u.0, u.1, v.0, v.1, width, height,
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_picture_shows_all_of_the_large_one() {
        let mut buffer = I420Buffer::new_black(64, 48);
        let across = buffer.strides().0 as usize;
        for row in buffer.data_mut().0.chunks_mut(across) {
            row[32..64].fill(235);
        }
        let buffer: Box<dyn VideoBuffer> = Box::new(buffer);
        let picture = VideoFrame::new(VideoRotation::VideoRotation0, buffer);
        let small = points(&picture, 32);
        assert_eq!((small.width, small.height), (32, 24));
        let dark = |x: usize| small.points[x * 4] < 10;
        assert!(dark(0) && dark(14) && !dark(17) && !dark(31));
        assert_eq!(points(&picture, 0).width, 64);
    }

    #[test]
    fn a_picture_is_turned_to_the_right() {
        let points =
            |rows: &[u8]| Arc::new(rows.iter().flat_map(|it| [*it; 4]).collect::<Vec<_>>());
        let frame = Frame {
            width: 3,
            height: 2,
            points: points(&[1, 2, 3, 4, 5, 6]),
        };
        let turned = turned(&frame);
        assert_eq!((turned.width, turned.height), (2, 3));
        assert_eq!(turned.points, points(&[4, 1, 5, 2, 6, 3]));
    }
}

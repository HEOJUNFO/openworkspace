//! Sharing a screen or a window.
//!
//! - macOS 14 and Wayland show what can be shared themselves, and give only what the person chose there. That needs no
//!   further permission, and this asks for it wherever there is it.
//! - Windows, X11 and an older macOS list their screens and windows, and the person chooses here.
//! - The library reads one picture at a time and only on the thread that made its capturer, so each share has one.

use super::track::{self, Captured, End};
use libwebrtc::{
    desktop_capturer::{
        CaptureError, CaptureSource, DesktopCaptureSourceType as Source, DesktopCapturer,
        DesktopCapturerOptions, DesktopFrame,
    },
    peer_connection_factory::PeerConnectionFactory,
};
use ows_calls::engine::{Failure, Frame, Screen, Shareable};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// A shared screen shows text more than movement: the page's browser sends about this many pictures as well.
const EACH: Duration = Duration::from_millis(1000 / 15);
/// How wide the small pictures are that a person chooses by.
const SMALL: usize = 320;

fn capturer(kind: Source) -> Option<DesktopCapturer> {
    let mut options = DesktopCapturerOptions::new(kind);
    options.set_include_cursor(true);
    #[cfg(target_os = "macos")]
    options.set_sck_system_picker(kind == Source::Generic);
    DesktopCapturer::new(options)
}

/// The system's own choice, where it has one.
#[cfg(target_os = "macos")]
fn chooser() -> Option<DesktopCapturer> {
    capturer(Source::Generic)
}
#[cfg(target_os = "linux")]
fn chooser() -> Option<DesktopCapturer> {
    std::env::var_os("WAYLAND_DISPLAY")?;
    capturer(Source::Generic)
}
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn chooser() -> Option<DesktopCapturer> {
    None
}

const LISTED: [(Source, &str); 2] = [(Source::Screen, "screen"), (Source::Window, "window")];

/// Every screen and window that can be shared, or none where the system shows them itself.
pub fn list() -> Vec<Shareable> {
    if chooser().is_some() {
        return vec![];
    }
    let mut all = Vec::new();
    for (kind, word) in LISTED {
        let Some(sources) = capturer(kind).map(|it| it.get_source_list()) else {
            continue;
        };
        for source in sources {
            all.push(Shareable {
                id: format!("{word}:{}", source.id()),
                name: source.title(),
                window: kind == Source::Window,
                picture: small(kind, source),
            });
        }
    }
    all
}

/// One picture of a screen or a window, for the list. What gives none within a moment is listed without.
fn small(kind: Source, source: CaptureSource) -> Option<Frame> {
    let mut capturer = capturer(kind)?;
    let found: Arc<Mutex<Option<Frame>>> = Arc::default();
    let kept = found.clone();
    capturer.start_capture(Some(source), move |picture| {
        if let Ok(picture) = picture {
            *kept.lock().unwrap() = smaller(&picture);
        }
    });
    let began = Instant::now();
    while found.lock().unwrap().is_none() && began.elapsed() < Duration::from_millis(300) {
        capturer.capture_frame();
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(capturer);
    found.lock().unwrap().take()
}

/// A picture of at most `SMALL` points across. Every so many points are left out: it is looked at for a moment.
fn smaller(picture: &DesktopFrame) -> Option<Frame> {
    let across = usize::try_from(picture.width()).ok()?;
    let down = usize::try_from(picture.height()).ok()?;
    let step = across.div_ceil(SMALL).max(1);
    let (width, height) = (across / step, down / step);
    if width == 0 || height == 0 {
        return None;
    }
    let (data, stride) = (picture.data(), picture.stride() as usize);
    let mut points = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let at = y * step * stride + x * step * 4;
            points.extend_from_slice(&data[at..at + 3]);
            points.push(255);
        }
    }
    Some(Frame {
        width: width as u32,
        height: height as u32,
        points: Arc::new(points),
    })
}

/// Shares what was chosen, here or in what the system shows now. Answered with the first picture.
pub async fn open(factory: &PeerConnectionFactory, wish: Screen) -> Result<Arc<Captured>, Failure> {
    let (track, source) = super::pictures(factory, (1920, 1080), true);
    let size: Arc<Mutex<Option<(u32, u32)>>> = Arc::default();
    let end = Arc::<End>::default();
    let going = Arc::new(AtomicBool::new(true));
    let (answer, answered) = futures_channel::oneshot::channel();
    let (seen, over, on) = (size.clone(), end.clone(), going.clone());
    let thread = std::thread::Builder::new().name("call-screen".into());
    let spawned = thread.spawn(move || {
        let answer = Arc::new(Mutex::new(Some(answer)));
        let say = {
            let answer = answer.clone();
            move |answered| {
                let answer = answer.lock().unwrap().take();
                answer.map(|answer| answer.send(answered)).is_some()
            }
        };
        let (mut capturer, chosen) = match chosen(wish.id.as_deref()) {
            Ok(it) => it,
            Err(failure) => {
                say(Err(failure));
                return;
            }
        };
        let (told, stopped) = (say.clone(), on.clone());
        capturer.start_capture(chosen, move |picture| match picture {
            Ok(picture) => {
                let (width, height) = (picture.width() as u32, picture.height() as u32);
                *seen.lock().unwrap() = Some((width, height));
                track::give(&source, picture.data(), picture.stride(), width, height);
                told(Ok(()));
            }
            // It comes again: a window that is small for a moment, or a person who still chooses.
            Err(CaptureError::Temporary) => {}
            Err(CaptureError::Permanent) => stopped.store(false, Ordering::Relaxed),
        });
        let mut next = Instant::now();
        while on.load(Ordering::Relaxed) {
            capturer.capture_frame();
            next = (next + EACH).max(Instant::now());
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
        }
        // Before the first picture the person chose nothing. After it the share was ended outside of this program,
        // unless it was ended here, which nobody is told of.
        if !say(Err(Failure::Dismissed)) {
            over.tell();
        }
    });
    spawned.map_err(super::connection::failed)?;
    let stop = move || going.store(false, Ordering::Relaxed);
    let captured = Captured::new(track, size, end, stop);
    // Whoever asked no longer waits: what is dropped here stops the capture.
    answered.await.map_err(super::connection::failed)??;
    Ok(Arc::new(captured))
}

fn chosen(wish: Option<&str>) -> Result<(DesktopCapturer, Option<CaptureSource>), Failure> {
    let Some(wish) = wish else {
        let own = chooser().ok_or(Failure::Unsupported)?;
        return Ok((own, None));
    };
    for (kind, word) in LISTED {
        let id = wish.strip_prefix(word).and_then(|it| it.strip_prefix(':'));
        let Some(id) = id else { continue };
        let capturer = capturer(kind).ok_or(Failure::Unsupported)?;
        let mut all = capturer.get_source_list().into_iter();
        let source = all.find(|source| source.id().to_string() == id);
        return Ok((capturer, Some(source.ok_or(Failure::Missing)?)));
    }
    Err(Failure::Missing)
}

//! Moving pictures: what a camera or a screen shows, drawn as it comes.

use futures_channel::mpsc::channel;
use futures_util::{
    StreamExt,
    future::{Either, select},
};
use gpui::{
    Context, ObjectFit, Pixels, Render, RenderImage, Task, Window, canvas, div, img, prelude::*, px,
};
use image::{Frame as Page, RgbaImage};
use ows_calls::engine::{Frame, Track, Watch};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// A camera that shows nothing new for this long has stopped on its way.
const STOPS: Duration = Duration::from_secs(2);

/// How a picture stands in its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manner {
    /// As in a mirror: that is how people know themselves.
    pub mirrored: bool,
    /// All of it is shown, as a shared screen needs. A camera fills its place instead.
    pub whole: bool,
    pub corner: f32,
}

/// One track, drawn. It watches the track for as long as it is kept.
pub struct Picture {
    manner: Manner,
    newest: Arc<Mutex<Option<Frame>>>,
    shown: Option<Arc<RenderImage>>,
    came: Option<Instant>,
    watch: Watch,
    /// How wide it was drawn last, in points of the screen.
    width: u32,
    _wakes: Task<()>,
}

impl Picture {
    pub fn new(track: &Arc<dyn Track>, manner: Manner, cx: &mut Context<Self>) -> Self {
        let newest = Arc::<Mutex<Option<Frame>>>::default();
        // One wake is enough for any number of pictures: the newest is the one that is drawn.
        let (wake, mut wakes) = channel::<()>(0);
        let (kept, wake) = (newest.clone(), Mutex::new(wake));
        let watch = track.watch(Box::new(move |frame| {
            *kept.lock().unwrap() = Some(frame);
            let _ = wake.lock().unwrap().try_send(());
        }));
        cx.on_release(|picture, cx| {
            if let Some(shown) = picture.shown.take() {
                cx.drop_image(shown, None);
            }
        })
        .detach();
        Self {
            manner,
            newest,
            shown: None,
            came: None,
            watch,
            width: 0,
            _wakes: cx.spawn(async move |picture, cx| {
                loop {
                    // Whoever shows a face in place of a camera that stopped has to draw again as well.
                    let stopped = cx.background_executor().timer(STOPS);
                    let woken = match select(wakes.next(), stopped).await {
                        Either::Left((woken, _)) => woken.is_some(),
                        Either::Right(((), wake)) => {
                            let told = picture.update(cx, |_, cx| cx.notify());
                            told.is_ok() && wake.await.is_some()
                        }
                    };
                    if !woken || picture.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            }),
        }
    }

    /// Whether there is something to see now. A person's face stands in for a camera that has nothing.
    pub fn shows(&self) -> bool {
        self.newest.lock().unwrap().is_some()
            || self
                .came
                .is_some_and(|came| self.manner.whole || came.elapsed() < STOPS)
    }

    /// Asks for pictures as wide as they are drawn, in steps, so that a window that is being resized does not ask
    /// for another size each time.
    fn fit(&mut self, width: Pixels, window: &Window) {
        let points = f32::from(width) * window.scale_factor();
        let width = (points / 160.).ceil().max(1.) as u32 * 160;
        if width != self.width {
            self.width = width;
            self.watch.fit(width);
        }
    }
}

/// What GPUI draws of a picture. Both keep blue, green, red and opacity in this order.
fn drawn(frame: Frame, mirrored: bool) -> Option<Arc<RenderImage>> {
    let mut points = Arc::unwrap_or_clone(frame.points);
    if mirrored {
        for row in points.chunks_exact_mut(frame.width as usize * 4) {
            let (dots, _) = row.as_chunks_mut::<4>();
            dots.reverse();
        }
    }
    let points = RgbaImage::from_raw(frame.width, frame.height, points)?;
    Some(Arc::new(RenderImage::new(vec![Page::new(points)])))
}

impl Render for Picture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let newest = self.newest.lock().unwrap().take();
        if let Some(image) = newest.and_then(|frame| drawn(frame, self.manner.mirrored)) {
            self.came = Some(Instant::now());
            // What was drawn before leaves the memory of the screen with it.
            if let Some(before) = self.shown.replace(image) {
                cx.drop_image(before, Some(window));
            }
        }
        let (picture, manner) = (cx.weak_entity(), self.manner);
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded(px(manner.corner))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let _ = picture.update(cx, |picture, _| {
                            picture.fit(bounds.size.width, window);
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .children(self.shown.clone().map(|shown| {
                img(shown)
                    .absolute()
                    .size_full()
                    .rounded(px(manner.corner))
                    .object_fit(if manner.whole {
                        ObjectFit::Contain
                    } else {
                        ObjectFit::Cover
                    })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mirror_turns_each_row_and_keeps_the_colours() {
        let points: Vec<u8> = (0..16).collect();
        let frame = Frame {
            width: 2,
            height: 2,
            points: Arc::new(points),
        };
        let turned = drawn(frame.clone(), true).unwrap();
        let expected = [4, 5, 6, 7, 0, 1, 2, 3, 12, 13, 14, 15, 8, 9, 10, 11];
        assert_eq!(turned.as_bytes(0).unwrap(), expected);
        let plain = drawn(frame, false).unwrap();
        assert_eq!(plain.as_bytes(0).unwrap()[..4], [0, 1, 2, 3]);
    }
}

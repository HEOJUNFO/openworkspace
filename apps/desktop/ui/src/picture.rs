//! Pictures of the workspace: avatars, covers and images in messages. They are fetched as the person, once, and a
//! picture that cannot be had leaves its place to what stands in for it.

use crate::{Workspace, work};
use gpui::{App, Asset, Image, ImageFormat, ImageSource, Img, SharedString, Window, img};
use std::{future::Future, sync::Arc};

const MOST: u64 = 32 * 1024 * 1024;

pub enum Pictures {}

/// A picture's path, and whose it is.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Place {
    account: String,
    path: SharedString,
}

impl Asset for Pictures {
    type Source = Place;
    type Output = Option<Arc<Image>>;

    fn load(place: Place, cx: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        let api = Workspace::try_of(cx).map(|workspace| workspace.api.clone());
        let answer = work::aside(move || {
            let (kind, bytes) = api?.bytes(&place.path, MOST).ok()?;
            Some(Arc::new(Image::from_bytes(format(&kind, &bytes)?, bytes)))
        });
        async move { answer.await.ok().flatten() }
    }
}

/// What the bytes are. They say it better than a header does.
fn format(kind: &str, bytes: &[u8]) -> Option<ImageFormat> {
    Some(match bytes {
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [0xff, 0xd8, ..] => ImageFormat::Jpeg,
        [b'G', b'I', b'F', ..] => ImageFormat::Gif,
        [b'B', b'M', ..] => ImageFormat::Bmp,
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => ImageFormat::Webp,
        _ if kind.contains("svg") => ImageFormat::Svg,
        _ => return None,
    })
}

/// A picture that is there, or none while it is fetched and where it cannot be had.
pub fn picture(path: &str, window: &mut Window, cx: &mut App) -> Option<Img> {
    let workspace = Workspace::try_of(cx)?;
    let place = Place {
        account: workspace.account(),
        path: path.to_owned().into(),
    };
    let image = window.use_asset::<Pictures>(&place, cx)??;
    Some(img(ImageSource::Image(image)))
}

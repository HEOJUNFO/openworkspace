//! Pictures of the workspace: avatars, covers and images in messages. They are fetched as the person, once, and a
//! picture that cannot be had leaves its place to what stands in for it.

use crate::{Workspace, work};
use base64::Engine;
use gpui::{App, Asset, Image, ImageFormat, ImageSource, Img, SharedString, Window, img};
use std::{fs, future::Future, io::Cursor, path::Path, sync::Arc};

const MOST: u64 = 32 * 1024 * 1024;
/// The largest file a picture is made from, as on the page.
const LARGEST: u64 = 5 * 1024 * 1024;

pub enum Pictures {}

/// A picture's path, whose it is, and after which return of the connection it is asked for again.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Place {
    account: String,
    path: SharedString,
    turn: usize,
}

impl Asset for Pictures {
    type Source = Place;
    type Output = Option<Arc<Image>>;

    fn load(place: Place, cx: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        let api = Workspace::try_of(cx).map(|workspace| workspace.api.clone());
        let answer = work::aside(move || {
            let (kind, bytes) = match place.path.strip_prefix("data:") {
                Some(carried) => carried_bytes(carried)?,
                None => api?.bytes(&place.path, MOST).ok()?,
            };
            Some(Arc::new(Image::from_bytes(format(&kind, &bytes)?, bytes)))
        });
        async move { answer.await.ok().flatten() }
    }
}

/// The bytes a record carries itself, such as a contact's picture: `image/png;base64,…`.
fn carried_bytes(carried: &str) -> Option<(String, Vec<u8>)> {
    let (kind, bytes) = carried.split_once(";base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(bytes.trim())
        .ok()?;
    Some((kind.to_owned(), bytes))
}

/// What the bytes are. They say it better than a header does.
pub fn format(kind: &str, bytes: &[u8]) -> Option<ImageFormat> {
    Some(match bytes {
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [0xff, 0xd8, ..] => ImageFormat::Jpeg,
        [b'G', b'I', b'F', ..] => ImageFormat::Gif,
        [b'B', b'M', ..] => ImageFormat::Bmp,
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => ImageFormat::Tiff,
        [0, 0, 1, 0, ..] => ImageFormat::Ico,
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

/// A picture that is there, or none while it is fetched and where it cannot be had. `path` is a path of the workspace,
/// or a `data:` address that carries the picture.
pub fn picture(path: &str, window: &mut Window, cx: &mut App) -> Option<Img> {
    let workspace = Workspace::try_of(cx)?;
    let path = SharedString::from(path.to_owned());
    let place = Place {
        account: workspace.account(),
        turn: workspace.missing.get(&path).copied().unwrap_or(0),
        path,
    };
    let Some(image) = window.use_asset::<Pictures>(&place, cx)? else {
        let returns = Workspace::hub(cx).read(cx).returns;
        if place.turn != returns {
            let missing = &mut cx.global_mut::<Workspace>().missing;
            missing.insert(place.path, returns);
            window.request_animation_frame();
        }
        return None;
    };
    Some(img(ImageSource::Image(image)))
}

/// A picture from a file, cut to a square of `side` points around its middle, as a PNG in base64: how the workspace
/// keeps the pictures of groups and of the organization. None where the file is no picture, or a very large one.
pub fn square(path: &Path, side: u32) -> Option<String> {
    if fs::metadata(path).ok()?.len() > LARGEST {
        return None;
    }
    let picture = image::load_from_memory(&fs::read(path).ok()?).ok()?;
    let picture = picture.resize_to_fill(side, side, image::imageops::FilterType::CatmullRom);
    let mut content = Cursor::new(vec![]);
    picture
        .write_to(&mut content, image::ImageFormat::Png)
        .ok()?;
    Some(base64::engine::general_purpose::STANDARD.encode(content.into_inner()))
}

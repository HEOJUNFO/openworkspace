//! What cameras give, read into what the library takes.
#![cfg_attr(
    target_os = "macos",
    allow(
        dead_code,
        reason = "a Mac's cameras give what the library takes; the reading is tested there too"
    )
)]

use super::WISH;
use crate::library::{connection::failed, track};
use libwebrtc::video_source::native::NativeVideoSource;
use ows_calls::engine::Failure;

/// How far a format is from what is wanted: too slow is worst, then too small, then too large, then what costs more.
pub fn far(size: (u32, u32), rate: u32, cost: usize) -> (bool, bool, u32, usize) {
    let (width, height) = size;
    let small = width < WISH.0 || height < WISH.1;
    let away = (width * height).abs_diff(WISH.0 * WISH.1);
    (rate < 20, small, away, cost)
}

/// Light and colour, side by side, without gaps.
pub struct Planes {
    pub light: Vec<u8>,
    pub colour: Vec<u8>,
    pub width: u32,
    pub height: u32,
}
/// Four bytes for each point: blue, green, red, and one that says nothing.
pub struct Points {
    pub points: Vec<u8>,
    pub width: u32,
    pub height: u32,
}
pub enum Picture {
    Planes(Planes),
    Points(Points),
}

impl Picture {
    pub fn give(&self, source: &NativeVideoSource) {
        match self {
            Self::Points(it) => track::give(source, &it.points, it.width * 4, it.width, it.height),
            Self::Planes(it) => {
                let (light, colour) = ((&it.light[..], it.width), (&it.colour[..], it.width));
                track::give_planes(source, light, colour, (it.width, it.height));
            }
        }
    }
}

/// The same picture with an even number of points each way, as the library's planes need.
fn even(width: u32, height: u32) -> Result<(usize, usize), Failure> {
    if width % 2 == 1 || height % 2 == 1 {
        return Err(failed("the camera's pictures have an odd size"));
    }
    Ok((width as usize, height as usize))
}
fn whole(picture: &[u8], bytes: usize) -> Result<&[u8], Failure> {
    picture
        .get(..bytes)
        .ok_or_else(|| failed("a picture of the camera is not whole"))
}

/// Light and colour that already lie as the library wants them.
pub fn planes(picture: &[u8], width: u32, height: u32) -> Result<Picture, Failure> {
    let (across, down) = even(width, height)?;
    let (light, colour) = whole(picture, across * down * 3 / 2)?.split_at(across * down);
    Ok(Picture::Planes(Planes {
        light: light.to_vec(),
        colour: colour.to_vec(),
        width,
        height,
    }))
}

/// Light, blue, light, red for each two points. Of two rows the colours are taken from the first.
pub fn pairs(picture: &[u8], width: u32, height: u32) -> Result<Picture, Failure> {
    let (across, down) = even(width, height)?;
    let picture = whole(picture, across * down * 2)?;
    let light = picture.iter().step_by(2).copied().collect();
    let rows = picture.chunks(across * 2).step_by(2);
    let colour = rows.flat_map(|row| row.iter().skip(1).step_by(2)).copied();
    Ok(Picture::Planes(Planes {
        light,
        colour: colour.collect(),
        width,
        height,
    }))
}

/// Three bytes for each point, red or blue first.
pub fn triples(picture: &[u8], width: u32, height: u32, red: bool) -> Result<Picture, Failure> {
    let (across, down) = even(width, height)?;
    let picture = whole(picture, across * down * 3)?;
    let points = picture.chunks(3).flat_map(|it| match red {
        true => [it[2], it[1], it[0], 255],
        false => [it[0], it[1], it[2], 255],
    });
    Ok(Picture::Points(Points {
        points: points.collect(),
        width,
        height,
    }))
}

#[cfg(not(target_os = "macos"))]
pub fn read(
    format: nokhwa::utils::FrameFormat,
    picture: &[u8],
    width: u32,
    height: u32,
) -> Result<Picture, Failure> {
    use nokhwa::utils::FrameFormat;
    match format {
        FrameFormat::NV12 => planes(picture, width, height),
        FrameFormat::YUYV => pairs(picture, width, height),
        FrameFormat::RAWRGB => triples(picture, width, height, true),
        FrameFormat::RAWBGR => triples(picture, width, height, false),
        FrameFormat::MJPEG => photograph(picture),
        FrameFormat::GRAY => Err(Failure::Unsupported),
    }
}

/// A picture that is compressed by itself, as most cameras send their large ones.
#[cfg(not(target_os = "macos"))]
fn photograph(picture: &[u8]) -> Result<Picture, Failure> {
    use zune_jpeg::{
        JpegDecoder,
        zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions},
    };
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::BGRA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(picture), options);
    let points = decoder.decode().map_err(failed)?;
    let (width, height) = decoder
        .dimensions()
        .ok_or_else(|| failed("a picture of the camera has no size"))?;
    Ok(Picture::Points(Points {
        points,
        width: width as u32,
        height: height as u32,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closest_format_wins() {
        let formats = [
            ((640, 480), 30, 0),
            ((1920, 1080), 30, 4),
            ((1280, 720), 10, 1),
            ((1280, 720), 30, 4),
        ];
        let best = formats
            .iter()
            .min_by_key(|(size, rate, cost)| far(*size, *rate, *cost));
        assert_eq!(best, Some(&((1280, 720), 30, 4)));
        // Where nothing is large and quick enough, quick goes first.
        let best = formats[..1].iter().chain(&formats[2..3]);
        let best = best.min_by_key(|(size, rate, cost)| far(*size, *rate, *cost));
        assert_eq!(best, Some(&((640, 480), 30, 0)));
    }

    #[test]
    fn colours_come_from_every_second_row() {
        let picture = [1, 10, 2, 20, 3, 11, 4, 21, 5, 12, 6, 22, 7, 13, 8, 23];
        let Ok(Picture::Planes(planes)) = pairs(&picture, 4, 2) else {
            panic!("they are planes");
        };
        assert_eq!(planes.light, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(planes.colour, [10, 20, 11, 21]);
        assert!(pairs(&picture[..15], 4, 2).is_err());
    }

    #[test]
    fn red_first_becomes_blue_first() {
        let picture = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let Ok(Picture::Points(points)) = triples(&picture, 2, 2, true) else {
            panic!("they are points");
        };
        assert_eq!(points.points[..8], [3, 2, 1, 255, 6, 5, 4, 255]);
    }
}

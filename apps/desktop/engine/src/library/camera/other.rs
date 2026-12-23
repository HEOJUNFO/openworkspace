//! The cameras of Windows and Linux, by `nokhwa`.

use super::{Taken, device, points, unwanted};
use crate::library::connection::failed;
use nokhwa::{
    Camera,
    utils::{
        ApiBackend, CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType,
    },
};
use ows_calls::engine::{Device, Failure};
use std::{cell::RefCell, sync::mpsc::Receiver};

/// What can be read here, and what costs least first.
const READ: [FrameFormat; 5] = [
    FrameFormat::NV12,
    FrameFormat::YUYV,
    FrameFormat::RAWBGR,
    FrameFormat::RAWRGB,
    FrameFormat::MJPEG,
];

pub fn list() -> Vec<Device> {
    let all = nokhwa::query(ApiBackend::Auto).unwrap_or_default();
    all.into_iter()
        .map(|it| device(it.index().as_string(), it.human_name()))
        .collect()
}

pub struct Running {
    camera: RefCell<Camera>,
    format: CameraFormat,
    taken: Taken,
}

pub fn start(wish: Option<&str>, taken: Taken) -> Result<Running, Failure> {
    let index = match wish {
        Some(id) => id
            .parse()
            .map_or_else(|_| CameraIndex::String(id.to_owned()), CameraIndex::Index),
        None => {
            let all = nokhwa::query(ApiBackend::Auto).map_err(failed)?;
            all.first().ok_or(Failure::Missing)?.index().clone()
        }
    };
    let any = RequestedFormat::with_formats(RequestedFormatType::None, &READ);
    let mut camera = Camera::new(index, any).map_err(|_| Failure::Busy)?;
    let all = camera.compatible_camera_formats().map_err(failed)?;
    let read = all.into_iter().filter_map(|format| {
        let cost = READ.iter().position(|read| *read == format.format())?;
        let points = (format.width(), format.height());
        Some((points::far(points, format.frame_rate(), cost), format))
    });
    let (_, format) = read
        .min_by_key(|(far, _)| *far)
        .ok_or(Failure::Unsupported)?;
    camera.set_camera_format(format).map_err(failed)?;
    camera.open_stream().map_err(|_| Failure::Busy)?;
    Ok(Running {
        format: camera.camera_format(),
        camera: RefCell::new(camera),
        taken,
    })
}

impl Running {
    /// Goes on until the camera is no longer wanted, and then answers yes, or until the system took it away.
    pub fn until(&self, stopped: &Receiver<()>) -> bool {
        let (width, height) = (self.format.width(), self.format.height());
        let mut failures = 0;
        while !unwanted(stopped) {
            let mut camera = self.camera.borrow_mut();
            // This waits for the camera's next picture.
            let picture = camera
                .frame_raw()
                .map_err(failed)
                .and_then(|picture| points::read(self.format.format(), &picture, width, height));
            match picture {
                Ok(picture) => {
                    failures = 0;
                    self.taken.sized(width, height);
                    picture.give(&self.taken.source);
                }
                // A picture may arrive broken. A camera that gives nothing else is gone.
                Err(_) if failures < 30 => failures += 1,
                Err(failure) => {
                    eprintln!("the camera gives no more pictures: {failure}");
                    return false;
                }
            }
        }
        true
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.camera.borrow_mut().stop_stream();
    }
}

//! The cameras of a Mac, by AVFoundation.

use super::{Taken, device, unwanted};
use crate::library::{connection::failed, track};
use dispatch2::DispatchQueue;
use objc2::{
    AnyThread, DefinedClass, define_class, msg_send,
    rc::{Retained, autoreleasepool},
    runtime::{AnyObject, NSObjectProtocol, ProtocolObject},
};
use objc2_av_foundation::{
    AVCaptureConnection, AVCaptureDevice, AVCaptureDeviceInput, AVCaptureOutput, AVCaptureSession,
    AVCaptureSessionPreset1280x720, AVCaptureVideoDataOutput,
    AVCaptureVideoDataOutputSampleBufferDelegate, AVMediaTypeVideo,
};
use objc2_core_media::CMSampleBuffer;
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane,
    CVPixelBufferGetHeight, CVPixelBufferGetHeightOfPlane, CVPixelBufferGetPixelFormatType,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress, kCVPixelBufferPixelFormatTypeKey,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};
use objc2_foundation::{NSDictionary, NSNumber, NSObject, NSString};
use ows_calls::engine::{Device, Failure};
use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Duration,
};

/// The planes the library takes as they are: one of light, one of both colours for four points.
const PLANES: u32 = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;

pub fn list() -> Vec<Device> {
    // This thread is not the system's, so what it hands out for a moment is given back here.
    autoreleasepool(|_| {
        // SAFETY: a constant of the system, and a question that opens nothing.
        let Some(kind) = (unsafe { AVMediaTypeVideo }) else {
            return vec![];
        };
        #[expect(
            deprecated,
            reason = "what replaces it must name every kind of camera there is"
        )]
        let all = unsafe { AVCaptureDevice::devicesWithMediaType(kind) };
        let first = unsafe { AVCaptureDevice::defaultDeviceWithMediaType(kind) };
        let first = first.map(|device| unsafe { device.uniqueID() }.to_string());
        let mut all: Vec<_> = all
            .iter()
            .map(|it| unsafe { (it.uniqueID(), it.localizedName()) })
            .map(|(id, name)| device(id.to_string(), name.to_string()))
            .collect();
        all.sort_by_key(|device| Some(&device.id) != first.as_ref());
        all
    })
}

pub struct Running {
    session: Retained<AVCaptureSession>,
    device: Retained<AVCaptureDevice>,
    /// The session does not keep it.
    _pictures: Retained<Pictures>,
}

pub fn start(wish: Option<&str>, taken: Taken) -> Result<Running, Failure> {
    // SAFETY: the objects stay on this thread, except for the delegate, which is called on its own queue and says of
    // itself that it may be; and every call follows the order the system's documentation gives.
    unsafe {
        let device = match wish {
            Some(id) => AVCaptureDevice::deviceWithUniqueID(&NSString::from_str(id)),
            None => AVMediaTypeVideo.and_then(|it| AVCaptureDevice::defaultDeviceWithMediaType(it)),
        };
        let device = device.ok_or(Failure::Missing)?;
        let input = AVCaptureDeviceInput::deviceInputWithDevice_error(&device);
        let input = input.map_err(|_| Failure::Busy)?;
        let session = AVCaptureSession::new();
        session.beginConfiguration();
        if session.canSetSessionPreset(AVCaptureSessionPreset1280x720) {
            session.setSessionPreset(AVCaptureSessionPreset1280x720);
        }
        if !session.canAddInput(&input) {
            return Err(Failure::Busy);
        }
        session.addInput(&input);
        let output = AVCaptureVideoDataOutput::new();
        output.setAlwaysDiscardsLateVideoFrames(true);
        let key: &NSString = kCVPixelBufferPixelFormatTypeKey.as_ref();
        let planes = NSNumber::new_u32(PLANES);
        let settings = NSDictionary::<NSString, AnyObject>::from_slices(&[key], &[&planes]);
        output.setVideoSettings(Some(&settings));
        let pictures = Pictures::new(taken);
        let queue = DispatchQueue::new("open-workspace.camera", None);
        let delegate = ProtocolObject::from_ref(&*pictures);
        output.setSampleBufferDelegate_queue(Some(delegate), Some(&queue));
        if !session.canAddOutput(&output) {
            return Err(Failure::Unsupported);
        }
        session.addOutput(&output);
        session.commitConfiguration();
        session.startRunning();
        if !session.isRunning() {
            return Err(Failure::Busy);
        }
        Ok(Running {
            session,
            device,
            _pictures: pictures,
        })
    }
}

impl Running {
    /// Goes on until the camera is no longer wanted, and then answers yes, or until the system took it away.
    pub fn until(&self, stopped: &Receiver<()>) -> bool {
        loop {
            match stopped.recv_timeout(Duration::from_secs(1)) {
                Err(RecvTimeoutError::Timeout) => {}
                _ => return true,
            }
            // SAFETY: questions, asked on the thread the objects belong to.
            if unsafe { !self.device.isConnected() || !self.session.isRunning() } {
                return unwanted(stopped);
            }
        }
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        // SAFETY: on the thread that started it.
        unsafe { self.session.stopRunning() };
    }
}

define_class!(
    // SAFETY: NSObject asks nothing of what is made from it, and this has no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "OpenWorkspaceCameraPictures"]
    #[ivars = Taken]
    struct Pictures;

    unsafe impl NSObjectProtocol for Pictures {}

    unsafe impl AVCaptureVideoDataOutputSampleBufferDelegate for Pictures {
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn captured(&self, _: &AVCaptureOutput, sample: &CMSampleBuffer, _: &AVCaptureConnection) {
            // SAFETY: the buffer is the system's for as long as this runs.
            if let Some(picture) = unsafe { sample.image_buffer() }
                && let Err(failure) = give(&picture, self.ivars())
            {
                eprintln!("a picture of the camera was left out: {failure}");
            }
        }
    }
);
impl Pictures {
    fn new(taken: Taken) -> Retained<Self> {
        let this = Self::alloc().set_ivars(taken);
        // SAFETY: how every NSObject is made.
        unsafe { msg_send![super(this), init] }
    }
}

/// Hands a picture of the system to the library.
fn give(picture: &CVPixelBuffer, taken: &Taken) -> Result<(), Failure> {
    if CVPixelBufferGetPixelFormatType(picture) != PLANES {
        return Err(failed("its planes are of another kind"));
    }
    let size = (
        CVPixelBufferGetWidth(picture) as u32,
        CVPixelBufferGetHeight(picture) as u32,
    );
    // SAFETY: the planes are read only while they are locked, and only as far as the system says they go.
    unsafe {
        let read = CVPixelBufferLockFlags::ReadOnly;
        if CVPixelBufferLockBaseAddress(picture, read) != 0 {
            return Err(failed("it cannot be read"));
        }
        let plane = |index: usize| {
            let from = CVPixelBufferGetBaseAddressOfPlane(picture, index).cast::<u8>();
            let long = CVPixelBufferGetBytesPerRowOfPlane(picture, index);
            let rows = CVPixelBufferGetHeightOfPlane(picture, index);
            let bytes = if from.is_null() {
                &[]
            } else {
                std::slice::from_raw_parts(from, long * rows)
            };
            (bytes, long as u32)
        };
        let (light, colour) = (plane(0), plane(1));
        if !light.0.is_empty() && !colour.0.is_empty() {
            track::give_planes(&taken.source, light, colour, size);
        }
        CVPixelBufferUnlockBaseAddress(picture, read);
    }
    taken.sized(size.0 & !1, size.1 & !1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{self, Library, track::Captured};
    use objc2_core_video::CVPixelBufferCreate;
    use ows_calls::engine::{Frame, Track};
    use std::{
        ptr::NonNull,
        sync::{Arc, Mutex},
        time::Instant,
    };

    /// No camera is opened: the picture is made here, as the system hands one over.
    #[test]
    fn a_person_sees_what_the_camera_gives() {
        let library = Library::new(false);
        let (track, source) = library::pictures(&library.factory, (64, 48), false);
        let taken = Taken {
            source,
            size: Arc::default(),
        };
        let mut made = std::ptr::null_mut();
        // SAFETY: the system makes it, and nothing gives it back before the test is over.
        let picture = unsafe {
            CVPixelBufferCreate(None, 64, 48, PLANES, None, NonNull::from(&mut made));
            &*made
        };
        // A pure green. SAFETY: the planes are written while they are locked, and as far as they go.
        unsafe {
            let write = CVPixelBufferLockFlags::empty();
            assert_eq!(CVPixelBufferLockBaseAddress(picture, write), 0);
            for (plane, colours) in [(0, [145, 145]), (1, [54, 34])] {
                let to = CVPixelBufferGetBaseAddressOfPlane(picture, plane).cast::<u8>();
                let bytes = CVPixelBufferGetBytesPerRowOfPlane(picture, plane)
                    * CVPixelBufferGetHeightOfPlane(picture, plane);
                for at in 0..bytes {
                    to.add(at).write(colours[at % 2]);
                }
            }
            CVPixelBufferUnlockBaseAddress(picture, write);
        }
        let seen: Arc<Mutex<Option<Frame>>> = Arc::default();
        let kept = seen.clone();
        let own = Captured::new(track, taken.size.clone(), Arc::default(), || {});
        let _watch = own.watch(Box::new(move |frame| *kept.lock().unwrap() = Some(frame)));
        let green = |frame: &Frame| {
            let point = &frame.points[..3];
            point[0] < 10 && point[1] > 245 && point[2] < 10
        };
        let began = Instant::now();
        while !seen.lock().unwrap().as_ref().is_some_and(green) {
            assert!(began.elapsed() < Duration::from_secs(5), "nothing is seen");
            assert!(give(picture, &taken).is_ok());
            std::thread::sleep(Duration::from_millis(30));
        }
        let size = seen
            .lock()
            .unwrap()
            .as_ref()
            .map(|it| (it.width, it.height));
        assert_eq!((size, own.size()), (Some((64, 48)), Some((64, 48))));
    }
}

//! Whether the system lets this program use the microphone and the camera. Only a Mac asks the person, once, when the
//! device is first wanted. Windows and Linux say no by not opening it.

use ows_calls::engine::Failure;

#[cfg(target_os = "macos")]
pub fn microphone() -> impl Future<Output = Result<(), Failure>> + Send {
    // SAFETY: a constant of the system, there since the macOS this client needs.
    asked(unsafe { objc2_av_foundation::AVMediaTypeAudio })
}
#[cfg(target_os = "macos")]
pub fn camera() -> impl Future<Output = Result<(), Failure>> + Send {
    // SAFETY: as above.
    asked(unsafe { objc2_av_foundation::AVMediaTypeVideo })
}

#[cfg(target_os = "macos")]
fn asked(
    kind: Option<&'static objc2_av_foundation::AVMediaType>,
) -> impl Future<Output = Result<(), Failure>> + Send + use<> {
    // The system's objects stay on this thread: only its answer is waited for elsewhere.
    let known = ask(kind);
    async move {
        let yes = match known? {
            Some(answer) => answer.await.unwrap_or(false),
            None => true,
        };
        if yes { Ok(()) } else { Err(Failure::Denied) }
    }
}

/// What the system knows already, or where it will say what the person answers.
#[cfg(target_os = "macos")]
fn ask(
    kind: Option<&objc2_av_foundation::AVMediaType>,
) -> Result<Option<futures_channel::oneshot::Receiver<bool>>, Failure> {
    use objc2_av_foundation::{AVAuthorizationStatus as Status, AVCaptureDevice};

    let kind = kind.ok_or(Failure::Unsupported)?;
    // SAFETY: both kinds are ones this method knows, any other raises an exception.
    match unsafe { AVCaptureDevice::authorizationStatusForMediaType(kind) } {
        Status::Authorized => return Ok(None),
        Status::NotDetermined => {}
        _ => return Err(Failure::Denied),
    }
    let (answer, answered) = futures_channel::oneshot::channel();
    let answer = std::sync::Mutex::new(Some(answer));
    let block = block2::RcBlock::new(move |yes: objc2::runtime::Bool| {
        if let Some(answer) = answer.lock().unwrap().take() {
            let _ = answer.send(yes.as_bool());
        }
    });
    // SAFETY: the system keeps a copy of the block, which may be called from any thread.
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(kind, &block) };
    Ok(Some(answered))
}

#[cfg(not(target_os = "macos"))]
pub async fn microphone() -> Result<(), Failure> {
    Ok(())
}
#[cfg(not(target_os = "macos"))]
pub async fn camera() -> Result<(), Failure> {
    Ok(())
}

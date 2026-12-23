//! What WebKit asks while a page is shown. Each question is answered here at once by the lock; the client only hears of
//! it, through the channel, once GPUI is free.

use super::panel;
use crate::{
    lock::{Lock, Verdict},
    told::{Fault, Said, Told},
};
use block2::{DynBlock, RcBlock};
use futures_channel::mpsc::UnboundedSender;
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, Bool, ProtocolObject},
    sel,
};
use objc2_app_kit::NSPrintOperation;
use objc2_foundation::{
    MainThreadMarker, NSArray, NSData, NSError, NSHTTPURLResponse, NSObject, NSObjectProtocol,
    NSSize, NSString, NSURL, NSURLRequest, NSURLResponse,
};
use objc2_web_kit::{
    WKDownload, WKDownloadDelegate, WKFrameInfo, WKMediaCaptureType, WKNavigation,
    WKNavigationAction, WKNavigationActionPolicy, WKNavigationDelegate, WKNavigationResponse,
    WKNavigationResponsePolicy, WKNavigationType, WKOpenPanelParameters, WKPermissionDecision,
    WKScriptMessage, WKScriptMessageHandler, WKSecurityOrigin, WKUIDelegate,
    WKUserContentController, WKWebView, WKWebViewConfiguration, WKWindowFeatures,
};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    path::PathBuf,
};

/// A file on its way to the disk: it is written beside its place, and takes its name when it is whole.
struct Saving {
    download: Retained<WKDownload>,
    partial: PathBuf,
    to: PathBuf,
}

pub(super) struct State {
    lock: Lock,
    tell: UnboundedSender<Told>,
    saving: RefCell<Vec<Saving>>,
    printed: RefCell<Option<RcBlock<dyn Fn()>>>,
    /// Whether the page has drawn, so that a file it saves is not taken for a page that did not load.
    shown: Cell<bool>,
}

define_class!(
    // SAFETY: `NSObject` has no requirements for subclasses, and the class does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = State]
    pub(super) struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl WKNavigationDelegate for Delegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn navigates(
            &self,
            _view: &WKWebView,
            action: &WKNavigationAction,
            decide: &DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            decide.call((self.navigation(action),));
        }

        #[unsafe(method(webView:decidePolicyForNavigationResponse:decisionHandler:))]
        fn answers(
            &self,
            _view: &WKWebView,
            answer: &WKNavigationResponse,
            decide: &DynBlock<dyn Fn(WKNavigationResponsePolicy)>,
        ) {
            // SAFETY: WebKit passes a live response on the main thread.
            let (shows, response) = unsafe { (answer.canShowMIMEType(), answer.response()) };
            decide.call((if shows && !is_attachment(&response) {
                WKNavigationResponsePolicy::Allow
            } else {
                WKNavigationResponsePolicy::Download
            },));
        }

        #[unsafe(method(webView:didStartProvisionalNavigation:))]
        fn begins(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>) {
            self.tell(Told::Began);
        }
        #[unsafe(method(webView:didCommitNavigation:))]
        fn commits(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>) {
            self.ivars().shown.set(true);
            self.tell(Told::Shown);
        }
        #[unsafe(method(webView:didFinishNavigation:))]
        fn finishes(&self, _view: &WKWebView, _navigation: Option<&WKNavigation>) {
            self.tell(Told::Done);
        }
        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn cannot_load(
            &self,
            _view: &WKWebView,
            _navigation: Option<&WKNavigation>,
            error: &NSError,
        ) {
            self.failed(error);
        }
        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn breaks_off(
            &self,
            _view: &WKWebView,
            _navigation: Option<&WKNavigation>,
            error: &NSError,
        ) {
            self.failed(error);
        }
        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn ended(&self, _view: &WKWebView) {
            self.ivars().shown.set(false);
            self.tell(Told::Failed(Fault::Ended));
        }

        #[unsafe(method(webView:navigationAction:didBecomeDownload:))]
        fn action_saves(
            &self,
            _view: &WKWebView,
            _action: &WKNavigationAction,
            download: &WKDownload,
        ) {
            self.saves(download);
        }
        #[unsafe(method(webView:navigationResponse:didBecomeDownload:))]
        fn answer_saves(
            &self,
            _view: &WKWebView,
            _answer: &WKNavigationResponse,
            download: &WKDownload,
        ) {
            self.saves(download);
        }
    }

    unsafe impl WKUIDelegate for Delegate {
        // No window is ever made: what asks for one opens in the client or in the browser.
        #[unsafe(method_id(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:))]
        fn wants_window(
            &self,
            _view: &WKWebView,
            _configuration: &WKWebViewConfiguration,
            action: &WKNavigationAction,
            _features: &WKWindowFeatures,
        ) -> Option<Retained<WKWebView>> {
            // SAFETY: WebKit passes a live action on the main thread.
            let request = unsafe { action.request() };
            self.opens(&address(&request));
            None
        }

        // WebKit grants the microphone and the camera to whoever asks when a delegate does not say otherwise.
        #[unsafe(method(webView:requestMediaCapturePermissionForOrigin:initiatedByFrame:type:decisionHandler:))]
        fn wants_to_listen(
            &self,
            _view: &WKWebView,
            _origin: &WKSecurityOrigin,
            _frame: &WKFrameInfo,
            _what: WKMediaCaptureType,
            decide: &DynBlock<dyn Fn(WKPermissionDecision)>,
        ) {
            decide.call((WKPermissionDecision::Deny,));
        }

        #[unsafe(method(webView:runOpenPanelWithParameters:initiatedByFrame:completionHandler:))]
        fn wants_files(
            &self,
            view: &WKWebView,
            parameters: &WKOpenPanelParameters,
            _frame: &WKFrameInfo,
            chosen: &DynBlock<dyn Fn(*mut NSArray<NSURL>)>,
        ) {
            panel::choose(view, parameters, chosen.copy(), self.mtm());
        }
    }

    unsafe impl WKDownloadDelegate for Delegate {
        #[unsafe(method(download:decideDestinationUsingResponse:suggestedFilename:completionHandler:))]
        fn asks_where(
            &self,
            download: &WKDownload,
            _response: &NSURLResponse,
            name: &NSString,
            decide: &DynBlock<dyn Fn(*mut NSURL)>,
        ) {
            use objc2::Message;
            let (this, download, decide) = (self.retain(), download.retain(), decide.copy());
            let reply = Box::new(move |to: Option<PathBuf>| {
                let Some(to) = to else {
                    return decide.call((std::ptr::null_mut(),));
                };
                let partial = beside(&to);
                let url = NSURL::fileURLWithPath(&NSString::from_str(&partial.to_string_lossy()));
                this.ivars().saving.borrow_mut().push(Saving {
                    download,
                    partial,
                    to,
                });
                decide.call((Retained::as_ptr(&url).cast_mut(),));
            });
            self.tell(Told::Save {
                name: name.to_string(),
                reply,
            });
        }
        #[unsafe(method(downloadDidFinish:))]
        fn saved(&self, download: &WKDownload) {
            let Some(Saving { partial, to, .. }) = self.take(download) else {
                return;
            };
            self.tell(match std::fs::rename(&partial, &to) {
                Ok(()) => Told::Saved(to),
                Err(error) => Told::NotSaved(error.to_string()),
            });
        }
        #[unsafe(method(download:didFailWithError:resumeData:))]
        fn not_saved(&self, download: &WKDownload, error: &NSError, _resume: Option<&NSData>) {
            // Without a place chosen for it, the person said no: that is no failure.
            if let Some(Saving { partial, .. }) = self.take(download) {
                let _ = std::fs::remove_file(partial);
                self.tell(Told::NotSaved(error.localizedDescription().to_string()));
            }
        }
    }

    unsafe impl WKScriptMessageHandler for Delegate {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn says(&self, _controller: &WKUserContentController, message: &WKScriptMessage) {
            // SAFETY: WebKit passes a live message on the main thread.
            let (body, frame) = unsafe { (message.body(), message.frameInfo()) };
            // SAFETY: The frame of a live message is live.
            let (main, origin) = unsafe { (frame.isMainFrame(), frame.securityOrigin()) };
            if !main || !self.ivars().lock.is_home(&origin_of(&origin)) {
                return;
            }
            let said = body
                .downcast_ref::<NSString>()
                .and_then(|text| Said::parse(&text.to_string()));
            if let Some(said) = said {
                self.tell(Told::Said(said));
            }
        }
    }

    impl Delegate {
        // `window.print()` of the page, and of the frames the editors print from. WebKit has no public way to hear of
        // it; it asks a delegate that answers to this name, and does nothing where none does.
        #[unsafe(method(_webView:printFrame:pdfFirstPageSize:completionHandler:))]
        fn prints(
            &self,
            view: &WKWebView,
            frame: &AnyObject,
            _first_page: NSSize,
            done: &DynBlock<dyn Fn()>,
        ) {
            let done = done.copy();
            if let Some(operation) = panel::frame_operation(view, frame) {
                // The page takes its frame away once it hears that the printing is over.
                *self.ivars().printed.borrow_mut() = Some(done);
                self.print(view, &operation);
            } else {
                done.call(());
            }
        }

        #[unsafe(method(printOperationDidRun:success:contextInfo:))]
        fn printed(&self, _operation: &NSPrintOperation, _success: Bool, _context: *mut c_void) {
            let done = self.ivars().printed.borrow_mut().take();
            if let Some(done) = done {
                done.call(());
            }
        }
    }
);

impl Delegate {
    pub fn new(lock: Lock, tell: UnboundedSender<Told>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(State {
            lock,
            tell,
            saving: RefCell::default(),
            printed: RefCell::default(),
            shown: Cell::new(false),
        });
        // SAFETY: `init` of `NSObject` takes nothing and answers the object.
        unsafe { msg_send![super(this), init] }
    }

    fn tell(&self, told: Told) {
        // Nobody listens any more once the view is gone.
        let _ = self.ivars().tell.unbounded_send(told);
    }

    fn navigation(&self, action: &WKNavigationAction) -> WKNavigationActionPolicy {
        // SAFETY: WebKit passes a live action on the main thread.
        let (address, asked, saves, frame) = unsafe {
            (
                address(&action.request()),
                action.navigationType() == WKNavigationType::LinkActivated,
                action.shouldPerformDownload(),
                action.targetFrame(),
            )
        };
        let lock = &self.ivars().lock;
        let Some(frame) = frame else {
            self.opens(&address);
            return WKNavigationActionPolicy::Cancel;
        };
        // SAFETY: As above.
        let main = unsafe { frame.isMainFrame() };
        let verdict = match lock.view(&address, asked) {
            // `<a download>` names a file, also where the address is the page's own.
            Verdict::Load | Verdict::Save if saves => Verdict::Save,
            verdict if main => verdict,
            _ => lock.frame(&address, asked),
        };
        match verdict {
            Verdict::Load => WKNavigationActionPolicy::Allow,
            Verdict::Save => WKNavigationActionPolicy::Download,
            Verdict::Browser => {
                self.tell(Told::Browser(address));
                WKNavigationActionPolicy::Cancel
            }
            Verdict::Refuse => WKNavigationActionPolicy::Cancel,
        }
    }

    /// Something asked for a window of its own.
    fn opens(&self, address: &str) {
        match self.ivars().lock.view(address, true) {
            Verdict::Load | Verdict::Save if self.ivars().lock.is_home(address) => {
                self.tell(Told::Window(address.to_owned()));
            }
            Verdict::Browser => self.tell(Told::Browser(address.to_owned())),
            _ => {}
        }
    }

    fn saves(&self, download: &WKDownload) {
        // SAFETY: The delegate is kept by whoever keeps the view, and WebKit holds it weakly.
        unsafe { download.setDelegate(Some(ProtocolObject::from_ref(self))) };
    }
    fn take(&self, download: &WKDownload) -> Option<Saving> {
        let mut saving = self.ivars().saving.borrow_mut();
        let at = saving
            .iter()
            .position(|saving| std::ptr::eq(&*saving.download, download))?;
        Some(saving.remove(at))
    }

    fn failed(&self, error: &NSError) {
        // Another load took its place (-999), or the lock or a file it saves ended this one (WebKit's 102).
        const GIVEN_UP: [isize; 2] = [-999, 102];
        let code = error.code();
        if GIVEN_UP.contains(&code) {
            if !self.ivars().shown.get() {
                self.tell(Told::Done);
            }
            return;
        }
        // The codes of `NSURLError` for a network that is away and for a server that does not answer.
        const OFFLINE: [isize; 8] = [-1001, -1003, -1004, -1005, -1006, -1009, -1018, -1020];
        self.tell(Told::Failed(if OFFLINE.contains(&code) {
            Fault::Offline
        } else {
            Fault::Other(error.localizedDescription().to_string())
        }));
    }

    pub fn print(&self, view: &WKWebView, operation: &NSPrintOperation) {
        panel::print(
            view,
            operation,
            self,
            sel!(printOperationDidRun:success:contextInfo:),
        );
    }
}

fn address(request: &NSURLRequest) -> String {
    request
        .URL()
        .and_then(|url| url.absoluteString())
        .map(|address| address.to_string())
        .unwrap_or_default()
}

/// The origin as an address, for the lock.
fn origin_of(origin: &WKSecurityOrigin) -> String {
    // SAFETY: Read on the main thread from a live object.
    let (scheme, host, port) = unsafe { (origin.protocol(), origin.host(), origin.port()) };
    if port == 0 {
        format!("{scheme}://{host}/")
    } else {
        format!("{scheme}://{host}:{port}/")
    }
}

fn is_attachment(response: &NSURLResponse) -> bool {
    response
        .downcast_ref::<NSHTTPURLResponse>()
        .and_then(|response| {
            response.valueForHTTPHeaderField(&NSString::from_str("Content-Disposition"))
        })
        .is_some_and(|value| {
            value
                .to_string()
                .to_ascii_lowercase()
                .starts_with("attachment")
        })
}

/// Where a file is written until it is whole: WebKit writes only where nothing is.
fn beside(to: &std::path::Path) -> PathBuf {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    let mark = std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default();
    to.with_file_name(format!(".{name}.{}.part", mark.as_nanos()))
}

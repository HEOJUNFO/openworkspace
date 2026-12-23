//! The system's own panels for a page: choosing files, and printing.

use super::delegate::Delegate;
use block2::RcBlock;
use objc2::{MainThreadMarker, msg_send, rc::Retained, runtime::AnyObject, runtime::Sel, sel};
use objc2_app_kit::{NSModalResponseOK, NSOpenPanel, NSPrintInfo, NSPrintOperation};
use objc2_foundation::{NSArray, NSObjectProtocol, NSURL};
use objc2_web_kit::{WKOpenPanelParameters, WKWebView};

/// Lets the person choose the files an `<input type="file">` asks for, in a sheet of the window.
pub(super) fn choose(
    view: &WKWebView,
    parameters: &WKOpenPanelParameters,
    chosen: RcBlock<dyn Fn(*mut NSArray<NSURL>)>,
    mtm: MainThreadMarker,
) {
    let answer = move |files: Option<Retained<NSArray<NSURL>>>| {
        // The files live until the call is over.
        let given = files.as_ref().map_or(std::ptr::null(), Retained::as_ptr);
        chosen.call((given.cast_mut(),));
    };
    #[cfg(feature = "testing")]
    if let Some(files) = crate::testing::files_to_choose() {
        let files: Vec<_> = files
            .iter()
            .map(|path| {
                NSURL::fileURLWithPath(&objc2_foundation::NSString::from_str(
                    &path.to_string_lossy(),
                ))
            })
            .collect();
        return answer(Some(NSArray::from_retained_slice(&files)));
    }
    let Some(window) = view.window() else {
        return answer(None);
    };
    let panel = NSOpenPanel::openPanel(mtm);
    // SAFETY: Read on the main thread from the live parameters WebKit passes.
    let (several, folders) = unsafe {
        (
            parameters.allowsMultipleSelection(),
            parameters.allowsDirectories(),
        )
    };
    panel.setAllowsMultipleSelection(several);
    panel.setCanChooseDirectories(folders);
    panel.setCanChooseFiles(true);
    let shown = panel.clone();
    let done = RcBlock::new(move |response| {
        answer((response == NSModalResponseOK).then(|| shown.URLs()));
    });
    panel.beginSheetModalForWindow_completionHandler(&window, &done);
}

/// The printing of one frame of the page, by a method WebKit does not document. None where it has it no longer.
pub(super) fn frame_operation(
    view: &WKWebView,
    frame: &AnyObject,
) -> Option<Retained<NSPrintOperation>> {
    if !view.respondsToSelector(sel!(_printOperationWithPrintInfo:forFrame:)) {
        return None;
    }
    let info = NSPrintInfo::sharedPrintInfo();
    // SAFETY: The view answers to the selector, which takes the print's settings and the handle WebKit passed.
    unsafe { msg_send![view, _printOperationWithPrintInfo: &*info, forFrame: frame] }
}

pub(super) fn page_operation(view: &WKWebView) -> Retained<NSPrintOperation> {
    // SAFETY: Called on the main thread with the shared settings.
    unsafe { view.printOperationWithPrintInfo(&NSPrintInfo::sharedPrintInfo()) }
}

/// Shows the system's print dialog as a sheet of the window, and tells `delegate` when it is over.
pub(super) fn print(
    view: &WKWebView,
    operation: &NSPrintOperation,
    delegate: &Delegate,
    over: Sel,
) {
    let Some(window) = view.window() else {
        return;
    };
    // WebKit's view for printing has no size of its own, and AppKit refuses to print nothing.
    if let Some(sheet) = operation.view() {
        sheet.setFrame(view.bounds());
    }
    #[cfg(feature = "testing")]
    super::testing::print_to_file(operation);
    // SAFETY: `delegate` answers to `over` with the signature AppKit documents, and lives as long as the view.
    unsafe {
        operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
            &window,
            Some(delegate),
            Some(over),
            std::ptr::null_mut(),
        );
    }
}

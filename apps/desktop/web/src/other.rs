//! Windows and Linux: WebView2 and WebKitGTK through `wry`, as children of the window. They stand in front of
//! whatever GPUI draws, so a view is taken away while something of the client stands over its place, and it goes with
//! the element that shows it.
//!
//! On Linux the window has to be one of X11 or XWayland. On Wayland no view can be made, and the page says so.

use crate::{
    lock::{Lock, Verdict},
    page::NOTICES,
    told::{Fault, Plan, Said, Told},
};
use anyhow::{Context as _, Result};
use futures_channel::{mpsc::UnboundedSender, oneshot};
use gpui::{
    AnyElement, App, AppContext, Entity, FocusHandle, Focusable, Hsla, IntoElement, ParentElement,
    RenderOnce, Rgba, Styled, Window, div,
};
use gpui_webview::{WebView, WebViewHandle};
use ows_client::api::ViewCookie;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Mutex,
    time::UNIX_EPOCH,
};
use wry::{NewWindowResponse, PermissionResponse, WebViewBuilder, cookie::Cookie, http::Request};

/// Whether the view stands in front of what GPUI draws.
pub(crate) const COVERS: bool = true;
/// Whether a page stays on the screen when loading it again fails. WebView2 puts a page about the failure in its place.
pub(crate) const STAYS: bool = cfg!(not(windows));

pub(crate) struct Native {
    view: Entity<WebView>,
    handle: WebViewHandle,
    tell: UnboundedSender<Told>,
}

impl Native {
    pub fn new(
        plan: Plan,
        tell: UnboundedSender<Told>,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<Self> {
        #[cfg(windows)]
        let mut kept = {
            // WebView2 wants a folder even for a session that it keeps in memory.
            let folder = std::env::temp_dir().join("open-workspace-web");
            wry::WebContext::new(Some(folder))
        };
        #[cfg(windows)]
        let builder = WebViewBuilder::new_with_web_context(&mut kept);
        #[cfg(not(windows))]
        let builder = WebViewBuilder::new();
        let builder = builder
            .with_incognito(true)
            .with_devtools(cfg!(debug_assertions))
            .with_general_autofill_enabled(false)
            .with_permission_handler(|_| PermissionResponse::Deny)
            .with_new_window_req_handler({
                let (lock, tell) = (plan.lock.clone(), tell.clone());
                move |address, _| {
                    opens(&lock, &tell, address);
                    NewWindowResponse::Deny
                }
            });
        let builder = saves(builder, &tell);
        let given_text = plan.script.is_none();
        let builder = match plan.script {
            Some(script) => builder
                .with_initialization_script_for_main_only(script, true)
                .with_initialization_script_for_main_only(NOTICES, true)
                .with_ipc_handler({
                    let (lock, tell) = (plan.lock.clone(), tell.clone());
                    move |message: Request<String>| {
                        if lock.is_home(&message.uri().to_string())
                            && let Some(said) = Said::parse(message.body())
                        {
                            let _ = tell.unbounded_send(Told::Said(said));
                        }
                    }
                }),
            // Without any script WebKitGTK would not answer the client either: see `guard`.
            None if cfg!(target_os = "linux") => builder,
            None => builder.with_javascript_disabled(),
        };
        let view = WebView::build(builder, window, cx)?;
        follow(&view, &tell)?;
        guard(&view, plan.lock, &tell, given_text)?;
        let handle = view.handle();
        let _ = handle.raw().set_visible(false);
        let native = Self {
            view: cx.new(|_| view),
            handle,
            tell,
        };
        native.set_dark(plan.dark, cx);
        Ok(native)
    }

    /// Loads an address of the workspace. The session is in the view's cookie store before anything is asked for.
    pub fn load(&self, address: &str, cookie: Option<ViewCookie>) {
        let load = || -> Result<()> {
            if let Some(cookie) = cookie {
                let mut cookie = Cookie::parse(cookie.header())?.into_owned();
                let url = url::Url::parse(address)?;
                cookie.set_domain(url.host_str().context("no host")?.to_owned());
                self.handle.raw().set_cookie(&cookie)?;
            }
            Ok(self.handle.raw().load_url(address)?)
        };
        self.report(load());
    }
    /// The text's own policy is what lets its pictures come, or not.
    pub fn show(&self, html: &str, _pictures: bool) {
        self.report(self.handle.raw().load_html(html).map_err(Into::into));
    }
    fn report(&self, done: Result<()>) {
        if let Err(error) = done {
            let fault = Fault::Other(error.to_string());
            let _ = self.tell.unbounded_send(Told::Failed(fault));
        }
    }

    pub fn reload(&self) {
        let _ = self.handle.raw().reload();
    }
    pub fn back(&self) {
        let _ = self.handle.raw().go_back();
    }
    pub fn print(&self, _window: &mut Window) {
        let _ = self.handle.raw().print();
    }

    /// Runs a script of the client's, and answers what it says as text.
    pub fn run(&self, script: &str) -> oneshot::Receiver<Option<String>> {
        let (send, answer) = oneshot::channel();
        let send = Mutex::new(Some(send));
        let _ = self
            .handle
            .raw()
            .evaluate_script_with_callback(script, move |value| {
                if let Some(send) = send.lock().ok().and_then(|mut send| send.take()) {
                    let _ = send.send(text_of(&value));
                }
            });
        answer
    }

    /// Finds text in the page, on from what was found last, and answers whether it is there.
    pub fn find(&self, text: &str, backwards: bool) -> oneshot::Receiver<bool> {
        let (send, answer) = oneshot::channel();
        let send = Mutex::new(Some(send));
        let text = serde_json::Value::from(text);
        let _ = self.handle.raw().evaluate_script_with_callback(
            &format!("window.find({text}, false, {backwards}, true)"),
            move |found| {
                if let Some(send) = send.lock().ok().and_then(|mut send| send.take()) {
                    let _ = send.send(found == "true");
                }
            },
        );
        answer
    }

    pub fn zoom(&self, zoom: f64, cx: &App) {
        let _ = self.view.read(cx).set_zoom(zoom);
    }
    pub fn set_dark(&self, dark: bool, cx: &App) {
        let theme = if dark {
            wry::Theme::Dark
        } else {
            wry::Theme::Light
        };
        let _ = self.view.read(cx).set_theme(theme);
    }
    /// The color where the page has not drawn yet.
    pub fn set_background(&self, color: Hsla, _cx: &mut App) {
        let Rgba { r, g, b, .. } = color.into();
        let [r, g, b] = [r, g, b].map(|part| (part * 255.).round() as u8);
        let _ = self.handle.raw().set_background_color((r, g, b, 255));
    }

    pub fn element(&self) -> AnyElement {
        Drawn {
            view: self.view.clone(),
            handle: self.handle.clone(),
        }
        .into_any_element()
    }
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.view.focus_handle(cx)
    }
    pub fn take_keyboard(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.view.focus_handle(cx), cx);
        let _ = self.view.read(cx).focus();
    }

    /// Each view keeps its session in memory for itself, and gives it up when it goes.
    pub fn forget() {}
}

/// The view's own keys are the browser's here, Cut, Copy and Paste among them.
pub(crate) fn keys(_: &mut App) {}

/// Shows the view as long as it is drawn. A child of the window would otherwise stay where it was last put.
#[derive(IntoElement)]
struct Drawn {
    view: Entity<WebView>,
    handle: WebViewHandle,
}
impl RenderOnce for Drawn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The state of an element goes with the first frame that is drawn without it.
        window.use_keyed_state("web-view-drawn", cx, |_, _| Hides(self.handle));
        div().size_full().child(self.view)
    }
}
struct Hides(WebViewHandle);
impl Drop for Hides {
    fn drop(&mut self) {
        let _ = self.0.raw().focus_parent();
        let _ = self.0.raw().set_visible(false);
    }
}

/// Follows how a page gets on. `wry` tells when one ends, and not whether it came.
#[cfg(windows)]
fn follow(view: &WebView, tell: &UnboundedSender<Told>) -> Result<()> {
    use webview2_com::{
        ContentLoadingEventHandler, Microsoft::Web::WebView2::Win32::*,
        NavigationCompletedEventHandler, ProcessFailedEventHandler,
    };
    use wry::WebViewExtWindows;

    let failed = Rc::new(std::cell::Cell::new(false));
    let shows = ContentLoadingEventHandler::create({
        let (failed, tell) = (failed.clone(), tell.clone());
        Box::new(move |_, page| {
            let mut of_a_failure = Default::default();
            if let Some(page) = page {
                // SAFETY: WebView2 passes what it tells of, and writes the answer where it is told to.
                unsafe { page.IsErrorPage(&mut of_a_failure)? };
            }
            failed.set(of_a_failure.as_bool());
            if !failed.get() {
                let _ = tell.unbounded_send(Told::Shown);
            }
            Ok(())
        })
    });
    let ends = NavigationCompletedEventHandler::create({
        let tell = tell.clone();
        Box::new(move |_, page| {
            let mut why = COREWEBVIEW2_WEB_ERROR_STATUS::default();
            if let Some(page) = page {
                // SAFETY: As above.
                unsafe { page.WebErrorStatus(&mut why)? };
            }
            let told = match why {
                // A file that is saved ends its load too, and leaves the page as it is.
                _ if !failed.take() => Told::Done,
                COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT
                | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED
                | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET
                | COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED
                | COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED
                | COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE
                | COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => Told::Failed(Fault::Offline),
                _ => Told::Failed(Fault::Other(format!("WebView2 says {}", why.0))),
            };
            let _ = tell.unbounded_send(told);
            Ok(())
        })
    });
    let dies = ProcessFailedEventHandler::create({
        let tell = tell.clone();
        Box::new(move |_, process| {
            let mut which = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            if let Some(process) = process {
                // SAFETY: As above.
                unsafe { process.ProcessFailedKind(&mut which)? };
            }
            // WebView2 starts its other processes again by itself.
            if matches!(
                which,
                COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                    | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
            ) {
                let _ = tell.unbounded_send(Told::Failed(Fault::Ended));
            }
            Ok(())
        })
    });
    let view = view.webview();
    // The view keeps its handlers as long as it lives, so nobody asks for the tokens that take them back.
    let mut token = 0;
    // SAFETY: On the thread of the view, with handlers of the kind each takes.
    unsafe {
        view.add_ContentLoading(&shows, &mut token)?;
        view.add_NavigationCompleted(&ends, &mut token)?;
        view.add_ProcessFailed(&dies, &mut token)?;
    }
    Ok(())
}

/// Follows how a page gets on. `wry` tells when one ends, and not whether it came.
#[cfg(target_os = "linux")]
fn follow(view: &WebView, tell: &UnboundedSender<Told>) -> Result<()> {
    use webkit2gtk::{LoadEvent, NetworkError, PolicyError, WebViewExt};
    use wry::WebViewExtUnix;

    let view = view.webview();
    let told = tell.clone();
    view.connect_load_changed(move |_, event| {
        let _ = match event {
            LoadEvent::Committed => told.unbounded_send(Told::Shown),
            LoadEvent::Finished => told.unbounded_send(Told::Done),
            _ => return,
        };
    });
    // What answers true below keeps the engine from showing a page of its own about it.
    let told = tell.clone();
    view.connect_load_failed(move |_, _, _, error| {
        // Another load took its place, or the lock or a file it saves ended this one.
        let given_up = error.matches(NetworkError::Cancelled)
            || error.matches(PolicyError::FrameLoadInterruptedByPolicyChange);
        if !given_up {
            let _ = told.unbounded_send(Told::Failed(Fault::Offline));
        }
        true
    });
    let told = tell.clone();
    view.connect_load_failed_with_tls_errors(move |_, _, _, errors| {
        let why = format!("the certificate is refused: {errors:?}");
        let _ = told.unbounded_send(Told::Failed(Fault::Other(why)));
        true
    });
    let told = tell.clone();
    view.connect_web_process_terminated(move |_, _| {
        let _ = told.unbounded_send(Told::Failed(Fault::Ended));
    });
    Ok(())
}

/// Whether the view goes to an address. What it does not load itself is opened where it belongs.
fn goes(verdict: Verdict, tell: &UnboundedSender<Told>, address: String) -> bool {
    match verdict {
        // The engine saves what it does not show.
        Verdict::Load | Verdict::Save => true,
        Verdict::Browser => {
            let _ = tell.unbounded_send(Told::Browser(address));
            false
        }
        Verdict::Refuse => false,
    }
}

/// Holds the page and its frames to what each may show. `wry` passes on the address alone, and not who asked for it.
#[cfg(windows)]
fn guard(view: &WebView, lock: Lock, tell: &UnboundedSender<Told>, given_text: bool) -> Result<()> {
    use webview2_com::{CoTaskMemPWSTR, NavigationStartingEventHandler, take_pwstr};
    use wry::WebViewExtWindows;

    let asks = |of_a_frame: bool| {
        let (lock, tell) = (lock.clone(), tell.clone());
        // Given text arrives as an address of its own.
        let first = std::cell::Cell::new(given_text && !of_a_frame);
        NavigationStartingEventHandler::create(Box::new(move |_, going| {
            let Some(going) = going else {
                return Ok(());
            };
            let mut address = CoTaskMemPWSTR::default().take();
            let mut asked = Default::default();
            // SAFETY: WebView2 passes what it asks about, and the text it hands over is given back by `take_pwstr`.
            let address = unsafe {
                going.Uri(&mut address)?;
                going.IsUserInitiated(&mut asked)?;
                take_pwstr(address)
            };
            if first.take() {
                return Ok(());
            }
            let verdict = if of_a_frame {
                lock.frame(&address, asked.as_bool())
            } else {
                lock.view(&address, asked.as_bool())
            };
            if !goes(verdict, &tell, address) {
                // SAFETY: As above.
                unsafe { going.SetCancel(true)? };
            }
            Ok(())
        }))
    };
    let view = view.webview();
    let mut token = 0;
    // SAFETY: On the thread of the view, with handlers of the kind it takes, which it keeps as long as it lives.
    unsafe {
        view.add_NavigationStarting(&asks(false), &mut token)?;
        view.add_FrameNavigationStarting(&asks(true), &mut token)?;
    }
    Ok(())
}

/// WebKitGTK asks for the frames of a page as it does for the page, and does not say which it is. So the page is held
/// to what its frames may show, and only a person's click opens the browser. `wry` passes on the address alone.
#[cfg(target_os = "linux")]
fn guard(view: &WebView, lock: Lock, tell: &UnboundedSender<Told>, given_text: bool) -> Result<()> {
    use webkit2gtk::{
        NavigationPolicyDecision, NavigationPolicyDecisionExt, PolicyDecisionExt,
        PolicyDecisionType, SettingsExt, URIRequestExt, WebViewExt, glib::object::Cast,
    };
    use wry::WebViewExtUnix;

    let (view, tell) = (view.webview(), tell.clone());
    // Given text runs no script. With scripts off the client could not ask it how high it is, so WebKitGTK takes the
    // text's own out as it reads it.
    if let Some(settings) = WebViewExt::settings(&view)
        && given_text
    {
        settings.set_enable_javascript_markup(false);
    }
    view.connect_decide_policy(move |_, decision, kind| {
        if kind != PolicyDecisionType::NavigationAction {
            return false;
        }
        let action = decision
            .downcast_ref::<NavigationPolicyDecision>()
            .and_then(NavigationPolicyDecisionExt::navigation_action);
        let Some(action) = action else {
            return false;
        };
        let asked = action.is_user_gesture();
        let address = action.request().and_then(|request| request.uri());
        let address = address
            .map(|address| address.to_string())
            .unwrap_or_default();
        let verdict = match lock.view(&address, asked) {
            Verdict::Load => Verdict::Load,
            _ => lock.frame(&address, asked),
        };
        if goes(verdict, &tell, address) {
            decision.use_();
        } else {
            decision.ignore();
        }
        true
    });
    Ok(())
}

/// What the page wants a window for: a place of the workspace is the client's to open, the rest is the browser's.
fn opens(lock: &Lock, tell: &UnboundedSender<Told>, address: String) {
    let told = if lock.is_home(&address) {
        Told::Window(address)
    } else if lock.view(&address, true) == Verdict::Browser {
        Told::Browser(address)
    } else {
        return;
    };
    let _ = tell.unbounded_send(told);
}

/// A file on its way to the disk.
struct Saving {
    address: String,
    name: String,
    partial: PathBuf,
}

/// Saves what the page downloads. The engine wants to know at once where to, so the file is written beside its
/// suggested place under another name, and goes where the person says once it is whole.
fn saves<'a>(builder: WebViewBuilder<'a>, tell: &UnboundedSender<Told>) -> WebViewBuilder<'a> {
    let saving = Rc::new(RefCell::new(Vec::<Saving>::new()));
    let (starts, tell) = (saving.clone(), tell.clone());
    builder
        .with_download_started_handler(move |address, path| {
            let name = path.file_name().unwrap_or_default();
            let name = name.to_string_lossy().into_owned();
            let nanos = UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos();
            path.set_file_name(format!(".{name}.{nanos}.part"));
            starts.borrow_mut().push(Saving {
                address,
                name,
                partial: path.clone(),
            });
            true
        })
        .with_download_completed_handler(move |address, _, whole| {
            let mut saving = saving.borrow_mut();
            let Some(at) = saving.iter().position(|one| one.address == address) else {
                return;
            };
            let Saving { name, partial, .. } = saving.remove(at);
            if !whole {
                let _ = std::fs::remove_file(&partial);
                let _ = tell.unbounded_send(Told::NotSaved(name));
                return;
            }
            let told = tell.clone();
            let reply = Box::new({
                let name = name.clone();
                move |to: Option<PathBuf>| {
                    let Some(to) = to else {
                        let _ = std::fs::remove_file(&partial);
                        return;
                    };
                    let _ = told.unbounded_send(match move_file(&partial, &to) {
                        Ok(()) => Told::Saved(to),
                        Err(_) => Told::NotSaved(name),
                    });
                }
            });
            let _ = tell.unbounded_send(Told::Save { name, reply });
        })
}

/// Moves a file, also from one disk to another.
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    let copied = std::fs::copy(from, to);
    std::fs::remove_file(from)?;
    copied.map(|_| ())
}

/// The answer of a script, which arrives as JSON, as text.
fn text_of(json: &str) -> Option<String> {
    match serde_json::from_str(json).ok()? {
        serde_json::Value::String(text) => Some(text),
        serde_json::Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

//! A place of the workspace in a window of its own, beside the client's window: what a person keeps in sight while
//! they go on elsewhere, such as a conversation. It goes with the client's window, and with the workspace.

use crate::{
    Named, Paints, Route, Words,
    parts::{column, icon_button, row},
    workspace::{Opened, open},
};
use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Context, FontWeight, Global, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, WeakEntity, Window, WindowBounds,
    WindowOptions, div, point, px, size,
};
use gpui_component::{ActiveTheme, Root, TitleBar};
use std::rc::Rc;

const SIZE: (f32, f32) = (460., 640.);
const LEAST: (f32, f32) = (360., 420.);
/// How far each further window stands from the one before.
const STEP: f32 = 28.;

struct One {
    /// What it was opened for. It stays with everything below that place.
    place: Route,
    /// None until the system has opened it.
    window: Option<(AnyWindowHandle, WeakEntity<Apart>)>,
}
#[derive(Default)]
struct Windows {
    open: Vec<One>,
    /// The client's own window.
    client: Option<AnyWindowHandle>,
    _closed: Option<Subscription>,
}
impl Global for Windows {}

struct Apart {
    at: Route,
    page: Rc<dyn Opened>,
    title: SharedString,
}

/// Opens a place in a window of its own, with a page made for it, or brings the window to the front that has it.
pub fn open_apart(
    place: Route,
    page: impl FnOnce(&mut Window, &mut App) -> Box<dyn Opened> + 'static,
    window: &Window,
    cx: &mut App,
) {
    let windows = cx.default_global::<Windows>();
    if let Some(one) = windows.open.iter().find(|one| one.place.path == place.path) {
        if let Some((there, _)) = one.window {
            cx.defer(move |cx| {
                let _ = there.update(cx, |_, window, _| window.activate_window());
            });
        }
        return;
    }
    let own = window.window_handle();
    let from_client = !windows
        .open
        .iter()
        .any(|one| (one.window.as_ref()).is_some_and(|(window, _)| *window == own));
    if from_client {
        windows.client = Some(own);
    }
    let count = windows.open.len() as f32;
    windows.open.push(One {
        place: place.clone(),
        window: None,
    });
    if windows._closed.is_none() {
        let closed = cx.on_window_closed(|cx, id| {
            let windows = cx.global_mut::<Windows>();
            let gone = |one: &One| {
                let window = one.window.as_ref();
                window.is_some_and(|(window, _)| window.window_id() == id)
            };
            windows.open.retain(|one| !gone(one));
            if windows.client.is_some_and(|own| own.window_id() == id) {
                close_all(cx);
            }
        });
        cx.global_mut::<Windows>()._closed = Some(closed);
    }

    let mut bounds = Bounds::centered(None, size(px(SIZE.0), px(SIZE.1)), cx);
    bounds.origin += point(px(STEP * count), px(STEP * count));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(LEAST.0), px(LEAST.1))),
        ..TitleBar::window_options()
    };
    let at = place.clone();
    let opened = cx.open_window(options, move |window, cx| {
        let page: Rc<dyn Opened> = Rc::from(page(window, cx));
        page.go(&at, window, cx);
        let view = cx.new(|_| Apart {
            at: at.clone(),
            page,
            title: SharedString::default(),
        });
        let own = (window.window_handle(), view.downgrade());
        let mut all = cx.global_mut::<Windows>().open.iter_mut();
        if let Some(one) = all.find(|one| one.place == at) {
            one.window = Some(own);
        }
        cx.new(|cx| Root::new(view, window, cx))
    });
    cx.spawn(async move |cx| {
        // Where no window can be opened, the place can be asked for again.
        if opened.await.is_err() {
            cx.update(|cx| {
                let windows = cx.global_mut::<Windows>();
                windows.open.retain(|one| one.place != place);
            });
        }
    })
    .detach();
}

/// Goes to a place in the window that asks for it, where that window is there for the place. Says whether it did.
pub(crate) fn takes(route: &Route, window: &mut Window, cx: &mut App) -> bool {
    let own = window.window_handle();
    let windows = cx.try_global::<Windows>();
    let view = windows
        .into_iter()
        .flat_map(|all| &all.open)
        .find_map(|one| {
            let (window, view) = one.window.as_ref()?;
            let within = route.path.starts_with(&one.place.path);
            view.upgrade().filter(|_| *window == own && within)
        });
    let Some(view) = view else { return false };
    let route = route.clone();
    // An app may open a place from inside its own update.
    window.defer(cx, move |window, cx| {
        let page = view.update(cx, |apart, _| {
            apart.at = route.clone();
            apart.page.clone()
        });
        page.go(&route, window, cx);
    });
    true
}

/// Closes these windows, before the workspace ends that they show.
pub(crate) fn close_all(cx: &mut App) {
    if !cx.has_global::<Windows>() {
        return;
    }
    let windows = std::mem::take(&mut cx.global_mut::<Windows>().open);
    for (window, _) in windows.into_iter().filter_map(|one| one.window) {
        let _ = window.update(cx, |_, window, _| window.remove_window());
    }
}

impl Apart {
    /// Shows in the client's window what this one shows, and closes this one.
    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let own = window.window_handle();
        let windows = cx.global_mut::<Windows>();
        let this = |one: &One| (one.window.as_ref()).is_some_and(|(window, _)| *window == own);
        windows.open.retain(|one| !this(one));
        open(self.at.clone(), window, cx);
        window.remove_window();
    }
}

impl Render for Apart {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let title = self.page.title(cx).unwrap_or_default();
        if title != self.title {
            window.set_window_title(&title);
            self.title = title.clone();
        }
        let back = icon_button("bring-back", "pip_exit", cx.text("ui.window.back"))
            .on_click(cx.listener(|this, _, window, cx| this.back(window, cx)))
            .named("bring-back");
        let bar = TitleBar::new()
            .h(px(40.))
            .bg(paint.surface)
            .border_color(paint.outline_variant)
            .text_color(paint.on_surface)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
            .child(row().pr(px(8.)).relative().child(back));
        column()
            .size_full()
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .font_family(cx.theme().font_family.clone())
            .text_size(px(14.))
            .line_height(px(20.))
            .child(bar)
            .child(div().flex_1().min_h_0().child(self.page.view()))
    }
}

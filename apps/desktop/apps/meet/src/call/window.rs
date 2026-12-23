//! The call in a window of its own, which stays over the others while the person goes on working. Closing it never
//! leaves the call: it goes back to the app.

use super::{CallView, Desk, Room};
use gpui::{
    App, AppContext, Bounds, Context, Entity, Render, Window, WindowBounds, WindowKind,
    WindowOptions, point, prelude::*, px, size,
};
use gpui_component::{ActiveTheme, Root, TitleBar};
use ows_ui::{
    Named, Words,
    parts::{column, icon_button, row},
};

const SIZE: (f32, f32) = (480., 560.);
const MARGIN: f32 = 24.;

struct Apart {
    room: Entity<Room>,
    view: Entity<CallView>,
}

/// Opens the call's window at the lower right of the screen, where it covers the least, or brings it to the front.
pub fn open_apart(cx: &mut App) {
    let desk = Desk::of(cx);
    if let Some(window) = desk.read(cx).window {
        let _ = window.update(cx, |_, window, _| window.activate_window());
        return;
    }
    let Some(room) = desk.read(cx).room.clone() else {
        return;
    };
    let wanted = size(px(SIZE.0), px(SIZE.1));
    let bounds = match cx.primary_display() {
        Some(display) => {
            let screen = display.bounds();
            let end = screen.bottom_right() - point(px(MARGIN), px(MARGIN * 3.));
            Bounds::new(end - point(wanted.width, wanted.height), wanted)
        }
        None => Bounds::centered(None, wanted, cx),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(300.), px(320.))),
        kind: WindowKind::Floating,
        ..TitleBar::window_options()
    };
    let title = room.read(cx).title(cx);
    let opened = cx.open_window(options, move |window, cx| {
        window.set_window_title(&title);
        window.on_window_should_close(cx, |_, cx| {
            forget(cx);
            true
        });
        // From here on this window shows the call, and the app says so.
        let own = window.window_handle();
        Desk::of(cx).update(cx, |desk, cx| {
            desk.window = Some(own);
            cx.notify();
        });
        let view = cx.new(|cx| CallView::new(room.clone(), true, window, cx));
        let apart = cx.new(|cx: &mut Context<Apart>| {
            cx.observe(&room, |_, _, cx| cx.notify()).detach();
            Apart { room, view }
        });
        cx.new(|cx| Root::new(apart, window, cx))
    });
    // Where no window can be opened, the call stays in the app.
    opened.detach();
}

fn forget(cx: &mut App) {
    Desk::of(cx).update(cx, |desk, cx| {
        desk.window = None;
        cx.notify();
    });
}

/// Closes the call's window. The call goes on in the app.
pub(super) fn close(cx: &mut App) {
    let window = Desk::of(cx).read(cx).window;
    if let Some(window) = window {
        forget(cx);
        // It may be this very window that asks.
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, _| window.remove_window());
        });
    }
}

/// Shows the call in the app again.
pub fn bring_back(cx: &mut App) {
    close(cx);
}

impl Render for Apart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = super::look::dark(cx);
        let title = self.room.read(cx).title(cx);
        column()
            .size_full()
            .bg(paint.page)
            .text_color(paint.on_surface)
            .font_family(cx.theme().font_family.clone())
            .text_size(px(14.))
            .line_height(px(20.))
            .child(
                TitleBar::new()
                    .h(px(40.))
                    .bg(paint.page)
                    .border_color(paint.page)
                    .text_color(paint.on_surface)
                    .child(
                        gpui::div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(
                        row().pr(px(8.)).relative().child(
                            icon_button("bring-back", "pip_exit", cx.text("meet.window.back"))
                                .text_color(paint.on_surface)
                                .on_click(|_, _, cx| bring_back(cx))
                                .named("bring-back"),
                        ),
                    ),
            )
            .child(gpui::div().flex_1().min_h_0().child(self.view.clone()))
    }
}

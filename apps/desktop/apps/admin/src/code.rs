//! A QR code, for what a phone takes over from this screen.

use gpui::{
    App, BorderStyle, Bounds, IntoElement, ParentElement, SharedString, Styled, canvas, div, fill,
    point, prelude::*, px, size, white,
};
use qrcodegen::{QrCode, QrCodeEcc};

/// The quiet margin a reader needs around a code, in its own squares.
const MARGIN: i32 = 4;

/// The code of a text, or None where the text is too long for one. It is dark on white in both looks: many readers do
/// not take it the other way around.
pub fn code(
    text: &str,
    side: f32,
    name: impl Into<SharedString>,
    _: &App,
) -> Option<impl IntoElement> {
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let count = code.size() + 2 * MARGIN;
    let draw = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            window.paint_quad(gpui::quad(
                bounds,
                px(4.),
                white(),
                px(0.),
                white(),
                BorderStyle::Solid,
            ));
            let one = bounds.size.width / count as f32;
            for y in 0..code.size() {
                for x in 0..code.size() {
                    if !code.get_module(x, y) {
                        continue;
                    }
                    // Squares that touch are drawn a little larger, so that no light shows between them.
                    let place = point(one * (x + MARGIN) as f32, one * (y + MARGIN) as f32);
                    let square =
                        Bounds::new(bounds.origin + place, size(one + px(0.3), one + px(0.3)));
                    window.paint_quad(fill(square, gpui::black()));
                }
            }
        },
    )
    .size_full();
    let code = div()
        .id("code")
        .role(gpui::Role::Image)
        .aria_label(name.into());
    Some(code.flex_none().size(px(side)).child(draw))
}

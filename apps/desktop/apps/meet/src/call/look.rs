//! How a call looks. Its stage is dark in every palette, so that pictures stand out: it takes the dark side of the
//! person's own palette (docs/ui/meet.md, "The stage and the bar").

use gpui::{App, Hsla, SharedString, Styled, px};
use gpui_component::{
    Sizable, Size,
    button::{Button, ButtonCustomVariant, ButtonVariants},
};
use ows_calls::{
    engine::Failure,
    local::{Control, Problem, Why},
};
use ows_ui::{Look, Words, palette::Paint, parts::symbol};

pub fn dark(cx: &App) -> Paint {
    cx.global::<Look>().palette.colors(true).into()
}

/// What a control of the call says by its colour.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    /// It is on: a hand is up, captions are shown, a screen is shared.
    On,
    /// A device that is off.
    Off,
    Leave,
    /// On the ground itself, as the buttons for the panels are.
    Bare,
}

fn colours(tone: Tone, paint: &Paint, cx: &App) -> (Hsla, Hsla) {
    match tone {
        Tone::Plain => (paint.surface_container_high, paint.on_surface),
        Tone::On => (paint.primary, paint.on_primary),
        Tone::Off => (paint.error_container, paint.on_error_container),
        // The red one hangs up with is the same in light and dark. In the dark, the role itself is a pale one for text.
        Tone::Leave => {
            let light: Paint = cx.global::<Look>().palette.colors(false).into();
            (light.error, light.surface)
        }
        Tone::Bare => (gpui::transparent_black(), paint.on_surface),
    }
}

/// A button on a colour of its own. The component paints such a colour at a fifth while nobody points at it, so here it
/// is the ground of the element, and the component adds what changes.
pub fn filled(button: Button, ground: Hsla, ink: Hsla, cx: &App) -> Button {
    let variant = ButtonCustomVariant::new(cx)
        .foreground(ink)
        .hover(ground.blend(ink.opacity(0.12)))
        .active(ground.blend(ink.opacity(0.2)));
    button.custom(variant).bg(ground)
}
/// The size of a button whose icon is this large.
pub fn icon_of(points: f32) -> Size {
    Size::Size(px(points / 0.75))
}

/// A control of the call: an icon in a pill, with its name on hover and for a screen reader.
pub fn round(
    id: &'static str,
    icon: &str,
    label: SharedString,
    tone: Tone,
    (width, height): (f32, f32),
    cx: &App,
) -> Button {
    let paint = dark(cx);
    let (ground, ink) = colours(tone, &paint, cx);
    let corner = if tone == Tone::On { 12. } else { height / 2. };
    filled(Button::new(id), ground, ink, cx)
        .with_size(icon_of(if height < 44. { 20. } else { 24. }))
        .icon(symbol(icon))
        .w(px(width))
        .h(px(height))
        .rounded(px(corner))
        .accessibility_label(label.clone())
        .tooltip(label)
}

/// Why a device or a screen did not work, in words.
pub fn reason(problem: &Problem, cx: &App) -> SharedString {
    let screen = problem.control == Control::Screen;
    match &problem.why {
        Why::Device(failure) => cx.text(failed(failure, screen)),
        Why::Ended => cx.text(match problem.control {
            Control::Microphone => "meet.microphone.ended",
            Control::Camera => "meet.camera.ended",
            Control::Screen => "meet.share.ended",
        }),
        Why::NotAllowed => cx.text("meet.call.publishNotAllowed"),
        Why::CannotSend => cx.text("meet.call.cannotSend"),
        Why::Said(words) => words.clone().into(),
    }
}

pub fn failed(failure: &Failure, screen: bool) -> &'static str {
    match failure {
        Failure::Denied if screen => "meet.share.denied",
        Failure::Denied => "meet.device.denied",
        Failure::Missing => "meet.device.missing",
        Failure::Busy => "meet.device.busy",
        Failure::Unsupported if screen => "meet.share.unsupported",
        Failure::Unsupported => "meet.device.unsupported",
        Failure::Dismissed | Failure::Other(_) => "meet.device.failed",
    }
}

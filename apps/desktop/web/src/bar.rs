//! The bar over a page that loads, and the bar that finds text in it.

use gpui::{
    Animation, AnimationExt, App, AppContext, Context, Entity, EventEmitter, Focusable,
    InteractiveElement, IntoElement, ParentElement, Render, SharedString, Styled, Subscription,
    Window, div, px, relative,
};
use gpui_component::{
    Sizable,
    input::{Input, InputEvent, InputState},
};
use ows_ui::{Named, Paints, Words, parts};
use std::time::Duration;

/// How long a wait may be before it is shown, and how long the band takes across: docs/ui/README.md.
pub(crate) const PATIENCE: Duration = Duration::from_millis(180);
const ACROSS: Duration = Duration::from_millis(1450);

/// The page's loading bar: a band that stretches as it speeds up, and narrows as it leaves.
pub(crate) fn loading(cx: &App) -> impl IntoElement + use<> {
    let color = cx.paint().primary;
    div()
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(px(3.))
        .overflow_hidden()
        .bg(color.opacity(0.1))
        .child(
            div()
                .absolute()
                .h_full()
                .rounded_full()
                .bg(color)
                .with_animation(
                    "across",
                    Animation::new(ACROSS).repeat(),
                    move |band, at| {
                        let (left, width) = band_at(at);
                        band.left(relative(left)).w(relative(width))
                    },
                ),
        )
}

/// Where the band is and how wide: the three stops of the page's own animation.
fn band_at(at: f32) -> (f32, f32) {
    let between = |from: f32, to: f32, part: f32| from + (to - from) * part;
    if at < 0.52 {
        let part = (at / 0.52).powi(2);
        (between(-0.18, 0.2, part), between(0.18, 0.62, part))
    } else {
        let part = 1. - (1. - (at - 0.52) / 0.48).powi(2);
        (between(0.2, 1., part), between(0.62, 0.12, part))
    }
}

/// What the person does in the find bar.
pub(crate) enum Finding {
    /// Look for this text, backwards or on.
    Look(SharedString, bool),
    Close,
}

pub(crate) struct Find {
    text: Entity<InputState>,
    /// Whether the last search came back with nothing.
    missing: bool,
    _heard: Subscription,
}
impl EventEmitter<Finding> for Find {}

impl Find {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("web.find");
        let text = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let _heard = cx.subscribe(&text, |this, _, event, cx| match event {
            InputEvent::Change => this.look(false, cx),
            InputEvent::PressEnter { shift, .. } => this.look(*shift, cx),
            _ => {}
        });
        let this = Self {
            text,
            missing: false,
            _heard,
        };
        this.focus(window, cx);
        this
    }
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        let focus = self.text.focus_handle(cx);
        window.focus(&focus, cx);
    }
    pub fn found(&mut self, found: bool, cx: &mut Context<Self>) {
        self.missing = !found && !self.text.read(cx).value().is_empty();
        cx.notify();
    }
    fn look(&mut self, backwards: bool, cx: &mut Context<Self>) {
        let text = self.text.read(cx).value();
        if text.is_empty() {
            self.found(true, cx);
        } else {
            cx.emit(Finding::Look(text, backwards));
        }
    }
}

impl Render for Find {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        parts::row()
            .occlude()
            .gap(px(2.))
            .pl(px(4.))
            .pr(px(4.))
            .py(px(4.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .shadow_md()
            .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.emit(Finding::Close);
                }
            }))
            .child(
                div()
                    .relative()
                    .w(px(220.))
                    .child(Input::new(&self.text).appearance(false).small())
                    .named("find-text"),
            )
            .children(self.missing.then(|| {
                div()
                    .text_size(px(12.))
                    .text_color(paint.error)
                    .child(cx.text("web.find.none"))
                    .named("find-none")
            }))
            .child(
                parts::icon_button("find-before", "arrow_upward", cx.text("web.find.previous"))
                    .on_click(cx.listener(|this, _, _, cx| this.look(true, cx)))
                    .named("find-before"),
            )
            .child(
                parts::icon_button("find-next", "arrow_downward", cx.text("web.find.next"))
                    .on_click(cx.listener(|this, _, _, cx| this.look(false, cx)))
                    .named("find-next"),
            )
            .child(
                parts::icon_button("find-close", "close", cx.text("web.find.close"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Finding::Close)))
                    .named("find-close"),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_enters_and_leaves_without_a_jump() {
        let (first, last) = (band_at(0.), band_at(1.));
        assert!(first.0 + first.1 <= 0.01 && last.0 >= 0.99);
        let mut before = first.0;
        for step in 1..=100 {
            let (left, _) = band_at(step as f32 / 100.);
            assert!(left >= before && left - before < 0.05, "at {step}");
            before = left;
        }
    }
}

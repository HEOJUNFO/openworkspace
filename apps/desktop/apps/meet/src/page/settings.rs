//! The person's own settings for their calls: what the workspace does with their microphone and camera, and how fine
//! a recording they start is. The page keeps the same ones, and the call reads them.

use super::parts::{section, switch_line};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px};
use gpui_component::scroll::ScrollableElement;
use ows_api::meet::{
    PreferencesGet, PreferencesGetInput, PreferencesUpdate, PreferencesUpdateInput,
    preferences_get::Preferences,
};
use ows_ui::{
    Calls, Loaded, Words,
    parts::{column, failed, field, heading, main_head, quiet, toast_problem, waiting_rows},
    pick::choice_button,
};

const TOUCH_UP: [&str; 3] = ["off", "subtle", "smooth"];
pub const QUALITIES: [&str; 3] = ["standard", "high", "screen_hd"];

pub struct Settings {
    kept: Loaded<Preferences>,
    _followed: Subscription,
}

impl Settings {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            kept: Loaded::Waiting,
            _followed: cx.follow(&["meet.preferences."], Self::read),
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<PreferencesGet>("", PreferencesGetInput {}, |this, answer, _| {
            this.kept.take(answer.map(|answer| answer.preferences));
        });
    }

    fn change(
        &mut self,
        input: PreferencesUpdateInput,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.call_in::<PreferencesUpdate>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => this.kept = Loaded::Ready(answer.preferences),
            Err(error) => {
                toast_problem(&error, window, cx);
                this.read(cx);
            }
        });
    }

    fn draw(&self, kept: &Preferences, cx: &mut Context<Self>) -> impl IntoElement {
        let (this, that) = (cx.entity(), cx.entity());
        let touch_ups = TOUCH_UP.map(|choice| {
            let label = cx.text(&format!("meet.enhance.appearance.{choice}"));
            (choice.to_owned(), label)
        });
        let qualities = QUALITIES.map(|choice| {
            let label = cx.text(&format!("meet.recording.quality.{choice}"));
            (choice.to_owned(), label)
        });
        column()
            .max_w(px(560.))
            .p(px(24.))
            .gap(px(18.))
            .child(quiet(cx.text("meet.settings.lead"), cx))
            .child(section(cx.text("meet.settings.audio")))
            .child(switch_line(
                "noise",
                cx.text("meet.devices.noise"),
                None,
                kept.noise_suppression,
                cx.listener(|this, on: &bool, window, cx| {
                    let input = PreferencesUpdateInput {
                        noise_suppression: Some(*on),
                        ..Default::default()
                    };
                    this.change(input, window, cx);
                }),
                cx,
            ))
            .child(switch_line(
                "studio",
                cx.text("meet.enhance.studioSound"),
                None,
                kept.studio_sound,
                cx.listener(|this, on: &bool, window, cx| {
                    let input = PreferencesUpdateInput {
                        studio_sound: Some(*on),
                        ..Default::default()
                    };
                    this.change(input, window, cx);
                }),
                cx,
            ))
            .child(section(cx.text("meet.settings.video")))
            .child(switch_line(
                "lighting",
                cx.text("meet.enhance.lighting"),
                None,
                kept.lighting_adjustment,
                cx.listener(|this, on: &bool, window, cx| {
                    let input = PreferencesUpdateInput {
                        lighting_adjustment: Some(*on),
                        ..Default::default()
                    };
                    this.change(input, window, cx);
                }),
                cx,
            ))
            .child(field(
                cx.text("meet.enhance.appearance"),
                div().flex().child(choice_button(
                    "touch-up",
                    &kept.appearance_touch_up,
                    touch_ups.into(),
                    move |choice, window, cx| {
                        this.update(cx, |this, cx| {
                            let input = PreferencesUpdateInput {
                                appearance_touch_up: Some(choice),
                                ..Default::default()
                            };
                            this.change(input, window, cx);
                        });
                    },
                )),
                cx,
            ))
            .child(field(
                cx.text("meet.recording.qualityLabel"),
                div().flex().child(choice_button(
                    "quality",
                    &kept.recording_quality,
                    qualities.into(),
                    move |choice, window, cx| {
                        that.update(cx, |this, cx| {
                            let input = PreferencesUpdateInput {
                                recording_quality: Some(choice),
                                ..Default::default()
                            };
                            this.change(input, window, cx);
                        });
                    },
                )),
                cx,
            ))
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.kept {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(kept) => self.draw(&kept.clone(), cx).into_any_element(),
        };
        column()
            .size_full()
            .child(main_head(cx).child(heading(cx.text("meet.settings.title"))))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(column().size_full().overflow_y_scrollbar().child(body)),
            )
    }
}

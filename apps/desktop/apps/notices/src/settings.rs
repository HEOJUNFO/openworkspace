//! What the client's settings lack about being told things: when a card may come, the digest, who stands in, what was
//! turned down, the phones, and the files with rules of their own. The page's is the settings view of
//! `modules/notifications/client/Notifications.tsx`; which app tells anything stands in the client's own part.

mod phones;

use crate::words::kind as kind_name;
use gpui::{
    AnyView, App, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::Button,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
    switch::Switch,
};
use jiff::civil::Time;
use ows_api::{
    drive::{FileList, FileListInput},
    notifications::{
        AttentionKinds, AttentionKindsInput, AttentionPreferencesGet, AttentionPreferencesGetInput,
        AttentionPreferencesGetOutput, AttentionPreferencesUpdate, AttentionPreferencesUpdateInput,
        DeviceList, DeviceListInput, PreferenceGet, PreferenceGetInput, PreferenceGetOutput,
        SubscriptionList, SubscriptionListInput, attention_kinds::Kind, device_list::Device,
        subscription_list::Subscription as FileRule,
    },
};
use ows_ui::{
    Calls, Loaded, Named, Paints, SettingsPart, Words, Workspace,
    parts::{column, failed, quiet, row, symbol, toast, toast_problem, waiting_rows},
    pick::{Chosen, People, time_button},
};
use std::collections::HashMap;

/// How long a card may stand, as the server has it.
const SECONDS: std::ops::RangeInclusive<i64> = 5..=300;

/// The part of the settings, for the client to add when it starts.
pub fn part() -> SettingsPart {
    SettingsPart {
        id: "attention",
        name: "notices.settings.name",
        icon: "bolt",
        module: "notifications",
        view: |window, cx| -> AnyView { cx.new(|cx| Settings::new(window, cx)).into() },
    }
}

struct Settings {
    kept: Loaded<AttentionPreferencesGetOutput>,
    kinds: Vec<Kind>,
    apps: Option<PreferenceGetOutput>,
    devices: Loaded<Vec<Device>>,
    files: Loaded<Vec<FileRule>>,
    names: HashMap<String, String>,
    seconds: Entity<InputState>,
    /// The time that is about to be added to the digest's.
    slot: Time,
    find: Entity<InputState>,
    delegate: Entity<People>,
    /// The number of the last change: an older answer does not undo it on the screen.
    change: usize,
    _heard: Vec<Subscription>,
}

impl Settings {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let seconds = cx.new(|cx| InputState::new(window, cx));
        let hint = cx.text("notices.attention.filterKinds");
        let find = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let me = Workspace::of(cx).me.user.id.clone();
        let hint = cx.text("notices.attention.delegatePlaceholder");
        let delegate = cx.new(|cx| {
            People::new(hint, window, cx)
                .finds(&["person"], &["directory"])
                .one()
                .without([me])
        });
        let heard = vec![
            cx.follow(&["notifications."], Self::read),
            cx.subscribe_in(
                &seconds,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                        this.keep_seconds(window, cx);
                    }
                },
            ),
            cx.observe(&find, |_, _, cx| cx.notify()),
            cx.subscribe_in(&delegate, window, |this, people, _: &Chosen, window, cx| {
                let Some(id) = people.read(cx).ids().first().cloned() else {
                    return;
                };
                people.update(cx, |people, cx| people.clear(window, cx));
                let input = AttentionPreferencesUpdateInput {
                    delegate_user_id: Some(Some(id)),
                    ..Default::default()
                };
                this.keep(input, window, cx);
            }),
        ];
        let mut this = Self {
            kept: Loaded::Waiting,
            kinds: vec![],
            apps: None,
            devices: Loaded::Waiting,
            files: Loaded::Waiting,
            names: HashMap::new(),
            seconds,
            slot: Time::constant(12, 0, 0, 0),
            find,
            delegate,
            change: 0,
            _heard: heard,
        };
        this.read_first(window, cx);
        this
    }

    fn read_first(&mut self, window: &Window, cx: &mut Context<Self>) {
        let input = AttentionPreferencesGetInput::default();
        cx.call_in::<AttentionPreferencesGet>(window, input, |this, answer, window, cx| {
            this.kept.take(answer);
            this.show_seconds(window, cx);
        });
        cx.call::<AttentionKinds>(AttentionKindsInput::default(), |this, answer, _| {
            this.kinds = answer.map(|answer| answer.kinds).unwrap_or_default();
        });
        self.read(cx);
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let change = self.change;
        let input = AttentionPreferencesGetInput::default();
        cx.read::<AttentionPreferencesGet>("", input, move |this, answer, _| {
            if this.change == change {
                this.kept.take(answer);
            }
        });
        cx.read::<PreferenceGet>("", PreferenceGetInput::default(), |this, answer, _| {
            this.apps = answer.ok();
        });
        cx.read::<DeviceList>("", DeviceListInput::default(), |this, answer, _| {
            this.devices.take(answer);
        });
        let input = SubscriptionListInput::default();
        cx.read::<SubscriptionList>("", input, |this, answer, cx| {
            this.files.take(answer.map(|answer| answer.subscriptions));
            if this.files.ready().is_some_and(|files| !files.is_empty()) {
                this.name_files(cx);
            }
        });
    }
    fn name_files(&mut self, cx: &mut Context<Self>) {
        if !Workspace::of(cx).has("drive") {
            return;
        }
        cx.read::<FileList>("", FileListInput::default(), |this, answer, _| {
            let files = answer.unwrap_or_default();
            this.names = files.into_iter().map(|file| (file.id, file.name)).collect();
        });
    }

    fn show_seconds(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(kept) = self.kept.ready() {
            let seconds = kept.card_collapse_seconds.to_string();
            self.seconds
                .update(cx, |field, cx| field.set_value(seconds, window, cx));
        }
    }
    fn keep_seconds(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.seconds.read(cx).value().trim().parse::<i64>().ok();
        let kept = self.kept.ready().map(|kept| kept.card_collapse_seconds);
        match typed.filter(|typed| SECONDS.contains(typed)) {
            Some(seconds) if Some(seconds) != kept => {
                let input = AttentionPreferencesUpdateInput {
                    card_collapse_seconds: Some(seconds),
                    ..Default::default()
                };
                self.keep(input, window, cx);
            }
            Some(_) => {}
            // What is no number of seconds goes back to what holds.
            None => self.show_seconds(window, cx),
        }
    }
    /// Changes what is shown at once, and keeps it.
    fn keep(
        &mut self,
        input: AttentionPreferencesUpdateInput,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(kept) = self.kept.ready_mut() {
            let input = input.clone();
            if let Some(on) = input.allow_p0outside_hours {
                kept.allow_p0outside_hours = on;
            }
            if let Some(on) = input.digest_mail {
                kept.digest_mail = on;
            }
            if let Some(times) = input.digest_times {
                kept.digest_times = times;
            }
            if let Some(kinds) = input.desktop_kinds {
                kept.desktop_kinds = kinds;
            }
            if let Some(kinds) = input.muted_kinds {
                kept.muted_kinds = kinds;
            }
        }
        self.change += 1;
        let change = self.change;
        cx.call_in::<AttentionPreferencesUpdate>(window, input, move |this, answer, window, cx| {
            if this.change != change {
                return;
            }
            match answer {
                Ok(_) => toast(cx.text("notices.attention.settingsSaved"), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
        cx.notify();
    }

    fn switch(
        &self,
        name: &'static str,
        (text, lead): (&str, &str),
        on: bool,
        change: impl Fn(bool) -> AttentionPreferencesUpdateInput + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let label = cx.text(text);
        let switch = Switch::new(name)
            .checked(on)
            .accessibility_label(label.clone())
            .on_click(cx.listener(move |this, on: &bool, window, cx| {
                this.keep(change(*on), window, cx);
            }));
        line(label, Some(cx.text(lead)), switch, name, cx)
    }

    fn pacing(&self, kept: &AttentionPreferencesGetOutput, cx: &mut Context<Self>) -> Div {
        let seconds = div().w(px(90.)).child(Input::new(&self.seconds).small());
        section("notices.attention.prefsTitle", None, cx)
            .child(self.switch(
                "outside-hours",
                (
                    "notices.attention.allowP0OutsideHours",
                    "notices.attention.allowP0OutsideHoursHint",
                ),
                kept.allow_p0outside_hours,
                |on| AttentionPreferencesUpdateInput {
                    allow_p0outside_hours: Some(on),
                    ..Default::default()
                },
                cx,
            ))
            .child(line(
                cx.text("notices.attention.cardCollapseSeconds"),
                Some(cx.text("notices.attention.cardCollapseSecondsHint")),
                seconds,
                "seconds",
                cx,
            ))
            .child(self.switch(
                "digest-mail",
                (
                    "notices.attention.digestMail",
                    "notices.attention.digestMailHint",
                ),
                kept.digest_mail,
                |on| AttentionPreferencesUpdateInput {
                    digest_mail: Some(on),
                    ..Default::default()
                },
                cx,
            ))
    }

    fn digest(&self, kept: &AttentionPreferencesGetOutput, cx: &mut Context<Self>) -> Div {
        let times = |times: Vec<String>| AttentionPreferencesUpdateInput {
            digest_times: Some(times),
            ..Default::default()
        };
        let chips = kept.digest_times.iter().map(|slot| {
            let rest = kept.digest_times.iter().filter(|one| *one != slot);
            let rest: Vec<_> = rest.cloned().collect();
            let label = cx.text_with(
                "notices.attention.removeDigestTime",
                &[("time", slot.into())],
            );
            chip_button(&format!("time {slot}"), slot.clone().into(), label).on_click(
                cx.listener(move |this, _, window, cx| this.keep(times(rest.clone()), window, cx)),
            )
        });
        let chips: Vec<_> = chips.collect();
        let new = self.slot.strftime("%H:%M").to_string();
        let known = kept.digest_times.contains(&new);
        let mut all = kept.digest_times.clone();
        all.push(new);
        all.sort();
        let this = cx.entity().downgrade();
        let choose = time_button("digest-time", Some(self.slot), None, move |time, _, cx| {
            let _ = this.update(cx, |this, cx| {
                this.slot = time.unwrap_or(this.slot);
                cx.notify();
            });
        });
        section(
            "notices.attention.digestTimes",
            Some("notices.attention.digestTimesHint"),
            cx,
        )
        .child(
            row()
                .flex_wrap()
                .gap(px(8.))
                .children(chips)
                .child(choose)
                .child(
                    Button::new("add-time")
                        .outline()
                        .icon(symbol("add"))
                        .label(cx.text("notices.attention.addDigestTime"))
                        .map(|button| gpui_component::Disableable::disabled(button, known))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.keep(times(all.clone()), window, cx);
                        }))
                        .named("add-time"),
                ),
        )
    }

    fn stand_in(&self, kept: &AttentionPreferencesGetOutput, cx: &mut Context<Self>) -> Div {
        let now = kept.delegate_user_id.as_ref().map(|id| {
            let name = kept.delegate_user_name.as_ref().unwrap_or(id);
            let given = [("name", name.into())];
            row()
                .gap(px(10.))
                .child(
                    div()
                        .min_w_0()
                        .child(cx.text_with("notices.attention.delegateCurrent", &given)),
                )
                .child(
                    Button::new("clear-delegate")
                        .outline()
                        .small()
                        .label(cx.text("notices.attention.delegateClear"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            let input = AttentionPreferencesUpdateInput {
                                delegate_user_id: Some(None),
                                ..Default::default()
                            };
                            this.keep(input, window, cx);
                        }))
                        .named("clear-delegate"),
                )
        });
        section(
            "notices.attention.delegateHeading",
            Some("notices.attention.delegateHint"),
            cx,
        )
        .children(now)
        .child(
            div()
                .relative()
                .max_w(px(420.))
                .child(self.delegate.clone())
                .named("delegate"),
        )
    }

    fn describe(&self, id: &str, cx: &App) -> SharedString {
        let known = self.kinds.iter().find(|kind| kind.id == id);
        kind_name(
            cx.language(),
            id,
            known.map(|kind| kind.description.as_str()),
        )
    }
    fn muted(&self, kept: &AttentionPreferencesGetOutput, cx: &mut Context<Self>) -> Option<Div> {
        if kept.muted_kinds.is_empty() {
            return None;
        }
        let kinds = kept.muted_kinds.iter().map(|kind| {
            let rest = kept.muted_kinds.iter().filter(|one| *one != kind);
            let rest: Vec<_> = rest.cloned().collect();
            let given = [("kind", self.describe(kind, cx).as_ref().into())];
            Button::new(SharedString::from(format!("unmute {kind}")))
                .outline()
                .small()
                .label(cx.text_with("notices.attention.unmuteKind", &given))
                .on_click(cx.listener(move |this, _, window, cx| {
                    let input = AttentionPreferencesUpdateInput {
                        muted_kinds: Some(rest.clone()),
                        ..Default::default()
                    };
                    this.keep(input, window, cx);
                }))
                .named(format!("unmute {kind}"))
        });
        let kinds: Vec<_> = kinds.collect();
        let heading = "notices.attention.mutedKindsHeading";
        let kinds = row().flex_wrap().gap(px(8.)).children(kinds);
        Some(section(heading, None, cx).child(kinds))
    }
    fn browsers(&self, kept: &AttentionPreferencesGetOutput, cx: &mut Context<Self>) -> Div {
        let query = self.find.read(cx).value().trim().to_lowercase();
        let kinds = self.kinds.iter().map(|kind| {
            let name = self.describe(&kind.id, cx);
            (kind.id.clone(), name)
        });
        let kinds: Vec<_> = kinds
            .filter(|(_, name)| name.to_lowercase().contains(&query))
            .collect();
        let none = kinds.is_empty().then(|| {
            let none = cx.text("notices.attention.noKinds");
            div().relative().child(quiet(none, cx)).named("no-kinds")
        });
        let boxes = kinds.into_iter().map(|(id, name)| {
            let on = kept.desktop_kinds.contains(&id);
            let mut next = kept.desktop_kinds.clone();
            if on {
                next.retain(|kind| *kind != id);
            } else {
                next.push(id.clone());
            }
            let check = Checkbox::new(SharedString::from(id.clone()))
                .label(name)
                .checked(on)
                .on_click(cx.listener(move |this, _: &bool, window, cx| {
                    let input = AttentionPreferencesUpdateInput {
                        desktop_kinds: Some(next.clone()),
                        ..Default::default()
                    };
                    this.keep(input, window, cx);
                }));
            div()
                .relative()
                .w(px(270.))
                .child(check)
                .named(format!("browser-kind {id}"))
        });
        let boxes: Vec<_> = boxes.collect();
        section(
            "notices.settings.browser",
            Some("notices.settings.browserHint"),
            cx,
        )
        .child(
            div()
                .relative()
                .w(px(320.))
                .child(Input::new(&self.find).small())
                .named("find-kind"),
        )
        .children(none)
        .child(row().flex_wrap().gap(px(8.)).children(boxes))
    }
}

/// A part of the page: its heading, what it is for, and what it holds.
fn section(title: &str, lead: Option<&str>, cx: &App) -> Div {
    column()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::MEDIUM)
                .child(cx.text(title)),
        )
        .children(lead.map(|lead| quiet(cx.text(lead), cx)))
}
/// A setting: what it is, what it does, and what changes it.
fn line(
    label: SharedString,
    lead: Option<SharedString>,
    change: impl IntoElement,
    name: &str,
    cx: &App,
) -> Div {
    row()
        .justify_between()
        .gap(px(16.))
        .py(px(10.))
        .border_b_1()
        .border_color(cx.paint().outline_variant)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(label)
                .children(lead.map(|lead| quiet(lead, cx))),
        )
        .child(
            div()
                .relative()
                .flex_none()
                .child(change)
                .named(name.to_owned()),
        )
}
/// What is chosen, and goes with a click.
fn chip_button(id: &str, text: SharedString, label: SharedString) -> gpui::Stateful<Div> {
    row()
        .id(SharedString::from(id.to_owned()))
        .role(gpui::Role::Button)
        .aria_label(label)
        .tab_index(0)
        .relative()
        .gap(px(4.))
        .h(px(32.))
        .px(px(10.))
        .rounded(px(8.))
        .border_1()
        .cursor_pointer()
        .child(text)
        .child(symbol("close").size(px(14.)))
        .named(id.to_owned())
}
impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kept = match &self.kept {
            Loaded::Waiting => return waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                return failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                    .into_any_element();
            }
            Loaded::Ready(kept) => kept.clone(),
        };
        let parts = column()
            .w_full()
            .max_w(px(760.))
            .gap(px(28.))
            .p(px(28.))
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child(cx.text("notices.settings.name")),
            )
            .child(self.pacing(&kept, cx))
            .child(self.digest(&kept, cx))
            .child(self.stand_in(&kept, cx))
            .children(self.muted(&kept, cx))
            .child(self.phones(cx))
            .child(self.files(cx))
            .child(self.browsers(&kept, cx));
        div()
            .id("attention-settings")
            .relative()
            .size_full()
            .overflow_y_scrollbar()
            .child(parts)
            .named("attention-settings")
            .into_any_element()
    }
}

//! The phones that are told things, and the files with rules of their own.

use super::{Settings, line, section};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
};
use ows_api::notifications::{
    DeviceRevoke, DeviceRevokeInput, NotificationTest, NotificationTestInput, PreferenceUpdate,
    PreferenceUpdateInput, SubscriptionSet, SubscriptionSetInput, device_list::Device,
    subscription_list::Subscription as FileRule,
};
use ows_ui::{
    Calls, Loaded, Named, Route, When, Words, open,
    parts::{column, failed, quiet, row, toast, toast_problem, waiting_rows},
};

impl Settings {
    fn push(&mut self, app: String, on: bool, window: &Window, cx: &mut Context<Self>) {
        for told in self.apps.iter_mut().flat_map(|apps| &mut apps.apps) {
            if told.app == app {
                told.push = on;
            }
        }
        let input = PreferenceUpdateInput {
            app,
            push: Some(on),
            in_app: None,
        };
        cx.call_in::<PreferenceUpdate>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
        cx.notify();
    }
    fn revoke(&mut self, device: String, window: &Window, cx: &mut Context<Self>) {
        let input = DeviceRevokeInput { device };
        cx.call_in::<DeviceRevoke>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
    }
    fn reset(&mut self, file: &FileRule, window: &Window, cx: &mut Context<Self>) {
        // What holds for a file nobody chose anything for: DEFAULT_RESOURCE_SUBSCRIPTION of the core.
        let input = SubscriptionSetInput {
            comments: Some("yours".into()),
            edits: Some("none".into()),
            resource_id: file.resource.id.clone(),
            resource_type: file.resource.r#type.clone(),
        };
        cx.call_in::<SubscriptionSet>(window, input, |this, answer, window, cx| {
            match answer {
                Ok(_) => toast(cx.text("notices.files.resetDone"), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
    }
    fn test(&mut self, window: &Window, cx: &mut Context<Self>) {
        let phones = self.devices.ready().into_iter().flatten();
        let phones = phones.filter(|phone| phone.revoked_at.is_none()).count();
        let input = NotificationTestInput::default();
        cx.call_in::<NotificationTest>(window, input, move |_, answer, window, cx| match answer {
            Ok(_) if phones > 0 => {
                let given = [("count", phones.into())];
                let said = cx.text_with("notices.test.sentDevices", &given);
                toast(said, window, cx);
            }
            Ok(_) => toast(cx.text("notices.test.sent"), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    pub(super) fn phones(&self, cx: &mut Context<Self>) -> Div {
        let allowed = self.apps.as_ref().is_some_and(|apps| apps.push_allowed);
        let apps = self.apps.iter().flat_map(|apps| &apps.apps);
        let apps = apps.filter_map(|told| {
            let name = cx.language().text_if(&format!("shell.told.{}", told.app))?;
            let given = [("app", name.as_ref().into())];
            let label = cx.text_with("notices.apps.pushFor", &given);
            let app = told.app.clone();
            let check = Checkbox::new(SharedString::from(format!("push {app}")))
                .label(name)
                .accessibility_label(label)
                .checked(told.push && allowed)
                .disabled(!allowed || !told.in_app)
                .on_click(cx.listener(move |this, on: &bool, window, cx| {
                    this.push(app.clone(), *on, window, cx);
                }));
            Some(
                div()
                    .relative()
                    .w(px(200.))
                    .child(check)
                    .named(format!("push {}", told.app)),
            )
        });
        let apps: Vec<_> = apps.collect();
        let off =
            (self.apps.is_some() && !allowed).then(|| quiet(cx.text("notices.apps.pushOff"), cx));
        let devices: AnyElement = match &self.devices {
            Loaded::Waiting => waiting_rows(1).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(devices) if devices.is_empty() => {
                quiet(cx.text("notices.devices.none"), cx).into_any_element()
            }
            Loaded::Ready(devices) => {
                let devices = devices.clone();
                let lines = devices.iter().map(|device| self.phone(device, cx));
                column()
                    .children(lines.collect::<Vec<_>>())
                    .into_any_element()
            }
        };
        section("notices.devices.title", Some("notices.devices.note"), cx)
            .child(devices)
            .children(off)
            .child(quiet(cx.text("notices.settings.push"), cx))
            .child(row().flex_wrap().gap(px(8.)).children(apps))
            .child(
                row().child(
                    Button::new("test")
                        .outline()
                        .label(cx.text("notices.test.send"))
                        .on_click(cx.listener(|this, _, window, cx| this.test(window, cx)))
                        .named("test"),
                ),
            )
    }
    fn phone(&self, device: &Device, cx: &mut Context<Self>) -> Div {
        let mut said = service(&device.service).to_owned();
        if let Some(client) = &device.client {
            said += &format!(" \u{b7} {}", client.name);
        }
        let state = match device.revoked_at {
            Some(_) => {
                let by = device.revoked_by.as_deref().unwrap_or("person");
                cx.text(&format!("notices.devices.revoked.{by}"))
            }
            None => {
                let seen = cx.short(device.seen_at);
                cx.text_with("notices.devices.seen", &[("when", seen.as_ref().into())])
            }
        };
        said += &format!(" \u{b7} {state}");
        let id = device.id.clone();
        let label = cx.text_with(
            "notices.devices.removeNamed",
            &[("name", (&device.name).into())],
        );
        let remove = device.revoked_at.is_none().then(|| {
            Button::new(SharedString::from(format!("phone {id}")))
                .outline()
                .small()
                .accessibility_label(label)
                .label(cx.text("notices.devices.remove"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.revoke(id.clone(), window, cx);
                }))
                .named("remove-phone")
        });
        line(
            device.name.clone().into(),
            Some(said.into()),
            div().children(remove),
            "phone",
            cx,
        )
    }

    pub(super) fn files(&self, cx: &mut Context<Self>) -> Div {
        let list: AnyElement = match &self.files {
            Loaded::Waiting => waiting_rows(1).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(files) if files.is_empty() => {
                quiet(cx.text("notices.files.none"), cx).into_any_element()
            }
            Loaded::Ready(files) => {
                let files = files.clone();
                let lines = files.into_iter().map(|file| {
                    let id = file.resource.id.clone();
                    let name = self.names.get(&id).cloned().unwrap_or_else(|| id.clone());
                    let of = |what: &str, level: &str| {
                        cx.text(&format!("notices.fileNotifications.{what}.{level}"))
                    };
                    let (comments, edits) =
                        (of("comments", &file.comments), of("edits", &file.edits));
                    let given = [
                        ("comments", comments.as_ref().into()),
                        ("edits", edits.as_ref().into()),
                    ];
                    let said = cx.text_with("notices.files.summary", &given);
                    let buttons = row()
                        .gap(px(6.))
                        .child(
                            Button::new(SharedString::from(format!("open {id}")))
                                .ghost()
                                .small()
                                .label(cx.text("notices.request.openFile"))
                                .on_click(move |_, window, cx| {
                                    open(Route::of(["file", &id]), window, cx);
                                })
                                .named("open-file"),
                        )
                        .child(
                            Button::new(SharedString::from(format!("reset {}", file.resource.id)))
                                .outline()
                                .small()
                                .label(cx.text("notices.files.reset"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.reset(&file, window, cx);
                                }))
                                .named("reset-file"),
                        );
                    line(name.into(), Some(said), buttons, "file", cx)
                });
                column()
                    .children(lines.collect::<Vec<_>>())
                    .into_any_element()
            }
        };
        section("notices.files.title", Some("notices.files.note"), cx).child(list)
    }
}

/// The names of the services that reach phones. They are the same in every language.
fn service(id: &str) -> &str {
    match id {
        "apns" => "Apple",
        "fcm" => "Google",
        "huawei" => "Huawei",
        "honor" => "Honor",
        "xiaomi" => "Xiaomi",
        "oppo" => "OPPO",
        "vivo" => "vivo",
        other => other,
    }
}

//! The address an outside service calls to start the flow, how its calls are signed and what they carry. The secret
//! comes from the server once and is kept nowhere.

use super::{
    Editor,
    fields::{hint, labeled, link, wrong},
};
use crate::{draw::typed, flow::Plain, model::schedule::metadata};
use gpui::{
    AppContext, ClipboardItem, Context, Div, Entity, EventEmitter, FontWeight, Render,
    SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{InputEvent, InputState, Textarea, TextareaState},
};
use ows_api::automation::{
    WebhookCreate, WebhookDelete, WebhookList, WebhookRotatesecret, WebhookUpdate,
};
use ows_ui::{
    CallError, Calls, Loaded, Named, Paints, When, Words, Workspace,
    parts::{banner, column, confirm, failed, icon_button, row, waiting_rows},
    pick::choice_button,
};
use serde_json::{Value, json};

const STANDARD: &str = "standard_webhooks";
const PROVIDER: &str = "provider_hmac";
const SERVICE: &str = "service_account";

/// How large a call may be and how many a minute, by `contracts/incoming-webhooks.ts`: least, most, and at first.
const SIZE: (i64, i64, i64) = (256, 1_048_576, 262_144);
const RATE: (i64, i64, i64) = (1, 600, 60);

/// The webhook is another: the definition names it and asks for what it carries.
pub struct Changed {
    pub id: Option<String>,
    pub schema: Value,
}

pub struct Webhook {
    flow: String,
    editable: bool,
    known: Loaded<Value>,
    /// Shown until it is dismissed or the panel closes.
    secret: Option<SharedString>,
    problem: Option<SharedString>,
    notice: Option<SharedString>,
    busy: bool,
    /// What the form says apart from its texts.
    mode: String,
    encoding: String,
    layout: String,
    run_as: String,
    account: String,
    enabled: bool,
    accounts: Vec<(String, SharedString)>,
    signature: Entity<InputState>,
    prefix: Entity<InputState>,
    stamp: Entity<InputState>,
    replay: Entity<InputState>,
    schema: Entity<TextareaState>,
    size: Entity<InputState>,
    rate: Entity<InputState>,
    _typed: Vec<gpui::Subscription>,
}
impl EventEmitter<Changed> for Webhook {}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

impl Editor {
    /// The webhook's own form, made when it is first shown.
    pub(super) fn webhook_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        if self.webhook.is_none() {
            let asked = self.at("/input/schema/document");
            let (id, editable) = (self.id.clone(), self.is_editable());
            let webhook = cx.new(|cx| Webhook::new(&id, &asked, editable, window, cx));
            let heard = cx.subscribe(&webhook, |this, _, changed: &Changed, cx| {
                this.change(
                    "",
                    |definition| {
                        let mut kept = json!({ "enabled": true });
                        if let Some(id) = &changed.id {
                            kept["webhookId"] = id.clone().into();
                        }
                        metadata(definition).insert("incomingWebhook".into(), kept);
                        definition["input"] = json!({
                            "schema": { "format": "json", "document": changed.schema },
                        });
                        if let Some(whole) = definition.as_object_mut() {
                            whole.shift_remove("schedule");
                        }
                    },
                    cx,
                );
            });
            self._subscriptions.push(heard);
            self.webhook = Some(webhook);
        }
        div().w_full().children(self.webhook.clone())
    }
}

impl Webhook {
    fn new(
        flow: &str,
        asked: &Value,
        editable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let line = |start: &str, window: &mut Window, cx: &mut Context<Self>| {
            let start = start.to_owned();
            cx.new(|cx| InputState::new(window, cx).default_value(start))
        };
        let asked = match asked {
            Value::Null => json!({ "type": "object", "properties": {} }),
            asked => asked.clone(),
        };
        let asked = serde_json::to_string_pretty(&asked).unwrap_or_default();
        let schema = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx).auto_grow(4, 14);
            state.set_value(asked, window, cx);
            state
        });
        let signature = line("X-Hub-Signature-256", window, cx);
        let stamp = line("", window, cx);
        let mut typed = vec![cx.subscribe(&schema, |_, _, _: &InputEvent, cx| cx.notify())];
        for state in [&signature, &stamp] {
            typed.push(cx.subscribe(state, |_, _, _: &InputEvent, cx| cx.notify()));
        }
        let this = Self {
            flow: flow.to_owned(),
            editable,
            known: Loaded::Waiting,
            secret: None,
            problem: None,
            notice: None,
            busy: false,
            mode: STANDARD.to_owned(),
            encoding: "hex".to_owned(),
            layout: "timestamp.raw".to_owned(),
            run_as: "owner".to_owned(),
            account: String::new(),
            enabled: true,
            accounts: vec![],
            signature,
            prefix: line("sha256=", window, cx),
            stamp,
            replay: line("", window, cx),
            schema,
            size: line(&SIZE.2.to_string(), window, cx),
            rate: line(&RATE.2.to_string(), window, cx),
            _typed: typed,
        };
        this.read(window, cx);
        if Workspace::of(cx).me.administers() {
            cx.work(
                |api| api.call_value("identity.serviceaccount.list", &json!({})),
                |this, answer, cx| {
                    let Ok(answer) = answer else { return };
                    let known = answer["accounts"].as_array().into_iter().flatten();
                    let active = known.filter(|one| one["state"] == "active");
                    this.accounts = active
                        .map(|one| (text(one, "id"), text(one, "name").into()))
                        .collect();
                    cx.notify();
                },
            );
        }
        this
    }

    fn read(&self, window: &mut Window, cx: &mut Context<Self>) {
        let ask = json!({ "flowId": self.flow });
        cx.call_in::<Plain<WebhookList>>(window, ask, |this, answer, window, cx| {
            this.known.take(answer);
            if let Some(known) = this.known.ready().cloned()
                && let Some(webhook) = known["webhooks"].get(0)
            {
                this.fill(webhook, window, cx);
            }
            cx.notify();
        });
    }

    fn webhook(&self) -> Option<&Value> {
        self.known.ready()?["webhooks"].get(0)
    }

    /// Puts what the server keeps into the form.
    fn fill(&mut self, webhook: &Value, window: &mut Window, cx: &mut Context<Self>) {
        let hmac = &webhook["hmacConfig"];
        let or = |key: &str, other: &str| hmac[key].as_str().unwrap_or(other).to_owned();
        self.mode = text(webhook, "hmacMode");
        self.encoding = or("encoding", "hex");
        self.layout = or("timestampPayloadFormat", "timestamp.raw");
        self.run_as = text(webhook, "runAsKind");
        self.account = match self.run_as.as_str() {
            SERVICE => text(webhook, "runAsId"),
            _ => String::new(),
        };
        self.enabled = webhook["enabled"] == true;
        let none = if hmac["signatureHeader"].is_null() {
            "sha256="
        } else {
            ""
        };
        let schema = match &webhook["payloadSchema"] {
            Value::Null => json!({ "type": "object" }),
            schema => schema.clone(),
        };
        for (state, value) in [
            (
                &self.signature,
                or("signatureHeader", "X-Hub-Signature-256"),
            ),
            (&self.prefix, or("signaturePrefix", none)),
            (&self.stamp, or("timestampHeader", "")),
            (&self.replay, or("replayIdHeader", "")),
            (&self.size, webhook["maxBodyBytes"].to_string()),
            (&self.rate, webhook["rateLimitPerMinute"].to_string()),
        ] {
            state.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        let schema = serde_json::to_string_pretty(&schema).unwrap_or_default();
        self.schema
            .update(cx, |state, cx| state.set_value(schema, window, cx));
    }

    /// The schema that is typed, or nothing while it does not read as one.
    fn payload(&self, cx: &Context<Self>) -> Option<Value> {
        let typed = self.schema.read(cx).value();
        match typed.trim() {
            "" => Some(json!({ "type": "object" })),
            text => serde_json::from_str(text).ok().filter(Value::is_object),
        }
    }

    fn settings(&self, schema: &Value, cx: &Context<Self>) -> Value {
        let read = |state: &Entity<InputState>| state.read(cx).value().trim().to_owned();
        let number = |state: &Entity<InputState>, (least, most, usual): (i64, i64, i64)| {
            let typed = read(state).parse::<i64>().unwrap_or(usual);
            typed.clamp(least, most)
        };
        let mut settings = json!({
            "hmacMode": self.mode,
            "payloadSchema": schema,
            "maxBodyBytes": number(&self.size, SIZE),
            "rateLimitPerMinute": number(&self.rate, RATE),
            "runAsKind": self.run_as,
            "enabled": self.enabled,
        });
        if self.run_as == SERVICE {
            settings["runAsId"] = self.account.clone().into();
        }
        if self.mode == PROVIDER {
            let mut hmac = json!({
                "signatureHeader": read(&self.signature),
                "encoding": self.encoding,
            });
            let prefix = self.prefix.read(cx).value().to_string();
            if !prefix.is_empty() {
                hmac["signaturePrefix"] = prefix.into();
            }
            let (stamp, replay) = (read(&self.stamp), read(&self.replay));
            if !stamp.is_empty() {
                hmac["timestampHeader"] = stamp.into();
                hmac["timestampPayloadFormat"] = self.layout.clone().into();
            }
            if !replay.is_empty() {
                hmac["replayIdHeader"] = replay.into();
            }
            settings["hmacConfig"] = hmac;
        }
        settings
    }

    fn begin(&mut self, cx: &mut Context<Self>) -> bool {
        if self.busy {
            return false;
        }
        self.busy = true;
        self.problem = None;
        self.notice = None;
        cx.notify();
        true
    }

    fn done(&mut self, answer: Result<Value, CallError>, cx: &mut Context<Self>) -> Option<Value> {
        self.busy = false;
        cx.notify();
        match answer {
            Ok(answer) => Some(answer),
            Err(error) => {
                self.problem = Some(error.to_string().into());
                None
            }
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(schema) = self.payload(cx) else {
            return;
        };
        let id = self.webhook().map(|webhook| text(webhook, "id"));
        if !self.begin(cx) {
            return;
        }
        let mut settings = self.settings(&schema, cx);
        let Some(id) = id else {
            settings["flowId"] = self.flow.clone().into();
            cx.call_in::<Plain<WebhookCreate>>(window, settings, |this, answer, window, cx| {
                let Some(made) = this.done(answer, cx) else {
                    return;
                };
                this.secret = Some(text(&made, "secret").into());
                cx.emit(Changed {
                    id: Some(text(&made, "id")),
                    schema: made["payloadSchema"].clone(),
                });
                this.read(window, cx);
            });
            return;
        };
        // Where the policy forbids webhooks, turning one off is all that is left.
        let was_on = self
            .webhook()
            .is_some_and(|webhook| webhook["enabled"] == true);
        if !self.is_allowed() && was_on && !self.enabled {
            settings = json!({ "enabled": false });
        }
        settings["id"] = id.into();
        cx.call_in::<Plain<WebhookUpdate>>(window, settings, |this, answer, window, cx| {
            let Some(kept) = this.done(answer, cx) else {
                return;
            };
            this.notice = Some(cx.text("flows.webhook.saved"));
            cx.emit(Changed {
                id: Some(text(&kept, "id")),
                schema: kept["payloadSchema"].clone(),
            });
            this.read(window, cx);
        });
    }

    fn rotate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.webhook().map(|webhook| text(webhook, "id")) else {
            return;
        };
        if self.begin(cx) {
            let ask = json!({ "id": id });
            cx.call_in::<Plain<WebhookRotatesecret>>(window, ask, |this, answer, window, cx| {
                if let Some(rotated) = this.done(answer, cx) {
                    this.secret = Some(text(&rotated, "secret").into());
                    this.read(window, cx);
                }
            });
        }
    }

    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.webhook().map(|webhook| text(webhook, "id")) else {
            return;
        };
        if self.begin(cx) {
            let ask = json!({ "id": id });
            cx.call_in::<Plain<WebhookDelete>>(window, ask, |this, answer, window, cx| {
                if this.done(answer, cx).is_none() {
                    return;
                }
                this.secret = None;
                let schema = this.payload(cx);
                cx.emit(Changed {
                    id: None,
                    schema: schema.unwrap_or_else(|| json!({ "type": "object" })),
                });
                this.read(window, cx);
            });
        }
    }

    fn is_allowed(&self) -> bool {
        let known = self.known.ready();
        known.is_none_or(|known| known["policyAllowed"] != false)
    }

    /// A choice of the form.
    fn choice(
        &self,
        name: &'static str,
        options: Vec<(String, SharedString)>,
        current: &str,
        cx: &mut Context<Self>,
        chosen: fn(&mut Self, String),
    ) -> Div {
        if !self.editable {
            let label = options.into_iter().find(|(value, _)| value == current);
            return div().children(label.map(|(_, label)| label));
        }
        let view = cx.entity().downgrade();
        let write = move |value: String, _: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |this, cx| {
                chosen(this, value);
                cx.notify();
            })
            .ok();
        };
        div().child(choice_button(name, &current.to_owned(), options, write))
    }

    /// The address to give to the service, and the secret while it can still be read.
    fn address(&self, webhook: &Value, cx: &mut Context<Self>) -> Div {
        let clock = cx.clock();
        let url = text(webhook, "url");
        let name = [("name", text(webhook, "runAsName").into())];
        let mut said = cx.text_with("flows.webhook.runningAs", &name).to_string();
        for (key, id) in [
            ("rotatedAt", "flows.webhook.rotatedAt"),
            ("lastTriggeredAt", "flows.webhook.lastTriggered"),
        ] {
            if let Some(at) = webhook[key].as_f64() {
                let when = [("when", clock.long(at as i64).into())];
                said = format!("{said} \u{b7} {}", cx.text_with(id, &when));
            }
        }
        let rotate = Button::new("rotate-secret")
            .outline()
            .label(cx.text("flows.webhook.rotateSecret"))
            .disabled(!self.editable || self.busy)
            .on_click(cx.listener(|this, _, window, cx| this.rotate(window, cx)));
        self.card(cx)
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text("flows.webhook.url")),
            )
            .child(copied("copy-url", "flows.webhook.copyUrl", url, cx))
            .child(hint(cx.text("flows.webhook.urlHint"), cx))
            .child(hint(cx.text("flows.webhook.secretHidden"), cx))
            .child(row().child(rotate.named("rotate-secret")))
            .child(hint(said, cx))
    }

    fn card(&self, cx: &Context<Self>) -> Div {
        column()
            .w_full()
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(10.))
            .border_1()
            .border_color(cx.paint().outline_variant)
    }

    fn provider(&self, cx: &mut Context<Self>) -> Div {
        let field = |label: &str, name: &str, state: &Entity<InputState>, cx: &Context<Self>| {
            labeled(cx.text(label), typed(name, state), cx)
        };
        let encodings = ["hex", "base64"].map(|one| {
            let label = cx.text(&format!("flows.webhook.encoding.{one}"));
            (one.to_owned(), label)
        });
        let encoding = self.choice(
            "encoding",
            encodings.to_vec(),
            &self.encoding,
            cx,
            |this, v| {
                this.encoding = v;
            },
        );
        let stamped = !self.stamp.read(cx).value().trim().is_empty();
        let layout = stamped.then(|| {
            let layouts = [
                ("raw", "flows.webhook.timestampFormat.raw"),
                (
                    "timestamp.raw",
                    "flows.webhook.timestampFormat.timestampRaw",
                ),
            ];
            let layouts = layouts.map(|(value, label)| (value.to_owned(), cx.text(label)));
            let choice = self.choice("layout", layouts.to_vec(), &self.layout, cx, |this, v| {
                this.layout = v;
            });
            labeled(cx.text("flows.webhook.timestampFormat"), choice, cx)
        });
        self.card(cx)
            .gap(px(14.))
            .child(field(
                "flows.webhook.signatureHeader",
                "signature-header",
                &self.signature,
                cx,
            ))
            .child(field(
                "flows.webhook.signaturePrefix",
                "signature-prefix",
                &self.prefix,
                cx,
            ))
            .child(labeled(cx.text("flows.webhook.encoding"), encoding, cx))
            .child(field(
                "flows.webhook.timestampHeader",
                "timestamp-header",
                &self.stamp,
                cx,
            ))
            .children(layout)
            .child(field(
                "flows.webhook.replayIdHeader",
                "replay-header",
                &self.replay,
                cx,
            ))
    }
}

/// A text to be taken elsewhere, with the button that copies it.
fn copied(name: &'static str, label: &str, value: String, cx: &Context<Webhook>) -> Div {
    let given = value.clone();
    let button =
        link(name, "content_copy", cx.text(label)).on_click(cx.listener(move |this, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(given.clone()));
            this.notice = Some(cx.text("flows.webhook.copied"));
            cx.notify();
        }));
    column()
        .gap(px(6.))
        .child(crate::draw::code(value, cx))
        .child(row().child(button.named(name)))
}

impl Render for Webhook {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let form = column().w_full().gap(px(16.));
        let known = match &self.known {
            Loaded::Waiting => return form.child(waiting_rows(3)),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, window, cx| this.read(window, cx));
                return form.child(failed(error, retry, cx));
            }
            Loaded::Ready(known) => known.clone(),
        };
        let allowed = self.is_allowed();
        let webhook = known["webhooks"].get(0).cloned();
        let refused = (!allowed).then(|| {
            let own = known["policyReason"].as_str().map(str::to_owned);
            let own = own.unwrap_or_else(|| cx.text("flows.webhook.policyDisabledLead").into());
            let title = cx.text("flows.webhook.policyDisabledTitle");
            banner("warning", format!("{title}. {own}"), cx)
        });
        let secret = self.secret.clone().map(|secret| {
            let dismiss = cx.text("flows.webhook.dismissSecret");
            let dismiss = icon_button("dismiss-secret", "close", dismiss);
            let dismiss = dismiss.on_click(cx.listener(|this, _, _, cx| {
                this.secret = None;
                cx.notify();
            }));
            column()
                .w_full()
                .gap(px(8.))
                .p(px(12.))
                .rounded(px(10.))
                .bg(paint.warning_container)
                .text_color(paint.on_warning_container)
                .child(
                    row()
                        .justify_between()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text("flows.webhook.secretOnceTitle"))
                        .child(dismiss.named("dismiss-secret")),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .child(cx.text("flows.webhook.secretOnceNotice")),
                )
                .child(copied(
                    "copy-secret",
                    "flows.webhook.copySecret",
                    secret.to_string(),
                    cx,
                ))
                .named("webhook-secret")
        });
        let modes = [
            (STANDARD, "flows.webhook.hmacMode.standard"),
            (PROVIDER, "flows.webhook.hmacMode.provider"),
        ];
        let modes = modes.map(|(value, label)| (value.to_owned(), cx.text(label)));
        let mode = self.choice("hmac-mode", modes.to_vec(), &self.mode, cx, |this, mode| {
            this.mode = mode;
        });
        let own = self.mode == PROVIDER;
        let said = cx.text(if own {
            "flows.webhook.hmacHint.provider"
        } else {
            "flows.webhook.hmacHint.standard"
        });
        let reads = self.payload(cx).is_some();
        let schema = div()
            .relative()
            .font_family("Menlo")
            .text_size(px(12.))
            .child(Textarea::new(&self.schema).disabled(!self.editable))
            .named("payload-schema");
        let mut run_as = vec![("owner".to_owned(), cx.text("flows.webhook.runAs.owner"))];
        if Workspace::of(cx).me.administers() || self.run_as == SERVICE {
            let label = cx.text("flows.webhook.runAs.serviceAccount");
            run_as.push((SERVICE.to_owned(), label));
        }
        let run_as = self.choice("run-as", run_as, &self.run_as, cx, |this, kind| {
            this.run_as = kind;
        });
        let account = (self.run_as == SERVICE).then(|| {
            let mut options = vec![(String::new(), cx.text("flows.orgApprovals.chooseAccount"))];
            options.extend(self.accounts.clone());
            let choice = self.choice("account", options, &self.account, cx, |this, account| {
                this.account = account;
            });
            let none = self.accounts.is_empty();
            let label = format!("{} *", cx.text("flows.webhook.serviceAccount"));
            labeled(label, choice, cx)
                .children(none.then(|| hint(cx.text("flows.orgApprovals.noAccounts"), cx)))
        });
        let accepts = webhook.as_ref().map(|_| {
            Checkbox::new("accepts")
                .checked(self.enabled)
                .disabled(!self.editable || self.busy)
                .label(cx.text("flows.webhook.enabled"))
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.enabled = *on;
                    cx.notify();
                }))
        });
        let ready = self.editable
            && !self.busy
            && reads
            && (!own || !self.signature.read(cx).value().trim().is_empty())
            && (self.run_as != SERVICE || !self.account.is_empty());
        let was_on = webhook
            .as_ref()
            .is_some_and(|webhook| webhook["enabled"] == true);
        let ready = ready && (allowed || was_on && !self.enabled);
        let save = Button::new("save-webhook")
            .primary()
            .loading(self.busy)
            .disabled(!ready)
            .label(cx.text(if webhook.is_some() {
                "flows.webhook.save"
            } else {
                "flows.webhook.create"
            }))
            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)));
        let remove = webhook.as_ref().map(|_| {
            Button::new("remove-webhook")
                .outline()
                .disabled(!self.editable || self.busy)
                .label(cx.text("flows.webhook.delete"))
                .on_click(cx.listener(|_, _, window, cx| {
                    let title = cx.text("flows.webhook.delete");
                    let lead = cx.text("flows.webhook.deleteLead");
                    let view = cx.entity().downgrade();
                    let then = move |window: &mut Window, cx: &mut gpui::App| {
                        view.update(cx, |this, cx| this.remove(window, cx)).ok();
                    };
                    confirm(title.clone(), lead, title, true, then, window, cx);
                }))
                .named("remove-webhook")
        });
        form.child(hint(cx.text("flows.webhook.lead"), cx))
            .children(refused)
            .children(self.problem.clone().map(|problem| wrong(problem, cx)))
            .children(secret)
            .children(webhook.as_ref().map(|webhook| self.address(webhook, cx)))
            .child(labeled(cx.text("flows.webhook.hmacMode"), mode, cx).child(hint(said, cx)))
            .children(own.then(|| self.provider(cx)))
            .child(
                labeled(cx.text("flows.webhook.payloadSchema"), schema, cx)
                    .child(hint(cx.text("flows.webhook.payloadSchemaHint"), cx))
                    .children((!reads).then(|| wrong(cx.text("flows.panel.notJson"), cx))),
            )
            .child(labeled(
                cx.text("flows.webhook.maxBodyBytes"),
                typed("max-body", &self.size),
                cx,
            ))
            .child(labeled(
                cx.text("flows.webhook.rateLimit"),
                typed("rate-limit", &self.rate),
                cx,
            ))
            .child(
                labeled(cx.text("flows.webhook.runAs"), run_as, cx)
                    .child(hint(cx.text("flows.webhook.runAsHint"), cx)),
            )
            .children(account)
            .children(accepts)
            .children(self.notice.clone().map(|notice| hint(notice, cx)))
            .child(
                row()
                    .gap(px(8.))
                    .child(save.named("save-webhook"))
                    .children(remove),
            )
    }
}

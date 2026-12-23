//! Apps, Workspace mail: how the mail the workspace sends by itself leaves, whether it did, and what a domain needs
//! so that receiving servers trust it.

use crate::common::*;
use ows_api::outbound::{
    MessageTest, MessageTestInput, SenderGet, SenderGetInput, SenderGetOutput as Sender,
    sender_get::Record,
};

pub struct Outgoing {
    settings: Entity<Settings>,
}
impl Made for Outgoing {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::of_module("outbound", &[], window, cx),
        }
    }
}
fn test(board: &mut Board<Outgoing>, window: &mut Window, cx: &mut Context<Board<Outgoing>>) {
    let form = Form::new(window, cx, |form| {
        form.line("to", "admin.mail.test.to", "").needed();
    });
    let ask = asking("admin.mail.test.send", "admin.mail.test.send", cx);
    let said = "admin.mail.test.queued";
    board.ask(ask, form, said, window, cx, |api, given| {
        let to = given.text("to");
        api.call::<MessageTest>(&MessageTestInput { to })
    });
}

impl Sheet for Outgoing {
    type Read = Sender;
    const FOLLOWS: &'static [&'static str] = &["outbound."];

    fn read(&self, _: &Route, _: &App) -> Reading<Sender> {
        reading(|api| api.call::<SenderGet>(&SenderGetInput {}))
    }
    fn title(&self, _: Option<&Sender>, cx: &App) -> SharedString {
        cx.text("admin.mail.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.mail.lead"))
    }
    fn actions(_: &Board<Self>, sender: &Sender, cx: &mut Context<Board<Self>>) -> Parts {
        let mut actions = vec![also("again", "admin.mail.again", cx, |board, _, cx| {
            board.again(cx);
        })];
        if sender.state != "not_configured" {
            actions.push(also("test", "admin.mail.test.send", cx, test));
        }
        actions
    }
    fn draw(
        board: &Board<Self>,
        sender: &Sender,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![draw_state(sender, cx), draw_steps(sender, cx)];
        parts.extend(managed(&board.sheet.settings, cx));
        Body::Parts(parts)
    }
}
fn draw_state(sender: &Sender, cx: &App) -> AnyElement {
    let (icon, tone) = match sender.state.as_str() {
        "ready" | "sending" | "ok" => ("check_circle", Tone::Good),
        "failing" => ("error", Tone::Bad),
        _ => ("warning", Tone::Look),
    };
    let state = cx.text(&format!("admin.mail.state.{}", sender.state));
    let reason = match (&sender.reason, sender.route.as_str()) {
        (Some(_), "off") => Some(cx.text("admin.mail.chooseRoute")),
        (reason, _) => reason.clone().map(SharedString::from),
    };
    let said = match reason {
        Some(reason) => format!("{state}\n{reason}").into(),
        None => state,
    };
    let host = sender.smtp.host.clone().unwrap_or_default();
    let given = [("host", host.into()), ("port", sender.smtp.port.into())];
    let route = cx.text_with(&format!("admin.mail.route.{}", sender.route), &given);
    let from = match &sender.from {
        Some(from) => {
            let why = if from.address_from == "domain" {
                "admin.mail.from.domain"
            } else {
                "admin.mail.from.setting"
            };
            let mut said = format!("{} <{}>\n{}", from.name, from.address, cx.text(why));
            if !sender.verified {
                said = format!("{said}\n{}", cx.text("admin.mail.from.unverified"));
            }
            said.into()
        }
        None => cx.text("admin.mail.from.none"),
    };
    let sent = sender.last_sent.map(|at| cx.long(at));
    let failure = sender.last_failure.as_ref();
    let failure = failure.map(|failure| format!("{}\n{}", cx.long(failure.at), failure.reason));
    block(cx.text("admin.mail.state"), None, vec![], cx)
        .child(note(icon, said, tone, cx))
        .child(facts(
            vec![
                (cx.text("admin.mail.route"), route),
                (cx.text("admin.mail.from"), from),
                (
                    cx.text("admin.mail.lastSent"),
                    sent.unwrap_or_else(|| cx.text("admin.mail.never")),
                ),
                (
                    cx.text("admin.mail.lastFailure"),
                    failure.map_or_else(|| cx.text("admin.mail.none"), Into::into),
                ),
            ],
            cx,
        ))
        .into_any_element()
}
/// What a domain needs, one step after the other, and the records to add at whoever runs its DNS.
fn draw_steps(sender: &Sender, cx: &mut Context<Board<Outgoing>>) -> AnyElement {
    let verified = match sender.domains.first() {
        Some(primary) => {
            let given = [
                ("domains", sender.domains.join(", ").into()),
                ("primary", primary.clone().into()),
            ];
            cx.text_with("admin.mail.step.verify.done", &given)
        }
        None => cx.text("admin.mail.step.verify.none"),
    };
    let host = sender.server.host.clone().unwrap_or_default();
    let server = match (sender.server.offered, sender.server.ready) {
        (true, true) => with("admin.mail.server.ready", "host", host, cx),
        (true, false) => {
            let reason = sender.server.reason.clone().unwrap_or_default();
            with("admin.mail.server.notReady", "reason", reason, cx)
        }
        _ => cx.text("admin.mail.server.none"),
    };
    let step = |id: &str, icon: &str, more: Vec<SharedString>, back: Parts| {
        let mut said = vec![cx.text(&format!("admin.mail.step.{id}.text"))];
        said.extend(more);
        let title = cx.text(&format!("admin.mail.step.{id}"));
        line(Some(front(icon, cx)), title, said, back, cx).into_any_element()
    };
    let domains = press("domains", "admin.mail.step.verify.open", cx)
        .on_click(|_, window, cx| go("organization.domains", window, cx))
        .into_any_element();
    let relay = cx.text("admin.mail.step.route.relay");
    let steps = vec![
        step("verify", "domain", vec![verified], vec![domains]),
        step("route", "outgoing_mail", vec![server, relay], vec![]),
        step("spf", "dns", vec![], vec![]),
        step("dkim", "key", vec![], vec![]),
        step("dmarc", "policy", vec![], vec![]),
        step("test", "send", vec![], vec![]),
    ];
    let (title, lead) = (
        cx.text("admin.mail.guide"),
        cx.text("admin.mail.guide.lead"),
    );
    let part = block(title, Some(lead), vec![], cx).child(lines(steps, cx));
    if sender.records.is_empty() {
        let none = quiet(cx.text("admin.mail.records.none"), cx);
        return part.child(none).into_any_element();
    }
    let columns = [
        ("admin.mail.record", Some(90.)),
        ("admin.mail.record.type", Some(70.)),
        ("admin.mail.record.host", None),
        ("admin.mail.record.value", None),
    ];
    let order = ["spf", "dkim", "dmarc"];
    let records = order.iter().flat_map(|purpose| {
        let records = sender.records.iter();
        records.filter(move |record| record.purpose == *purpose)
    });
    let rows = records
        .enumerate()
        .map(|(at, record)| draw_record(at, record, cx));
    part.child(table(heads(&columns, cx), rows.collect(), cx))
        .into_any_element()
}
const NAMES: [&str; 6] = ["name-0", "name-1", "name-2", "name-3", "name-4", "name-5"];
const VALUES: [&str; 6] = [
    "value-0", "value-1", "value-2", "value-3", "value-4", "value-5",
];
fn draw_record(at: usize, record: &Record, cx: &App) -> Parts {
    let shown = |ids: [&'static str; 6], value: String| match ids.get(at) {
        Some(id) => copied(id, value, cx).into_any_element(),
        None => words(value),
    };
    let value = match &record.value {
        Some(value) => shown(VALUES, value.clone()),
        None => words(cx.text(&format!("admin.mail.record.unknown.{}", record.purpose))),
    };
    vec![
        words(cx.text(&format!("admin.mail.record.{}", record.purpose))),
        words(record.r#type.clone()),
        shown(NAMES, record.name.clone()),
        value,
    ]
}

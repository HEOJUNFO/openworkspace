//! Mail: what became of the mail that was sent, and whether receiving servers can trust the domain.

use super::{Page, Read, server::passed};
use crate::common::*;
use ows_api::mail::{
    AdminDeliverySearch, AdminDeliverySearchInput, DeliverabilityCheck, DeliverabilityCheckInput,
    DeliverabilityCheckOutput as Report, DeliverabilityRecords, DeliverabilityRecordsInput,
    DeliverabilityTest, DeliverabilityTestInput,
    admin_delivery_search::{Recipient, Send},
    deliverability_check::Record,
};
use ows_client::Api as Asked;

/// What became of one message for one of its recipients.
#[derive(Clone)]
pub struct Sent {
    send: Send,
    to: Recipient,
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Sent>> {
    let opened = on(cx, |board: &mut Page, sent: Sent, window, cx| {
        let id = format!("{} {}", sent.to.send, sent.to.recipient);
        board.beside::<One>(id, window, cx, |_, _| One { sent });
    });
    cx.new(|cx| {
        let states = [
            "queued",
            "retrying",
            "delivered",
            "accepted",
            "bounced",
            "unavailable",
        ];
        let states = choices("admin.mail.delivery.", states, cx);
        let states = all_and("admin.mailbox.everyState", states, cx);
        Records::<Sent>::new(
            |one| format!("{} {}", one.to.send, one.to.recipient),
            |api, query| search(api, query.words()),
            window,
            cx,
        )
        .column("admin.mail.admin.delivery.sent", |one, cx| {
            when(Some(one.send.sent_at as f64), cx)
        })
        .wide(170.)
        .column("admin.mail.admin.delivery.from", |one, _| {
            one.send.mailbox.clone().into()
        })
        .column("admin.mail.admin.delivery.recipient", |one, _| {
            one.to.recipient.clone().into()
        })
        .column("admin.mail.admin.state", |one, cx| {
            standing(&one.to.status, cx).0
        })
        .drawn(|one, cx| {
            let (words, tone) = standing(&one.to.status, cx);
            chip_in(words, tone, cx)
        })
        .wide(200.)
        .asked("admin.mailbox.findSent", window, cx)
        .filtered("state", states)
        .fits(|one, query, _| {
            query
                .get("state")
                .is_none_or(|state| state == one.to.status)
        })
        .opens(move |one, window, cx| opened(one.clone(), window, cx))
        .says("outbox", "admin.mail.admin.delivery.nothing", None)
    })
}
/// Looks for what was typed among the senders, the recipients and the message ids: an id has angle brackets, and an
/// address alone may be either's.
fn search(api: &Asked, words: Option<String>) -> Answer<Batch<Sent>> {
    let ask = |input: AdminDeliverySearchInput| {
        let found = api.call::<AdminDeliverySearch>(&input)?;
        let rows = found.sends.into_iter().flat_map(|send| {
            let to = send.recipients.clone();
            to.into_iter().map(move |to| Sent {
                send: send.clone(),
                to,
            })
        });
        Ok(rows.collect::<Vec<_>>())
    };
    let limit = Some(100);
    let Some(words) = words else {
        let input = AdminDeliverySearchInput {
            limit,
            ..Default::default()
        };
        return Ok(ask(input)?.into());
    };
    if words.starts_with('<') {
        let message_id = Some(words);
        let input = AdminDeliverySearchInput {
            message_id,
            limit,
            ..Default::default()
        };
        return Ok(ask(input)?.into());
    }
    let mut rows = ask(AdminDeliverySearchInput {
        recipient: Some(words.clone()),
        limit,
        ..Default::default()
    })?;
    let sent = ask(AdminDeliverySearchInput {
        from: Some(words),
        limit,
        ..Default::default()
    })?;
    for one in sent {
        let is_new = !rows
            .iter()
            .any(|row| row.to.send == one.to.send && row.to.recipient == one.to.recipient);
        if is_new {
            rows.push(one);
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.send.sent_at));
    Ok(rows.into())
}
fn standing(state: &str, cx: &App) -> (SharedString, Tone) {
    let tone = match state {
        "delivered" | "accepted" => Tone::Good,
        "bounced" => Tone::Bad,
        "retrying" => Tone::Look,
        _ => Tone::Plain,
    };
    (cx.text(&format!("admin.mail.delivery.{state}")), tone)
}
/// One recipient beside the list, with what the receiving server answered.
struct One {
    sent: Sent,
}
impl Sheet for One {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.sent.to.recipient.clone().into()
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let Sent { send, to } = &board.sheet.sent;
        let (words, tone) = standing(&to.status, cx);
        let text = |id: &str| cx.text(&format!("admin.mail.admin.delivery.{id}"));
        let mut now = vec![
            (text("sent"), when(Some(send.sent_at as f64), cx)),
            (text("from"), send.mailbox.clone().into()),
            (text("messageId"), send.message_id.clone().into()),
            (
                cx.text("admin.mailbox.attempts"),
                to.attempts.to_string().into(),
            ),
            (
                cx.text("admin.mailbox.lastHeard"),
                when(Some(to.at as f64), cx),
            ),
        ];
        let next = to
            .next_at
            .map(|at| (cx.text("admin.mailbox.nextTry"), when(Some(at as f64), cx)));
        now.extend(next);
        now.extend(
            to.host
                .clone()
                .map(|host| (cx.text("admin.mailbox.host"), host.into())),
        );
        now.extend(
            to.reason
                .clone()
                .map(|reason| (text("reason"), reason.into())),
        );
        Body::Parts(vec![
            state(words, tone, cx).into_any_element(),
            facts(now, cx).into_any_element(),
        ])
    }
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let mut parts = vec![];
    if read.overview.ready {
        let title = cx.text("admin.mail.admin.delivery.title");
        let hint = cx.text("admin.mail.admin.delivery.hint");
        let part = block(title, Some(hint), vec![], cx);
        let part = part.child(super::within(&board.sheet.sent, 320.));
        parts.push(part.into_any_element());
    }
    let actions = vec![
        also(
            "records",
            "admin.mail.admin.deliverability.refreshRecords",
            cx,
            records,
        ),
        also(
            "check",
            "admin.mail.admin.deliverability.runCheck",
            cx,
            check,
        ),
        also(
            "send-test",
            "admin.mail.admin.deliverability.sendTest",
            cx,
            send_test,
        ),
    ];
    let title = cx.text("admin.mail.admin.deliverability.title");
    let hint = cx.text("admin.mail.admin.deliverability.hint");
    let mut part = block(title, Some(hint), actions, cx);
    if let Some(report) = &board.sheet.report {
        part = part.child(draw_report(report, cx));
    }
    parts.push(part.into_any_element());
    parts
}
fn status(id: &str, cx: &App) -> (SharedString, Tone) {
    let tone = match id {
        "pass" => Tone::Good,
        "fail" => Tone::Bad,
        _ => Tone::Look,
    };
    (
        cx.text(&format!("admin.mail.admin.deliverability.status.{id}")),
        tone,
    )
}
fn draw_report(report: &Report, cx: &App) -> AnyElement {
    let (words, tone) = status(&report.status, cx);
    let score = [("score", report.score.into())];
    let score = cx.text_with("admin.mail.admin.deliverability.score", &score);
    let rows =
        report.checks.iter().map(|check| {
            let (words, tone) = status(&check.status, cx);
            let mut under = vec![check.summary.clone()];
            under.extend(check.detail.clone());
            under.extend(check.remediation.as_ref().map(|tip| {
                with("admin.mail.admin.deliverability.fix", "tip", tip, cx).to_string()
            }));
            let back = vec![state(words, tone, cx).into_any_element()];
            line(
                None,
                check.label.clone(),
                Some(under.join("\n").into()),
                back,
                cx,
            )
            .into_any_element()
        });
    column()
        .gap(px(12.))
        .child(
            row()
                .gap(px(10.))
                .child(state(words, tone, cx))
                .child(quiet(format!("{} \u{b7} {score}", report.domain), cx)),
        )
        .child(lines(rows.collect(), cx))
        .into_any_element()
}

/// Asks for a domain and the server that takes its mail, for the records or for a check of them.
fn ask_domain(
    action: &'static str,
    board: &Page,
    window: &mut Window,
    cx: &mut Context<Page>,
) -> (Ask, Entity<Form>) {
    let domains = board.read.ready().map(|read| read.overview.domains.clone());
    let domains = domains.unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        let first = domains.first().cloned().unwrap_or_default();
        form.line("domain", "admin.mail.admin.deliverability.domain", &first)
            .hint("example.com")
            .needed()
            .line("host", "admin.mail.admin.deliverability.mailHost", "")
            .hint("mail.example.com")
            .line("address", "admin.mail.admin.deliverability.outboundIp", "")
            .hint("198.51.100.25");
    });
    (
        asking("admin.mail.admin.deliverability.title", action, cx),
        form,
    )
}
fn check(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let action = "admin.mail.admin.deliverability.runCheck";
    let (ask, form) = ask_domain(action, board, window, cx);
    let work = |api: &Api, given: &Given| {
        api.call::<DeliverabilityCheck>(&DeliverabilityCheckInput {
            domain: given.some("domain"),
            mail_host: given.some("host"),
            outbound_ip: given.some("address"),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, report, _, _| {
        board.sheet.report = Some(report);
    });
}
fn records(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let action = "admin.mail.admin.deliverability.refreshRecords";
    let (ask, form) = ask_domain(action, board, window, cx);
    let work = |api: &Api, given: &Given| {
        api.call::<DeliverabilityRecords>(&DeliverabilityRecordsInput {
            domain: given.some("domain"),
            mail_host: given.some("host"),
            outbound_ip: given.some("address"),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, found, window, cx| {
        let title = cx.text("admin.mail.admin.deliverability.recordsTitle");
        tell(
            title,
            600.,
            move |_, cx| draw_records(&found.records, cx),
            window,
            cx,
        );
    });
}
fn draw_records(records: &[Record], cx: &App) -> AnyElement {
    let hint = cx.text("admin.mail.admin.deliverability.recordsHint");
    let rows = records.iter().enumerate().map(|(at, record)| {
        let need = if record.required {
            "required"
        } else {
            "recommended"
        };
        let need = cx.text(&format!("admin.mail.admin.deliverability.{need}"));
        let purpose = record.purpose.to_uppercase().replace('_', "-");
        let value = match record.priority {
            Some(priority) => format!("{priority} {}", record.value),
            None => record.value.clone(),
        };
        let copy = value.clone();
        let button = icon_button(
            SharedString::from(format!("copy-{at}")),
            "content_copy",
            cx.text("ui.copy"),
        );
        let button = button.on_click(move |_, _, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy.clone()));
        });
        let title = format!("{purpose} \u{b7} {} \u{b7} {}", record.r#type, record.host);
        let under = format!("{value}\n{need}");
        line(
            None,
            title,
            Some(under.into()),
            vec![button.into_any_element()],
            cx,
        )
        .into_any_element()
    });
    column()
        .gap(px(10.))
        .child(quiet(hint, cx))
        .child(lines(rows.collect(), cx))
        .into_any_element()
}
fn send_test(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.mailbox.testLead")
            .line("to", "admin.mail.admin.deliverability.testTo", "")
            .hint("verify@example.com")
            .needed()
            .line("from", "admin.mail.admin.deliverability.testFrom", "")
            .hint("no-reply@example.com");
    });
    let ask = asking(
        "admin.mail.admin.deliverability.testSendTitle",
        "admin.mail.admin.deliverability.sendTest",
        cx,
    );
    let work = |api: &Api, given: &Given| {
        api.call::<DeliverabilityTest>(&DeliverabilityTestInput {
            to: given.text("to").trim().into(),
            from: given.some("from"),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, sent, window, cx| {
        let title = cx.text("admin.mail.admin.deliverability.testSendTitle");
        tell(
            title,
            600.,
            move |_, cx| {
                let (words, tone) = passed(sent.ok, cx);
                let warnings = sent.preflight_warnings.iter();
                column()
                    .gap(px(8.))
                    .items_start()
                    .child(state(words, tone, cx))
                    .child(quiet(sent.detail.clone(), cx))
                    .children(warnings.map(|warning| quiet(warning.clone(), cx)))
                    .into_any_element()
            },
            window,
            cx,
        );
    });
}

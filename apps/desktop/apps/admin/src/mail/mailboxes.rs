//! Mail: who has which mailbox of the organization, and the addresses programs send from.

use super::{Page, Read};
use crate::common::*;
use ows_api::{
    identity::{ServiceaccountList, ServiceaccountListInput},
    mail::{
        AdminBindingSet, AdminBindingSetInput, AdminMailboxCreate, AdminMailboxCreateInput,
        AdminMailboxRetain, AdminMailboxRetainInput, AdminOverviewGet, AdminOverviewGetInput,
        admin_overview_get::{Binding, ServiceSender},
    },
};

pub type Row = Binding;
const PAGE: usize = 50;

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Row>> {
    let take = on_one(cx, |board: &mut Page, one: Row, window, cx| {
        let words = (
            with("admin.mailbox.takeTitle", "address", &one.address, cx),
            cx.text("admin.mailbox.takeLead"),
            cx.text("admin.mail.admin.takeAway"),
        );
        let said = "admin.mail.admin.saved";
        board.sure(words, true, said, window, cx, move |api| {
            api.call::<AdminBindingSet>(&AdminBindingSetInput {
                user: Some(one.user.clone()),
                service_account: None,
                address: one.address.clone(),
                bound: false,
            })
        });
    });
    let retain = on_one(cx, retain);
    cx.new(|cx| {
        Records::<Row>::new(
            |one| format!("{} {}", one.user, one.address),
            |api, query| {
                let from = query.after.as_ref().and_then(|at| at.parse::<usize>().ok());
                let from = from.unwrap_or_default();
                let answer = api.call::<AdminOverviewGet>(&AdminOverviewGetInput {
                    view: Some("mailboxes".into()),
                    query: query.words(),
                    offset: Some(from as i64),
                    limit: Some(PAGE as i64),
                })?;
                let more = answer.more_accounts == Some(true);
                Ok(Batch {
                    rows: answer.bindings.unwrap_or_default(),
                    next: more.then(|| (from + PAGE).to_string()),
                })
            },
            window,
            cx,
        )
        .column("admin.mail.admin.person", |one, _| one.name.clone().into())
        .column("admin.mail.admin.mailbox", |one, _| {
            one.address.clone().into()
        })
        .column("admin.mail.admin.state", |one, cx| standing(one, cx).0)
        .drawn(|one, cx| {
            let (words, tone) = standing(one, cx);
            chip_in(words, tone, cx)
        })
        .wide(230.)
        .asked("admin.mail.admin.findAccount", window, cx)
        .act("retain", "inventory_2", "admin.mail.admin.retain", retain)
        .may(|one, _| one.retained != Some(true))
        .act("take", "link_off", "admin.mail.admin.takeAway", take)
        .says("mail", "admin.mail.admin.none", None)
    })
}
fn standing(one: &Row, cx: &App) -> (SharedString, Tone) {
    if one.retained == Some(true) {
        (cx.text("admin.mail.web.retained"), Tone::Plain)
    } else if one.active == Some(false) {
        (cx.text("admin.mailbox.suspended"), Tone::Look)
    } else {
        (cx.text("admin.mail.admin.working"), Tone::Good)
    }
}
/// Hands the mail of somebody who left to whoever follows them, to read and not to change.
fn retain(board: &mut Page, former: Row, window: &mut Window, cx: &mut Context<Page>) {
    let all = board.sheet.mailboxes.read(cx).rows().iter();
    let next = all.filter(|one| one.active == Some(true) && one.user != former.user);
    let next = next.filter(|one| one.retained != Some(true));
    let next = next.map(|one| {
        let id = format!("{} {}", one.user, one.address);
        Choice::from((id, one.name.clone())).with(one.address.clone())
    });
    let next: Vec<_> = next.collect();
    let form = Form::new(window, cx, |form| {
        form.note("admin.mail.admin.retainHelp")
            .pick("next", "admin.mail.admin.successorMailbox", "", next)
            .needed();
    });
    let title = format!(
        "{} \u{b7} {}",
        cx.text("admin.mail.admin.retain"),
        former.address
    );
    let ask = Ask {
        danger: true,
        ..Ask::new(title, cx.text("admin.mail.admin.retain"))
    };
    let said = "admin.mailbox.retained";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let next = given.text("next");
        let (successor, via) = next.split_once(' ').unwrap_or_default();
        api.call::<AdminMailboxRetain>(&AdminMailboxRetainInput {
            former: former.user.clone(),
            successor: successor.into(),
            address: former.address.clone(),
            via: via.into(),
        })
    });
}

pub fn senders(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<ServiceSender>> {
    let take = on_one(cx, |board: &mut Page, one: ServiceSender, window, cx| {
        let words = (
            with("admin.mailbox.takeTitle", "address", &one.address, cx),
            cx.text("admin.mailbox.senderLead"),
            cx.text("admin.mail.admin.takeAway"),
        );
        let said = "admin.mail.admin.saved";
        board.sure(words, true, said, window, cx, move |api| {
            api.call::<AdminBindingSet>(&AdminBindingSetInput {
                user: None,
                service_account: Some(one.service_account.clone()),
                address: one.address.clone(),
                bound: false,
            })
        });
    });
    cx.new(|cx| {
        Records::<ServiceSender>::new(
            |one| format!("{} {}", one.service_account, one.address),
            |api, _| {
                let answer = super::overview(api, "mailboxes")?;
                Ok(answer.service_senders.unwrap_or_default().into())
            },
            window,
            cx,
        )
        .column("admin.mail.admin.senderAccount", |one, _| {
            one.name.clone().into()
        })
        .column("admin.mail.admin.senderAddress", |one, _| {
            one.address.clone().into()
        })
        .act("take", "link_off", "admin.mail.admin.takeAway", take)
        .says("smart_toy", "admin.mail.admin.none", None)
    })
}

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let mut parts = vec![];
    let text = |id: &str| cx.text(&format!("admin.mail.admin.{id}"));
    if read.overview.mode == "test" {
        let rows = read.overview.test_mailboxes.iter().map(|one| {
            line(
                None,
                one.name.clone(),
                Some(one.address.clone().into()),
                vec![],
                cx,
            )
            .into_any_element()
        });
        let title = text("testMailboxes");
        let hint = text("testMailboxesHint");
        let part = block(title, Some(hint), vec![], cx).child(lines(rows.collect(), cx));
        parts.push(part.into_any_element());
    }
    let (title, hint) = (text("people"), text("peopleHint"));
    let give = also("give", "admin.mail.admin.give", cx, give);
    let part = block(title, Some(hint), vec![give], cx);
    let part = part.child(super::within(&board.sheet.mailboxes, 340.));
    parts.push(part.into_any_element());
    let (title, hint) = (
        cx.text("admin.mail.admin.senders"),
        cx.text("admin.mail.admin.sendersHint"),
    );
    let give = also("give-sender", "admin.mailbox.addSender", cx, give_sender);
    let part = block(title, Some(hint), vec![give], cx);
    let part = part.child(super::within(&board.sheet.senders, 200.));
    parts.push(part.into_any_element());
    parts
}
fn give(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let people = Known::colleagues("", cx);
    let hint = board
        .read
        .ready()
        .and_then(|read| read.overview.domains.first());
    let hint = hint
        .map(|domain| format!("name@{domain}"))
        .unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        form.pick("person", "admin.mail.admin.person", "", people)
            .needed()
            .line("address", "admin.mail.admin.mailbox", "")
            .hint(hint)
            .needed()
            .yes("new", "admin.mail.admin.provisionNew", true);
    });
    let ask = asking("admin.mail.admin.give", "admin.mail.admin.give", cx);
    let said = "admin.mail.admin.saved";
    board.ask(ask, form, said, window, cx, |api, given| {
        let user = given.text("person");
        let address = given.text("address").trim().to_owned();
        if given.yes("new") {
            api.call::<AdminMailboxCreate>(&AdminMailboxCreateInput {
                user,
                address,
                name: None,
                require_verified_domain: None,
            })?;
        } else {
            api.call::<AdminBindingSet>(&AdminBindingSetInput {
                user: Some(user),
                service_account: None,
                address,
                bound: true,
            })?;
        }
        Ok(())
    });
}
/// Gives an address to a service account. The accounts are read first, as few people come here for them.
fn give_sender(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let work = |api: &Api| api.call::<ServiceaccountList>(&ServiceaccountListInput::default());
    board.act_then(window, cx, work, |board, found, window, cx| {
        let accounts = found
            .accounts
            .into_iter()
            .filter(|one| one.state == "active" && one.scopes.iter().any(|scope| scope == "write"));
        let accounts = accounts.map(|one| Choice::from((one.id, one.name)));
        let accounts: Vec<_> = accounts.collect();
        let form = Form::new(window, cx, |form| {
            form.pick("account", "admin.mail.admin.senderAccount", "", accounts)
                .needed()
                .line("address", "admin.mail.admin.senderAddress", "")
                .needed();
        });
        let ask = asking("admin.mailbox.addSender", "admin.mail.admin.give", cx);
        let said = "admin.mail.admin.saved";
        board.ask(ask, form, said, window, cx, |api, given| {
            api.call::<AdminBindingSet>(&AdminBindingSetInput {
                user: None,
                service_account: given.some("account"),
                address: given.text("address").trim().into(),
                bound: true,
            })
        });
    });
}

//! Mail: how the organization's mail server stands, the ways to begin, and its domains.

use super::{Page, Read};
use crate::common::*;
use ows_api::mail::{
    AdminConnectionTest, AdminConnectionTestInput, AdminConnectionTestOutput as Tested,
};

fn tab(name: &'static str, cx: &mut Context<Page>) -> AnyElement {
    let label = format!("admin.mail.admin.tabs.{name}");
    tool_to(name, &label, cx)
}
/// A button that leads to another tab of this page.
fn tool_to(name: &'static str, label: &str, cx: &mut Context<Page>) -> AnyElement {
    also(name, label, cx, move |_, window, cx| {
        open(Route::of(["admin", "p", "mail.settings", name]), window, cx);
    })
}
pub fn draw_needed(cx: &mut Context<Page>) -> AnyElement {
    let title = cx.text("admin.mail.admin.requiresServer");
    let to = tab("server", cx);
    block(title, None, vec![to], cx).into_any_element()
}

/// The state of the server in words. A server that does not answer is trouble, one that nobody set up is not.
fn standing(read: &Read, cx: &App) -> (SharedString, Tone) {
    let overview = &read.overview;
    let (id, tone) = match overview.mode.as_str() {
        "off" => ("admin.mail.admin.notConfigured", Tone::Plain),
        _ if !overview.configured => ("admin.mail.admin.incomplete", Tone::Look),
        "test" if overview.ready => ("admin.mail.admin.runningTest", Tone::Good),
        _ if overview.ready => ("admin.mail.admin.connected", Tone::Good),
        _ => ("admin.mail.admin.notAnswering", Tone::Bad),
    };
    (cx.text(id), tone)
}

pub fn draw_setup(read: &Read, cx: &mut Context<Page>) -> Parts {
    let overview = &read.overview;
    let text = |id: &str| cx.text(&format!("admin.mail.admin.{id}"));
    let (words, tone) = standing(read, cx);
    let mut under = vec![];
    if overview.mode != "off" {
        under.extend(overview.reason.clone().map(SharedString::from));
    }
    if !overview.self_hosted {
        under.push(text("notOffered"));
    }
    let title = text("server");
    let hint = text("serverHint");
    let mut now = vec![(text("state"), words.clone())];
    if let Some(address) = overview.address.clone().filter(|_| overview.mode != "off") {
        now.push((text("address"), address.into()));
    }
    let mut actions = vec![];
    if overview.mode != "off" {
        actions.push(also("test", "admin.mail.admin.test", cx, test));
    }
    let state = block(title, Some(hint), actions, cx)
        .child(row().child(state(words, tone, cx)))
        .child(facts(now, cx))
        .children(under.into_iter().map(|words| quiet(words, cx)));

    let ways = [
        ("alternate_email", "existing", "external"),
        ("mail", "hosted", "domains"),
    ];
    let mut rows: Parts = ways
        .into_iter()
        .map(|(icon, way, to)| {
            let to = tab(to, cx);
            let (name, hint) = (
                cx.text(&format!("admin.mail.setup.{way}")),
                cx.text(&format!("admin.mail.setup.{way}Hint")),
            );
            line(Some(front(icon, cx)), name, Some(hint), vec![to], cx).into_any_element()
        })
        .collect();
    let notices = also(
        "notices",
        "admin.mail.setup.openSender",
        cx,
        |_, window, cx| {
            go("outbound.settings", window, cx);
        },
    );
    let name = cx.text("admin.mail.setup.notices");
    let hint = cx.text("admin.mail.setup.noticesHint");
    rows.push(
        line(Some(front("send", cx)), name, Some(hint), vec![notices], cx).into_any_element(),
    );
    let title = cx.text("admin.mail.setup.title");
    let guide = also("guide", "admin.mailbox.openGuide", cx, |_, _, cx| {
        open_in_browser(&Route::of(["admin", "p", "mail.settings", "setup"]), cx);
    });
    let hint = cx.text("admin.mail.setup.pickHint");
    let begin = block(title, Some(hint), vec![guide], cx).child(lines(rows, cx));

    // What the organization's own mail takes, in the order in which it is done.
    let steps = [
        ("domains", "admin.mail.admin.setupDomain"),
        ("server", "admin.mail.admin.setupServer"),
        ("mailboxes", "admin.mail.setup.assignHint"),
        ("rules", "admin.mail.admin.tabs.rulesHelp"),
        ("delivery", "admin.mail.admin.deliverability.hint"),
    ];
    let steps = steps.into_iter().enumerate().map(|(at, (to, hint))| {
        let name = cx.text(&format!("admin.mail.admin.tabs.{to}"));
        let name = format!("{}. {name}", at + 1);
        let hint = cx.text(hint);
        let to = tool_to(to, "admin.mailbox.openStep", cx);
        line(None, name, Some(hint), vec![to], cx).into_any_element()
    });
    let steps: Parts = steps.collect();
    let title = cx.text("admin.mailbox.steps");
    let steps = block(title, None, vec![], cx).child(lines(steps, cx));
    vec![
        state.into_any_element(),
        begin.into_any_element(),
        steps.into_any_element(),
    ]
}
fn test(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let work = |api: &Api| api.call::<AdminConnectionTest>(&AdminConnectionTestInput {});
    board.act_then(window, cx, work, |_, tested: Tested, window, cx| {
        let title = cx.text("admin.mail.admin.test");
        tell(
            title,
            600.,
            move |_, cx| {
                let rows = tested.checks.iter().map(|check| {
                    let name = cx.text(&format!("admin.mail.admin.check.{}", check.step));
                    let (words, tone) = passed(check.ok, cx);
                    let back = vec![state(words, tone, cx).into_any_element()];
                    let detail = check.detail.clone().map(SharedString::from);
                    line(None, name, detail, back, cx).into_any_element()
                });
                lines(rows.collect(), cx).into_any_element()
            },
            window,
            cx,
        );
    });
}
pub fn passed(ok: bool, cx: &App) -> (SharedString, Tone) {
    if ok {
        (cx.text("admin.mail.admin.passed"), Tone::Good)
    } else {
        (cx.text("admin.mail.admin.failed"), Tone::Bad)
    }
}

pub fn draw_domains(read: &Read, cx: &mut Context<Page>) -> Parts {
    let overview = &read.overview;
    let mut actions = vec![];
    let manages = Known::may("organization.domains.manage", cx);
    if manages {
        actions.push(also(
            "domains",
            "admin.mail.admin.manageDomains",
            cx,
            |_, window, cx| {
                go("organization.domains", window, cx);
            },
        ));
    }
    let add = if manages { "domainAdd" } else { "askForDomain" };
    let steps = [add, "domainVerify", "domainRoute"];
    let steps = steps.into_iter().enumerate().map(|(at, id)| {
        let words = cx.text(&format!("admin.mail.admin.{id}"));
        line(None, format!("{}. {words}", at + 1), None, vec![], cx).into_any_element()
    });
    let steps: Parts = steps.collect();
    let title = cx.text("admin.mailbox.domainSteps");
    let check = tool_to("delivery", "admin.mail.admin.checkDns", cx);
    actions.push(check);
    let mut parts = vec![
        block(title, None, actions, cx)
            .child(lines(steps, cx))
            .into_any_element(),
    ];
    if overview.mode == "off" {
        return parts;
    }
    let verified = overview.verified_domains.iter().flatten();
    let mut rows: Parts = verified
        .map(|one| {
            let (id, tone) = if one.verified {
                ("admin.mail.admin.domainVerified", Tone::Good)
            } else {
                ("admin.mail.admin.domainUnverified", Tone::Look)
            };
            let back = vec![state(cx.text(id), tone, cx).into_any_element()];
            line(None, one.domain.clone(), None, back, cx).into_any_element()
        })
        .collect();
    if rows.is_empty() {
        let names = overview.domains.iter();
        rows.extend(
            names.map(|name| line(None, name.clone(), None, vec![], cx).into_any_element()),
        );
    }
    if rows.is_empty() {
        rows.push(
            line(None, cx.text("admin.mail.admin.none"), None, vec![], cx).into_any_element(),
        );
    }
    let count = counted("admin.mail.admin.accounts", overview.accounts as usize, cx);
    let title = cx.text("admin.mail.admin.domains");
    let hint = cx.text("admin.mail.admin.domainsHint");
    let part = block(title, Some(hint), vec![], cx)
        .child(lines(rows, cx))
        .child(quiet(count, cx));
    parts.push(part.into_any_element());
    parts
}

/// How a server is connected or a local test is begun, which is done where the workspace runs.
pub fn draw_connection(read: &Read, cx: &mut Context<Page>) -> Parts {
    let overview = &read.overview;
    if overview.mode != "off" || !overview.self_hosted {
        let (words, tone) = standing(read, cx);
        let title = cx.text("admin.mail.admin.server");
        let part = block(title, None, vec![], cx).child(row().child(state(words, tone, cx)));
        return vec![part.into_any_element()];
    }
    let text = |id: &str| cx.text(&format!("admin.mail.admin.{id}"));
    let connect = block(text("connect"), Some(text("connectHint")), vec![], cx)
        .child(quiet(text("connectHow"), cx));
    let again = also(
        "again",
        "admin.mail.admin.checkAgain",
        cx,
        |board, _, cx| {
            board.again(cx);
        },
    );
    let test = block(
        text("startTest"),
        Some(text("startTestHint")),
        vec![again],
        cx,
    )
    .child(copied("command", overview.test_command.clone(), cx))
    .child(quiet(text("startTestThen"), cx));
    vec![connect.into_any_element(), test.into_any_element()]
}

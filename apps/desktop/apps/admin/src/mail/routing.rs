//! Mail: who may receive mail from outside and send there, for the organization, a department, a group's members, one
//! person, or the address of a group itself.

use super::{Page, Read};
use crate::common::*;
use ows_api::mail::{ExternalSet, ExternalSetInput, external_set::Options};
use std::collections::BTreeSet;

const SCOPES: [&str; 5] = ["organization", "address", "department", "group", "user"];
const MODES: [&str; 5] = ["inherit", "internal", "replies", "domains", "all"];
const SENDERS: [&str; 3] = ["off", "managers", "members"];

fn text(id: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.mail.routing.{id}"))
}
fn word<'a>(value: &'a Value, place: &str) -> &'a str {
    value
        .pointer(place)
        .and_then(Value::as_str)
        .unwrap_or_default()
}
fn listed(value: &Value, place: &str) -> Vec<String> {
    let all = value.pointer(place).and_then(Value::as_array);
    let all = all.into_iter().flatten().filter_map(Value::as_str);
    all.map(str::to_owned).collect()
}
/// Where replies to a group's mail go, in words.
fn replies(mode: &str, address: &str, cx: &App) -> SharedString {
    match mode {
        "custom" if !address.is_empty() => address.to_owned().into(),
        "group" => text("groupReply", cx),
        other => text(other, cx),
    }
}

pub fn draw(read: &Read, cx: &mut Context<Page>) -> Parts {
    let Some(rule) = &read.rule else {
        return vec![];
    };
    let target = also("target", "admin.mailbox.ruleTarget", cx, ask_target);
    let change = also("rule", "admin.assistant.change", cx, change);
    let effective = &rule.effective;
    let from = |key: &str| {
        let names = listed(&rule.sources, &format!("/{key}/names"));
        let source = if names.is_empty() {
            text(word(&rule.sources, &format!("/{key}/layer")), cx).to_string()
        } else {
            names.join(", ")
        };
        with("admin.mail.routing.from", "source", source, cx)
    };
    let options = rule.options.as_ref();
    let is_active = options.is_none_or(|options| options["active"] == Value::Bool(true));
    let mut now = vec![];
    if let Some(address) = &rule.address {
        now.push((text("address", cx), address.clone().into()));
    }
    if options.is_some() {
        let id = if is_active { "active" } else { "inactive" };
        now.push((text("status", cx), text(id, cx)));
    }
    if is_active {
        let mode = word(effective, "/inbound");
        let said = format!("{} \u{b7} {}", text(mode, cx), from("inbound"));
        now.push((text("inbound", cx), said.into()));
        if mode == "domains" {
            let domains = listed(effective, "/domains").join(", ");
            now.push((
                text("domains", cx),
                format!("{domains} \u{b7} {}", from("domains")).into(),
            ));
        }
        if let Some(options) = options {
            now.push((text("sendAs", cx), text(word(options, "/sendAs"), cx)));
            let to = replies(word(options, "/reply"), word(options, "/replyAddress"), cx);
            now.push((text("reply", cx), to));
        }
        let allowed = effective["outbound"] == Value::Bool(true);
        let id = if allowed { "allow" } else { "deny" };
        let said = format!("{} \u{b7} {}", text(id, cx), from("outbound"));
        now.push((text("outbound", cx), said.into()));
    }
    for one in rule.identities.iter().flatten() {
        let outside = one["outbound"] == Value::Bool(true);
        let more = if outside {
            word(one, "/name").to_owned()
        } else {
            text("internalBadge", cx).to_string()
        };
        let said = format!("{} \u{b7} {more}", word(one, "/address"));
        now.push((text("available", cx), said.into()));
    }
    let title = cx.text("admin.mail.routing.title");
    let hint = cx.text("admin.mail.routing.hint");
    let mut part = block(title, Some(hint), vec![target, change], cx).child(facts(now, cx));
    if let Some(review) = &rule.review {
        part = part.child(draw_review(review, cx));
    }
    vec![part.into_any_element()]
}
/// Who of a group gets its mail and may answer in its name, which is where most questions come from.
fn draw_review(review: &Value, cx: &App) -> AnyElement {
    let members = review["members"].as_array();
    let rows = members.into_iter().flatten().map(|person| {
        let copies = if person["hasMailbox"] != Value::Bool(true) {
            "noMailbox"
        } else if person["subscribed"] == Value::Bool(true) {
            "subscribed"
        } else {
            "noCopies"
        };
        let own = if person["personalOutbound"] == Value::Bool(true) {
            "allow"
        } else {
            "deny"
        };
        let sends = match word(person, "/sendAs") {
            "external" => "externalSender",
            "internal" => "internalBadge",
            _ => "noIdentity",
        };
        vec![
            two(
                word(person, "/name").to_owned(),
                text(word(person, "/role"), cx),
                cx,
            ),
            words(text(copies, cx)),
            words(text(own, cx)),
            words(text(sends, cx)),
        ]
    });
    let titles = vec![
        (text("memberName", cx), None),
        (text("copies", cx), Some(150.)),
        (text("personalOutbound", cx), Some(130.)),
        (text("groupSender", cx), Some(150.)),
    ];
    let rows: Vec<_> = rows.collect();
    let distribution = if review["distributionEnabled"] == Value::Bool(true) {
        "distributionOn"
    } else {
        "distributionOff"
    };
    let said = quiet(text(distribution, cx), cx);
    column()
        .gap(px(8.))
        .child(said)
        .child(table(titles, rows, cx))
        .into_any_element()
}

/// The targets of one kind, as the server names them to whoever may change their rules.
fn targets(read: &Read, scope: &str) -> Vec<Choice> {
    let all = read.rule.as_ref().and_then(|rule| rule.targets.as_ref());
    let of = all
        .into_iter()
        .flatten()
        .filter(|one| word(one, "/scope") == scope);
    of.map(|one| Choice::from((word(one, "/id"), word(one, "/name").to_owned())))
        .collect()
}
fn ask_target(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let (now, id) = board.sheet.target.clone();
    let id = id.unwrap_or_default();
    let found: Vec<_> = SCOPES[1..]
        .iter()
        .map(|scope| (*scope, targets(read, scope)))
        .collect();
    let mut kinds = vec![Choice::from(("organization", text("organization", cx)))];
    for (scope, targets) in &found {
        if !targets.is_empty() {
            kinds.push(Choice::from((*scope, text(scope, cx))));
        }
    }
    let form = Form::new(window, cx, |form| {
        form.note("admin.mail.routing.guideScope").open(
            "kind",
            "admin.mail.routing.apply",
            &now,
            kinds,
        );
        for (scope, targets) in found {
            let when: &'static [&'static str] = match scope {
                "address" => &["address"],
                "department" => &["department"],
                "group" => &["group"],
                _ => &["user"],
            };
            let value = if now == scope { id.as_str() } else { "" };
            form.pick(scope, "admin.mail.routing.target", value, targets)
                .needed()
                .when("kind", when);
        }
    });
    let ask = asking("admin.mail.routing.apply", "admin.assistant.show", cx).width(520.);
    let work = |_: &Api, given: &Given| {
        let kind = given.text("kind");
        let id = given.some(&kind);
        Ok((kind, id))
    };
    board.ask_then(ask, form, window, cx, work, |board, target, _, _| {
        board.sheet.target = target;
    });
}

fn change(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(rule) = board.read.ready().and_then(|read| read.rule.clone()) else {
        return;
    };
    let (scope, id) = board.sheet.target.clone();
    let of = |prefix: &'static str, modes: &[&str], cx: &App| -> Vec<Choice> {
        let name = |mode: &&str| match *mode {
            "group" => text("groupReply", cx),
            mode => text(mode, cx),
        };
        let _ = prefix;
        modes
            .iter()
            .map(|mode| Choice::from((*mode, name(mode))))
            .collect()
    };
    let inbound = Some(word(&rule.own, "/inbound")).filter(|mode| !mode.is_empty());
    let outbound = match rule.own["outbound"].as_bool() {
        Some(true) => "allow",
        Some(false) => "deny",
        None => "inherit",
    };
    let domains = listed(&rule.own, "/domains").join(", ");
    let options = rule.options.clone();
    let joins_alone = rule
        .review
        .as_ref()
        .is_some_and(|it| it["selfJoin"] == Value::Bool(true));
    let first_time = rule.version == "0" && inbound.is_none();
    let form = Form::new(window, cx, |form| {
        let modes = of("in", &MODES, form.app());
        let outs = of("out", &["inherit", "allow", "deny"], form.app());
        form.note(&format!("admin.mail.routing.{scope}Hint"));
        if let Some(options) = &options {
            let active = options["active"] == Value::Bool(true);
            form.yes("active", "admin.mail.routing.status", active)
                .help("admin.mail.routing.pauseHint");
        }
        let now = match inbound {
            Some(mode) => mode,
            // A group's address begins with mail from inside alone.
            None if options.is_some() && first_time => "internal",
            None => "inherit",
        };
        form.open("inbound", "admin.mail.routing.inbound", now, modes)
            .lines("domains", "admin.mail.routing.domainList", &domains)
            .help("admin.mail.routing.domainHint")
            .needed()
            .when("inbound", &["domains"])
            .one("outbound", "admin.mail.routing.outbound", outbound, outs)
            .help("admin.mail.routing.inheritHint");
        if let Some(options) = &options {
            let senders: &[&str] = if joins_alone { &SENDERS[..2] } else { &SENDERS };
            let senders = of("send", senders, form.app());
            let goes = of(
                "reply",
                &["sender", "group", "managers", "custom"],
                form.app(),
            );
            form.one(
                "senders",
                "admin.mail.routing.sendAs",
                word(options, "/sendAs"),
                senders,
            )
            .help(if joins_alone {
                "admin.mail.routing.selfJoin"
            } else {
                "admin.mail.routing.sendHint"
            })
            .open(
                "reply",
                "admin.mail.routing.reply",
                word(options, "/reply"),
                goes,
            )
            .line(
                "reply-to",
                "admin.mail.routing.replyAddress",
                word(options, "/replyAddress"),
            )
            .help("admin.mail.routing.customHint")
            .needed()
            .when("reply", &["custom"]);
        }
    });
    let ask = asking("admin.mail.routing.title", "admin.mail.routing.save", cx).width(600.);
    let has_options = options.is_some();
    let wrong = cx.text_with(
        "admin.mail.routing.domainError",
        &[("limit", 250i64.into())],
    );
    let said = "admin.mail.routing.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let mode = given.text("inbound");
        let only = mode == "domains";
        let domains: BTreeSet<_> = given
            .apart("domains")
            .into_iter()
            .map(|domain| domain.to_ascii_lowercase())
            .collect();
        if only && !domains.iter().all(|domain| is_domain(domain)) {
            return Err(gone(wrong.clone()));
        }
        let outbound = match given.text("outbound").as_str() {
            "allow" => Some(true),
            "deny" => Some(false),
            _ => None,
        };
        let kept = Some(listed(&rule.own, "/domains")).filter(|kept| !kept.is_empty());
        api.call::<ExternalSet>(&ExternalSetInput {
            scope: scope.clone(),
            id: id.clone(),
            version: rule.version.clone(),
            expected_address: rule.address.clone(),
            expected_review: rule.review_hash.clone(),
            inbound: Some(mode).filter(|mode| mode != "inherit"),
            outbound,
            domains: if only {
                Some(domains.into_iter().collect())
            } else {
                kept
            },
            options: has_options.then(|| Options {
                active: Some(given.yes("active")),
                send_as: given.text("senders"),
                reply: given.text("reply"),
                reply_address: given.some("reply-to"),
            }),
            ..Default::default()
        })
    });
}
/// A name such as `example.com`: no address, no pattern and no link.
fn is_domain(domain: &str) -> bool {
    let parts: Vec<_> = domain.split('.').collect();
    let fits = |part: &&str| {
        !part.is_empty()
            && part.len() <= 63
            && !part.starts_with('-')
            && !part.ends_with('-')
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    };
    let last = parts
        .last()
        .is_some_and(|last| last.len() > 1 && last.bytes().all(|byte| byte.is_ascii_alphabetic()));
    parts.len() > 1 && last && domain.len() <= 253 && parts.iter().all(fits)
}

#[cfg(test)]
mod tests {
    use super::is_domain;

    #[test]
    fn a_domain_is_a_plain_name() {
        assert!(is_domain("example.com"));
        assert!(is_domain("mail.partner-one.example"));
        for wrong in [
            "example",
            "@example.com",
            "*.example.com",
            "a@example.com",
            "https://example.com",
            "-a.com",
        ] {
            assert!(!is_domain(wrong), "{wrong}");
        }
    }
}

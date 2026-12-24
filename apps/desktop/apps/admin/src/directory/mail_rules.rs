//! What mail from and to the outside someone may have, and who says so.

use crate::common::*;
use ows_api::mail::{ExternalGet, ExternalGetInput, ExternalGetOutput};

pub fn read(api: &Api, user: &str) -> Option<ExternalGetOutput> {
    let input = ExternalGetInput {
        scope: "user".into(),
        id: Some(user.to_owned()),
    };
    api.call::<ExternalGet>(&input).ok()
}

pub fn draw(rules: &ExternalGetOutput, cx: &App) -> AnyElement {
    let text = |id: &str| cx.text(&format!("admin.organization.mail.{id}"));
    // Who said it: groups or a department by their names, or the layer it comes from.
    let from = |rule: &str| -> SharedString {
        let source = &rules.sources[rule];
        let names = source["names"].as_array().into_iter().flatten();
        let names: Vec<_> = names.filter_map(Value::as_str).collect();
        if names.is_empty() {
            let layer = source["layer"].as_str().unwrap_or("default");
            return cx.text(&format!("admin.organization.groups.{layer}"));
        }
        names.join(", ").into()
    };
    let inbound = rules.effective["inbound"].as_str().unwrap_or("all");
    let outbound = rules.effective["outbound"].as_bool() == Some(true);
    let row = |name: SharedString, now: SharedString, from: SharedString| {
        line(None, name, [now, from], vec![], cx).into_any_element()
    };
    let mut rows = vec![row(text("inbound"), text(inbound), from("inbound"))];
    if inbound == "domains" {
        let domains = rules.effective["domains"].as_array().into_iter().flatten();
        let domains: Vec<_> = domains.filter_map(Value::as_str).collect();
        rows.push(row(
            text("domains"),
            domains.join(", ").into(),
            from("domains"),
        ));
    }
    let allowed = text(if outbound { "allowed" } else { "denied" });
    rows.push(row(text("outbound"), allowed, from("outbound")));
    // The addresses of groups they may write as.
    for one in rules.identities.iter().flatten() {
        let said = |field: &str| one[field].as_str().unwrap_or_default().to_owned();
        let everywhere = one["outbound"].as_bool() == Some(true);
        let mut why = vec![said("name"), text(&said("authority")).to_string()];
        if one["groupOutbound"].as_bool() == Some(false) {
            why.push(text("groupBlock").to_string());
        }
        if !outbound {
            let source = from("outbound");
            why.push(with("admin.organization.mail.personBlock", "source", source, cx).to_string());
        }
        rows.push(row(
            with(
                "admin.organization.mail.sendAs",
                "address",
                said("address"),
                cx,
            ),
            text(if everywhere { "everywhere" } else { "internal" }),
            why.join(" \u{b7} ").into(),
        ));
    }
    block(text("title"), None, vec![], cx)
        .child(lines(rows, cx))
        .into_any_element()
}

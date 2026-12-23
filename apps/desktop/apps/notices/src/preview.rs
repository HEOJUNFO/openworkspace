//! What a request would do, laid out by its kind: the file, the mail as it would leave, the event and its time, the
//! acts of a plan, or the words of a definition before and after. The page's are `RequestPreview.tsx` and
//! `DefinitionPreview.tsx` of `modules/identity/client`.

use crate::{
    asked::{APPROVAL, DEFINITION_FIELDS, FILE, calendar, highlights, is, reply, sends, time},
    words::capability,
};
use gpui::{AnyElement, App, Div, FontWeight, SharedString, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::workspace::request_list::{Attachment, Request, Shown};
use ows_ui::{
    Named, Paints, Route, When, Words, Workspace, open,
    parts::{column, quiet, row, symbol},
};
use serde_json::Value;

/// What stands beside its name.
pub type Fact = (SharedString, SharedString);

pub fn facts(rows: Vec<Fact>, cx: &App) -> Option<Div> {
    let paint = cx.paint();
    (!rows.is_empty()).then(|| {
        column()
            .gap(px(8.))
            .children(rows.into_iter().map(|(label, value)| {
                row()
                    .items_start()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(170.))
                            .text_color(paint.on_surface_variant)
                            .child(label),
                    )
                    .child(div().flex_1().min_w_0().child(value))
            }))
    })
}
/// A text of someone, under its heading.
pub fn prose(label: SharedString, text: impl Into<SharedString>, cx: &App) -> Div {
    column()
        .gap(px(4.))
        .child(quiet(label, cx))
        .child(div().child(text.into()))
}
fn head(icon: &str, label: Option<SharedString>, title: SharedString, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .gap(px(12.))
        .child(
            row()
                .flex_none()
                .justify_center()
                .size(px(44.))
                .rounded(px(10.))
                .bg(paint.surface_container_high)
                .text_color(paint.on_surface_variant)
                .child(symbol(icon).size(px(24.))),
        )
        .child(
            column()
                .flex_1()
                .min_w_0()
                .children(label.map(|label| quiet(label, cx)))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                ),
        )
}
fn missing(text: SharedString, cx: &App) -> Div {
    div()
        .relative()
        .text_color(cx.paint().error)
        .child(text)
        .named("unseen")
}

pub fn preview(request: &Request, cx: &App) -> AnyElement {
    let shown = request.shown.clone().unwrap_or_default();
    let mail = request.input.as_ref().filter(|_| sends(request));
    let body = match mail {
        Some(input) => mail_preview(request, input, cx),
        None => plain(request, &shown, cx),
    };
    let act = request.system_message.is_none();
    let message = request.message.as_ref().filter(|_| act);
    body.gap(px(14.))
        .children(message.map(|text| prose(cx.text("notices.request.message"), text, cx)))
        .children(
            (sends(request) && mail.is_none())
                .then(|| missing(cx.text("notices.request.mail.unavailable"), cx)),
        )
        .children(plan(request, cx))
        .children(request.may_decide.then(|| words(request, cx)).flatten())
        .into_any_element()
}

/// The reply or the highlights that would be sent, to the letter.
fn words(request: &Request, cx: &App) -> Option<Div> {
    if let Some(said) = highlights(request) {
        return Some(match said {
            Some(text) => prose(cx.text("notices.request.meeting.highlights"), text, cx),
            None => missing(cx.text("notices.request.meeting.unavailable"), cx),
        });
    }
    let text = reply(request)??;
    let label = cx.text("notices.request.reply.revise");
    Some(
        prose(cx.text("notices.request.reply.body"), text, cx).child(
            row().child(
                Button::new("revise")
                    .link()
                    .label(label)
                    .on_click(|_, window, cx| open(Route::of(["chat", "agent"]), window, cx))
                    .named("revise"),
            ),
        ),
    )
}

fn plain(request: &Request, shown: &Shown, cx: &App) -> Div {
    let language = cx.language();
    let access = request.kind == "access";
    let file = is(request, FILE);
    let action = calendar(request);
    let on_calendar = request
        .capability
        .as_deref()
        .is_some_and(|id| id.starts_with("calendar.event."));
    let (icon, label) = if on_calendar {
        ("calendar_month", "type.calendar".to_owned())
    } else if file {
        ("description", "file.review".to_owned())
    } else if shown.site.is_some() {
        ("web", "site.publish".to_owned())
    } else {
        let icon = match request.kind.as_str() {
            "access" => "description",
            "plan" => "assignment",
            _ => "key",
        };
        match request.kind.as_str() {
            "plan" => (icon, "plan.acts".to_owned()),
            kind => (icon, format!("type.{kind}")),
        }
    };
    let label = cx.text(&format!("notices.request.{label}"));
    let resource = request.resource.as_ref();
    let name = resource.filter(|it| file || (access && it.name.is_some()));
    let name = name.map(|it| it.name.clone().unwrap_or_else(|| it.id.clone()));
    let event = action.and(shown.calendar.as_ref()).map(|event| {
        let title = event.title.clone().filter(|title| !title.is_empty());
        title.map_or_else(
            || cx.text("notices.request.calendar.untitled"),
            SharedString::from,
        )
    });
    let head = match name.map(SharedString::from).or(event) {
        Some(title) => head(icon, Some(label), title, cx),
        None => head(icon, None, label, cx),
    };
    let link = resource.filter(|_| (access || file) && request.may_decide);
    let link = link.map(|resource| {
        let id = resource.id.clone();
        Button::new("open-file")
            .outline()
            .small()
            .icon(symbol("open_in_new"))
            .label(cx.text("notices.request.openFile"))
            .on_click(move |_, window, cx| open(Route::of(["file", &id]), window, cx))
            .named("open-file")
    });
    let described = request.description.clone();
    let description = match request.capability.as_deref() {
        Some(id) if described.is_none() || described.as_deref() == Some(id) => {
            Some(capability(language, id, None, request.input.as_ref()))
        }
        _ => described.map(SharedString::from),
    };
    let says = !access && !file && action.is_none();
    column()
        .child(head.children(link))
        .children(description.filter(|_| says).map(|text| div().child(text)))
        .children(facts(rows(request, shown, cx), cx))
        .children(materials(request, shown, cx))
}

fn rows(request: &Request, shown: &Shown, cx: &App) -> Vec<Fact> {
    let mut rows: Vec<Fact> = vec![];
    let file = is(request, FILE);
    let action = calendar(request);
    let mut put = |id: &str, value: SharedString| {
        rows.push((cx.text(&format!("notices.request.{id}")), value));
    };
    let event = shown.calendar.as_ref();
    if let Some(resource) = &request.resource
        && request.kind != "access"
        && !file
        && event.is_none_or(|event| event.id != resource.id)
        // An event stands above by its title. Its id would tell nothing more.
        && let Some(name) = resource.name.as_ref().or(event.is_none().then_some(&resource.id))
    {
        put("fact.resource", name.into());
    }
    let some = |list: &Option<Vec<String>>| {
        let list = list.as_ref().filter(|list| !list.is_empty())?;
        Some(SharedString::from(list.join(", ")))
    };
    if let Some(to) = some(&shown.recipients) {
        put("fact.recipients", to);
    }
    if let Some(guests) = some(&shown.guests) {
        put("fact.guests", guests);
    }
    if let Some(event) = event {
        if let Some(title) = event.title.as_ref().filter(|_| action.is_none()) {
            put("calendar.event", title.into());
        }
        for (label, when) in [("current", &event.previous), ("proposed", &event.proposed)] {
            if let Some(when) = when {
                let (span, zone) = time(cx.clock(), when);
                let zone = if zone.is_empty() {
                    String::new()
                } else {
                    format!(" \u{b7} {zone}")
                };
                put(&format!("calendar.{label}"), format!("{span}{zone}").into());
            }
        }
        put("calendar.name", event.name.clone().into());
        let scope = request.input.as_ref().and_then(|it| it["scope"].as_str());
        let scope = scope.filter(|scope| matches!(*scope, "this" | "following" | "all"));
        if let Some(scope) = scope.filter(|_| action.is_some()) {
            let given = [("scope", scope.into())];
            let scope = cx.text_with("notices.request.calendar.scopeValue", &given);
            put("calendar.scope", scope);
        }
    }
    let files = shown.attachments.as_ref().filter(|files| !files.is_empty());
    if let Some(files) = files.filter(|_| !holds_materials(request)) {
        let names: Vec<_> = files.iter().map(|file| attachment(file, cx)).collect();
        let label = if shown.site.is_some() {
            "site.media"
        } else {
            "fact.attachments"
        };
        put(label, names.join(", ").into());
    }
    if let Some(audience) = &shown.audience {
        put("fact.audience", audience.into());
    }
    if let Some(site) = &shown.site {
        put("site.address", site.address.clone().into());
        let who = |kind: &str, id: Option<&String>| match kind {
            "members" => cx.text("notices.request.site.members").to_string(),
            "group" => {
                let id = id.cloned().unwrap_or_default();
                cx.text_with("notices.request.site.group", &[("id", id.into())])
                    .to_string()
            }
            kind => id.cloned().unwrap_or_else(|| kind.to_owned()),
        };
        let mut audience: Vec<_> = site
            .audience
            .iter()
            .map(|one| who(&one.kind, one.id.as_ref()))
            .collect();
        if site.inherited {
            audience.push(cx.text("notices.request.site.inherited").to_string());
        }
        let audience = match audience.is_empty() {
            true => cx.text("notices.request.site.restricted"),
            false => audience.join(", ").into(),
        };
        put("fact.audience", audience);
    }
    if let Some(version) = &shown.target_version {
        let label = if file {
            "file.version"
        } else {
            "fact.targetVersion"
        };
        put(label, version.into());
    }
    let due = shown.due_at.as_ref().filter(|_| file);
    if let Some(due) = due.and_then(|due| due.parse::<jiff::Timestamp>().ok()) {
        put("file.due", cx.long(due.as_millisecond()));
    }
    rows
}

fn attachment(file: &Attachment, cx: &App) -> String {
    let name = file.name.as_ref().unwrap_or(&file.id);
    match &file.version {
        Some(version) => {
            let given = [("name", name.into()), ("version", version.into())];
            cx.text_with("notices.request.fact.attachmentVersion", &given)
                .to_string()
        }
        None => name.clone(),
    }
}
/// Whether what an approval rests on is opened from here.
fn holds_materials(request: &Request) -> bool {
    (is(request, FILE) || is(request, APPROVAL)) && request.may_decide
}
fn materials(request: &Request, shown: &Shown, cx: &App) -> Option<Div> {
    if !holds_materials(request) {
        return None;
    }
    let files = shown.attachments.iter().flatten().enumerate();
    let files = files.map(|(at, file)| {
        let id = file.id.clone();
        Button::new(("material", at))
            .outline()
            .small()
            .icon(symbol("attach_file"))
            .label(attachment(file, cx))
            .on_click(move |_, window, cx| open(Route::of(["file", &id]), window, cx))
            .named(format!("material {}", file.id))
            .into_any_element()
    });
    let related = shown.related_request_ids.iter().flatten().enumerate();
    let related = related
        .filter(|_| Workspace::of(cx).has("approvals"))
        .map(|(at, id)| {
            let route = id.clone();
            Button::new(("related", at))
                .outline()
                .small()
                .icon(symbol("approval"))
                .label(cx.text("notices.request.related"))
                .on_click(move |_, window, cx| open(Route::of(["approvals", &route]), window, cx))
                .named(format!("related {id}"))
                .into_any_element()
        });
    let all: Vec<_> = files.chain(related).collect();
    (!all.is_empty()).then(|| {
        column()
            .gap(px(6.))
            .child(quiet(cx.text("notices.request.fact.attachments"), cx))
            .child(row().flex_wrap().gap(px(8.)).children(all))
    })
}

/// A mail as it would leave: only the addresses the server confirmed, each in the line it will be sent in.
fn mail_preview(request: &Request, mail: &Value, cx: &App) -> Div {
    let mut rows: Vec<Fact> = vec![];
    let label = |id: &str| cx.text(&format!("notices.request.mail.{id}"));
    let sender = request.resource.as_ref().map(|it| it.id.clone());
    let sender = sender.or_else(|| mail["mailbox"].as_str().map(str::to_owned));
    if let Some(sender) = sender.filter(|sender| !sender.is_empty()) {
        rows.push((label("from"), sender.into()));
    }
    let shown = request.shown.as_ref();
    let to = shown.and_then(|shown| shown.recipients.clone());
    for (header, addresses) in addressed(&to.unwrap_or_default(), mail) {
        rows.push((label(header), addresses.join(", ").into()));
    }
    let text = |field: &str| {
        let text = mail[field].as_str().filter(|text| !text.trim().is_empty());
        text.map(|text| SharedString::from(text.to_owned()))
    };
    let subject = text("subject").unwrap_or_else(|| label("noSubject"));
    column()
        .child(head("mail", Some(label("preview")), subject, cx))
        .children(facts(rows, cx))
        .child(prose(
            label("body"),
            text("text").unwrap_or_else(|| label("empty")),
            cx,
        ))
}
fn addressed(confirmed: &[String], mail: &Value) -> Vec<(&'static str, Vec<String>)> {
    let plain = |address: &str| address.trim().to_lowercase();
    let mut rest = confirmed.to_vec();
    let mut lines = vec![];
    for header in ["to", "cc", "bcc"] {
        let listed = mail[header].as_array().into_iter().flatten();
        let listed: Vec<_> = listed.filter_map(|it| it.as_str()).map(plain).collect();
        let (here, other): (Vec<_>, Vec<_>) = rest
            .into_iter()
            .partition(|address| listed.contains(&plain(address)));
        rest = other;
        if !here.is_empty() {
            lines.push((header, here));
        }
    }
    if !rest.is_empty() {
        lines.push(("otherRecipients", rest));
    }
    lines
}

/// The acts of a plan, in the order in which they run.
fn plan(request: &Request, cx: &App) -> Option<Div> {
    let acts = &request.plan.as_ref()?.acts;
    let paint = cx.paint();
    let language = cx.language();
    Some(
        column()
            .gap(px(10.))
            .children(acts.iter().enumerate().map(|(at, act)| {
                let does = capability(
                    language,
                    &act.capability,
                    Some(&act.description),
                    Some(&act.input),
                );
                let on = act.target.as_ref().map(|target| {
                    let given = [
                        ("type", (&target.r#type).into()),
                        ("id", (&target.id).into()),
                    ];
                    quiet(cx.text_with("notices.request.plan.on", &given), cx)
                });
                let why = act.why.as_ref().map(|why| {
                    let given = [("why", why.into())];
                    div().child(cx.text_with("notices.request.plan.why", &given))
                });
                let input = serde_json::to_string_pretty(&act.input).unwrap_or_default();
                row()
                    .relative()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(22.))
                            .text_color(paint.on_surface_variant)
                            .child(format!("{}.", at + 1)),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.))
                            .child(div().font_weight(FontWeight::MEDIUM).child(does))
                            .child(quiet(act.capability.clone(), cx))
                            .children(on)
                            .child(
                                div()
                                    .p(px(8.))
                                    .rounded(px(6.))
                                    .bg(paint.surface_container)
                                    .text_size(px(12.))
                                    .children(input.lines().map(|line| {
                                        // Spaces at the start are what shows how it is nested.
                                        let deep = line.len() - line.trim_start().len();
                                        div()
                                            .pl(px(deep as f32 * 6.))
                                            .child(line.trim_start().to_owned())
                                    })),
                            )
                            .children(why),
                    )
                    .named(format!("act {}", act.capability))
            })),
    )
}

/// What changes in the meaning of a word, before and after. The words are the organization's.
pub fn definition_preview(request: &Request, cx: &App) -> Div {
    let label = |id: &str| cx.text(&format!("notices.request.definition.{id}"));
    let Some(input) = &request.input else {
        return missing(label("missing"), cx);
    };
    let paint = cx.paint();
    let value = |value: &Value| -> Div {
        match value {
            Value::String(text) => div().child(text.clone()),
            Value::Array(terms) if !terms.is_empty() => row().flex_wrap().gap(px(6.)).children(
                terms
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|term| crate::notice::note(term.to_owned(), cx)),
            ),
            _ => quiet(label("empty"), cx),
        }
    };
    let fields = DEFINITION_FIELDS.iter();
    let changed = fields.filter(|field| input["before"][**field] != input["after"][**field]);
    let changed = changed.map(|field| {
        let side = |side: &str, ground| {
            column()
                .flex_1()
                .min_w_0()
                .gap(px(4.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(ground)
                .child(quiet(label(side), cx))
                .child(value(&input[side][*field]))
        };
        column()
            .relative()
            .gap(px(6.))
            .child(div().font_weight(FontWeight::MEDIUM).child(label(field)))
            .child(
                row()
                    .items_stretch()
                    .gap(px(10.))
                    .child(side("before", paint.surface_container))
                    .child(side("after", paint.surface_container_high)),
            )
            .named(format!("change {field}"))
    });
    let ends = match request.state.as_str() {
        "approved" => "done",
        "waiting" => "pending",
        _ => "ended",
    };
    let reason = request.message.as_ref();
    column()
        .gap(px(14.))
        .children(reason.map(|reason| prose(label("reason"), reason, cx)))
        .children(changed.collect::<Vec<_>>())
        .children((!request.may_decide).then(|| quiet(label(ends), cx)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn addresses_stand_in_the_line_they_are_sent_in() {
        let confirmed = ["Mara@example.com", "leo@example.com", "eve@example.com"];
        let confirmed = confirmed.map(str::to_owned);
        let mail = json!({ "to": ["mara@example.com "], "cc": ["leo@example.com", "zed@x.com"] });
        let lines = addressed(&confirmed, &mail);
        assert_eq!(lines[0], ("to", vec!["Mara@example.com".to_owned()]));
        assert_eq!(lines[1], ("cc", vec!["leo@example.com".to_owned()]));
        assert_eq!(
            lines[2],
            ("otherRecipients", vec!["eve@example.com".to_owned()])
        );
    }
}

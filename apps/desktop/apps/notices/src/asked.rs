//! What a request asks, in words: its title, what deciding does, and the button that approves it. The page's rules are
//! `modules/identity/client/RequestsPage.tsx`.

use gpui::SharedString;
use ows_api::workspace::request_list::{Decider, Previous, Request};
use ows_ui::{Language, when::Clock};
use serde_json::Value;

/// The capability of a file's approval, and of a request of the Approvals app: both ask before they are decided.
pub const FILE: &str = "drive.approval.decide";
pub const APPROVAL: &str = "approvals.request.decide";
const SEND: &str = "mail.message.send";
const DEFINITION: &str = "knowledge.ontology.submit";

/// What a business definition is made of, in the order it is read.
pub const DEFINITION_FIELDS: [&str; 4] = ["description", "aliases", "states", "watchStates"];

/// Whether approving is what does it, and so nothing runs afterwards.
fn applies(request: &Request) -> bool {
    request.kind == "confirmation" && request.action.as_deref() == Some("applyOnApproval")
}
pub fn is(request: &Request, capability: &str) -> bool {
    request.capability.as_deref() == Some(capability)
}
/// A change of what a word means in the organization.
pub fn definition(request: &Request) -> bool {
    is(request, DEFINITION) && applies(request)
}
/// `create`, `update` or `delete`, where the request holds the event it is about.
pub fn calendar(request: &Request) -> Option<&str> {
    let holds = request
        .shown
        .as_ref()
        .is_some_and(|shown| shown.calendar.is_some());
    let act = request
        .capability
        .as_deref()?
        .strip_prefix("calendar.event.")?;
    (request.kind == "confirmation" && holds && matches!(act, "create" | "update" | "delete"))
        .then_some(act)
}
/// A mail that is sent once it is approved, and that this person decides.
pub fn sends(request: &Request) -> bool {
    request.may_decide && request.kind == "confirmation" && is(request, SEND)
}
/// Whether it is asked once more before it is decided.
pub fn asks_first(request: &Request) -> bool {
    is(request, FILE) || is(request, APPROVAL)
}

/// Words that would be sent, and that a person must have read to approve. `Some(None)` where they are missing: then
/// nothing can be approved.
type Said<'a> = Option<Option<&'a str>>;
/// The answer the person's own agent wrote to a mail.
pub fn reply(request: &Request) -> Said<'_> {
    let agent = request.app.as_ref()?.client.starts_with("agent:");
    let is_reply = request.kind == "confirmation" && is(request, "mail.message.reply") && agent;
    is_reply.then(|| said(request.input.as_ref()))
}
/// The highlights of a meeting that go to those who attended.
pub fn highlights(request: &Request) -> Said<'_> {
    let is_report = request.kind == "confirmation" && is(request, "copilot.meeting.distribute");
    let input = request.input.as_ref();
    let to = input.and_then(|input| input["recipients"].as_array());
    let some = to.is_some_and(|to| !to.is_empty());
    is_report.then(|| said(input).filter(|_| some))
}
fn said(input: Option<&Value>) -> Option<&str> {
    let text = input?["text"].as_str()?;
    (!text.trim().is_empty()).then_some(text)
}
/// Whether what approving would do cannot be shown, so that nobody approves it unseen.
pub fn unseen(request: &Request) -> bool {
    reply(request) == Some(None)
        || highlights(request) == Some(None)
        || (request.input.is_none() && (definition(request) || sends(request)))
}

/// The access that is asked for: `edit`, `comment` or `view`.
fn access(request: &Request) -> &'static str {
    match request.action.as_deref() {
        Some("edit" | "create_child") => "edit",
        Some("comment") => "comment",
        _ => "view",
    }
}
pub fn who(request: &Request) -> &str {
    let app = request.app.as_ref().map(|app| app.name.as_str());
    app.unwrap_or(&request.asker.name)
}

pub fn title(language: Language, request: &Request) -> SharedString {
    let who = who(request);
    let name = request
        .resource
        .as_ref()
        .and_then(|resource| resource.name.as_deref());
    let say = |id: &str| language.text_with(id, &[("who", who.into())]);
    if definition(request)
        && let Some(name) = name
    {
        return language.text_with("notices.request.definition.title", &[("name", name.into())]);
    }
    if is(request, FILE) {
        return say("notices.request.file.title");
    }
    if let Some(action) = calendar(request) {
        let given = [("who", who.into()), ("action", action.into())];
        return language.text_with("notices.request.calendar.title", &given);
    }
    if request.kind == "confirmation" && is(request, SEND) {
        return say("notices.request.mail.title");
    }
    if request.kind == "access" {
        let given = [
            ("who", request.asker.name.as_str().into()),
            ("access", access(request).into()),
            ("named", if name.is_some() { "yes" } else { "no" }.into()),
            ("name", name.unwrap_or_default().into()),
        ];
        return language.text_with("notices.request.title.access", &given);
    }
    say(&format!("notices.request.title.{}", request.kind))
}

/// What the button that approves says: what it does.
pub fn approve(language: Language, request: &Request) -> SharedString {
    if definition(request) {
        return language.text("notices.request.definition.approve");
    }
    if request.kind == "access" {
        let given = [
            ("who", request.asker.name.as_str().into()),
            ("access", access(request).into()),
        ];
        return language.text_with("notices.request.approve.access", &given);
    }
    if is(request, FILE) {
        return language.text("notices.request.file.approve");
    }
    if request.kind == "plan" {
        let acts = request.plan.as_ref().map_or(0, |plan| plan.acts.len());
        return language.text_with("notices.request.approve.plan", &[("count", acts.into())]);
    }
    if let Some(action) = calendar(request) {
        return language.text_with(
            "notices.request.calendar.approve",
            &[("action", action.into())],
        );
    }
    let shown = request.shown.clone().unwrap_or_default();
    let to = shown.recipients.or(shown.guests).unwrap_or_default();
    match to.first() {
        None => language.text("notices.request.approve.once"),
        Some(first) if is(request, SEND) => {
            let given = [("count", to.len().into()), ("recipient", first.into())];
            language.text_with("notices.request.approve.mail", &given)
        }
        Some(_) => {
            let given = [("recipients", to.join(", ").into())];
            language.text_with("notices.request.approve.once.to", &given)
        }
    }
}

/// What happens once it is approved.
pub fn effect(language: Language, request: &Request) -> SharedString {
    if definition(request) {
        language.text("notices.request.definition.effect")
    } else if is(request, FILE) {
        language.text("notices.request.file.effect")
    } else if let Some(action) = calendar(request) {
        language.text_with(
            "notices.request.calendar.effect",
            &[("action", action.into())],
        )
    } else if sends(request) && request.input.is_some() {
        language.text("notices.request.effect.mail")
    } else {
        language.text(&format!("notices.request.effect.{}", request.kind))
    }
}

pub fn state(language: Language, request: &Request) -> SharedString {
    let own = definition(request) && matches!(request.state.as_str(), "approved" | "waiting");
    language.text(&if own {
        format!("notices.request.definition.{}", request.state)
    } else {
        format!("notices.request.state.{}", request.state)
    })
}

/// Who may decide, without a name: the server tells nobody who that is before it is decided.
pub fn decider(language: Language, decider: &Decider) -> SharedString {
    let id = match (decider.kind.as_str(), decider.r#type.as_deref()) {
        ("administrators", _) => "administrators",
        ("person", _) => "person",
        (_, Some("drive.drive")) => "driveManagers",
        (_, Some("identity.serviceaccount")) => "serviceAccount",
        (_, Some("automation.taskowner")) => "taskOwner",
        _ => "managers",
    };
    language.text(&format!("notices.request.decider.{id}"))
}
/// Whether who decides may change without a word of it: the owner of a task is appointed elsewhere.
pub fn moves(request: &Request) -> bool {
    let owned = |decider: &Decider| {
        decider.kind == "managers" && decider.r#type.as_deref() == Some("automation.taskowner")
    };
    request.may_decide && request.state == "waiting" && request.deciders.iter().any(owned)
}

/// When an event is, and by which clock.
pub fn time(clock: &Clock, time: &Previous) -> (SharedString, SharedString) {
    let language = clock.language;
    let plain = || {
        let parts = [&time.start, &time.end].map(String::as_str);
        let zone = time.time_zone.clone().unwrap_or_default();
        (parts.join(" \u{2013} ").into(), zone.into())
    };
    match time.kind.as_str() {
        "allDay" => {
            let days = [&time.start, &time.end].map(|day| day.parse::<jiff::civil::Date>());
            let [Ok(first), Ok(after)] = days else {
                return plain();
            };
            let last = after.yesterday().unwrap_or(after).max(first);
            (
                clock.dates(first, last).into(),
                language.text("notices.request.calendar.allDay"),
            )
        }
        "instant" => {
            let at = [&time.start, &time.end].map(|at| at.parse::<jiff::Timestamp>());
            let [Ok(start), Ok(end)] = at else {
                return plain();
            };
            let zone = clock.zone.iana_name().unwrap_or("UTC").to_owned();
            let span = clock.span(start.as_millisecond(), end.as_millisecond());
            (span.into(), zone.into())
        }
        kind => {
            // The clock on the wall, wherever it hangs: it is read as it is written.
            let at = [&time.start, &time.end].map(|at| {
                let wall = at.parse::<jiff::civil::DateTime>().ok()?;
                let wall = wall.to_zoned_datetime(jiff::tz::TimeZone::UTC).ok()?;
                Some(wall.timestamp().as_millisecond())
            });
            let [Some(start), Some(end)] = at else {
                return plain();
            };
            let wall = Clock {
                zone: jiff::tz::TimeZone::UTC,
                ..clock.clone()
            };
            let zone = if kind == "floating" {
                language.text("notices.request.calendar.floating")
            } else {
                time.time_zone
                    .clone()
                    .unwrap_or_else(|| "UTC".into())
                    .into()
            };
            (wall.span(start, end).into(), zone)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ows_api::workspace::request_list::{App, Asker, Calendar, Resource, Shown};
    use serde_json::json;

    fn learn() {
        ows_ui::texts::add(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
        );
    }
    fn asked(kind: &str, capability: &str) -> Request {
        Request {
            kind: kind.into(),
            capability: (!capability.is_empty()).then(|| capability.into()),
            state: "waiting".into(),
            may_decide: true,
            asker: Asker {
                name: "Grace Hopper".into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
    fn said(request: &Request) -> [String; 3] {
        let language = Language::English;
        [title, approve, effect].map(|say| say(language, request).to_string())
    }

    #[test]
    fn access_to_a_file() {
        learn();
        let request = Request {
            action: Some("comment".into()),
            resource: Some(Resource {
                name: Some("Budget".into()),
                ..Default::default()
            }),
            ..asked("access", "")
        };
        assert_eq!(
            said(&request),
            [
                "Grace Hopper asks to comment on Budget",
                "Let Grace Hopper comment",
                "Approving shares the file with them at this access."
            ]
        );
    }

    #[test]
    fn a_mail_names_whom_it_goes_to() {
        learn();
        let mut request = Request {
            app: Some(App {
                name: "Sales assistant".into(),
                ..Default::default()
            }),
            shown: Some(Shown {
                recipients: Some(vec!["mara@example.com".into()]),
                ..Default::default()
            }),
            ..asked("confirmation", SEND)
        };
        assert!(unseen(&request), "a mail that is not shown is not approved");
        request.input = Some(json!({ "subject": "Hello" }));
        assert!(!unseen(&request));
        let [title, approve, effect] = said(&request);
        assert_eq!(title, "Review the email from Sales assistant");
        assert_eq!(approve, "Approve sending to mara@example.com");
        assert!(effect.starts_with("Approval sends the email"));
    }

    #[test]
    fn an_event_says_what_becomes_of_it() {
        learn();
        let mut request = Request {
            shown: Some(Shown {
                calendar: Some(Calendar::default()),
                ..Default::default()
            }),
            ..asked("confirmation", "calendar.event.delete")
        };
        let [title, approve, _] = said(&request);
        assert_eq!(title, "Grace Hopper wants to cancel an event");
        assert_eq!(approve, "Approve cancellation");
        // Without the event it is an act like any other.
        request.shown = None;
        assert_eq!(said(&request)[1], "Allow this once");
    }

    #[test]
    fn a_time_is_read_by_its_own_clock() {
        learn();
        let mut clock = Clock::new(Language::English);
        clock.place("Asia/Tokyo");
        clock.fixed = Some("2026-12-24T00:00:00Z".parse().expect("a time"));
        let say = |kind: &str, start: &str, end: &str, zone: Option<&str>| {
            let when = Previous {
                kind: kind.into(),
                start: start.into(),
                end: end.into(),
                time_zone: zone.map(str::to_owned),
            };
            let (time, zone) = time(&clock, &when);
            format!("{time} | {zone}")
        };
        let hour = ("2026-12-28T01:00:00Z", "2026-12-28T02:00:00Z");
        assert!(say("instant", hour.0, hour.1, None).ends_with("| Asia/Tokyo"));
        assert!(say("instant", hour.0, hour.1, None).contains("10:00"));
        let wall = ("2026-12-28T09:30", "2026-12-28T10:00");
        let zoned = say("zoned", wall.0, wall.1, Some("Europe/Paris"));
        assert!(
            zoned.contains("9:30") && zoned.ends_with("Europe/Paris"),
            "{zoned}"
        );
        let day = say("allDay", "2026-12-28", "2026-12-29", None);
        assert!(
            day.contains("28") && !day.contains("29") && day.ends_with("All day"),
            "{day}"
        );
        assert_eq!(
            say("instant", "soon", "later", None),
            "soon \u{2013} later | "
        );
    }

    #[test]
    fn an_agents_reply_is_read_before_it_is_approved() {
        let mut request = Request {
            app: Some(App {
                client: "agent:a1".into(),
                ..Default::default()
            }),
            input: Some(json!({ "text": " " })),
            ..asked("confirmation", "mail.message.reply")
        };
        assert_eq!(reply(&request), Some(None));
        assert!(unseen(&request));
        request.input = Some(json!({ "text": "Yes." }));
        assert_eq!(reply(&request), Some(Some("Yes.")));
        request.app = None;
        assert_eq!(reply(&request), None);
    }
}

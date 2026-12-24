//! What a flow, a step, an event and an input are called. The words are the page's own, taken from its catalogs when
//! the client is built; what they do not name, such as an outside service's operation, keeps the name the server gives.

use crate::model::{
    condition::{Condition, Join, Operator, Row, Rules, rules},
    expression::{Part, Piece, Reference, pieces},
    schedule::{Length, Start, event},
    tree::{Filter, Kind, Node},
};
use gpui::{App, SharedString};
use ows_ui::{Language, Words};
use serde_json::Value;
use std::sync::Once;

/// The names of capabilities, events and inputs, which only a flow that is drawn needs: thousands of words.
pub fn learn_names() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        ows_ui::texts::add(
            include_str!(concat!(env!("OUT_DIR"), "/names.en.json")),
            include_str!(concat!(env!("OUT_DIR"), "/names.zh-CN.json")),
        );
    });
}

/// `sheetRead` and `sheet.read` as words.
fn spaced(text: &str) -> String {
    let mut out = String::new();
    let mut small = false;
    for letter in text.chars() {
        if matches!(letter, '.' | '_' | '-') {
            out.push(' ');
        } else {
            if small && letter.is_ascii_uppercase() {
                out.push(' ');
            }
            out.push(letter);
        }
        small = letter.is_ascii_lowercase() || letter.is_ascii_digit();
    }
    out
}

fn first_upper(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + letters.as_str()
    })
}

pub fn id_of(function: &str) -> &str {
    function.split(':').next().unwrap_or(function)
}

pub fn module(id: &str, cx: &App) -> SharedString {
    let module = id.split('.').next().unwrap_or(id);
    cx.language()
        .text_if(&format!("flows.module.{module}"))
        .unwrap_or_else(|| first_upper(module).into())
}

/// The steps with a name of their own; the others have their capability's.
pub fn step(function: &str, cx: &App) -> SharedString {
    let id = id_of(function);
    let own = match id {
        "chat.flowmessage.send" => "flows.chatMessage.send",
        "automation.decision.ask" => "flows.step.ask",
        "automation.time.until" => "flows.step.waitUntil",
        "automation.table.find" => "flows.step.findRecords",
        "office.range.append" => "flows.step.addRecord",
        "automation.agent.send" => "flows.step.sendToAgent",
        "copilot.agent.step" => "flows.step.askMyAgent",
        _ => "",
    };
    if !own.is_empty() {
        return cx.text(own);
    }
    let language = cx.language();
    if let Some(step) = id.strip_prefix("automation.ai.") {
        return cx.text(&format!("flows.ai.{step}"));
    }
    language
        .text_if(&format!("flows.capability.{id}"))
        .unwrap_or_else(|| {
            let parts: Vec<_> = id.split('.').collect();
            let verb = parts.last().copied().unwrap_or_default();
            let noun = parts[1.min(parts.len())..parts.len().saturating_sub(1)].join(" ");
            format!("{} {}", first_upper(&spaced(verb)), spaced(&noun))
                .trim()
                .to_owned()
                .into()
        })
}

/// The name of an event that has one in the person's language.
fn event_named(kind: &str, cx: &App) -> Option<SharedString> {
    match kind {
        "chat.message.created" => Some(cx.text("flows.chat.receives")),
        "identity.platform.ownmention.received" => Some(cx.text("flows.chat.ownMention")),
        _ => cx.language().text_if(&format!("flows.event.{kind}")),
    }
}
/// What an event says of itself, and what of that is for whoever knows the server. Events describe themselves in
/// English only: where the name says in another language what happens, a sentence in that language stands for it.
pub fn event_details(
    kind: &str,
    description: &str,
    cx: &App,
) -> (SharedString, Option<SharedString>) {
    let description = SharedString::from(description.to_owned());
    if cx.language() == Language::English || event_named(kind, cx).is_none() {
        return (description, None);
    }
    (cx.text("flows.panel.eventSummary"), Some(description))
}
pub fn of_event(kind: &str, description: Option<&str>, cx: &App) -> SharedString {
    event_named(kind, cx).unwrap_or_else(|| match description {
        Some(description) if description != kind && !description.is_empty() => description
            .split(". ")
            .next()
            .unwrap_or(description)
            .to_owned()
            .into(),
        _ => spaced(kind).into(),
    })
}

pub fn description(id: &str, english: &str, cx: &App) -> SharedString {
    cx.language()
        .text_if(&format!("flows.actionDescription.{id}"))
        .unwrap_or_else(|| english.to_owned().into())
}

/// Whether a sentence speaks of capabilities by their ids, which is no help to a person.
fn is_technical(text: &str) -> bool {
    text.split(|letter: char| {
        letter.is_whitespace() || matches!(letter, ',' | ';' | '(' | ')' | '"')
    })
    .any(|word| word.trim_end_matches('.').matches('.').count() >= 2)
}

/// What a step does, in one line.
pub fn hint(id: &str, english: &str, effect: &str, cx: &App) -> SharedString {
    if let Some(step) = id.strip_prefix("automation.ai.") {
        return cx.text(&format!("flows.ai.{step}Line"));
    }
    if let Some(line) = cx.language().text_if(&format!("flows.actionHint.{id}")) {
        return line;
    }
    let whole = description(id, english, cx);
    let end = whole
        .find('\u{3002}')
        .map(|at| at + '\u{3002}'.len_utf8())
        .or_else(|| whole.find(". ").map(|at| at + 1))
        .unwrap_or(whole.len());
    if is_technical(&whole[..end]) || whole == id {
        return cx.text(&format!("flows.add.effect.{effect}"));
    }
    whole[..end].to_owned().into()
}

/// Why a step cannot be used here.
pub fn unavailable(state: &str, reason: Option<&str>, cx: &App) -> SharedString {
    match reason {
        Some(reason) if cx.language() == Language::English && !is_technical(reason) => {
            reason.to_owned().into()
        }
        _ => cx.text(&format!("flows.add.{state}")),
    }
}

/// The words of an input by its path, `chat.message.send.text`: `label`, `hint`, `itemHint` or `option.<value>`. An
/// input of an outside service or of the person's own has no path and keeps its own words.
pub fn of_input(path: Option<&str>, part: &str, own: &str, cx: &App) -> SharedString {
    let Some(path) = path else {
        return own.to_owned().into();
    };
    let language = cx.language();
    language
        .text_if(&format!("flows.actionInput.{path}.{part}"))
        .or_else(|| match part {
            "label" => language.text_if(&format!("flows.actionInput.label.{own}")),
            _ if part.starts_with("option.") => {
                language.text_if(&format!("flows.actionInput.{part}"))
            }
            _ => None,
        })
        .unwrap_or_else(|| own.to_owned().into())
}

pub fn label(path: Option<&str>, key: &str, cx: &App) -> SharedString {
    let name = of_input(path, "label", key, cx);
    if path.is_none() || name != key {
        return name;
    }
    let words: Vec<_> = spaced(key)
        .split(' ')
        .map(|word| match word.to_ascii_lowercase().as_str() {
            "id" => "ID".to_owned(),
            "ids" => "IDs".to_owned(),
            _ => word.to_owned(),
        })
        .collect();
    first_upper(&words.join(" ")).into()
}

pub fn option(path: Option<&str>, option: &Value, cx: &App) -> SharedString {
    let own = match option {
        Value::Null => return cx.text("flows.panel.resetValue"),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    if path.is_some_and(|path| path.ends_with(".fields.entry.type"))
        && matches!(own.as_str(), "string" | "number" | "boolean" | "date")
    {
        return cx.text(&format!("flows.type.{own}"));
    }
    of_input(path, &format!("option.{own}"), &own, cx)
}

/// A variable's chip: "Extract › amount".
pub fn chip(reference: &Reference, cx: &App) -> SharedString {
    let words = |part: &Part| match part {
        Part::Name(name) => name.clone(),
        Part::At(at) => at.to_string(),
    };
    let path = &reference.path;
    match reference.variable.as_str() {
        "context" => {
            if let [step, Part::Name(field)] = &path[..]
                && field == "text"
            {
                return cx.text_with("flows.chip.stepText", &[("step", words(step).into())]);
            }
            path.iter()
                .map(words)
                .collect::<Vec<_>>()
                .join(" \u{203a} ")
        }
        "workflow" if path.first() == Some(&Part::from("input")) => {
            let rest = path[1..]
                .iter()
                .filter(|part| **part != Part::At(0) && **part != Part::from("data"));
            let start = cx.text("flows.chip.starter").to_string();
            std::iter::once(start)
                .chain(rest.map(words))
                .collect::<Vec<_>>()
                .join(" \u{203a} ")
        }
        variable => std::iter::once(variable.to_owned())
            .chain(path.iter().map(words))
            .collect::<Vec<_>>()
            .join(" \u{203a} "),
    }
    .into()
}

/// The choices a schema allows, with nothing as one of them where it does.
pub fn choices(schema: &Value) -> Option<Vec<Value>> {
    if let Some(choices) = schema["enum"].as_array() {
        return Some(choices.clone());
    }
    if let Some(only) = schema.get("const") {
        return Some(vec![only.clone()]);
    }
    let variants = schema["anyOf"].as_array().or(schema["oneOf"].as_array())?;
    if variants.len() != 2 || !variants.iter().any(|variant| variant["type"] == "null") {
        return None;
    }
    let mut choices = variants
        .iter()
        .find_map(|variant| variant["enum"].as_array())?
        .clone();
    choices.push(Value::Null);
    Some(choices)
}

/// A value on one line of a card.
pub fn value(value: &Value, path: Option<&str>, schema: &Value, cx: &App) -> String {
    if path.is_some() && choices(schema).is_some_and(|choices| choices.contains(value)) {
        return option(path, value, cx).into();
    }
    if let Some(pieces) = pieces(value) {
        return pieces
            .iter()
            .map(|piece| match piece {
                Piece::Words(words) => words.clone(),
                Piece::Variable(reference) => format!("[{}]", chip(reference, cx)),
            })
            .collect();
    }
    match value {
        Value::Null => String::new(),
        Value::Bool(yes) => cx
            .text(if *yes {
                "flows.panel.yes"
            } else {
                "flows.panel.no"
            })
            .into(),
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| self::value(item, path, &schema["items"], cx))
            .collect::<Vec<_>>()
            .join(", "),
        Value::Object(fields) => fields
            .iter()
            .map(|(key, value)| {
                let inner = path.map(|path| format!("{path}.{key}"));
                let field = &schema["properties"][key];
                let known = inner.as_deref().filter(|_| field.is_object());
                let line = self::value(value, known, field, cx);
                let name = of_input(known, "label", key, cx).to_string();
                cx.text_with(
                    "flows.panel.inputSummary",
                    &[("label", name.into()), ("value", line.into())],
                )
                .to_string()
            })
            .collect::<Vec<_>>()
            .join(", "),
        other => other.to_string(),
    }
}

/// "1 day 2 hours".
pub fn length(value: &Value, cx: &App) -> String {
    let Some(length) = Length::of(value) else {
        return value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned);
    };
    let seconds = length.seconds.round() as i64;
    let parts = [
        ("flows.duration.days", length.days),
        ("flows.duration.hours", seconds / 3600),
        ("flows.duration.minutes", seconds % 3600 / 60),
        ("flows.duration.seconds", seconds % 60),
    ];
    let said: Vec<_> = parts
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(id, count)| cx.text_with(id, &[("count", (*count).into())]).to_string())
        .collect();
    if said.is_empty() {
        cx.text_with("flows.duration.seconds", &[("count", 0i64.into())])
            .into()
    } else {
        said.join(" ")
    }
}

/// When a flow on a schedule starts, and in which zone.
pub fn schedule(definition: &Value, cx: &App) -> String {
    let schedule = &definition["schedule"];
    let every = |id: &str, value: &Value| {
        cx.text_with(id, &[("duration", length(value, cx).into())])
            .to_string()
    };
    let rule = if let Some(value) = schedule.get("every") {
        every("flows.starter.every", value)
    } else if let Some(value) = schedule.get("after") {
        every("flows.starter.after", value)
    } else {
        cron(definition, cx)
    };
    let zone = definition
        .pointer("/document/metadata/schedule/timeZone")
        .and_then(Value::as_str)
        .map_or_else(
            || cx.text("flows.starter.scheduleOwnZone").to_string(),
            str::to_owned,
        );
    format!("{rule} \u{b7} {zone}")
}

/// A cron expression in words where the form has words for it.
fn cron(definition: &Value, cx: &App) -> String {
    use crate::model::schedule::{Repeat, Timing};
    let timing = Timing::of(definition);
    let time = format!("{:02}:{:02}", timing.hour, timing.minute);
    let mode = cx.text(timing.repeat.label()).to_string();
    match timing.repeat {
        Repeat::Daily | Repeat::Weekdays => format!("{mode}, {time}"),
        Repeat::Weekly => {
            let day = cx.text(&format!("flows.schedule.day.{}", timing.weekday));
            format!("{mode}, {day}, {time}")
        }
        Repeat::Monthly => format!("{mode}, {}, {time}", timing.day),
        _ => timing.cron,
    }
}

/// What starts a flow, in a line.
pub fn starter(definition: &Value, description: Option<&str>, cx: &App) -> String {
    let start = Start::of(definition);
    let label = cx.text(start.label()).to_string();
    match start {
        Start::Timed => format!("{label} \u{b7} {}", schedule(definition, cx)),
        Start::Event => event(definition)
            .filter(|kind| !kind.is_empty())
            .map_or(label, |kind| of_event(kind, description, cx).into()),
        _ => label,
    }
}

pub fn comparison(condition: &Condition, cx: &App) -> String {
    let open = || cx.text("flows.condition.incomplete").to_string();
    let Some(left) = condition.left.as_ref().filter(|_| !condition.missing) else {
        return open();
    };
    let field = match left.variable.as_str() {
        "item" if left.path.is_empty() => cx.text("flows.panel.wholeItem"),
        "item" => chip(
            &Reference {
                variable: "context".into(),
                path: left.path.clone(),
            },
            cx,
        ),
        _ => chip(left, cx),
    };
    let sign = match condition.operator {
        Operator::Is => "=",
        Operator::IsNot => "\u{2260}",
        Operator::AtLeast => "\u{2265}",
        Operator::AtMost => "\u{2264}",
        Operator::More => ">",
        Operator::Less => "<",
        Operator::Contains => &cx.text("flows.operator.contains"),
        Operator::Empty => return format!("{field} {}", cx.text("flows.operator.empty")),
    };
    let right = match condition.right.as_str() {
        text if condition.quoted => format!("\u{201c}{text}\u{201d}"),
        "true" => cx.text("flows.panel.yes").into(),
        "false" => cx.text("flows.panel.no").into(),
        text => text.to_owned(),
    };
    format!("{field} {sign} {right}")
}

fn group(rules: &Rules, cx: &App) -> String {
    let join = cx.text(match rules.join {
        Join::All => "flows.condition.and",
        Join::Any => "flows.condition.or",
    });
    rules
        .rows
        .iter()
        .map(|row| match row {
            Row::One(condition) => comparison(condition, cx),
            Row::Group(rules) => format!("({})", group(rules, cx)),
        })
        .collect::<Vec<_>>()
        .join(&format!(" {join} "))
}

/// A condition in words, or the expression it is.
pub fn condition(when: &str, cx: &App) -> String {
    match rules(when) {
        Some(rules) if rules.always => cx.text("flows.condition.always").into(),
        Some(rules) => group(&rules, cx),
        None => crate::model::expression::body(when).to_owned(),
    }
}

/// A Material Symbol for a capability or an event, by what it belongs to.
pub fn icon(id: &str) -> &'static str {
    let mut parts = id.split('.');
    let (module, noun) = (parts.next(), parts.next().unwrap_or_default());
    match module.unwrap_or_default() {
        "automation" => match noun {
            "ai" => "wand_stars",
            "decision" | "announcement" => "back_hand",
            "time" => "schedule",
            "connection" | "connector" => "hub",
            "datanode" | "datasync" | "dataconnection" => "database",
            "table" => "table",
            "agent" => "smart_toy",
            _ => "account_tree",
        },
        "copilot" | "agent" | "agents" => "smart_toy",
        "chat" => "chat",
        "mail" | "outbound" => "mail",
        "calendar" => "calendar_month",
        "contacts" => "contacts",
        "todos" => "task_alt",
        "drive" | "files" | "nextcloud" => "folder",
        "office" => match noun {
            "sheet" | "range" | "base" => "table",
            "slide" | "presentation" => "slideshow",
            "board" => "dashboard",
            _ => "description",
        },
        "meet" | "rtc" | "recording" | "minutes" => "videocam",
        "transcription" | "translation" | "localization" => "language",
        "projects" => "assignment",
        "approvals" | "decisions" => "approval",
        "sites" => "web",
        "forms" => "list_alt",
        "knowledge" => "menu_book",
        "models" => "wand_stars",
        "notifications" => "notifications",
        "organization" | "identity" => "group",
        "workspace" | "admin" | "authorization" | "region" | "security" => "settings",
        "media" => "image",
        _ => "bolt",
    }
}

pub fn starter_icon(definition: &Value) -> &'static str {
    match Start::of(definition) {
        Start::Agent => "smart_toy",
        Start::Webhook => "webhook",
        Start::Timed => "schedule",
        Start::Event => event(definition)
            .filter(|kind| !kind.is_empty())
            .map_or("notifications", icon),
        Start::ByHand => "play_arrow",
    }
}

pub fn node_icon(node: &Node) -> &'static str {
    match &node.kind {
        Kind::Call(function) => icon(id_of(function)),
        Kind::Branch(..) => "call_split",
        Kind::Loop(_) | Kind::Group(_) => "repeat",
        Kind::Wait => "schedule",
        Kind::Listen(_) => "notifications",
        Kind::Try(..) => "shield",
        Kind::Set if Filter::of(&node.task).is_some() => "filter_list",
        Kind::Set => "data_object",
        Kind::Raise | Kind::Unknown(_) => "error",
    }
}

pub fn node_title(node: &Node, cx: &App) -> SharedString {
    cx.text(match &node.kind {
        Kind::Call(function) => return step(function, cx),
        Kind::Group(_) => return node.name.clone().into(),
        Kind::Unknown(what) => {
            return cx.text_with("flows.chart.unknown", &[("kind", (*what).into())]);
        }
        Kind::Branch(..) => "flows.step.checkIf",
        Kind::Loop(_) => "flows.step.forEach",
        Kind::Wait => "flows.step.wait",
        Kind::Listen(_) => "flows.step.listen",
        Kind::Try(..) => "flows.step.try",
        Kind::Set if Filter::of(&node.task).is_some() => "flows.step.filter",
        Kind::Set => "flows.step.set",
        Kind::Raise => "flows.step.raise",
    })
}

/// The icons of a flow: what starts it, and its steps in their order.
pub fn marks(definition: &Value) -> Vec<&'static str> {
    let nodes = crate::model::tree::read(definition);
    let mut marks = vec![starter_icon(definition)];
    marks.extend(crate::model::tree::walk(&nodes).into_iter().map(node_icon));
    marks
}

/// What a failed step means for the person, by its code.
pub fn failure(code: &str, detail: Option<&str>, actor: &str, cx: &App) -> SharedString {
    match detail {
        Some("skill_off") => return cx.text("flows.skills.reselect"),
        Some("skills_unavailable") => return cx.text("flows.skills.remove"),
        _ => {}
    }
    let id = format!("flows.hint.{code}");
    let id = if cx.language().text_if(&id).is_some() {
        id
    } else {
        "flows.hint.other".to_owned()
    };
    cx.text_with(&id, &[("name", actor.into())])
}

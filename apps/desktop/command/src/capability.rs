//! Every capability offered to the command line is a command, made from the catalog the server answers with:
//! `drive folder create --name Plans` is `drive.folder.create` with `{ "name": "Plans" }`, its flags read by the
//! capability's input schema. A new module's capabilities are commands as soon as the server has them.

use crate::{
    approval::{Approval, perform},
    arguments::Arguments,
    outcome::{Outcome, Trouble, code},
    pad,
    session::{
        Session,
        send::{call, capability},
    },
    terminal::{Terminal, uuid},
    usage,
    value::{self, shown, text},
};
use serde_json::{Map, Value, json};
use std::fs;
use url::form_urlencoded::byte_serialize;

pub enum Choice<'a> {
    All,
    One(&'a str),
    Prefix(&'a str),
}

/// The capabilities the caller has. Those no command is made of stay in it, so that a call of one is refused with why.
pub fn catalog(terminal: &Terminal, session: &mut Session, choice: Choice) -> Outcome<Vec<Value>> {
    let chosen = |by: &str, what: &str| {
        format!(
            "/workspace-api/capabilities?{by}={}",
            byte_serialize(what.as_bytes()).collect::<String>()
        )
    };
    let path = match choice {
        Choice::All => "/workspace-api/capabilities".to_owned(),
        Choice::One(id) => chosen("ids", id),
        Choice::Prefix(prefix) => chosen("prefix", prefix),
    };
    // It is large, and nothing here unpacks an answer.
    let answer = call(
        terminal,
        session,
        &path,
        None,
        &[("Accept-Encoding", "identity")],
    )?;
    if !answer.ok() {
        return Err(Trouble::refused("The catalog", answer.status, &answer.body));
    }
    let Value::Array(entries) = answer.body else {
        return Err(Trouble::failed("The server's catalog is no list."));
    };
    Ok(entries
        .into_iter()
        .filter(|entry| over(entry, "http"))
        .collect())
}
fn over(entry: &Value, channel: &str) -> bool {
    entry["channels"]
        .as_array()
        .is_some_and(|channels| channels.iter().any(|each| each == channel))
}
pub fn offered(entry: &Value) -> bool {
    over(entry, "cli")
}

/// Whether a word can be a capability's id. The server refuses the question about one that cannot.
pub fn named(id: &str) -> bool {
    let mut parts = id.split('.');
    id.contains('.')
        && parts.all(|part| {
            part.starts_with(|letter: char| letter.is_ascii_lowercase())
                && part.chars().all(|letter| letter.is_ascii_alphanumeric())
        })
}

/// A key of its own for a change, so that one whose answer was lost can be sent again without doing it twice.
pub fn own_key(entry: &Value) -> Option<String> {
    (entry["kind"] == "command" && entry["oneTimeResult"] != true)
        .then(|| format!("cli-{}", uuid()))
}

pub fn run(
    terminal: &Terminal,
    session: &mut Session,
    id: &str,
    input: &Value,
    key: Option<&str>,
    command: bool,
) -> Outcome<Value> {
    let headers: Vec<_> = key
        .map(|key| ("Idempotency-Key", key))
        .into_iter()
        .collect();
    let answer = call(terminal, session, &capability(id), Some(input), &headers).map_err(|trouble| {
        // A change that got no answer may have been done: say so, and how to find out without doing it twice.
        if trouble.code != code::UNAVAILABLE || !command {
            return trouble;
        }
        let hint = key.map_or_else(
            || "Read back what it was to change before running it again.".to_owned(),
            |key| format!("Run the same command again with --key {key}: if it took effect, the answer is its result and nothing is done twice."),
        );
        let said = format!("{id} got no answer, so whether it took effect is unknown.");
        let why = trouble.message.strip_prefix("unavailable: ").unwrap_or(&trouble.message);
        Trouble::unavailable(format!("{said} {why}"), said.clone(), hint)
    })?;
    if answer.ok() {
        Ok(answer.body)
    } else {
        Err(Trouble::refused(id, answer.status, &answer.body))
    }
}

/// Follows a task until it ends.
pub fn follow(terminal: &Terminal, session: &mut Session, id: &str) -> Outcome<Value> {
    loop {
        let task = run(
            terminal,
            session,
            "workspace.task.get",
            &json!({ "id": id }),
            None,
            false,
        )?;
        if matches!(text(&task["state"]), "done" | "failed" | "cancelled") {
            return Ok(task);
        }
        terminal.sleep(1000);
    }
}

fn spoken(id: &str) -> String {
    id.replace('.', " ")
}
fn id(entry: &Value) -> &str {
    text(&entry["id"])
}

/// A capability called by its command.
pub fn command(
    terminal: &Terminal,
    session: &mut Session,
    words: Vec<String>,
    args: Arguments,
    json: bool,
) -> Outcome<u8> {
    // Later words may be somebody's data, which has no place in an address.
    let catalog = catalog(
        terminal,
        session,
        Choice::Prefix(&words[..words.len().min(2)].join(".")),
    )?;
    // The longest run of words that names one.
    let found = (2..=words.len()).rev().find_map(|length| {
        let name = words[..length].join(".");
        catalog
            .iter()
            .find(|entry| id(entry) == name)
            .map(|entry| (entry, length))
    });
    let Some((entry, used)) = found else {
        return unknown(terminal, &catalog, &words, &args);
    };
    let mut args = Arguments::new(words[used..].iter().cloned().chain(args.rest()).collect());
    if args.wants_help() {
        if !offered(entry) {
            let why = entry["leftOut"]["cli"].as_str().map_or_else(
                || format!("{} is not offered over cli.", id(entry)),
                str::to_owned,
            );
            return Err(Trouble::refused(
                id(entry),
                400,
                &json!({ "code": "unsupported", "message": why }),
            ));
        }
        describe(terminal, entry);
        return Ok(code::OK);
    }
    let command = entry["kind"] == "command";
    let key = args.value("--key")?.or_else(|| own_key(entry));
    let as_table = args.flag("--table");
    let all = pages(entry) && args.flag("--all");
    let waiting = args.waiting()?;
    let input = input(terminal, entry, args)?;
    let mut answer = if command {
        perform(
            terminal,
            session,
            id(entry),
            &input,
            key.as_deref(),
            &Approval::of(terminal, &waiting, json),
        )?
    } else if all {
        every_page(terminal, session, id(entry), input)?
    } else {
        run(terminal, session, id(entry), &input, key.as_deref(), false)?
    };
    let mut ended = code::OK;
    if waiting.given
        && entry["execution"] == "task"
        && !answer["id"].is_null()
        && !answer["state"].is_null()
    {
        answer = follow(terminal, session, &shown(&answer["id"]))?;
        if answer["state"] != "done" {
            ended = code::TASK_FAILED;
        }
    }
    if as_table {
        table(terminal, &answer);
    } else {
        terminal.print(&answer);
    }
    Ok(ended)
}

/// No capability has that name: the ones that begin with it, where help is asked for, or else those of its module.
fn unknown(
    terminal: &Terminal,
    catalog: &[Value],
    words: &[String],
    args: &Arguments,
) -> Outcome<u8> {
    let beginning = |prefix: String| {
        catalog
            .iter()
            .filter(move |entry| offered(entry) && id(entry).starts_with(&prefix))
    };
    let said = words.join(" ");
    let matching: Vec<_> = beginning(format!("{}.", words.join("."))).collect();
    if args.wants_help() && !matching.is_empty() {
        terminal.out(&format!("Commands of {said}:"));
        let width = matching
            .iter()
            .map(|entry| id(entry).len())
            .max()
            .unwrap_or(0)
            .max(24);
        for entry in matching {
            let summary = text(&entry["description"])
                .lines()
                .next()
                .unwrap_or_default();
            terminal.out(&format!("  {}  {summary}", pad(&spoken(id(entry)), width)));
        }
        terminal.out("");
        terminal.out("Run \"ows <command> --help\" for options.");
        return Ok(code::OK);
    }
    let near: Vec<_> = beginning(format!("{}.", words[0]))
        .map(|entry| format!("  {}", spoken(id(entry))))
        .collect();
    let help = if near.is_empty() {
        usage().to_owned()
    } else {
        format!("The commands of {}:\n{}", words[0], near.join("\n"))
    };
    Err(Trouble::usage(format!(
        "{said} is not a command.\n\n{help}"
    )))
}

/// The types a field's schema names, one or several.
fn types(schema: &Value) -> Vec<&str> {
    match &schema["type"] {
        Value::Array(types) => types.iter().map(text).collect(),
        Value::String(one) => vec![one],
        _ => vec![],
    }
}

/// One flag's text as the value the field's schema asks for.
fn convert(name: &str, given: &str, schema: &Value) -> Outcome<Value> {
    let kinds = types(schema);
    let is = |kind: &str| kinds.contains(&kind);
    if is("null") && given == "null" {
        return Ok(Value::Null);
    }
    if is("integer") || is("number") {
        let number = value::number(given).filter(|number| is("number") || number.fract() == 0.0);
        return number
            .map(value::numeral)
            .ok_or_else(|| Trouble::usage(format!("--{name} takes a number, not {given}.")));
    }
    if is("boolean") {
        return given
            .parse()
            .map(Value::Bool)
            .map_err(|_| Trouble::usage(format!("--{name} is true or false, not {given}.")));
    }
    if is("object") || (is("array") && given.trim().starts_with('[')) {
        return value::parse(given.as_bytes())
            .ok_or_else(|| Trouble::usage(format!("--{name} takes JSON.")));
    }
    let numbers = schema["enum"]
        .as_array()
        .is_some_and(|choices| !choices.is_empty() && choices.iter().all(Value::is_number));
    Ok(value::number(given)
        .filter(|_| numbers)
        .map_or_else(|| json!(given), value::numeral))
}

fn camel(name: &str) -> String {
    let mut parts = name.split('-');
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |mut made, part| {
        match part.chars().next() {
            Some(letter) if letter.is_ascii_lowercase() || letter.is_ascii_digit() => {
                made.push(letter.to_ascii_uppercase())
            }
            Some(letter) => made.extend(['-', letter]),
            None => made.push('-'),
        }
        made.push_str(part.get(1..).unwrap_or_default());
        made
    })
}
fn kebab(name: &str) -> String {
    name.chars().fold(String::new(), |mut made, letter| {
        if letter.is_ascii_uppercase() {
            made.push('-');
        }
        made.push(letter.to_ascii_lowercase());
        made
    })
}

/// Reads a capability's input from the words and flags after its name, by its input schema.
fn input(terminal: &Terminal, entry: &Value, mut args: Arguments) -> Outcome<Value> {
    let none = Map::new();
    let properties = entry["input"]["properties"].as_object().unwrap_or(&none);
    let knows = |name: &str| properties.contains_key(name);
    let mut input = Map::new();

    let (data, file) = (args.value("--data")?, args.value("--input")?);
    let given = match (data, file) {
        (Some(data), _) => Some(data),
        (None, Some(dash)) if dash == "-" => Some(terminal.stdin()),
        (None, Some(file)) => Some(
            fs::read_to_string(&file)
                .map_err(|_| Trouble::usage(format!("{file} cannot be read.")))?,
        ),
        (None, None) => None,
    };
    if let Some(given) = given {
        match value::parse(given.as_bytes()) {
            Some(Value::Object(fields)) => input = fields,
            Some(_) => return Err(Trouble::usage("The input is a JSON object.")),
            None => return Err(Trouble::usage(crate::NOT_JSON)),
        }
    }

    let mut words = vec![];
    while let Some(word) = args.next() {
        let Some(flag) = word.strip_prefix("--") else {
            words.push(word);
            continue;
        };
        let (mut name, mut value) = flag
            .split_once('=')
            .map_or((flag, None), |(name, value)| (name, Some(value.to_owned())));
        let mut negated = false;
        if value.is_none()
            && let Some(rest) = name.strip_prefix("no-")
            && !knows(name)
            && knows(&camel(rest))
        {
            name = rest;
            negated = true;
        }
        let field = if knows(name) {
            name.to_owned()
        } else {
            camel(name)
        };
        let property = properties.get(&field).unwrap_or(&Value::Null);
        if !properties.is_empty() && property.is_null() {
            let known: Vec<_> = properties
                .keys()
                .map(|name| format!("--{}", kebab(name)))
                .collect();
            return Err(Trouble::usage(format!(
                "{} has no field {name}. It takes: {}.",
                id(entry),
                known.join(", ")
            )));
        }
        let kinds = types(property);
        // A flag that is true or false can stand alone.
        if kinds.contains(&"boolean")
            && value.is_none()
            && (negated || !matches!(args.first(), Some("true" | "false")))
        {
            input.insert(field, json!(!negated));
            continue;
        }
        if value.is_none() {
            value = args.next();
        }
        let value = value.ok_or_else(|| Trouble::usage(format!("--{name} needs a value.")))?;
        if kinds.contains(&"array") && !value.trim().starts_with('[') {
            let items = value
                .split(',')
                .map(|item| convert(name, item, &property["items"]))
                .collect::<Outcome<Vec<_>>>()?;
            collect(&mut input, field, items.into());
        } else {
            let converted = convert(name, &value, property)?;
            if kinds.contains(&"array") {
                collect(&mut input, field, converted)
            } else {
                drop(input.insert(field, converted))
            }
        }
    }

    // Plain values fill the required fields that are still empty, in the order the schema lists them.
    let required = entry["input"]["required"]
        .as_array()
        .into_iter()
        .flatten()
        .map(shown);
    let open: Vec<_> = required
        .filter(|field| !input.contains_key(field))
        .collect();
    if words.len() > open.len() {
        let takes = match open.len() {
            0 => "no plain values".to_owned(),
            many => format!(
                "{many} plain value{} ({})",
                if many > 1 { "s" } else { "" },
                open.join(", ")
            ),
        };
        return Err(Trouble::usage(format!(
            "{} takes {takes}; name the others with flags.",
            id(entry)
        )));
    }
    for (field, word) in open.into_iter().zip(words) {
        let value = convert(
            &field,
            &word,
            properties.get(&field).unwrap_or(&Value::Null),
        )?;
        input.insert(field, value);
    }
    Ok(input.into())
}

/// A field that takes a list collects a flag given more than once.
fn collect(input: &mut Map<String, Value>, field: String, value: Value) {
    match (input.get_mut(&field), value) {
        (Some(Value::Array(kept)), Value::Array(more)) => kept.extend(more),
        (_, value) => drop(input.insert(field, value)),
    }
}

/// This search defines the last file's id as its cursor. Other lists can have cursors that say nothing outside.
fn pages(entry: &Value) -> bool {
    let fields = &entry["input"]["properties"];
    entry["kind"] == "query"
        && id(entry) == "drive.admin.file.search"
        && fields["all"].is_null()
        && types(&fields["after"]).contains(&"string")
        && types(&fields["limit"]).contains(&"integer")
}

fn every_page(
    terminal: &Terminal,
    session: &mut Session,
    id: &str,
    mut input: Value,
) -> Outcome<Value> {
    let (mut files, mut cursors) = (vec![], vec![input["after"].clone()]);
    loop {
        let Value::Array(page) = run(terminal, session, id, &input, None, false)? else {
            return Err(Trouble::failed(format!(
                "Expected a list of files from {id}"
            )));
        };
        let short = input["limit"]
            .as_u64()
            .is_some_and(|limit| (page.len() as u64) < limit);
        let after = page.last().map(|file| file["id"].clone());
        files.extend(page);
        let Some(after) = after.filter(|_| !short) else {
            return Ok(files.into());
        };
        if text(&after).is_empty() || cursors.contains(&after) {
            return Err(Trouble::failed(
                "The file search returned a missing or repeated cursor.",
            ));
        }
        cursors.push(after.clone());
        input["after"] = after;
    }
}

fn describe(terminal: &Terminal, entry: &Value) {
    let task = if entry["execution"] == "task" {
        " that runs as a task"
    } else {
        ""
    };
    terminal.out(&format!(
        "{}   ({}, a {}{task})",
        spoken(id(entry)),
        id(entry),
        text(&entry["kind"])
    ));
    terminal.out("");
    terminal.out(text(&entry["description"]));
    let ready = &entry["availability"];
    if ready["state"] != "ready" {
        terminal.out(&format!(
            "\nNot ready here: {}",
            ready["reason"].as_str().unwrap_or(text(&ready["state"]))
        ));
    }
    if pages(entry) {
        terminal.out(
            "  --all  Follow the last file id until the search ends. --limit sets each page size.",
        );
    }
    let Some(properties) = entry["input"]["properties"]
        .as_object()
        .filter(|properties| !properties.is_empty())
    else {
        return;
    };
    terminal.out("");
    let required = &entry["input"]["required"];
    for (name, property) in properties {
        let kinds = types(property).join(" or ");
        let choices = || {
            property["enum"]
                .as_array()
                .map(|choices| choices.iter().map(shown).collect::<Vec<_>>().join(" | "))
        };
        let kind = Some(kinds)
            .filter(|kinds| !kinds.is_empty())
            .or_else(choices)
            .unwrap_or_else(|| "any".into());
        let needed = required
            .as_array()
            .is_some_and(|required| required.iter().any(|field| field == name.as_str()));
        let needed = if needed { "  required" } else { "" };
        let about = property["description"]
            .as_str()
            .map_or_else(String::new, |about| format!("  {about}"));
        terminal.out(&format!("  --{} <{kind}>{needed}{about}", kebab(name)));
    }
}

/// For people: the plain fields of a list's entries as columns, or an object's plain fields as lines.
fn table(terminal: &Terminal, value: &Value) {
    let plain = |value: &Value| !value.is_object() && !value.is_array();
    match value {
        Value::Array(rows) if rows.iter().all(Value::is_object) => {
            let Some(first) = rows.first().and_then(Value::as_object) else {
                return terminal.out("(none)");
            };
            let columns: Vec<_> = first
                .iter()
                .filter(|(_, value)| plain(value))
                .map(|(name, _)| name.clone())
                .take(6)
                .collect();
            let cell = |value: &Value| {
                if value.is_null() {
                    String::new()
                } else {
                    shown(value)
                }
            };
            let mut lines = vec![columns.clone()];
            lines.extend(rows.iter().map(|row| {
                columns
                    .iter()
                    .map(|column| cell(&row[column.as_str()]))
                    .collect()
            }));
            let widths: Vec<_> = (0..columns.len())
                .map(|at| {
                    lines
                        .iter()
                        .map(|line| line[at].encode_utf16().count())
                        .max()
                        .unwrap_or(0)
                })
                .collect();
            for line in lines {
                let cells: Vec<_> = line
                    .iter()
                    .zip(&widths)
                    .map(|(cell, width)| pad(cell, *width))
                    .collect();
                terminal.out(cells.join("  ").trim_end());
            }
        }
        Value::Object(fields) => {
            let fields: Vec<_> = fields.iter().filter(|(_, value)| plain(value)).collect();
            let width = fields
                .iter()
                .map(|(name, _)| name.encode_utf16().count())
                .max()
                .unwrap_or(0);
            for (name, value) in fields {
                terminal.out(&format!("{}  {}", pad(name, width), shown(value)));
            }
        }
        value => terminal.print(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_has_one_name_in_json_and_one_as_a_flag() {
        for (field, flag) in [
            ("maxCount", "max-count"),
            ("name", "name"),
            ("sha256", "sha256"),
            ("aB2", "a-b2"),
        ] {
            assert_eq!(
                (camel(flag), kebab(field)),
                (field.to_owned(), flag.to_owned())
            );
        }
        assert!(
            named("drive.file.list") && named("admin.me") && named("admin.context.explainSetting")
        );
        assert!(
            !named("drive") && !named("drive..list") && !named("Drive.file") && !named("a.b c")
        );
    }
}

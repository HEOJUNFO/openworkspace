//! `ows`: the workspace from a terminal, as `apps/cli` has it, in a program of its own that needs no Node.js.
//!
//! It is the same command line: the same commands, words, output, exit codes and kept sign-in, so that a script or a
//! person moves between the two without noticing. The tests of `apps/cli` run against both (README.md, "The command
//! line"). What only makes sense on the server's own machine is left to the server's package, as in the npm package.

mod approval;
mod arguments;
mod capability;
mod files;
mod outcome;
mod session;
mod setup;
mod sites;
mod terminal;
mod value;

use approval::{Approval, decision, perform};
use arguments::Arguments;
use outcome::{Outcome, Trouble, code};
use serde_json::{Value, json};
use session::{Session, send::call};
use std::process::ExitCode;
use terminal::Terminal;

/// The help and the media types of `apps/cli`, taken over by `scripts/desktop-command.mjs`.
fn shared(part: &str) -> &'static Value {
    static SHARED: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("shared.json")).expect("the shared texts")
    });
    &SHARED[part]
}
fn usage() -> &'static str {
    shared("usage").as_str().expect("the usage")
}
fn help(command: &str) -> Option<&'static str> {
    shared("help")[command].as_str()
}

fn main() -> ExitCode {
    let words = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    ExitCode::from(run(words, &Terminal::here()))
}

/// Runs one command and answers its exit code. A refusal is said on standard error, for people or as JSON.
fn run(words: Vec<String>, terminal: &Terminal) -> u8 {
    let mut args = Arguments::new(words);
    let leading = args.leading("--json");
    let command = args.next();
    let json = args.flag("--json") || leading;
    let done = match &command {
        // Help for one command, asked for with `help` in front of it.
        Some(word)
            if word == "help"
                && args
                    .first()
                    .is_some_and(|next| !matches!(next, "help" | "--help" | "-h")) =>
        {
            let mut words = args.rest();
            words.push("--help".into());
            return run(words, terminal);
        }
        command => dispatch(command.as_deref(), args, terminal, json),
    };
    done.unwrap_or_else(|trouble| {
        terminal.err(&if json {
            trouble.as_json().to_string()
        } else {
            trouble.to_string()
        });
        trouble.code
    })
}

fn dispatch(
    command: Option<&str>,
    mut args: Arguments,
    terminal: &Terminal,
    json: bool,
) -> Outcome<u8> {
    let command = match command {
        None | Some("help" | "--help" | "-h") => {
            terminal.out(usage());
            return Ok(code::OK);
        }
        Some(command) => command,
    };
    if matches!(command, "--version" | "-v") || (command == "version" && args.is_empty()) {
        let version = option_env!("OWS_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
        terminal.out(&if json {
            json!({ "name": "ows", "version": version }).to_string()
        } else {
            format!("ows {version}")
        });
        return Ok(code::OK);
    }
    // `sites push` and `sites publish`; the other commands of sites are its capabilities, as every module's are.
    if command == "sites"
        && let Some(which @ ("push" | "publish")) = args.first()
    {
        if args.wants_help() {
            terminal.out(help(&format!("sites {which}")).expect("help"));
            return Ok(code::OK);
        }
        return sites::run(terminal, &mut Session::of(terminal)?, args, json);
    }
    if command == "sites" && args.only_help() {
        terminal.out(help("sites").expect("help"));
        return Ok(code::OK);
    }
    if matches!(
        command,
        "backup"
            | "restore"
            | "install"
            | "upgrade"
            | "license"
            | "firewall"
            | "https"
            | "start"
            | "service"
    ) {
        return Err(Trouble::usage(format!(
            "ows {command} requires the full openworkspace.io package on the server."
        )));
    }
    let known = matches!(
        command,
        "login"
            | "setup"
            | "logout"
            | "status"
            | "whoami"
            | "agent"
            | "capabilities"
            | "call"
            | "files"
            | "events"
            | "skills"
            | "task"
            | "request"
    );
    if known && args.wants_help() {
        let sub = args
            .first()
            .filter(|_| command == "files")
            .and_then(|sub| help(&format!("files {sub}")));
        terminal.out(sub.or_else(|| help(command)).expect("help"));
        return Ok(code::OK);
    }
    match command {
        "login" => session::login(terminal, args),
        "logout" => session::logout(terminal, args),
        "status" | "whoami" => {
            args.nothing_else(&format!("Run ows {command} --help for usage."))?;
            session::status(terminal, &mut Session::of(terminal)?, json)
        }
        "setup" => setup::run(terminal, args, json),
        "files" => files::run(terminal, &mut Session::of(terminal)?, args, json),
        "agent" => {
            let (tool, given) = (args.next(), args.next());
            args.nothing_else("Run ows agent --help for usage.")?;
            let input = input(
                terminal,
                given,
                "Provide a JSON object or - for standard input.",
            )?;
            let asked = tool.as_ref().map_or(
                json!({}),
                |tool| json!({ "tool": tool, "arguments": input }),
            );
            let answer = call(
                terminal,
                &mut Session::of(terminal)?,
                "/workspace-api/capabilities",
                Some(&asked),
                &[],
            )?;
            if !answer.ok() {
                return Err(Trouble::refused(
                    tool.as_deref().unwrap_or("Agent tools"),
                    answer.status,
                    &answer.body,
                ));
            }
            terminal.out(&answer.body.to_string());
            Ok(code::OK)
        }
        "capabilities" => {
            args.nothing_else("Run ows capabilities --help for usage.")?;
            let catalog = capability::catalog(
                terminal,
                &mut Session::of(terminal)?,
                capability::Choice::All,
            )?;
            let offered: Vec<_> = catalog.into_iter().filter(capability::offered).collect();
            if json {
                terminal.print(&Value::Array(offered));
                return Ok(code::OK);
            }
            for entry in &offered {
                let ready = &entry["availability"];
                let state = match value::text(&ready["state"]) {
                    "ready" => "ready".to_owned(),
                    state => format!("{state}: {}", value::text(&ready["reason"])),
                };
                terminal.out(&format!(
                    "{} {} {state}",
                    pad(value::text(&entry["id"]), 36),
                    pad(value::text(&entry["kind"]), 8)
                ));
            }
            Ok(code::OK)
        }
        "call" => {
            let named = args.value("--key")?;
            let waiting = args.waiting()?;
            let id = args.next().filter(|id| !id.starts_with("--"));
            let id = id.ok_or_else(|| {
                Trouble::usage("Name the capability to call, such as drive.file.list.")
            })?;
            let given = args.next();
            if let Some(flag) = given.as_ref().filter(|given| given.starts_with("--")) {
                return Err(Trouble::usage(format!(
                    "{flag} is not understood here. Run ows call --help for usage."
                )));
            }
            args.nothing_else("Run ows call --help for usage.")?;
            let input = input(terminal, given, NOT_JSON)?;
            let session = &mut Session::of(terminal)?;
            // A change goes with a key of its own, as its command does, so that an approval it needs lets it run once.
            let entry = match &named {
                None if capability::named(&id) => {
                    capability::catalog(terminal, session, capability::Choice::One(&id))?
                        .into_iter()
                        .find(|entry| entry["id"] == *id)
                }
                _ => None,
            };
            let command = entry
                .as_ref()
                .is_some_and(|entry| entry["kind"] == "command");
            let change = named.is_some() || command;
            let key = named.or_else(|| entry.as_ref().and_then(capability::own_key));
            let answer = if change {
                perform(
                    terminal,
                    session,
                    &id,
                    &input,
                    key.as_deref(),
                    &Approval::of(terminal, &waiting, json),
                )?
            } else {
                capability::run(terminal, session, &id, &input, key.as_deref(), false)?
            };
            terminal.print(&answer);
            Ok(code::OK)
        }
        "events" => events(terminal, args),
        "skills" => skills(terminal, args, json),
        "task" => {
            let wait = args.flag("--wait");
            let id = args.plain();
            args.nothing_else("Run ows task --help for usage.")?;
            let id =
                id.ok_or_else(|| Trouble::usage("Name the task, by the id a call answered with."))?;
            let session = &mut Session::of(terminal)?;
            let task = if wait {
                capability::follow(terminal, session, &id)?
            } else {
                capability::run(
                    terminal,
                    session,
                    "workspace.task.get",
                    &json!({ "id": id }),
                    None,
                    false,
                )?
            };
            terminal.print(&task);
            Ok(
                if matches!(value::text(&task["state"]), "failed" | "cancelled") {
                    code::TASK_FAILED
                } else {
                    code::OK
                },
            )
        }
        "request" => {
            if args.next().as_deref() != Some("wait") {
                return Err(Trouble::usage(
                    "request wait <id> is the command; workspace request get <id> says where one stands.",
                ));
            }
            let waiting = args.waiting()?;
            let id = args.plain();
            args.nothing_else("Run ows request --help for usage.")?;
            let id =
                id.ok_or_else(|| Trouble::usage("Name the request, by the id the refusal gave."))?;
            let until = waiting
                .seconds
                .map(|seconds| terminal.now() + (seconds * 1000.0) as i64);
            let decided = decision(terminal, &mut Session::of(terminal)?, &id, until)?;
            terminal.print(&decided);
            Ok(match value::text(&decided["state"]) {
                "approved" => code::OK,
                "waiting" => code::AWAITING_APPROVAL,
                "lapsed" => code::LAPSED,
                _ => code::DECLINED,
            })
        }
        flag if flag.starts_with('-') => Err(Trouble::usage(format!(
            "{flag} is not a command.\n\n{}",
            usage()
        ))),
        module => {
            // The words up to the first flag name a capability: drive folder create --name Plans.
            let mut words = vec![module.to_owned()];
            while args
                .first()
                .is_some_and(|next| !next.starts_with("--") && next != "-h")
            {
                words.extend(args.next());
            }
            capability::command(terminal, &mut Session::of(terminal)?, words, args, json)
        }
    }
}

const NOT_JSON: &str =
    "The input is not JSON. Write it as an object, such as '{\"name\":\"Plans\"}'.";

/// An input given as JSON, or with `-` on standard input. Nothing given is an empty object.
fn input(terminal: &Terminal, given: Option<String>, refusal: &str) -> Outcome<Value> {
    let text = match given {
        None => return Ok(json!({})),
        Some(dash) if dash == "-" => terminal.stdin(),
        Some(text) => text,
    };
    value::parse(text.as_bytes()).ok_or_else(|| Trouble::usage(refusal))
}

/// As wide as JavaScript counts it, which is what the other command line does.
fn pad(text: &str, width: usize) -> String {
    let short = width.saturating_sub(text.encode_utf16().count());
    format!("{text}{}", " ".repeat(short))
}

/// The organization's events as they happen, read from the outbox, one line of JSON each.
fn events(terminal: &Terminal, mut args: Arguments) -> Outcome<u8> {
    if args.next().as_deref() != Some("tail") {
        return Err(Trouble::usage("events tail is the command."));
    }
    let kind = args.value("--type")?;
    let interval = args
        .value("--interval")?
        .map_or(Some(2.0), |text| value::number(&text))
        .filter(|seconds| *seconds > 0.0);
    let interval = interval.ok_or_else(|| Trouble::usage("--interval is a number of seconds."))?;
    let once = args.flag("--once");
    args.nothing_else("Run ows events --help for usage.")?;
    let session = &mut Session::of(terminal)?;
    let mut list = |limit: u32| {
        let mut input = json!({});
        if let Some(kind) = &kind {
            input["type"] = json!(kind);
        }
        input["limit"] = json!(limit);
        let answer = capability::run(terminal, session, "admin.event.list", &input, None, false)?;
        Ok::<_, Trouble>(answer.as_array().cloned().unwrap_or_default())
    };
    let mut latest = list(20)?;
    latest
        .iter()
        .rev()
        .for_each(|event| terminal.out(&event.to_string()));
    let mut seen = latest.first().map(|event| event["id"].clone());
    if once {
        return Ok(code::OK);
    }
    loop {
        terminal.sleep((interval * 1000.0) as i64);
        latest = list(100)?;
        // Newest first: what came since the last one shown.
        let fresh = latest
            .iter()
            .position(|event| Some(&event["id"]) == seen.as_ref())
            .unwrap_or(latest.len());
        latest[..fresh]
            .iter()
            .rev()
            .for_each(|event| terminal.out(&event.to_string()));
        seen = latest.first().map(|event| event["id"].clone()).or(seen);
    }
}

/// The skills the server gives agents, written for its version, so that an agent never follows another version's.
fn skills(terminal: &Terminal, mut args: Arguments, json: bool) -> Outcome<u8> {
    let sub = args.next();
    match sub.as_deref() {
        None | Some("list") => {
            args.nothing_else("Run ows skills --help for usage.")?;
            let listed = capability::run(
                terminal,
                &mut Session::of(terminal)?,
                "workspace.skills.list",
                &json!({}),
                None,
                false,
            )?;
            if json {
                terminal.print(&listed);
                return Ok(code::OK);
            }
            let listed = listed.as_array().cloned().unwrap_or_default();
            let width = listed
                .iter()
                .map(|skill| value::text(&skill["name"]).chars().count())
                .max()
                .unwrap_or(0)
                .max(12);
            for skill in &listed {
                terminal.out(&format!(
                    "{} {}",
                    pad(value::text(&skill["name"]), width),
                    value::text(&skill["description"])
                ));
            }
        }
        Some("get") => {
            let name = args.plain();
            args.nothing_else("Run ows skills --help for usage.")?;
            let name = name.ok_or_else(|| {
                Trouble::usage("Name the skill, such as: skills get core. skills list names them.")
            })?;
            let skill = capability::run(
                terminal,
                &mut Session::of(terminal)?,
                "workspace.skills.get",
                &json!({ "name": name, "format": "cli" }),
                None,
                false,
            )?;
            if json {
                terminal.print(&skill);
            } else {
                terminal.out(value::text(&skill["text"]).trim_end());
            }
        }
        Some(sub) => {
            return Err(Trouble::usage(format!(
                "skills {sub} is not a command: skills list or skills get <name>."
            )));
        }
    }
    Ok(code::OK)
}

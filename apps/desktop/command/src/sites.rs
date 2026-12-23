//! A Site from a terminal: `push` reads a folder and sends it as the draft, based on the version it last made from this
//! folder, so that a change made elsewhere since is a conflict and not lost. `publish` publishes.

use crate::{
    approval::{Approval, perform},
    arguments::Arguments,
    capability::run as run_capability,
    files::{media_type, upload},
    outcome::{Outcome, Trouble, code},
    session::{
        Session,
        send::{call, capability},
    },
    terminal::{Body, Terminal, replace, uuid},
    value::{self, text},
};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

/// What `push` keeps in a folder it sent: the Site and the version it made, the base of the next push.
const RECORD: &str = ".open-workspace-site.json";
/// What is sent as text. Anything else that is no picture, sound or film is sent in base64.
const TEXTUAL: [&str; 12] = [
    "html", "htm", "css", "js", "mjs", "json", "txt", "md", "svg", "xml", "csv", "map",
];
/// A larger draft goes to Drive first and is named there.
const INLINE: usize = 1024 * 1024;

pub fn run(
    terminal: &Terminal,
    session: &mut Session,
    mut args: Arguments,
    json: bool,
) -> Outcome<u8> {
    let sub = args.next().unwrap_or_default();
    let push = sub == "push";
    let waiting = args.waiting()?;
    let named = args.value("--site")?;
    let base = if push { args.value("--base")? } else { None };
    let version = if push { None } else { args.value("--version")? };
    let through_drive = push && args.flag("--upload");
    let folder = args.plain().or_else(|| push.then(|| ".".to_owned()));
    args.nothing_else(&format!("Run ows sites {sub} --help for usage."))?;
    let number = |text: String| {
        text.chars()
            .all(|letter| letter.is_ascii_digit())
            .then(|| text.parse::<u64>().ok())
            .flatten()
    };
    let base = base
        .map(|base| {
            number(base)
                .ok_or_else(|| Trouble::usage("--base takes a non-negative version number."))
        })
        .transpose()?;
    let version = version
        .map(|version| {
            number(version)
                .filter(|version| *version > 0)
                .ok_or_else(|| Trouble::usage("--version takes a positive version number."))
        })
        .transpose()?;
    let record = folder
        .as_ref()
        .and_then(|folder| value::parse(&fs::read(Path::new(folder).join(RECORD)).ok()?))
        .unwrap_or_default();
    let site = named
        .or_else(|| record["site"].as_str().map(str::to_owned))
        .ok_or_else(|| {
            let remembered = folder.as_ref().map_or_else(String::new, |_| {
                format!(" After a push, {RECORD} in the folder remembers it.")
            });
            Trouble::usage(format!(
                "Name the Site with --site <id>; sites project list gives the ids.{remembered}"
            ))
        })?;
    if let Some(folder) = folder.filter(|_| push) {
        return send(
            terminal,
            session,
            Path::new(&folder),
            &site,
            base,
            &record,
            through_drive,
        );
    }
    // Publishing reaches beyond the workspace, so its person may be asked first.
    let mut input = json!({ "site": site });
    if let Some(version) = version {
        input["version"] = json!(version);
    }
    let key = format!("cli-{}", uuid());
    let answer = perform(
        terminal,
        session,
        "sites.release.publish",
        &input,
        Some(&key),
        &Approval::of(terminal, &waiting, json),
    )?;
    let release = &answer["release"];
    terminal.out(&format!(
        "Published version {} of the draft as release {}: {}",
        release["version"],
        release["number"],
        text(&answer["url"])
    ));
    Ok(code::OK)
}

fn send(
    terminal: &Terminal,
    session: &mut Session,
    root: &Path,
    site: &str,
    base: Option<u64>,
    record: &Value,
    through_drive: bool,
) -> Outcome<u8> {
    let shown = root.display();
    if !root.is_dir() {
        return Err(Trouble::new(
            format!("{shown} is not a folder."),
            code::NOT_FOUND,
        ));
    }
    let unread = |error: io::Error| Trouble::failed(format!("{shown} cannot be read: {error}"));
    let mut paths = vec![];
    within(root, "", &mut paths).map_err(unread)?;
    if paths.is_empty() {
        return Err(Trouble::usage(format!("{shown} has no files to send.")));
    }
    paths.sort();
    let current = run_capability(
        terminal,
        session,
        "sites.project.get",
        &json!({ "site": site }),
        None,
        false,
    )?["version"]
        .as_u64()
        .unwrap_or_default();
    let organization = session.organization().map(str::to_owned);
    let at_home = record["server"].is_null()
        || (record["server"] == *session.server
            && record["workspace"].as_str() == organization.as_deref());
    let same = record["site"] == *site && at_home;
    let base = base
        .or_else(|| record["version"].as_u64().filter(|_| same))
        .unwrap_or(current);
    if base != current {
        return Err(Trouble::new(
            format!("The draft changed since version {base}: it is at version {current} now."),
            code::CONFLICT,
        ));
    }
    let known = if same && !record["server"].is_null() {
        &record["media"]
    } else {
        &Value::Null
    };
    let (mut files, mut media) = (vec![], Map::new());
    for path in paths {
        let bytes = fs::read(root.join(&path)).map_err(unread)?;
        let kind = media_type(&path).unwrap_or_default();
        if ["image/", "audio/", "video/"]
            .iter()
            .any(|kinds| kind.starts_with(kinds))
        {
            let hash: String = Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            let remote = match still_there(terminal, session, &known[&path], &hash)? {
                Some(remote) => remote,
                None => {
                    let name = path.rsplit('/').next().unwrap_or_default();
                    let (id, stored) = upload(
                        terminal,
                        session,
                        name,
                        kind,
                        bytes.len() as u64,
                        || Body::Bytes(&bytes),
                        None,
                    )?;
                    json!({ "sha256": hash, "id": id, "revision": revision(&stored) })
                }
            };
            files.push(json!({ "path": path, "driveFile": remote["id"], "sha256": hash }));
            media.insert(path, remote);
        } else if Path::new(&path)
            .extension()
            .is_some_and(|ending| TEXTUAL.iter().any(|each| ending.eq_ignore_ascii_case(each)))
        {
            files.push(json!({ "path": path, "content": String::from_utf8_lossy(&bytes) }));
        } else {
            files.push(json!({ "path": path, "content": BASE64_STANDARD.encode(&bytes), "encoding": "base64" }));
        }
    }
    let count = files.len();
    let answer = draft(terminal, session, site, base, files, through_drive)?;
    let mut record =
        json!({ "site": site, "version": answer["version"], "server": session.server });
    if let Some(organization) = organization {
        record["workspace"] = json!(organization);
    }
    record["media"] = media.into();
    let text_ = format!("{}\n", serde_json::to_string_pretty(&record).expect("JSON"));
    replace(&root.join(RECORD), text_.as_bytes())
        .map_err(|error| Trouble::failed(format!("{RECORD} cannot be written: {error}")))?;
    let files = if count == 1 { "file" } else { "files" };
    terminal.out(&format!(
        "Sent {count} {files} as version {} of the draft. Preview: {}",
        answer["version"],
        text(&answer["preview"])
    ));
    Ok(code::OK)
}

/// The files of a folder and of those in it, but for what tools and editors leave there. A link is not followed.
fn within(folder: &Path, before: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "node_modules" {
            continue;
        }
        let (kind, path) = (entry.file_type()?, format!("{before}{name}"));
        if kind.is_dir() {
            within(&entry.path(), &format!("{path}/"), found)?;
        } else if kind.is_file() {
            found.push(path);
        }
    }
    Ok(())
}

fn revision(file: &Value) -> Value {
    if file["savedAt"].is_null() {
        file["createdAt"].clone()
    } else {
        file["savedAt"].clone()
    }
}

/// What an earlier push put in Drive, where it is still there and unchanged on both sides.
fn still_there(
    terminal: &Terminal,
    session: &mut Session,
    earlier: &Value,
    hash: &str,
) -> Outcome<Option<Value>> {
    if earlier["sha256"] != *hash {
        return Ok(None);
    }
    let entry = call(
        terminal,
        session,
        &format!("/workspace-api/files/{}", text(&earlier["id"])),
        None,
        &[],
    )?;
    if !entry.ok() && !matches!(entry.status, 403 | 404) {
        return Err(Trouble::refused(
            "Reading the previous Drive upload",
            entry.status,
            &entry.body,
        ));
    }
    let same = entry.ok()
        && entry.body["trashedAt"].is_null()
        && revision(&entry.body) == earlier["revision"];
    Ok(same.then(|| earlier.clone()))
}

/// Sends the draft at once where it is small, and through a file in Drive where it is not.
fn draft(
    terminal: &Terminal,
    session: &mut Session,
    site: &str,
    base: u64,
    files: Vec<Value>,
    through_drive: bool,
) -> Outcome<Value> {
    const UPDATE: &str = "sites.draft.update";
    let input = json!({ "site": site, "baseVersion": base, "files": files });
    if !through_drive && input.to_string().len() < INLINE {
        let key = format!("cli-{}", uuid());
        let reply = call(
            terminal,
            session,
            &capability(UPDATE),
            Some(&input),
            &[("Idempotency-Key", &key)],
        )?;
        if reply.ok() {
            return Ok(reply.body);
        }
        let too_large = reply.status == 413
            || (reply.status == 400
                && text(&reply.body["message"]).starts_with("Inline drafts accept up to "));
        if !too_large {
            return Err(Trouble::refused(UPDATE, reply.status, &reply.body));
        }
    }
    let lines: Vec<_> = files.iter().map(Value::to_string).collect();
    let bytes = lines.join("\n").into_bytes();
    let (id, _) = upload(
        terminal,
        session,
        &format!("site-{site}-draft.ndjson"),
        "application/x-ndjson",
        bytes.len() as u64,
        || Body::Bytes(&bytes),
        None,
    )?;
    let key = format!("cli-{}", uuid());
    let answer = run_capability(
        terminal,
        session,
        UPDATE,
        &json!({ "site": site, "baseVersion": base, "upload": id }),
        Some(&key),
        true,
    );
    // The draft keeps the version sent. The file that carried it goes to Drive's trash, where it can be found again.
    if run_capability(
        terminal,
        session,
        "drive.file.trash",
        &json!({ "id": id }),
        None,
        false,
    )
    .is_err()
    {
        terminal.err(&format!(
            "The temporary draft upload remains in Drive: {id}"
        ));
    }
    answer
}

//! `files`: the person's files, one up and one down.

use crate::{
    arguments::Arguments,
    capability::run as run_capability,
    outcome::{Outcome, Trouble, code},
    pad,
    session::{
        Session,
        send::{Answer, call, read, send},
    },
    shared,
    terminal::{Body, Terminal},
    value::text,
};
use serde_json::{Value, json};
use std::{fs, io, path::Path};

const FILES: &str = "/workspace-api/files";

/// By the end of its name, as the browser would say it.
pub fn media_type(name: &str) -> Option<&'static str> {
    let ending = Path::new(name).extension()?.to_str()?.to_lowercase();
    shared("mediaTypes")[format!(".{ending}")].as_str()
}

pub fn run(
    terminal: &Terminal,
    session: &mut Session,
    mut args: Arguments,
    json: bool,
) -> Outcome<u8> {
    let sub = args
        .first()
        .is_some_and(|word| !word.starts_with('-'))
        .then(|| args.next())
        .flatten();
    match sub.as_deref() {
        None => {
            args.nothing_else("Run ows files --help for usage.")?;
            let list = run_capability(
                terminal,
                session,
                "drive.file.list",
                &json!({}),
                None,
                false,
            )?;
            if json {
                terminal.print(&list);
                return Ok(code::OK);
            }
            for file in list.as_array().into_iter().flatten() {
                terminal.out(&format!(
                    "{}  {} {}",
                    text(&file["id"]),
                    pad(text(&file["kind"]), 8),
                    text(&file["name"])
                ));
            }
            Ok(code::OK)
        }
        Some("upload") => {
            let (folder, named) = (args.value("--folder")?, args.value("--name")?);
            let path = args.plain();
            args.nothing_else("Run ows files upload --help for usage.")?;
            let path = path.ok_or_else(|| Trouble::usage("Name the file to upload."))?;
            let size = fs::metadata(&path)
                .ok()
                .filter(fs::Metadata::is_file)
                .map(|file| file.len());
            let size = size
                .ok_or_else(|| Trouble::new(format!("{path} cannot be read."), code::NOT_FOUND))?;
            let name = named.unwrap_or_else(|| {
                Path::new(&path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            });
            let kind = media_type(&path).unwrap_or("application/octet-stream");
            let (_, made) = upload(
                terminal,
                session,
                &name,
                kind,
                size,
                || Body::File(Path::new(&path)),
                folder.as_deref(),
            )?;
            terminal.print(&made);
            Ok(code::OK)
        }
        Some("download") => {
            let to = args.value("--to")?;
            let id = args.plain();
            args.nothing_else("Run ows files download --help for usage.")?;
            let id = id.ok_or_else(|| {
                Trouble::usage("Name the file to download, by the id files gives.")
            })?;
            download(terminal, session, &id, to)
        }
        Some(sub) => Err(Trouble::usage(format!(
            "files {sub} is not a command: files, files upload or files download."
        ))),
    }
}

/// Makes the file and sends its bytes. Answers its id and what the server says of it.
pub fn upload<'a>(
    terminal: &Terminal,
    session: &mut Session,
    name: &str,
    kind: &str,
    size: u64,
    bytes: impl Fn() -> Body<'a>,
    folder: Option<&str>,
) -> Outcome<(String, Value)> {
    let what = format!("Uploading {name}");
    let accepted = |answer: Answer| {
        if answer.ok() {
            Ok(answer.body)
        } else {
            Err(Trouble::refused(&what, answer.status, &answer.body))
        }
    };
    let made = json!({ "kind": "upload", "name": name, "parentId": folder, "mediaType": kind, "size": size });
    let made = accepted(call(terminal, session, FILES, Some(&made), &[])?)?;
    let id = text(&made["id"]).to_owned();
    let headers = [
        ("Content-Type", "application/octet-stream"),
        ("Accept", "application/json"),
    ];
    let stored = accepted(read(send(
        terminal,
        session,
        "PUT",
        &format!("{FILES}/{id}/bytes"),
        &headers,
        bytes,
    )?)?)?;
    Ok((id, stored))
}

fn download(
    terminal: &Terminal,
    session: &mut Session,
    id: &str,
    to: Option<String>,
) -> Outcome<u8> {
    let entry = call(terminal, session, &format!("{FILES}/{id}"), None, &[])?;
    if !entry.ok() {
        return Err(Trouble::refused(
            &format!("Downloading {id}"),
            entry.status,
            &entry.body,
        ));
    }
    let name = text(&entry.body["name"]);
    let mut content = send(
        terminal,
        session,
        "GET",
        &format!("{FILES}/{id}/content"),
        &[],
        || Body::None,
    )?;
    if !content.status().is_success() {
        let answer = read(content)?;
        return Err(Trouble::refused(
            &format!("Downloading {name}"),
            answer.status,
            &answer.body,
        ));
    }
    // An upload comes back as its bytes; an editor's file as its snapshot, the JSON the editor saves.
    let snapshot = content
        .headers()
        .get("x-content-kind")
        .is_some_and(|kind| kind == "snapshot");
    let target = to.unwrap_or_else(|| {
        // Its name says what to call it here, and nothing about where: it is whatever somebody typed.
        let name = name.replace(['/', '\\'], "_");
        let ending = if snapshot && !name.ends_with(".json") {
            ".json"
        } else {
            ""
        };
        let folder = std::env::current_dir().unwrap_or_default();
        folder
            .join(format!("{name}{ending}"))
            .to_string_lossy()
            .into_owned()
    });
    let saved = fs::File::create(&target)
        .and_then(|mut file| io::copy(&mut content.body_mut().as_reader(), &mut file));
    saved.map_err(|error| Trouble::failed(format!("{target} cannot be written: {error}")))?;
    terminal.out(&format!("Saved {name} to {target}."));
    Ok(code::OK)
}

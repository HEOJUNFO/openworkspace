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
    let named = to.is_some();
    let target = to.unwrap_or_else(|| {
        let name = called_here(name);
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
    save(
        &mut content.body_mut().as_reader(),
        Path::new(&target),
        named,
    )
    .map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            let said = format!("{target} is there already. Name a file with --to to replace it.");
            return Trouble::new(&said, code::CONFLICT);
        }
        Trouble::failed(format!("{target} cannot be written: {error}"))
    })?;
    terminal.out(&format!("Saved {name} to {target}."));
    Ok(code::OK)
}

/// What a file of the workspace is called on this computer. Its name is whatever somebody typed: it says nothing about
/// where, hides no file and is one the system can write.
fn called_here(name: &str) -> String {
    let barred = |mark: char| {
        mark.is_control()
            || matches!(mark, '/' | '\\')
            || cfg!(windows) && matches!(mark, ':' | '*' | '?' | '"' | '<' | '>' | '|')
    };
    let name = name.replace(barred, "_");
    match name.strip_prefix('.') {
        Some(rest) => format!("_{rest}"),
        None => name,
    }
}

/// Writes what arrives beside `target` and puts it there once it is whole. Only a file the person named is replaced.
fn save(from: &mut impl io::Read, target: &Path, replace: bool) -> io::Result<()> {
    let there = fs::metadata(target).ok();
    match &there {
        Some(_) if !replace => return Err(io::ErrorKind::AlreadyExists.into()),
        // A device, such as /dev/stdout, is written to.
        Some(there) if !there.is_file() => {
            return io::copy(from, &mut fs::File::create(target)?).map(drop);
        }
        _ => {}
    }
    // What a link leads to is replaced, and not the link.
    let target = match there {
        Some(_) => target.canonicalize()?,
        None => target.to_owned(),
    };
    let mut name = target.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}", crate::terminal::uuid()));
    let beside = target.with_file_name(name);
    let written = fs::File::create_new(&beside)
        .and_then(|mut file| io::copy(from, &mut file))
        .and_then(|_| match &there {
            Some(there) => fs::set_permissions(&beside, there.permissions())
                .and_then(|()| fs::rename(&beside, &target)),
            // Unlike a rename, a link never takes the place of a file that came in between.
            None => fs::hard_link(&beside, &target).or_else(|error| {
                if error.kind() == io::ErrorKind::AlreadyExists || target.exists() {
                    return Err(io::ErrorKind::AlreadyExists.into());
                }
                fs::rename(&beside, &target)
            }),
        });
    let _ = fs::remove_file(&beside);
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_a_name_and_no_place() {
        assert_eq!(called_here("Plan 2027.pdf"), "Plan 2027.pdf");
        assert_eq!(called_here("../../.zshenv"), "_._.._.zshenv");
        assert_eq!(called_here(".profile"), "_profile");
        assert_eq!(called_here("a\u{1b}]0;b"), "a_]0;b");
    }

    #[test]
    fn a_file_is_saved_whole_and_replaces_only_what_was_named() {
        let folder = std::env::temp_dir().join(format!("ows-save-{}", crate::terminal::uuid()));
        fs::create_dir(&folder).unwrap();
        let target = folder.join("plan.txt");
        let read = || fs::read_to_string(&target).unwrap();
        save(&mut &b"one"[..], &target, false).unwrap();
        let again = save(&mut &b"two"[..], &target, false).unwrap_err();
        assert_eq!(
            (again.kind(), read().as_str()),
            (io::ErrorKind::AlreadyExists, "one")
        );
        struct Cut;
        impl io::Read for Cut {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::ConnectionReset.into())
            }
        }
        assert!(save(&mut Cut, &target, true).is_err());
        assert_eq!(
            read(),
            "one",
            "a transfer that breaks leaves what was there"
        );
        save(&mut &b"two"[..], &target, true).unwrap();
        assert_eq!(read(), "two");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(&folder).unwrap();
    }
}

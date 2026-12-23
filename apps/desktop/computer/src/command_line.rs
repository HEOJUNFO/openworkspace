//! The command line that comes with the client: `ows`, the same as everywhere, in a program of its own. The client only
//! puts it where the person's terminal finds it. A command they installed themselves stays theirs.

use crate::{Installed, home};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// This build brings none: it was started from its source.
    Absent,
    /// It is there and can be put in place.
    Ready,
    /// The terminal finds it. On a computer whose terminal does not look in that folder yet, `line` says how it does.
    Placed { at: PathBuf, line: Option<String> },
    /// There is another `ows`, which stays.
    Other(PathBuf),
}

/// The command inside what is installed.
pub fn brought() -> Option<PathBuf> {
    let command = Installed::here()?.command();
    command.is_file().then_some(command)
}

/// What a terminal starts as `ows`.
const NAMES: &[&str] = if cfg!(windows) {
    &["ows.cmd", "ows.exe"]
} else {
    &["ows"]
};

/// The folder the terminal looks in that is the person's own.
fn place() -> Option<PathBuf> {
    if cfg!(windows) {
        // On the PATH of everybody since Windows 10.
        let local = ows_client::named_folder("LOCALAPPDATA")?;
        return Some(local.join(r"Microsoft\WindowsApps\ows.cmd"));
    }
    Some(home()?.join(".local/bin/ows"))
}

pub fn state() -> State {
    match (brought(), place()) {
        (Some(command), Some(place)) => look(&command, &place, &searched()),
        _ => State::Absent,
    }
}

/// Puts the command where the terminal finds it.
pub fn put() -> io::Result<State> {
    let (Some(command), Some(place)) = (brought(), place()) else {
        return Ok(State::Absent);
    };
    if let other @ State::Other(_) = look(&command, &place, &searched()) {
        return Ok(other);
    }
    write(&command, &place)?;
    Ok(look(&command, &place, &searched()))
}

/// Takes it away again, where it is this client's.
pub fn remove() -> io::Result<()> {
    match (state(), place()) {
        (State::Placed { .. }, Some(place)) => fs::remove_file(place),
        _ => Ok(()),
    }
}

/// The folders the person's terminal looks in. A program started by the system does not have them, so the person's
/// shell is asked.
fn searched() -> Vec<PathBuf> {
    let mut path = std::env::var_os("PATH").unwrap_or_default();
    if !cfg!(windows)
        && let Some(shell) = std::env::var_os("SHELL")
        && let Ok(answer) = Command::new(shell)
            .args(["-lc", "printf %s \"$PATH\""])
            .output()
        && answer.status.success()
    {
        path = String::from_utf8_lossy(&answer.stdout).into_owned().into();
    }
    std::env::split_paths(&path).collect()
}

fn look(command: &Path, place: &Path, searched: &[PathBuf]) -> State {
    let folder = place.parent().expect("a folder");
    if leads(place, command) {
        let found = searched.iter().any(|path| path == folder);
        let line = (!found).then(|| "export PATH=\"$HOME/.local/bin:$PATH\"".to_owned());
        return State::Placed {
            at: place.to_owned(),
            line,
        };
    }
    let others = searched
        .iter()
        .flat_map(|path| NAMES.iter().map(|name| path.join(name)));
    match std::iter::once(place.to_owned())
        .chain(others)
        .find(|path| path.exists())
    {
        Some(other) => State::Other(other),
        None => State::Ready,
    }
}

/// Whether what lies at `place` is this client's own, also of an earlier version or another folder.
#[cfg(unix)]
fn leads(place: &Path, command: &Path) -> bool {
    fs::read_link(place).is_ok_and(|to| to == command)
}
#[cfg(unix)]
fn write(command: &Path, place: &Path) -> io::Result<()> {
    fs::create_dir_all(place.parent().expect("a folder"))?;
    // What is there leads nowhere: anything that is found was left alone.
    let _ = fs::remove_file(place);
    std::os::unix::fs::symlink(command, place)
}

#[cfg(windows)]
fn leads(place: &Path, command: &Path) -> bool {
    fs::read_to_string(place).is_ok_and(|text| text == shim(command))
}
#[cfg(windows)]
fn write(command: &Path, place: &Path) -> io::Result<()> {
    fs::create_dir_all(place.parent().expect("a folder"))?;
    fs::write(place, shim(command))
}
#[cfg(windows)]
fn shim(command: &Path) -> String {
    format!("@\"{}\" %*\r\n", command.display())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::testing::Folder;

    #[test]
    fn the_command_is_put_in_place_and_another_one_stays() {
        let folder = Folder::new("command");
        let (ours, own, elsewhere) = (
            folder.0.join("app/ows"),
            folder.0.join("home/.local/bin"),
            folder.0.join("npm"),
        );
        for path in [ours.parent().unwrap(), &elsewhere] {
            fs::create_dir_all(path).unwrap();
        }
        fs::write(&ours, "").unwrap();
        let place = own.join("ows");
        let searched = [elsewhere.clone(), own.clone()];
        assert_eq!(look(&ours, &place, &searched), State::Ready);

        write(&ours, &place).unwrap();
        let placed = |line| State::Placed {
            at: place.clone(),
            line,
        };
        assert_eq!(look(&ours, &place, &searched), placed(None));
        let State::Placed {
            line: Some(line), ..
        } = look(&ours, &place, &[])
        else {
            panic!("the terminal does not look there");
        };
        assert!(line.contains(".local/bin"));

        // A client that was moved leaves a link that leads nowhere, which is replaced.
        fs::rename(&ours, folder.0.join("app/moved")).unwrap();
        let moved = folder.0.join("app/moved");
        assert_eq!(look(&moved, &place, &searched), State::Ready);
        write(&moved, &place).unwrap();
        assert_eq!(look(&moved, &place, &searched), placed(None));

        fs::remove_file(&place).unwrap();
        fs::write(elsewhere.join("ows"), "").unwrap();
        assert_eq!(
            look(&moved, &place, &searched),
            State::Other(elsewhere.join("ows"))
        );
    }
}

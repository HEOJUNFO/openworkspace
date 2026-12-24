//! Starting with the computer, each system's own way: an agent of the person's on macOS, their `Run` key on Windows,
//! an autostart entry on Linux. Nothing of it needs an administrator.

use crate::installed::{Installed, Kind};
use std::{io, path::Path};

/// Started with this, the client shows no window until it is asked to.
pub const BACKGROUND: &str = "--background";
#[cfg(any(target_os = "macos", test))]
const NAME: &str = "io.openworkspace.desktop";

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use crate::home;
    use std::{fs, path::PathBuf};

    fn place() -> io::Result<PathBuf> {
        let home = home().ok_or(io::ErrorKind::NotFound)?;
        Ok(home.join(format!("Library/LaunchAgents/{NAME}.plist")))
    }
    pub fn starts() -> bool {
        place().is_ok_and(|place| place.exists())
    }
    pub fn set(program: Option<&Path>) -> io::Result<()> {
        let place = place()?;
        match program {
            Some(program) => {
                fs::create_dir_all(place.parent().expect("a folder"))?;
                fs::write(place, agent(program))
            }
            None => fs::remove_file(place),
        }
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use windows_registry::CURRENT_USER;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "Open Workspace";

    pub fn starts() -> bool {
        let run = CURRENT_USER.open(RUN);
        run.is_ok_and(|run| run.get_string(VALUE).is_ok())
    }
    pub fn set(program: Option<&Path>) -> io::Result<()> {
        let run = CURRENT_USER.create(RUN).map_err(io::Error::other)?;
        match program {
            Some(program) => {
                run.set_string(VALUE, format!("\"{}\" {BACKGROUND}", program.display()))
            }
            None => run.remove_value(VALUE),
        }
        .map_err(io::Error::other)
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod system {
    use super::*;
    use crate::home;
    use std::{fs, path::PathBuf};

    fn place() -> io::Result<PathBuf> {
        let chosen = ows_client::named_folder("XDG_CONFIG_HOME");
        let folder = chosen.or_else(|| home().map(|home| home.join(".config")));
        let folder = folder.ok_or(io::ErrorKind::NotFound)?;
        Ok(folder.join("autostart/open-workspace.desktop"))
    }
    pub fn starts() -> bool {
        place().is_ok_and(|place| place.exists())
    }
    pub fn set(program: Option<&Path>) -> io::Result<()> {
        let place = place()?;
        match program {
            Some(program) => {
                fs::create_dir_all(place.parent().expect("a folder"))?;
                fs::write(place, entry(program))
            }
            None => fs::remove_file(place),
        }
    }
}

/// Makes an archive known to the desktop of Linux: its name, its icon and the page's links. The other packages do so
/// when they are installed.
pub fn register(installed: &Installed) -> io::Result<()> {
    if installed.kind != Kind::Archive {
        return Ok(());
    }
    let chosen = ows_client::named_folder("XDG_DATA_HOME");
    let share = chosen.or_else(|| crate::home().map(|home| home.join(".local/share")));
    let share = share.ok_or(io::ErrorKind::NotFound)?;
    let (entry, icons) = (
        share.join("applications/open-workspace.desktop"),
        share.join("icons/hicolor/256x256/apps"),
    );
    let program = quoted(&installed.program);
    let text = std::fs::read_to_string(installed.part("open-workspace.desktop"))?;
    let text = text.replace("PROGRAM", &format!("\"{program}\""));
    if std::fs::read_to_string(&entry).is_ok_and(|there| there == text) {
        return Ok(());
    }
    std::fs::create_dir_all(entry.parent().expect("a folder"))?;
    std::fs::create_dir_all(&icons)?;
    std::fs::copy(
        installed.part("open-workspace.png"),
        icons.join("open-workspace.png"),
    )?;
    std::fs::write(&entry, text)?;
    // The kind of the sync folder's documents. An archive of an earlier version has no such file.
    let kinds = share.join("mime");
    if let Ok(kind) = std::fs::read(installed.part("open-workspace.xml")) {
        std::fs::create_dir_all(kinds.join("packages"))?;
        std::fs::write(kinds.join("packages/open-workspace.xml"), kind)?;
        let _ = std::process::Command::new("update-mime-database")
            .arg(&kinds)
            .status();
    }
    std::process::Command::new("xdg-mime")
        .args(["default", "open-workspace.desktop"])
        .args([
            "x-scheme-handler/open-workspace",
            "application/x-open-workspace-document",
        ])
        .status()?;
    Ok(())
}

/// Whether the client starts when the person signs in to the computer.
pub fn starts() -> bool {
    system::starts()
}

pub fn set(on: bool) -> io::Result<()> {
    if !on {
        return match system::set(None) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            _ if !starts() => Ok(()),
            other => other,
        };
    }
    system::set(Some(&std::env::current_exe()?))
}

#[cfg(any(target_os = "macos", test))]
fn agent(program: &Path) -> String {
    let program = program.to_string_lossy();
    let program = program
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{NAME}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{program}</string>
		<string>{BACKGROUND}</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>ProcessType</key>
	<string>Interactive</string>
</dict>
</plist>
"#
    )
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn entry(program: &Path) -> String {
    let program = quoted(program);
    format!(
        "[Desktop Entry]\nType=Application\nName=Open Workspace\nIcon=open-workspace\n\
         Exec=\"{program}\" {BACKGROUND}\nX-GNOME-Autostart-enabled=true\n"
    )
}

/// A path within the quotes of a desktop entry, which reads some letters as its own.
fn quoted(program: &Path) -> String {
    program
        .to_string_lossy()
        .chars()
        .fold(String::new(), |mut quoted, letter| {
            match letter {
                '\\' => quoted.push_str(r"\\\\"),
                '"' | '`' | '$' => quoted.extend([r"\\", &letter.to_string()]),
                '%' => quoted.push_str("%%"),
                other => quoted.push(other),
            }
            quoted
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_programs_place_is_written_as_each_system_reads_it() {
        let agent = agent(Path::new("/Applications/R&D/ows-desktop"));
        assert!(agent.contains("<string>/Applications/R&amp;D/ows-desktop</string>"));
        assert!(agent.contains(&format!("<string>{BACKGROUND}</string>")));
        let entry = entry(Path::new("/opt/50% $off/ows-desktop"));
        assert!(
            entry.contains("Exec=\"/opt/50%% \\\\$off/ows-desktop\" --background"),
            "{entry}"
        );
    }
}

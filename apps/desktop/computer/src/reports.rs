//! What the client writes when it ends unexpectedly (decision 0138, item 10): the reason and the calls that led to it.
//! A report stays here until the person has read it and says what becomes of it.

use crate::{home, write_own};
use std::{
    backtrace::Backtrace,
    fs,
    panic::{self, PanicHookInfo},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// The longest report the workspace takes: `DESKTOP_REPORT_LENGTH` of the contract.
pub const LONGEST: usize = 16_000;
/// More than these are of no use to anybody. The oldest go.
const KEPT: usize = 5;
const FOLDER: &str = "reports";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    path: PathBuf,
    pub text: String,
}

impl Report {
    /// Once it was sent, or is not wanted.
    pub fn forget(&self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Watches over this run: whatever makes it end leaves a report in `folder`.
pub fn watch(folder: &Path) {
    let folder = folder.join(FOLDER);
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let trace = Backtrace::force_capture().to_string();
        let _ = keep(&folder, &describe(info, &trace));
        before(info);
    }));
}

/// The client ends as it should. What went wrong in this run did not end it, so nobody is asked about it.
pub fn ended_well(folder: &Path) {
    for path in written(&folder.join(FOLDER)) {
        if name(&path).is_some_and(|(_, run)| run == std::process::id()) {
            let _ = fs::remove_file(path);
        }
    }
}

/// The last report of an earlier run, where one ended unexpectedly. Older ones say nothing more and go.
pub fn left(folder: &Path) -> Option<Report> {
    let mut paths = written(&folder.join(FOLDER));
    paths.retain(|path| name(path).is_some_and(|(_, run)| run != std::process::id()));
    let path = paths.pop()?;
    for older in paths {
        let _ = fs::remove_file(older);
    }
    let text = fs::read_to_string(&path).ok()?;
    Some(Report { path, text })
}

fn describe(info: &PanicHookInfo<'_>, trace: &str) -> String {
    let thread = std::thread::current();
    let text = format!(
        "Open Workspace {} on {} ({})\nThread {}\n{info}\n\n{trace}",
        ows_client::VERSION,
        ows_client::SYSTEM,
        std::env::consts::ARCH,
        thread.name().unwrap_or("without a name"),
    );
    plain(&text, home().as_deref())
}

/// Without the person's own folder, whose path holds their name, and no longer than what can be sent.
fn plain(text: &str, home: Option<&Path>) -> String {
    let home = home.map(|home| home.to_string_lossy().into_owned());
    let mut text = match home.filter(|home| home.len() > 1) {
        Some(home) => text.replace(&home, "~"),
        None => text.to_owned(),
    };
    // The contract counts UTF-16 units, of which a character has two at most, and never more than it has bytes.
    let end = text.floor_char_boundary(LONGEST);
    text.truncate(end);
    text
}

fn keep(folder: &Path, text: &str) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.unwrap_or_default().as_millis();
    let path = folder.join(format!("{now}-{}.txt", std::process::id()));
    // One failure often leads to others. The first says why.
    let of_this_run = |path: &PathBuf| name(path).is_some_and(|(_, run)| run == std::process::id());
    if written(folder).iter().any(of_this_run) {
        return Ok(());
    }
    write_own(&path, text)?;
    let all = written(folder);
    for old in all.iter().take(all.len().saturating_sub(KEPT)) {
        let _ = fs::remove_file(old);
    }
    Ok(())
}

/// When it was written, and by which run.
fn name(path: &Path) -> Option<(u128, u32)> {
    let (at, run) = path.file_stem()?.to_str()?.split_once('-')?;
    Some((at.parse().ok()?, run.parse().ok()?))
}

/// The reports there are, the oldest first.
fn written(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "txt") && name(path).is_some())
        .collect();
    paths.sort_by_key(|path| name(path));
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Folder;

    #[test]
    fn a_report_names_no_person_and_can_be_sent() {
        let text = plain(
            "at /Users/ada/code/x.rs, in /Users/ada/Drive",
            Some(Path::new("/Users/ada")),
        );
        assert_eq!(text, "at ~/code/x.rs, in ~/Drive");
        let long = plain(&"\u{4f60}".repeat(LONGEST), None);
        assert!(long.len() <= LONGEST && long.chars().all(|letter| letter == '\u{4f60}'));
    }

    #[test]
    fn a_run_that_ended_leaves_one_report_and_one_that_went_on_none() {
        let folder = Folder::new("reports");
        let reports = folder.0.join(FOLDER);
        fs::create_dir_all(&reports).unwrap();
        for (at, run) in [(1, 11), (3, 13), (2, 12)] {
            fs::write(
                reports.join(format!("{at}-{run}.txt")),
                format!("run {run}"),
            )
            .unwrap();
        }
        fs::write(reports.join("notes.txt"), "the person's").unwrap();
        // This run failed somewhere and went on.
        keep(&reports, "first").unwrap();
        keep(&reports, "what followed").unwrap();
        assert_eq!(written(&reports).len(), 4);
        ended_well(&folder.0);

        let found = left(&folder.0).unwrap();
        assert_eq!(found.text, "run 13");
        found.forget();
        assert_eq!(left(&folder.0), None, "the older ones went with it");
        assert!(reports.join("notes.txt").exists());
    }

    #[test]
    fn a_failure_is_written_with_its_reason() {
        let folder = Folder::new("failure");
        // The hook is the whole process's: a process of its own fails.
        if std::env::var_os("OWS_FAIL_IN").is_none() {
            let program = std::env::current_exe().unwrap();
            let ended = std::process::Command::new(program)
                .args([
                    "--exact",
                    "reports::tests::a_failure_is_written_with_its_reason",
                ])
                .env("OWS_FAIL_IN", &folder.0)
                .output()
                .unwrap();
            assert!(!ended.status.success());
            let report = left(&folder.0).expect("a report");
            assert!(
                report.text.starts_with("Open Workspace "),
                "{}",
                report.text
            );
            assert!(report.text.contains("the reason"), "{}", report.text);
            return;
        }
        watch(Path::new(&std::env::var_os("OWS_FAIL_IN").unwrap()));
        panic!("the reason");
    }
}

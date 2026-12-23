//! The files a project keeps, each at the version it was linked at: how they are now, and what changed since.

use std::collections::BTreeMap;

use ows_api::{
    Value,
    projects::project_get::{Binding, Project},
};
use ows_client::Api;
use serde::Deserialize;
use serde_json::json;

use crate::goal::Record;

/// A file as it is now. A file the person may not open is missing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub name: String,
    pub kind: String,
    /// The version it has now: a revision of its editor where that keeps them, and else the moment it was saved.
    pub current: i64,
    /// Whether its editor keeps revisions that can be opened.
    pub native: bool,
    pub saved: i64,
    /// Earlier revisions of its editor, the newest first.
    pub older: Vec<i64>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Versions {
    file_name: String,
    file_kind: String,
    versions: Vec<Version>,
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Version {
    content_revision: i64,
    created_at: i64,
    note: Option<String>,
}

/// The number of an editor's revision out of the words that name it.
fn revision(words: &str) -> Option<i64> {
    let (_, number) = words.split_once("collab:")?;
    let digits = number
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>();
    digits.parse().ok().filter(|number| *number > 0)
}
/// The revision a file was linked at, where its editor keeps revisions.
pub fn pin(binding: &Binding) -> Option<i64> {
    let token = binding.pinned_revision.as_deref().and_then(revision);
    binding.pinned_native_revision.or(token)
}

pub fn read(api: &Api, id: &str) -> Option<Source> {
    let input = json!({ "id": id });
    let answer = api.call_value("drive.file.versions", &input).ok()?;
    let versions: Versions = serde_json::from_value(answer).ok()?;
    let newest = versions
        .versions
        .iter()
        .max_by_key(|one| one.content_revision);
    let saved = newest.map(|one| one.created_at).unwrap_or_default();
    let native = api
        .call_value("office.version.current", &input)
        .ok()
        .and_then(|answer| answer["nativeRevision"].as_i64())
        .filter(|number| *number > 0);
    let current = native.or(newest.map(|one| one.content_revision))?;
    let mut older = vec![];
    if native.is_some() {
        // A document begins at its first revision, whatever Drive saved first.
        older.push(1);
        let noted = |one: &Version| one.note.as_deref().and_then(revision);
        older.extend(versions.versions.iter().filter_map(noted));
        older.sort_unstable_by(|a, b| b.cmp(a));
        older.dedup();
        older.retain(|number| *number < current);
    }
    Some(Source {
        name: versions.file_name,
        kind: versions.file_kind,
        current,
        native: native.is_some(),
        saved,
        older,
    })
}
/// Every file of the project the person can open, by its id.
pub fn sources(api: &Api, goal: &Project) -> BTreeMap<String, Source> {
    let mut ids = goal
        .files()
        .iter()
        .map(|binding| binding.resource.id.clone())
        .collect::<Vec<_>>();
    ids.sort();
    ids.dedup();
    let mut all = BTreeMap::new();
    for some in ids.chunks(4) {
        std::thread::scope(|scope| {
            let asked = some
                .iter()
                .map(|id| scope.spawn(move || Some((id.clone(), read(api, id)?))))
                .collect::<Vec<_>>();
            all.extend(
                asked
                    .into_iter()
                    .filter_map(|one| one.join().ok().flatten()),
            );
        });
    }
    all
}

/// How the version that was linked stands to the one there is now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Standing {
    /// The file is linked without a version, or nothing changed since.
    Same,
    /// The file went on. Its editor opens the linked revision by this number.
    Behind(i64),
    /// The file went on, and what was linked is kept with the project only.
    Kept,
}
pub fn standing(binding: &Binding, source: &Source) -> Standing {
    let native = pin(binding);
    match (native, binding.pinned_revision.as_deref()) {
        (None, None) => Standing::Same,
        (Some(number), _) if source.native && number == source.current => Standing::Same,
        (Some(number), _) if source.native => Standing::Behind(number),
        (None, Some(saved)) if !source.native && saved == source.current.to_string() => {
            Standing::Same
        }
        _ => Standing::Kept,
    }
}
/// What linking takes for a file at one of its versions.
pub fn pinned(source: &Source, number: i64) -> Value {
    if source.native {
        json!({ "pinnedRevision": format!("collab:{number}"), "pinnedNativeRevision": number })
    } else {
        json!({ "pinnedRevision": number.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linked_version_is_told_from_the_newest() {
        let mut source = Source {
            current: 5,
            native: true,
            ..Source::default()
        };
        let mut binding = Binding::default();
        assert_eq!(standing(&binding, &source), Standing::Same);
        binding.pinned_revision = Some("collab:5".into());
        assert_eq!(standing(&binding, &source), Standing::Same);
        source.current = 6;
        assert_eq!(standing(&binding, &source), Standing::Behind(5));
        binding.pinned_revision = Some("1700".into());
        (source.native, source.current) = (false, 1700);
        assert_eq!(standing(&binding, &source), Standing::Same);
        source.current = 1800;
        assert_eq!(standing(&binding, &source), Standing::Kept);
    }

    #[test]
    fn an_upload_is_pinned_by_when_it_was_saved() {
        let mut source = Source::default();
        assert_eq!(pinned(&source, 1700), json!({ "pinnedRevision": "1700" }));
        source.native = true;
        let wanted = json!({ "pinnedRevision": "collab:3", "pinnedNativeRevision": 3 });
        assert_eq!(pinned(&source, 3), wanted);
        assert_eq!(revision("Saved as collab:12 by Ada"), Some(12));
    }
}

//! Taking a request's files along: each in the version that was submitted, as Drive downloads it. What was uploaded
//! is its bytes, and what the workspace's editors made is their portable snapshot.

use ows_client::{
    Api,
    api::{Answer, CallError},
    transfer,
};
use ows_ui::files;
use serde_json::{Value, json};
use std::path::Path;

/// The kinds whose versions the editors keep.
const EDITED: [&str; 7] = ["sheet", "doc", "smartdoc", "slide", "base", "board", "pdf"];
/// The release of the editors' SDK a portable snapshot is of, as `platform/core/src/files.ts` says it.
const RELEASE: &str = "1.7.0-alpha.2";

/// A file that may be taken along.
#[derive(Clone)]
pub struct Load {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub version: Option<i64>,
}

pub fn take(api: &Api, folder: &Path, load: &Load) -> Answer<()> {
    let content = transfer::content_of(&load.id);
    if load.kind == "upload" {
        let version = load.version.map(|version| format!("?docVersion={version}"));
        let route = content + &version.unwrap_or_default();
        let to = files::free(folder, &load.name);
        return transfer::download(api, &route, &to, |_, _| true).map(|_| ());
    }
    let data = if EDITED.contains(&load.kind.as_str()) {
        let mut asked = json!({ "id": load.id, "inlineParts": true });
        if let Some(version) = load.version {
            asked["docVersion"] = version.into();
        }
        api.call_value("office.version.snapshot", &asked)?["snapshot"].take()
    } else {
        api.get::<Value>(&content)?
    };
    let portable = json!({ "sdk": RELEASE, "kind": load.kind, "name": load.name, "data": data });
    let to = files::free(folder, &format!("{}.univer.json", load.name));
    let words = serde_json::to_vec_pretty(&portable).unwrap_or_default();
    let failed = |error| CallError::Unreadable(format!("{}: {error}", to.display()));
    std::fs::write(&to, words).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The snapshot opens where Drive's own does only while both name the same release.
    #[test]
    fn names_the_release_the_workspace_names() {
        let files = include_str!("../../../../../platform/core/src/files.ts");
        assert!(files.contains(&format!("UNIVER_RELEASE = \"{RELEASE}\"")));
    }
}

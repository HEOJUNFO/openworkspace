//! Drive of the workspace the client is connected to, as the person who is signed in.
//!
//! The catalog comes from `GET /workspace-api/files`, as the page's does: `drive.file.list` says neither the version
//! of a file's content, nor its size, nor what the person may do with it.

use crate::{
    files::Source,
    names::composed,
    remote::{Arriving, Entry, GoOn, Id, Kept, MINE, Remote, Rights, Sending, Sort, To},
};
use ows_client::{
    Api,
    api::{Answer, CallError},
    steps::{self, Upload},
    transfer::Destination,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    path::Path,
};

pub struct Drive {
    api: Api,
}

impl Drive {
    pub fn new(api: Api) -> Self {
        Self { api }
    }

    fn versions(&self, id: &str) -> Answer<Vec<Version>> {
        let mut answer = self
            .api
            .call_value("drive.file.versions", &json!({ "id": id }))?;
        let mut versions: Vec<Version> = read(answer["versions"].take())?;
        versions.sort_by_key(|version| std::cmp::Reverse(version.content_revision));
        Ok(versions)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Version {
    content_revision: i64,
    content_hash: Option<String>,
}

/// `FileView` of platform/core/src/files.ts, as far as it matters here.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct View {
    id: Id,
    name: String,
    kind: String,
    parent_id: Option<Id>,
    drive_id: Option<Id>,
    created_at: f64,
    modified_at: f64,
    saved_at: Option<f64>,
    trashed_at: Option<f64>,
    #[serde(default)]
    size: f64,
    source: Option<Value>,
    #[serde(default)]
    protected: bool,
    lock: Option<Lock>,
    owner: Owner,
    #[serde(default)]
    capabilities: May,
}
#[derive(Deserialize)]
struct Owner {
    #[serde(default)]
    me: bool,
}
#[derive(Deserialize)]
struct Lock {
    #[serde(default)]
    locked: bool,
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct May {
    can_edit: bool,
    can_create_child: bool,
    can_move: bool,
    can_trash: bool,
    can_download: bool,
}

impl From<View> for Entry {
    fn from(view: View) -> Self {
        let sort = match view.kind.as_str() {
            "folder" | "project" => Sort::Folder,
            // The bytes of a mounted file are its source's, which says nothing when they change.
            "upload" if view.source.is_none() => Sort::File,
            kind => Sort::Document(kind.to_owned()),
        };
        let top = view.owner.me && view.drive_id.is_none();
        let kept_there = match sort {
            Sort::File if view.protected => Some(Kept::Protected),
            Sort::File if !view.capabilities.can_download => Some(Kept::NoCopies),
            _ => None,
        };
        Self {
            parent: view.parent_id.or_else(|| top.then(|| MINE.to_owned())),
            revision: match sort {
                Sort::File => view.saved_at.unwrap_or(view.created_at) as i64,
                _ => 0,
            },
            id: view.id,
            name: view.name,
            sort,
            size: view.size as u64,
            modified_ms: view.modified_at as i64,
            rights: Rights {
                edit: view.capabilities.can_edit,
                add: view.capabilities.can_create_child,
                shift: view.capabilities.can_move,
                trash: view.capabilities.can_trash,
                locked: view.lock.is_some_and(|lock| lock.locked),
            },
            kept_there,
            trashed: view.trashed_at.is_some(),
        }
    }
}

fn read<T: for<'a> Deserialize<'a>>(answer: Value) -> Answer<T> {
    serde_json::from_value(answer).map_err(|error| CallError::Unreadable(error.to_string()))
}

fn sending(upload: Upload) -> Sending {
    Sending {
        last: upload.last(),
        upload: upload.id,
        file: upload.file_id,
        size: upload.size,
        offset: upload.offset,
        part: upload.part_size,
        finished: upload.finished,
    }
}

/// An id of Drive in a path of the workspace: letters, digits and dashes.
fn plain(id: &str) -> String {
    id.chars()
        .filter(|letter| letter.is_ascii_alphanumeric() || "-_".contains(*letter))
        .collect()
}

impl Remote for Drive {
    fn address(&self) -> String {
        self.api.address().to_string()
    }

    fn list(&self) -> Answer<Vec<Entry>> {
        let views: Vec<View> = self.api.get("/workspace-api/files")?;
        Ok(views.into_iter().map(Entry::from).collect())
    }

    fn one(&self, id: &str) -> Answer<Option<Entry>> {
        match self
            .api
            .get::<View>(&format!("/workspace-api/files/{}", plain(id)))
        {
            Ok(view) => Ok(Some(view.into())),
            Err(CallError::Refused(refused)) if refused.status == 404 => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn hash(&self, id: &str, revision: i64) -> Answer<Option<String>> {
        let versions = self.versions(id)?;
        Ok(versions
            .into_iter()
            .find(|version| version.content_revision == revision)
            .and_then(|version| version.content_hash))
    }

    fn revision_of(&self, id: &str, sha256: &str) -> Answer<Option<i64>> {
        let versions = self.versions(id)?;
        Ok(versions
            .into_iter()
            .find(|version| version.content_hash.as_deref() == Some(sha256))
            .map(|version| version.content_revision))
    }

    fn follows(&self, id: &str, revision: i64, seen: i64) -> Answer<bool> {
        let versions = self.versions(id)?;
        let before = versions
            .iter()
            .find(|version| version.content_revision < revision);
        Ok(before.is_none_or(|version| version.content_revision <= seen))
    }

    fn fetch(
        &self,
        id: &str,
        from: u64,
        begin: &mut dyn FnMut(Arriving) -> bool,
        out: &mut dyn Write,
        go_on: GoOn,
    ) -> Answer<bool> {
        let Some(mut content) = steps::content(&self.api, id, from)? else {
            return Ok(false);
        };
        let arriving = Arriving {
            revision: content.revision.unwrap_or_default(),
            length: content.length,
        };
        if content.from != from || !begin(arriving) {
            return Ok(false);
        }
        let (mut part, mut had) = (vec![0u8; 256 * 1024], from);
        loop {
            let read = content
                .bytes
                .read(&mut part)
                .map_err(|_| CallError::Offline)?;
            if read == 0 {
                break;
            }
            // The caller's own writer says why it cannot take more.
            if out.write_all(&part[..read]).is_err() {
                return Ok(false);
            }
            had += read as u64;
            if !go_on(had) {
                return Ok(false);
            }
        }
        if content.length.is_some_and(|length| length != had) {
            return Err(CallError::Offline);
        }
        Ok(true)
    }

    fn send_begin(&self, to: &To, size: u64, sha256: &str) -> Answer<Sending> {
        let to = match to {
            To::File(id) => Destination {
                file: Some(id.clone()),
                ..Destination::default()
            },
            To::New { folder, name } => Destination {
                name: Some(composed(name)),
                folder: (folder != MINE).then(|| folder.clone()),
                media_type: mime_guess::from_path(Path::new(name))
                    .first()
                    .map(|kind| kind.essence_str().to_owned()),
                ..Destination::default()
            },
        };
        Upload::begin(&self.api, &to, size, sha256).map(sending)
    }

    fn send_again(&self, upload: &str) -> Answer<Sending> {
        Upload::again(&self.api, upload).map(sending)
    }

    fn send(
        &self,
        kept: &mut Sending,
        from: &mut dyn Source,
        until: u64,
        go_on: GoOn,
    ) -> Answer<bool> {
        let mut upload = Upload {
            id: kept.upload.clone(),
            size: kept.size,
            offset: kept.offset,
            part_size: kept.part,
            finished: kept.finished,
            file_id: kept.file.clone(),
        };
        let sent = upload.send(&self.api, from, until, go_on);
        (kept.offset, kept.finished) = (upload.offset, upload.finished);
        sent
    }

    fn send_end(&self, upload: &str) {
        // Drive gives it up by itself after a week.
        let _ = Upload::give_up(&self.api, upload);
    }

    fn make_folder(&self, folder: &str, name: &str) -> Answer<Entry> {
        let mut input = json!({ "name": composed(name) });
        if folder != MINE {
            input["folder"] = folder.into();
        }
        let made = self.api.call_value("drive.folder.create", &input)?;
        let id: Id = read(made["id"].clone())?;
        self.one(&id)?
            .ok_or_else(|| CallError::Unreadable("a new folder that is not there".into()))
    }

    fn shift(&self, id: &str, name: Option<&str>, folder: Option<&str>) -> Answer<Entry> {
        let mut input = json!({ "id": id });
        if let Some(name) = name {
            input["name"] = composed(name).into();
        }
        if let Some(folder) = folder {
            input["folder"] = (folder != MINE).then_some(folder).into();
        }
        self.api.call_value("drive.file.update", &input)?;
        self.one(id)?
            .ok_or_else(|| CallError::Unreadable("a moved file that is not there".into()))
    }

    fn trash(&self, id: &str) -> Answer<()> {
        self.api
            .call_value("drive.file.trash", &json!({ "id": id }))
            .map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(view: Value) -> Entry {
        serde_json::from_value::<View>(view).unwrap().into()
    }

    #[test]
    fn a_file_of_the_catalog_says_what_can_be_done_with_it() {
        let all = json!({ "canEdit": true, "canCreateChild": true, "canMove": true, "canTrash": true, "canDownload": true });
        let file = |change: Value| {
            let mut view = json!({ "id": "f", "name": "Plan.pdf", "kind": "upload", "parentId": null, "createdAt": 5, "modifiedAt": 9,
                "savedAt": 7, "size": 12, "owner": { "id": "ada", "me": true }, "role": "manager", "capabilities": all });
            for (key, value) in change.as_object().unwrap() {
                view[key] = value.clone();
            }
            entry(view)
        };
        let mine = file(json!({}));
        assert_eq!((mine.sort, mine.revision, mine.size), (Sort::File, 7, 12));
        assert_eq!(mine.parent.as_deref(), Some(MINE));
        assert!(mine.rights.edit && !mine.rights.locked && mine.kept_there.is_none());
        let others = file(json!({ "owner": { "id": "grace" } }));
        assert_eq!(others.parent, None);
        assert_eq!(
            file(json!({ "protected": true })).kept_there,
            Some(Kept::Protected)
        );
        assert_eq!(
            file(json!({ "capabilities": {} })).kept_there,
            Some(Kept::NoCopies)
        );
        assert!(file(json!({ "lock": { "locked": true } })).rights.locked);
        let sheet = file(json!({ "kind": "sheet" }));
        assert_eq!(
            (sheet.sort, sheet.revision),
            (Sort::Document("sheet".into()), 0)
        );
        let mounted = file(json!({ "source": { "provider": "nextcloud" } }));
        assert_eq!(mounted.sort, Sort::Document("upload".into()));
        assert_eq!(file(json!({ "kind": "project" })).sort, Sort::Folder);
    }
}

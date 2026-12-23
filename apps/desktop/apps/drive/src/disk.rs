//! Drive's files and the computer's: which files a drop or a choice holds, how a name of the workspace is written on
//! the disk, where downloads go, and the bytes on their way.

use crate::{
    Drive,
    file::{File, becomes},
    transfers::{Job, Made, Progress, Way},
};
use gpui::{App, Context, IntoElement, PathPromptOptions, Window, div, prelude::*, px};
use gpui_component::{WindowExt, button::Button};
use ows_api::drive::{FolderCreate, FolderCreateInput};
use ows_client::{
    Api, CallError,
    transfer::{self, Destination},
};
use ows_ui::{
    Answer, Calls, Named, Words, Workspace,
    parts::{Ask, column, row, toast_problem},
    work,
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

/// The version the page writes into a downloaded document, so that both make the same file: `UNIVER_RELEASE` of
/// platform/core/src/files.ts.
const RELEASE: &str = "1.7.0-alpha.2";
/// The folder downloads go to, among the client's choices.
const DOWNLOADS: &str = "downloads folder";
/// Whether Office files become documents of the workspace as they are sent, among the choices too.
pub const CONVERTS: &str = "convert uploads";
/// What a system leaves in folders for itself. Names that begin with a dot are left out as well, as on the page.
const LEFT_OUT: [&str; 2] = ["Thumbs.db", "desktop.ini"];

/// Files of the computer, with the folders they are in under the one that was chosen.
#[derive(Debug, Default, PartialEq)]
struct Local {
    folders: Vec<Vec<String>>,
    files: Vec<LocalFile>,
}
#[derive(Clone, Debug, PartialEq)]
struct LocalFile {
    path: PathBuf,
    within: Vec<String>,
    name: String,
    bytes: u64,
}

/// Looks through what was dropped or chosen. A link is not followed: it may lead in a circle, or out of the folder.
fn local(paths: &[PathBuf]) -> Local {
    fn look(path: &Path, within: &[String], out: &mut Local) {
        let Some(name) = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            return;
        };
        let Ok(about) = fs::symlink_metadata(path) else {
            return;
        };
        if LEFT_OUT.contains(&name.as_str()) || name.starts_with('.') || about.is_symlink() {
            return;
        }
        if about.is_dir() {
            let mut inside = within.to_vec();
            inside.push(name);
            out.folders.push(inside.clone());
            let mut entries: Vec<_> = fs::read_dir(path)
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| entry.path())
                .collect();
            entries.sort();
            for entry in entries {
                look(&entry, &inside, out);
            }
        } else if about.is_file() {
            out.files.push(LocalFile {
                path: path.to_owned(),
                within: within.to_vec(),
                name,
                bytes: about.len(),
            });
        }
    }
    let mut out = Local::default();
    for path in paths {
        look(path, &[], &mut out);
    }
    out
}

/// What to do with a name that is there already.
#[derive(Clone, Copy, PartialEq)]
enum Taken {
    KeepBoth,
    Replace,
    Skip,
}

/// A name of the workspace as the computer can write it. It never leads out of the folder it is put in.
pub fn name_on_disk(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|letter| match letter {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            letter if letter.is_control() => '_',
            letter => letter,
        })
        .take(200)
        .collect();
    let name = name.trim().trim_end_matches('.');
    if name.is_empty() {
        "_".to_owned()
    } else {
        name.to_owned()
    }
}

/// A path that is free: `Plan (1).pdf` where there is a `Plan.pdf`.
pub fn free_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_owned();
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let stem = crate::file::stem(&name);
    let end = &name[stem.len()..];
    (1..)
        .map(|count| path.with_file_name(format!("{stem} ({count}){end}")))
        .find(|path| !path.exists())
        .expect("there is always another number")
}

/// Where downloads go: the folder the person chose, or the system's.
pub fn downloads(cx: &App) -> PathBuf {
    let chosen: Option<PathBuf> = Workspace::of(cx).store.choice(DOWNLOADS);
    chosen.filter(|folder| folder.is_dir()).unwrap_or_else(|| {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
        PathBuf::from(home.unwrap_or_default()).join("Downloads")
    })
}

/// Fetches a file into a folder that may have to be made first. A document the workspace keeps itself comes as the
/// page's portable copy of it.
pub fn fetch(api: &Api, file: &File, folder: &Path, progress: &Progress) -> Answer<Option<Made>> {
    let failed = |error: std::io::Error| CallError::Unreadable(error.to_string());
    fs::create_dir_all(folder).map_err(failed)?;
    let route = transfer::content_of(&file.id);
    let name = name_on_disk(&file.name);
    let path = if file.kind == "upload" {
        let path = free_path(&folder.join(name));
        let whole = transfer::download(api, &route, &path, |had, total| {
            progress.at(had, total.unwrap_or_default())
        })?;
        if !whole {
            return Ok(None);
        }
        path
    } else {
        let data: Value = api.get(&route)?;
        if !progress.at(0, 0) {
            return Ok(None);
        }
        let copy = json!({ "sdk": RELEASE, "kind": file.kind, "name": file.name, "data": data });
        let path = free_path(&folder.join(format!("{name}.univer.json")));
        let text = serde_json::to_vec_pretty(&copy).expect("a value is plain data");
        fs::write(&path, text).map_err(failed)?;
        path
    };
    Ok(Some(Made {
        file: Some(file.id.clone()),
        path: Some(path),
    }))
}

impl Drive {
    pub fn choose_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.choose(false, window, cx);
    }
    pub fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.choose(true, window, cx);
    }
    fn choose(&mut self, folders: bool, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: !folders,
            directories: folders,
            multiple: true,
            prompt: None,
        });
        let folder = self.folder().map(|folder| folder.id.clone());
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await {
                let _ = this.update_in(cx, |this, window, cx| {
                    this.upload(paths, folder, window, cx);
                });
            }
        })
        .detach();
    }

    /// Asks for the folder downloads go to from now on.
    pub fn choose_downloads(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(folder) = paths.first()
            {
                let _ = this.update(cx, |_, cx| {
                    Workspace::of(cx).store.choose(DOWNLOADS, folder);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Sends files and whole folders into a folder. Names that are there already are asked about, once for all.
    pub fn upload(
        &mut self,
        paths: Vec<PathBuf>,
        folder: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let read = work::aside(move || local(&paths));
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(local) = read.await {
                let _ = this.update_in(cx, |this, window, cx| {
                    this.ask_about_names(local, folder, window, cx);
                });
            }
        })
        .detach();
    }

    fn ask_about_names(
        &mut self,
        local: Local,
        folder: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if local.files.is_empty() && local.folders.is_empty() {
            return self.say("drive.nothingToUpload", window, cx);
        }
        let taken: Vec<String> = self
            .files()
            .map(|files| {
                let names = local
                    .files
                    .iter()
                    .filter(|file| file.within.is_empty())
                    .map(|file| &file.name);
                let folders = local.folders.iter().filter_map(|folder| match &folder[..] {
                    [name] => Some(name),
                    _ => None,
                });
                names
                    .chain(folders)
                    .filter(|name| files.taken(name, folder.as_deref()).is_some())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if taken.is_empty() {
            return self.send(local, folder, Taken::KeepBoth, window, cx);
        }
        let names = taken.iter().take(5).cloned().collect::<Vec<_>>().join("\n");
        let lead = cx.text_with("drive.taken.lead", &[("count", taken.len().into())]);
        let ask = Ask::new(
            cx.text("drive.taken.title"),
            cx.text("drive.taken.keepBoth"),
        );
        let view = cx.entity();
        let local = std::rc::Rc::new(std::cell::RefCell::new(Some((local, folder))));
        let act = move |how: Taken, window: &mut Window, cx: &mut App| {
            if let Some((local, folder)) = local.borrow_mut().take() {
                view.update(cx, |this, cx| this.send(local, folder, how, window, cx));
            }
        };
        let also = act.clone();
        ask.open(
            move |_, cx| {
                let button = |id: &'static str, text: &str, how: Taken| {
                    let act = also.clone();
                    Button::new(id)
                        .outline()
                        .label(cx.text(text))
                        .on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            act(how, window, cx);
                        })
                        .named(id)
                };
                column()
                    .gap(px(12.))
                    .child(lead.clone())
                    .child(div().line_height(px(22.)).child(names.clone()))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(button(
                                "taken-replace",
                                "drive.taken.replace",
                                Taken::Replace,
                            ))
                            .child(button("taken-skip", "drive.taken.skip", Taken::Skip)),
                    )
                    .into_any_element()
            },
            move |window, cx| {
                act(Taken::KeepBoth, window, cx);
                true
            },
            window,
            cx,
        );
    }

    /// Makes the folders, then sends the files into them.
    fn send(
        &mut self,
        mut local: Local,
        folder: Option<String>,
        how: Taken,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(files) = self.files() else {
            return;
        };
        let there = |name: &str| files.taken(name, folder.as_deref());
        // Folders and files that are there already, by the way to them, and the names new ones get instead.
        let mut known: HashMap<Vec<String>, String> = HashMap::new();
        let mut renamed: HashMap<String, String> = HashMap::new();
        let mut skipped: HashSet<String> = HashSet::new();
        let mut over: HashMap<String, String> = HashMap::new();
        for top in local.folders.iter().filter(|folder| folder.len() == 1) {
            let Some(taken) = there(&top[0]) else {
                continue;
            };
            match how {
                Taken::Skip => drop(skipped.insert(top[0].clone())),
                Taken::Replace if taken.is_folder() => {
                    known.insert(top.clone(), taken.id.clone());
                    // What is in it already is replaced as well, as far down as it goes.
                    let mut folders = vec![(top.clone(), taken.id.clone())];
                    while let Some((way, id)) = folders.pop() {
                        for file in files.children(&id).filter(|file| file.trashed_at.is_none()) {
                            let mut way = way.clone();
                            way.push(file.name.clone());
                            if file.is_folder() {
                                known.insert(way.clone(), file.id.clone());
                                folders.push((way, file.id.clone()));
                            } else if file.kind == "upload" {
                                over.insert(way.join("/"), file.id.clone());
                            }
                        }
                    }
                }
                _ => {
                    renamed.insert(top[0].clone(), files.free_name(&top[0], folder.as_deref()));
                }
            }
        }
        for file in local.files.iter().filter(|file| file.within.is_empty()) {
            let Some(taken) = there(&file.name) else {
                continue;
            };
            match how {
                Taken::Skip => drop(skipped.insert(file.name.clone())),
                // Only bytes can take the place of bytes: a document of the workspace stays.
                Taken::Replace if taken.kind == "upload" => {
                    over.insert(file.name.clone(), taken.id.clone());
                }
                _ => {
                    renamed.insert(
                        file.name.clone(),
                        files.free_name(&file.name, folder.as_deref()),
                    );
                }
            }
        }
        local.folders.retain(|way| !skipped.contains(&way[0]));
        local
            .files
            .retain(|file| !skipped.contains(file.within.first().unwrap_or(&file.name)));
        let transfers = self.transfers.clone();
        let converts = Workspace::of(cx).store.choice(CONVERTS).unwrap_or(false);
        cx.work_in(
            window,
            move |api| {
                let mut ids = known;
                for way in &local.folders {
                    if ids.contains_key(way) {
                        continue;
                    }
                    let name = way.last().expect("a folder has a name");
                    let top = way.len() == 1;
                    let input = FolderCreateInput {
                        name: renamed.get(name).filter(|_| top).unwrap_or(name).to_owned(),
                        folder: if top {
                            folder.clone()
                        } else {
                            ids.get(&way[..way.len() - 1]).cloned()
                        },
                        project: None,
                    };
                    ids.insert(way.clone(), api.call::<FolderCreate>(&input)?.id);
                }
                let jobs = local.files.into_iter().map(|file| {
                    let mut way = file.within.clone();
                    way.push(file.name.clone());
                    let top = file.within.is_empty();
                    let replaced = over.get(&way.join("/")).cloned();
                    let name = renamed
                        .get(&file.name)
                        .filter(|_| top)
                        .unwrap_or(&file.name)
                        .to_owned();
                    let kind = becomes(&file.name).filter(|_| converts && replaced.is_none());
                    let destination = Destination {
                        name: replaced.is_none().then(|| match kind {
                            Some(_) => crate::file::stem(&name).to_owned(),
                            None => name.clone(),
                        }),
                        folder: match (&replaced, top) {
                            (Some(_), _) => None,
                            (None, true) => folder.clone(),
                            (None, false) => ids.get(&file.within).cloned(),
                        },
                        media_type: media_type(&file.name).map(str::to_owned),
                        file: replaced,
                        import_name: kind.map(|_| file.name.clone()),
                        kind: kind.map(str::to_owned),
                    };
                    Job {
                        way: Way::Up,
                        name,
                        bytes: file.bytes,
                        work: Arc::new(move |api, progress| {
                            let id =
                                transfer::upload(&api, &file.path, &destination, |had, all| {
                                    progress.at(had, all)
                                })?;
                            Ok(id.map(|id| Made {
                                file: Some(id),
                                path: Some(file.path.clone()),
                            }))
                        }),
                    }
                });
                Ok(jobs.collect::<Vec<_>>())
            },
            move |this, answer: Answer<Vec<Job>>, window, cx| {
                match answer {
                    Ok(jobs) if jobs.is_empty() => {}
                    Ok(jobs) => {
                        let begun = transfers.update(cx, |transfers, cx| transfers.begin(jobs, cx));
                        // One file alone is chosen once it is there.
                        if let [id] = begun[..] {
                            this.awaited = Some(id);
                        }
                    }
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
    }
}

/// The media type of a file by its name, for those the workspace and its previews tell apart.
fn media_type(name: &str) -> Option<&'static str> {
    Some(match crate::file::extension(name).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "heic" => "image/heic",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "m4a" => "audio/mp4",
        "flac" => "audio/flac",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "json" => "application/json",
        "csv" => "text/csv",
        "tsv" => "text/tab-separated-values",
        "md" => "text/markdown",
        "html" | "htm" => "text/html",
        "txt" | "log" => "text/plain",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "doc" => "application/msword",
        "xls" => "application/vnd.ms-excel",
        "ppt" => "application/vnd.ms-powerpoint",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_never_leads_out_of_its_folder() {
        assert_eq!(name_on_disk("../../etc/passwd"), ".._.._etc_passwd");
        assert_eq!(name_on_disk(".."), "_");
        assert_eq!(name_on_disk(" a:b?.txt "), "a_b_.txt");
        assert_eq!(name_on_disk("\u{0}"), "_");
        assert_eq!(name_on_disk("Plan.v2.docx"), "Plan.v2.docx");
    }

    #[test]
    fn a_folder_is_looked_through_without_following_links() {
        let folder = std::env::temp_dir().join(format!("ows-drive-{}", std::process::id()));
        fs::create_dir_all(folder.join("top/in")).unwrap();
        for file in ["top/a.txt", "top/in/b.txt", "top/.DS_Store"] {
            fs::write(folder.join(file), "words").unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink("/", folder.join("top/root")).unwrap();
        let found = local(&[folder.join("top")]);
        let taken = free_path(&folder.join("top/a.txt"));
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(
            found.folders,
            [vec!["top".to_owned()], vec!["top".into(), "in".into()]]
        );
        let names: Vec<_> = found.files.iter().map(|file| &file.name[..]).collect();
        assert_eq!(names, ["a.txt", "b.txt"]);
        assert_eq!(found.files[1].within, ["top", "in"]);
        assert!(taken.ends_with("a (1).txt"));
    }

    #[test]
    fn a_downloaded_document_names_the_pages_release() {
        let page = include_str!("../../../../../platform/core/src/files.ts");
        assert!(page.contains(&format!("UNIVER_RELEASE = \"{RELEASE}\"")));
    }
}

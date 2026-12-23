//! What a person does to files: each change shows at once, is sent, and says what came of it, with a way back where
//! there is one. A change that is refused takes back what was shown, and says the workspace's reason.

use crate::{
    Drive,
    disk::{downloads, fetch, free_path, name_on_disk},
    file::File,
    go,
    place::Place,
    transfers::{Job, Way},
};
use gpui::{App, ClipboardItem, Context, SharedString, Window, div, prelude::*};
use gpui_component::{
    Sizable, WindowExt,
    button::Button,
    input::{Input, InputState, SelectAll},
    notification::Notification,
};
use ows_api::drive::{DriveCreate, DriveCreateInput, FolderCreate, FolderCreateInput};
use ows_api::forms::{FormCreate, FormCreateInput};
use ows_ui::{
    Answer, Calls, Named, Route, When, Words, Workspace, open,
    parts::{Ask, confirm, field, toast, toast_problem},
    texts::Given,
    workspace::open_in_browser,
};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc};

type Undo = Arc<dyn Fn(&mut Drive, &mut Window, &mut Context<Drive>)>;

/// The page's own view of a file, for what is not here.
pub fn open_in_the_browser(file: &File, cx: &App) {
    open_in_browser(&Route::of(["file", &file.id]), cx);
}

fn path_of(id: &str) -> String {
    format!("/workspace-api/files/{}", ows_ui::route::encode(id))
}

impl Drive {
    pub fn say(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = cx.text(id);
        toast(text, window, cx);
    }

    /// Says what was done, with a button that takes it back.
    fn say_with_undo(
        &self,
        text: SharedString,
        undo: Undo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity().downgrade();
        let note = Notification::success(text)
            .action(move |_, _, cx| {
                let (view, undo) = (view.clone(), undo.clone());
                Button::new("undo")
                    .small()
                    .label(cx.text("drive.undo"))
                    .on_click(cx.listener(move |note, _, window, cx| {
                        note.dismiss(window, cx);
                        let undo = undo.clone();
                        let _ = view.update(cx, |this, cx| undo(this, window, cx));
                    }))
                    .named("undo")
            })
            // One that waits for an answer would stay for good.
            .autohide(true);
        window.push_notification(note, cx);
    }

    /// Sends a change of each file, one after the other, and says what came of it. A refusal stops the rest.
    fn change(
        &mut self,
        changes: Vec<(String, Value)>,
        said: SharedString,
        undo: Option<Undo>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.work_in(
            window,
            move |api| {
                changes
                    .iter()
                    .try_for_each(|(id, change)| api.patch::<Value>(&path_of(id), change).map(drop))
            },
            move |this, answer: Answer<()>, window, cx| {
                match (answer, undo) {
                    (Ok(()), Some(undo)) => this.say_with_undo(said, undo, window, cx),
                    (Ok(()), None) if !said.is_empty() => toast(said, window, cx),
                    (Ok(()), None) => {}
                    (Err(error), _) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
    }

    /// "File moved" of one, "3 items moved" of several.
    fn count_text(&self, files: &[File], one: &str, several: &str, cx: &App) -> SharedString {
        if files.len() == 1 {
            cx.text(one)
        } else {
            cx.text_with(several, &[("count", files.len().into())])
        }
    }

    pub fn star(
        &mut self,
        files: Vec<File>,
        starred: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ids = ids(&files);
        self.alter(&ids, |file| file.starred = Some(starred), cx);
        let said = cx.text(if starred {
            "drive.addedToStarred"
        } else {
            "drive.removedFromStarred"
        });
        self.change(
            each(&ids, |_| json!({ "starred": starred })),
            said,
            None,
            window,
            cx,
        );
    }

    pub fn trash(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        if files.is_empty() || !files.iter().all(|file| file.capabilities.can_trash) {
            return self.say("drive.askForAccess", window, cx);
        }
        let now = cx.clock().now().timestamp().as_millisecond();
        let ids = ids(&files);
        self.alter(&ids, |file| file.trashed_at = Some(now as f64), cx);
        let one = if files[0].is_folder() {
            "drive.folderMovedToTrash"
        } else {
            "drive.fileMovedToTrash"
        };
        let said = self.count_text(&files, one, "drive.itemsMovedToTrash", cx);
        let undo: Undo = Arc::new(move |this, window, cx| {
            this.restore(files.clone(), window, cx);
        });
        self.change(
            each(&ids, |_| json!({ "trashedAt": now })),
            said,
            Some(undo),
            window,
            cx,
        );
    }

    pub fn restore(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        let ids = ids(&files);
        self.alter(&ids, |file| file.trashed_at = None, cx);
        let said = self.count_text(&files, "drive.fileRestored", "drive.itemsRestored", cx);
        self.change(
            each(&ids, |_| json!({ "trashedAt": null })),
            said,
            None,
            window,
            cx,
        );
    }

    pub fn ask_to_delete(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(first) = files.first() else {
            return;
        };
        if !files.iter().all(|file| file.capabilities.can_delete) {
            return self.say("drive.askForAccess", window, cx);
        }
        let given: [(&str, Given); 2] = [
            ("name", (&first.name).into()),
            ("count", files.len().into()),
        ];
        let view = cx.entity();
        confirm(
            cx.text("drive.deleteForeverAsk"),
            cx.text_with(
                if files.len() == 1 {
                    "drive.deleteForeverLead"
                } else {
                    "drive.deleteForeverLeads"
                },
                &given,
            ),
            cx.text("drive.deleteForever"),
            true,
            move |window, cx| {
                view.update(cx, |this, cx| this.delete(files.clone(), window, cx));
            },
            window,
            cx,
        );
    }

    fn delete(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        let said = self.count_text(&files, "drive.fileDeleted", "drive.itemsDeletedForever", cx);
        let ids = ids(&files);
        cx.work_in(
            window,
            move |api| {
                ids.iter()
                    .try_for_each(|id| api.delete::<Value>(&path_of(id)).map(drop))
            },
            move |this, answer: Answer<()>, window, cx| {
                match answer {
                    Ok(()) => toast(said, window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.turn += 1;
                this.read(cx);
            },
        );
    }

    /// Moves files into a folder, or to the top of the person's own files.
    pub fn move_to(
        &mut self,
        files: Vec<File>,
        folder: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let inside = self.files().is_some_and(|all| {
            folder.as_deref().is_some_and(|folder| {
                files.iter().any(|file| {
                    file.id == folder
                        || all
                            .get(folder)
                            .is_some_and(|into| all.is_inside(into, &file.id))
                })
            })
        });
        if inside {
            return self.say("drive.notIntoItself", window, cx);
        }
        let files: Vec<File> = files
            .into_iter()
            .filter(|file| file.parent_id != folder)
            .collect();
        if files.is_empty() {
            return;
        }
        let ids = ids(&files);
        self.choice.clear();
        self.alter(&ids, |file| file.parent_id = folder.clone(), cx);
        let said = self.count_text(&files, "drive.fileMoved", "drive.itemsMoved", cx);
        let undo: Undo = Arc::new(move |this, window, cx| {
            let changes = files
                .iter()
                .map(|file| (file.id.clone(), json!({ "parentId": file.parent_id })))
                .collect();
            for file in &files {
                let back = file.parent_id.clone();
                this.alter(
                    std::slice::from_ref(&file.id),
                    move |file| file.parent_id = back.clone(),
                    cx,
                );
            }
            this.change(changes, "".into(), None, window, cx);
        });
        self.change(
            each(&ids, |_| json!({ "parentId": folder })),
            said,
            Some(undo),
            window,
            cx,
        );
    }

    pub fn rename(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let id = file.id.clone();
        let ask = Ask::new(cx.text("drive.rename"), cx.text("drive.rename"));
        ask_name(
            ask,
            cx.text("drive.name.label"),
            file.name.clone(),
            move |this, name, window, cx| {
                this.alter(
                    std::slice::from_ref(&id),
                    |file| file.name = name.clone(),
                    cx,
                );
                let changes = vec![(id.clone(), json!({ "name": name }))];
                this.change(changes, "".into(), None, window, cx);
            },
            window,
            cx,
        );
    }

    pub fn copy(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let name = cx.text_with("drive.copyOf", &[("name", (&file.name).into())]);
        let route = format!("{}/copy", path_of(&file.id));
        cx.work_in(
            window,
            move |api| api.post::<Value>(&route, &json!({ "name": name })),
            |this, answer, window, cx| {
                match answer {
                    Ok(_) => this.say("drive.fileCopied", window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
    }

    pub fn copy_link(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        let address = Workspace::of(cx).api.address().to_string();
        let link = format!("{address}/d/{}", file.id);
        cx.write_to_clipboard(ClipboardItem::new_string(link));
        self.say("drive.linkCopied", window, cx);
    }

    pub fn new_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self.folder().map(|folder| folder.id.clone());
        let ask = Ask::new(cx.text("drive.newFolder"), cx.text("drive.create"));
        ask_name(
            ask,
            cx.text("drive.name.label"),
            cx.text("drive.untitled.folder").to_string(),
            move |_, name, window, cx| {
                let input = FolderCreateInput {
                    folder: folder.clone(),
                    name,
                    project: None,
                };
                cx.call_in::<FolderCreate>(window, input, |this, answer, window, cx| {
                    match answer {
                        Ok(folder) => {
                            this.wanted = Some(folder.id);
                            this.say("drive.folderCreated", window, cx);
                        }
                        Err(error) => toast_problem(&error, window, cx),
                    }
                    this.read(cx);
                });
            },
            window,
            cx,
        );
    }

    pub fn new_drive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ask = Ask::new(cx.text("drive.newProject"), cx.text("drive.create"));
        ask_name(
            ask,
            cx.text("drive.name.label"),
            String::new(),
            |_, name, window, cx| {
                let input = DriveCreateInput {
                    name,
                    ..Default::default()
                };
                cx.call_in::<DriveCreate>(window, input, |this, answer, window, cx| {
                    match answer {
                        Ok(drive) => {
                            this.say("drive.projectCreated", window, cx);
                            go(&Place::Folder(drive.id), window, cx);
                        }
                        Err(error) => toast_problem(&error, window, cx),
                    }
                    this.read(cx);
                });
            },
            window,
            cx,
        );
    }

    /// Makes an empty file of a kind where the person is, and opens it.
    pub fn make(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self.folder().map(|folder| folder.id.clone());
        let name = cx.text(&format!("drive.untitled.{kind}")).to_string();
        cx.work_in(
            window,
            move |api| {
                if kind == "form" {
                    let input = FormCreateInput {
                        title: name,
                        folder: Some(folder),
                        ..Default::default()
                    };
                    return api.call::<FormCreate>(&input).map(|form| form.id);
                }
                let input = json!({ "kind": kind, "name": name, "parentId": folder });
                api.post::<File>("/workspace-api/files", &input)
                    .map(|file| file.id)
            },
            |this, answer, window, cx| {
                match answer {
                    Ok(id) => open(Route::of(["file", &id]), window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                this.read(cx);
            },
        );
    }

    /// Tells the workspace that a file is opened: it keeps when each was opened last.
    pub fn mark_opened(&mut self, file: &File, cx: &mut Context<Self>) {
        let now = cx.clock().now().timestamp().as_millisecond();
        let id = file.id.clone();
        cx.work(
            move |api| api.patch::<Value>(&path_of(&id), &json!({ "openedAt": now })),
            // It is no matter for the person when this alone does not work.
            |this, answer, cx| {
                if answer.is_ok() {
                    this.read(cx);
                }
            },
        );
    }

    /// Opens a file in the app of its kind.
    pub fn open_document(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_opened(file, cx);
        open(Route::of(["file", &file.id]), window, cx);
    }

    /// Fetches files to the computer. A folder becomes a folder, with everything in it.
    pub fn download(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(all) = self.files() else {
            return;
        };
        let into = downloads(cx);
        let mut wanted: Vec<(File, PathBuf)> = vec![];
        for file in &files {
            let (inside, mut folders) = (into.join(name_on_disk(&file.name)), vec![]);
            if !file.is_folder() {
                wanted.push((file.clone(), into.clone()));
                continue;
            }
            folders.push((file.id.clone(), free_path(&inside)));
            while let Some((id, at)) = folders.pop() {
                for file in all.children(&id).filter(|file| file.trashed_at.is_none()) {
                    if file.is_folder() {
                        folders.push((file.id.clone(), at.join(name_on_disk(&file.name))));
                    } else {
                        wanted.push((file.clone(), at.clone()));
                    }
                }
            }
        }
        // A form, a site or a flow has no file of its own, and what is protected leaves in no way.
        let jobs: Vec<Job> = wanted
            .into_iter()
            .filter(|(file, _)| {
                file.capabilities.can_download
                    && !file.is_protected()
                    && !["form", "site", "flow"].contains(&file.kind.as_str())
            })
            .map(|(file, folder)| Job {
                way: Way::Down,
                name: file.name.clone(),
                bytes: file.bytes().max(0) as u64,
                work: Arc::new(move |api, progress| fetch(&api, &file, &folder, &progress)),
            })
            .collect();
        if jobs.is_empty() {
            return self.say("drive.nothingToDownload", window, cx);
        }
        self.transfers
            .update(cx, |transfers, cx| drop(transfers.begin(jobs, cx)));
    }
}

/// A dialog that asks for a name, and does nothing for an empty one.
pub fn ask_name(
    ask: Ask,
    label: SharedString,
    name: String,
    then: impl Fn(&mut Drive, String, &mut Window, &mut Context<Drive>) + 'static,
    window: &mut Window,
    cx: &mut Context<Drive>,
) {
    let input = cx.new(|cx| InputState::new(window, cx).default_value(name));
    let view = cx.entity();
    let drawn = input.clone();
    ask.open(
        move |_, cx| {
            field(
                label.clone(),
                div().relative().named("name").child(Input::new(&drawn)),
                cx,
            )
            .into_any_element()
        },
        move |window, cx| {
            let name = input.read(cx).value().trim().to_owned();
            if name.is_empty() {
                return false;
            }
            view.update(cx, |this, cx| then(this, name, window, cx));
            true
        },
        window,
        cx,
    );
    // The name that is there is written over, unless one goes on from it.
    window.on_next_frame(|window, cx| window.dispatch_action(Box::new(SelectAll), cx));
}

fn ids(files: &[File]) -> Vec<String> {
    files.iter().map(|file| file.id.clone()).collect()
}
fn each(ids: &[String], change: impl Fn(&str) -> Value) -> Vec<(String, Value)> {
    ids.iter().map(|id| (id.clone(), change(id))).collect()
}

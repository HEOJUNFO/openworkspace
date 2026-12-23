//! Files on their way into a message: chosen, pasted, dropped, or taken from Drive. They are sent to the workspace at
//! once, and the message waits for them. Before it goes, whoever could not open them is named.

use crate::{
    composer::Composer,
    draft::{Draft, File},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, Image, IntoElement, ParentElement, SharedString,
    Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    input::{Input, InputEvent, InputState},
    radio::{Radio, RadioGroup},
    scroll::ScrollableElement,
};
use ows_api::chat;
use ows_client::{
    CallError,
    transfer::{self, Destination, media_type},
};
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, When, Words, Workspace, files,
    parts::{
        Ask, column, empty, failed, icon_button, quiet, row, symbol, toast, toast_problem, waiting,
    },
    pick::choice_button,
    when, work,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};

/// As many as one message carries.
const MOST: usize = 20;
const ROLES: [&str; 3] = ["viewer", "commenter", "editor"];

#[derive(Default)]
struct Progress {
    done: AtomicU64,
    total: AtomicU64,
    stop: AtomicBool,
}
enum Step {
    Going(Arc<Progress>),
    There(String),
    Failed(CallError),
}
pub struct Attached {
    key: u64,
    name: String,
    /// Where it lies on this computer. One from Drive has none.
    path: Option<PathBuf>,
    size: u64,
    step: Step,
}
impl Attached {
    /// One that is in the workspace already.
    pub fn there(file: File) -> Self {
        Self {
            key: key(),
            name: file.name,
            path: None,
            size: 0,
            step: Step::There(file.id),
        }
    }
    pub fn ready(&self) -> Option<File> {
        let Step::There(id) = &self.step else {
            return None;
        };
        Some(File {
            id: id.clone(),
            name: self.name.clone(),
        })
    }
}
impl Drop for Attached {
    fn drop(&mut self) {
        if let Step::Going(progress) = &self.step {
            progress.stop.store(true, Relaxed);
        }
    }
}
fn key() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Relaxed)
}

impl Composer {
    pub fn ask_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        files::choose(true, window, cx, Self::attach);
    }

    pub fn attach(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let named = paths.into_iter().filter(|path| path.is_file()).map(|path| {
            let name = path.file_name().unwrap_or_default();
            (name.to_string_lossy().into_owned(), path)
        });
        let named = named.collect();
        self.add(named, window, cx);
    }

    /// Pictures from the clipboard have no file yet. Answers how many there were.
    pub fn attach_pictures(
        &mut self,
        pictures: &[Image],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let folder = std::env::temp_dir().join("open-workspace-pasted");
        let label = cx.text("chat.pastedImage");
        let stamp = cx.clock().now().strftime("%Y-%m-%d %H.%M.%S").to_string();
        let named = pictures.iter().enumerate().filter_map(|(at, picture)| {
            let end = picture.format().extension();
            let more = if at > 0 {
                format!(" ({})", at + 1)
            } else {
                String::new()
            };
            let name = format!("{label} {stamp}{more}.{end}");
            let path = folder.join(format!("{}-{name}", key()));
            std::fs::create_dir_all(&folder).ok()?;
            std::fs::write(&path, picture.bytes()).ok()?;
            Some((name, path))
        });
        let named: Vec<_> = named.collect();
        let count = named.len();
        self.add(named, window, cx);
        count
    }

    fn add(&mut self, files: Vec<(String, PathBuf)>, window: &mut Window, cx: &mut Context<Self>) {
        if files.is_empty() || self.is_editing() {
            return;
        }
        if let Err(why) = self.room.may("shareFiles", cx) {
            return toast(why, window, cx);
        }
        if self.files.len() + files.len() > MOST {
            let most = [("max", (MOST as i64).into())];
            return toast(cx.text_with("chat.upload.tooMany", &most), window, cx);
        }
        for (name, path) in files {
            let size = path.metadata().map_or(0, |about| about.len());
            let mut file = Attached {
                key: key(),
                name,
                path: Some(path),
                size,
                step: Step::Going(Arc::default()),
            };
            self.start(&mut file, cx);
            self.files.push(file);
        }
        self.field.update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }

    fn start(&self, file: &mut Attached, cx: &mut Context<Self>) {
        let Some(path) = file.path.clone() else {
            return;
        };
        let progress: Arc<Progress> = Arc::default();
        file.step = Step::Going(progress.clone());
        let api = Workspace::of(cx).api.clone();
        let input = chat::UploadPrepareInput {
            conversation: self.room.id.clone(),
        };
        let name = file.name.clone();
        let job = work::apart(move || -> Answer<Option<String>> {
            let folder = api.call::<chat::UploadPrepare>(&input)?.folder;
            let to = Destination {
                media_type: media_type(&name).map(str::to_owned),
                name: Some(name),
                folder: Some(folder),
                ..Destination::default()
            };
            transfer::upload(&api, &path, &to, |done, total| {
                progress.done.store(done, Relaxed);
                progress.total.store(total, Relaxed);
                !progress.stop.load(Relaxed)
            })
        });
        let key = file.key;
        cx.spawn(async move |this, cx| {
            let answer = job.await;
            this.update(cx, |this, cx| {
                let file = this.files.iter_mut().find(|file| file.key == key);
                match (file, answer) {
                    (Some(file), Ok(Ok(Some(id)))) => file.step = Step::There(id),
                    (Some(file), Ok(Err(error))) => file.step = Step::Failed(error),
                    (Some(file), _) => {
                        file.step = Step::Failed(CallError::Unreadable(String::new()))
                    }
                    // It was taken out of the message just as it arrived.
                    (None, Ok(Ok(Some(id)))) => discard(id, cx),
                    (None, _) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        // How far it is changes on another thread.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let goes = this.update(cx, |this, cx| {
                    let mut files = this.files.iter();
                    cx.notify();
                    files.any(|file| file.key == key && matches!(file.step, Step::Going(_)))
                });
                if !matches!(goes, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
    }

    fn retry(&mut self, key: u64, cx: &mut Context<Self>) {
        let Some(at) = self.files.iter().position(|file| file.key == key) else {
            return;
        };
        let mut file = self.files.remove(at);
        self.start(&mut file, cx);
        self.files.insert(at, file);
        cx.notify();
    }

    fn take_out(&mut self, key: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.files.iter().position(|file| file.key == key) else {
            return;
        };
        let file = self.files.remove(at);
        // What was sent for this message alone goes to Trash. What was taken from Drive stays as it is.
        if let (Some(_), Step::There(id)) = (&file.path, &file.step) {
            discard(id.clone(), cx);
        }
        self.changed(window, cx);
    }

    /// The files of the message, with how far each one is.
    pub fn attached(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.files.is_empty() || self.is_editing() {
            return None;
        }
        let paint = cx.paint();
        let shown = self.files.iter().map(|file| {
            let (key, name) = (file.key, file.name.clone());
            let named = [("name", (&name).into())];
            let away = icon_button(
                ("take-out", key),
                "close",
                cx.text_with("chat.removeAttachment", &named),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.take_out(key, window, cx)))
            .named(format!("take-out {name}"));
            let (lead, share, again) = match &file.step {
                Step::Going(progress) => {
                    let total = progress.total.load(Relaxed).max(1);
                    let share = progress.done.load(Relaxed) as f32 / total as f32;
                    (cx.text("chat.uploading"), Some(share), None)
                }
                Step::There(_) if file.size > 0 => {
                    (when::size(file.size as i64).into(), None, None)
                }
                Step::There(_) => (cx.text("chat.upload.ready"), None, None),
                Step::Failed(error) => {
                    let words = cx.text_with("chat.upload.retryAttachment", &named);
                    let again = icon_button(("again", key), "refresh", words)
                        .on_click(cx.listener(move |this, _, _, cx| this.retry(key, cx)));
                    let problem = cx.problem(error);
                    (problem, None, Some(again.named(format!("again {name}"))))
                }
            };
            let failed = again.is_some();
            let words = column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name.clone()))
                .child(
                    quiet(lead, cx)
                        .truncate()
                        .text_size(px(12.))
                        .when(failed, |lead| lead.text_color(paint.error)),
                );
            let bar = share.map(|share| {
                let whole = div().absolute().left_0().right_0().bottom_0().h(px(2.));
                whole.child(div().h_full().w(gpui::relative(share)).bg(paint.primary))
            });
            row()
                .relative()
                .overflow_hidden()
                .w(px(230.))
                .gap(px(8.))
                .pl(px(8.))
                .py(px(4.))
                .border_1()
                .border_color(if failed {
                    paint.error
                } else {
                    paint.outline_variant
                })
                .rounded(px(8.))
                .child(symbol(icon_of(&name)).size(px(20.)))
                .child(words)
                .children(again)
                .child(away)
                .children(bar)
                .named(match &file.step {
                    Step::There(_) => format!("attached {name}"),
                    Step::Going(_) => format!("sending {name}"),
                    Step::Failed(_) => format!("failed {name}"),
                })
        });
        let shown: Vec<_> = shown.collect();
        Some(
            row()
                .flex_wrap()
                .gap(px(6.))
                .p(px(4.))
                .children(shown)
                .into_any_element(),
        )
    }

    /// Asks who could not open what the message shares, and lets it go where nobody is left out.
    pub fn check(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        let of_drive = |card: &&chat::message_get::Card| {
            matches!(card.r#ref.r#type.as_str(), "drive.file" | "office.link")
        };
        let text = &draft.text;
        let linked = self.cards.iter().filter(|(url, _)| text.contains(*url));
        let linked = linked
            .map(|(_, card)| card)
            .filter(of_drive)
            .map(|card| card.r#ref.id.clone());
        let files = draft.files.iter().map(|file| file.id.clone()).chain(linked);
        let files: Vec<_> = files.collect();
        if files.is_empty() {
            return self.let_go(draft, window, cx);
        }
        self.busy = true;
        let input = chat::FileCheckInput {
            conversation: self.room.id.clone(),
            files,
        };
        cx.call_in::<chat::FileCheck>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(found) => {
                    let shut = |file: &chat::file_check::File| {
                        file.cannot_open
                            .as_ref()
                            .is_some_and(|people| !people.is_empty())
                    };
                    if found.external || found.files.iter().any(shut) {
                        this.ask_access(draft, found, window, cx);
                    } else {
                        this.let_go(draft, window, cx);
                    }
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
    }

    fn ask_access(
        &mut self,
        draft: Draft,
        found: chat::FileCheckOutput,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = if found.external {
            "chat.externalWarningTitle"
        } else {
            "chat.shareFilesTitle"
        };
        let ask = Ask::new(cx.text(title), cx.text("chat.send")).width(520.);
        let access = cx.new(|_| Access::new(found, self.room.external == Some(true)));
        let (shown, view) = (access.clone(), cx.entity());
        ask.open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                let grant = access.read(cx).grant(&view, cx);
                let draft = draft.clone();
                view.update(cx, |this, cx| {
                    let Some(input) = grant else {
                        return this.let_go(draft, window, cx);
                    };
                    cx.call_in::<chat::FileGrant>(window, input, |this, answer, window, cx| {
                        match answer {
                            Ok(_) => this.let_go(draft, window, cx),
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    /// Asks for files of Drive, found by name.
    pub fn ask_drive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        let search = cx.new(|cx| Search::new(window, cx));
        let subscription = window.subscribe(&search, cx, move |_, file: &File, window, cx| {
            let file = file.clone();
            view.update(cx, |this, cx| {
                let there = this
                    .files
                    .iter()
                    .any(|one| one.ready().is_some_and(|one| one.id == file.id));
                if !there && this.files.len() < MOST {
                    this.files.push(Attached::there(file));
                    this.changed(window, cx);
                }
            })
            .ok();
            window.close_dialog(cx);
        });
        let kept = std::rc::Rc::new(subscription);
        window.open_dialog(cx, move |dialog, _, cx| {
            let _ = &kept;
            dialog
                .w(px(520.))
                .title(cx.text("chat.addFromDrive"))
                .child(search.clone())
        });
    }
}

/// What was uploaded for a message that does not carry it goes to Trash.
fn discard(id: String, cx: &mut Context<Composer>) {
    cx.work(
        move |api| api.call_value("drive.file.trash", &json!({ "id": id })),
        |_, _, _| {},
    );
}

pub fn icon_of(name: &str) -> &'static str {
    match media_type(name).and_then(|kind| kind.split('/').next()) {
        Some("image") => "image",
        Some("video") => "videocam",
        Some("audio") => "volume_up",
        _ => "description",
    }
}

/// Who cannot open the files of a message, and what to do about it.
struct Access {
    found: chat::FileCheckOutput,
    guests: bool,
    /// `conversation`, `members`, or nothing for sending without sharing.
    to: Option<&'static str>,
    role: &'static str,
}
impl Access {
    fn new(found: chat::FileCheckOutput, guests: bool) -> Self {
        let mut this = Self {
            found,
            guests,
            to: None,
            role: "viewer",
        };
        this.to = (!this.shareable().is_empty()).then_some("conversation");
        this
    }
    fn shut(
        &self,
    ) -> impl Iterator<
        Item = (
            &chat::file_check::File,
            &[chat::conversation_get::AvatarPeopleItem],
        ),
    > {
        self.found.files.iter().filter_map(|file| {
            let people = file
                .cannot_open
                .as_deref()
                .filter(|people| !people.is_empty())?;
            Some((file, people))
        })
    }
    fn shareable(&self) -> Vec<String> {
        let can = self.shut().filter(|(file, _)| file.can_share == Some(true));
        can.filter_map(|(file, _)| Some(file.file.as_ref()?.id.clone()))
            .collect()
    }
    fn grant(&self, composer: &Entity<Composer>, cx: &App) -> Option<chat::FileGrantInput> {
        Some(chat::FileGrantInput {
            conversation: composer.read(cx).room.id.clone(),
            files: Some(self.shareable()),
            to: Some(self.to?.to_owned()),
            role: Some(self.role.to_owned()),
            ..Default::default()
        })
    }
}
impl Render for Access {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shut = self.shut().map(|(file, people)| {
            let names: Vec<_> = people.iter().map(|person| person.name.as_str()).collect();
            let name = file
                .file
                .as_ref()
                .and_then(|file| file.name.clone())
                .unwrap_or_default();
            cx.text_with(
                "chat.cannotOpenFile",
                &[
                    ("count", (people.len() as i64).into()),
                    ("name", (&name).into()),
                    ("people", (&names.join(", ")).into()),
                ],
            )
        });
        let shut: Vec<_> = shut.collect();
        let can = !self.shareable().is_empty();
        let ways = [
            (
                Some("conversation"),
                "access-room",
                "chat.shareWithConversation",
            ),
            (Some("members"), "access-people", "chat.shareWithPeople"),
            (None, "access-none", "chat.sendAnyway"),
        ];
        let at = ways.iter().position(|way| way.0 == self.to);
        let choices = RadioGroup::vertical("access")
            .selected_index(at)
            .children(ways.map(|(_, name, label)| Radio::new(name).label(cx.text(label))))
            .on_click(cx.listener(move |this, at: &usize, _, cx| {
                this.to = ways[*at].0;
                cx.notify();
            }));
        let roles = ROLES.map(|role| (role, cx.text(&format!("chat.role.{role}"))));
        let view = cx.entity();
        let role = choice_button(
            "access-role",
            &self.role,
            roles.into(),
            move |role, _, cx| {
                view.update(cx, |this, cx| {
                    this.role = role;
                    cx.notify();
                });
            },
        );
        let role = row()
            .gap(px(8.))
            .child(cx.text("chat.accessRole"))
            .child(role);
        column()
            .relative()
            .gap(px(12.))
            .children(self.found.external.then(|| cx.text("chat.externalWarning")))
            .children(self.guests.then(|| quiet(cx.text("chat.guestPolicy"), cx)))
            .children(shut.into_iter().map(|words| div().child(words)))
            .when(can, |form| form.child(choices).child(role))
            .when(!can && self.shut().next().is_some(), |form| {
                form.child(quiet(cx.text("chat.cannotShare"), cx))
            })
            .named("access")
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Hit {
    id: String,
    name: String,
    kind: String,
}
/// Files of Drive by their name, the last changed first.
struct Search {
    input: Entity<InputState>,
    hits: Loaded<Vec<Hit>>,
    turn: usize,
    _typed: gpui::Subscription,
}
impl gpui::EventEmitter<File> for Search {}
impl Search {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("chat.searchDrive");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typed = cx.subscribe(&input, |this, _, event, cx| match event {
            InputEvent::Change => this.read(cx),
            InputEvent::PressEnter { .. } => {
                if let Loaded::Ready(hits) = &this.hits
                    && let Some(hit) = hits.first()
                {
                    cx.emit(File {
                        id: hit.id.clone(),
                        name: hit.name.clone(),
                    });
                }
            }
            _ => {}
        });
        let mut this = Self {
            input,
            hits: Loaded::Waiting,
            turn: 0,
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, query) = (self.turn, self.input.read(cx).value().trim().to_owned());
        let input = json!({ "query": query, "limit": 40, "sort": "modifiedAt", "order": "desc" });
        cx.work(
            move |api| api.call_value("drive.file.search", &input),
            move |this, answer, _| {
                if turn == this.turn {
                    this.hits = match answer {
                        Ok(found) => {
                            let hits = Vec::<Hit>::deserialize(&found["files"]).unwrap_or_default();
                            Loaded::Ready(
                                hits.into_iter()
                                    .filter(|hit| hit.kind != "folder")
                                    .collect(),
                            )
                        }
                        Err(error) => Loaded::Failed(error),
                    };
                }
            },
        );
    }
}
impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let body = match &self.hits {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(hits) if hits.is_empty() => {
                empty("search", cx.text("chat.noResults"), None, cx).into_any_element()
            }
            Loaded::Ready(hits) => {
                let rows = hits.iter().map(|hit| {
                    let file = File {
                        id: hit.id.clone(),
                        name: hit.name.clone(),
                    };
                    let icon = if hit.kind == "upload" {
                        icon_of(&hit.name)
                    } else {
                        "description"
                    };
                    row()
                        .id(SharedString::from(hit.id.clone()))
                        .relative()
                        .gap(px(10.))
                        .px(px(8.))
                        .h(px(36.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|line| line.bg(paint.surface_hover))
                        .child(symbol(icon).size(px(20.)))
                        .child(div().min_w_0().truncate().child(hit.name.clone()))
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(file.clone())))
                        .named(format!("drive {}", hit.name))
                });
                let rows: Vec<_> = rows.collect();
                column().children(rows).into_any_element()
            }
        };
        column()
            .gap(px(8.))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.input))
                    .named("drive-search"),
            )
            .child(div().h(px(320.)).overflow_y_scrollbar().child(body))
    }
}

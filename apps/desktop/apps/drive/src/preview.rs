//! An uploaded file as it is, to look at: pictures, text, code, Markdown, PDF and what is in an archive are drawn here.
//! Sound and video play in the system's own player. An Office file is shown by the editors, where Drive opens it. The
//! page's `Preview.tsx`.

use crate::{
    Drive,
    content::{Archive, Content, Packed, SELECTABLE, Way, fenced, fetch, path_of, read, way_of},
    convert::{ask_for_copy, edit_in},
    disk::name_on_disk,
    file::{File, editors},
    menus,
    pages::Pages,
    place::{Cited, Place, Seen},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, Image, IntoElement, ObjectFit,
    Render, Role, SharedString, UniformListScrollHandle, Window, div, img, prelude::*, px,
    uniform_list,
};
use gpui_component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::{Capability, drive::ArchiveRead, knowledge::PassageGet};
use ows_client::CallError;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, Words,
    fields::{hint, problem},
    markdown::markdown,
    parts::{
        banner, chip, column, failed, heading, icon_button, main_head, quiet, row, symbol, waiting,
    },
    passage::Passage,
    when,
    workspace::open_in_browser,
};
use serde_json::json;
use std::{collections::HashMap, rc::Rc, sync::Arc};

enum Shown {
    Picture(Arc<Image>),
    Markdown(SharedString),
    /// Text that can be selected, as Markdown draws code.
    Code(SharedString),
    Lines(Rc<Vec<SharedString>>),
    Pages(Entity<Pages>),
    Archive(Archive),
    Nothing,
}

pub struct Preview {
    pub file: File,
    pub seen: Seen,
    /// The page of a PDF a citation points to.
    page: Option<usize>,
    /// The cited passage is no longer what the file says.
    outdated: bool,
    drive: Entity<Drive>,
    shown: Loaded<Shown>,
    more: bool,
    /// A picture is drawn at its own size, and not as large as there is room.
    whole: bool,
    /// The files of an archive whose text is shown, or nothing for one that has none.
    unfolded: HashMap<String, Loaded<Option<SharedString>>>,
    lines: UniformListScrollHandle,
    /// The file is on its way to the system's player.
    fetching: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
}

impl Preview {
    pub fn new(
        file: File,
        seen: Seen,
        drive: Entity<Drive>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut this = Self {
            file,
            seen,
            page: None,
            outdated: false,
            drive,
            shown: Loaded::Waiting,
            more: false,
            whole: false,
            unfolded: HashMap::new(),
            lines: UniformListScrollHandle::new(),
            fetching: false,
            problem: None,
            focus: cx.focus_handle(),
        };
        this.focus.focus(window, cx);
        match this.seen.cited.clone() {
            Some(cited) => this.look_up(cited, cx),
            None => this.read(cx),
        }
        this
    }

    /// Takes what the list says of the file now, and reads it again where its content changed.
    pub fn tell(&mut self, file: File, cx: &mut Context<Self>) {
        let changed = self.file.saved_at != file.saved_at;
        if self.file != file {
            self.file = file;
            cx.notify();
        }
        if changed && self.seen.version.is_none() {
            self.read(cx);
        }
    }

    /// Finds the page a citation points to, and whether the file still says what was cited.
    fn look_up(&mut self, cited: Cited, cx: &mut Context<Self>) {
        cx.work(
            move |api| {
                let input = json!({ "id": cited.passage });
                let passage = api.call_value(PassageGet::ID, &input)?;
                let passage: Passage = serde_json::from_value(passage)
                    .map_err(|error| CallError::Unreadable(error.to_string()))?;
                Ok((passage.revision == cited.revision).then_some(passage))
            },
            |this, answer: Answer<Option<Passage>>, cx| {
                match answer {
                    Ok(Some(passage)) if passage.resource.id == this.file.id => {
                        this.page = passage.page();
                    }
                    _ => this.outdated = true,
                }
                this.read(cx);
            },
        );
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        if !self.file.capabilities.can_download && self.file.source.is_none() {
            return;
        }
        let (file, version) = (self.file.clone(), self.seen.version.clone());
        cx.work(
            move |api| read(&api, &file, version.as_deref()),
            |this, content, cx| {
                let shown = content.map(|content| this.show(content, cx));
                this.shown.take(shown);
                cx.notify();
            },
        );
    }
    fn show(&mut self, content: Content, cx: &mut Context<Self>) -> Shown {
        match content {
            Content::Picture(format, bytes) => {
                Shown::Picture(Arc::new(Image::from_bytes(format, bytes)))
            }
            Content::Text(text, more) => {
                self.more = more;
                if text.len() > SELECTABLE {
                    let lines = text.lines().map(|line| line.to_owned().into());
                    Shown::Lines(Rc::new(lines.collect()))
                } else if way_of(&self.file) == Way::Markdown {
                    Shown::Markdown(text.into())
                } else {
                    Shown::Code(fenced(&text, &self.file.extension()).into())
                }
            }
            Content::Pages(pdf) => {
                let first = self.page.map(|page| page.saturating_sub(1));
                Shown::Pages(cx.new(|_| Pages::new(pdf, first)))
            }
            Content::Archive(archive) => Shown::Archive(archive),
            Content::Nothing => Shown::Nothing,
        }
    }

    /// Fetches the file and gives it to the system's player.
    fn play(&mut self, cx: &mut Context<Self>) {
        let (path, name) = (
            path_of(&self.file, self.seen.version.as_deref()),
            name_on_disk(&self.file.name),
        );
        (self.fetching, self.problem) = (true, None);
        cx.work(
            move |api| fetch(&api, &path, &name),
            |this, answer, cx| {
                this.fetching = false;
                match answer {
                    Ok(path) => cx.open_with_system(&path),
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    fn draw_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let file = &self.file;
        let format = file.extension().to_uppercase();
        let (icon, color) = file.icon();
        let made: Vec<&'static str> = match self.seen.version {
            None => editors(file).to_vec(),
            Some(_) => vec![],
        };
        let can_copy = file.capabilities.can_duplicate && file.capabilities.can_download;
        let version = self.seen.version.as_ref().map(|version| {
            chip(
                cx.text_with(
                    "drive.preview.version",
                    &[("number", version.as_str().into())],
                ),
                paint.surface_container_high,
                paint.on_surface,
            )
        });
        let edit = made.first().copied().map(|first| {
            let several = made.len() > 1;
            row()
                .gap(px(2.))
                .child(
                    Button::new("edit-copy")
                        .primary()
                        .small()
                        .label(cx.text("drive.preview.edit"))
                        .disabled(!can_copy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            ask_for_copy(&this.file, first, window, cx);
                        }))
                        .named("edit-copy"),
                )
                .when(several, |edit| {
                    let file = file.clone();
                    edit.child(
                        div()
                            .relative()
                            .child(
                                icon_button(
                                    "edit-with",
                                    "keyboard_arrow_down",
                                    cx.text("drive.preview.editOptions"),
                                )
                                .small()
                                .disabled(!can_copy)
                                .dropdown_menu(
                                    move |menu, _, cx| {
                                        made.iter().fold(menu, |menu, kind| {
                                            let (file, kind) = (file.clone(), *kind);
                                            menu.item(
                                                ows_ui::parts::menu_item(
                                                    format!("edit-in {kind}"),
                                                    crate::file::look(kind).0,
                                                    edit_in(kind, cx),
                                                )
                                                .on_click(move |_, window, cx| {
                                                    ask_for_copy(&file, kind, window, cx);
                                                }),
                                            )
                                        })
                                    },
                                ),
                            )
                            .named("edit-with"),
                    )
                })
        });
        let (drive, chosen) = (self.drive.clone(), file.clone());
        main_head(cx)
            .child(
                icon_button("close-preview", "arrow_back", cx.text("drive.close"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.drive
                            .update(cx, |drive, cx| drive.close_preview(window, cx));
                    }))
                    .named("close-preview"),
            )
            .child(symbol(icon).size(px(20.)).text_color(color))
            .child(div().min_w_0().truncate().child(heading(file.name.clone())))
            .children(version)
            .when(!editors(file).is_empty(), |bar| {
                let text =
                    cx.text_with("drive.preview.originalBadge", &[("format", format.into())]);
                bar.child(chip(text, paint.surface_container_high, paint.on_surface))
            })
            .child(div().flex_1())
            .children(edit)
            .child(
                icon_button("in-browser", "open_in_new", cx.text("drive.openInBrowser"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        open_in_browser(&Route::of(["file", &this.file.id]), cx);
                    }))
                    .named("in-browser"),
            )
            .child(
                icon_button("fetch", "download", cx.text("drive.download"))
                    .disabled(!file.capabilities.can_download)
                    .on_click(cx.listener(|this, _, window, cx| {
                        let file = this.file.clone();
                        this.drive
                            .update(cx, |drive, cx| drive.download(vec![file], window, cx));
                    }))
                    .named("fetch"),
            )
            .child(
                div()
                    .relative()
                    .child(
                        icon_button("preview-more", "more_vert", cx.text("drive.moreActions"))
                            .dropdown_menu(move |menu, _, cx| {
                                menus::on_files(menu, &drive, std::slice::from_ref(&chosen), cx)
                            }),
                    )
                    .named("preview-more"),
            )
            .into_any_element()
    }

    /// In place of what cannot be shown: what it is, and what else can be done with it.
    fn draw_card(&self, title: &str, action: Option<AnyElement>, cx: &App) -> AnyElement {
        let (icon, color) = self.file.icon();
        column()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .child(symbol(icon).size(px(56.)).text_color(color))
            .child(heading(cx.text(title)))
            .child(quiet(when::size(self.file.bytes()), cx))
            .children(action)
            .children(self.problem.clone().map(|text| problem(text, cx)))
            .named("preview-card")
            .into_any_element()
    }

    /// Shows the text of a file of the archive, or hides it again.
    fn unfold(&mut self, entry: &Packed, cx: &mut Context<Self>) {
        let path = entry.path.clone();
        if self.unfolded.remove(&path).is_none() {
            let text = entry.text.clone().map(|text| written(&path, &text));
            let has_text = text.is_some();
            let shown = if has_text {
                Loaded::Ready(text)
            } else {
                Loaded::Waiting
            };
            self.unfolded.insert(path.clone(), shown);
            // The list of a large archive comes without the text of every file in it.
            if !has_text {
                let (id, asked) = (self.file.id.clone(), path.clone());
                cx.work(
                    move |api| {
                        let input = json!({ "id": id, "path": asked });
                        let answer = api.call_value(ArchiveRead::ID, &input)?;
                        let archive: Archive = serde_json::from_value(answer).unwrap_or_default();
                        let entry = archive.entries.into_iter().find(|it| it.path == asked);
                        Ok(entry.and_then(|entry| entry.text))
                    },
                    move |this, answer: Answer<Option<String>>, cx| {
                        if let Some(shown) = this.unfolded.get_mut(&path) {
                            shown.take(answer.map(|text| text.map(|text| written(&path, &text))));
                            cx.notify();
                        }
                    },
                );
            }
        }
        cx.notify();
    }

    fn draw_entry(&self, at: usize, entry: &Packed, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let (is_folder, pressed) = (entry.path.ends_with('/'), entry.clone());
        let icon = if is_folder { "folder" } else { "draft" };
        let line = row()
            .id(("entry", at))
            .role(Role::ListItem)
            .relative()
            .gap(px(10.))
            .h(px(34.))
            .px(px(8.))
            .rounded(px(6.))
            .when(!is_folder, |line| {
                line.cursor_pointer()
                    .hover(|line| line.bg(paint.surface_container))
                    .on_click(cx.listener(move |this, _, _, cx| this.unfold(&pressed, cx)))
            })
            .child(symbol(icon).size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(entry.path.clone()),
            )
            .child(quiet(when::size(entry.size), cx))
            .named(format!("entry {}", entry.path));
        let text = self.unfolded.get(&entry.path).map(|shown| {
            let content = match shown {
                Loaded::Waiting => waiting(cx).into_any_element(),
                Loaded::Failed(error) => quiet(cx.problem(error), cx).into_any_element(),
                Loaded::Ready(None) => {
                    quiet(cx.text("drive.noPreviewAvailable"), cx).into_any_element()
                }
                Loaded::Ready(Some(text)) => {
                    let id = SharedString::from(format!("text {}", entry.path));
                    markdown(id, text.clone()).into_any_element()
                }
            };
            div()
                .relative()
                .ml(px(36.))
                .my(px(4.))
                .text_size(px(12.))
                .child(content)
                .named(format!("inside {}", entry.path))
        });
        column().child(line).children(text).into_any_element()
    }

    fn draw_archive(&self, archive: &Archive, cx: &mut Context<Self>) -> AnyElement {
        let rows: Vec<_> = archive
            .entries
            .iter()
            .enumerate()
            .map(|(at, entry)| self.draw_entry(at, entry, cx))
            .collect();
        let count = cx.text_with("drive.preview.entries", &[("count", archive.total.into())]);
        div()
            .id("archive")
            .size_full()
            .overflow_y_scroll()
            .p(px(20.))
            .child(
                column()
                    .child(quiet(count, cx).pb(px(8.)))
                    .children(rows)
                    .when(archive.truncated, |list| {
                        list.child(hint(cx.text("drive.preview.moreEntries"), cx))
                    }),
            )
            .named("archive")
            .into_any_element()
    }

    fn draw_lines(&self, lines: Rc<Vec<SharedString>>, cx: &App) -> AnyElement {
        let faint = cx.paint().on_surface_variant;
        let font = cx.theme().mono_font_family.clone();
        div()
            .size_full()
            .relative()
            .child(
                uniform_list("lines", lines.len(), move |range, _, _| {
                    range
                        .map(|at| {
                            row()
                                .items_start()
                                .gap(px(16.))
                                .px(px(16.))
                                .font_family(font.clone())
                                .text_size(px(12.))
                                .line_height(px(18.))
                                .child(
                                    div()
                                        .w(px(48.))
                                        .flex_none()
                                        .text_right()
                                        .text_color(faint)
                                        .child((at + 1).to_string()),
                                )
                                .child(div().whitespace_nowrap().child(lines[at].clone()))
                        })
                        .collect()
                })
                .track_scroll(&self.lines)
                .size_full(),
            )
            .vertical_scrollbar(&self.lines)
            .named("text")
            .into_any_element()
    }

    fn draw_content(&self, shown: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        match shown {
            Shown::Picture(picture) => {
                let whole = self.whole;
                div()
                    .id("picture")
                    .size_full()
                    .bg(paint.surface_container)
                    .p(px(16.))
                    .cursor_pointer()
                    .when(whole, |area| area.overflow_scroll())
                    .child(if whole {
                        img(picture.clone()).flex_none().into_any_element()
                    } else {
                        img(picture.clone())
                            .size_full()
                            .object_fit(ObjectFit::ScaleDown)
                            .into_any_element()
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.whole = !this.whole;
                        cx.notify();
                    }))
                    .named("picture")
                    .into_any_element()
            }
            Shown::Markdown(text) | Shown::Code(text) => div()
                .id("text")
                .size_full()
                .overflow_y_scroll()
                .child(
                    div()
                        .max_w(px(860.))
                        .mx_auto()
                        .p(px(24.))
                        .child(markdown("text-view", text.clone())),
                )
                .named("text")
                .into_any_element(),
            Shown::Lines(lines) => self.draw_lines(lines.clone(), cx),
            Shown::Pages(pages) => pages.clone().into_any_element(),
            Shown::Archive(archive) => self.draw_archive(archive, cx),
            Shown::Nothing if way_of(&self.file) == Way::Play => {
                let text = cx.text(if self.fetching {
                    "drive.waitingForFileContent"
                } else {
                    "drive.preview.play"
                });
                let play = Button::new("play")
                    .primary()
                    .label(text)
                    .disabled(self.fetching)
                    .on_click(cx.listener(|this, _, _, cx| this.play(cx)))
                    .named("play")
                    .into_any_element();
                self.draw_card("drive.preview.playedOutside", Some(play), cx)
            }
            Shown::Nothing => self.draw_card("drive.noPreviewAvailable", None, cx),
        }
    }
}

/// The text of a file in an archive, as it is drawn.
fn written(path: &str, text: &str) -> SharedString {
    fenced(text, &crate::file::extension(path)).into()
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let forbidden = !self.file.capabilities.can_download && self.file.source.is_none();
        let body = if forbidden {
            self.draw_card("drive.preview.restricted", None, cx)
        } else {
            match &self.shown {
                Loaded::Waiting => waiting(cx).into_any_element(),
                Loaded::Failed(error) => {
                    failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                        .into_any_element()
                }
                Loaded::Ready(shown) => self.draw_content(shown, cx),
            }
        };
        column()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.drive
                        .update(cx, |drive, cx| drive.close_preview(window, cx));
                }
            }))
            .child(self.draw_bar(cx))
            .when(self.outdated, |view| {
                view.child(banner("info", cx.text("drive.citationChanged"), cx).named("outdated"))
            })
            .when(self.more, |view| {
                view.child(
                    hint(cx.text("drive.thePreviewShowsTheBeginningOf"), cx)
                        .px(px(16.))
                        .py(px(6.)),
                )
            })
            .child(div().flex_1().min_h_0().child(body))
            .named("preview")
    }
}

impl Drive {
    /// Opens a file as it is.
    pub fn preview(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_opened(file, cx);
        let seen = Seen {
            id: file.id.clone(),
            ..Default::default()
        };
        crate::go(&Place::Preview(seen), window, cx);
    }
    /// Back to where the file was opened, or to the folder it is in.
    pub fn close_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = self.before.take().unwrap_or_else(|| {
            let preview = self.preview.as_ref().map(|preview| preview.read(cx));
            let folder = preview.and_then(|preview| preview.file.parent_id.clone());
            folder.map_or(Place::Mine, Place::Folder)
        });
        crate::go(&place, window, cx);
    }
}

//! The files of a place as a list or as cards. Only the rows that are in sight are drawn, so that thousands scroll
//! as smoothly as ten.

use crate::{
    Drive,
    file::File,
    go, leaving,
    listing::{By, touched},
    menus,
    place::Place,
};
use gpui::{
    AnyElement, App, Context, Div, ExternalPaths, FontWeight, IntoElement, MouseButton, Render,
    Role, SharedString, Size, Stateful, Window, canvas, div, prelude::*, px, size,
};
use gpui_component::{
    Sizable,
    menu::{ContextMenuExt, DropdownMenu},
    scroll::ScrollableElement,
    v_virtual_list,
};
use ows_ui::{
    Loaded, Named, Paints, When, Words,
    parts::{chip, column, empty, failed, icon_button, quiet, row, symbol, waiting_rows},
    picture::picture,
    when,
};
use std::{ops::Range, rc::Rc};

const LINE: f32 = 44.;
const TITLE: f32 = 40.;
const CARD: f32 = 196.;
const CARD_WIDTH: f32 = 208.;
/// What a name needs, with the icon before it and the button after it.
const NAME: f32 = 300.;
const GAP: f32 = 12.;

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// The heading of a group, `drive.day.<title>`.
    Title(&'static str),
    /// Files side by side, by their places in the listing: one in a list, several as cards.
    Files(Range<usize>),
    /// Asks for more of the home's files.
    More,
}

/// How the listing falls into rows.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    pub columns: usize,
    rows: Vec<Row>,
    heights: Rc<Vec<Size<gpui::Pixels>>>,
    files: Vec<File>,
}
impl Rows {
    /// The row a file is in.
    pub fn of(&self, id: &str) -> Option<usize> {
        let at = self.files.iter().position(|file| file.id == id)?;
        self.rows
            .iter()
            .position(|row| matches!(row, Row::Files(files) if files.contains(&at)))
    }
}

/// Files on their way to a folder under the pointer.
#[derive(Clone)]
pub struct Dragged {
    pub files: Vec<File>,
}
impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let first = &self.files[0];
        let (icon, color) = first.icon();
        row()
            .gap(px(8.))
            .px(px(12.))
            .py(px(6.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .shadow_md()
            .child(symbol(icon).size(px(18.)).text_color(color))
            .child(div().max_w(px(220.)).truncate().child(first.name.clone()))
            .children((self.files.len() > 1).then(|| {
                chip(
                    self.files.len().to_string(),
                    paint.primary,
                    paint.on_primary,
                )
            }))
    }
}

impl Drive {
    /// Lays the listing out in rows, for the layout and the width there is.
    pub fn lay_out(&mut self) {
        let columns = if self.grid {
            let width = f32::from(self.width) - 2. * 16. + GAP;
            ((width / (CARD_WIDTH + GAP)) as usize).max(1)
        } else {
            1
        };
        let (mut rows, mut heights, mut files) = (vec![], vec![], vec![]);
        for group in &self.listing.groups {
            if let Some(title) = group.title {
                rows.push(Row::Title(title));
                heights.push(TITLE);
            }
            let first = files.len();
            files.extend(group.files.iter().cloned());
            for start in (first..files.len()).step_by(columns) {
                rows.push(Row::Files(start..(start + columns).min(files.len())));
                heights.push(if self.grid { CARD + GAP } else { LINE });
            }
        }
        if self.listing.more {
            rows.push(Row::More);
            heights.push(56.);
        }
        self.rows = Rows {
            columns,
            rows,
            heights: Rc::new(
                heights
                    .into_iter()
                    .map(|height| size(px(0.), px(height)))
                    .collect(),
            ),
            files,
        };
    }

    pub fn draw_files(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Loaded::Failed(error) = &self.catalog {
            return failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                .into_any_element();
        }
        if self.catalog.ready().is_none() {
            return waiting_rows(8).into_any_element();
        }
        if let (Place::Folder(_), None, Some(asking)) = (&self.place, self.folder(), &self.asking) {
            return asking.clone().into_any_element();
        }
        let view = cx.entity();
        let measured = canvas(
            {
                let view = view.clone();
                move |bounds, _, cx| {
                    view.update(cx, |this, cx| {
                        if (this.width - bounds.size.width).abs() > px(1.) {
                            this.width = bounds.size.width;
                            this.lay_out();
                            cx.notify();
                        }
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let body = if self.listing.is_empty() {
            self.draw_empty(cx)
        } else {
            v_virtual_list(
                view.clone(),
                "files",
                self.rows.heights.clone(),
                |this, range, window, cx| {
                    range
                        .map(|at| this.draw_row(at, window, cx))
                        .collect::<Vec<_>>()
                },
            )
            .track_scroll(&self.scroll)
            .px(px(16.))
            .pb(px(24.))
            .into_any_element()
        };
        let can_drop = self.may_add();
        let ground = cx.paint().primary_container;
        let menu = view.clone();
        div()
            .id("drop")
            .role(Role::List)
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            // A click beside the files lets go of those that are chosen.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.focus.focus(window, cx);
                    this.choice.clear();
                    cx.notify();
                }),
            )
            .when(can_drop, |area| {
                area.drag_over::<ExternalPaths>(move |area, _, _, _| area.bg(ground))
                    .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                        let folder = this.folder().map(|folder| folder.id.clone());
                        this.upload(paths.paths().to_vec(), folder, window, cx);
                    }))
            })
            .child(measured)
            .child(
                div()
                    .size_full()
                    .context_menu(move |menu_, window, cx| {
                        menus::on_chosen(menu_, &menu, window, cx)
                    })
                    .child(body),
            )
            .vertical_scrollbar(&self.scroll)
            .named("files")
            .into_any_element()
    }

    fn draw_empty(&self, cx: &App) -> AnyElement {
        let filtered = !self.filter.is_empty();
        let (icon, title, lead) = match &self.place {
            Place::Search(_) => ("search", "drive.noMatchingFiles", None),
            _ if filtered => ("filter_list", "drive.noMatchingFiles", None),
            Place::Trash => (
                "delete",
                "drive.trashIsEmpty",
                Some("drive.itemsMovedToTheTrashAppear"),
            ),
            Place::Starred => (
                "star",
                "drive.noStarredFiles",
                Some("drive.addAStarToTheFiles"),
            ),
            Place::Shared => (
                "group",
                "drive.nothingSharedWithYou",
                Some("drive.filesOthersShareAppearHere"),
            ),
            Place::Recent => ("schedule", "drive.noRecentFiles", None),
            Place::Drives => (
                "folder_shared",
                "drive.noProjectsYet",
                Some("drive.aProjectKeepsTheFilesOf"),
            ),
            Place::Storage => ("cloud", "drive.noUploadedFiles", None),
            _ => (
                "folder",
                "drive.noFilesHereYet",
                self.may_add().then_some("drive.dropFilesHereOrUseThe"),
            ),
        };
        empty(icon, cx.text(title), lead.map(|lead| cx.text(lead)), cx)
            .named("empty")
            .into_any_element()
    }

    /// Whether files can be put into the place that is open.
    pub fn may_add(&self) -> bool {
        let creation = self.creation.ready();
        creation.is_none_or(|policy| policy.allow_file_creation)
            && match &self.place {
                Place::Home | Place::Mine | Place::Recent | Place::Starred => true,
                Place::Folder(_) => self.folder().is_some_and(|folder| {
                    folder.capabilities.can_create_child
                        && !self.files().is_some_and(|files| files.in_trash(&folder.id))
                }),
                _ => false,
            }
    }

    fn draw_row(&self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match &self.rows.rows[at] {
            Row::Title(title) => row()
                .h(px(TITLE))
                .items_end()
                .pb(px(6.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.paint().on_surface_variant)
                .child(cx.text(&format!("drive.day.{title}")))
                .into_any_element(),
            Row::More => row()
                .h(px(56.))
                .child(
                    gpui_component::button::Button::new("more")
                        .outline()
                        .label(cx.text("drive.viewMore"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.home += 50;
                            this.arrange(cx);
                        }))
                        .named("more"),
                )
                .into_any_element(),
            Row::Files(files) if self.grid => row()
                .h(px(CARD + GAP))
                .gap(px(GAP))
                .items_start()
                .children(
                    files
                        .clone()
                        .map(|at| self.draw_card(&self.rows.files[at], window, cx)),
                )
                .into_any_element(),
            Row::Files(files) => self
                .draw_line(&self.rows.files[files.start], window, cx)
                .into_any_element(),
        }
    }

    /// What a line and a card have in common: choosing, opening, the menu, and dragging.
    fn active(&self, frame: Stateful<Div>, file: &File, cx: &mut Context<Self>) -> Stateful<Div> {
        let (clicked, pointed) = (file.clone(), file.id.clone());
        let chosen = self.choice.has(&file.id);
        let dragged = Dragged {
            files: if chosen {
                self.chosen()
            } else {
                vec![file.clone()]
            },
        };
        let movable = dragged.files.iter().all(|file| file.capabilities.can_move)
            && self.place != Place::Trash;
        let takes =
            file.is_folder() && file.capabilities.can_create_child && self.place != Place::Trash;
        let ground = cx.paint().primary_container;
        frame
            .relative()
            .aria_label(SharedString::from(file.name.clone()))
            .aria_selected(chosen)
            // The list under it takes a click as one beside the files.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    this.click(&clicked, event.modifiers(), event.click_count(), window, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| this.point_at(&pointed, cx)),
            )
            .when(movable, |frame| {
                let (view, left) = (cx.entity(), cx.entity());
                frame
                    .on_drag(dragged, move |dragged, _, _, cx| {
                        cx.stop_propagation();
                        let dragged = dragged.clone();
                        view.update(cx, |this, cx| this.prepare_to_leave(&dragged.files, cx));
                        gpui::AppContext::new(cx, |_| dragged)
                    })
                    .external_drag_payload(move |dragged: &Dragged, window, cx| {
                        leaving::payload(&left, &dragged.files, window, cx)
                    })
            })
            .when(takes, |frame| {
                let (into, paths) = (file.id.clone(), file.id.clone());
                frame
                    .drag_over::<Dragged>(move |frame, _, _, _| frame.bg(ground))
                    .drag_over::<ExternalPaths>(move |frame, _, _, _| frame.bg(ground))
                    .on_drop(cx.listener(move |this, dragged: &Dragged, window, cx| {
                        this.move_to(dragged.files.clone(), Some(into.clone()), window, cx);
                    }))
                    .on_drop(
                        cx.listener(move |this, dropped: &ExternalPaths, window, cx| {
                            cx.stop_propagation();
                            let paths_ = dropped.paths().to_vec();
                            this.upload(paths_, Some(paths.clone()), window, cx);
                        }),
                    )
            })
    }

    fn more_button(&self, file: &File, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (view, id) = (cx.entity(), file.id.clone());
        div()
            .relative()
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                icon_button(
                    SharedString::from(format!("more {id}")),
                    "more_vert",
                    cx.text("drive.moreActions"),
                )
                .small()
                .dropdown_menu(move |menu, window, cx| {
                    view.update(cx, |this, cx| this.point_at(&id, cx));
                    menus::on_chosen(menu, &view, window, cx)
                }),
            )
            .named(format!("more {}", file.name))
    }

    /// Small signs beside a name: starred, shared, locked, and the like.
    fn signs(&self, file: &File, cx: &App) -> Vec<AnyElement> {
        let paint = cx.paint();
        let sign = |icon: &str| {
            symbol(icon)
                .size(px(14.))
                .text_color(paint.on_surface_variant)
                .into_any_element()
        };
        let mut out = vec![];
        if file.is_starred() {
            out.push(sign("star-fill"));
        }
        if file.is_shared() && self.place != Place::Shared {
            out.push(sign("group"));
        }
        if file.is_locked() || file.is_protected() {
            out.push(sign("lock"));
        }
        let small = |text: SharedString| {
            chip(text, paint.surface_container, paint.on_surface_variant)
                .h(px(18.))
                .text_size(px(11.))
                .into_any_element()
        };
        if file.first_day_sample == Some(true) {
            out.push(small(cx.text("drive.firstDaySample")));
        }
        if file
            .ai_disclosure
            .as_ref()
            .is_some_and(|told| told.contains_ai_generated)
        {
            out.push(small(cx.text("drive.aiMade")));
        }
        out.extend(
            file.labels
                .iter()
                .take(2)
                .map(|label| small(label.label_name.clone().into())),
        );
        out
    }

    /// What the columns beside the name are, for the place that is open: their texts, and how wide each is. Beside the
    /// details of a file there are fewer of them, so that names can still be read.
    pub fn columns(&self) -> &'static [(&'static str, f32)] {
        let columns: &'static [(&'static str, f32)] = match &self.place {
            Place::Home => &[("reason", 200.), ("owner", 140.), ("location", 140.)],
            Place::Drives => &[("role", 160.), ("modified", 140.)],
            Place::Trash => &[("owner", 140.), ("trashed", 140.), ("size", 90.)],
            Place::Storage => &[("modified", 140.), ("size", 110.)],
            Place::Recent => &[("owner", 140.), ("opened", 140.), ("location", 140.)],
            Place::Search(_) => &[("modified", 140.), ("owner", 140.), ("location", 140.)],
            _ if self.sort().by == By::Opened => {
                &[("owner", 140.), ("opened", 140.), ("size", 90.)]
            }
            _ => &[("owner", 140.), ("modified", 140.), ("size", 90.)],
        };
        let mut room = f32::from(self.width) - NAME;
        let fit = columns
            .iter()
            .take_while(|(_, width)| {
                room -= width;
                room >= 0.
            })
            .count();
        &columns[..fit]
    }

    fn cell(&self, column: &str, file: &File, cx: &App) -> SharedString {
        match column {
            "owner" => self.owner_of(file, cx),
            "modified" => cx.short(file.modified()),
            "opened" => file.opened().map_or("\u{2014}".into(), |at| cx.short(at)),
            "trashed" => file.trashed().map_or("\u{2014}".into(), |at| cx.short(at)),
            "size" if file.size.is_some() => when::size(file.bytes()).into(),
            "size" => "\u{2014}".into(),
            "location" => self.location_of(file, cx),
            "role" => file
                .role
                .as_deref()
                .map_or("".into(), |role| cx.text(&format!("drive.role.{role}"))),
            "reason" => {
                let opened = file.opened().unwrap_or_default() >= file.modified();
                let reason = cx.text(if opened {
                    "drive.youOpened"
                } else {
                    "drive.lastModified"
                });
                format!("{reason} \u{b7} {}", cx.short(touched(file))).into()
            }
            _ => "".into(),
        }
    }
    pub fn owner_of(&self, file: &File, cx: &App) -> SharedString {
        if file.owner.me {
            cx.text("drive.me")
        } else {
            file.owner.name.clone().into()
        }
    }
    /// The place a file that is not in the trash is listed in.
    pub fn place_of(&self, file: &File) -> Place {
        let over = self.files().and_then(|files| files.path(file).next());
        match over {
            Some(folder) => Place::Folder(folder.id.clone()),
            None if file.is_drive() => Place::Drives,
            None if file.is_shared() => Place::Shared,
            None => Place::Mine,
        }
    }
    /// The folder a file is in, or the place it is found in.
    pub fn location_of(&self, file: &File, cx: &App) -> SharedString {
        let over = self
            .files()
            .and_then(|files| files.path(file).next())
            .map(|folder| folder.name.clone().into());
        over.unwrap_or_else(|| {
            cx.text(if file.is_drive() {
                "drive.page.projects"
            } else if file.is_shared() {
                "drive.page.shared"
            } else {
                "drive.page.files"
            })
        })
    }

    fn draw_line(
        &self,
        file: &File,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let (icon, color) = file.icon();
        let chosen = self.choice.has(&file.id);
        let at = self.choice.at.as_deref() == Some(&file.id);
        let line = row()
            .id(SharedString::from(file.id.clone()))
            .role(Role::ListItem)
            .group("line")
            .h(px(LINE))
            .w_full()
            .gap(px(12.))
            .px(px(8.))
            .rounded(px(6.))
            .border_1()
            .border_color(if at {
                paint.primary
            } else {
                gpui::transparent_black()
            })
            .map(|line| {
                if chosen {
                    line.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                } else {
                    line.hover(|line| line.bg(paint.surface_container))
                }
            })
            .child(symbol(icon).size(px(20.)).flex_none().text_color(color))
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .gap(px(6.))
                    .child(div().min_w_0().truncate().child(file.name.clone()))
                    .children(self.signs(file, cx)),
            )
            .children(self.columns().iter().map(|(column, width)| {
                quiet(self.cell(column, file, cx), cx)
                    .w(px(*width))
                    .flex_none()
                    .truncate()
                    .text_size(px(13.))
            }))
            .child(self.more_button(file, cx));
        self.active(line, file, cx)
            .named(format!("file {}", file.name))
    }

    fn draw_card(
        &self,
        file: &File,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let (icon, color) = file.icon();
        let chosen = self.choice.has(&file.id);
        let at = self.choice.at.as_deref() == Some(&file.id);
        let cover = file
            .cover()
            .and_then(|path| picture(&path, window, cx))
            .map(|picture| {
                picture
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover)
                    .into_any_element()
            });
        let inside = cover.unwrap_or_else(|| match &file.preview {
            // Its first words, where there is no picture of it.
            Some(words) if !words.trim().is_empty() => div()
                .size_full()
                .p(px(12.))
                .text_size(px(9.))
                .line_height(px(13.))
                .text_color(paint.on_surface_variant)
                .child(words.chars().take(420).collect::<String>())
                .into_any_element(),
            _ => row()
                .size_full()
                .justify_center()
                .child(symbol(icon).size(px(52.)).text_color(color))
                .into_any_element(),
        });
        let width = (f32::from(self.width) - 32. + GAP) / self.rows.columns as f32 - GAP;
        let card = column()
            .id(SharedString::from(file.id.clone()))
            .role(Role::ListItem)
            .w(px(width))
            .h(px(CARD))
            .p(px(8.))
            .gap(px(8.))
            .rounded(px(10.))
            .border_1()
            .border_color(if at {
                paint.primary
            } else {
                gpui::transparent_black()
            })
            .map(|card| {
                if chosen {
                    card.bg(paint.primary_container)
                } else {
                    card.bg(paint.surface_container)
                        .hover(|card| card.bg(paint.surface_container_high))
                }
            })
            .child(
                row()
                    .h(px(24.))
                    .gap(px(8.))
                    .child(symbol(icon).size(px(18.)).flex_none().text_color(color))
                    .child(div().flex_1().min_w_0().truncate().child(file.name.clone()))
                    .child(self.more_button(file, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .rounded(px(6.))
                    .overflow_hidden()
                    .bg(paint.surface)
                    .child(inside),
            )
            .child(
                row()
                    .h(px(18.))
                    .gap(px(6.))
                    .child(
                        quiet(
                            self.cell(
                                if self.place == Place::Home {
                                    "reason"
                                } else {
                                    "modified"
                                },
                                file,
                                cx,
                            ),
                            cx,
                        )
                        .flex_1()
                        .truncate(),
                    )
                    .children(self.signs(file, cx).into_iter().take(3)),
            );
        self.active(card, file, cx)
            .named(format!("file {}", file.name))
    }

    /// Opens a file: a folder here, what can be shown here as a preview, and everything else in its own app.
    pub fn open_file(&mut self, file: &File, window: &mut Window, cx: &mut Context<Self>) {
        if self.files().is_some_and(|files| files.in_trash(&file.id)) {
            return self.say("drive.restoreFirst", window, cx);
        }
        if file.is_folder() {
            return go(&Place::Folder(file.id.clone()), window, cx);
        }
        if crate::content::is_shown_here(file) {
            return self.preview(file, window, cx);
        }
        self.open_document(file, window, cx);
    }
}

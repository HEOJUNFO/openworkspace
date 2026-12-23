//! The list on the left: the New button, the places, the shared drives, and how much of the storage is used.

use crate::{
    Drive,
    file::File,
    files::Dragged,
    go,
    listing::natural,
    menus,
    place::{PLACES, Place},
};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*, px};
use gpui_component::{menu::DropdownMenu, progress::Progress, scroll::ScrollableElement};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, row, side, side_button, side_head, side_row, symbol},
    when,
};

impl Drive {
    pub fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let view = cx.entity();
        let new = div().relative().named("new").child(
            side_button("new", "add", cx.text("drive.new"), cx)
                .dropdown_menu(move |menu, window, cx| menus::new_files(menu, &view, window, cx)),
        );
        let mut entries: Vec<AnyElement> = vec![];
        for (name, icon) in PLACES {
            let place = Place::named(name);
            let open = self.is_open(&place);
            let text = if name == "files" || name == "home" {
                format!("drive.page.{name}")
            } else if name == "shared-drives" {
                "drive.page.projects".to_owned()
            } else {
                format!("drive.page.{name}")
            };
            let to = place.clone();
            let mut entry = side_row(name, open, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(cx.text(&text)))
                .on_click(cx.listener(move |_, _, window, cx| go(&to, window, cx)));
            if place == Place::Drives {
                let icon = if self.drives_shown {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                };
                let label = if self.drives_shown {
                    "drive.collapse"
                } else {
                    "drive.expand"
                };
                entry = entry.child(
                    side_button("unfold", icon, cx.text(label), cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.drives_shown = !this.drives_shown;
                            cx.notify();
                        }))
                        .named("unfold"),
                );
            }
            if place == Place::Mine {
                let ground = cx.paint().chrome_selected;
                entry = entry
                    .drag_over::<Dragged>(move |entry, _, _, _| entry.bg(ground))
                    .on_drop(cx.listener(|this, dragged: &Dragged, window, cx| {
                        this.move_to(dragged.files.clone(), None, window, cx);
                    }));
            }
            if place == Place::Trash {
                let ground = cx.paint().chrome_selected;
                entry = entry
                    .drag_over::<Dragged>(move |entry, _, _, _| entry.bg(ground))
                    .on_drop(cx.listener(|this, dragged: &Dragged, window, cx| {
                        this.trash(dragged.files.clone(), window, cx);
                    }));
            }
            entries.push(entry.named(format!("place {name}")).into_any_element());
            if place == Place::Drives && self.drives_shown {
                entries.extend(self.drives().map(|drive| self.draw_drive(drive, cx)));
            }
        }
        let settings = side_button("drive-settings", "settings", cx.text("drive.settings"), cx)
            .on_click(cx.listener(|this, _, window, cx| this.open_settings(window, cx)))
            .named("drive-settings");
        side(cx)
            .child(side_head(
                cx.text("drive.name"),
                row().child(settings).child(new),
            ))
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .gap(px(1.))
                        .pb(px(12.))
                        .children(entries),
                ),
            )
            .children(self.draw_storage(cx))
    }

    /// The shared drives the person is in, by name.
    pub fn drives(&self) -> impl Iterator<Item = &File> {
        let mut drives: Vec<&File> = self
            .files()
            .into_iter()
            .flat_map(|files| files.kept())
            .filter(|file| file.is_drive())
            .collect();
        drives.sort_by(|a, b| natural(&a.name, &b.name));
        drives.into_iter()
    }

    fn draw_drive(&self, drive: &File, cx: &mut Context<Self>) -> AnyElement {
        let place = Place::Folder(drive.id.clone());
        let (open, id) = (self.is_open(&place), drive.id.clone());
        let ground = cx.paint().chrome_selected;
        side_row(SharedString::from(drive.id.clone()), open, cx)
            .ml(px(30.))
            .child(div().flex_1().truncate().child(drive.name.clone()))
            .on_click(cx.listener(move |_, _, window, cx| go(&place, window, cx)))
            .when(drive.capabilities.can_create_child, |row| {
                row.drag_over::<Dragged>(move |row, _, _, _| row.bg(ground))
                    .on_drop(cx.listener(move |this, dragged: &Dragged, window, cx| {
                        this.move_to(dragged.files.clone(), Some(id.clone()), window, cx);
                    }))
            })
            .named(format!("drive {}", drive.name))
            .into_any_element()
    }

    /// Whether a place is the open one, or holds the folder that is.
    fn is_open(&self, place: &Place) -> bool {
        if self.place == *place {
            return true;
        }
        let Some(folder) = self.folder() else {
            return false;
        };
        let top = self
            .files()
            .and_then(|files| files.path(folder).last())
            .unwrap_or(folder);
        match place {
            Place::Folder(id) => top.id == *id,
            Place::Drives => top.is_drive() && !self.drives_shown,
            Place::Shared => folder.is_shared(),
            Place::Mine => !top.is_drive() && !folder.is_shared(),
            _ => false,
        }
    }

    fn draw_storage(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let storage = self.storage.ready()?;
        let most = storage.effective_quota_bytes;
        if most <= 0. {
            return None;
        }
        let part = (storage.used_bytes / most * 100.) as f32;
        let used = [
            ("used", when::size(storage.used_bytes as i64).into()),
            ("quota", when::size(most as i64).into()),
        ];
        Some(
            column()
                .id("storage-used")
                .role(gpui::Role::Button)
                .relative()
                .flex_none()
                .gap(px(6.))
                .mx(px(8.))
                .mb(px(12.))
                .p(px(8.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|storage| storage.bg(cx.paint().chrome_hover))
                .child(Progress::new("storage").value(part).h(px(4.)))
                .child(
                    row()
                        .text_size(px(12.))
                        .opacity(0.85)
                        .child(cx.text_with("drive.storageUsed", &used)),
                )
                .on_click(cx.listener(|_, _, window, cx| go(&Place::Storage, window, cx)))
                .named("storage-used")
                .into_any_element(),
        )
    }
}

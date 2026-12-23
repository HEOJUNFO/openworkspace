//! Where to move files: the folders one by one, from where the files are, up to all the places a file can be.

use crate::{Drive, catalog::Catalog, file::File, listing::natural};
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use ows_ui::{
    Named, Paints, Words,
    parts::{Ask, column, empty, icon_button, row, symbol},
};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
enum At {
    /// The person's own files and the shared drives, side by side.
    All,
    Mine,
    Folder(String),
}

pub struct Folders {
    catalog: Arc<Catalog>,
    moved: Vec<File>,
    at: At,
}

impl Folders {
    fn new(catalog: Arc<Catalog>, moved: Vec<File>) -> Self {
        let first = &moved[0];
        let at = match &first.parent_id {
            Some(id) if catalog.get(id).is_some() => At::Folder(id.clone()),
            Some(_) => At::All,
            None if first.owner.me => At::Mine,
            None => At::All,
        };
        Self { catalog, moved, at }
    }

    /// The folder that is open as a target. None where files cannot be put, or are already.
    fn target(&self) -> Option<Option<String>> {
        let target = match &self.at {
            At::All => return None,
            At::Mine => None,
            At::Folder(id) => {
                if !self.catalog.get(id)?.capabilities.can_create_child {
                    return None;
                }
                Some(id.clone())
            }
        };
        self.moved
            .iter()
            .any(|file| file.parent_id != target || (target.is_none() && !file.owner.me))
            .then_some(target)
    }

    fn inside(&self) -> Vec<&File> {
        let mut folders: Vec<&File> = self
            .catalog
            .kept()
            .filter(|file| match &self.at {
                At::All => file.is_drive(),
                At::Mine => {
                    file.is_folder()
                        && !file.is_drive()
                        && file.owner.me
                        && file
                            .parent_id
                            .as_ref()
                            .is_none_or(|id| self.catalog.get(id).is_none())
                }
                At::Folder(id) => file.is_folder() && file.parent_id.as_ref() == Some(id),
            })
            .filter(|folder| !self.moved.iter().any(|file| file.id == folder.id))
            .collect();
        folders.sort_by(|a, b| natural(&a.name, &b.name));
        folders
    }

    fn up(&mut self, cx: &mut Context<Self>) {
        self.at = match &self.at {
            At::Folder(id) => match self.catalog.get(id) {
                Some(folder) if folder.is_drive() => At::All,
                Some(folder) => match self.catalog.path(folder).next() {
                    Some(over) => At::Folder(over.id.clone()),
                    None if folder.owner.me => At::Mine,
                    None => At::All,
                },
                None => At::All,
            },
            _ => At::All,
        };
        cx.notify();
    }

    fn line(
        &self,
        name: String,
        icon: (&str, gpui::Hsla),
        text: SharedString,
        to: At,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let paint = cx.paint();
        row()
            .id(SharedString::from(name.clone()))
            .role(gpui::Role::Button)
            .aria_label(text.clone())
            .relative()
            .h(px(40.))
            .gap(px(10.))
            .px(px(8.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|line| line.bg(paint.surface_container_high))
            .child(symbol(icon.0).size(px(20.)).text_color(icon.1))
            .child(div().flex_1().min_w_0().truncate().child(text))
            .child(
                symbol("chevron_right")
                    .size(px(18.))
                    .text_color(paint.on_surface_variant),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.at = to.clone();
                cx.notify();
            }))
            .named(name)
    }
}

impl Render for Folders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let title: SharedString = match &self.at {
            At::All => cx.text("drive.allLocations"),
            At::Mine => cx.text("drive.page.files"),
            At::Folder(id) => self
                .catalog
                .get(id)
                .map_or("".into(), |folder| folder.name.clone().into()),
        };
        let mut lines = vec![];
        if self.at == At::All {
            lines.push(
                self.line(
                    "into files".into(),
                    ("folder", paint.on_surface_variant),
                    cx.text("drive.page.files"),
                    At::Mine,
                    cx,
                )
                .into_any_element(),
            );
        }
        let folders: Vec<File> = self.inside().into_iter().cloned().collect();
        for folder in folders {
            lines.push(
                self.line(
                    format!("into {}", folder.name),
                    folder.icon(),
                    folder.name.clone().into(),
                    At::Folder(folder.id),
                    cx,
                )
                .into_any_element(),
            );
        }
        let nothing = lines.is_empty();
        let target = self.target();
        column()
            .gap(px(8.))
            .child(
                row()
                    .gap(px(6.))
                    .when(self.at != At::All, |head| {
                        head.child(
                            icon_button("up", "arrow_back", cx.text("drive.back"))
                                .on_click(cx.listener(|this, _, _, cx| this.up(cx)))
                                .named("up"),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .h(px(280.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .child(
                        column()
                            .size_full()
                            .p(px(4.))
                            .overflow_y_scrollbar()
                            .children(lines)
                            .when(nothing, |list| {
                                list.child(empty("folder", cx.text("drive.noFolders"), None, cx))
                            }),
                    ),
            )
            .child(
                div()
                    .h(px(20.))
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .children(
                        (target.is_none() && self.at != At::All)
                            .then(|| cx.text("drive.cannotMoveHere")),
                    ),
            )
    }
}

impl Drive {
    /// Asks where to, and moves.
    pub fn ask_where(&mut self, files: Vec<File>, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(catalog), Some(first)) = (self.catalog.ready().cloned(), files.first()) else {
            return;
        };
        let title = if files.len() == 1 {
            cx.text_with("drive.moveNamed", &[("name", (&first.name).into())])
        } else {
            cx.text_with("drive.moveSeveral", &[("count", files.len().into())])
        };
        let folders: Entity<Folders> = cx.new(|_| Folders::new(catalog, files.clone()));
        let (drawn, view) = (folders.clone(), cx.entity());
        Ask::new(title, cx.text("drive.moveHere")).width(520.).open(
            move |_, _| drawn.clone().into_any_element(),
            move |window, cx| {
                let Some(target) = folders.read(cx).target() else {
                    return false;
                };
                view.update(cx, |this, cx| {
                    this.move_to(files.clone(), target, window, cx)
                });
                true
            },
            window,
            cx,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog::tests::file, file::Owner};

    #[test]
    fn files_go_neither_where_they_are_nor_into_themselves() {
        let mine = |id: &str, kind: &str, parent: Option<&str>| File {
            owner: Owner {
                me: true,
                ..Default::default()
            },
            ..file(id, kind, parent)
        };
        let files = vec![
            mine("a", "folder", None),
            mine("b", "folder", None),
            mine("in", "folder", Some("a")),
            mine("plan", "doc", Some("a")),
        ];
        let catalog = Arc::new(Catalog::new(files.clone()));
        let mut folders = Folders::new(catalog.clone(), vec![files[3].clone()]);
        assert_eq!(
            (folders.at.clone(), folders.target()),
            (At::Folder("a".into()), None)
        );
        folders.at = At::Mine;
        assert_eq!(folders.target(), Some(None));
        assert_eq!(folders.inside().len(), 2);
        let folders = Folders::new(catalog, vec![files[0].clone()]);
        assert_eq!(
            folders
                .inside()
                .iter()
                .map(|f| &f.id[..])
                .collect::<Vec<_>>(),
            ["b"]
        );
    }
}

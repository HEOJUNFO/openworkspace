//! Choosing which folders of Drive are kept on this computer: a tree of them, each with what it brings along.

use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement, Render, Role, SharedString, Styled,
    Window, div, prelude::*, px,
};
use gpui_component::{Disableable, checkbox::Checkbox, scroll::ScrollableElement};
use ows_sync::remote::{Entry, Id, MINE, Remote, Sort};
use ows_ui::{
    Answer, Loaded, Named, Paints, Words,
    parts::{column, failed, quiet, row, side_section, symbol, waiting_rows},
    when::size,
    work::aside,
};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

/// A folder of Drive, and what would come with it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Branch {
    id: Id,
    name: String,
    /// The folders in it, by name.
    folders: Vec<Branch>,
    /// What is in it and in every folder below.
    files: usize,
    size: u64,
}

/// The person's own files and the folders they reach otherwise, shared Drives among them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Trees {
    mine: Vec<Branch>,
    shared: Vec<Branch>,
}

impl Trees {
    fn grow(entries: Vec<Entry>, my_files: &str) -> Self {
        let there: Vec<&Entry> = entries.iter().filter(|entry| !entry.trashed).collect();
        let ids: BTreeSet<&str> = there.iter().map(|entry| entry.id.as_str()).collect();
        let mut within: HashMap<&str, Vec<&Entry>> = HashMap::new();
        let mut tops: Vec<&Entry> = vec![];
        for entry in there {
            match entry.parent.as_deref() {
                Some(parent) if parent == MINE || ids.contains(parent) => {
                    within.entry(parent).or_default().push(entry);
                }
                _ if entry.sort == Sort::Folder => tops.push(entry),
                // A file someone shared by itself is in no folder that could be kept.
                _ => {}
            }
        }
        let mine = Branch::grow(MINE, my_files, &within, 0);
        let mut shared: Vec<Branch> = tops
            .iter()
            .map(|top| Branch::grow(&top.id, &top.name, &within, 0))
            .collect();
        shared.sort_by_key(Branch::order);
        Self {
            mine: vec![mine],
            shared,
        }
    }
    fn find(&self, id: &str) -> Option<&Branch> {
        let mut all = self.mine.iter().chain(&self.shared);
        all.find_map(|branch| branch.find(id))
    }
}

impl Branch {
    fn grow(id: &str, name: &str, within: &HashMap<&str, Vec<&Entry>>, depth: usize) -> Self {
        let mut branch = Self {
            id: id.into(),
            name: name.into(),
            folders: vec![],
            files: 0,
            size: 0,
        };
        // Folders that lie in each other have no end.
        for entry in within.get(id).into_iter().flatten().filter(|_| depth < 100) {
            if entry.sort == Sort::Folder {
                let folder = Self::grow(&entry.id, &entry.name, within, depth + 1);
                branch.files += folder.files;
                branch.size += folder.size;
                branch.folders.push(folder);
            } else if entry.kept_there.is_none() {
                branch.files += 1;
                if entry.sort == Sort::File {
                    branch.size += entry.size;
                }
            }
        }
        branch.folders.sort_by_key(Self::order);
        branch
    }
    fn order(&self) -> (String, Id) {
        (self.name.to_lowercase(), self.id.clone())
    }
    fn find(&self, id: &str) -> Option<&Self> {
        if self.id == id {
            return Some(self);
        }
        self.folders.iter().find_map(|folder| folder.find(id))
    }
}

pub struct Choose {
    trees: Loaded<Trees>,
    remote: Arc<dyn Remote>,
    open: BTreeSet<Id>,
    pub chosen: BTreeSet<Id>,
}

impl Choose {
    /// Shows `chosen` as chosen, or the person's own files where nothing is yet.
    pub fn new(remote: Arc<dyn Remote>, chosen: &[Id], cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            trees: Loaded::Waiting,
            remote,
            open: BTreeSet::from([MINE.to_owned()]),
            chosen: chosen.iter().cloned().collect(),
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        self.trees = Loaded::Waiting;
        let (remote, my_files) = (self.remote.clone(), cx.text("sync.myFiles"));
        let read = move || -> Answer<Trees> { Ok(Trees::grow(remote.list()?, &my_files)) };
        let answer = aside(read);
        cx.spawn(async move |this, cx| {
            if let Ok(trees) = answer.await {
                let _ = this.update(cx, |this, cx| {
                    this.trees.take(trees);
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    /// How many files and bytes the chosen folders hold together.
    pub fn whole(&self) -> Option<(usize, u64)> {
        let trees = self.trees.ready()?;
        let within = |id: &Id| {
            let mut others = self.chosen.iter().filter(|other| *other != id);
            others.any(|other| {
                let other = trees.find(other);
                other.is_some_and(|other| other.find(id).is_some())
            })
        };
        let chosen = self.chosen.iter().filter(|id| !within(id));
        let chosen = chosen.filter_map(|id| trees.find(id));
        Some(chosen.fold((0, 0), |(files, size), branch| {
            (files + branch.files, size + branch.size)
        }))
    }

    fn tick(&mut self, id: &Id, on: bool, cx: &mut Context<Self>) {
        if on {
            self.chosen.insert(id.clone());
            // What is in it comes with it.
            let inside = self.trees.ready().and_then(|trees| trees.find(id)).cloned();
            self.chosen.retain(|other| {
                let inside = inside.as_ref().and_then(|branch| branch.find(other));
                other == id || inside.is_none()
            });
        } else {
            self.chosen.remove(id);
        }
        cx.notify();
    }

    fn rows(
        &self,
        branch: &Branch,
        depth: usize,
        comes: bool,
        rows: &mut Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) {
        let paint = cx.paint();
        let chosen = self.chosen.contains(&branch.id);
        let open = self.open.contains(&branch.id);
        let fold = {
            let id = branch.id.clone();
            let shown = if open {
                "keyboard_arrow_down"
            } else {
                "chevron_right"
            };
            div()
                .id(SharedString::from(format!("fold {id}")))
                .relative()
                .size(px(24.))
                .flex_none()
                .rounded(px(4.))
                .when(!branch.folders.is_empty(), |fold| {
                    fold.role(Role::Button)
                        .aria_label(cx.text_with(
                            if open {
                                "sync.choose.close"
                            } else {
                                "sync.choose.open"
                            },
                            &[("name", branch.name.as_str().into())],
                        ))
                        .aria_expanded(open)
                        .cursor_pointer()
                        .hover(|fold| fold.bg(paint.surface_container_high))
                        .child(symbol(shown).size(px(24.)))
                        .named(format!("fold {}", branch.name))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.open.remove(&id) {
                                this.open.insert(id.clone());
                            }
                            cx.notify();
                        }))
                })
        };
        let brings = cx.text_with(
            "sync.choose.brings",
            &[
                ("count", branch.files.into()),
                ("size", size(branch.size as i64).into()),
            ],
        );
        let id = branch.id.clone();
        rows.push(
            row()
                .h(px(36.))
                .pl(px(8. + depth as f32 * 24.))
                .pr(px(12.))
                .gap(px(4.))
                .hover(|row| row.bg(paint.surface_hover))
                .child(fold)
                .child(
                    div()
                        .relative()
                        .child(
                            Checkbox::new(SharedString::from(format!("keep {id}")))
                                .checked(chosen || comes)
                                .disabled(comes)
                                .accessibility_label(branch.name.clone())
                                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                                    this.tick(&id, *on, cx)
                                })),
                        )
                        .named(format!("keep {}", branch.name)),
                )
                .child(
                    symbol("folder")
                        .size(px(20.))
                        .mx(px(4.))
                        .text_color(paint.on_surface_variant),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(branch.name.clone()),
                )
                .child(quiet(brings, cx).flex_none())
                .into_any_element(),
        );
        if open {
            for folder in &branch.folders {
                self.rows(folder, depth + 1, comes || chosen, rows, cx);
            }
        }
    }
}

impl Render for Choose {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let frame = |content: AnyElement| -> Div {
            column()
                .w_full()
                .h(px(300.))
                .border_1()
                .border_color(paint.outline_variant)
                .rounded(px(8.))
                .overflow_hidden()
                .child(content)
        };
        let trees = match &self.trees {
            Loaded::Waiting => return frame(waiting_rows(5).into_any_element()),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                return frame(failed(error, again, cx).into_any_element());
            }
            Loaded::Ready(trees) => trees.clone(),
        };
        let mut rows = vec![];
        for branch in &trees.mine {
            self.rows(branch, 0, false, &mut rows, cx);
        }
        if !trees.shared.is_empty() {
            rows.push(side_section(cx.text("sync.choose.shared")).into_any_element());
        }
        for branch in &trees.shared {
            self.rows(branch, 0, false, &mut rows, cx);
        }
        frame(
            column()
                .id("folders")
                .size_full()
                .py(px(6.))
                .overflow_y_scrollbar()
                .children(rows)
                .into_any_element(),
        )
    }
}

/// How much the chosen folders bring, and whether it has room.
pub fn whole(choose: &Choose, room: Option<u64>, cx: &App) -> Option<(SharedString, bool)> {
    let (files, bytes) = choose.whole()?;
    let fits = room.is_none_or(|room| bytes < room);
    let given = [
        ("count", files.into()),
        ("size", size(bytes as i64).into()),
        ("room", size(room.unwrap_or_default() as i64).into()),
    ];
    let text = match room {
        None => "sync.choose.whole",
        Some(_) if fits => "sync.choose.fits",
        Some(_) => "sync.choose.tooMuch",
    };
    Some((cx.text_with(text, &given), fits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_sync::{remote::Rights, view::mine};

    fn entry(id: &str, parent: Option<&str>, sort: Sort, size: u64) -> Entry {
        Entry {
            id: id.into(),
            parent: parent.map(Into::into),
            sort,
            size,
            rights: Rights::default(),
            ..mine(id)
        }
    }

    #[test]
    fn a_folder_brings_what_is_in_it_and_below() {
        let entries = vec![
            entry("team", Some(MINE), Sort::Folder, 0),
            entry("deep", Some("team"), Sort::Folder, 0),
            entry("a", Some("deep"), Sort::File, 5),
            entry("b", Some(MINE), Sort::File, 7),
            entry("sheet", Some("team"), Sort::Document("sheet".into()), 900),
            entry("policies", None, Sort::Folder, 0),
            entry("c", Some("policies"), Sort::File, 1),
            // Shared by itself, out of a folder that is not theirs to see.
            entry("lone", Some("unseen"), Sort::File, 3),
            entry("inner", Some("unseen"), Sort::Folder, 0),
        ];
        let trees = Trees::grow(entries, "My files");
        let brings = |id: &str| trees.find(id).map(|branch| (branch.files, branch.size));
        assert_eq!(brings(MINE), Some((3, 12)));
        assert_eq!(brings("team"), Some((2, 5)));
        assert_eq!(brings("deep"), Some((1, 5)));
        let shared: Vec<_> = trees.shared.iter().map(|top| top.id.as_str()).collect();
        assert_eq!(shared, ["inner", "policies"]);
    }

    #[test]
    fn folders_in_each_other_have_an_end() {
        let entries = vec![
            entry("one", Some("two"), Sort::Folder, 0),
            entry("two", Some("one"), Sort::Folder, 0),
        ];
        assert_eq!(Trees::grow(entries, "").shared, []);
    }
}

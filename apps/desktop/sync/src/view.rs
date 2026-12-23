//! Drive as it belongs into the synced folder: the folders the person chose stand side by side in it, each with
//! everything in it.

use crate::{
    known::TOP,
    names::{System, encode, passed_over},
    remote::{Entry, Id, MINE, Rights, Sort},
};
use std::collections::HashMap;

pub struct View<'a> {
    all: &'a HashMap<Id, Entry>,
    mine: Entry,
    /// The folder each entry is in, for those that belong here.
    parent: HashMap<&'a str, &'a str>,
    children: HashMap<&'a str, Vec<&'a str>>,
}

/// Where an entry of Drive is, seen from the synced folder.
pub enum Where<'a> {
    Gone,
    /// It is there, and in no folder that is kept here.
    Away(&'a Entry),
    /// It is there, in this folder.
    In(&'a Entry, &'a str),
}

impl<'a> View<'a> {
    /// `places` are the ids of the folders that are kept here, and `my_files` the name of the person's own Drive.
    pub fn new(
        all: &'a HashMap<Id, Entry>,
        places: &'a [Id],
        my_files: &str,
        system: System,
    ) -> Self {
        // A folder that is called like something temporary is not made here, so nothing in it can be here either.
        let hides = |id: &str| {
            let entry = all.get(id);
            entry.is_some_and(|entry| passed_over(&encode(&entry.name, system)))
        };
        let mut parent: HashMap<&str, &str> = HashMap::new();
        let mut settled: HashMap<&str, bool> = HashMap::new();
        for place in places {
            let there = place == MINE || (all.contains_key(place) && !trashed(all, place));
            settled.insert(place, there);
            if there {
                parent.insert(place, TOP);
            }
        }
        for id in all.keys() {
            // Up until a folder whose answer is known, and then down again with it.
            let mut chain: Vec<&str> = vec![];
            let mut at = id.as_str();
            let mut answer = loop {
                if let Some(answer) = settled.get(at) {
                    break *answer && !hides(at);
                }
                let Some(entry) = all.get(at) else {
                    break false;
                };
                chain.push(at);
                if entry.trashed || chain.len() > all.len() {
                    break false;
                }
                match entry.parent.as_deref() {
                    Some(above) if above != at => at = above,
                    _ => break false,
                }
            };
            for id in chain.into_iter().rev() {
                settled.insert(id, answer);
                if answer && let Some(above) = all[id].parent.as_deref() {
                    parent.insert(id, above);
                }
                answer &= !hides(id);
            }
        }
        let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
        for (id, above) in &parent {
            children.entry(above).or_default().push(id);
        }
        // Always in the same order, so that of two with one name the older keeps it.
        for ids in children.values_mut() {
            ids.sort_unstable();
        }
        Self {
            all,
            mine: mine(my_files),
            parent,
            children,
        }
    }

    pub fn find(&self, id: &str) -> Where<'_> {
        match (self.entry(id), self.parent.get(id)) {
            (Some(entry), Some(parent)) => Where::In(entry, parent),
            (Some(entry), None) if !trashed(self.all, id) => Where::Away(entry),
            _ => Where::Gone,
        }
    }
    fn entry(&self, id: &str) -> Option<&Entry> {
        if id == MINE {
            Some(&self.mine)
        } else {
            self.all.get(id)
        }
    }
    /// The entries in a folder, or the kept folders themselves for `TOP`.
    pub fn of(&self, folder: &str) -> impl Iterator<Item = &Entry> {
        let ids = self.children.get(folder).into_iter().flatten();
        ids.filter_map(|id| self.entry(id))
    }
}

/// The top of the person's own Drive, which has no entry there.
pub fn mine(name: &str) -> Entry {
    Entry {
        id: MINE.into(),
        parent: None,
        name: name.into(),
        sort: Sort::Folder,
        revision: 0,
        size: 0,
        modified_ms: 0,
        rights: Rights {
            add: true,
            ..Default::default()
        },
        kept_there: None,
        trashed: false,
    }
}

/// Whether an entry is in Trash, by itself or with a folder it is in.
fn trashed(all: &HashMap<Id, Entry>, id: &str) -> bool {
    let mut at = Some(id);
    for _ in 0..=all.len() {
        let Some(entry) = at.and_then(|id| all.get(id)) else {
            return false;
        };
        if entry.trashed {
            return true;
        }
        at = entry.parent.as_deref();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(entries: &[(&str, Option<&str>, bool)]) -> HashMap<Id, Entry> {
        let entry = |(id, parent, trashed): &(&str, Option<&str>, bool)| Entry {
            id: (*id).into(),
            parent: parent.map(Into::into),
            name: (*id).into(),
            sort: Sort::Folder,
            revision: 0,
            size: 0,
            modified_ms: 0,
            rights: Rights::default(),
            kept_there: None,
            trashed: *trashed,
        };
        let entries = entries.iter().map(entry);
        entries.map(|entry| (entry.id.clone(), entry)).collect()
    }

    fn shape(view: &View, id: &str) -> String {
        match view.find(id) {
            Where::Gone => "gone".into(),
            Where::Away(_) => "away".into(),
            Where::In(_, parent) => format!("in {parent}"),
        }
    }

    #[test]
    fn chosen_folders_stand_side_by_side() {
        let all = all(&[
            ("a", Some(MINE), false),
            ("b", Some("a"), false),
            ("c", Some("b"), false),
            ("other", Some(MINE), false),
            ("shared", None, false),
            ("in-shared", Some("shared"), false),
            ("lone", Some("unseen"), false),
            ("trash", Some("b"), true),
            ("in-trash", Some("trash"), false),
            ("later.tmp", Some("b"), false),
            ("in-later", Some("later.tmp"), false),
        ]);
        let places = ["b".to_owned(), "shared".to_owned()];
        let view = View::new(&all, &places, "My files", System::Mac);
        for (id, expected) in [
            ("a", "away"),
            ("b", "in /"),
            ("c", "in b"),
            ("other", "away"),
            ("shared", "in /"),
            ("in-shared", "in shared"),
            ("lone", "away"),
            ("trash", "gone"),
            ("in-trash", "gone"),
            ("later.tmp", "in b"),
            ("in-later", "away"),
            ("nowhere", "gone"),
            (MINE, "away"),
        ] {
            assert_eq!(shape(&view, id), expected, "{id}");
        }
        // A chosen folder in another chosen one stands at the top alone.
        let places = [MINE.to_owned(), "b".to_owned()];
        let view = View::new(&all, &places, "My files", System::Mac);
        assert_eq!(shape(&view, "b"), "in /");
        assert_eq!(shape(&view, "a"), "in ");
        let ids = |folder| {
            view.of(folder)
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(TOP), ["", "b"]);
        assert_eq!(ids("a"), Vec::<&str>::new());
        assert_eq!(ids(MINE), ["a", "other"]);
    }
}

//! What is in the synced folder, and which entry of it is which entry both agreed on.
//!
//! A file keeps its place in Drive, with its history and who it is shared with, when it is renamed or moved here: it
//! is found again by what it is (`Identity`), not by what it is called. A program that saves by writing a new file
//! and renaming it over the old one makes another file at the same place; there the place decides.

use crate::{
    files::{Files, Identity, Kind, Seen, is_absent},
    known::{self, Agreed, TOP},
    names::{self, passed_over},
    remote::Id,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    ops::Bound,
    path::{Path, PathBuf},
};

/// A path in the synced folder, with `/` between the names on every system. The folder itself is the empty one.
pub type Inner = String;

pub fn within(folder: &str, name: &str) -> Inner {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}
pub fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}
pub fn on_disk(root: &Path, inner: &str) -> PathBuf {
    let mut path = root.to_owned();
    path.extend(inner.split('/').filter(|name| !name.is_empty()));
    path
}

#[derive(Default)]
struct Listing {
    entries: Vec<(String, Seen)>,
    /// Names that are no text, as people would see them.
    unnamed: Vec<String>,
}

/// The names in the folder, as they were when they were last looked at.
pub struct Tree {
    root: PathBuf,
    folders: BTreeMap<Inner, Listing>,
    /// Folders that could not be read. What is in them is not known, which is not the same as nothing.
    unread: BTreeSet<Inner>,
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            folders: BTreeMap::new(),
            unread: BTreeSet::new(),
        }
    }
    pub fn unread(&self) -> &BTreeSet<Inner> {
        &self.unread
    }
    pub fn unnamed(&self) -> impl Iterator<Item = Inner> {
        self.folders.iter().flat_map(|(folder, listing)| {
            let names = listing.unnamed.iter();
            names.map(move |name| within(folder, name))
        })
    }

    /// Looks at everything.
    pub fn walk(&mut self, files: &dyn Files) {
        self.folders.clear();
        self.unread.clear();
        self.enter(files, String::new());
    }

    /// Looks again where something happened: at the folder it is in, and at itself where it is a folder.
    pub fn look_again(&mut self, files: &dyn Files, changed: &BTreeSet<Inner>) {
        let mut folders = BTreeSet::new();
        for path in changed {
            let mut folder = split(path).0;
            while !self.folders.contains_key(folder) && !folder.is_empty() {
                folder = split(folder).0;
            }
            folders.insert(folder.to_owned());
            if self.folders.contains_key(path) {
                folders.insert(path.clone());
            }
        }
        folders.extend(self.unread.iter().cloned());
        for folder in folders {
            let before: HashMap<String, Option<Identity>> = match self.folders.get(&folder) {
                Some(listing) => subfolders(listing).collect(),
                None if self.unread.contains(&folder) => HashMap::new(),
                // Its parent was looked at a moment ago, and it is not there any more.
                None => continue,
            };
            self.list(files, &folder);
            let after: Vec<_> = self
                .folders
                .get(&folder)
                .map_or(vec![], |listing| subfolders(listing).collect());
            for name in before.keys() {
                let still = |(other, identity): &(String, Option<Identity>)| {
                    other == name && *identity == before[name]
                };
                if !after.iter().any(still) {
                    self.leave(&within(&folder, name));
                }
            }
            for (name, _) in after {
                let inner = within(&folder, &name);
                if !self.folders.contains_key(&inner) && !self.unread.contains(&inner) {
                    self.enter(files, inner);
                }
            }
        }
    }

    fn enter(&mut self, files: &dyn Files, folder: Inner) {
        let mut waiting = vec![folder];
        while let Some(folder) = waiting.pop() {
            self.list(files, &folder);
            if let Some(listing) = self.folders.get(&folder) {
                waiting.extend(subfolders(listing).map(|(name, _)| within(&folder, &name)));
            }
        }
    }

    fn leave(&mut self, folder: &str) {
        let inside = format!("{folder}/");
        let range = (Bound::Included(inside.clone()), Bound::Unbounded);
        let gone: Vec<Inner> = self
            .folders
            .range(range)
            .map(|(path, _)| path.clone())
            .take_while(|path| path.starts_with(&inside))
            .collect();
        for path in gone {
            self.folders.remove(&path);
        }
        self.folders.remove(folder);
        self.unread
            .retain(|path| path != folder && !path.starts_with(&inside));
    }

    fn list(&mut self, files: &dyn Files, folder: &str) {
        match files.list(&on_disk(&self.root, folder)) {
            Ok(found) => {
                let mut listing = Listing::default();
                for (name, seen) in found {
                    match name.into_string() {
                        Ok(name) => listing.entries.push((name, seen)),
                        Err(name) => listing.unnamed.push(name.to_string_lossy().into_owned()),
                    }
                }
                listing.entries.sort_by(|one, other| one.0.cmp(&other.0));
                self.folders.insert(folder.to_owned(), listing);
                self.unread.remove(folder);
            }
            // It went since its parent was looked at. Where it did, the parent says so when it is looked at again.
            Err(error) if is_absent(&error) && !folder.is_empty() => {
                let still = files.look(&on_disk(&self.root, folder)).is_ok();
                self.leave(folder);
                if still {
                    self.unread.insert(folder.to_owned());
                }
            }
            Err(_) => {
                self.leave(folder);
                self.unread.insert(folder.to_owned());
            }
        }
    }

    /// Every entry, a folder before what is in it.
    pub fn nodes(&self) -> Nodes {
        let mut nodes = Nodes::default();
        let mut waiting = VecDeque::from([(None, String::new())]);
        while let Some((parent, folder)) = waiting.pop_front() {
            let Some(listing) = self.folders.get(&folder) else {
                continue;
            };
            for (name, seen) in &listing.entries {
                let at = nodes.all.len();
                let path = within(&folder, name);
                let over = passed_over(name);
                if seen.kind == Kind::Folder && !over {
                    waiting.push_back((Some(at), path.clone()));
                }
                nodes.all.push(Node {
                    parent,
                    name: name.clone(),
                    path,
                    seen: *seen,
                    over,
                });
                nodes.children.entry(parent).or_default().push(at);
            }
        }
        nodes
    }
}

fn subfolders(listing: &Listing) -> impl Iterator<Item = (String, Option<Identity>)> {
    let folders = listing
        .entries
        .iter()
        .filter(|(name, seen)| seen.kind == Kind::Folder && !passed_over(name));
    folders.map(|(name, seen)| (name.clone(), seen.identity))
}

#[derive(Clone, Debug)]
pub struct Node {
    /// None in the synced folder itself.
    pub parent: Option<usize>,
    pub name: String,
    pub path: Inner,
    pub seen: Seen,
    /// A file of the system or of a program at work, which is neither sent nor missed.
    pub over: bool,
}

#[derive(Default)]
pub struct Nodes {
    pub all: Vec<Node>,
    children: HashMap<Option<usize>, Vec<usize>>,
}
impl Nodes {
    pub fn of(&self, folder: Option<usize>) -> &[usize] {
        self.children.get(&folder).map_or(&[], Vec::as_slice)
    }
}

/// Which entry here is which one both agreed on.
#[derive(Default)]
pub struct Found {
    pub node_of: HashMap<Id, usize>,
    pub id_of: HashMap<usize, Id>,
    /// Entries that are here under the name of a temporary file: a program is in the middle of something.
    pub hidden: HashSet<Id>,
}
impl Found {
    fn pair(&mut self, id: &Id, node: usize) {
        self.node_of.insert(id.clone(), node);
        self.id_of.insert(node, id.clone());
    }
    /// The id of the folder an entry is in: none where that folder is new.
    pub fn parent<'a>(&'a self, node: &Node) -> Option<&'a str> {
        match node.parent {
            None => Some(TOP),
            Some(parent) => self.id_of.get(&parent).map(String::as_str),
        }
    }
}

fn same_sort(entry: &Agreed, seen: &Seen) -> bool {
    match entry.sort {
        known::Kind::Folder => seen.kind == Kind::Folder,
        known::Kind::File | known::Kind::Link => seen.kind == Kind::File,
    }
}

/// Whether this is the file that was agreed on, under whatever name. Without the time a file was made, a number the
/// system gave again would pass for it; then its bytes must look untouched too.
fn is(entry: &Agreed, seen: &Seen) -> bool {
    let known = &entry.seen;
    same_sort(entry, seen)
        && known.identity.is_some()
        && known.identity == seen.identity
        && (known.identity.is_some_and(|identity| identity.born != 0)
            || (known.size, known.modified) == (seen.size, seen.modified))
}

/// `link_at` reads which document a new file with the ending of a link stands for.
pub fn identify(
    entries: &HashMap<Id, Agreed>,
    nodes: &Nodes,
    link_at: impl Fn(&Node) -> Option<Id>,
) -> Found {
    let mut inside: HashMap<&str, Vec<&Agreed>> = HashMap::new();
    let mut known: HashMap<Identity, &Agreed> = HashMap::new();
    for entry in entries.values() {
        inside.entry(&entry.parent).or_default().push(entry);
        if let Some(identity) = entry.seen.identity {
            known.insert(identity, entry);
        }
    }
    let mut here: HashMap<Identity, Vec<usize>> = HashMap::new();
    for (at, node) in nodes.all.iter().enumerate() {
        if let Some(identity) = node.seen.identity {
            here.entry(identity).or_default().push(at);
        }
    }
    let elsewhere = |entry: &Agreed, not: usize| {
        let identity = entry.seen.identity?;
        let others = here.get(&identity)?.iter();
        others
            .copied()
            .find(|at| *at != not && is(entry, &nodes.all[*at].seen))
    };

    let mut found = Found::default();
    // Where the names are as they were, from the top down.
    let by_place = |found: &mut Found, from: (&str, Option<usize>)| {
        let mut waiting = VecDeque::from([(from.0.to_owned(), from.1)]);
        while let Some((id, folder)) = waiting.pop_front() {
            let names: HashMap<&str, usize> = nodes
                .of(folder)
                .iter()
                .map(|at| (nodes.all[*at].name.as_str(), *at))
                .collect();
            for entry in inside.get(id.as_str()).into_iter().flatten() {
                let Some(&at) = names.get(entry.here.as_str()) else {
                    continue;
                };
                let seen = &nodes.all[at].seen;
                if !same_sort(entry, seen)
                    || found.id_of.contains_key(&at)
                    || found.node_of.contains_key(&entry.id)
                {
                    continue;
                }
                // Two that changed their names with each other: each is where the other was, and both are there.
                let another = seen.identity.and_then(|identity| known.get(&identity));
                let exchanged = another.is_some_and(|another| {
                    another.id != entry.id && is(another, seen) && elsewhere(another, at).is_none()
                }) && !is(entry, seen)
                    && elsewhere(entry, at).is_some();
                // Two that were given one name: the file itself says which of them it is.
                let of_another = another.is_some_and(|another| {
                    let one_name = another.parent == entry.parent && another.here == entry.here;
                    another.id != entry.id && one_name && is(another, seen)
                });
                if exchanged || of_another {
                    continue;
                }
                found.pair(&entry.id, at);
                if entry.sort == known::Kind::Folder {
                    waiting.push_back((entry.id.clone(), Some(at)));
                }
            }
        }
    };
    by_place(&mut found, (TOP, None));

    // What is somewhere else now. A folder brings what is in it, so folders come first, and the upper ones before.
    let depth = |entry: &Agreed| {
        let mut entry = entry;
        let mut depth = 0;
        while let Some(parent) = entries.get(&entry.parent) {
            entry = parent;
            depth += 1;
            if depth > entries.len() {
                break;
            }
        }
        depth
    };
    let mut lost: Vec<(bool, usize, &Agreed)> = entries
        .values()
        .filter(|entry| !found.node_of.contains_key(&entry.id))
        .map(|entry| (entry.sort != known::Kind::Folder, depth(entry), entry))
        .collect();
    lost.sort_by(|one, other| (one.0, one.1, &one.2.id).cmp(&(other.0, other.1, &other.2.id)));
    for (_, _, entry) in lost {
        if found.node_of.contains_key(&entry.id) {
            continue;
        }
        let candidates = entry.seen.identity.and_then(|identity| here.get(&identity));
        let free = candidates
            .into_iter()
            .flatten()
            .copied()
            .find(|at| !found.id_of.contains_key(at) && is(entry, &nodes.all[*at].seen));
        let Some(at) = free else { continue };
        if nodes.all[at].over {
            found.hidden.insert(entry.id.clone());
            continue;
        }
        found.pair(&entry.id, at);
        if entry.sort == known::Kind::Folder {
            by_place(&mut found, (&entry.id, Some(at)));
        }
    }

    // A link says itself what it stands for, also where it was copied to and removed from its old place.
    for (at, node) in nodes.all.iter().enumerate() {
        if !found.id_of.contains_key(&at)
            && !node.over
            && node.seen.kind == Kind::File
            && crate::link::may_be(&node.name, node.seen.size)
            && let Some(id) = link_at(node)
            && entries
                .get(&id)
                .is_some_and(|entry| entry.sort == known::Kind::Link)
            && !found.node_of.contains_key(&id)
        {
            found.pair(&id, at);
        }
    }
    found
}

/// The key of a node's name among its neighbors.
pub fn key(name: &str, files: &dyn Files) -> String {
    names::key(name, files.system())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(kind: Kind, number: u64) -> Seen {
        Seen {
            kind,
            size: number,
            modified: 1,
            changed: 1,
            identity: Some(Identity {
                number: (number, 0),
                born: 5,
            }),
            read_only: false,
        }
    }

    fn agreed(id: &str, parent: &str, here: &str, folder: bool) -> Agreed {
        let number = id.bytes().map(u64::from).sum();
        Agreed {
            id: id.into(),
            parent: parent.into(),
            sort: if folder {
                known::Kind::Folder
            } else {
                known::Kind::File
            },
            name: here.into(),
            here: here.into(),
            numbered: false,
            revision: 1,
            sha256: String::new(),
            seen: seen(if folder { Kind::Folder } else { Kind::File }, number),
            read_only: false,
        }
    }

    /// `paths` name what is here now, each with the id whose file it is. An id nobody knows is a new file.
    fn found(entries: &[Agreed], paths: &[(&str, &str, bool)]) -> Vec<(String, String)> {
        let mut nodes = Nodes::default();
        for (path, id, folder) in paths {
            let (above, name) = split(path);
            let parent = nodes.all.iter().position(|node| node.path == above);
            let kind = if *folder { Kind::Folder } else { Kind::File };
            let at = nodes.all.len();
            nodes.all.push(Node {
                parent,
                name: name.into(),
                path: (*path).into(),
                seen: seen(kind, id.bytes().map(u64::from).sum()),
                over: passed_over(name),
            });
            nodes.children.entry(parent).or_default().push(at);
        }
        let entries = entries
            .iter()
            .map(|entry| (entry.id.clone(), entry.clone()));
        let found = identify(&entries.collect(), &nodes, |_| None);
        let mut pairs: Vec<_> = found
            .node_of
            .iter()
            .map(|(id, at)| (id.clone(), nodes.all[*at].path.clone()))
            .collect();
        pairs.extend(found.hidden.iter().map(|id| (id.clone(), "~".into())));
        pairs.sort();
        pairs
    }

    fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
        let pair = |(id, path): &(&str, &str)| ((*id).to_owned(), (*path).to_owned());
        all.iter().map(pair).collect()
    }

    #[test]
    fn an_entry_is_found_again_where_it_went() {
        let entries = [
            agreed("F", TOP, "F", true),
            agreed("G", "F", "G", true),
            agreed("a", "F", "a", false),
            agreed("b", "G", "b", false),
        ];
        // The whole folder under another name, with everything in it.
        let moved = [
            ("X", "F", true),
            ("X/G", "G", true),
            ("X/a", "a", false),
            ("X/G/b", "b", false),
        ];
        assert_eq!(
            found(&entries, &moved),
            pairs(&[("F", "X"), ("G", "X/G"), ("a", "X/a"), ("b", "X/G/b")])
        );
        // One file out of a folder that was then removed.
        let out = [
            ("F", "F", true),
            ("F/a", "a", false),
            ("F/was-b", "b", false),
        ];
        assert_eq!(
            found(&entries, &out),
            pairs(&[("F", "F"), ("a", "F/a"), ("b", "F/was-b")])
        );
        // Under the name of a temporary file it is neither there nor gone.
        let hidden = [("F", "F", true), ("F/a.tmp", "a", false)];
        assert_eq!(found(&entries, &hidden), pairs(&[("F", "F"), ("a", "~")]));
    }

    #[test]
    fn the_place_decides_where_a_program_saved_a_new_file() {
        let entries = [agreed("a", TOP, "a", false), agreed("b", TOP, "b", false)];
        let all = |paths: &[(&str, &str, bool)]| found(&entries, paths);
        // The old one kept as a copy, a new one in its place.
        let saved = [
            ("a", "new", false),
            ("a.bak", "a", false),
            ("b", "b", false),
        ];
        assert_eq!(all(&saved), pairs(&[("a", "a"), ("b", "b")]));
        // `mv a b`: b has other bytes, and a is gone.
        assert_eq!(all(&[("b", "a", false)]), pairs(&[("b", "b")]));
        // Two names exchanged, and one after the other as logs are.
        let exchanged = [("a", "b", false), ("b", "a", false)];
        assert_eq!(all(&exchanged), pairs(&[("a", "b"), ("b", "a")]));
        let rotated = [("b", "a", false), ("c", "b", false)];
        assert_eq!(all(&rotated), pairs(&[("a", "b"), ("b", "c")]));
    }
}

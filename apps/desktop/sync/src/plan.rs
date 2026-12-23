//! From the three states of everything to what is done now. Pure: it reads what the engine found and answers acts.
//!
//! What cannot be done yet, such as a file in a folder that is itself new, comes up again when the engine plans after
//! the acts before it. So no act depends on another one of the same plan.

use crate::{
    decide::{Do, Here, May, Shift, There, decide, shift},
    files::{self, Seen},
    known::{Agreed, Kind, TOP},
    link, names,
    names::System,
    remote::{Entry, Id, Kept, MINE, Sort},
    report::{Question, Trouble, Why},
    tree::{Found, Inner, Node, Nodes, within},
    view::{View, Where},
};
use std::collections::{BTreeSet, HashMap, HashSet};

/// A file that nobody wrote to for this long is taken as written completely.
pub const QUIET_MS: i64 = 2_000;
/// A file that is missing for this long is gone. Programs remove a file for a moment while they save it.
pub const MISSING_MS: i64 = 5_000;
/// More files than this gone at once are asked about: what OneDrive asks at.
pub const MANY: usize = 200;
/// Also asked about: more than half of everything, unless it is only this many files.
pub const FEW: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    // Agreements that need nothing else.
    /// The bytes are the agreed ones, though the system says something changed.
    Touched {
        id: Id,
    },
    AgreeFolder {
        id: Id,
        node: usize,
    },
    AgreeShift {
        id: Id,
        numbered: bool,
    },
    Forget {
        id: Id,
    },
    // Names and folders.
    MakeFolderHere {
        id: Id,
        name: String,
    },
    MakeFolderThere {
        node: usize,
        parent: Id,
    },
    ShiftThere {
        id: Id,
    },
    ShiftHere {
        id: Id,
        name: String,
        numbered: bool,
    },
    ReadOnly {
        id: Id,
        read_only: bool,
    },
    StepAside {
        id: Id,
    },
    // Bytes. A new file here has no id yet and goes by its node.
    Examine {
        node: usize,
    },
    Take {
        id: Id,
        name: String,
    },
    Meet {
        id: Id,
        node: usize,
    },
    Give {
        id: Id,
    },
    GiveNew {
        node: usize,
        parent: Id,
    },
    // What goes away.
    TrashHere {
        id: Id,
        with: Vec<Id>,
        files: usize,
    },
    TrashThere {
        id: Id,
        with: Vec<Id>,
        files: usize,
    },
    RemoveProtected {
        id: Id,
    },
}

#[derive(Debug, Default)]
pub struct Plan {
    pub acts: Vec<Act>,
    pub troubles: Vec<Trouble>,
    pub question: Option<Question>,
    /// What an answer to the question is about.
    pub asked: Vec<Id>,
    /// When something that has to rest for a while has rested.
    pub wake_ms: Option<i64>,
    /// Files that have to go one way or the other, those that rest or wait included.
    pub waiting: usize,
}

/// Since when things are as they are: what is new or missing has to stay so for a while.
#[derive(Default)]
pub struct Patience {
    missing: HashMap<Id, i64>,
    resting: HashMap<Inner, (Seen, i64)>,
}
impl Patience {
    fn rested(&mut self, node: &Node, now: i64) -> Option<i64> {
        let known = self
            .resting
            .get(&node.path)
            .filter(|(seen, _)| *seen == node.seen);
        let since = match known {
            Some((_, since)) => *since,
            None => {
                self.resting.insert(node.path.clone(), (node.seen, now));
                now
            }
        };
        (now < since + QUIET_MS).then_some(since + QUIET_MS)
    }
    fn missed(&mut self, id: &Id, now: i64) -> Option<i64> {
        let since = *self.missing.entry(id.clone()).or_insert(now);
        (now < since + MISSING_MS).then_some(since + MISSING_MS)
    }
    fn tidy(&mut self, found: &Found, nodes: &Nodes, known: &HashMap<Id, Agreed>) {
        self.missing
            .retain(|id, _| known.contains_key(id) && !found.node_of.contains_key(id));
        let paths: HashSet<&str> = nodes.all.iter().map(|node| node.path.as_str()).collect();
        self.resting.retain(|path, _| paths.contains(path.as_str()));
    }
}

/// Everything the plan is made from.
pub struct Facts<'a> {
    pub system: System,
    pub now: i64,
    pub known: &'a HashMap<Id, Agreed>,
    pub nodes: &'a Nodes,
    pub found: &'a Found,
    pub view: &'a View<'a>,
    /// Folders that could not be read.
    pub unread: &'a BTreeSet<Inner>,
    /// The bytes behind what the system says about a file, for files that were read.
    pub hash: &'a dyn Fn(&Node) -> Option<String>,
    /// Whether a new file is a link to a document of this workspace.
    pub links: &'a dyn Fn(&Node) -> bool,
    /// Entries of Drive that a file of this computer is just becoming.
    pub becoming: &'a HashSet<Id>,
    /// Entries that bytes were sent to, where nobody confirmed that they arrived.
    pub sent: &'a dyn Fn(&str) -> bool,
    /// Ids and paths that are on their way, or wait after something did not go.
    pub busy: &'a dyn Fn(&str) -> bool,
    /// The person has agreed to these going away.
    pub agreed_to_go: &'a HashSet<Id>,
    /// Drive refused to move or rename these as it was done here.
    pub not_shifted: &'a HashSet<Id>,
}

pub fn plan(facts: &Facts, patience: &mut Patience) -> Plan {
    patience.tidy(facts.found, facts.nodes, facts.known);
    let mut planner = Planner {
        facts,
        patience,
        plan: Plan::default(),
        done: HashMap::new(),
        taken: HashMap::new(),
        met: HashSet::new(),
        wanted: HashSet::new(),
    };
    planner.places();
    if planner.plan.question.is_none() {
        planner.known_files();
        planner.known_folders();
        planner.gone();
        planner.new_there();
        planner.new_here();
    }
    planner.plan
}

struct Planner<'a, 'b> {
    facts: &'a Facts<'a>,
    patience: &'b mut Patience,
    plan: Plan,
    /// What is to be done with each file both agreed on. Nothing where that is not known yet.
    done: HashMap<&'a str, Option<Do>>,
    /// The names in the folders that get new ones, with those this plan gives, and how often each is there.
    taken: HashMap<Option<usize>, HashMap<String, usize>>,
    /// New files here that meet a new one in Drive.
    met: HashSet<usize>,
    /// Folders of Drive that something here has to go into.
    wanted: HashSet<Id>,
}

/// Whether a folder can go with everything in it.
enum Clear {
    Yes {
        with: Vec<Id>,
        files: usize,
    },
    /// Something in it is still being found out, or on its way.
    NotYet,
    /// Something in it stays.
    No,
}

impl<'a> Planner<'a, '_> {
    fn node(&self, id: &str) -> Option<(usize, &'a Node)> {
        let at = *self.facts.found.node_of.get(id)?;
        Some((at, &self.facts.nodes.all[at]))
    }
    fn wake(&mut self, at: i64) {
        let sooner = self.plan.wake_ms.is_none_or(|wake| at < wake);
        if sooner {
            self.plan.wake_ms = Some(at);
        }
    }
    /// Whether an entry of Drive would have a name here that is never looked at.
    fn passes_over(&self, entry: &Entry) -> bool {
        names::passed_over(&name_here(entry, self.facts.system))
    }
    fn trouble(&mut self, path: impl Into<Inner>, id: Option<&str>, why: Why) {
        self.plan.troubles.push(Trouble {
            path: path.into(),
            id: id.map(Into::into),
            why,
        });
    }
    /// Where an entry of Drive is here, or would be.
    fn path_of(&self, id: &str) -> Inner {
        if let Some((_, node)) = self.node(id) {
            return node.path.clone();
        }
        let (parent, name) = match (self.facts.known.get(id), self.facts.view.find(id)) {
            (Some(known), _) => (known.parent.as_str(), known.here.clone()),
            (None, Where::In(entry, parent)) => (parent, name_here(entry, self.facts.system)),
            (None, Where::Away(entry)) => return entry.name.clone(),
            (None, Where::Gone) => return String::new(),
        };
        if parent == TOP || parent == id {
            name
        } else {
            within(&self.path_of(parent), &name)
        }
    }
    /// A name for an entry in a folder here that nothing there has, `not` it itself.
    fn free(&mut self, entry: &Entry, folder: Option<usize>, not: Option<usize>) -> (String, bool) {
        let facts = self.facts;
        let key = |name: &str| names::key(name, facts.system);
        let taken = self.taken.entry(folder).or_insert_with(|| {
            let mut names = HashMap::new();
            for at in facts.nodes.of(folder) {
                *names.entry(key(&facts.nodes.all[*at].name)).or_default() += 1;
            }
            names
        });
        let own = not
            .filter(|at| facts.nodes.all[*at].parent == folder)
            .map(|at| key(&facts.nodes.all[at].name));
        let is_folder = entry.sort == Sort::Folder;
        let named = names::free(&with_ending(entry), is_folder, facts.system, |name| {
            let name = key(name);
            let times = taken.get(&name).copied().unwrap_or(0);
            times > usize::from(Some(&name) == own.as_ref())
        });
        *taken.entry(key(&named.0)).or_default() += 1;
        named
    }

    /// A folder that was chosen to be kept here and is not here any more is never taken as a wish to remove it from
    /// Drive.
    fn places(&mut self) {
        for place in self.facts.view.of(TOP) {
            let known = self.facts.known.contains_key(&place.id);
            if !known || self.node(&place.id).is_some() || !self.facts.unread.is_empty() {
                continue;
            }
            match self.patience.missed(&place.id, self.facts.now) {
                Some(wake) => self.wake(wake),
                None => {
                    self.plan.asked = vec![place.id.clone()];
                    self.plan.question = Some(Question::PlaceGoneHere {
                        id: place.id.clone(),
                        name: self.facts.known[&place.id].here.clone(),
                    });
                    return;
                }
            }
        }
    }

    fn known_files(&mut self) {
        let facts = self.facts;
        let mut entries: Vec<&Agreed> = facts
            .known
            .values()
            .filter(|entry| entry.sort != Kind::Folder)
            .collect();
        entries.sort_unstable_by(|one, other| one.id.cmp(&other.id));
        for entry in entries {
            let done = self.known_file(entry);
            if !matches!(done, Some(Do::Nothing)) {
                self.plan.waiting += 1;
            }
            self.done.insert(&entry.id, done);
        }
    }

    /// Plans for one file, and answers what is to be done with it where that is known. What goes away is only
    /// answered, since it may go with its folder.
    fn known_file(&mut self, entry: &'a Agreed) -> Option<Do> {
        let facts = self.facts;
        let id = entry.id.as_str();
        if (facts.busy)(id) {
            return None;
        }
        // An entry that became another kind of thing in Drive goes, and comes as what it is now.
        let there = match facts.view.find(id) {
            Where::In(now, _) | Where::Away(now) if Kind::from(&now.sort) != entry.sort => {
                Where::Gone
            }
            there => there,
        };
        let changed = |now: &Entry| now.revision != entry.revision;
        let (remote, parent) = match &there {
            Where::Gone => (None, None),
            Where::Away(now) => (Some(*now), None),
            Where::In(now, parent) => (Some(*now), Some(*parent)),
        };
        let may = May {
            edit: remote.is_some_and(|now| now.rights.edit) && entry.sort == Kind::File,
            trash: remote.is_some_and(|now| now.rights.trash),
            add: false,
            locked: remote.is_some_and(|now| now.rights.locked),
        };

        let Some((at, node)) = self.node(id) else {
            if facts.found.hidden.contains(id) {
                if remote.is_none() {
                    // Whatever it is called next, it is a new file.
                    self.plan.acts.push(Act::Forget { id: id.into() });
                    return Some(Do::Forget);
                }
                self.trouble(self.path_of(id), Some(id), Why::Renamed);
                return None;
            }
            // It may be in the folder that could not be read.
            if !facts.unread.is_empty() {
                return None;
            }
            if let Some(wake) = self.patience.missed(&entry.id, facts.now) {
                self.wake(wake);
                return None;
            }
            if remote.is_some_and(|now| now.kept_there.is_some()) {
                // It could not be here any more in any case.
                self.plan.acts.push(Act::Forget { id: id.into() });
                return Some(Do::Forget);
            }
            let there = match (remote, parent) {
                (Some(now), Some(parent)) => {
                    let shifted = parent != entry.parent || now.name != entry.name;
                    There::Here(changed(now) || shifted)
                }
                (Some(now), None) => There::Away(changed(now)),
                _ => There::Gone,
            };
            let done = decide(true, Here::Gone, there, may);
            match done {
                Do::Forget => self.plan.acts.push(Act::Forget { id: id.into() }),
                Do::Take if remote.is_some_and(|now| self.passes_over(now)) => {
                    self.plan.acts.push(Act::Forget { id: id.into() });
                }
                Do::Take => {
                    let now = remote.expect("it is there");
                    self.take(now, parent.expect("it belongs here"));
                }
                _ => {}
            }
            return Some(done);
        };

        let here = match self.state(entry, node, at) {
            Some(here) => here,
            None => return None,
        };
        if let Some(now) = remote
            && now.kept_there.is_some()
            && parent.is_some()
        {
            if here == Here::Same {
                self.plan.acts.push(Act::RemoveProtected { id: id.into() });
            } else {
                self.trouble(node.path.clone(), Some(id), Why::ChangedAndProtected);
            }
            return None;
        }
        if let (Some(now), Some(parent)) = (remote, parent) {
            // Its folder here is new, and has to be in Drive first.
            let here_in = facts.found.parent(node)?;
            if self.shifted(entry, now, at, node, here_in, parent) {
                return None;
            }
            let read_only = entry.sort == Kind::File && !now.rights.edit;
            if here == Here::Same && now.revision == entry.revision && entry.read_only != read_only
            {
                self.plan.acts.push(Act::ReadOnly {
                    id: id.into(),
                    read_only,
                });
                return None;
            }
        }
        if remote.is_some_and(changed) && (facts.sent)(id) {
            // Whether that change is this computer's own. The upload knows.
            self.plan.acts.push(Act::Give { id: id.into() });
            return None;
        }
        let there = match (remote, parent) {
            (Some(now), Some(_)) => There::Here(changed(now)),
            (Some(now), None) => There::Away(changed(now)),
            _ => There::Gone,
        };
        let done = decide(true, here, there, may);
        let act = |act: Act, plan: &mut Plan| plan.acts.push(act);
        match done {
            Do::Take => {
                let (id, name) = (id.into(), entry.here.clone());
                act(Act::Take { id, name }, &mut self.plan);
            }
            Do::Give => act(Act::Give { id: id.into() }, &mut self.plan),
            Do::Meet => act(
                Act::Meet {
                    id: id.into(),
                    node: at,
                },
                &mut self.plan,
            ),
            Do::StepAside => act(Act::StepAside { id: id.into() }, &mut self.plan),
            Do::Release => act(Act::Forget { id: id.into() }, &mut self.plan),
            Do::WaitForLock => self.trouble(node.path.clone(), Some(id), Why::Locked),
            _ => {}
        }
        Some(done)
    }

    /// How a file here stands to what was agreed on. None while it is written, or has to be read first.
    fn state(&mut self, entry: &Agreed, node: &'a Node, at: usize) -> Option<Here> {
        if node.seen == entry.seen {
            return Some(Here::Same);
        }
        match (self.facts.hash)(node) {
            Some(hash) if hash == entry.sha256 => {
                let id = entry.id.clone();
                self.plan.acts.push(Act::Touched { id });
                Some(Here::Same)
            }
            Some(_) => Some(Here::Changed),
            None => {
                self.examine(node, at);
                None
            }
        }
    }
    fn examine(&mut self, node: &Node, at: usize) {
        match self.patience.rested(node, self.facts.now) {
            Some(wake) => self.wake(wake),
            None if (self.facts.busy)(&node.path) => {}
            None => self.plan.acts.push(Act::Examine { node: at }),
        }
    }

    /// Plans for an entry that moved or was renamed. Answers whether it did.
    fn shifted(
        &mut self,
        entry: &Agreed,
        now: &Entry,
        at: usize,
        node: &Node,
        here_in: &str,
        there_in: &str,
    ) -> bool {
        let facts = self.facts;
        let place = entry.parent == TOP;
        let moved_here = here_in != entry.parent || node.name != entry.here;
        let moved_there = there_in != entry.parent || now.name != entry.name;
        if !moved_here && !moved_there && !entry.numbered {
            return false;
        }
        let equal =
            here_in == there_in && name_there(&node.name, now) == names::composed(&now.name);
        let may_name = now.rights.edit && entry.id != MINE;
        let into = match facts.view.find(here_in) {
            Where::In(folder, _) | Where::Away(folder) => folder.rights.add,
            Where::Gone => false,
        };
        let may = !now.rights.locked
            && !facts.not_shifted.contains(&entry.id)
            && (node.name == entry.here || may_name)
            && (here_in == entry.parent || (now.rights.shift && into && !place));
        match shift(moved_here, moved_there, equal, may) {
            Shift::There => self.plan.acts.push(Act::ShiftThere {
                id: entry.id.clone(),
            }),
            Shift::Agreed => self.plan.acts.push(Act::AgreeShift {
                id: entry.id.clone(),
                numbered: lacks_ending(&node.name, now),
            }),
            Shift::Here | Shift::Nothing => {
                let folder = if there_in == TOP {
                    None
                } else {
                    let Some((folder, _)) = self.node(there_in) else {
                        self.wanted.insert(there_in.to_owned());
                        return true;
                    };
                    Some(folder)
                };
                if self.passes_over(now) {
                    // Under that name it would be passed over here. It keeps the one it has.
                    self.trouble(node.path.clone(), Some(&entry.id), Why::TemporaryName);
                    return false;
                }
                let (name, numbered) = self.free(now, folder, Some(at));
                if name == node.name && here_in == there_in {
                    if !moved_here && !moved_there {
                        return false;
                    }
                    self.plan.acts.push(Act::AgreeShift {
                        id: entry.id.clone(),
                        numbered,
                    });
                } else {
                    self.plan.acts.push(Act::ShiftHere {
                        id: entry.id.clone(),
                        name,
                        numbered,
                    });
                }
            }
        }
        true
    }

    fn known_folders(&mut self) {
        let facts = self.facts;
        let mut entries: Vec<&Agreed> = facts
            .known
            .values()
            .filter(|entry| entry.sort == Kind::Folder)
            .collect();
        entries.sort_unstable_by(|one, other| one.id.cmp(&other.id));
        for entry in entries {
            if (facts.busy)(&entry.id) {
                continue;
            }
            if let Some((_, node)) = self.node(&entry.id)
                && node.seen.identity != entry.seen.identity
            {
                // Another folder of the same name in its place. It stands for the one in Drive now.
                let id = entry.id.clone();
                self.plan.acts.push(Act::Touched { id });
            }
            let there = facts.view.find(&entry.id);
            if let (Some((at, node)), Where::In(now, parent)) = (self.node(&entry.id), &there)
                && now.sort == Sort::Folder
                && let Some(here_in) = facts.found.parent(node)
            {
                self.shifted(entry, now, at, node, here_in, parent);
            }
        }
    }

    /// What is gone on one side and unchanged on the other goes there too, the folders whole.
    fn gone(&mut self) {
        let facts = self.facts;
        let mut entries: Vec<&Agreed> = facts.known.values().collect();
        entries.sort_unstable_by(|one, other| one.id.cmp(&other.id));
        let filled: HashSet<&str> = entries.iter().map(|entry| entry.parent.as_str()).collect();
        let (mut here, mut there) = (vec![], vec![]);
        for entry in &entries {
            if (facts.busy)(&entry.id) {
                continue;
            }
            let id = entry.id.as_str();
            if entry.sort != Kind::Folder {
                let one = (id, vec![entry.id.clone()], 1);
                match self.done.get(id) {
                    Some(Some(Do::TrashHere)) => here.push(one),
                    Some(Some(Do::TrashThere)) => there.push(one),
                    _ => {}
                }
                continue;
            }
            match (self.node(id), facts.view.find(id)) {
                (Some(_), Where::In(..)) => {}
                (Some((at, node)), gone) => match self.clear_here(at) {
                    Clear::Yes { with, files } => here.push((id, with, files)),
                    Clear::NotYet => {}
                    Clear::No if matches!(gone, Where::Away(_)) => {}
                    // A folder of Drive that is gone cannot be made again by this computer.
                    Clear::No if entry.parent == TOP => {
                        self.trouble(node.path.clone(), Some(id), Why::PlaceGone);
                    }
                    // What stays makes it a new folder, once everything in it that goes is gone.
                    Clear::No if filled.contains(id) => {}
                    Clear::No => self.plan.acts.push(Act::Forget { id: id.into() }),
                },
                (None, Where::In(now, parent)) => {
                    if facts.found.hidden.contains(id) || !facts.unread.is_empty() {
                        continue;
                    }
                    if let Some(wake) = self.patience.missed(&entry.id, facts.now) {
                        self.wake(wake);
                        continue;
                    }
                    match self.clear_there(now) {
                        Clear::Yes { with, files } => there.push((id, with, files)),
                        Clear::NotYet => {}
                        // Under its name in Drive it is none that could be here.
                        Clear::No if self.passes_over(now) => {
                            if !filled.contains(id) {
                                self.plan.acts.push(Act::Forget { id: id.into() });
                            }
                        }
                        Clear::No => self.folder_here(now, parent),
                    }
                }
                (None, _) => {
                    // What was in it may be somewhere else here, and is settled first.
                    if !filled.contains(id) {
                        self.plan.acts.push(Act::Forget { id: id.into() });
                    }
                }
            }
        }
        self.go(there, true);
        if self.plan.question.is_none() {
            self.go(here, false);
        }
    }

    /// Plans the removal of what is `gone`, or asks first.
    fn go(&mut self, gone: Vec<(&str, Vec<Id>, usize)>, from_drive: bool) {
        // What goes with a folder goes once.
        let whole: HashSet<&Id> = gone
            .iter()
            .flat_map(|(id, with, _)| with.iter().filter(move |other| other != id))
            .collect();
        let tops: Vec<_> = gone
            .iter()
            .filter(|(id, ..)| !whole.contains(&(*id).to_owned()))
            .collect();
        let unasked = tops.iter().flat_map(|(_, with, _)| with).filter(|id| {
            !self.facts.agreed_to_go.contains(*id) && self.facts.known[*id].sort != Kind::Folder
        });
        let unasked: Vec<&Id> = unasked.collect();
        let files = self.facts.known.values();
        let all = files.filter(|entry| entry.sort != Kind::Folder).count();
        let count = unasked.len();
        if count > MANY || (count > FEW && count * 2 > all) {
            let some: Vec<Inner> = unasked.iter().take(5).map(|id| self.path_of(id)).collect();
            self.plan.question = Some(if from_drive {
                Question::ManyGoneHere { files: count, some }
            } else {
                Question::ManyGoneThere { files: count, some }
            });
            let asked = tops.iter().flat_map(|(_, with, _)| with.iter().cloned());
            self.plan.asked = asked.collect();
            return;
        }
        for (id, with, files) in tops {
            let (id, with, files) = ((*id).to_owned(), with.clone(), *files);
            self.plan.acts.push(if from_drive {
                Act::TrashThere { id, with, files }
            } else {
                Act::TrashHere { id, with, files }
            });
        }
    }

    /// Whether everything in a folder here can go to the trash with it.
    fn clear_here(&self, folder: usize) -> Clear {
        let facts = self.facts;
        let mut with = vec![];
        let (mut files, mut not_yet) = (0, false);
        let mut waiting = vec![folder];
        while let Some(at) = waiting.pop() {
            let node = &facts.nodes.all[at];
            if facts.unread.contains(&node.path) {
                not_yet = true;
                continue;
            }
            // Links and what the system left are nobody's work, and the trash keeps them.
            if node.over || matches!(node.seen.kind, files::Kind::Link | files::Kind::Other) {
                continue;
            }
            let Some(id) = facts.found.id_of.get(&at) else {
                return Clear::No;
            };
            if node.seen.kind == files::Kind::Folder {
                if !matches!(facts.view.find(id), Where::Gone | Where::Away(_)) {
                    not_yet = true;
                }
                waiting.extend(facts.nodes.of(Some(at)));
            } else {
                match self.done.get(id.as_str()) {
                    Some(Some(Do::TrashHere)) => files += 1,
                    Some(Some(Do::Release | Do::StepAside)) => return Clear::No,
                    _ => not_yet = true,
                }
            }
            with.push(id.clone());
        }
        if not_yet {
            Clear::NotYet
        } else {
            Clear::Yes { with, files }
        }
    }

    /// Whether everything in a folder of Drive was here and is gone, so that the folder itself can go.
    fn clear_there(&self, folder: &'a Entry) -> Clear {
        let facts = self.facts;
        if !folder.rights.trash || folder.rights.locked {
            return Clear::No;
        }
        let mut with = vec![];
        let (mut files, mut not_yet) = (0, false);
        let mut waiting = vec![folder];
        while let Some(entry) = waiting.pop() {
            if self.wanted.contains(&entry.id) {
                return Clear::No;
            }
            if !facts.known.contains_key(&entry.id) || self.node(&entry.id).is_some() {
                // Something the person never had here, or that they moved out before.
                if self.node(&entry.id).is_none() {
                    return Clear::No;
                }
                not_yet = true;
                continue;
            }
            if entry.sort == Sort::Folder {
                waiting.extend(facts.view.of(&entry.id));
            } else {
                match self.done.get(entry.id.as_str()) {
                    Some(Some(Do::TrashThere)) => files += 1,
                    Some(Some(_)) => return Clear::No,
                    _ => not_yet = true,
                }
            }
            with.push(entry.id.clone());
        }
        if not_yet {
            Clear::NotYet
        } else {
            Clear::Yes { with, files }
        }
    }

    fn folder_here(&mut self, entry: &Entry, parent: &str) {
        let folder = match parent {
            TOP => None,
            parent => match self.node(parent) {
                Some((at, _)) => Some(at),
                None => return,
            },
        };
        let (name, _) = self.free(entry, folder, None);
        self.plan.acts.push(Act::MakeFolderHere {
            id: entry.id.clone(),
            name,
        });
    }
    fn take(&mut self, entry: &Entry, parent: &str) {
        let Some((folder, _)) = self.node(parent) else {
            return;
        };
        let (name, _) = self.free(entry, Some(folder), None);
        self.plan.acts.push(Act::Take {
            id: entry.id.clone(),
            name,
        });
    }

    fn new_there(&mut self) {
        let facts = self.facts;
        let mut folders: Vec<(&str, Option<usize>)> = vec![(TOP, None)];
        folders.extend(facts.known.values().filter_map(|entry| {
            let (at, _) = self.node(&entry.id)?;
            (entry.sort == Kind::Folder).then_some((entry.id.as_str(), Some(at)))
        }));
        folders.sort_unstable();
        for (folder, at) in folders {
            if at.is_some_and(|at| facts.unread.contains(&facts.nodes.all[at].path)) {
                continue;
            }
            // New ones here, by the name they would share.
            let mut fresh: HashMap<String, usize> = HashMap::new();
            for node in facts.nodes.of(at) {
                if !facts.found.id_of.contains_key(node) {
                    let name = &facts.nodes.all[*node].name;
                    fresh.insert(names::key(name, facts.system), *node);
                }
            }
            for entry in facts.view.of(folder) {
                let id = entry.id.as_str();
                if facts.known.contains_key(id) || facts.becoming.contains(id) {
                    continue;
                }
                let name = name_here(entry, self.facts.system);
                if self.passes_over(entry) {
                    self.trouble(self.path_of(id), Some(id), Why::TemporaryName);
                    continue;
                }
                if let Some(kept) = entry.kept_there {
                    let why = match kept {
                        Kept::Protected => Why::Protected,
                        Kept::NoCopies => Why::NoCopies,
                    };
                    self.trouble(self.path_of(id), Some(id), why);
                    continue;
                }
                let is_folder = entry.sort == Sort::Folder;
                self.plan.waiting += usize::from(!is_folder);
                if (facts.busy)(id) {
                    continue;
                }
                let kind = if is_folder {
                    files::Kind::Folder
                } else {
                    files::Kind::File
                };
                let twin = fresh
                    .get(&names::key(&name, facts.system))
                    .copied()
                    .filter(|node| facts.nodes.all[*node].seen.kind == kind)
                    .filter(|node| !self.met.contains(node));
                match twin {
                    Some(node) if is_folder => {
                        self.met.insert(node);
                        self.plan.acts.push(Act::AgreeFolder {
                            id: id.into(),
                            node,
                        });
                    }
                    Some(at) => {
                        self.met.insert(at);
                        let node = &facts.nodes.all[at];
                        if (facts.busy)(&node.path) {
                            continue;
                        }
                        if (facts.hash)(node).is_some() {
                            self.plan.acts.push(Act::Meet {
                                id: id.into(),
                                node: at,
                            });
                        } else {
                            self.examine(node, at);
                        }
                    }
                    None if is_folder => self.folder_here(entry, folder),
                    None => self.take(entry, folder),
                }
            }
        }
    }

    fn new_here(&mut self) {
        let facts = self.facts;
        for (at, node) in facts.nodes.all.iter().enumerate() {
            if node.over || facts.found.id_of.contains_key(&at) || self.met.contains(&at) {
                continue;
            }
            let Some(parent) = facts.found.parent(node) else {
                // In a new folder. It waits for it, and for the reason the folder waits.
                self.plan.waiting += usize::from(node.seen.kind == files::Kind::File);
                continue;
            };
            if parent == TOP {
                self.trouble(node.path.clone(), None, Why::OutsidePlaces);
                continue;
            }
            if matches!(node.seen.kind, files::Kind::Link | files::Kind::Other) {
                self.trouble(node.path.clone(), None, Why::NoFile);
                continue;
            }
            let add = match facts.view.find(parent) {
                Where::In(folder, _) | Where::Away(folder) => folder.rights.add,
                // It is about to be a new folder itself, or stays as it is.
                Where::Gone => continue,
            };
            if !add {
                self.trouble(node.path.clone(), None, Why::NoRightToAdd);
                continue;
            }
            if node.seen.kind == files::Kind::File {
                if link::may_be(&node.name, node.seen.size) && (facts.links)(node) {
                    self.trouble(node.path.clone(), None, Why::CopyOfLink);
                    continue;
                }
                self.plan.waiting += 1;
                if let Some(wake) = self.patience.rested(node, facts.now) {
                    self.wake(wake);
                    continue;
                }
            }
            if (facts.busy)(&node.path) {
                continue;
            }
            let parent = parent.to_owned();
            self.plan
                .acts
                .push(if node.seen.kind == files::Kind::Folder {
                    Act::MakeFolderThere { node: at, parent }
                } else {
                    Act::GiveNew { node: at, parent }
                });
        }
    }
}

/// An entry's name with the ending its file has here: a document's is a link's.
fn with_ending(entry: &Entry) -> String {
    match entry.sort {
        Sort::Document(_) => format!("{}.{}", entry.name, link::ENDING),
        _ => entry.name.clone(),
    }
}
/// What an entry of Drive is called here, before anything else has that name.
pub fn name_here(entry: &Entry, system: System) -> String {
    names::encode(&with_ending(entry), system)
}
/// A link that lost its ending here is given it again: without it nothing opens it.
pub fn lacks_ending(here: &str, entry: &Entry) -> bool {
    matches!(entry.sort, Sort::Document(_)) && link::without_ending(here).is_none()
}
/// What a name here is in Drive, for an entry that is there.
pub fn name_there(here: &str, entry: &Entry) -> String {
    let own = match entry.sort {
        Sort::Document(_) => link::without_ending(here).unwrap_or(here),
        _ => here,
    };
    names::composed(names::decode(own).trim())
}

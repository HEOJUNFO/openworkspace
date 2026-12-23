//! What a place shows, and in which order. It is worked out once when the files, the place, a filter or the order
//! change, and not while drawing.

use crate::{catalog::Catalog, file::File, place::Place, query::Query};
use ows_ui::when::Clock;
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashSet};

/// By what files are sorted. Their texts are `drive.column.<name>`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Name,
    Modified,
    Opened,
    Trashed,
    Size,
    Relevance,
}
impl By {
    pub fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Modified => "modified",
            Self::Opened => "opened",
            Self::Trashed => "trashed",
            Self::Size => "size",
            Self::Relevance => "relevance",
        }
    }
    /// Names go from A on, and everything else from the newest or largest.
    pub fn falls(self) -> bool {
        self != Self::Name
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Sort {
    pub by: By,
    pub falls: bool,
}
impl Sort {
    pub fn new(by: By) -> Self {
        Self {
            by,
            falls: by.falls(),
        }
    }
    /// The order a place begins with.
    pub fn of(place: &Place) -> Self {
        Self::new(match place {
            Place::Recent | Place::Home => By::Opened,
            Place::Trash => By::Trashed,
            Place::Storage => By::Size,
            Place::Search(query) if !query.names().is_empty() => By::Relevance,
            Place::Search(_) | Place::Shared => By::Modified,
            _ => By::Name,
        })
    }
    /// The orders a place offers.
    pub fn offered(place: &Place) -> &'static [By] {
        match place {
            Place::Search(_) => &[By::Relevance, By::Name, By::Modified, By::Opened, By::Size],
            Place::Trash => &[By::Trashed, By::Name, By::Modified, By::Size],
            Place::Drives => &[By::Name, By::Modified],
            _ => &[By::Name, By::Modified, By::Opened, By::Size],
        }
    }
}

/// What the server found for a search beside the names that hold the words.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub names: HashSet<String>,
    pub inside: HashSet<String>,
    /// Those that were sent in the app the search names, where it names one.
    pub sent: Option<HashSet<String>>,
}

pub struct Asked<'a> {
    pub catalog: &'a Catalog,
    pub place: &'a Place,
    /// The chips over the list. Of a search the place has its own.
    pub filter: &'a Query,
    pub sort: Sort,
    pub found: &'a Found,
    pub clock: &'a Clock,
    /// How many files the home shows until more are asked for.
    pub most: usize,
}

/// Files under a heading, `drive.day.<title>`, or under none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub title: Option<&'static str>,
    pub files: Vec<File>,
}

#[derive(Clone, Debug, Default)]
pub struct Listing {
    pub groups: Vec<Group>,
    /// Whether the home has more than it shows.
    pub more: bool,
}
impl Listing {
    pub fn files(&self) -> impl Iterator<Item = &File> {
        self.groups.iter().flat_map(|group| &group.files)
    }
    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|group| group.files.is_empty())
    }
}

/// When a person last had to do with a file.
pub fn touched(file: &File) -> i64 {
    file.opened().unwrap_or_default().max(file.modified())
}

pub fn list(asked: &Asked) -> Listing {
    let Asked {
        catalog,
        place,
        filter,
        clock,
        ..
    } = asked;
    let filter = Query {
        trashed: **place == Place::Trash,
        ..(*filter).clone()
    };
    let passes = |file: &File| filter.takes(file, catalog.in_trash(&file.id), clock);
    let kept = |is: &dyn Fn(&File) -> bool| -> Vec<File> {
        catalog
            .kept()
            .filter(|file| is(file) && passes(file))
            .cloned()
            .collect()
    };
    let is_mine = |file: &File| !file.is_drive() && file.drive_id.is_none() && !file.is_shared();
    let files = match place {
        Place::Home => {
            let mut files = kept(&|file| !file.is_folder());
            files.sort_by_key(|file| -touched(file));
            let more = files.len() > asked.most;
            files.truncate(asked.most);
            return Listing {
                groups: vec![Group { title: None, files }],
                more,
            };
        }
        Place::Mine => kept(&|file| file.parent_id.is_none() && is_mine(file)),
        Place::Drives => {
            let words = lower_words(&filter.names());
            kept(&|file| {
                let name = file.name.to_lowercase();
                file.is_drive() && words.iter().all(|word| name.contains(word))
            })
        }
        // A file in a folder that was shared with it is found in that folder.
        Place::Shared => kept(&|file| file.is_shared() && catalog.path(file).next().is_none()),
        Place::Recent => {
            let mut files = kept(&|file| !file.is_folder() && file.opened_at.is_some());
            order(&mut files, asked.sort, None);
            return if asked.sort.by == By::Opened {
                Listing {
                    groups: by_day(files, clock),
                    more: false,
                }
            } else {
                plain(files)
            };
        }
        Place::Starred => kept(&File::is_starred),
        Place::Storage => kept(&|file| file.kind == "upload" && file.owner.me),
        Place::Folder(id) => {
            let mut files: Vec<File> = catalog
                .children(id)
                .filter(|file| passes(file))
                .cloned()
                .collect();
            files.dedup_by(|a, b| a.id == b.id);
            files
        }
        Place::Trash => catalog
            .all()
            .iter()
            .filter(|file| {
                file.trashed_at.is_some()
                    && !catalog.path(file).any(|over| over.trashed_at.is_some())
                    && passes(file)
            })
            .cloned()
            .collect(),
        Place::Search(query) => {
            let mut files = found(asked, query);
            order(&mut files, asked.sort, Some(query));
            return plain(files);
        }
        Place::Activity | Place::Preview(_) => vec![],
    };
    let mut files = files;
    order(&mut files, asked.sort, None);
    if *asked.place != Place::Storage && *asked.place != Place::Trash {
        files.sort_by_key(|file| !file.is_folder());
    }
    plain(files)
}

fn plain(files: Vec<File>) -> Listing {
    Listing {
        groups: vec![Group { title: None, files }],
        more: false,
    }
}

fn found(asked: &Asked, query: &Query) -> Vec<File> {
    let words = lower_words(&query.names());
    let titles = lower_words(&query.title.join(" "));
    asked
        .catalog
        .all()
        .iter()
        .filter(|file| {
            let name = file.name.to_lowercase();
            let by_words = words.iter().all(|word| name.contains(word));
            let by_title = titles.iter().all(|word| name.contains(word));
            // A name in another writing, as pinyin for Chinese, only the server finds.
            let named = by_words || asked.found.names.contains(&file.id);
            let inside = by_title && asked.found.inside.contains(&file.id);
            let sent = query.source.is_none()
                || asked
                    .found
                    .sent
                    .as_ref()
                    .is_some_and(|sent| sent.contains(&file.id));
            (named || inside)
                && sent
                && query.takes(file, asked.catalog.in_trash(&file.id), asked.clock)
        })
        .cloned()
        .collect()
}
fn lower_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// How close a name is to what was asked: the name itself, one that begins with it, one that holds the words, and
/// a file that was found by what is in it.
pub fn relevance(file: &File, asked: &str) -> u8 {
    let name = file.name.to_lowercase();
    let stem = crate::file::stem(&name);
    if stem == asked {
        3
    } else if stem.starts_with(asked) {
        2
    } else if lower_words(asked).iter().all(|word| name.contains(word)) {
        1
    } else {
        0
    }
}

fn order(files: &mut [File], sort: Sort, query: Option<&Query>) {
    let asked = query.map(|query| query.names().to_lowercase());
    let asked = asked.as_deref().unwrap_or_default();
    files.sort_by(|a, b| {
        let by_value = match sort.by {
            By::Name => natural(&a.name, &b.name),
            By::Modified => a.modified().cmp(&b.modified()),
            By::Opened => a
                .opened()
                .unwrap_or_default()
                .cmp(&b.opened().unwrap_or_default()),
            By::Trashed => a.trashed().cmp(&b.trashed()),
            By::Size => a.bytes().cmp(&b.bytes()),
            By::Relevance => relevance(a, asked)
                .cmp(&relevance(b, asked))
                .then(a.modified().cmp(&b.modified())),
        };
        let by_value = if sort.falls {
            by_value.reverse()
        } else {
            by_value
        };
        by_value.then_with(|| natural(&a.name, &b.name))
    });
}

/// Compares names as a person does: without regard to capitals, and `Plan 2` before `Plan 10`.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut left, mut right) = (a.as_str(), b.as_str());
    loop {
        let (Some(first), Some(second)) = (left.chars().next(), right.chars().next()) else {
            return left.len().cmp(&right.len());
        };
        if first.is_ascii_digit() && second.is_ascii_digit() {
            let number = |text: &str| {
                let end = text
                    .find(|letter: char| !letter.is_ascii_digit())
                    .unwrap_or(text.len());
                (text[..end].trim_start_matches('0').to_owned(), end)
            };
            let ((one, after), (other, end)) = (number(left), number(right));
            let order = one.len().cmp(&other.len()).then(one.cmp(&other));
            if order != Ordering::Equal {
                return order;
            }
            (left, right) = (&left[after..], &right[end..]);
            continue;
        }
        if first != second {
            return first.cmp(&second);
        }
        (left, right) = (&left[first.len_utf8()..], &right[second.len_utf8()..]);
    }
}

/// The group of days a moment falls in, `drive.day.<name>`.
pub fn day_of(at: i64, clock: &Clock) -> &'static str {
    let since = clock.now().date().since(clock.at(at).date());
    match since.map_or(i64::MAX, |span| span.get_days().into()) {
        ..=0 => "today",
        1 => "yesterday",
        2..=7 => "week",
        8..=30 => "month",
        _ => "earlier",
    }
}

fn by_day(files: Vec<File>, clock: &Clock) -> Vec<Group> {
    let mut groups: Vec<Group> = vec![];
    for file in files {
        let title = day_of(file.opened().unwrap_or_default(), clock);
        match groups.last_mut().filter(|group| group.title == Some(title)) {
            Some(group) => group.files.push(file),
            None => groups.push(Group {
                title: Some(title),
                files: vec![file],
            }),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::tests::file;
    use ows_ui::Language;

    const DAY: f64 = 86_400_000.;

    fn names(place: Place, files: Vec<File>, found: Found) -> Vec<String> {
        let mut clock = Clock::new(Language::English);
        clock.fixed = Some(jiff::Timestamp::from_millisecond(100 * DAY as i64).unwrap());
        let catalog = Catalog::new(files);
        let listing = list(&Asked {
            sort: Sort::of(&place),
            catalog: &catalog,
            place: &place,
            filter: &Query::default(),
            found: &found,
            clock: &clock,
            most: 2,
        });
        listing
            .groups
            .iter()
            .flat_map(|group| {
                let title = group.title.map(|title| format!("[{title}]"));
                title
                    .into_iter()
                    .chain(group.files.iter().map(|file| file.id.clone()))
            })
            .collect()
    }

    #[test]
    fn folders_come_first_and_names_in_a_persons_order() {
        let files = vec![
            file("Plan 10", "doc", None),
            file("plan 2", "doc", None),
            file("Zoo", "folder", None),
            file("inside", "doc", Some("Zoo")),
        ];
        assert_eq!(
            names(Place::Mine, files.clone(), Found::default()),
            ["Zoo", "plan 2", "Plan 10"]
        );
        assert_eq!(
            names(Place::Folder("Zoo".into()), files, Found::default()),
            ["inside"]
        );
    }

    #[test]
    fn recent_files_stand_under_their_days() {
        let opened = |id: &str, days: f64| File {
            opened_at: Some((100. - days) * DAY),
            ..file(id, "doc", None)
        };
        let files = vec![opened("old", 60.), opened("now", 0.), opened("then", 5.)];
        assert_eq!(
            names(Place::Recent, files.clone(), Found::default()),
            ["[today]", "now", "[week]", "then", "[earlier]", "old"]
        );
        assert_eq!(names(Place::Home, files, Found::default()), ["now", "then"]);
    }

    #[test]
    fn a_search_finds_names_first_and_then_what_is_inside() {
        let files = vec![
            file("Notes", "doc", None),
            file("The budget", "sheet", None),
            file("Budget", "sheet", None),
            file("Budget 2026", "doc", None),
            file("Other", "doc", None),
        ];
        let found = Found {
            inside: ["Notes".to_owned()].into(),
            ..Default::default()
        };
        let search = |line| Place::Search(Query::parse(line));
        assert_eq!(
            names(search("budget"), files.clone(), found.clone()),
            ["Budget", "Budget 2026", "The budget", "Notes"]
        );
        assert_eq!(
            names(search("budget type:sheet"), files, found),
            ["Budget", "The budget"]
        );
    }
}

//! The places of Drive and their addresses, those the page has: `#/files`, `#/folder/<id>`, `#/search?q=…`.

use crate::query::Query;
use ows_ui::Route;

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Home,
    Mine,
    Drives,
    Shared,
    Activity,
    Recent,
    Starred,
    Trash,
    Storage,
    /// A folder or a shared drive.
    Folder(String),
    Search(Query),
    /// A file shown here: a picture, a text, a sound.
    Preview(Seen),
}

/// What of a file is shown: how it is now, or an older version, and where a citation points to in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub id: String,
    pub version: Option<String>,
    pub cited: Option<Cited>,
}
/// A passage of the file and the revision it was read from.
#[derive(Clone, Debug, PartialEq)]
pub struct Cited {
    pub passage: String,
    pub revision: String,
}

/// What a route asks for beside the place it leads to.
#[derive(Clone, Debug, PartialEq)]
pub enum Also {
    Nothing,
    NewDrive,
    /// The members of the shared drive it leads to.
    Members,
    /// Who has a file, wherever it lies: for an app whose files have no share button of their own.
    Share(String),
}

/// The first parts of the addresses Drive takes.
pub const ROUTES: &[&str] = &[
    "drive",
    "files",
    "shared-drives",
    "shared",
    "activity",
    "recent",
    "starred",
    "trash",
    "storage",
    "folder",
    "project",
    "search",
];

/// The places in the list on the left, with their icons. Their texts are `drive.page.<name>`, their addresses `#/<name>`.
pub const PLACES: [(&str, &str); 9] = [
    ("home", "home"),
    ("files", "folder"),
    ("shared-drives", "folder_shared"),
    ("shared", "group"),
    ("recent", "schedule"),
    ("starred", "star"),
    ("activity", "notifications"),
    ("trash", "delete"),
    ("storage", "cloud"),
];

impl Place {
    /// None where a route names no place of Drive.
    pub fn of(route: &Route) -> Option<(Self, Also)> {
        let id = |at: usize| route.part(at).map(str::to_owned);
        let place = match route.part(0) {
            None => Self::Home,
            Some("drive") => match route.part(1) {
                None => Self::Home,
                // An older address of a folder, which mails still name.
                Some("folder") => Self::Folder(id(2)?),
                Some("preview") => {
                    let given = |name| route.get(name).map(str::to_owned);
                    Self::Preview(Seen {
                        id: id(2)?,
                        version: given("version"),
                        cited: given("passage")
                            .zip(given("revision"))
                            .map(|(passage, revision)| Cited { passage, revision }),
                    })
                }
                // The page has no address for this one.
                Some("share") => return Some((Self::Home, Also::Share(id(2)?))),
                Some(_) => return None,
            },
            Some("files") => Self::Mine,
            Some("shared-drives") => {
                let also = if route.get("new").is_some() {
                    Also::NewDrive
                } else {
                    Also::Nothing
                };
                return Some((Self::Drives, also));
            }
            Some("shared") => Self::Shared,
            Some("activity") => Self::Activity,
            Some("recent") => Self::Recent,
            Some("starred") => Self::Starred,
            Some("trash") => Self::Trash,
            Some("storage") => Self::Storage,
            Some("folder") => Self::Folder(id(1)?),
            Some("project") => {
                let also = if route.get("manage") == Some("members") {
                    Also::Members
                } else {
                    Also::Nothing
                };
                return Some((Self::Folder(id(1)?), also));
            }
            Some("search") => Self::Search(Query::parse(route.get("q").unwrap_or_default())),
            Some(_) => return None,
        };
        Some((place, Also::Nothing))
    }

    pub fn route(&self) -> Route {
        match self {
            Self::Folder(id) => Route::of(["folder", id]),
            Self::Preview(seen) => {
                let mut route = Route::of(["drive", "preview", &seen.id]);
                if let Some(version) = &seen.version {
                    route = route.with("version", version.as_str());
                }
                if let Some(cited) = &seen.cited {
                    route = route
                        .with("passage", cited.passage.as_str())
                        .with("revision", cited.revision.as_str());
                }
                route
            }
            Self::Search(query) => Route::of(["search"]).with("q", query.to_string()),
            Self::Home => Route::of(["drive"]),
            _ => Route::of([self.name()]),
        }
    }

    /// Its name in `PLACES`, and in what the client keeps about it.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Mine => "files",
            Self::Drives => "shared-drives",
            Self::Shared => "shared",
            Self::Activity => "activity",
            Self::Recent => "recent",
            Self::Starred => "starred",
            Self::Trash => "trash",
            Self::Storage => "storage",
            Self::Folder(_) => "folder",
            Self::Search(_) => "search",
            Self::Preview(_) => "preview",
        }
    }
    pub fn named(name: &str) -> Self {
        Self::of(&Route::of([name])).map_or(Self::Home, |(place, _)| place)
    }

    /// Whether it shows files that can be sorted, filtered and chosen.
    pub fn lists_files(&self) -> bool {
        !matches!(self, Self::Activity | Self::Preview(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_addresses() {
        let place = |link: &str| Place::of(&Route::parse(link, "").unwrap());
        assert_eq!(place("#/"), Some((Place::Home, Also::Nothing)));
        assert_eq!(
            place("#/project/p?manage=members"),
            Some((Place::Folder("p".into()), Also::Members))
        );
        assert_eq!(
            place("#/drive/folder/f"),
            Some((Place::Folder("f".into()), Also::Nothing))
        );
        assert_eq!(
            place("#/shared-drives?new=1"),
            Some((Place::Drives, Also::NewDrive))
        );
        assert_eq!(
            place("#/drive/share/f"),
            Some((Place::Home, Also::Share("f".into())))
        );
        assert_eq!(place("#/drive/share"), None);
        assert_eq!(place("#/chat"), None);
        for (name, _) in PLACES {
            let place = Place::named(name);
            assert_eq!(place.name(), name);
            assert_eq!(Place::of(&place.route()).unwrap().0, place);
        }
        let search = Place::Search(Query::parse("plan type:sheet"));
        assert_eq!(Place::of(&search.route()).unwrap().0, search);
    }
}

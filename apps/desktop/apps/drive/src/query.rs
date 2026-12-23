//! Drive's search line: words, and filters written as `type:sheet`, `-owner:me`, `after:2026-01-01`. The page and the
//! server read the same line with platform/core/src/file-query.ts, so that an address means the same search
//! everywhere.

use crate::file::File;
use jiff::{ToSpan, civil::Date};
use ows_ui::when::Clock;

/// Where a file is, as the Location filter offers it.
pub const LOCATIONS: [&str; 3] = ["my-files", "shared-with-me", "shared-drives"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    /// Found in names, and inside files.
    pub words: Vec<String>,
    /// Must be in the name.
    pub title: Vec<String>,
    pub kind: Option<String>,
    /// `me` or a person's id.
    pub owner: Option<String>,
    /// Anyone but the owner.
    pub not_owner: bool,
    pub location: Option<String>,
    /// The app in which the person sees the file sent.
    pub source: Option<String>,
    pub starred: bool,
    pub trashed: bool,
    /// Changed on this day or later.
    pub after: Option<Date>,
    /// Changed before this day began.
    pub before: Option<Date>,
    pub label: Option<String>,
}

/// The words of `type:` that are written otherwise than the kinds are named.
const TYPES: [(&str, &str); 3] = [
    ("document", "doc"),
    ("spreadsheet", "sheet"),
    ("presentation", "slide"),
];

impl Query {
    /// Reads a line. A filter that is not understood stays a word to look for: nothing typed is dropped silently.
    pub fn parse(line: &str) -> Self {
        let mut query = Self::default();
        for piece in pieces(line) {
            if !query.filter(&piece) && !piece.raw.trim().is_empty() {
                query.words.push(piece.raw.trim().to_owned());
            }
        }
        query
    }

    fn filter(&mut self, piece: &Piece) -> bool {
        let value = piece.value.trim();
        let lower = value.to_lowercase();
        if value.is_empty() {
            return false;
        }
        match piece.key.as_str() {
            "type" => {
                let named = TYPES.iter().find(|(word, _)| *word == lower);
                self.kind = Some(named.map_or(lower, |(_, kind)| (*kind).to_owned()));
            }
            "owner" | "-owner" => {
                self.owner = Some(if lower == "me" {
                    lower
                } else {
                    value.to_owned()
                });
                self.not_owner = piece.key.starts_with('-');
            }
            "after" | "before" => {
                let Some(day) = plain_day(value) else {
                    return false;
                };
                if piece.key == "after" {
                    self.after = Some(day);
                } else {
                    self.before = Some(day);
                }
            }
            "is" if lower == "starred" => self.starred = true,
            "is" if lower == "trashed" => self.trashed = true,
            "in" if LOCATIONS.contains(&lower.as_str()) => self.location = Some(lower),
            "source"
                if lower
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') =>
            {
                self.source = Some(lower);
            }
            "title" => self.title.push(value.to_owned()),
            "label" => self.label = Some(value.to_owned()),
            _ => return false,
        }
        true
    }

    /// The words alone, as the search field shows them beside the chips.
    pub fn line_of_words(&self) -> String {
        Self {
            words: self.words.clone(),
            title: self.title.clone(),
            ..Default::default()
        }
        .to_string()
    }
    /// All the words a name is searched for.
    pub fn names(&self) -> String {
        [self.words.as_slice(), self.title.as_slice()]
            .concat()
            .join(" ")
    }
    pub fn has_filters(&self) -> bool {
        Self {
            words: vec![],
            title: vec![],
            ..self.clone()
        } != Self::default()
    }
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// What a line typed over this search asks: its words replace the words, a filter in it replaces that filter,
    /// and the others stay.
    pub fn typed_over(&self, line: &str) -> Self {
        let typed = Self::parse(line);
        Self {
            words: typed.words,
            title: typed.title,
            kind: typed.kind.or(self.kind.clone()),
            not_owner: if typed.owner.is_some() {
                typed.not_owner
            } else {
                self.not_owner
            },
            owner: typed.owner.or(self.owner.clone()),
            location: typed.location.or(self.location.clone()),
            source: typed.source.or(self.source.clone()),
            starred: typed.starred || self.starred,
            trashed: typed.trashed || self.trashed,
            after: typed.after.or(self.after),
            before: typed.before.or(self.before),
            label: typed.label.or(self.label.clone()),
        }
    }

    /// Whether a file passes the filters. `in_trash` is whether it or a folder over it was thrown away. The words
    /// are looked at elsewhere, and so is `source`, which only the server knows.
    pub fn takes(&self, file: &File, in_trash: bool, clock: &Clock) -> bool {
        let day = || clock.at(file.modified()).date();
        let owned = |owner: &str| {
            if owner == "me" {
                file.owner.me
            } else {
                file.owner.id == owner
            }
        };
        self.trashed == in_trash
            && (!self.starred || file.is_starred())
            && self
                .kind
                .as_deref()
                .is_none_or(|kind| file.type_of() == kind)
            && self
                .owner
                .as_deref()
                .is_none_or(|owner| owned(owner) != self.not_owner)
            && self
                .location
                .as_deref()
                .is_none_or(|place| location(file) == place)
            && self.after.is_none_or(|after| day() >= after)
            && self.before.is_none_or(|before| day() < before)
            && self
                .label
                .as_ref()
                .is_none_or(|label| file.labels.iter().any(|has| has.label_id == *label))
    }
}

/// As one line that `parse` reads back as the same query.
impl std::fmt::Display for Query {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts: Vec<String> = self.words.iter().map(|word| quoted(word, true)).collect();
        parts.extend(
            self.title
                .iter()
                .map(|word| format!("title:{}", quoted(word, false))),
        );
        if let Some(kind) = &self.kind {
            let word = TYPES
                .iter()
                .find(|(_, named)| named == kind)
                .map_or(kind.as_str(), |(word, _)| word);
            parts.push(format!("type:{word}"));
        }
        if let Some(owner) = &self.owner {
            let not = if self.not_owner { "-" } else { "" };
            parts.push(format!("{not}owner:{}", quoted(owner, false)));
        }
        parts.extend(self.after.map(|day| format!("after:{day}")));
        parts.extend(self.before.map(|day| format!("before:{day}")));
        parts.extend(self.location.as_ref().map(|place| format!("in:{place}")));
        parts.extend(self.starred.then(|| "is:starred".to_owned()));
        parts.extend(self.trashed.then(|| "is:trashed".to_owned()));
        parts.extend(self.source.as_ref().map(|app| format!("source:{app}")));
        parts.extend(
            self.label
                .as_ref()
                .map(|label| format!("label:{}", quoted(label, false))),
        );
        out.write_str(&parts.join(" "))
    }
}

/// Which of the places a file is in.
pub fn location(file: &File) -> &'static str {
    if file.drive_id.is_some() {
        "shared-drives"
    } else if file.owner.me {
        "my-files"
    } else {
        "shared-with-me"
    }
}

/// Words and phrases in quotes, with no filter read out of them: for a field that takes words alone.
pub fn words(text: &str) -> Vec<String> {
    let mut out = vec![];
    for (at, part) in text.split('"').enumerate() {
        if at % 2 == 1 {
            out.push(part.trim().to_owned());
        } else {
            out.extend(part.split_whitespace().map(str::to_owned));
        }
    }
    out.retain(|word| !word.is_empty());
    out
}

struct Piece {
    key: String,
    value: String,
    raw: String,
}

/// Words, `key:value` filters, and phrases in quotes kept whole, alone or as a filter's value.
fn pieces(line: &str) -> Vec<Piece> {
    let mut out = vec![];
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        let (key, value) = match rest.split_once(':') {
            Some((key, value)) if is_key(key) => (key.to_lowercase(), value),
            _ => (String::new(), rest),
        };
        let (value, after, quoted) = match value.strip_prefix('"') {
            Some(phrase) => {
                let (phrase, after) = phrase.split_once('"').unwrap_or((phrase, ""));
                (phrase, after, true)
            }
            None => {
                let end = value.find(char::is_whitespace).unwrap_or(value.len());
                (&value[..end], &value[end..], false)
            }
        };
        let raw = if quoted && key.is_empty() {
            value
        } else {
            &rest[..rest.len() - after.len()]
        };
        out.push(Piece {
            key,
            value: value.to_owned(),
            raw: raw.to_owned(),
        });
        rest = after.trim_start();
    }
    out
}
fn is_key(key: &str) -> bool {
    let word = key.strip_prefix('-').unwrap_or(key);
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_alphabetic())
}

fn quoted(text: &str, word: bool) -> String {
    let looks_like_filter = word && text.split_once(':').is_some_and(|(key, _)| is_key(key));
    if text.is_empty() || text.contains([' ', '"', '\t']) || looks_like_filter {
        format!("\"{}\"", text.replace('"', ""))
    } else {
        text.to_owned()
    }
}

fn plain_day(text: &str) -> Option<Date> {
    (text.len() == 10).then(|| text.parse().ok()).flatten()
}

/// The days the Modified filter offers by name. Their texts are `drive.days.<name>`.
pub const DAYS: [&str; 5] = ["today", "week", "month", "year", "lastYear"];
/// Those of the advanced search.
pub const MORE_DAYS: [&str; 5] = ["today", "yesterday", "week", "month", "quarter"];

/// The days a name covers: from this one on, and before that one.
pub fn days_of(name: &str, today: Date) -> (Option<Date>, Option<Date>) {
    let back = |days: i64| today.checked_sub(days.days()).ok();
    let year = |year: i16| Date::new(year, 1, 1).ok();
    match name {
        "today" => (Some(today), None),
        "yesterday" => (back(1), Some(today)),
        "week" => (back(7), None),
        "month" => (back(30), None),
        "quarter" => (back(90), None),
        "year" => (year(today.year()), None),
        "lastYear" => (year(today.year() - 1), year(today.year())),
        _ => (None, None),
    }
}
/// Which of `names` the query's days are, `custom` for others, and none where it asks for no days.
pub fn days_named(query: &Query, names: &[&'static str], today: Date) -> Option<&'static str> {
    if query.after.is_none() && query.before.is_none() {
        return None;
    }
    let named = names
        .iter()
        .find(|name| days_of(name, today) == (query.after, query.before));
    Some(named.copied().unwrap_or("custom"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_and_back() {
        let line = "report \"end of year\" title:\"first draft\" type:spreadsheet -owner:me after:2026-01-02 \
                    in:shared-drives is:starred source:chat label:abc";
        let query = Query::parse(line);
        assert_eq!(query.words, ["report", "end of year"]);
        assert_eq!(query.title, ["first draft"]);
        assert_eq!(query.kind.as_deref(), Some("sheet"));
        assert!(query.not_owner && query.starred && !query.trashed);
        assert_eq!(query.to_string(), line.replace("                    ", ""));
        assert_eq!(Query::parse(&query.to_string()), query);
        assert_eq!(
            query.line_of_words(),
            "report \"end of year\" title:\"first draft\""
        );
    }

    #[test]
    fn what_is_not_understood_is_looked_for() {
        let query = Query::parse("type: after:2026-13-01 12:30 http://x \"owner:me\"");
        assert_eq!(
            query.words,
            ["type:", "after:2026-13-01", "12:30", "http://x", "owner:me"]
        );
        // Written so that it is read as words again.
        assert_eq!(Query::parse(&query.to_string()), query);
    }

    #[test]
    fn typing_over_a_search_keeps_its_filters() {
        let before = Query::parse("budget type:sheet -owner:me");
        let after = before.typed_over("plan owner:me");
        assert_eq!(after.to_string(), "plan type:spreadsheet owner:me");
    }

    #[test]
    fn days_by_name() {
        let today = "2026-03-10".parse().unwrap();
        let mut query = Query::default();
        assert_eq!(days_named(&query, &DAYS, today), None);
        (query.after, query.before) = days_of("lastYear", today);
        assert_eq!(query.to_string(), "after:2025-01-01 before:2026-01-01");
        assert_eq!(days_named(&query, &DAYS, today), Some("lastYear"));
        query.before = None;
        assert_eq!(days_named(&query, &DAYS, today), Some("custom"));
    }
}

//! The client's texts, by the ids they have in every language (decision 0138, item 11). English and Chinese ship
//! together; a language is one more file beside them. A text is an ICU message: words, `{name}`, and
//! `{count, plural, one {# file} other {# files}}` or `{kind, select, a {…} other {…}}`, as in the page's catalogs.
//!
//! Each crate that draws adds its two files with [`add`], from its `init`, and tests them with [`check`].

use gpui::SharedString;
use std::{
    collections::{BTreeSet, HashMap},
    sync::{LazyLock, RwLock},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    English,
    Chinese,
}

type Texts = HashMap<String, String>;
static TEXTS: LazyLock<RwLock<HashMap<Language, Texts>>> = LazyLock::new(|| {
    let own = [
        (Language::English, include_str!("../texts/en.json")),
        (Language::Chinese, include_str!("../texts/zh-CN.json")),
    ];
    RwLock::new(own.map(|(language, file)| (language, parse(file))).into())
});

#[cfg(feature = "testing")]
thread_local! {
    /// The ids that were asked for on this thread and have no text: a tour fails by them, for it cannot read its pictures.
    static LOST: std::cell::RefCell<BTreeSet<String>> = const { std::cell::RefCell::new(BTreeSet::new()) };
}
/// Takes the ids that stood on the screen instead of a text.
#[cfg(feature = "testing")]
pub fn lost() -> BTreeSet<String> {
    LOST.take()
}

fn parse(file: &str) -> Texts {
    serde_json::from_str(file).expect("texts are JSON")
}

/// Adds a crate's texts. An id belongs to one crate: it begins with the app's name.
pub fn add(english: &'static str, chinese: &'static str) {
    let mut all = TEXTS.write().unwrap();
    for (language, file) in [(Language::English, english), (Language::Chinese, chinese)] {
        all.entry(language).or_default().extend(parse(file));
    }
}

/// What a text is given.
#[derive(Clone, Debug)]
pub enum Given {
    Words(String),
    Count(i64),
}
impl From<&str> for Given {
    fn from(words: &str) -> Self {
        Self::Words(words.to_owned())
    }
}
impl From<&String> for Given {
    fn from(words: &String) -> Self {
        Self::Words(words.clone())
    }
}
impl From<String> for Given {
    fn from(words: String) -> Self {
        Self::Words(words)
    }
}
impl From<SharedString> for Given {
    fn from(words: SharedString) -> Self {
        Self::Words(words.into())
    }
}
impl From<i64> for Given {
    fn from(count: i64) -> Self {
        Self::Count(count)
    }
}
impl From<usize> for Given {
    fn from(count: usize) -> Self {
        Self::Count(count as i64)
    }
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Chinese];

    /// The tag the server knows it by.
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en-US",
            Self::Chinese => "zh-CN",
        }
    }

    /// Its name in itself, for the list of languages.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Chinese => "\u{7b80}\u{4f53}\u{4e2d}\u{6587}",
        }
    }

    /// The first of the person's languages there are texts in, and English where there is none.
    pub fn of(preferred: impl IntoIterator<Item = String>) -> Self {
        preferred
            .into_iter()
            .find_map(|tag| {
                match tag
                    .split(['-', '_', '.'])
                    .next()?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "zh" => Some(Self::Chinese),
                    "en" => Some(Self::English),
                    _ => None,
                }
            })
            .unwrap_or(Self::English)
    }

    pub fn of_system() -> Self {
        Self::of(sys_locale::get_locales())
    }

    fn message(self, id: &str) -> Option<String> {
        TEXTS.read().unwrap()[&self].get(id).cloned()
    }

    /// The text of an id. An id without a text is a mistake the tests find; it shows itself instead of nothing.
    pub fn text(self, id: &str) -> SharedString {
        self.message_or_id(id).into()
    }
    /// Whether there is a text of this id.
    pub fn has(self, id: &str) -> bool {
        self.message(id).is_some()
    }
    fn message_or_id(self, id: &str) -> String {
        self.message(id).unwrap_or_else(|| {
            #[cfg(feature = "testing")]
            LOST.with_borrow_mut(|lost| lost.insert(id.to_owned()));
            id.to_owned()
        })
    }

    /// A text by an id that may have none, such as one made from what the server names.
    pub fn text_if(self, id: &str) -> Option<SharedString> {
        self.message(id).map(Into::into)
    }

    pub fn text_with(self, id: &str, given: &[(&str, Given)]) -> SharedString {
        let message = self.message_or_id(id);
        let mut out = String::new();
        self.write(&message, given, None, &mut out);
        out.into()
    }

    /// CLDR's plural category of a whole number, in the languages there are texts in.
    fn plural(self, count: i64) -> &'static str {
        match self {
            Self::English if count == 1 => "one",
            _ => "other",
        }
    }

    /// Writes a message with what is given. `number` is what `#` stands for: the number of the plural around it.
    fn write(self, message: &str, given: &[(&str, Given)], number: Option<&str>, out: &mut String) {
        let mut rest = message;
        while let Some(at) = rest.find(['{', '#']) {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            if let Some(after) = rest.strip_prefix('#') {
                out.push_str(number.unwrap_or("#"));
                rest = after;
                continue;
            }
            let Some(end) = closing(rest) else {
                break;
            };
            let argument = &rest[1..end];
            rest = &rest[end + 1..];
            let mut parts = argument.splitn(3, ',').map(str::trim);
            let name = parts.next().unwrap_or_default();
            let value = given
                .iter()
                .find_map(|(given, value)| (*given == name).then_some(value));
            match (value, parts.next(), parts.next()) {
                (Some(value), Some(kind), Some(cases)) => {
                    let (key, exact, number) = match value {
                        Given::Count(count) if kind == "plural" => (
                            self.plural(*count),
                            format!("={count}"),
                            Some(grouped(*count)),
                        ),
                        // A number that comes as words, such as one with a fraction.
                        Given::Words(words) if kind == "plural" => {
                            let whole = words.parse().map_or("other", |count| self.plural(count));
                            (whole, format!("={words}"), Some(words.clone()))
                        }
                        Given::Count(count) => ("other", count.to_string(), Some(grouped(*count))),
                        Given::Words(words) => (words.as_str(), String::new(), None),
                    };
                    let cases = cases_of(cases);
                    let case = [exact.as_str(), key, "other"]
                        .into_iter()
                        .find_map(|key| cases.iter().find(|(name, _)| *name == key));
                    if let Some((_, case)) = case {
                        self.write(case, given, number.as_deref(), out);
                    }
                }
                (Some(Given::Words(words)), ..) => out.push_str(words),
                (Some(Given::Count(count)), ..) => out.push_str(&grouped(*count)),
                (None, ..) => {
                    out.push('{');
                    out.push_str(name);
                    out.push('}');
                }
            }
        }
        out.push_str(rest);
    }
}

/// A whole number with its thousands apart, as both languages write it.
pub fn grouped(count: i64) -> String {
    let digits = count.unsigned_abs().to_string();
    let mut out = String::from(if count < 0 { "-" } else { "" });
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// The place of the brace that closes the one `text` begins with.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0;
    text.char_indices().find_map(|(at, letter)| {
        match letter {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        (depth == 0).then_some(at)
    })
}

/// `one {# file} other {# files}` as its cases.
fn cases_of(mut text: &str) -> Vec<(&str, &str)> {
    let mut cases = vec![];
    while let Some(at) = text.find('{') {
        let Some(end) = closing(&text[at..]) else {
            break;
        };
        cases.push((text[..at].trim(), &text[at + 1..at + end]));
        text = &text[at + end + 1..];
    }
    cases
}

/// The names a message is given values by.
fn arguments(message: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = message;
    while let Some(at) = rest.find('{') {
        let Some(end) = closing(&rest[at..]) else {
            break;
        };
        let mut parts = rest[at + 1..at + end].splitn(3, ',').map(str::trim);
        names.insert(parts.next().unwrap_or_default().to_owned());
        if let Some(cases) = parts.nth(1) {
            for (_, case) in cases_of(cases) {
                names.extend(arguments(case));
            }
        }
        rest = &rest[at + end + 1..];
    }
    names
}

/// What a crate's test asks of its texts: the same ids and arguments in every language, and a text for every id its
/// code names, its own or a shared one. `prefixes` are the beginnings of the crate's ids; a string in the code that
/// begins with one, or with `ui.`, is an id.
pub fn check(english: &str, chinese: &str, code: &[&str], prefixes: &[&str]) {
    let (english, chinese) = (parse(english), parse(chinese));
    let ids = |texts: &Texts| texts.keys().cloned().collect::<BTreeSet<_>>();
    assert_eq!(
        ids(&english),
        ids(&chinese),
        "both languages have the same ids"
    );
    for (id, text) in &english {
        assert!(
            prefixes.iter().any(|prefix| id.starts_with(prefix)),
            "{id} is another crate's"
        );
        for text in [text, &chinese[id]] {
            assert!(!text.trim().is_empty(), "{id}");
            assert_eq!(
                text.matches('{').count(),
                text.matches('}').count(),
                "{id}: {text}"
            );
        }
        assert_eq!(arguments(text), arguments(&chinese[id]), "{id}");
    }
    let shared = parse(include_str!("../texts/en.json"));
    for code in code {
        for word in code.split('"').skip(1).step_by(2) {
            let plain = word
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.');
            let ours = prefixes.iter().any(|prefix| word.starts_with(prefix));
            if plain && !word.ends_with('.') && (ours || word.starts_with("ui.")) {
                assert!(
                    english.contains_key(word) || shared.contains_key(word),
                    "the code names {word}, which has no text"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shared_texts() {
        check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("fields.rs"),
                include_str!("report.rs"),
                include_str!("markdown.rs"),
                include_str!("parts.rs"),
                include_str!("passage.rs"),
                include_str!("quiet.rs"),
                include_str!("cited.rs"),
                include_str!("board.rs"),
                include_str!("cards.rs"),
                include_str!("form.rs"),
                include_str!("records.rs"),
                include_str!("workspace.rs"),
                include_str!("when.rs"),
                include_str!("voice/player.rs"),
                include_str!("voice/recorder.rs"),
            ],
            &["ui."],
        );
    }

    #[test]
    fn a_message_counts_and_chooses() {
        let say = |language: Language, message: &str, given: &[(&str, Given)]| {
            let mut out = String::new();
            language.write(message, given, None, &mut out);
            out
        };
        let files = "{n, plural, =0 {Nothing} one {# file by {who}} other {# files by {who}}} #1";
        let who = ("who", Given::from("Ada {x}"));
        for (count, expected) in [
            (0, "Nothing #1"),
            (1, "1 file by Ada {x} #1"),
            (1200, "1,200 files by Ada {x} #1"),
        ] {
            assert_eq!(
                say(
                    Language::English,
                    files,
                    &[("n", Given::Count(count)), who.clone()]
                ),
                expected
            );
        }
        assert_eq!(
            say(Language::Chinese, files, &[("n", 1usize.into()), who]),
            "1 files by Ada {x} #1"
        );
        let minutes = "{n, plural, one {# minute} other {# minutes}}";
        for (count, expected) in [("1", "1 minute"), ("2.5", "2.5 minutes")] {
            let given = [("n", Given::from(count))];
            assert_eq!(say(Language::English, minutes, &given), expected);
        }
        let kind = "{kind, select, a {first} other {rest}}";
        assert_eq!(
            say(Language::English, kind, &[("kind", "a".into())]),
            "first"
        );
        assert_eq!(
            say(Language::English, kind, &[("kind", "z".into())]),
            "rest"
        );
        assert_eq!(arguments(files), ["n", "who"].map(str::to_owned).into());
    }

    #[test]
    fn the_first_language_there_is() {
        let of = |tags: &[&str]| Language::of(tags.iter().map(|tag| tag.to_string()));
        assert_eq!(of(&["fr-FR", "zh-Hans-CN", "en-US"]), Language::Chinese);
        assert_eq!(of(&["en_GB.UTF-8"]), Language::English);
        assert_eq!(
            (of(&["fr-FR"]), of(&[])),
            (Language::English, Language::English)
        );
    }
}

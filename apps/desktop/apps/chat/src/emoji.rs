//! The emoji, from the page's own catalog: by their groups and by the words they are found by.

use ows_ui::Language;
use std::{collections::HashMap, sync::OnceLock};

/// The groups in the page's order, each with the emoji that stands for it.
pub const GROUPS: [(&str, &str); 9] = [
    ("faces", "\u{1f600}"),
    ("people", "\u{1f44b}"),
    ("nature", "\u{1f435}"),
    ("food", "\u{1f347}"),
    ("travel", "\u{1f30d}"),
    ("activities", "\u{1f383}"),
    ("objects", "\u{1f453}"),
    ("symbols", "\u{1f3e7}"),
    ("flags", "\u{1f3c1}"),
];

pub struct Emoji {
    pub glyph: String,
    english: String,
    chinese: String,
    /// Everything it is found by, in small letters.
    words: String,
    /// The same with a light skin, for those that have one.
    light: Option<String>,
}
/// The skins, from none in particular to the darkest.
pub const TONES: [&str; 6] = [
    "",
    "\u{1f3fb}",
    "\u{1f3fc}",
    "\u{1f3fd}",
    "\u{1f3fe}",
    "\u{1f3ff}",
];
impl Emoji {
    pub fn with_tone(&self, tone: &str) -> String {
        match &self.light {
            Some(light) if !tone.is_empty() => light.replace(TONES[1], tone),
            _ => self.glyph.clone(),
        }
    }
    pub fn name(&self, language: Language) -> &str {
        match language {
            Language::Chinese => &self.chinese,
            Language::English => &self.english,
        }
    }
}

pub fn catalog() -> &'static HashMap<String, Vec<Emoji>> {
    static CATALOG: OnceLock<HashMap<String, Vec<Emoji>>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let file = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../modules/chat/client/emoji-data.json"
        ));
        let groups: HashMap<String, Vec<Vec<String>>> =
            serde_json::from_str(file).expect("the page's emoji can be read");
        let read = |given: Vec<String>| {
            let part = |at: usize| given.get(at).cloned().unwrap_or_default();
            Emoji {
                glyph: part(0),
                english: part(1),
                chinese: part(2),
                words: given[1..given.len().min(4)].join(" ").to_lowercase(),
                light: given.get(4).filter(|light| !light.is_empty()).cloned(),
            }
        };
        let groups = groups.into_iter();
        groups
            .map(|(name, all)| (name, all.into_iter().map(read).collect()))
            .collect()
    })
}

/// The emoji every word of `query` stands for.
pub fn find(query: &str) -> Vec<&'static Emoji> {
    let query = query.trim().to_lowercase();
    let all = GROUPS.iter().filter_map(|(name, _)| catalog().get(*name));
    let fits = |emoji: &&Emoji| {
        let mut words = query.split_whitespace();
        emoji.glyph == query || words.all(|word| emoji.words.contains(word))
    };
    let mut found: Vec<_> = all.flatten().filter(fits).collect();
    // The rocket itself comes before the astronaut, who is found by it too.
    found.sort_by_key(|emoji| {
        let is_named = emoji.english.eq_ignore_ascii_case(&query) || emoji.chinese == query;
        (!is_named, !emoji.words.starts_with(&query))
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_are_found_by_words_in_both_languages() {
        assert!(
            GROUPS
                .iter()
                .all(|(group, _)| !catalog()[*group].is_empty())
        );
        assert_eq!(find("waving hand")[0].glyph, "\u{1f44b}");
        assert_eq!(find("\u{6325}\u{624b}")[0].glyph, "\u{1f44b}");
        assert_eq!(find("rocket")[0].glyph, "\u{1f680}");
        assert_eq!(
            find("waving hand")[0].with_tone(TONES[3]),
            "\u{1f44b}\u{1f3fd}"
        );
        assert_eq!(find("rocket")[0].with_tone(TONES[3]), "\u{1f680}");
        assert!(find("no such emoji at all").is_empty());
    }
}

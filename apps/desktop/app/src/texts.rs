//! The client's texts, by the ids they have in every language. English and Chinese ship together; a language is one
//! more file in `texts/`. A text is a plain ICU message: words and named arguments.

use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    English,
    Chinese,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Chinese];

    fn file(self) -> &'static str {
        match self {
            Self::English => include_str!("../texts/en.json"),
            Self::Chinese => include_str!("../texts/zh-CN.json"),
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

    fn texts(self) -> &'static HashMap<String, String> {
        static TEXTS: OnceLock<HashMap<Language, HashMap<String, String>>> = OnceLock::new();
        &TEXTS.get_or_init(|| {
            Self::ALL
                .map(|language| {
                    (
                        language,
                        serde_json::from_str(language.file()).expect("texts are JSON"),
                    )
                })
                .into()
        })[&self]
    }

    /// The text of an id. An id without a text is a mistake the tests find; it shows itself instead of nothing.
    pub fn text(self, id: &str) -> String {
        self.texts()
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_owned())
    }

    pub fn text_with(self, id: &str, name: &str, value: &str) -> String {
        self.text(id).replace(&format!("{{{name}}}"), value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn arguments(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn every_text_is_in_every_language_with_the_same_arguments() {
        let english = Language::English.texts();
        for language in Language::ALL {
            let texts = language.texts();
            assert_eq!(
                texts.keys().collect::<BTreeSet<_>>(),
                english.keys().collect(),
                "{language:?}"
            );
            for (id, text) in texts {
                assert!(!text.trim().is_empty(), "{language:?} {id}");
                assert_eq!(
                    arguments(text),
                    arguments(&english[id]),
                    "{language:?} {id}"
                );
            }
        }
    }

    #[test]
    fn every_id_the_code_names_has_a_text() {
        let code = concat!(include_str!("first_run.rs"), include_str!("main.rs"));
        let named = code.split('"').skip(1).step_by(2).filter(|word| {
            word.contains('.')
                && word.split('.').all(|part| {
                    !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphabetic())
                })
        });
        let mut seen = 0;
        for id in named {
            assert!(Language::English.texts().contains_key(id), "{id}");
            seen += 1;
        }
        assert!(seen > 20, "the ids are found in the code: {seen}");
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

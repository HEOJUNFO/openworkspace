//! Emoji that are pictures: the workspace's animated and solid ones, and those of the organization. In a text each is a
//! word such as `:3d_rocket:`, which is drawn as its picture wherever the message is read.

use gpui::{
    AnyElement, App, Img, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use ows_ui::picture::picture;
use std::{ops::Range, sync::OnceLock};

pub struct Sticker {
    /// What stands for it in a text.
    pub token: String,
    /// The character that means the same, for names and for lines that show no pictures.
    pub glyph: String,
    pub animated: bool,
    /// `faces`, `gestures`, `moods` or `party`.
    pub group: String,
    /// It is shown on the first page, among the best of each group.
    pub featured: bool,
    path: String,
}

/// All of them, as the page's contract lists them: a pack, its groups, and in each group names with their characters.
pub fn stickers() -> &'static [Sticker] {
    static ALL: OnceLock<Vec<Sticker>> = OnceLock::new();
    ALL.get_or_init(|| {
        let file = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../modules/chat/contracts/index.ts"
        ));
        let listed = file.split_once("export const emojiPacks = {");
        let listed = listed.and_then(|(_, rest)| rest.split_once("\n};"));
        let (mut pack, mut group, mut all) = ("", "", vec![]);
        for line in listed.map_or("", |(listed, _)| listed).lines() {
            match line.trim().strip_suffix(": {") {
                Some(name) if name.starts_with('"') => pack = name.trim_matches('"'),
                Some(name) => group = name,
                None => {
                    for one in line.split("\",") {
                        let Some((name, glyph)) = one.trim().split_once(": \"") else {
                            continue;
                        };
                        let folder = if pack == "3d" { "fluent" } else { "blob" };
                        let before = all.iter().rev();
                        let before = before.take_while(|one: &&Sticker| {
                            one.group == group && one.token.starts_with(&format!(":{pack}_"))
                        });
                        all.push(Sticker {
                            token: format!(":{pack}_{name}:"),
                            glyph: glyph.trim_end_matches('"').to_owned(),
                            animated: pack == "anim",
                            group: group.to_owned(),
                            featured: before.count() < 5,
                            path: format!("/emoji/{folder}/{name}.webp"),
                        });
                    }
                }
            }
        }
        all
    })
}

/// Where the picture of a token is, if it is one.
fn path_of(token: &str) -> Option<String> {
    let word = token.strip_prefix(':')?.strip_suffix(':')?;
    let (pack, name) = word.split_once('_')?;
    let plain = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let fits = name.starts_with(plain) && name.chars().all(|letter| plain(letter) || letter == '_');
    if !fits || !(2..=32).contains(&name.len()) {
        return None;
    }
    // Earlier messages name the collections the pictures come from.
    let pack = match pack {
        "org" => return Some(format!("/workspace-api/chat/emoji/{name}")),
        "3d" | "fluent" => "3d",
        "anim" | "blob" => "anim",
        _ => return None,
    };
    let token = format!(":{pack}_{name}:");
    let known = stickers().iter().find(|one| one.token == token);
    known.map(|one| one.path.clone())
}

/// The pictures in a text: where each token stands, and where its picture is.
pub fn within(text: &str) -> Vec<(Range<usize>, String)> {
    let mut found = vec![];
    let mut from = 0;
    while let Some(start) = text[from..].find(':').map(|at| from + at) {
        let Some(end) = text[start + 1..].find(':').map(|at| start + at + 2) else {
            break;
        };
        if let Some(path) = path_of(&text[start..end]) {
            found.push((start..end, path));
            from = end;
        } else {
            // The second colon can be the first of the next one.
            from = end - 1;
        }
    }
    found
}
pub fn is_one(text: &str) -> bool {
    path_of(text.trim()).is_some()
}
/// The text for a place that shows no pictures: with the characters that mean the same.
pub fn in_letters(text: &str) -> String {
    let mut out = String::new();
    let mut from = 0;
    for (place, _) in within(text) {
        out.push_str(&text[from..place.start]);
        let known = stickers()
            .iter()
            .find(|one| one.token == text[place.clone()]);
        out.push_str(known.map_or(&text[place.clone()], |one| one.glyph.as_str()));
        from = place.end;
    }
    out.push_str(&text[from..]);
    out
}

pub fn drawn(path: &str, size: f32, window: &mut Window, cx: &mut App) -> Option<Img> {
    Some(picture(path, window, cx)?.size(px(size)).flex_none())
}
/// An emoji in a row, a chip or a cell: the character, or the picture.
pub fn emoji(value: &str, size: f32, window: &mut Window, cx: &mut App) -> AnyElement {
    let place = div().flex().items_center().justify_center().flex_none();
    match path_of(value) {
        Some(path) => {
            let place = place.size(px(size * 1.25));
            place
                .children(drawn(&path, size * 1.25, window, cx))
                .into_any_element()
        }
        None => {
            let glyph = SharedString::from(value.to_owned());
            place.text_size(px(size)).child(glyph).into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_are_those_of_the_contract() {
        let all = stickers();
        assert_eq!(all.len(), 160);
        assert_eq!(all.iter().filter(|one| one.featured).count(), 40);
        let rocket = all.iter().find(|one| one.token == ":3d_rocket:").unwrap();
        assert_eq!(
            (rocket.glyph.as_str(), rocket.group.as_str()),
            ("\u{1f680}", "party")
        );
        assert!(
            all.iter()
                .all(|one| !one.glyph.is_empty() && path_of(&one.token).is_some())
        );
    }

    #[test]
    fn tokens_are_found_among_other_words() {
        let text = "at 9:30: go :3d_rocket::org_our_logo: :3d_nothing:";
        let found: Vec<_> = within(text)
            .into_iter()
            .map(|(place, _)| &text[place])
            .collect();
        assert_eq!(found, [":3d_rocket:", ":org_our_logo:"]);
        assert_eq!(
            in_letters("go :fluent_rocket: :3d_rocket:"),
            "go :fluent_rocket: \u{1f680}"
        );
        assert!(is_one(" :anim_joy: ") && !is_one("hi :anim_joy:"));
    }
}

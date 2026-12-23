//! Faces: a person's picture or portrait, and an agent's face. They are the page's, picture for picture, so that
//! everyone looks the same everywhere (`platform/core/src/member-portraits.ts` and `agent-face.ts`).

use crate::{
    Workspace,
    parts::{Avatar, avatar},
};
use gpui::{App, SharedString};

const PORTRAITS: [u32; 54] = [
    2, 62, 3, 7, 44, 8, 10, 21, 1, 17, 94, 60, 25, 97, 43, 24, 46, 85, 9, 28, 95, 90, 59, 86, 101,
    102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120,
    121, 122, 123, 124, 125, 126, 127, 128, 129, 130,
];

/// Someone, as the workspace shows them: their picture, else the portrait their id leads to, else a letter.
pub fn person(
    id: &str,
    name: impl Into<SharedString>,
    picture: Option<String>,
    size: f32,
    cx: &App,
) -> Avatar {
    let portraits = Workspace::try_of(cx).is_some_and(|workspace| workspace.portraits);
    let picture = picture
        .filter(|path| !path.is_empty())
        .or_else(|| (portraits && !id.is_empty()).then(|| portrait(id)));
    avatar(name, picture, size)
}

fn portrait(id: &str) -> String {
    let hash = id.chars().fold(7u32, |hash, letter| {
        hash.wrapping_mul(31).wrapping_add(letter as u32)
    });
    let number = PORTRAITS[hash as usize % PORTRAITS.len()];
    let set = if number < 101 { "avatarly" } else { "fluent" };
    format!("/avatars/{set}/{number}.webp")
}

const SHAPES: [&str; 23] = [
    "controller",
    "barbell",
    "mug",
    "lightbulb",
    "chat-bubble",
    "sprout",
    "watering-can",
    "book",
    "brain",
    "bull",
    "bunny",
    "camera",
    "cat",
    "cloud",
    "egg",
    "ghost",
    "magnifier",
    "paint-brush",
    "palette",
    "rocket",
    "shield",
    "star",
    "witch-hat",
];
const COLORS: [&str; 9] = [
    "a8693f", "f2384b", "ff6a1a", "f8a01c", "1fbf68", "14b3a5", "1f7cf2", "8b5cf6", "ec4899",
];

/// What an agent looks like: a shape, and two colors as `#rrggbb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    pub shape: String,
    pub color: String,
    pub eyes: String,
}

/// An agent, by its own face or the first one its id leads to. `state` is what it does: `idle`, `thinking`,
/// `working`, `waiting`, `blocked` or `done`.
pub fn agent(
    id: &str,
    name: impl Into<SharedString>,
    face: Option<Face>,
    state: &str,
    size: f32,
) -> Avatar {
    let face = face.unwrap_or_else(|| first_face(id));
    let plain = |color: &str| color.trim_start_matches('#').to_ascii_lowercase();
    let path = format!(
        "/workspace-api/agent-faces/v1/{}/{}/{}/{state}.png",
        face.shape,
        plain(&face.color),
        plain(&face.eyes)
    );
    avatar(name, Some(path), size)
}

/// The face an id leads to: FNV-1a over its UTF-16, as the server picks it.
pub fn first_face(id: &str) -> Face {
    let hash = id.encode_utf16().fold(0x811c_9dc5u32, |hash, unit| {
        (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193)
    }) as usize;
    Face {
        shape: SHAPES[hash % SHAPES.len()].into(),
        color: COLORS[hash / SHAPES.len() % COLORS.len()].into(),
        eyes: "202124".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's functions gave these: `memberPicture` and `firstFace`.
    #[test]
    fn faces_are_the_pages() {
        assert_eq!(portrait("local-user"), PORTRAIT);
        let face = first_face("agent-1");
        assert_eq!((face.shape.as_str(), face.color.as_str()), FACE);
    }
    const PORTRAIT: &str = "/avatars/avatarly/25.webp";
    const FACE: (&str, &str) = ("paint-brush", "1fbf68");
}

//! Files of the person's computer: the ones they choose, and the place they choose for one that is saved. The system's
//! own dialogs ask. The tour, which has no screen, says beforehand what the person would answer.

use gpui::{Context, PathPromptOptions, Window};
use std::path::PathBuf;

/// Asks which files to take. `then` is not called where the person chooses none.
pub fn choose<V: 'static>(
    many: bool,
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, Vec<PathBuf>, &mut Window, &mut Context<V>) + 'static,
) {
    #[cfg(feature = "testing")]
    let said = crate::tour::answered();
    #[cfg(not(feature = "testing"))]
    let said: Option<Vec<PathBuf>> = None;
    let asked = said.is_none().then(|| {
        cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: many,
            prompt: None,
        })
    });
    cx.spawn_in(window, async move |view, cx| {
        let paths = match asked {
            Some(asked) => asked.await.ok().and_then(|answer| answer.ok()).flatten(),
            None => said,
        };
        if let Some(paths) = paths.filter(|paths| !paths.is_empty()) {
            let _ = view.update_in(cx, |view, window, cx| then(view, paths, window, cx));
        }
    })
    .detach();
}

/// Asks where to save a file, beginning with the folder for downloads. `then` is not called where the person chooses
/// no place.
pub fn place<V: 'static>(
    name: &str,
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, PathBuf, &mut Window, &mut Context<V>) + 'static,
) {
    #[cfg(feature = "testing")]
    let said = crate::tour::answered().and_then(|mut paths| paths.pop());
    #[cfg(not(feature = "testing"))]
    let said: Option<PathBuf> = None;
    let folder = downloads();
    let asked = said
        .is_none()
        .then(|| cx.prompt_for_new_path(&folder, Some(&plain(name))));
    cx.spawn_in(window, async move |view, cx| {
        let path = match asked {
            Some(asked) => asked.await.ok().and_then(|answer| answer.ok()).flatten(),
            None => said,
        };
        if let Some(path) = path {
            let _ = view.update_in(cx, |view, window, cx| then(view, path, window, cx));
        }
    })
    .detach();
}

/// The person's folder for downloads, or their own folder where there is none.
fn downloads() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let home = home.map(PathBuf::from).unwrap_or_default();
    let folder = home.join("Downloads");
    if folder.is_dir() { folder } else { home }
}

/// A name without what would lead out of the folder, or what a system refuses in a name.
pub fn plain(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|letter| match letter {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            letter if letter.is_control() => '_',
            letter => letter,
        })
        .collect();
    let name = name.trim().trim_start_matches('.');
    if name.is_empty() { "file" } else { name }.to_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_name_stays_in_its_folder() {
        assert_eq!(super::plain("../../a/b.txt"), "_.._a_b.txt");
        assert_eq!(super::plain("  .hidden"), "hidden");
        assert_eq!(
            super::plain("\u{9884}\u{7b97}: 3.pdf"),
            "\u{9884}\u{7b97}_ 3.pdf"
        );
        assert_eq!(super::plain("..."), "file");
    }
}

//! Files of the person's computer: the ones they choose, and the place they choose for one that is saved. The system's
//! own dialogs ask. The tour, which has no screen, says beforehand what the person would answer.

use crate::{parts::toast, work, workspace::Words};
use gpui::{App, Context, PathPromptOptions, Window};
use std::path::{Path, PathBuf};

/// Asks which files to take. `then` is not called where the person chooses none.
pub fn choose<V: 'static>(
    many: bool,
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, Vec<PathBuf>, &mut Window, &mut Context<V>) + 'static,
) {
    ask(true, many, window, cx, then);
}

fn ask<V: 'static>(
    files: bool,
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
            files,
            directories: !files,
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

/// Asks for a folder, to save several files in. `then` is not called where the person chooses none.
pub fn folder<V: 'static>(
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, PathBuf, &mut Window, &mut Context<V>) + 'static,
) {
    ask(false, false, window, cx, |view, mut paths, window, cx| {
        if let Some(path) = paths.pop() {
            then(view, path, window, cx);
        }
    });
}

/// Asks where to save a file, beginning with the folder for downloads. `then` is not called where the person chooses
/// no place.
pub fn place<V: 'static>(
    name: &str,
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, PathBuf, &mut Window, &mut Context<V>) + 'static,
) {
    let view = cx.weak_entity();
    ask_place(name, window, cx, move |path, window, cx| {
        let _ = view.update(cx, |view, cx| then(view, path, window, cx));
    });
}

/// The same for what no view waits for, such as an entry of a menu.
pub fn ask_place(
    name: &str,
    window: &Window,
    cx: &App,
    then: impl FnOnce(PathBuf, &mut Window, &mut App) + 'static,
) {
    #[cfg(feature = "testing")]
    let said = crate::tour::answered().and_then(|mut paths| paths.pop());
    #[cfg(not(feature = "testing"))]
    let said: Option<PathBuf> = None;
    let folder = downloads();
    let asked = said
        .is_none()
        .then(|| cx.prompt_for_new_path(&folder, Some(&plain(name))));
    window
        .spawn(cx, async move |cx| {
            let path = match asked {
                Some(asked) => asked.await.ok().and_then(|answer| answer.ok()).flatten(),
                None => said,
            };
            if let Some(path) = path {
                let _ = cx.update(|window, cx| then(path, window, cx));
            }
        })
        .detach();
}

/// Opens a file in the program the system has for it. Only for kinds that cannot run anything. The tour, which leaves
/// the person's programs alone, hears its path.
pub fn view(path: &Path, cx: &App) {
    #[cfg(feature = "testing")]
    crate::tour::heard(&path.display().to_string());
    #[cfg(feature = "testing")]
    let _ = cx;
    #[cfg(not(feature = "testing"))]
    cx.open_with_system(path);
}

/// Asks where to save something the application made, writes it, and says that it did.
pub fn keep<V: 'static>(name: &str, content: Vec<u8>, window: &Window, cx: &mut Context<V>) {
    place(name, window, cx, move |_, path, window, cx| {
        let kept = work::aside(move || std::fs::write(path, content));
        cx.spawn_in(window, async move |_, cx| {
            let kept = matches!(kept.await, Ok(Ok(())));
            let _ = cx.update(|window, cx| {
                let said = if kept { "ui.saved" } else { "ui.error.other" };
                toast(cx.text(said), window, cx);
            });
        })
        .detach();
    });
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

/// A place in a folder that nothing has yet: a file that is there already is not written over.
pub fn free(folder: &std::path::Path, name: &str) -> PathBuf {
    let name = plain(name);
    let (stem, end) = match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => (stem.to_owned(), format!(".{end}")),
        _ => (name.clone(), String::new()),
    };
    let others = (1..).map(|number| folder.join(format!("{stem} ({number}){end}")));
    let mut places = std::iter::once(folder.join(&name)).chain(others);
    places
        .find(|place| !place.exists())
        .unwrap_or_else(|| folder.join(name))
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

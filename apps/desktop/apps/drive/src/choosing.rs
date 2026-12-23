//! Which files are chosen, and how the keyboard moves through them: a click, one more with the main modifier, a
//! range with Shift, and the arrows, as in the computer's own file manager.

use crate::{Drive, file::File, listing::Listing, place::Place};
use gpui::{Context, KeyDownEvent, Modifiers, ScrollStrategy, Window};
use std::collections::HashSet;

#[derive(Clone, Debug, Default)]
pub struct Choice {
    ids: HashSet<String>,
    /// Where a range begins.
    from: Option<String>,
    /// Where the keyboard is.
    pub at: Option<String>,
}

impl Choice {
    pub fn has(&self, id: &str) -> bool {
        self.ids.contains(id)
    }
    pub fn count(&self) -> usize {
        self.ids.len()
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn only(&mut self, id: &str) {
        self.ids = [id.to_owned()].into();
        self.from = Some(id.to_owned());
        self.at = Some(id.to_owned());
    }
    pub fn all(&mut self, listing: &Listing) {
        self.ids = listing.files().map(|file| file.id.clone()).collect();
    }
    fn toggle(&mut self, id: &str) {
        if !self.ids.remove(id) {
            self.ids.insert(id.to_owned());
        }
        self.from = Some(id.to_owned());
        self.at = Some(id.to_owned());
    }
    fn range(&mut self, id: &str, listing: &Listing) {
        let place = |id: &str| listing.files().position(|file| file.id == id);
        let from = self.from.as_deref().and_then(place).unwrap_or_default();
        let Some(to) = place(id) else {
            return;
        };
        self.ids = listing
            .files()
            .skip(from.min(to))
            .take(from.abs_diff(to) + 1)
            .map(|file| file.id.clone())
            .collect();
        self.at = Some(id.to_owned());
    }
    /// Forgets what is no longer shown.
    pub fn keep(&mut self, listing: &Listing) {
        let shown: HashSet<&str> = listing.files().map(|file| file.id.as_str()).collect();
        self.ids.retain(|id| shown.contains(id.as_str()));
        for kept in [&mut self.from, &mut self.at] {
            if kept.as_deref().is_some_and(|id| !shown.contains(id)) {
                *kept = None;
            }
        }
    }
}

impl Drive {
    /// The chosen files, in the order they are shown.
    pub fn chosen(&self) -> Vec<File> {
        self.listing
            .files()
            .filter(|file| self.choice.has(&file.id))
            .cloned()
            .collect()
    }

    pub fn click(
        &mut self,
        file: &File,
        keys: Modifiers,
        times: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        if times > 1 {
            return self.open_file(file, window, cx);
        }
        if keys.shift {
            self.choice.range(&file.id, &self.listing);
        } else if keys.secondary(cx) {
            self.choice.toggle(&file.id);
        } else {
            self.choice.only(&file.id);
        }
        cx.notify();
    }

    /// A menu is about the file under the pointer, or about all that are chosen where that is one of them.
    pub fn point_at(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.choice.has(id) {
            self.choice.only(id);
            cx.notify();
        }
    }

    pub fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // A field inside, such as the search, keeps its keys.
        if !self.focus.is_focused(window) {
            return;
        }
        let keys = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let columns = self.rows.columns as isize;
        match key {
            "down" => self.step(columns, keys.shift, cx),
            "up" => self.step(-columns, keys.shift, cx),
            "right" if self.grid => self.step(1, keys.shift, cx),
            "left" if self.grid => self.step(-1, keys.shift, cx),
            "home" => self.step(isize::MIN, keys.shift, cx),
            "end" => self.step(isize::MAX, keys.shift, cx),
            "space" => {
                if let Some(at) = self.choice.at.clone() {
                    self.choice.toggle(&at);
                }
            }
            "a" if keys.secondary(cx) => self.choice.all(&self.listing),
            "/" => {
                let finder = self.finder.clone();
                finder.update(cx, |finder, cx| finder.focus(window, cx));
            }
            "escape" => self.choice.clear(),
            "enter" => {
                let Some(file) = self.choice.at.as_deref().and_then(|id| self.get(id)) else {
                    return;
                };
                self.open_file(&file.clone(), window, cx);
            }
            "delete" | "backspace" => {
                let chosen = self.chosen();
                if self.place == Place::Trash {
                    self.ask_to_delete(chosen, window, cx);
                } else {
                    self.trash(chosen, window, cx);
                }
            }
            "f2" => {
                if let [file] = self.chosen().as_slice() {
                    self.rename(file, window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn step(&mut self, by: isize, range: bool, cx: &mut Context<Self>) {
        let shown: Vec<&str> = self.listing.files().map(|file| file.id.as_str()).collect();
        if shown.is_empty() {
            return;
        }
        let at = self
            .choice
            .at
            .as_deref()
            .and_then(|at| shown.iter().position(|id| *id == at));
        let last = shown.len() - 1;
        let next = match at {
            None if by < 0 => last,
            None => 0,
            Some(at) => at.saturating_add_signed(by).min(last),
        };
        let next = shown[next].to_owned();
        if range {
            self.choice.range(&next, &self.listing);
        } else {
            self.choice.only(&next);
        }
        if let Some(row) = self.rows.of(&next) {
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog::tests::file, listing::Group};

    #[test]
    fn a_range_goes_from_the_last_click_to_the_next() {
        let files = ["a", "b", "c", "d"].map(|id| file(id, "doc", None)).into();
        let listing = Listing {
            groups: vec![Group { title: None, files }],
            more: false,
        };
        let mut choice = Choice::default();
        choice.only("c");
        choice.range("a", &listing);
        assert!(choice.count() == 3 && !choice.has("d"));
        choice.range("d", &listing);
        assert!(choice.count() == 2 && choice.has("c") && choice.has("d"));
        choice.toggle("d");
        assert!(choice.count() == 1);
        choice.keep(&Listing::default());
        assert!(choice.count() == 0 && choice.at.is_none());
    }
}

//! The messages of a list, read page by page as they come into view, from one mailbox or from several together.

use crate::known::Listed;
use ows_api::mail::MessageSearchOutput;
use std::collections::{BTreeMap, BTreeSet};

/// How many messages one call answers.
pub const PAGE: usize = 50;

/// A message, by its mailbox and its id there.
pub type Key = (String, String);

/// What is read of one mailbox.
#[derive(Default)]
pub struct Part {
    pub mailbox: String,
    pub total: usize,
    /// Whether the server has said how many there are.
    pub known: bool,
    pages: BTreeMap<usize, Vec<Listed>>,
    /// The pages that are asked for or here since the list was last found out of date.
    fresh: BTreeSet<usize>,
}

impl Part {
    fn at(&self, at: usize) -> Option<&Listed> {
        self.pages.get(&(at / PAGE))?.get(at % PAGE)
    }
    /// How many are here from the start on, without a gap.
    fn read(&self) -> usize {
        let mut read = 0;
        while let Some(page) = self.pages.get(&(read / PAGE)) {
            read += page.len();
            if page.len() < PAGE {
                break;
            }
        }
        read
    }
}

#[derive(Default)]
pub struct Pages {
    pub parts: Vec<Part>,
    /// For several mailboxes: the messages that are here in the order of their time, by part and place.
    merged: Vec<(usize, usize)>,
}

impl Pages {
    pub fn of(mailboxes: impl IntoIterator<Item = String>) -> Self {
        let parts = mailboxes.into_iter().map(|mailbox| Part {
            mailbox,
            ..Default::default()
        });
        Self {
            parts: parts.collect(),
            merged: vec![],
        }
    }
    fn is_merged(&self) -> bool {
        self.parts.len() > 1
    }

    /// How many rows the list has. Those of one mailbox that are not here yet have a place already.
    pub fn len(&self) -> usize {
        if self.is_merged() {
            self.merged.len()
        } else {
            self.parts.first().map_or(0, |part| part.total)
        }
    }
    pub fn total(&self) -> usize {
        self.parts.iter().map(|part| part.total).sum()
    }
    pub fn is_known(&self) -> bool {
        self.parts.iter().all(|part| part.known)
    }

    pub fn get(&self, at: usize) -> Option<(&str, &Listed)> {
        let (part, at) = if self.is_merged() {
            *self.merged.get(at)?
        } else {
            (0, at)
        };
        let part = self.parts.get(part)?;
        Some((&part.mailbox, part.at(at)?))
    }
    pub fn key(&self, at: usize) -> Option<Key> {
        let (mailbox, message) = self.get(at)?;
        Some((mailbox.to_owned(), message.id.clone()))
    }
    pub fn place(&self, key: &Key) -> Option<usize> {
        (0..self.len()).find(|at| {
            self.get(*at)
                .is_some_and(|(mailbox, message)| mailbox == key.0 && message.id == key.1)
        })
    }
    /// Every message that is here.
    pub fn here(&self) -> impl Iterator<Item = (&str, &Listed)> {
        self.parts.iter().flat_map(|part| {
            part.pages
                .values()
                .flatten()
                .map(|message| (part.mailbox.as_str(), message))
        })
    }
    pub fn change(&mut self, keys: &[Key], change: impl Fn(&mut Listed)) {
        for part in &mut self.parts {
            for message in part.pages.values_mut().flatten() {
                if keys
                    .iter()
                    .any(|(mailbox, id)| *mailbox == part.mailbox && *id == message.id)
                {
                    change(message);
                }
            }
        }
    }

    /// Takes messages out at once, before the server has read the list again.
    pub fn remove(&mut self, keys: &[Key]) {
        for part in &mut self.parts {
            let gone = |message: &Listed| {
                keys.iter()
                    .any(|(mailbox, id)| *mailbox == part.mailbox && *id == message.id)
            };
            let mut kept: Vec<Listed> = vec![];
            let read = part.read();
            let first: Vec<usize> = part
                .pages
                .keys()
                .copied()
                .filter(|page| page * PAGE < read)
                .collect();
            for page in first {
                kept.extend(part.pages.remove(&page).unwrap_or_default());
            }
            let before = kept.len();
            kept.retain(|message| !gone(message));
            part.total = part.total.saturating_sub(before - kept.len());
            for (page, messages) in kept.chunks(PAGE).enumerate() {
                part.pages.insert(page, messages.to_vec());
            }
        }
        self.merge();
    }

    /// The pages to ask for so that the rows of `seen` are here: a part, and a page of it. Each is answered once.
    pub fn wanted(&mut self, seen: std::ops::Range<usize>) -> Vec<(usize, usize)> {
        let mut out = vec![];
        if self.is_merged() {
            let near = seen.end + 20 >= self.merged.len();
            for (at, part) in self.parts.iter_mut().enumerate() {
                let next = part.read() / PAGE;
                let first = !part.fresh.contains(&0);
                let more = near && part.known && part.read() < part.total;
                if first && part.fresh.insert(0) {
                    out.push((at, 0));
                }
                if more && part.fresh.insert(next) {
                    out.push((at, next));
                }
            }
            return out;
        }
        if let Some(part) = self.parts.first_mut() {
            let last = seen.end.saturating_sub(1).max(seen.start) / PAGE;
            for page in seen.start / PAGE..=last {
                if (page == 0 || page * PAGE < part.total) && part.fresh.insert(page) {
                    out.push((0, page));
                }
            }
        }
        out
    }
    /// What is here may be out of date: it stays until it is read again.
    pub fn age(&mut self) {
        for part in &mut self.parts {
            part.fresh.clear();
        }
    }
    /// A page could not be read: it is asked for again when it is next in view.
    pub fn missed(&mut self, part: usize, page: usize) {
        if let Some(part) = self.parts.get_mut(part) {
            part.fresh.remove(&page);
        }
    }

    pub fn take(&mut self, part: usize, page: usize, answer: MessageSearchOutput) {
        let Some(part) = self.parts.get_mut(part) else {
            return;
        };
        part.known = true;
        part.total = usize::try_from(answer.total).unwrap_or(0);
        part.pages.insert(page, answer.messages);
        let total = part.total;
        part.pages
            .retain(|page, _| *page == 0 || page * PAGE < total);
        self.merge();
    }

    /// Puts several mailboxes in one order. What is older than the oldest that is here of a mailbox with more to read
    /// waits, or it would stand before messages that come later.
    fn merge(&mut self) {
        if !self.is_merged() {
            return;
        }
        let until = self
            .parts
            .iter()
            .filter(|part| part.read() < part.total)
            .map(|part| {
                let last = part.read().checked_sub(1).and_then(|last| part.at(last));
                last.map_or(i64::MIN, |message| message.received_at)
            });
        let until = until.max().unwrap_or(i64::MIN);
        let mut all: Vec<(i64, usize, usize)> = vec![];
        for (number, part) in self.parts.iter().enumerate() {
            let here =
                (0..part.read()).filter_map(|at| Some((part.at(at)?.received_at, number, at)));
            all.extend(here.filter(|(at, ..)| *at >= until));
        }
        all.sort_by_key(|(at, part, place)| (std::cmp::Reverse(*at), *part, *place));
        self.merged = all.into_iter().map(|(_, part, at)| (part, at)).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(times: impl Iterator<Item = i64>, total: i64) -> MessageSearchOutput {
        MessageSearchOutput {
            messages: times
                .map(|at| Listed {
                    id: at.to_string(),
                    received_at: at,
                    ..Default::default()
                })
                .collect(),
            total,
            ..Default::default()
        }
    }

    #[test]
    fn rows_are_asked_for_when_they_are_seen() {
        let mut pages = Pages::of(["a".to_owned()]);
        assert_eq!(pages.wanted(0..0), [(0, 0)]);
        assert_eq!(pages.wanted(0..0), []);
        pages.take(0, 0, answer((0..50).map(|at| 1000 - at), 924));
        assert_eq!(pages.len(), 924);
        assert_eq!(pages.wanted(40..60), [(0, 1)]);
        assert_eq!(pages.wanted(500..520), [(0, 10)]);
        assert!(pages.get(500).is_none());
        pages.age();
        assert_eq!(pages.wanted(0..20), [(0, 0)]);
        assert!(pages.get(3).is_some());
    }

    #[test]
    fn a_message_leaves_and_the_rest_moves_up() {
        let mut pages = Pages::of(["a".to_owned()]);
        pages.take(0, 0, answer((0..50).map(|at| 1000 - at), 80));
        pages.take(0, 1, answer((50..80).map(|at| 1000 - at), 80));
        pages.remove(&[("a".into(), "1000".into())]);
        assert_eq!(pages.len(), 79);
        assert_eq!(pages.key(0).unwrap().1, "999");
        assert_eq!(pages.key(78).unwrap().1, "921");
    }

    #[test]
    fn several_mailboxes_stand_in_one_order() {
        let mut pages = Pages::of(["a".to_owned(), "b".to_owned()]);
        assert_eq!(pages.wanted(0..0), [(0, 0), (1, 0)]);
        pages.take(0, 0, answer((0..50).map(|at| 1000 - at), 60));
        pages.take(1, 0, answer([990, 500, 10].into_iter(), 3));
        // The ten of the first that are not here yet may be newer than 500.
        assert_eq!(pages.len(), 51);
        assert_eq!(pages.get(11).unwrap().0, "b");
        assert_eq!(pages.wanted(40..51), [(0, 1)]);
        pages.take(0, 1, answer((50..60).map(|at| 1000 - at), 60));
        assert_eq!(pages.len(), 63);
        assert_eq!(pages.key(62).unwrap(), ("b".into(), "10".into()));
    }
}

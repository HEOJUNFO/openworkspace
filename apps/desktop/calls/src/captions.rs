//! The captions a person reads in a call: the last few lines, a later text of a piece in the place of the earlier one
//! until one is final, and a line that was final a while ago gone. Nothing is kept once captions are off.

use crate::contract::Caption;
use std::time::Duration;

const LINES: usize = 3;
/// How long a final line stays once nothing newer came.
pub const LINGERS: Duration = Duration::from_secs(8);

#[derive(Clone, Debug, Default)]
pub struct Captions {
    /// The oldest first, each with when it last changed.
    lines: Vec<(Caption, Duration)>,
}
impl Captions {
    pub fn lines(&self) -> impl Iterator<Item = &Caption> {
        self.lines.iter().map(|(caption, _)| caption)
    }

    /// Takes a caption as the server sent it. Answers whether something else is shown now.
    pub fn add(&mut self, caption: Caption, now: Duration) -> bool {
        let known = self.lines.iter_mut().find(|(it, _)| it.id == caption.id);
        match known {
            // What was not final arrives late, or nothing changed.
            Some((it, _)) if (it.whole && !caption.whole) || *it == caption => return false,
            Some(line) => *line = (caption, now),
            None => self.lines.push((caption, now)),
        }
        let more = self.lines.len().saturating_sub(LINES);
        self.lines.drain(..more);
        true
    }

    /// Lets the lines go that lingered long enough.
    pub fn expire(&mut self, now: Duration) -> bool {
        let before = self.lines.len();
        self.lines
            .retain(|(caption, at)| !caption.whole || now.saturating_sub(*at) < LINGERS);
        self.lines.len() != before
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caption(id: &str, text: &str, whole: bool) -> Caption {
        Caption {
            id: id.into(),
            text: text.into(),
            whole,
            ..Caption::default()
        }
    }

    #[test]
    fn a_later_text_replaces_until_one_is_final() {
        let mut captions = Captions::default();
        let texts = |captions: &Captions| {
            let all = captions.lines().map(|it| it.text.clone());
            all.collect::<Vec<_>>()
        };
        let second = Duration::from_secs(1);
        assert!(captions.add(caption("1", "We", false), second));
        assert!(!captions.add(caption("1", "We", false), second));
        assert!(captions.add(caption("1", "We begin.", true), second));
        assert!(!captions.add(caption("1", "We beg", false), second));
        captions.add(caption("2", "Yes", false), second);
        assert_eq!(texts(&captions), ["We begin.", "Yes"]);
        captions.add(caption("3", "First", true), second * 2);
        captions.add(caption("4", "Then", true), second * 2);
        assert_eq!(texts(&captions), ["Yes", "First", "Then"]);
        assert!(!captions.expire(second * 9));
        // The one that was never finished stays until others take its place.
        assert!(captions.expire(second * 10));
        assert_eq!(texts(&captions), ["Yes"]);
    }
}

//! Text that names its sources by numbers, `[2]`: each number is a link to its source.

use crate::{markdown::markdown, open_link, passage::Passage, workspace::open};
use gpui::{App, ElementId, Window};
use gpui_component::text::TextView;
use serde::Deserialize;
use std::collections::BTreeSet;

/// The address a number in the text gets. It leads nowhere outside this client.
const CITED: &str = "cited:";

/// Markdown whose numbers of sources are links. `show` is told which one was clicked.
pub fn cited(
    id: impl Into<ElementId>,
    text: &str,
    show: impl Fn(usize, &mut Window, &mut App) + Send + Sync + 'static,
    cx: &App,
) -> TextView {
    let text = each_number(text, |number| format!("[\\[{number}\\]]({CITED}{number})"));
    markdown(id, text, cx).on_link_click(move |link, _, window, cx| {
        match link
            .strip_prefix(CITED)
            .and_then(|number| number.parse().ok())
        {
            Some(number) => show(number, window, cx),
            None => open_link(link, window, cx),
        }
    })
}

/// What a model answered from passages of the workspace, and the passages it used.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Answered {
    pub found: bool,
    pub answer: String,
    pub sources: Vec<Passage>,
    /// Sources that say otherwise were added behind those the model used.
    in_conflict: bool,
}
impl Answered {
    /// The answer as Markdown, whose numbers open the sources that are listed under it.
    pub fn draw(&self, id: impl Into<ElementId>, cx: &App) -> TextView {
        let counted = (!self.in_conflict)
            .then(|| counted(&self.answer, self.sources.len()))
            .flatten();
        let Some(text) = counted else {
            return markdown(id, self.answer.clone(), cx);
        };
        let routes: Vec<_> = self.sources.iter().map(Passage::route).collect();
        let show = move |number: usize, window: &mut Window, cx: &mut App| {
            if let Some(Some(route)) = routes.get(number.wrapping_sub(1)) {
                open(route.clone(), window, cx);
            }
        };
        cited(id, &text, show, cx)
    }
}

/// The text with its sources counted from one, as they are listed. A model counts all the passages it was given, and
/// the server lists only those it used, in the same order: the smallest number is the first of the list. None where the
/// text names more or fewer than are listed, since a number could then lead to a source it does not mean.
fn counted(text: &str, sources: usize) -> Option<String> {
    let mut numbers = BTreeSet::new();
    each_number(text, |number| {
        numbers.insert(number);
        String::new()
    });
    (numbers.len() == sources).then(|| {
        each_number(text, |number| {
            format!("[{}]", numbers.range(..=number).count())
        })
    })
}

/// Writes something else for each number of a source. What stands in code, and what is a link already, stays.
fn each_number(text: &str, mut write: impl FnMut(usize) -> String) -> String {
    let (mut out, mut rest, mut in_code) = (String::new(), text, false);
    while let Some(at) = rest.find(['[', '`']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with('`') {
            in_code = !in_code;
            out.push('`');
            rest = &rest[1..];
            continue;
        }
        let number = rest[1..].split(']').next().unwrap_or_default();
        let after = rest.get(number.len() + 2..).unwrap_or_default();
        let is_number =
            (1..=3).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit());
        match number.parse() {
            Ok(number)
                if is_number
                    && !in_code
                    && rest[1..].contains(']')
                    && !after.starts_with(['(', ':']) =>
            {
                out.push_str(&write(number));
                rest = after;
            }
            _ => {
                out.push('[');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(text: &str) -> String {
        each_number(text, |number| format!("<{number}>"))
    }

    #[test]
    fn numbers_of_sources_are_found() {
        assert_eq!(marked("At nine **[1]**[23]."), "At nine **<1>**<23>.");
    }

    #[test]
    fn other_brackets_stay() {
        for text in [
            "[a](https://example.org) [x] [ ] [2024] [1](b) [1]: c",
            "`row[1]` stays",
            "open [",
            "[12",
        ] {
            assert_eq!(marked(text), text);
        }
    }

    #[test]
    fn sources_are_counted_as_they_are_listed() {
        assert_eq!(
            counted("Nine [5], or ten [2][5].", 2),
            Some("Nine [2], or ten [1][2].".into())
        );
        assert_eq!(counted("Nine.", 0), Some("Nine.".into()));
        assert_eq!(counted("Nine [5].", 2), None, "one of the two is not named");
        assert_eq!(
            counted("Nine [2][5].", 1),
            None,
            "one of the two is not listed"
        );
    }
}

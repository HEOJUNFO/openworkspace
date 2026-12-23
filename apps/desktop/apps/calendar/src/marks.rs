//! A description with marks: `**bold**`, `_italic_`, `__underlined__`, `[a link](https://…)`, `- ` and `1. ` before the
//! lines of a list, and `@Name` for a guest. The page keeps the same as lines of runs; here they are written and read
//! as text.

use ows_api::calendar::event_create::{DescriptionLine as Line, Run};
use serde::{Serialize, de::DeserializeOwned};

/// One kind of line or run as another: the server describes each capability's own, and they say the same.
pub fn alike<A: Serialize, B: DeserializeOwned + Default>(one: &A) -> B {
    serde_json::to_value(one)
        .and_then(serde_json::from_value)
        .unwrap_or_default()
}

/// The addresses a link may lead to.
pub fn is_link(address: &str) -> bool {
    ["https://", "http://", "mailto:", "tel:"]
        .iter()
        .any(|scheme| address.len() > scheme.len() && address.starts_with(scheme))
}

/// A text cut where a web address that was only typed begins and ends: each piece, and whether it is one.
pub fn addresses(text: &str) -> Vec<(&str, bool)> {
    let mut pieces = vec![];
    let mut rest = text;
    loop {
        let begins = ["https://", "http://"];
        let at = begins.iter().filter_map(|begin| rest.find(begin)).min();
        let Some(at) = at else { break };
        let (before, from) = rest.split_at(at);
        let ends = from
            .find(|sign: char| sign.is_whitespace() || "<>\"".contains(sign) || !sign.is_ascii());
        // What closes a sentence is no part of the address.
        let address = from[..ends.unwrap_or(from.len())]
            .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '\'']);
        pieces.extend((!before.is_empty()).then_some((before, false)));
        pieces.push((address, is_link(address)));
        rest = &from[address.len()..];
    }
    pieces.extend((!rest.is_empty()).then_some((rest, false)));
    pieces
}

/// Reads marked text. `people` are the names that may stand after `@`, with their ids.
pub fn read(text: &str, people: &[(String, String)]) -> Vec<Line> {
    text.lines().map(|line| read_line(line, people)).collect()
}

fn read_line(line: &str, people: &[(String, String)]) -> Line {
    let numbered = line.split_once(". ").filter(|(number, _)| {
        !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
    });
    let (list, rest) = if let Some(rest) = line.strip_prefix("- ") {
        (Some("bullet".to_owned()), rest)
    } else if let Some((_, rest)) = numbered {
        (Some("ordered".to_owned()), rest)
    } else {
        (None, line)
    };
    let mut runs = vec![];
    read_runs(rest, &Run::default(), people, &mut runs);
    Line { list, runs }
}

fn read_runs(text: &str, marks: &Run, people: &[(String, String)], runs: &mut Vec<Run>) {
    let mut plain = String::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if let Some((inside, marked, long)) = marked(rest, plain.chars().last(), marks, people) {
            flush(&mut plain, marks, runs);
            match inside {
                Some(inside) => read_runs(inside, &marked, people, runs),
                None => runs.push(marked),
            }
            at += long;
            continue;
        }
        let letter = rest.chars().next().unwrap_or_default();
        plain.push(letter);
        at += letter.len_utf8();
    }
    flush(&mut plain, marks, runs);
}

fn flush(plain: &mut String, marks: &Run, runs: &mut Vec<Run>) {
    if !plain.is_empty() {
        runs.push(Run {
            text: std::mem::take(plain),
            ..marks.clone()
        });
    }
}

/// What a mark at the beginning of `rest` encloses, how it is marked, and how long all of it is.
fn marked<'a>(
    rest: &'a str,
    before: Option<char>,
    marks: &Run,
    people: &[(String, String)],
) -> Option<(Option<&'a str>, Run, usize)> {
    let between = |sign: &str| {
        let inside = rest.strip_prefix(sign)?;
        let end = inside.find(sign).filter(|end| *end > 0)?;
        let inside = &inside[..end];
        let open = !inside.starts_with(' ') && !inside.ends_with(' ');
        open.then_some((inside, end + 2 * sign.len()))
    };
    let on = Some(true);
    if let Some((inside, long)) = between("**") {
        let bold = Run {
            bold: on,
            ..marks.clone()
        };
        return Some((Some(inside), bold, long));
    }
    if let Some((inside, long)) = between("__") {
        let underline = Run {
            underline: on,
            ..marks.clone()
        };
        return Some((Some(inside), underline, long));
    }
    // An underscore within a word is a letter like others.
    let free = before.is_none_or(|before| !before.is_alphanumeric() && before != '_');
    if free && let Some((inside, long)) = between("_") {
        let after = rest[long..].chars().next();
        if after.is_none_or(|after| !after.is_alphanumeric()) {
            let italic = Run {
                italic: on,
                ..marks.clone()
            };
            return Some((Some(inside), italic, long));
        }
    }
    if let Some(label) = rest.strip_prefix('[')
        && let Some((label, address)) = label.split_once("](")
        && let Some((address, _)) = address.split_once(')')
        && !label.is_empty()
        && !label.contains('[')
        && is_link(address)
    {
        let link = Run {
            href: Some(address.to_owned()),
            ..marks.clone()
        };
        return Some((Some(label), link, label.len() + address.len() + 4));
    }
    let name = rest.strip_prefix('@').filter(|_| free)?;
    let (name, id) = people
        .iter()
        .filter(|(known, _)| name.starts_with(known.as_str()))
        .max_by_key(|(known, _)| known.len())?;
    let person = Run {
        text: format!("@{name}"),
        person: Some(id.clone()),
        ..Default::default()
    };
    Some((None, person, name.len() + 1))
}

/// Writes lines as marked text, the way back from [`read`].
pub fn write(lines: &[Line]) -> String {
    let mut number = 0;
    let lines: Vec<_> = lines
        .iter()
        .map(|line| {
            let runs = write_runs(&line.runs);
            match line.list.as_deref() {
                Some("ordered") => {
                    number += 1;
                    format!("{number}. {runs}")
                }
                Some(_) => {
                    number = 0;
                    format!("- {runs}")
                }
                None => {
                    number = 0;
                    runs
                }
            }
        })
        .collect();
    lines.join("\n")
}
/// Writes what stands on one line. A mark goes on over all the words it is on, since a word that ends with a space
/// cannot be marked by itself.
fn write_runs(runs: &[Run]) -> String {
    let mut text = String::new();
    for linked in runs.chunk_by(|one, next| one.href == next.href) {
        let mut inside = String::new();
        let mut open: Vec<&str> = vec![];
        for run in linked {
            let bare = run.person.is_some();
            let wanted: Vec<_> = [(run.underline, "__"), (run.bold, "**"), (run.italic, "_")]
                .into_iter()
                .filter_map(|(on, sign)| (on == Some(true) && !bare).then_some(sign))
                .collect();
            let kept = open
                .iter()
                .zip(&wanted)
                .take_while(|(one, next)| one == next);
            let kept = kept.count();
            turn(&mut inside, &mut open, kept);
            let words = run.text.trim_start_matches(' ');
            inside.push_str(&run.text[..run.text.len() - words.len()]);
            if !words.is_empty() {
                for sign in &wanted[kept..] {
                    inside.push_str(sign);
                    open.push(sign);
                }
            }
            inside.push_str(words);
        }
        turn(&mut inside, &mut open, 0);
        match &linked[0].href {
            Some(address) => text.push_str(&format!("[{inside}]({address})")),
            None => text.push_str(&inside),
        }
    }
    text
}
/// Ends all marks but the first `kept`, before the spaces the text ends with.
fn turn(text: &mut String, open: &mut Vec<&str>, kept: usize) {
    if open.len() == kept {
        return;
    }
    let spaces = text.len() - text.trim_end_matches(' ').len();
    text.truncate(text.len() - spaces);
    for sign in open.drain(kept..).rev() {
        text.push_str(sign);
    }
    text.push_str(&" ".repeat(spaces));
}

/// Without any mark, for who reads plain text.
pub fn plain(lines: &[Line]) -> String {
    let lines: Vec<String> = lines
        .iter()
        .map(|line| line.runs.iter().map(|run| run.text.as_str()).collect())
        .collect();
    lines.join("\n").trim().to_owned()
}
/// Whether there is anything plain text cannot say.
pub fn has_marks(lines: &[Line]) -> bool {
    lines.iter().any(|line| {
        line.list.is_some()
            || line.runs.iter().any(|run| {
                Run {
                    text: String::new(),
                    ..run.clone()
                } != Run::default()
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_read_and_written_back() {
        let people = [
            ("Elena".to_owned(), "one".to_owned()),
            ("Elena Vance".to_owned(), "two".to_owned()),
        ];
        let text = "Bring **the _new_ plan**, see [the site](https://example.com/a_b)\n- first\n- second\n1. ask @Elena Vance\n\nsnake_case_name and 2 ** 3";
        let lines = read(text, &people);
        assert_eq!(write(&lines), text);
        assert_eq!(lines[0].runs[2].bold, Some(true));
        assert_eq!(lines[0].runs[2].italic, Some(true));
        assert_eq!(
            lines[0].runs[5].href.as_deref(),
            Some("https://example.com/a_b")
        );
        assert_eq!(lines[1].list.as_deref(), Some("bullet"));
        assert_eq!(lines[3].runs[1].person.as_deref(), Some("two"));
        assert_eq!(lines[5].runs.len(), 1);
        assert!(has_marks(&lines));
        assert!(!has_marks(&read("Only words, and_more", &people)));
        assert!(plain(&lines).starts_with("Bring the new plan, see the site\nfirst"));
    }

    #[test]
    fn a_link_leads_to_the_web_alone() {
        assert!(is_link("https://example.com"));
        assert!(!is_link("javascript:alert(1)"));
        assert_eq!(read("[x](file:///etc)", &[])[0].runs.len(), 1);
    }

    #[test]
    fn a_typed_address_leads_somewhere_too() {
        let cut = |text| super::addresses(text);
        assert_eq!(cut("Bring paper."), [("Bring paper.", false)]);
        assert_eq!(
            cut("See https://example.com/plan. Then http://example.org"),
            [
                ("See ", false),
                ("https://example.com/plan", true),
                (". Then ", false),
                ("http://example.org", true),
            ]
        );
        assert_eq!(
            cut("(https://)"),
            [("(", false), ("https://", false), (")", false)]
        );
        assert!(cut("").is_empty());
    }
}

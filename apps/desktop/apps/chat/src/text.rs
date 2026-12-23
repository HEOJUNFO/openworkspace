//! The text of a message as it is written, read into what is drawn: `modules/chat/contracts/text.ts` in Rust, so that
//! a message looks the same here and on the page. Everything the format does not know stays as it was typed.

use std::{collections::BTreeMap, ops::Range};

/// The most a message may hold, in UTF-16 units as the server counts them.
pub const LIMIT: usize = 4096;
pub const EVERYONE: &str = "@all";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Black,
    Red,
    Blue,
    Green,
    Yellow,
    Grey,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
    Strike,
    Underline,
    Code,
    Color(Color),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Inline {
    Text(String),
    Marked(Mark, Vec<Inline>),
    Code(String),
    Link {
        href: String,
        text: String,
    },
    Mention {
        kind: String,
        id: String,
        text: String,
    },
    Everyone,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Paragraph(Vec<Inline>),
    Quote(Vec<Inline>),
    Code(String),
    List {
        ordered: bool,
        items: Vec<Vec<Inline>>,
    },
}

/// Someone or something named in the text. `place` counts bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub place: Range<usize>,
    pub kind: String,
    pub id: String,
}

/// The byte a UTF-16 offset of the server stands for. One that falls into a letter, or behind the end, has none.
pub fn byte_at(text: &str, units: usize) -> Option<usize> {
    let mut seen = 0;
    for (at, letter) in text.char_indices() {
        if seen == units {
            return Some(at);
        }
        seen += letter.len_utf16();
    }
    (seen == units).then_some(text.len())
}
/// How long a text is as the server counts it.
pub fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Marks written as tags, for where the short ones cannot stand: inside a word.
const TAGS: [(&str, &str, Mark); 11] = [
    ("[u]", "[/u]", Mark::Underline),
    ("[b]", "[/b]", Mark::Bold),
    ("[i]", "[/i]", Mark::Italic),
    ("[s]", "[/s]", Mark::Strike),
    ("[code]", "[/code]", Mark::Code),
    ("[color=black]", "[/color]", Mark::Color(Color::Black)),
    ("[color=red]", "[/color]", Mark::Color(Color::Red)),
    ("[color=blue]", "[/color]", Mark::Color(Color::Blue)),
    ("[color=green]", "[/color]", Mark::Color(Color::Green)),
    ("[color=yellow]", "[/color]", Mark::Color(Color::Yellow)),
    ("[color=grey]", "[/color]", Mark::Color(Color::Grey)),
];
fn short(letter: char) -> Option<Mark> {
    Some(match letter {
        '*' => Mark::Bold,
        '_' => Mark::Italic,
        '~' => Mark::Strike,
        '`' => Mark::Code,
        _ => return None,
    })
}

/// A mark opens at the beginning of a word and closes at the end of one: `2*3*4` is no bold three.
fn opens_after(letter: Option<char>) -> bool {
    letter.is_none_or(|letter| letter.is_whitespace() || "([{\"'".contains(letter))
}
fn closes_before(letter: Option<char>) -> bool {
    letter.is_none_or(|letter| letter.is_whitespace() || ".,;:!?)]}\"'".contains(letter))
}
fn before(text: &str, at: usize) -> Option<char> {
    text[..at].chars().next_back()
}
fn after(text: &str, at: usize) -> Option<char> {
    text[at..].chars().next()
}
fn has_tag(text: &str, at: usize, tag: &str) -> bool {
    let escapes = text[..at].bytes().rev().take_while(|byte| *byte == b'\\');
    text[at..].starts_with(tag) && escapes.count() % 2 == 0
}

struct Piece {
    end: usize,
    node: Inline,
    /// A link with a name of its own, which is one thing: a mark never closes inside it.
    whole: bool,
}

/// The addresses in a text, with the place of each. What ends a sentence is not part of one.
pub fn addresses(text: &str) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = vec![];
    let mut from = 0;
    while let Some(at) = text[from..].find("http").map(|at| at + from) {
        from = at + 4;
        let scheme = ["https://", "http://"]
            .into_iter()
            .find(|scheme| text[at..].starts_with(scheme));
        let inside =
            before(text, at).is_some_and(|letter| letter.is_alphanumeric() || letter == '_');
        let (Some(scheme), false) = (scheme, inside) else {
            continue;
        };
        let rest = &text[at + scheme.len()..];
        let end = rest
            .find(|letter: char| letter.is_whitespace() || "<>\"'`".contains(letter))
            .unwrap_or(rest.len());
        let host = rest[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}']);
        if host.chars().count() >= 2 {
            let end = at + scheme.len() + host.len();
            out.push(at..end);
            from = end;
        }
    }
    out
}

/// `[label](https://…)`: its place, its label and its address.
fn named_links(text: &str) -> Vec<(Range<usize>, &str, &str)> {
    let mut out = vec![];
    let mut from = 0;
    while let Some(at) = text[from..].find("](").map(|at| at + from) {
        from = at + 2;
        let Some(open) = text[..at].rfind(['[', ']', '\n']) else {
            continue;
        };
        let (label, rest) = (&text[open + 1..at], &text[at + 2..]);
        if !text[open..].starts_with('[') || label.is_empty() {
            continue;
        }
        let end = rest
            .find(|letter: char| letter.is_whitespace() || "()<>\"`".contains(letter))
            .unwrap_or(rest.len());
        let href = &rest[..end];
        let web = ["http://", "https://"].iter().any(|scheme| {
            href.len() > scheme.len()
                && href.is_char_boundary(scheme.len())
                && href[..scheme.len()].eq_ignore_ascii_case(scheme)
        });
        if web && rest[end..].starts_with(')') {
            out.push((open..at + 2 + end + 1, label, href));
            from = at + 2 + end + 1;
        }
    }
    out
}

fn inline(text: &str, offset: usize, named: &[Named], everyone: bool) -> Vec<Inline> {
    let mut pieces: Vec<(usize, Piece)> = vec![];
    let mut piece = |place: Range<usize>, node: Inline, whole: bool| {
        let end = place.end;
        pieces.push((place.start, Piece { end, node, whole }));
    };
    for named in named {
        if named.place.start < offset || named.place.end > offset + text.len() {
            continue;
        }
        let place = named.place.start - offset..named.place.end - offset;
        if let Some(words) = text.get(place.clone()).filter(|words| !words.is_empty()) {
            let node = Inline::Mention {
                kind: named.kind.clone(),
                id: named.id.clone(),
                text: words.to_owned(),
            };
            piece(place, node, false);
        }
    }
    if everyone {
        for (at, _) in text.match_indices(EVERYONE) {
            piece(at..at + EVERYONE.len(), Inline::Everyone, false);
        }
    }
    for (place, label, href) in named_links(text) {
        let node = Inline::Link {
            href: href.to_owned(),
            text: label.to_owned(),
        };
        piece(place, node, true);
    }
    for place in addresses(text) {
        let href = text[place.clone()].to_owned();
        let node = Inline::Link {
            text: href.clone(),
            href,
        };
        piece(place, node, false);
    }
    pieces.sort_by_key(|(start, _)| *start);
    let mut kept = BTreeMap::new();
    let mut end = 0;
    for (start, piece) in pieces {
        if start >= end {
            end = piece.end;
            kept.insert(start, piece);
        }
    }
    marked(text, &kept, 0..text.len())
}

fn marked(text: &str, pieces: &BTreeMap<usize, Piece>, place: Range<usize>) -> Vec<Inline> {
    let Range { start, end } = place;
    let mut out = vec![];
    let mut plain = String::new();
    let mut at = start;
    while at < end {
        if let Some(piece) = pieces.get(&at) {
            flush(&mut plain, &mut out);
            if matches!(piece.node, Inline::Link { .. }) && !piece.whole && piece.end > end {
                let href = text[at..end].to_owned();
                out.push(Inline::Link {
                    text: href.clone(),
                    href,
                });
            } else {
                out.push(piece.node.clone());
            }
            at = piece.end;
            continue;
        }
        let Some(letter) = after(text, at) else { break };
        let tag = (letter == '[')
            .then(|| TAGS.iter().find(|(open, ..)| has_tag(text, at, open)))
            .flatten();
        let mark = tag.map(|(.., mark)| *mark).or_else(|| short(letter));
        let body = at + tag.map_or(letter.len_utf8(), |(open, ..)| open.len());
        let begins = tag.is_some() || at == start || opens_after(before(text, at));
        if let Some(mark) = mark
            && begins
            && body < end
            && after(text, body).is_some_and(|letter| !letter.is_whitespace())
            && let Some(close) = closing(text, pieces, body..end, letter, tag.map(|tag| tag.1))
        {
            flush(&mut plain, &mut out);
            out.push(match mark {
                Mark::Code => Inline::Code(text[body..close].to_owned()),
                mark => Inline::Marked(mark, marked(text, pieces, body..close)),
            });
            at = close + tag.map_or(letter.len_utf8(), |(_, close, _)| close.len());
            continue;
        }
        plain.push(letter);
        at += letter.len_utf8();
    }
    flush(&mut plain, &mut out);
    out
}
fn flush(plain: &mut String, out: &mut Vec<Inline>) {
    if !plain.is_empty() {
        out.push(Inline::Text(std::mem::take(plain)));
    }
}

/// Where the mark that opened before `body` closes.
fn closing(
    text: &str,
    pieces: &BTreeMap<usize, Piece>,
    body: Range<usize>,
    letter: char,
    tag: Option<&str>,
) -> Option<usize> {
    let end = body.end;
    let code = tag.is_none() && letter == '`' || tag == Some("[/code]");
    let mut at = body.start;
    while at < end {
        if let Some(piece) = pieces.get(&at)
            && !code
        {
            let stop = piece.end.min(end);
            if piece.whole {
                at = stop;
                continue;
            }
            // An address runs on until a space: the mark that ends it is its last letter, or the tag inside it.
            let link = matches!(piece.node, Inline::Link { .. });
            let inside = tag
                .filter(|_| link)
                .and_then(|tag| text[at..].find(tag).map(|found| found + at))
                .filter(|found| *found < stop);
            let last = before(text, stop).map_or(stop, |last| stop - last.len_utf8());
            at = inside.unwrap_or(last);
            if !link {
                at = stop;
                continue;
            }
        }
        let Some(here) = after(text, at) else { break };
        let closes = match tag {
            Some(tag) => at + tag.len() <= end && has_tag(text, at, tag),
            None => {
                let next = at + here.len_utf8();
                here == letter && (next == end || closes_before(after(text, next)))
            }
        };
        if closes
            && at > body.start
            && before(text, at).is_some_and(|letter| !letter.is_whitespace())
        {
            return Some(at);
        }
        at += here.len_utf8();
    }
    None
}

/// The number or dot a line of a list begins with: how long it is, and whether the list counts.
fn item(line: &str) -> Option<(usize, bool)> {
    let indent = line.len() - line.trim_start().len();
    let rest = &line[indent..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (sign, ordered) = if digits > 0 && rest[digits..].starts_with(['.', ')']) {
        (digits + 1, true)
    } else {
        let sign = rest
            .chars()
            .next()
            .filter(|sign| "-*\u{2022}".contains(*sign))?;
        (sign.len_utf8(), false)
    };
    let space = rest[sign..].len() - rest[sign..].trim_start().len();
    (space > 0).then_some((indent + sign + space, ordered))
}

pub fn blocks(text: &str, named: &[Named], everyone: bool) -> Vec<Block> {
    let mut out: Vec<Block> = vec![];
    let mut paragraph: Option<Range<usize>> = None;
    let read = |place: Range<usize>| inline(&text[place.clone()], place.start, named, everyone);
    let end_paragraph = |paragraph: &mut Option<Range<usize>>, out: &mut Vec<Block>| {
        if let Some(place) = paragraph.take() {
            out.push(Block::Paragraph(read(place)));
        }
    };
    let mut offset = 0;
    let mut lines = text.split('\n').peekable();
    let mut in_list = false;
    while let Some(line) = lines.next() {
        let start = offset;
        offset += line.len() + 1;
        if line.trim() == "```" {
            end_paragraph(&mut paragraph, &mut out);
            in_list = false;
            let mut body = vec![];
            for line in lines.by_ref() {
                offset += line.len() + 1;
                if line.trim() == "```" {
                    break;
                }
                body.push(line);
            }
            out.push(Block::Code(body.join("\n")));
        } else if let Some(rest) = line.strip_prefix('>') {
            end_paragraph(&mut paragraph, &mut out);
            in_list = false;
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            let place = start + line.len() - rest.len()..start + line.len();
            out.push(Block::Quote(read(place)));
        } else if let Some((sign, ordered)) = item(line) {
            end_paragraph(&mut paragraph, &mut out);
            let words = read(start + sign..start + line.len());
            match out.last_mut() {
                Some(Block::List {
                    ordered: same,
                    items,
                }) if in_list && *same == ordered => {
                    items.push(words);
                }
                _ => out.push(Block::List {
                    ordered,
                    items: vec![words],
                }),
            }
            in_list = true;
        } else {
            in_list = false;
            let end = start + line.len();
            match &mut paragraph {
                Some(place) => place.end = end,
                None => paragraph = Some(start..end),
            }
        }
    }
    end_paragraph(&mut paragraph, &mut out);
    out
}

fn plain(nodes: &[Inline], out: &mut String) {
    for node in nodes {
        match node {
            Inline::Text(text) | Inline::Code(text) => out.push_str(text),
            Inline::Link { text, .. } | Inline::Mention { text, .. } => out.push_str(text),
            Inline::Everyone => out.push_str(EVERYONE),
            Inline::Marked(_, children) => plain(children, out),
        }
    }
}

/// The text in one line without its marks, for lists, quotes and notices.
pub fn snippet(text: &str, most: usize) -> String {
    let mut words = String::new();
    let text = crate::stickers::in_letters(&text.replace("```", ""));
    plain(&inline(&text, 0, &[], false), &mut words);
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= most {
        return words;
    }
    words.chars().take(most - 1).chain(['\u{2026}']).collect()
}

/// The first address outside the workspace, which is what a message shows a preview of.
pub fn first_outside(text: &str, address: &str) -> Option<String> {
    addresses(text)
        .into_iter()
        .map(|place| &text[place])
        .find(|link| link.starts_with("https://") && !link.starts_with(address))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(words: &str) -> Inline {
        Inline::Text(words.into())
    }
    fn one(source: &str) -> Vec<Inline> {
        match blocks(source, &[], true).remove(0) {
            Block::Paragraph(nodes) => nodes,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn marks_open_and_close_at_the_ends_of_words() {
        assert_eq!(
            one("*Ship* it _now_, ~later~ `2*3`"),
            [
                Inline::Marked(Mark::Bold, vec![text("Ship")]),
                text(" it "),
                Inline::Marked(Mark::Italic, vec![text("now")]),
                text(", "),
                Inline::Marked(Mark::Strike, vec![text("later")]),
                text(" "),
                Inline::Code("2*3".into()),
            ]
        );
        assert_eq!(one("2*3*4 and * no"), [text("2*3*4 and * no")]);
        assert_eq!(
            one("*bold _both_*"),
            [Inline::Marked(
                Mark::Bold,
                vec![
                    text("bold "),
                    Inline::Marked(Mark::Italic, vec![text("both")])
                ]
            )]
        );
        assert_eq!(
            one("un[b]believ[/b]able [color=red]red[/color]"),
            [
                text("un"),
                Inline::Marked(Mark::Bold, vec![text("believ")]),
                text("able "),
                Inline::Marked(Mark::Color(Color::Red), vec![text("red")]),
            ]
        );
    }

    #[test]
    fn links_and_names() {
        let link = |href: &str, words: &str| Inline::Link {
            href: href.into(),
            text: words.into(),
        };
        assert_eq!(
            one("See https://example.com/a_b_c. Or [the plan](https://example.com/plan)!"),
            [
                text("See "),
                link("https://example.com/a_b_c", "https://example.com/a_b_c"),
                text(". Or "),
                link("https://example.com/plan", "the plan"),
                text("!"),
            ]
        );
        assert_eq!(
            one("*https://example.com*"),
            [Inline::Marked(
                Mark::Bold,
                vec![link("https://example.com", "https://example.com")]
            )]
        );
        assert_eq!(one("hi @all"), [text("hi "), Inline::Everyone]);
        // The server counts UTF-16 units: the emoji is two of them and four bytes.
        let source = "\u{1f389} @Ada done";
        let start = byte_at(source, 3).unwrap();
        let named = Named {
            place: start..byte_at(source, 7).unwrap(),
            kind: "person".into(),
            id: "a".into(),
        };
        let Block::Paragraph(nodes) = blocks(source, &[named], false).remove(0) else {
            panic!()
        };
        assert_eq!(
            nodes[1],
            Inline::Mention {
                kind: "person".into(),
                id: "a".into(),
                text: "@Ada".into()
            }
        );
    }

    #[test]
    fn blocks_of_lines() {
        let source = "Plan\nfor today\n- one\n- *two*\n1. first\n> said\n```\nlet a = 1;\n```\nbye";
        let read = blocks(source, &[], false);
        assert_eq!(read[0], Block::Paragraph(vec![text("Plan\nfor today")]));
        assert!(matches!(&read[1], Block::List { ordered: false, items } if items.len() == 2));
        assert!(matches!(&read[2], Block::List { ordered: true, items } if items.len() == 1));
        assert_eq!(read[3], Block::Quote(vec![text("said")]));
        assert_eq!(read[4], Block::Code("let a = 1;".into()));
        assert_eq!(read[5], Block::Paragraph(vec![text("bye")]));
    }

    #[test]
    fn a_line_without_marks() {
        assert_eq!(snippet("*Ship* it\n_now_", 40), "Ship it now");
        assert_eq!(snippet("a long line", 6), "a lon\u{2026}");
        assert_eq!(
            first_outside("http://127.0.0.1/#/x https://example.com/b.", "https://w").as_deref(),
            Some("https://example.com/b")
        );
    }
}

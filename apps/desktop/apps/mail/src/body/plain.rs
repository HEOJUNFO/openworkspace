//! A message sent as plain text: its lines, what it quotes, and the web addresses in it.

use super::{Block, Body, Run, Style, Text};

pub fn plain(text: &str) -> Body {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.trim_end().split('\n').collect();
    let mut blocks = quoted(&lines);
    super::trim(&mut blocks);
    Body { blocks }
}

fn quoted(lines: &[&str]) -> Vec<Block> {
    let mut blocks = vec![];
    let mut at = 0;
    while at < lines.len() {
        let quotes = |line: &str| line.starts_with('>');
        if quotes(lines[at]) {
            let end = lines[at..]
                .iter()
                .position(|line| !quotes(line))
                .map_or(lines.len(), |more| at + more);
            let inner: Vec<&str> = lines[at..end]
                .iter()
                .map(|line| line[1..].strip_prefix(' ').unwrap_or(&line[1..]))
                .collect();
            blocks.push(Block::Quote {
                blocks: quoted(&inner),
                cited: true,
            });
            at = end;
        } else {
            blocks.push(Block::Text(linked(lines[at])));
            at += 1;
        }
    }
    blocks
}

/// A line, with the web addresses in it leading where they say.
fn linked(line: &str) -> Text {
    let mut runs = vec![];
    let mut rest = line;
    let mut push = |text: &str, link: Option<String>| {
        if !text.is_empty() {
            runs.push(Run {
                text: text.to_owned(),
                style: Style {
                    link,
                    ..Default::default()
                },
            });
        }
    };
    while let Some(start) = ["https://", "http://"]
        .iter()
        .filter_map(|kind| rest.find(kind))
        .min()
    {
        let address = &rest[start..];
        let end = address
            .find(|letter: char| {
                letter.is_whitespace()
                    || matches!(letter, '<' | '>' | '"')
                    || matches!(letter, '\u{3000}'..='\u{303f}' | '\u{ff00}'..='\u{ff60}')
            })
            .unwrap_or(address.len());
        let address = address[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '\'']);
        push(&rest[..start], None);
        let known = address.len() > "https://".len();
        push(address, known.then(|| address.to_owned()));
        rest = &rest[start + address.len()..];
        if address.is_empty() {
            break;
        }
    }
    push(rest, None);
    Text {
        runs,
        ..Default::default()
    }
}

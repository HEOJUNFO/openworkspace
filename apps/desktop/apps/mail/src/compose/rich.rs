//! What is being written, as text and how each piece of it looks, and the way from there to HTML and back. A list, a
//! quote and an indent are the beginnings of their lines, as plain mail writes them.

mod written;

use crate::body::{Align, Block, Body, Picture, Run, Source, Style, Text, readable, simple};
use std::ops::Range;

pub const BULLET: &str = "\u{2022} ";
const QUOTE: &str = "> ";
const INDENT: &str = "    ";
const DEEPEST: usize = 8;

/// How a piece of text looks. Colors are `0xRRGGBB`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: Option<u32>,
    pub ground: Option<u32>,
    pub link: Option<String>,
    /// Larger or smaller than ordinary text. The field shows one size only, and the mail shows this.
    pub scale: Option<f32>,
    /// Where its line stands. The field shows that to the left as well.
    pub align: Align,
    /// The piece stands for a picture: its place among the pictures.
    pub picture: Option<usize>,
}
impl Look {
    fn of(style: &Style) -> Self {
        Self {
            bold: style.bold,
            italic: style.italic,
            underline: style.underline,
            strike: style.strike,
            color: style.color,
            ground: style.ground,
            link: style.link.as_ref().map(ToString::to_string),
            scale: style.scale,
            ..Self::default()
        }
    }
    /// What is typed after a piece looks like it, except that it is no longer the link or the picture.
    fn next(&self) -> Self {
        Self {
            link: None,
            picture: None,
            ..self.clone()
        }
    }
}

/// A picture among the words.
#[derive(Clone, Debug, PartialEq)]
pub struct Inline {
    pub name: String,
    /// `image/png;base64,…`, without the `data:`.
    pub data: String,
}

/// What a line begins with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Bullet,
    Number,
    Quote,
}

/// The beginning of a line: how far it is indented, what it is, and how many bytes say so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Begin {
    pub depth: usize,
    pub kind: Kind,
    pub length: usize,
}
pub fn begin(line: &str) -> Begin {
    let mut depth = 0;
    let mut rest = line;
    while let Some(more) = rest.strip_prefix(INDENT).filter(|_| depth < DEEPEST) {
        depth += 1;
        rest = more;
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (kind, length) = if rest.starts_with(BULLET) {
        (Kind::Bullet, BULLET.len())
    } else if rest.starts_with(QUOTE) {
        (Kind::Quote, QUOTE.len())
    } else if (1..=3).contains(&digits) && rest[digits..].starts_with(". ") {
        (Kind::Number, digits + 2)
    } else {
        (Kind::Plain, 0)
    };
    Begin {
        depth,
        kind,
        length: depth * INDENT.len() + length,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rich {
    pub text: String,
    /// How the text looks from its beginning to its end: so many bytes, and their look.
    runs: Vec<(usize, Look)>,
    pub pictures: Vec<Inline>,
}

impl Rich {
    pub fn plain(text: impl Into<String>) -> Self {
        let text = text.into().replace("\r\n", "\n");
        Self {
            runs: vec![(text.len(), Look::default())],
            text,
            pictures: vec![],
        }
    }

    /// The pieces that look like something, and where they are.
    pub fn marks(&self) -> impl Iterator<Item = (Range<usize>, &Look)> {
        let mut at = 0;
        let all = self.runs.iter().map(move |(length, look)| {
            at += length;
            (at - length..at, look)
        });
        all.filter(|(place, look)| !place.is_empty() && **look != Look::default())
    }

    /// The place in the list of runs where a piece begins at `at`, cut there where none does.
    fn cut(&mut self, at: usize) -> usize {
        let mut end = 0;
        for index in 0..self.runs.len() {
            let start = end;
            end += self.runs[index].0;
            if at == start {
                return index;
            }
            if at < end {
                let look = self.runs[index].1.clone();
                self.runs[index].0 = at - start;
                self.runs.insert(index + 1, (end - at, look));
                return index + 1;
            }
        }
        self.runs.len()
    }
    fn join(&mut self) {
        self.runs.retain(|(length, _)| *length > 0);
        self.runs.dedup_by(|next, before| {
            // Two pictures side by side stay two.
            let same = next.1 == before.1 && next.1.picture.is_none();
            if same {
                before.0 += next.0;
            }
            same
        });
    }

    pub fn set(&mut self, place: Range<usize>, change: impl Fn(&mut Look)) {
        if place.is_empty() {
            return;
        }
        let first = self.cut(place.start);
        let last = self.cut(place.end);
        self.runs[first..last]
            .iter_mut()
            .for_each(|(_, look)| change(look));
        self.join();
    }

    /// Whether every piece within a place is so. Nothing at all is not.
    pub fn is(&self, place: &Range<usize>, so: impl Fn(&Look) -> bool) -> bool {
        let mut at = 0;
        let mut any = false;
        for (length, look) in &self.runs {
            let (start, end) = (at, at + length);
            at = end;
            if start < place.end && end > place.start {
                if !so(look) {
                    return false;
                }
                any = true;
            }
        }
        any
    }

    /// How what is typed at a place looks: as what stands before it.
    pub fn look_at(&self, at: usize) -> Look {
        let mut end = 0;
        for (length, look) in &self.runs {
            let start = end;
            end += length;
            if at > start && at <= end {
                // Inside a link, more of the link is typed.
                return if at < end { look.clone() } else { look.next() };
            }
        }
        Look::default()
    }

    /// How the piece that begins at a place looks, or goes on there.
    pub fn look_of(&self, at: usize) -> Look {
        let found = self.marks().find(|(place, _)| place.contains(&at));
        found.map(|(_, look)| look.clone()).unwrap_or_default()
    }

    /// Puts text in the place of other text.
    pub fn replace(&mut self, place: Range<usize>, words: &str, look: Look) {
        let first = self.cut(place.start);
        let last = self.cut(place.end);
        self.text.replace_range(place, words);
        self.runs.splice(first..last, [(words.len(), look)]);
        self.join();
    }

    /// Takes over what the field holds after somebody typed in it, up to the cursor. Answers where the new text stands.
    pub fn follow(&mut self, now: &str, cursor: usize, look: Option<Look>) -> Option<Range<usize>> {
        if self.text == now {
            return None;
        }
        // Among letters that are all the same, only the cursor says which one is new.
        let more = now
            .len()
            .checked_sub(self.text.len())
            .filter(|more| *more > 0);
        let start = more.and_then(|more| cursor.checked_sub(more));
        let typed = start.filter(|start| {
            now.is_char_boundary(*start)
                && now.is_char_boundary(cursor)
                && self.text.get(..*start) == now.get(..*start)
                && self.text.get(*start..) == now.get(cursor..)
        });
        if let Some(start) = typed {
            let look = look.unwrap_or_else(|| self.look_at(start));
            self.replace(start..start, &now[start..cursor], look);
            return Some(start..cursor);
        }
        let same = |(one, other): (char, char)| (one == other).then_some(one.len_utf8());
        let start: usize = self.text.chars().zip(now.chars()).map_while(same).sum();
        let (before, after) = (&self.text[start..], &now[start..]);
        let end: usize = before
            .chars()
            .rev()
            .zip(after.chars().rev())
            .map_while(same)
            .sum();
        let words = after[..after.len() - end].to_owned();
        let place = start..self.text.len() - end;
        let look = look.unwrap_or_else(|| self.look_at(start));
        self.replace(place, &words, look);
        Some(start..start + words.len())
    }

    /// Where each line begins that a selection touches.
    pub fn lines(&self, chosen: &Range<usize>) -> Vec<usize> {
        let first = self.text[..chosen.start].rfind('\n').map_or(0, |at| at + 1);
        let within = self.text[first..chosen.end.max(first)].match_indices('\n');
        std::iter::once(first)
            .chain(within.map(|(at, _)| first + at + 1))
            .collect()
    }
    pub fn line_at(&self, start: usize) -> &str {
        let line = &self.text[start..];
        &line[..line.find('\n').unwrap_or(line.len())]
    }

    /// Makes the chosen lines a list or a quote, or plain again where all of them are one. Answers what is chosen then.
    pub fn turn_lines(&mut self, chosen: Range<usize>, kind: Kind) -> Range<usize> {
        let starts = self.lines(&chosen);
        let all = starts
            .iter()
            .all(|at| begin(self.line_at(*at)).kind == kind);
        self.each_line(starts, chosen, |at, depth, _| {
            let mark = match kind {
                _ if all => String::new(),
                Kind::Plain => String::new(),
                Kind::Bullet => BULLET.into(),
                Kind::Number => format!("{}. ", at + 1),
                Kind::Quote => QUOTE.into(),
            };
            format!("{}{mark}", INDENT.repeat(depth))
        })
    }
    pub fn indent(&mut self, chosen: Range<usize>, deeper: bool) -> Range<usize> {
        let starts = self.lines(&chosen);
        self.each_line(starts, chosen, |_, depth, mark| {
            let depth = if deeper {
                (depth + 1).min(DEEPEST)
            } else {
                depth.saturating_sub(1)
            };
            format!("{}{mark}", INDENT.repeat(depth))
        })
    }
    /// Writes the beginnings of lines anew: `write` is given the line's number, its depth and what marks it.
    fn each_line(
        &mut self,
        starts: Vec<usize>,
        chosen: Range<usize>,
        write: impl Fn(usize, usize, &str) -> String,
    ) -> Range<usize> {
        let (mut from, mut to) = (chosen.start as isize, chosen.end as isize);
        for (at, start) in starts.into_iter().enumerate().rev() {
            let line = self.line_at(start);
            let now = begin(line);
            let mark = &line[now.depth * INDENT.len()..now.length];
            let new = write(at, now.depth, mark);
            let more = new.len() as isize - now.length as isize;
            let moved = |place: isize| if place >= start as isize { more } else { 0 };
            from = (from + moved(from)).max(if from >= start as isize {
                start as isize
            } else {
                0
            });
            to += moved(to);
            self.replace(start..start + now.length, &new, Look::default());
        }
        let end = self.text.len() as isize;
        let from = from.clamp(0, end);
        from as usize..to.clamp(from, end) as usize
    }

    /// After a new line in a list, a quote or an indent: begins the next one, or ends it all where the line before said
    /// nothing. Answers where the cursor stands then.
    pub fn go_on(&mut self, at: usize) -> Option<usize> {
        let before = self.text[..at].strip_suffix('\n')?;
        let start = before.rfind('\n').map_or(0, |at| at + 1);
        let line = &before[start..];
        let begin = begin(line);
        if begin.length == 0 {
            return None;
        }
        if line.len() == begin.length {
            self.replace(start..at, "", Look::default());
            return Some(start);
        }
        let mark = &line[begin.depth * INDENT.len()..begin.length];
        let mark = match mark.trim_end().trim_end_matches('.').parse::<usize>() {
            Ok(number) if begin.kind == Kind::Number => format!("{}. ", number + 1),
            _ => mark.to_owned(),
        };
        let mark = format!("{}{mark}", INDENT.repeat(begin.depth));
        self.replace(at..at, &mark, Look::default());
        self.count_on(at);
        Some(at + mark.len())
    }
    /// Counts the lines that follow a numbered one.
    fn count_on(&mut self, start: usize) {
        let first = begin(self.line_at(start));
        let number = |line: &str| {
            let begin = begin(line);
            let same = begin.kind == Kind::Number && begin.depth == first.depth;
            let digits = &line[begin.depth * INDENT.len()..begin.length.saturating_sub(2)];
            digits.parse::<usize>().ok().filter(|_| same)
        };
        let Some(mut count) = (first.kind == Kind::Number)
            .then(|| number(self.line_at(start)))
            .flatten()
        else {
            return;
        };
        let mut at = start;
        loop {
            at += self.line_at(at).len() + 1;
            if at > self.text.len() || number(self.line_at(at)).is_none() {
                return;
            }
            count += 1;
            let length = begin(self.line_at(at)).length;
            let new = format!("{}{count}. ", INDENT.repeat(first.depth));
            self.replace(at..at + length, &new, Look::default());
        }
    }

    /// A draft as it was kept, with whether its layout holds something that is lost once it is written on here.
    pub fn of_draft(text: &str, html: Option<&str>) -> (Self, bool) {
        let Some(html) = html.filter(|html| !html.trim().is_empty()) else {
            return (Self::plain(text), false);
        };
        let laid = simple(html);
        let body = laid.clone().unwrap_or_else(|_| readable(html));
        let says = |rich: &Self| {
            let html = rich.html().unwrap_or_else(|| {
                let lines = rich
                    .text
                    .split('\n')
                    .map(|line| format!("<div>{}</div>", written::escaped(line)));
                lines.collect()
            });
            simple(&html).is_ok_and(|now| essence(now) == essence(body.clone()))
        };
        // The text beside the layout has every line where it was: the looks are found in it.
        if let Some(rich) = laid
            .is_ok()
            .then(|| Self::plain(text).dressed(&body))
            .flatten()
            && says(&rich)
        {
            return (rich, false);
        }
        let mut rich = Self::plain("");
        rich.add_blocks(&body.blocks, "");
        let lost = laid.is_err() || !says(&rich);
        (rich, lost)
    }

    /// Gives a plain text the looks of a body that says the same.
    fn dressed(mut self, body: &Body) -> Option<Self> {
        let mut at = 0;
        for piece in pieces_of(&body.blocks) {
            match piece {
                Piece::Run(run, align) => {
                    let look = Look {
                        align,
                        ..Look::of(&run.style)
                    };
                    at = self.dress(at, &run.text, &look)?;
                }
                Piece::Picture(picture) => at = self.dress_picture(at, picture)?,
            }
        }
        self.text[at..].trim().is_empty().then_some(self)
    }
    fn dress(&mut self, from: usize, words: &str, look: &Look) -> Option<usize> {
        let mut at = from;
        for (within, letter) in words
            .char_indices()
            .filter(|(_, letter)| !letter.is_whitespace())
        {
            at = self.skip(at, &words[within..]);
            let found = self.text[at..].chars().next()?;
            if found != letter {
                return None;
            }
            if *look != Look::default() {
                // The spaces between belong to the piece too.
                let start = if within > 0 && !self.text[from..at].contains('\n') {
                    from.max(at - self.gap(at))
                } else {
                    at
                };
                self.set(start..at + letter.len_utf8(), |now| *now = look.clone());
            }
            at += letter.len_utf8();
        }
        Some(at)
    }
    /// How many bytes of space stand before a place.
    fn gap(&self, at: usize) -> usize {
        self.text[..at].len() - self.text[..at].trim_end_matches([' ', '\t']).len()
    }
    /// Goes past spaces, and past what begins a line unless it is what comes next.
    fn skip(&self, at: usize, next: &str) -> usize {
        let mut at = at;
        loop {
            let begins = at == 0 || self.text[..at].ends_with('\n');
            let begin = begin(if begins { self.line_at(at) } else { "" });
            if begin.length > 0 && !next.starts_with(self.text[at..at + begin.length].trim()) {
                at += begin.length;
                continue;
            }
            match self.text[at..].chars().next() {
                Some(space) if space.is_whitespace() => at += space.len_utf8(),
                _ => return at,
            }
        }
    }
    fn dress_picture(&mut self, from: usize, picture: &Picture) -> Option<usize> {
        let Source::Data(data) = &picture.source else {
            return None;
        };
        let words = format!("[{}]", picture.label);
        let at = self.skip(from, &words);
        if !self.text[at..].starts_with(&words) {
            return None;
        }
        self.pictures.push(Inline {
            name: picture.label.clone(),
            data: data.trim_start_matches("data:").to_owned(),
        });
        let index = self.pictures.len() - 1;
        self.set(at..at + words.len(), |look| look.picture = Some(index));
        Some(at + words.len())
    }

    fn add(&mut self, words: &str, look: Look) {
        let end = self.text.len();
        self.replace(end..end, words, look);
    }
    fn add_blocks(&mut self, blocks: &[Block], before: &str) {
        for (at, block) in blocks.iter().enumerate() {
            // The first goes on in the line that its list or quote began.
            if at > 0 {
                self.add(&format!("\n{before}"), Look::default());
            }
            match block {
                Block::Text(text) => self.add_text(text, before, at > 0),
                Block::List { first, items } => {
                    let deeper = format!("{before}{INDENT}");
                    for (index, item) in items.iter().enumerate() {
                        if index > 0 {
                            self.add(&format!("\n{before}"), Look::default());
                        }
                        let mark = match first {
                            Some(first) => format!("{}. ", first + index as i64),
                            None => BULLET.to_owned(),
                        };
                        self.add(&mark, Look::default());
                        self.add_blocks(item, &deeper);
                    }
                }
                Block::Quote { blocks, .. } => {
                    self.add(QUOTE, Look::default());
                    self.add_blocks(blocks, &format!("{before}{QUOTE}"));
                }
                Block::Code(text) => self.add(text, Look::default()),
                Block::Table(rows) => {
                    let lines = rows.iter().map(|row| {
                        let cells = row.iter().map(|cell| {
                            cell.lines
                                .iter()
                                .map(Text::words)
                                .collect::<Vec<_>>()
                                .join(" ")
                        });
                        cells.collect::<Vec<_>>().join("\t")
                    });
                    self.add(&lines.collect::<Vec<_>>().join("\n"), Look::default());
                }
                Block::Pictures(all) => {
                    for picture in all {
                        if let Source::Data(data) = &picture.source {
                            self.add_picture(&picture.label, data.trim_start_matches("data:"));
                        }
                    }
                }
                Block::Rule => self.add("\u{2014}\u{2014}\u{2014}", Look::default()),
            }
        }
    }
    fn add_text(&mut self, text: &Text, before: &str, follows: bool) {
        if text.apart && follows {
            self.add(&format!("\n{before}"), Look::default());
        }
        for run in &text.runs {
            let mut look = Look {
                align: text.align,
                ..Look::of(&run.style)
            };
            if text.heading.is_some() {
                look.bold = true;
            }
            self.add(&run.text, look);
        }
    }
    fn add_picture(&mut self, name: &str, data: &str) {
        let end = self.text.len();
        self.put_picture(end..end, name, data);
    }
    /// Puts a picture among the words. Answers where it ends.
    pub fn put_picture(&mut self, place: Range<usize>, name: &str, data: &str) -> usize {
        let name: String = name.chars().filter(|letter| !letter.is_control()).collect();
        self.pictures.push(Inline {
            name: name.clone(),
            data: data.to_owned(),
        });
        let look = Look {
            picture: Some(self.pictures.len() - 1),
            ..Look::default()
        };
        let words = format!("[{name}]");
        let end = place.start + words.len();
        self.replace(place, &words, look);
        end
    }
}

enum Piece<'a> {
    Run(&'a Run, Align),
    Picture(&'a Picture),
}
fn pieces_of(blocks: &[Block]) -> Vec<Piece<'_>> {
    let mut out = vec![];
    for block in blocks {
        match block {
            Block::Text(text) => {
                out.extend(text.runs.iter().map(|run| Piece::Run(run, text.align)));
            }
            Block::List { items, .. } => {
                out.extend(items.iter().flat_map(|item| pieces_of(item)));
            }
            Block::Quote { blocks, .. } => out.extend(pieces_of(blocks)),
            Block::Pictures(all) => out.extend(all.iter().map(Piece::Picture)),
            Block::Table(rows) => {
                let cells = rows.iter().flatten().flat_map(|cell| &cell.lines);
                out.extend(
                    cells.flat_map(|text| text.runs.iter().map(|run| Piece::Run(run, text.align))),
                );
            }
            Block::Code(_) | Block::Rule => {}
        }
    }
    out
}

/// What a body says without the distances between its lines, which are written one way here and another there.
fn essence(body: Body) -> Vec<Block> {
    fn plain(blocks: Vec<Block>) -> Vec<Block> {
        let kept = blocks.into_iter().filter_map(|block| match block {
            Block::Text(mut text) => {
                text.apart = false;
                (!text.words().trim().is_empty()).then_some(Block::Text(text))
            }
            Block::List { first, items } => Some(Block::List {
                first,
                items: items.into_iter().map(plain).collect(),
            }),
            Block::Quote { blocks, .. } => Some(Block::Quote {
                blocks: plain(blocks),
                cited: false,
            }),
            Block::Pictures(all) => Some(Block::Pictures(
                all.into_iter()
                    .map(|picture| Picture {
                        width: None,
                        height: None,
                        ..picture
                    })
                    .collect(),
            )),
            other => Some(other),
        });
        kept.collect()
    }
    plain(body.blocks)
}

#[cfg(test)]
mod tests;

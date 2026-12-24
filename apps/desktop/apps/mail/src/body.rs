//! What a message says, as paragraphs, lists, quotes, tables of data and pictures that the client draws itself. The
//! server has cleaned the HTML before; here nothing of it is run, loaded or opened, it is only read. What ordinary
//! text cannot carry, such as columns, colored grounds and sheets of styles that place things, is `TooComplex`.

mod css;
pub mod draw;
mod plain;
mod read;

pub use plain::plain;

use css::{Rules, Sheet};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};

/// The most one body may hold and still be drawn as text.
const LONGEST: usize = 400_000;
const MOST: usize = 6_000;
/// How deep elements may stand in one another.
const DEEPEST: usize = 160;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// How a run of text looks. Colors are `0xRRGGBB` as the sender wrote them; how they are read in the dark is the
/// drawing's business.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub color: Option<u32>,
    pub ground: Option<u32>,
    /// How much larger than ordinary text, where the sender says.
    pub scale: Option<f32>,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub style: Style,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Text {
    pub runs: Vec<Run>,
    pub align: Align,
    /// 1 to 6 for a heading.
    pub heading: Option<u8>,
    /// Whether it keeps a distance from what stands around it, as a paragraph does and a line does not.
    pub apart: bool,
}
impl Text {
    pub fn words(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }
    fn is_blank(&self) -> bool {
        self.runs.iter().all(|run| run.text.trim().is_empty())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// A file of the message itself, by its Content-ID.
    Carried(String),
    /// A picture elsewhere, held back until the reader asks: its place in the server's list.
    Remote(i64),
    Data(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub source: Source,
    pub label: String,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub link: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    pub lines: Vec<Text>,
    pub head: bool,
    pub ground: Option<u32>,
    pub span: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Text(Text),
    List {
        /// The first number, where it counts.
        first: Option<i64>,
        items: Vec<Vec<Block>>,
    },
    Quote {
        blocks: Vec<Block>,
        /// Whether it is said to be another message, rather than set off by who writes.
        cited: bool,
    },
    Code(String),
    Table(Vec<Vec<Cell>>),
    Pictures(Vec<Picture>),
    Rule,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub blocks: Vec<Block>,
}

/// Why a message is not drawn as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooComplex {
    /// Tables or styles that place things beside one another.
    Layout,
    /// Colored or pictured grounds, without which it would be read differently.
    Ground,
    /// Something text has no form for.
    Element,
    /// Written from right to left.
    Direction,
    /// More than is drawn at once.
    Long,
}

/// Reads cleaned HTML as text that can be drawn, or says why it cannot.
pub fn simple(html: &str) -> Result<Body, TooComplex> {
    if html.len() > LONGEST * 4 {
        return Err(TooComplex::Long);
    }
    let page = parse_document(RcDom::default(), Default::default()).one(html);
    let mut sheet = Sheet::default();
    collect(&page.document, &mut sheet, 0)?;
    sheet.check(&used(&page.document))?;
    let (mut blocks, read) = read::read(&page.document, sheet, false);
    read?;
    trim(&mut blocks);
    Ok(Body { blocks })
}

/// The words, links and pictures of a message whose layout is more than text, one under the other.
pub fn readable(html: &str) -> Body {
    let page = parse_document(RcDom::default(), Default::default()).one(html);
    let mut sheet = Sheet::default();
    let mut blocks = vec![];
    // Where even that goes too deep or on too long, what was read until then is shown.
    if collect(&page.document, &mut sheet, 0).is_ok() {
        blocks = read::read(&page.document, sheet, true).0;
    }
    trim(&mut blocks);
    Body { blocks }
}

impl Body {
    /// The place from which the rest is the message that is answered: it is folded away until the reader asks.
    pub fn quoted_from(&self) -> Option<usize> {
        let last = self
            .blocks
            .iter()
            .rposition(|block| !matches!(block, Block::Text(text) if text.is_blank()))?;
        let Block::Quote { cited, .. } = &self.blocks[last] else {
            return None;
        };
        let before = self.blocks[..last]
            .iter()
            .rposition(|block| !matches!(block, Block::Text(text) if text.is_blank()));
        let introduced = before.filter(|at| match &self.blocks[*at] {
            Block::Text(text) => text.words().trim_end().ends_with([':', '\u{ff1a}']),
            _ => false,
        });
        let from = introduced.or((*cited).then_some(last))?;
        // A message that is nothing but a quote is shown.
        let something = self.blocks[..from]
            .iter()
            .any(|block| !matches!(block, Block::Text(text) if text.is_blank()));
        something.then_some(from)
    }

    /// The blocks that were given in the message's files, by Content-ID.
    pub fn carried(&self) -> Vec<&str> {
        fn within<'a>(blocks: &'a [Block], out: &mut Vec<&'a str>) {
            for block in blocks {
                match block {
                    Block::Pictures(pictures) => {
                        for picture in pictures {
                            if let Source::Carried(cid) = &picture.source {
                                out.push(cid);
                            }
                        }
                    }
                    Block::Quote { blocks, .. } => within(blocks, out),
                    Block::List { items, .. } => {
                        items.iter().for_each(|item| within(item, out));
                    }
                    _ => {}
                }
            }
        }
        let mut out = vec![];
        within(&self.blocks, &mut out);
        out
    }

    /// Leaves away what stands at the end only to lead to `links`, which the cards under the message show.
    pub fn without_links(mut self, links: &[&str]) -> Self {
        while let Some(Block::Text(text)) = self.blocks.last() {
            let leads = |run: &Run| {
                let link = run.style.link.as_deref();
                link.is_some_and(|link| links.contains(&link)) || run.text.trim().is_empty()
            };
            if !text.runs.iter().all(leads) || text.is_blank() && links.is_empty() {
                break;
            }
            self.blocks.pop();
        }
        self
    }
}

/// Blank lines at the ends say nothing, and more than two in a row no more than two.
fn trim(blocks: &mut Vec<Block>) {
    let blank = |block: &Block| matches!(block, Block::Text(text) if text.is_blank());
    let mut run = 0;
    blocks.retain(|block| {
        run = if blank(block) { run + 1 } else { 0 };
        run <= 2
    });
    while blocks.last().is_some_and(blank) {
        blocks.pop();
    }
    let first = blocks.iter().position(|block| !blank(block)).unwrap_or(0);
    blocks.drain(..first);
}

fn name(node: &Handle) -> Option<&str> {
    match &node.data {
        NodeData::Element { name, .. } => Some(&name.local),
        _ => None,
    }
}
fn attribute(node: &Handle, wanted: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else {
        return None;
    };
    let attrs = attrs.borrow();
    let found = attrs.iter().find(|one| &*one.name.local == wanted)?;
    Some(found.value.trim().to_owned())
}
fn classes(node: &Handle) -> Vec<String> {
    let given = attribute(node, "class").unwrap_or_default();
    given.split_whitespace().map(str::to_lowercase).collect()
}

/// Reads the sheets of styles.
fn collect(node: &Handle, sheet: &mut Sheet, depth: usize) -> Result<(), TooComplex> {
    if depth > DEEPEST {
        return Err(TooComplex::Layout);
    }
    for child in node.children.borrow().iter() {
        if name(child) == Some("style") {
            for text in child.children.borrow().iter() {
                if let NodeData::Text { contents } = &text.data {
                    sheet.read(&contents.borrow());
                }
            }
        }
        collect(child, sheet, depth + 1)?;
    }
    Ok(())
}
/// The elements and classes there are, for only the rules that reach one of them matter.
fn used(node: &Handle) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let mut waiting = vec![node.clone()];
    while let Some(node) = waiting.pop() {
        if let Some(name) = name(&node) {
            out.insert(name.to_owned());
            out.extend(classes(&node).into_iter().map(|class| format!(".{class}")));
        }
        waiting.extend(node.children.borrow().iter().cloned());
    }
    out
}

/// The letter's own HTML with the pictures that are here in the places the server left for them.
pub fn with_pictures(html: &str, pictures: &draw::Pictures) -> String {
    let (mut rest, mut said) = (html, String::with_capacity(html.len()));
    while let Some(at) = rest.find("data-") {
        said.push_str(&rest[..at]);
        rest = &rest[at..];
        let carried = value_of(rest, "data-cid=\"")
            .and_then(|cid| Some((cid, pictures.carried.get(&unescaped(cid))?)));
        let remote = value_of(rest, "data-remote=\"")
            .and_then(|at| Some((at, pictures.remote.get(&at.parse::<i64>().ok()?)?)));
        let named = if carried.is_some() {
            "data-cid"
        } else {
            "data-remote"
        };
        match carried.or(remote) {
            Some((value, address)) => {
                said.push_str(&format!("src=\"{address}\""));
                rest = &rest[named.len() + 2 + value.len() + 1..];
            }
            None => {
                said.push_str("data-");
                rest = &rest[5..];
            }
        }
    }
    said + rest
}
fn value_of<'a>(html: &'a str, named: &str) -> Option<&'a str> {
    let value = html.strip_prefix(named)?;
    Some(&value[..value.find('"')?])
}
fn unescaped(value: &str) -> String {
    let value = value.replace("&quot;", "\"").replace("&lt;", "<");
    value.replace("&gt;", ">").replace("&amp;", "&")
}

#[cfg(test)]
mod tests;

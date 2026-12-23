//! From HTML to paragraphs, lists, quotes, tables and pictures.

use super::*;

/// The blocks of a document, and why reading ended early if it did. `lenient` reads on where the layout is lost,
/// instead of refusing.
pub(super) fn read(
    document: &Handle,
    sheet: Sheet,
    lenient: bool,
) -> (Vec<Block>, Result<(), TooComplex>) {
    let mut reader = Reader {
        sheet,
        lenient,
        ..Default::default()
    };
    let read = reader.children(document, &Place::default(), 0);
    (reader.out.finish(), read)
}

/// What an element hands down to what stands in it.
#[derive(Clone, Default)]
struct Place {
    style: Style,
    align: Align,
    heading: Option<u8>,
    kept: bool,
}

/// The blocks read so far, and the paragraph that is being written.
#[derive(Default)]
struct Out {
    blocks: Vec<Block>,
    line: Text,
    open: bool,
}

impl Out {
    /// Ends the line, so that what follows begins a new one.
    fn end(&mut self) {
        let mut line = std::mem::take(&mut self.line);
        if std::mem::take(&mut self.open) {
            if let Some(last) = line.runs.last_mut() {
                let ends = last.text.trim_end_matches(' ').len();
                last.text.truncate(ends);
            }
            line.runs.retain(|run| !run.text.is_empty());
            self.blocks.push(Block::Text(line));
        }
    }
    fn push(&mut self, block: Block) {
        self.end();
        self.blocks.push(block);
    }
    fn finish(mut self) -> Vec<Block> {
        self.end();
        self.blocks
    }
    fn write(&mut self, text: &str, place: &Place) {
        if !self.open {
            self.line = Text {
                align: place.align,
                heading: place.heading,
                ..Default::default()
            };
            self.open = true;
        }
        match self.line.runs.last_mut() {
            Some(last) if last.style == place.style => last.text.push_str(text),
            _ => self.line.runs.push(Run {
                text: text.to_owned(),
                style: place.style.clone(),
            }),
        }
    }
    /// Whether a space here would stand at the start of a line or after another one.
    fn is_spaced(&self) -> bool {
        let last = self.line.runs.last().filter(|_| self.open);
        last.is_none_or(|run| run.text.ends_with([' ', '\n']))
    }
}

#[derive(Default)]
struct Reader {
    sheet: Sheet,
    out: Out,
    letters: usize,
    blocks: usize,
    /// Reads on where the layout is lost, instead of refusing.
    lenient: bool,
}

impl Reader {
    fn refuse(&self, reason: TooComplex) -> Result<(), TooComplex> {
        if self.lenient { Ok(()) } else { Err(reason) }
    }
    fn children(&mut self, node: &Handle, place: &Place, depth: usize) -> Result<(), TooComplex> {
        if depth > DEEPEST {
            return Err(TooComplex::Layout);
        }
        for child in node.children.borrow().iter() {
            match &child.data {
                NodeData::Text { contents } => self.text(&contents.borrow(), place)?,
                NodeData::Element { .. } => self.element(child, place, depth)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn text(&mut self, text: &str, place: &Place) -> Result<(), TooComplex> {
        self.letters += text.len();
        if self.letters > LONGEST {
            return Err(TooComplex::Long);
        }
        if place.kept {
            for (at, line) in text.split('\n').enumerate() {
                if at > 0 {
                    self.line_break(place);
                }
                if !line.is_empty() {
                    self.out.write(line.trim_end_matches('\r'), place);
                }
            }
            return Ok(());
        }
        let mut words = String::new();
        let mut spaced = self.out.is_spaced();
        for letter in text.chars() {
            if matches!(letter, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
                if !spaced {
                    words.push(' ');
                }
                spaced = true;
            } else {
                // Marks that turn the direction of the text around could make it read as something else.
                if !matches!(letter, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                    words.push(letter);
                }
                spaced = false;
            }
        }
        if !words.is_empty() {
            self.out.write(&words, place);
        }
        Ok(())
    }

    fn line_break(&mut self, place: &Place) {
        if !self.out.open {
            self.out.write("", place);
        }
        self.out.end();
    }

    fn element(&mut self, node: &Handle, above: &Place, depth: usize) -> Result<(), TooComplex> {
        let tag = name(node).unwrap_or_default().to_owned();
        let rules = self.rules(node, &tag);
        if rules.hides() {
            return Ok(());
        }
        if let Err(reason) = rules.check(&tag) {
            self.refuse(reason)?;
        }
        if attribute(node, "dir").is_some_and(|dir| dir.eq_ignore_ascii_case("rtl"))
            || rules.get("direction") == Some("rtl")
        {
            self.refuse(TooComplex::Direction)?;
        }
        let mut place = above.clone();
        rules.apply(&mut place.style);
        place.kept = match rules.get("white-space") {
            Some(space) => space.starts_with("pre"),
            None => place.kept,
        };
        let aligned = attribute(node, "align").or(rules.get("text-align").map(str::to_owned));
        if let Some(align) = aligned.filter(|_| tag != "img") {
            place.align = match align.to_lowercase().as_str() {
                "center" => Align::Center,
                "right" | "end" => Align::End,
                _ => Align::Start,
            };
        }
        self.blocks += 1;
        if self.blocks > MOST * 4 || self.out.blocks.len() > MOST {
            return Err(TooComplex::Long);
        }
        let deeper = depth + 1;
        match tag.as_str() {
            "head" | "style" | "title" | "col" | "colgroup" | "wbr" => Ok(()),
            "b" | "strong" => {
                place.style.bold = true;
                self.children(node, &place, deeper)
            }
            "i" | "em" | "cite" | "dfn" | "var" => {
                place.style.italic = true;
                self.children(node, &place, deeper)
            }
            "u" | "ins" => {
                place.style.underline = true;
                self.children(node, &place, deeper)
            }
            "s" | "strike" | "del" => {
                place.style.strike = true;
                self.children(node, &place, deeper)
            }
            "code" | "kbd" | "samp" | "tt" => {
                place.style.code = true;
                self.children(node, &place, deeper)
            }
            "mark" => {
                place.style.ground = place.style.ground.or(Some(0xff_ff_00));
                self.children(node, &place, deeper)
            }
            "big" | "small" => {
                place.style.scale = Some(if tag == "big" { 1.2 } else { 0.85 });
                self.children(node, &place, deeper)
            }
            "font" => {
                if let Some(color) = attribute(node, "color").and_then(|color| css::color(&color)) {
                    place.style.color = Some(color);
                }
                let sizes = [0.7, 0.85, 1., 1.2, 1.5, 2., 3.];
                let size = attribute(node, "size").and_then(|size| size.parse::<usize>().ok());
                if let Some(size) = size.filter(|size| (1..=7).contains(size)) {
                    place.style.scale = Some(sizes[size - 1]);
                }
                self.children(node, &place, deeper)
            }
            "a" => {
                if let Some(link) = attribute(node, "href") {
                    place.style.link = Some(link);
                }
                self.children(node, &place, deeper)
            }
            "sub" | "sup" => self.raised(node, &place, tag == "sup"),
            "br" => {
                self.line_break(&place);
                Ok(())
            }
            "hr" => {
                self.out.push(Block::Rule);
                Ok(())
            }
            "img" => {
                self.picture(node, &rules, &place);
                Ok(())
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                place.heading = tag[1..].parse().ok();
                place.style.scale = None;
                self.block(node, &place, true, deeper)
            }
            "pre" => self.code(node, &place, deeper),
            "blockquote" => {
                let cited = attribute(node, "type").is_some_and(|kind| kind == "cite")
                    || classes(node).iter().any(|class| class.contains("quote"));
                let blocks = self.apart(node, &place, deeper)?;
                self.out.push(Block::Quote { blocks, cited });
                Ok(())
            }
            "ul" | "ol" => self.list(node, &place, &tag, deeper),
            "table" => self.table(node, &place, deeper),
            "p" => self.block(node, &place, rules.is_apart().unwrap_or(true), deeper),
            "dd" => {
                let blocks = self.apart(node, &place, deeper)?;
                self.out.push(Block::List {
                    first: None,
                    items: vec![blocks],
                });
                Ok(())
            }
            "dt" => {
                place.style.bold = true;
                self.block(node, &place, false, deeper)
            }
            "center" => {
                place.align = Align::Center;
                self.block(node, &place, false, deeper)
            }
            "details" => {
                self.refuse(TooComplex::Element)?;
                self.block(node, &place, false, deeper)
            }
            "span" | "abbr" | "bdi" | "bdo" | "q" | "time" => self.children(node, &place, deeper),
            "html" | "body" => self.children(node, &place, deeper),
            // A block the client has no other name for: its own lines, and a rule where it draws one above itself.
            _ => {
                if rules.is_ruled() {
                    self.out.push(Block::Rule);
                }
                self.block(node, &place, false, deeper)
            }
        }
    }

    fn rules(&self, node: &Handle, tag: &str) -> Rules {
        let style = attribute(node, "style").unwrap_or_default();
        let mut rules = self.sheet.of(tag, &classes(node));
        rules.read(&style);
        if attribute(node, "background").is_some() {
            rules.read("background-image:url(x)");
        }
        if let Some(ground) = attribute(node, "bgcolor") {
            rules.read(&format!("background-color:{ground}"));
        }
        rules
    }

    /// An element that stands on lines of its own.
    fn block(
        &mut self,
        node: &Handle,
        place: &Place,
        apart: bool,
        depth: usize,
    ) -> Result<(), TooComplex> {
        self.out.end();
        let before = self.out.blocks.len();
        self.children(node, place, depth)?;
        self.out.end();
        if apart {
            let own = self.out.blocks[before..].iter_mut();
            for block in own {
                if let Block::Text(text) = block {
                    text.apart = true;
                    break;
                }
            }
            // What follows a paragraph keeps its distance too.
            if let Some(Block::Text(text)) = self.out.blocks[before..].last_mut() {
                text.apart = true;
            }
        }
        Ok(())
    }

    /// Reads what stands in an element as blocks of its own.
    fn apart(
        &mut self,
        node: &Handle,
        place: &Place,
        depth: usize,
    ) -> Result<Vec<Block>, TooComplex> {
        self.out.end();
        let outer = std::mem::take(&mut self.out);
        let read = self.children(node, place, depth);
        let mut blocks = std::mem::replace(&mut self.out, outer).finish();
        read?;
        trim(&mut blocks);
        Ok(blocks)
    }

    fn list(
        &mut self,
        node: &Handle,
        place: &Place,
        tag: &str,
        depth: usize,
    ) -> Result<(), TooComplex> {
        let start = attribute(node, "start").and_then(|start| start.parse().ok());
        let mut items = vec![];
        for child in node.children.borrow().iter() {
            let Some(name) = name(child) else {
                if let NodeData::Text { contents } = &child.data
                    && !contents.borrow().trim().is_empty()
                {
                    self.refuse(TooComplex::Element)?;
                }
                continue;
            };
            let rules = self.rules(child, name);
            if rules.hides() {
                continue;
            }
            if let Err(reason) = rules.check(name) {
                self.refuse(reason)?;
            }
            let mut place = place.clone();
            rules.apply(&mut place.style);
            let blocks = if name == "li" {
                self.apart(child, &place, depth)?
            } else {
                // A list written straight into a list, as old programs do, belongs to the item before it.
                self.out.end();
                let outer = std::mem::take(&mut self.out);
                let read = self.element(child, &place, depth);
                let blocks = std::mem::replace(&mut self.out, outer).finish();
                read?;
                if let Some(last) = items.last_mut() {
                    Vec::extend(last, blocks);
                    continue;
                }
                blocks
            };
            items.push(blocks);
        }
        if !items.is_empty() {
            self.out.push(Block::List {
                first: (tag == "ol").then_some(start.unwrap_or(1)),
                items,
            });
        }
        Ok(())
    }

    fn code(&mut self, node: &Handle, place: &Place, depth: usize) -> Result<(), TooComplex> {
        let mut place = place.clone();
        place.kept = true;
        let blocks = self.apart(node, &place, depth)?;
        let mut lines = vec![];
        for block in &blocks {
            match block {
                Block::Text(text) => lines.push(text.words()),
                _ => self.refuse(TooComplex::Element)?,
            }
        }
        self.out.push(Block::Code(lines.join("\n")));
        Ok(())
    }

    /// Raised and lowered text, where the letters for it exist: an index written as an ordinary digit would be read
    /// as another number.
    fn raised(&mut self, node: &Handle, place: &Place, up: bool) -> Result<(), TooComplex> {
        const PLAIN: &str = "0123456789+-=()n";
        const RAISED: &str = "\u{2070}\u{b9}\u{b2}\u{b3}\u{2074}\u{2075}\u{2076}\u{2077}\u{2078}\u{2079}\u{207a}\u{207b}\u{207c}\u{207d}\u{207e}\u{207f}";
        const LOWERED: &str = "\u{2080}\u{2081}\u{2082}\u{2083}\u{2084}\u{2085}\u{2086}\u{2087}\u{2088}\u{2089}\u{208a}\u{208b}\u{208c}\u{208d}\u{208e}\u{2099}";
        let text = inner_text(node);
        let words = text.trim();
        // The endings of numbers and the marks of names lose nothing on the line.
        let harmless = ["st", "nd", "rd", "th", "tm", "sm"];
        if harmless.contains(&words.to_lowercase().as_str()) || words.is_empty() {
            self.out.write(words, place);
            return Ok(());
        }
        let table = if up { RAISED } else { LOWERED };
        let turned: Option<String> = words
            .chars()
            .map(|letter| {
                let at = PLAIN.chars().position(|plain| plain == letter)?;
                table.chars().nth(at)
            })
            .collect();
        let words = match turned {
            Some(turned) => turned,
            None => {
                self.refuse(TooComplex::Element)?;
                format!("({words})")
            }
        };
        self.out.write(&words, place);
        Ok(())
    }

    fn picture(&mut self, node: &Handle, rules: &Rules, place: &Place) {
        let source = if let Some(cid) = attribute(node, "data-cid") {
            Source::Carried(cid)
        } else if let Some(at) = attribute(node, "data-remote").and_then(|at| at.parse().ok()) {
            Source::Remote(at)
        } else if let Some(data) = attribute(node, "src").filter(|src| src.starts_with("data:")) {
            Source::Data(data)
        } else {
            return;
        };
        let measure = |name: &str| {
            let given = rules.get(name).map(str::to_owned);
            css::length(&given.or_else(|| attribute(node, name))?)
        };
        let (width, height) = (measure("width"), measure("height"));
        // A picture nobody can see is there only to tell its sender that the message was opened.
        if [width, height]
            .iter()
            .any(|size| size.is_some_and(|size| size <= 2.))
        {
            return;
        }
        let picture = Picture {
            source,
            label: attribute(node, "alt").unwrap_or_default(),
            width,
            height,
            link: place.style.link.clone(),
        };
        // Pictures side by side stay side by side, and one in the middle of a line parts it.
        if self.out.open && self.out.line.is_blank() {
            self.out.open = false;
            self.out.line = Text::default();
        }
        if !self.out.open
            && let Some(Block::Pictures(pictures)) = self.out.blocks.last_mut()
        {
            pictures.push(picture);
            return;
        }
        self.out.push(Block::Pictures(vec![picture]));
    }

    fn table(&mut self, node: &Handle, place: &Place, depth: usize) -> Result<(), TooComplex> {
        let mut rows: Vec<Vec<Handle>> = vec![];
        let mut waiting: Vec<Handle> = node.children.borrow().iter().rev().cloned().collect();
        let mut captions = vec![];
        while let Some(part) = waiting.pop() {
            match name(&part) {
                Some("tbody" | "thead" | "tfoot") => {
                    waiting.extend(part.children.borrow().iter().rev().cloned());
                }
                Some("tr") => {
                    let rules = self.rules(&part, "tr");
                    if rules.hides() {
                        continue;
                    }
                    let cells = part.children.borrow();
                    let cells = cells
                        .iter()
                        .filter(|cell| matches!(name(cell), Some("td" | "th")));
                    rows.push(cells.cloned().collect());
                }
                Some("caption") => captions.push(part),
                _ => {}
            }
        }
        for caption in captions {
            self.block(&caption, place, false, depth)?;
        }
        rows.retain(|row| !row.is_empty());
        // One column holds a message together and says nothing of its own.
        if rows.iter().all(|row| row.len() == 1) {
            return self.under_another(&rows, place, depth);
        }
        self.out.end();
        let read = self.cells(&rows, place, depth);
        match read {
            Ok(table) if table.iter().flatten().any(|cell| !cell.lines.is_empty()) => {
                self.out.push(Block::Table(table));
                Ok(())
            }
            Ok(_) => Ok(()),
            Err(reason) => {
                self.refuse(reason)?;
                self.under_another(&rows, place, depth)
            }
        }
    }

    /// The cells of a table as blocks one under the other.
    fn under_another(
        &mut self,
        rows: &[Vec<Handle>],
        place: &Place,
        depth: usize,
    ) -> Result<(), TooComplex> {
        for cell in rows.iter().flatten() {
            let rules = self.rules(cell, "td");
            if rules.hides() {
                continue;
            }
            if let Err(reason) = rules.check("td") {
                self.refuse(reason)?;
            }
            let mut place = place.clone();
            rules.apply(&mut place.style);
            place.style.ground = None;
            self.block(cell, &place, false, depth)?;
        }
        Ok(())
    }

    /// The cells of a table that holds data: lines of text, in as many columns in every row.
    fn cells(
        &mut self,
        rows: &[Vec<Handle>],
        place: &Place,
        depth: usize,
    ) -> Result<Vec<Vec<Cell>>, TooComplex> {
        let mut table = vec![];
        for row in rows {
            let mut cells = vec![];
            for cell in row {
                cells.push(self.cell(cell, place, depth)?);
            }
            table.push(cells);
        }
        let widest = table.iter().map(|row| columns(row)).max().unwrap_or(0);
        if widest > 12 || table.iter().any(|row| columns(row) != widest) {
            return Err(TooComplex::Layout);
        }
        Ok(table)
    }

    fn cell(&mut self, node: &Handle, place: &Place, depth: usize) -> Result<Cell, TooComplex> {
        let tag = name(node).unwrap_or_default().to_owned();
        let rules = self.rules(node, &tag);
        if rules.has_pictured_ground() {
            return Err(TooComplex::Ground);
        }
        let count = |name| attribute(node, name).and_then(|count| count.parse::<usize>().ok());
        if count("rowspan").is_some_and(|rows| rows > 1) {
            return Err(TooComplex::Layout);
        }
        let mut place = place.clone();
        rules.apply(&mut place.style);
        let ground = std::mem::take(&mut place.style.ground);
        place.style.bold |= tag == "th";
        if let Some(align) = attribute(node, "align").or(rules.get("text-align").map(str::to_owned))
        {
            place.align = match align.to_lowercase().as_str() {
                "center" => Align::Center,
                "right" | "end" => Align::End,
                _ => Align::Start,
            };
        }
        let mut lines = vec![];
        let mut letters = 0;
        for block in self.apart(node, &place, depth)? {
            match block {
                Block::Text(text) => {
                    letters += text.words().len();
                    lines.push(text);
                }
                // More than lines of text in a cell is a page laid out with a table.
                _ => return Err(TooComplex::Layout),
            }
        }
        if letters > 900 {
            return Err(TooComplex::Layout);
        }
        Ok(Cell {
            lines,
            head: tag == "th",
            ground,
            span: count("colspan").unwrap_or(1).clamp(1, 12),
        })
    }
}

fn columns(row: &[Cell]) -> usize {
    row.iter().map(|cell| cell.span).sum()
}

fn inner_text(node: &Handle) -> String {
    let mut out = String::new();
    for child in node.children.borrow().iter() {
        match &child.data {
            NodeData::Text { contents } => out.push_str(&contents.borrow()),
            _ => out.push_str(&inner_text(child)),
        }
    }
    out
}

//! What is written, as the HTML that goes out.

use super::*;

/// Escapes what would be read as HTML.
pub(super) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Writes lines, and opens and closes the lists and the quotes they are in.
#[derive(Default)]
struct Writer {
    html: String,
    open: Vec<&'static str>,
}

impl Writer {
    fn close_to(&mut self, depth: usize) {
        while self.open.len() > depth {
            if let Some(tag) = self.open.pop() {
                let item = if tag == "blockquote" { "" } else { "</li>" };
                self.html.push_str(&format!("{item}</{tag}>"));
            }
        }
    }
    fn item(&mut self, tag: &'static str, depth: usize, first: Option<i64>, words: &str) {
        if self.open.first() == Some(&"blockquote") {
            self.close_to(0);
        }
        self.close_to(depth + 1);
        let goes_on = self.open.len() == depth + 1 && self.open.last() == Some(&tag);
        if goes_on {
            self.html.push_str("</li>");
        } else {
            self.close_to(depth);
        }
        while self.open.len() <= depth {
            let start = first.filter(|first| *first != 1 && self.open.len() == depth);
            let start = start.map_or(String::new(), |first| format!(" start=\"{first}\""));
            self.html.push_str(&format!("<{tag}{start}>"));
            self.open.push(tag);
            if self.open.len() <= depth {
                self.html.push_str("<li>");
            }
        }
        self.html.push_str("<li>");
        self.html.push_str(words);
    }
    fn quote(&mut self) {
        if self.open != ["blockquote"] {
            self.close_to(0);
            self.html.push_str(
                "<blockquote style=\"margin:0 0 0 0.8ex;border-left:1px solid #cccccc;padding-left:1ex\">",
            );
            self.open.push("blockquote");
        }
    }
    fn line(&mut self, words: &str, depth: usize, align: Align) {
        let mut style = String::new();
        if depth > 0 {
            style.push_str(&format!("margin-left:{}px;", depth * 40));
        }
        match align {
            Align::Start => {}
            Align::Center => style.push_str("text-align:center;"),
            Align::End => style.push_str("text-align:right;"),
        }
        let style = if style.is_empty() {
            style
        } else {
            format!(" style=\"{style}\"")
        };
        let words = if words.is_empty() { "<br>" } else { words };
        self.html.push_str(&format!("<div{style}>{words}</div>"));
    }
}

impl Rich {
    /// Whether there is anything plain text cannot say.
    pub fn is_rich(&self) -> bool {
        self.marks().next().is_some()
            || self.text.lines().any(|line| {
                let begin = begin(line);
                begin.kind == Kind::Bullet || begin.depth > 0 && begin.length < line.len()
            })
    }

    /// The mail as HTML, or none where plain text says it all.
    pub fn html(&self) -> Option<String> {
        self.is_rich().then(|| {
            let mut out = Writer::default();
            let mut start = 0;
            for line in self.text.split('\n') {
                self.write_line(start, line, &mut out);
                start += line.len() + 1;
            }
            out.close_to(0);
            out.html
        })
    }

    fn write_line(&self, start: usize, line: &str, out: &mut Writer) {
        let begin = begin(line);
        let words = self.pieces(start + begin.length..start + line.len());
        let align = self.look_at(start + line.len()).align;
        match begin.kind {
            Kind::Bullet => out.item("ul", begin.depth, None, &words),
            Kind::Number => {
                let digits = &line[begin.depth * INDENT.len()..begin.length - 2];
                out.item("ol", begin.depth, digits.parse().ok(), &words);
            }
            Kind::Quote => {
                out.quote();
                out.line(&words, 0, align);
            }
            Kind::Plain => {
                out.close_to(0);
                out.line(&words, begin.depth, align);
            }
        }
    }

    fn pieces(&self, place: Range<usize>) -> String {
        let mut out = String::new();
        let mut at = 0;
        for (length, look) in &self.runs {
            let (start, end) = (at.max(place.start), (at + length).min(place.end));
            at += length;
            if start < end {
                out.push_str(&self.piece(&self.text[start..end], look));
            }
        }
        out
    }

    fn piece(&self, words: &str, look: &Look) -> String {
        if let Some(picture) = look.picture.and_then(|at| self.pictures.get(at)) {
            return format!(
                "<img src=\"data:{}\" alt=\"{}\" style=\"max-width:100%\">",
                escaped(&picture.data),
                escaped(&picture.name)
            );
        }
        // Several spaces in a row, and the first of a line, would fall together.
        let mut html = escaped(words)
            .replace("  ", "&nbsp; ")
            .replace('\t', "&nbsp;&nbsp; ");
        let mut style = String::new();
        if let Some(color) = look.color {
            style.push_str(&format!("color:#{color:06x};"));
        }
        if let Some(ground) = look.ground {
            style.push_str(&format!("background-color:#{ground:06x};"));
        }
        if let Some(scale) = look.scale.filter(|scale| *scale != 1.) {
            style.push_str(&format!("font-size:{}%;", (scale * 100.).round()));
        }
        if !style.is_empty() {
            html = format!("<span style=\"{style}\">{html}</span>");
        }
        for (is, tag) in [
            (look.strike, "s"),
            (look.underline, "u"),
            (look.italic, "i"),
            (look.bold, "b"),
        ] {
            if is {
                html = format!("<{tag}>{html}</{tag}>");
            }
        }
        match &look.link {
            Some(link) => format!("<a href=\"{}\">{html}</a>", escaped(link)),
            None => html,
        }
    }
}

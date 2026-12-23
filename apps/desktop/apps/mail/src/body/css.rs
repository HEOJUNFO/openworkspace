//! As much of a message's styles as tells how its words look, and whether they are laid out in a way text is not.

use super::{Style, TooComplex};
use std::collections::HashSet;

/// Declarations in the order they were given: the last one of a name holds.
#[derive(Clone, Debug, Default)]
pub struct Rules(Vec<(String, String)>);

/// Elements that stand in a line: a ground behind them marks words, and lays nothing out.
const IN_LINE: [&str; 17] = [
    "a", "abbr", "b", "big", "code", "em", "font", "i", "img", "mark", "s", "small", "span",
    "strong", "sub", "sup", "u",
];

impl Rules {
    pub fn read(&mut self, style: &str) {
        for declaration in style.split(';') {
            let Some((name, value)) = declaration.split_once(':') else {
                continue;
            };
            let value = value.replace("!important", "").trim().to_lowercase();
            if !value.is_empty() {
                self.0.push((name.trim().to_lowercase(), value));
            }
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        let found = self.0.iter().rev().find(|(given, _)| given == name)?;
        Some(&found.1)
    }

    /// Whether a browser would not show it.
    pub fn hides(&self) -> bool {
        let nothing = |name: &str| {
            self.get(name)
                .and_then(length)
                .is_some_and(|size| size == 0.)
        };
        self.get("display") == Some("none")
            || self.get("visibility") == Some("hidden")
            || self
                .get("opacity")
                .is_some_and(|value| value.parse() == Ok(0.))
            || nothing("font-size")
            || nothing("max-height")
    }

    /// Refuses what places things beside or over one another, and grounds that are more than paper.
    pub fn check(&self, tag: &str) -> Result<(), TooComplex> {
        let in_line = IN_LINE.contains(&tag);
        if let Some(display) = self.get("display") {
            let beside = ["flex", "grid", "table", "inline-block"];
            let apart = !in_line && tag != "table" && tag != "td" && tag != "th" && tag != "li";
            if apart && beside.iter().any(|kind| display.contains(kind)) {
                return Err(TooComplex::Layout);
            }
        }
        let floats = self.get("float").is_some_and(|side| side != "none");
        let placed = matches!(self.get("position"), Some("absolute" | "fixed" | "sticky"));
        let columns = ["column-count", "columns", "column-width"];
        let columned = columns
            .iter()
            .any(|name| self.get(name).is_some_and(|given| given != "auto"));
        if floats && tag != "img" && tag != "table" || placed || columned {
            return Err(TooComplex::Layout);
        }
        if self.has_pictured_ground() {
            return Err(TooComplex::Ground);
        }
        let paper = in_line
            || matches!(
                tag,
                "html" | "body" | "blockquote" | "pre" | "td" | "th" | "tr"
            );
        if !paper && self.ground().is_some() {
            return Err(TooComplex::Ground);
        }
        Ok(())
    }
    pub fn has_pictured_ground(&self) -> bool {
        ["background-image", "background"].iter().any(|name| {
            let given = self.get(name).unwrap_or_default();
            given.contains("url(") || given.contains("gradient(")
        })
    }

    /// The ground, where it is another than the paper's.
    fn ground(&self) -> Option<u32> {
        let given = self
            .0
            .iter()
            .rev()
            .find(|(name, _)| name == "background-color" || name == "background")?;
        let ground = color(&given.1).or_else(|| given.1.split_whitespace().find_map(color))?;
        let paper = [16, 8, 0]
            .iter()
            .all(|shift| ground >> shift & 0xff >= 0xee);
        (!paper).then_some(ground)
    }

    /// Whether a paragraph keeps a distance from others, where the styles say.
    pub fn is_apart(&self) -> Option<bool> {
        let whole = self.get("margin").map(|margin| {
            let sides: Vec<_> = margin.split_whitespace().map(length).collect();
            [sides.first(), sides.get(2).or(sides.first())]
                .iter()
                .any(|side| side.copied().flatten().unwrap_or(9.) > 3.)
        });
        let side = |name| self.get(name).and_then(length).map(|size| size > 3.);
        match (side("margin-top"), side("margin-bottom")) {
            (None, None) => whole,
            (top, bottom) => Some(top.unwrap_or(false) || bottom.unwrap_or(false)),
        }
    }
    /// Whether it draws a line over itself, as programs do above the message they answer.
    pub fn is_ruled(&self) -> bool {
        let given = self.get("border-top").unwrap_or_default();
        !given.is_empty() && !given.contains("none") && !given.starts_with('0')
    }

    pub fn apply(&self, style: &mut Style) {
        if let Some(weight) = self.get("font-weight") {
            let heavy = weight.parse::<u32>().map(|weight| weight >= 600);
            style.bold = heavy.unwrap_or(weight.starts_with("bold"));
        }
        if let Some(slant) = self.get("font-style") {
            style.italic = slant.starts_with("italic") || slant.starts_with("oblique");
        }
        let lines = [
            self.get("text-decoration"),
            self.get("text-decoration-line"),
        ];
        for line in lines.into_iter().flatten() {
            style.underline = line.contains("underline");
            style.strike = line.contains("line-through");
        }
        if let Some(color) = self.get("color").and_then(color) {
            style.color = Some(color);
        }
        if let Some(ground) = self.ground() {
            style.ground = Some(ground);
        }
        if let Some(size) = self.get("font-size") {
            style.scale = scale(size);
        }
        if let Some(family) = self.get("font-family") {
            style.code = family.contains("monospace") || family.contains("courier");
        }
    }
}

/// How much larger than ordinary text a size is, or none where it is about as large.
fn scale(size: &str) -> Option<f32> {
    let named = [
        ("xx-small", 0.7),
        ("x-small", 0.75),
        ("smaller", 0.85),
        ("small", 0.85),
        ("larger", 1.2),
        ("xx-large", 2.),
        ("x-large", 1.5),
        ("large", 1.2),
    ];
    if let Some((_, scale)) = named.iter().find(|(name, _)| *name == size) {
        return Some(*scale);
    }
    let relative = size
        .strip_suffix("em")
        .map(|size| size.trim_end_matches('r'))
        .and_then(|size| size.parse::<f32>().ok())
        .or_else(|| {
            let part = size.strip_suffix('%')?.parse::<f32>().ok()?;
            Some(part / 100.)
        });
    let scale = relative.or_else(|| Some(length(size)? / 15.))?;
    (!(0.8..1.2).contains(&scale)).then(|| scale.clamp(0.75, 2.4))
}

/// A length in pixels, where it is one.
pub fn length(given: &str) -> Option<f32> {
    let given = given.trim();
    let units = [
        ("px", 1.),
        ("pt", 4. / 3.),
        ("in", 96.),
        ("cm", 37.8),
        ("mm", 3.78),
        ("rem", 16.),
        ("em", 16.),
        ("ex", 8.),
        ("", 1.),
    ];
    let (unit, times) = units.iter().find(|(unit, _)| given.ends_with(unit))?;
    let number: f32 = given[..given.len() - unit.len()].trim().parse().ok()?;
    number.is_finite().then_some(number * times)
}

/// `#abc`, `#aabbcc`, `rgb(…)` and the names senders use, as `0xRRGGBB`.
pub fn color(given: &str) -> Option<u32> {
    let given = given.trim().to_lowercase();
    if let Some(digits) = given.strip_prefix('#') {
        let value = u32::from_str_radix(digits, 16).ok()?;
        return match digits.len() {
            3 => Some(
                [8, 4, 0]
                    .iter()
                    .fold(0, |all, shift| (all << 8) | (((value >> shift) & 0xf) * 17)),
            ),
            6 => Some(value),
            8 => Some(value >> 8),
            _ => None,
        };
    }
    if let Some(inner) = given
        .strip_prefix("rgb")
        .and_then(|rest| rest.split_once('('))
    {
        let parts: Vec<f32> = inner
            .1
            .trim_end_matches(')')
            .split([',', ' ', '/'])
            .filter(|part| !part.is_empty())
            .map(|part| part.trim_end_matches('%').parse().ok())
            .collect::<Option<_>>()?;
        if parts.len() < 3 || parts.get(3) == Some(&0.) {
            return None;
        }
        let channel = |at: usize| parts[at].clamp(0., 255.) as u32;
        return Some(channel(0) << 16 | channel(1) << 8 | channel(2));
    }
    let names = [
        ("black", 0),
        ("windowtext", 0),
        ("white", 0xff_ff_ff),
        ("window", 0xff_ff_ff),
        ("red", 0xff_00_00),
        ("darkred", 0x8b_00_00),
        ("maroon", 0x80_00_00),
        ("orange", 0xff_a5_00),
        ("yellow", 0xff_ff_00),
        ("lightyellow", 0xff_ff_e0),
        ("gold", 0xff_d7_00),
        ("green", 0x00_80_00),
        ("darkgreen", 0x00_64_00),
        ("lime", 0x00_ff_00),
        ("lightgreen", 0x90_ee_90),
        ("olive", 0x80_80_00),
        ("teal", 0x00_80_80),
        ("aqua", 0x00_ff_ff),
        ("cyan", 0x00_ff_ff),
        ("blue", 0x00_00_ff),
        ("navy", 0x00_00_80),
        ("darkblue", 0x00_00_8b),
        ("lightblue", 0xad_d8_e6),
        ("purple", 0x80_00_80),
        ("magenta", 0xff_00_ff),
        ("fuchsia", 0xff_00_ff),
        ("pink", 0xff_c0_cb),
        ("brown", 0xa5_2a_2a),
        ("gray", 0x80_80_80),
        ("grey", 0x80_80_80),
        ("darkgray", 0xa9_a9_a9),
        ("dimgray", 0x69_69_69),
        ("silver", 0xc0_c0_c0),
        ("lightgray", 0xd3_d3_d3),
        ("lightgrey", 0xd3_d3_d3),
    ];
    let found = names.iter().find(|(name, _)| *name == given)?;
    Some(found.1)
}

/// The rules of the message's own sheets.
#[derive(Default)]
pub struct Sheet {
    /// Rules for an element, a class or both, which are followed.
    plain: Vec<(Option<String>, Option<String>, Rules)>,
    /// Rules that hang on more than that, by what they end in. They only tell whether the layout is one of a page.
    other: Vec<(String, Rules)>,
}

impl Sheet {
    pub fn read(&mut self, sheet: &str) {
        let sheet = sheet.replace("<!--", "").replace("-->", "");
        let mut rest = sheet.as_str();
        while let Some(open) = rest.find('{') {
            let selector = rest[..open].rsplit([';', '}']).next().unwrap_or("").trim();
            let close = end(&rest[open..]) + open;
            let inner = &rest[open + 1..close.max(open + 1)];
            if let Some(kind) = selector.strip_prefix('@') {
                // Sheets for another width, for print or for the dark are not for this reader.
                let kind = kind.trim().to_lowercase();
                if matches!(kind.as_str(), "media screen" | "media all") {
                    self.read(inner);
                }
            } else {
                let mut rules = Rules::default();
                rules.read(inner);
                for selector in selector.split(',') {
                    self.add(selector.trim(), &rules);
                }
            }
            rest = rest.get(close + 1..).unwrap_or("");
        }
    }

    fn add(&mut self, selector: &str, rules: &Rules) {
        let selector = selector.to_lowercase();
        let Some(last) = selector
            .split([' ', '>', '+', '~'])
            .rfind(|part| !part.is_empty())
        else {
            return;
        };
        let named = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|letter| letter.is_alphanumeric() || matches!(letter, '-' | '_'))
        };
        let (tag, class) = last.split_once('.').unwrap_or((last, ""));
        let tag_fits = tag.is_empty() || tag == "*" || named(tag);
        if last == selector && tag_fits && (class.is_empty() || named(class)) {
            let some = |text: &str| (!text.is_empty() && text != "*").then(|| text.to_owned());
            self.plain.push((some(tag), some(class), rules.clone()));
        } else if !last.contains(':') {
            let ends = match class.split('.').next().filter(|class| !class.is_empty()) {
                Some(class) => format!(".{class}"),
                None => tag.split(['[', '#']).next().unwrap_or("").to_owned(),
            };
            self.other.push((ends, rules.clone()));
        }
    }

    /// The rules for an element: first those for all of its kind, then those for its classes.
    pub fn of(&self, tag: &str, classes: &[String]) -> Rules {
        let mut out = Rules::default();
        for classed in [false, true] {
            for (wanted, class, rules) in &self.plain {
                let fits = wanted.as_ref().is_none_or(|wanted| wanted == tag)
                    && class.as_ref().is_none_or(|class| classes.contains(class));
                if fits && class.is_some() == classed {
                    out.0.extend(rules.0.iter().cloned());
                }
            }
        }
        out
    }

    pub fn check(&self, used: &HashSet<String>) -> Result<(), TooComplex> {
        let reaching = self.other.iter().filter(|(ends, _)| used.contains(ends));
        for (ends, rules) in reaching {
            rules.check(ends)?;
        }
        Ok(())
    }
}

/// Where the block that opens at the start closes.
fn end(text: &str) -> usize {
    let mut deep = 0;
    for (at, letter) in text.char_indices() {
        match letter {
            '{' => deep += 1,
            '}' => deep -= 1,
            _ => {}
        }
        if deep == 0 {
            return at;
        }
    }
    text.len()
}

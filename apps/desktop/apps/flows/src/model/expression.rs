//! The jq expressions of a definition, `${ … }`, as far as an editor reads them: a path to a variable, a text with
//! paths in it, and the parts of a condition. A computation stays the text it is; the server checks it.

use serde_json::Value;

/// A path read from a variable: `$context.extract.amount` is `context` and `extract`, `amount`.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    pub variable: String,
    pub path: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Name(String),
    At(usize),
}
impl From<&str> for Part {
    fn from(name: &str) -> Self {
        Self::Name(name.to_owned())
    }
}

/// A piece of a value as the editor shows it: words, or a variable's chip.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Words(String),
    Variable(Reference),
}

pub fn is_expression(text: &str) -> bool {
    let text = text.trim();
    text.starts_with("${") && text.ends_with('}')
}

/// What stands between `${` and `}`.
pub fn body(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix("${")
        .and_then(|text| text.strip_suffix('}'))
        .unwrap_or(text)
        .trim()
}

pub fn written(body: &str) -> String {
    format!("${{ {body} }}")
}

/// A text as JSON and jq write it.
pub fn quoted(text: &str) -> String {
    Value::from(text).to_string()
}

fn is_name(text: &str) -> bool {
    let mut letters = text.bytes();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
        && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == b'_')
}

impl Reference {
    pub fn new(variable: &str, path: impl IntoIterator<Item = Part>) -> Self {
        Self {
            variable: variable.to_owned(),
            path: path.into_iter().collect(),
        }
    }

    /// The reference as jq.
    pub fn written(&self) -> String {
        let mut out = format!("${}", self.variable);
        for part in &self.path {
            match part {
                Part::At(at) => out.push_str(&format!("[{at}]")),
                Part::Name(name) if is_name(name) => out.push_str(&format!(".{name}")),
                Part::Name(name) => out.push_str(&format!("[{}]", quoted(name))),
            }
        }
        out
    }

    /// The plain path an expression reads, when it is only that.
    pub fn read(source: &str) -> Option<Self> {
        path(&tokens(source)?)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Number(String),
    Words(Vec<Words>),
    Variable(String),
    Name(String),
    Mark(&'static str),
}

/// A part of a quoted text: letters, or an interpolated expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Words {
    Plain(String),
    Inner(Vec<Placed>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub token: Token,
    pub at: usize,
}

const MARKS: [&str; 24] = [
    "//", "==", "!=", "<=", ">=", "|", ",", ".", "[", "]", "{", "}", "(", ")", ":", ";", "?", "<",
    ">", "+", "-", "*", "/", "%",
];

/// The tokens of an expression, or nothing where it has none that could be read.
pub fn tokens(source: &str) -> Option<Vec<Placed>> {
    let bytes = source.as_bytes();
    let mut found = vec![];
    let mut at = 0;
    while at < bytes.len() {
        let rest = &source[at..];
        let first = rest.chars().next()?;
        if first.is_whitespace() {
            at += first.len_utf8();
            continue;
        }
        if first == '#' {
            at += rest.find('\n').unwrap_or(rest.len());
            continue;
        }
        let length = |part: &str, takes: fn(char) -> bool| {
            part.find(|letter| !takes(letter)).unwrap_or(part.len())
        };
        let word = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
        let starts = |letter: char| letter.is_ascii_alphabetic() || letter == '_';
        let (token, size) = if first.is_ascii_digit() {
            let size = length(rest, |letter| letter.is_ascii_digit() || letter == '.');
            (Token::Number(rest[..size].to_owned()), size)
        } else if first == '"' {
            let (words, size) = quoted_words(rest)?;
            (Token::Words(words), size)
        } else if first == '$' && rest[1..].starts_with(starts) {
            let size = length(&rest[1..], word) + 1;
            (Token::Variable(rest[1..size].to_owned()), size)
        } else if starts(first) {
            let size = length(rest, word);
            (Token::Name(rest[..size].to_owned()), size)
        } else {
            let mark = MARKS.into_iter().find(|mark| rest.starts_with(mark))?;
            (Token::Mark(mark), mark.len())
        };
        found.push(Placed { token, at });
        at += size;
    }
    Some(found)
}

/// The quoted text at the start of `source`, and its length with both quotes.
fn quoted_words(source: &str) -> Option<(Vec<Words>, usize)> {
    let bytes = source.as_bytes();
    let mut parts = vec![];
    let mut words = String::new();
    let mut at = 1;
    loop {
        let next = source[at..].chars().next()?;
        if next == '"' {
            at += 1;
            break;
        }
        if next != '\\' {
            words.push(next);
            at += next.len_utf8();
            continue;
        }
        match *bytes.get(at + 1)? {
            b'(' => {
                let end = at + 2 + closing(&source[at + 2..])?;
                if !words.is_empty() {
                    parts.push(Words::Plain(std::mem::take(&mut words)));
                }
                parts.push(Words::Inner(tokens(&source[at + 2..end])?));
                at = end + 1;
                continue;
            }
            b'u' => {
                let code = u32::from_str_radix(source.get(at + 2..at + 6)?, 16).ok()?;
                words.push(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
                at += 6;
                continue;
            }
            b'n' => words.push('\n'),
            b't' => words.push('\t'),
            b'r' => words.push('\r'),
            other @ (b'"' | b'\\' | b'/') => words.push(other as char),
            _ => return None,
        }
        at += 2;
    }
    if !words.is_empty() || parts.is_empty() {
        parts.push(Words::Plain(words));
    }
    Some((parts, at))
}

/// The place of the parenthesis that closes an interpolation.
fn closing(source: &str) -> Option<usize> {
    let (mut depth, mut quoted, mut escaped) = (1, false, false);
    for (at, letter) in source.char_indices() {
        if escaped {
            escaped = false;
        } else if quoted {
            match letter {
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
        } else {
            match letter {
                '"' => quoted = true,
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

fn path(tokens: &[Placed]) -> Option<Reference> {
    let mark = |at: usize, mark: &str| matches!(tokens.get(at), Some(Placed { token: Token::Mark(found), .. }) if *found == mark);
    if mark(0, "(") && mark(tokens.len() - 1, ")") && tokens.len() > 2 {
        return path(&tokens[1..tokens.len() - 1]);
    }
    let Token::Variable(variable) = &tokens.first()?.token else {
        return None;
    };
    let mut parts = vec![];
    let mut at = 1;
    while at < tokens.len() {
        if mark(at, "?") {
            at += 1;
            continue;
        }
        if mark(at, "[") && mark(at + 2, "]") {
            parts.push(match &tokens[at + 1].token {
                Token::Number(number) => Part::At(number.parse().ok()?),
                token => Part::Name(plain(token)?),
            });
            at += 3;
            continue;
        }
        if !mark(at, ".") {
            return None;
        }
        match &tokens.get(at + 1)?.token {
            Token::Name(name) => parts.push(Part::Name(name.clone())),
            Token::Mark("[") => {
                at += 1;
                continue;
            }
            token => parts.push(Part::Name(plain(token)?)),
        }
        at += 2;
    }
    Some(Reference {
        variable: variable.clone(),
        path: parts,
    })
}

/// A quoted text without anything in it.
fn plain(token: &Token) -> Option<String> {
    match token {
        Token::Words(parts) => match parts.as_slice() {
            [Words::Plain(words)] => Some(words.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// A value of a step's input as pieces: words, one chip, or words with chips in them. A value that cannot be shown
/// that way, such as a computation, has none and is shown as the expression it is.
pub fn pieces(value: &Value) -> Option<Vec<Piece>> {
    let text = value.as_str()?;
    if !is_expression(text) {
        return Some(match text {
            "" => vec![],
            text => vec![Piece::Words(text.to_owned())],
        });
    }
    let tokens = tokens(body(text))?;
    if let Some(path) = path(&tokens) {
        return Some(vec![Piece::Variable(path)]);
    }
    let [
        Placed {
            token: Token::Words(parts),
            ..
        },
    ] = tokens.as_slice()
    else {
        return None;
    };
    parts
        .iter()
        .map(|part| match part {
            Words::Plain(words) => Some(Piece::Words(words.clone())),
            Words::Inner(tokens) => path(tokens).map(Piece::Variable),
        })
        .collect()
}

/// Pieces as the value a definition keeps: words as they are, one chip as `${ path }`, a mix as a jq text.
pub fn value(pieces: &[Piece]) -> String {
    let words = |piece: &Piece| match piece {
        Piece::Words(words) => Some(words.clone()),
        Piece::Variable(_) => None,
    };
    if let Some(words) = pieces.iter().map(words).collect::<Option<Vec<_>>>() {
        return words.concat();
    }
    if let [Piece::Variable(reference)] = pieces {
        return written(&reference.written());
    }
    let mut out = String::from("\"");
    for piece in pieces {
        match piece {
            Piece::Words(words) => {
                let quoted = quoted(words);
                out.push_str(&quoted[1..quoted.len() - 1]);
            }
            Piece::Variable(reference) => out.push_str(&format!("\\({})", reference.written())),
        }
    }
    out.push('"');
    written(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_text_with_variables_reads_back_as_it_was() {
        for text in [
            "Hello",
            "${ $context.read.text }",
            "${ $workflow.input[0].data.name }",
            r#"${ $context["a name"].b }"#,
            r#"${ "Say \"hi\"\n to \($context.read.title), \($item)" }"#,
            r#"${ "\($context.a)\($context.b)" }"#,
        ] {
            let read = pieces(&json!(text)).unwrap_or_else(|| panic!("{text}"));
            assert_eq!(value(&read), text);
        }
        for text in ["${ $context.a + 1 }", "${ [1, 2] }", "${ $a | length }"] {
            assert_eq!(pieces(&json!(text)), None, "{text}");
        }
    }
}

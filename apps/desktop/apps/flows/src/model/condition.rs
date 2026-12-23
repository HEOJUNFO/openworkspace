//! The conditions a form can show: a variable, how it compares and a value, joined by "and" or "or" and grouped by
//! parentheses. Any other condition stays the expression it is.

use super::expression::{self, Reference, Token, body, is_expression, quoted, tokens, written};
use serde_json::Value;

/// An operand left open keeps a draft that is not finished editable, and the server's check refuses it.
pub const UNFINISHED: &str = "${ () }";
pub const DEEPEST: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Is,
    IsNot,
    More,
    AtLeast,
    Less,
    AtMost,
    Contains,
    Empty,
}
impl Operator {
    pub const ALL: [Self; 8] = [
        Self::Is,
        Self::IsNot,
        Self::More,
        Self::AtLeast,
        Self::Less,
        Self::AtMost,
        Self::Contains,
        Self::Empty,
    ];
    /// Its sign in jq; "contains" and "empty" are written with functions.
    fn sign(self) -> &'static str {
        match self {
            Self::Is => "==",
            Self::IsNot => "!=",
            Self::More => ">",
            Self::AtLeast => ">=",
            Self::Less => "<",
            Self::AtMost => "<=",
            Self::Contains | Self::Empty => "",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Is => "flows.operator.is",
            Self::IsNot => "flows.operator.isNot",
            Self::More => "flows.operator.more",
            Self::AtLeast => "flows.operator.atLeast",
            Self::Less => "flows.operator.less",
            Self::AtMost => "flows.operator.atMost",
            Self::Contains => "flows.operator.contains",
            Self::Empty => "flows.operator.empty",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    pub left: Option<Reference>,
    pub operator: Operator,
    pub right: String,
    pub missing: bool,
    /// The value stands in quotes: "5" as a text and not the number.
    pub quoted: bool,
    /// `contains` asked of the value itself and not of its text, as a list is asked.
    pub direct: bool,
}
impl Default for Condition {
    fn default() -> Self {
        Self {
            left: None,
            operator: Operator::Is,
            right: String::new(),
            missing: true,
            quoted: false,
            direct: false,
        }
    }
}

struct Literal {
    right: String,
    missing: bool,
    quoted: bool,
}

fn literal(text: &str) -> Option<Literal> {
    let of = |right: &str, missing, quoted| {
        Some(Literal {
            right: right.to_owned(),
            missing,
            quoted,
        })
    };
    if text == "()" {
        return of("", true, false);
    }
    match serde_json::from_str(text).ok()? {
        Value::String(words) => of(&words, false, true),
        Value::Number(_) | Value::Bool(_) => of(text, false, false),
        _ => None,
    }
}

/// `item` reads a condition on the items of a list, where `.` is the item.
pub fn read(when: &str, item: bool) -> Option<Condition> {
    let body = if is_expression(when) {
        body(when)
    } else {
        when
    };
    if body.contains('\n') || body.is_empty() {
        return None;
    }
    let left = |source: &str| {
        let whole = match source.strip_prefix('.') {
            Some("") if item => "$item".to_owned(),
            Some(rest) if item && rest.starts_with('[') => format!("$item{rest}"),
            Some(_) if item => format!("$item{source}"),
            _ => source.to_owned(),
        };
        // An optional or computed path is not simplified by a change of what stands beside it.
        Reference::read(&whole).filter(|reference| item || reference.written() == whole)
    };
    let of = |reference: Reference, operator, literal: Literal, direct| Condition {
        left: Some(reference),
        operator,
        right: literal.right,
        missing: literal.missing,
        quoted: literal.quoted,
        direct,
    };
    let inner = body
        .strip_prefix('(')
        .and_then(|body| body.strip_suffix(')'))
        .unwrap_or(body);
    for (at, _) in inner.match_indices(" | ").filter(|(at, _)| *at > 0) {
        let rest = &inner[at + 3..];
        let (direct, rest) = match rest.strip_prefix("tostring | ") {
            Some(rest) => (false, rest),
            None => (true, rest),
        };
        let given = rest
            .strip_prefix("contains(")
            .and_then(|rest| rest.strip_suffix(')'))
            .filter(|given| {
                *given == "()" || given.len() > 1 && given.starts_with('"') && given.ends_with('"')
            });
        if let Some(given) = given {
            return Some(of(
                left(&inner[..at])?,
                Operator::Contains,
                literal(given)?,
                direct,
            ));
        }
    }
    let empty = body
        .strip_prefix('(')
        .and_then(|body| body.strip_suffix(" == \"\")"));
    if let Some((first, second)) = empty.and_then(|both| both.split_once(" == null or "))
        && first == second
    {
        return Some(Condition {
            left: Some(left(first)?),
            operator: Operator::Empty,
            missing: false,
            ..Condition::default()
        });
    }
    let signs = [
        Operator::Is,
        Operator::IsNot,
        Operator::AtLeast,
        Operator::AtMost,
        Operator::More,
        Operator::Less,
    ];
    let compared = body.match_indices(' ').find_map(|(at, _)| {
        let rest = &body[at + 1..];
        signs.into_iter().find_map(|operator| {
            let right = rest.strip_prefix(operator.sign())?.strip_prefix(' ')?;
            (at > 0 && !right.is_empty()).then_some((at, operator, right))
        })
    });
    if let Some((at, operator, right)) = compared {
        return Some(of(left(&body[..at])?, operator, literal(right)?, false));
    }
    matches!(body, "true" | "()").then(|| Condition {
        missing: body == "()",
        ..Condition::default()
    })
}

/// A number as the page writes it.
fn number(text: &str) -> Option<String> {
    let number: f64 = text.trim().parse().ok()?;
    number.is_finite().then(|| number.to_string())
}

/// `words` says that the variable is a text, so that `5` stays the text "5".
pub fn write(condition: &Condition, item: bool, words: bool) -> String {
    let Some(left) = &condition.left else {
        return UNFINISHED.to_owned();
    };
    let mut path = left.written();
    if item {
        let fields = &path[left.variable.len() + 1..];
        path = if fields.starts_with('.') {
            fields.to_owned()
        } else {
            format!(".{fields}")
        };
    }
    let right = condition.right.as_str();
    // An operand left open has no value on purpose: a comparison that is not finished never turns into "true".
    let open = !item && right.is_empty();
    let text = if open { "()".into() } else { quoted(right) };
    match condition.operator {
        Operator::Contains => {
            let through = if condition.direct { "" } else { "tostring | " };
            written(&format!("({path} | {through}contains({text}))"))
        }
        Operator::Empty => written(&format!("({path} == null or {path} == \"\")")),
        operator => {
            let value = match number(right) {
                _ if words || open => text,
                Some(number) => number,
                None if matches!(right, "true" | "false") => right.to_owned(),
                None => text,
            };
            written(&format!("{path} {} {value}", operator.sign()))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    All,
    Any,
}
impl Join {
    fn word(self) -> &'static str {
        match self {
            Self::All => "and",
            Self::Any => "or",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    One(Condition),
    Group(Rules),
}

/// Conditions joined alike. Each keeps the text it was read from, so that a change of one leaves the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    pub parts: Vec<String>,
    pub join: Join,
    pub rows: Vec<Row>,
    pub always: bool,
}

struct Parts {
    parts: Vec<String>,
    join: Option<Join>,
    wrapped: bool,
}

fn parts(source: &str) -> Option<Parts> {
    let tokens = tokens(source)?;
    let (mut parts, mut join, mut depth, mut start) = (vec![], None, 0, 0);
    let mut wrapped = source.starts_with('(') && source.ends_with(')');
    for (index, found) in tokens.iter().enumerate() {
        if let Token::Mark(mark) = found.token {
            match mark {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                _ => {}
            }
            if depth < 0 {
                return None;
            }
            if depth == 0 && found.at != source.len() - 1 {
                wrapped = false;
            }
        }
        let word = match &found.token {
            Token::Name(name) if name == "and" => Join::All,
            Token::Name(name) if name == "or" => Join::Any,
            _ => continue,
        };
        let field = index > 0 && tokens[index - 1].token == Token::Mark(".");
        if depth > 0 || field {
            continue;
        }
        if join.is_some_and(|join| join != word) {
            return None;
        }
        join = Some(word);
        parts.push(source[start..found.at].trim().to_owned());
        start = found.at + word.word().len();
    }
    if depth > 0 {
        return None;
    }
    parts.push(source[start..].trim().to_owned());
    Some(Parts {
        parts,
        join,
        wrapped,
    })
}

fn group(body: &str, depth: usize) -> Option<Rules> {
    if depth > DEEPEST {
        return None;
    }
    let Parts {
        mut parts, join, ..
    } = parts(body)?;
    let several = parts.len() > 1;
    let mut rows = vec![];
    for part in &mut parts {
        let Some(row) = read(part, false) else {
            if !self::parts(part)?.wrapped {
                return None;
            }
            rows.push(Row::Group(group(
                part[1..part.len() - 1].trim(),
                depth + 1,
            )?));
            continue;
        };
        if part == "true" && (depth > 1 || several) {
            return None;
        }
        // A bare pipe spans the whole expression: it is grouped before another comparison joins it.
        if row.operator == Operator::Contains && !part.starts_with('(') {
            if several {
                return None;
            }
            *part = format!("({part})");
        }
        rows.push(Row::One(row));
    }
    Some(Rules {
        parts,
        join: join.unwrap_or(Join::All),
        rows,
        always: body == "true",
    })
}

/// The rules of a condition, where a form can show them.
pub fn rules(when: &str) -> Option<Rules> {
    if !is_expression(when) && when != "true" {
        return None;
    }
    group(
        if is_expression(when) {
            body(when)
        } else {
            when
        },
        1,
    )
}

pub fn joined(parts: &[String], join: Join) -> String {
    written(&parts.join(&format!(" {} ", join.word())))
}

/// The rules of a group as a part of the group around it.
pub fn nested(parts: &[String], join: Join) -> String {
    format!("({})", parts.join(&format!(" {} ", join.word())))
}

/// Whether the rules hold for values given by hand, where each names one that was given.
pub fn holds(rules: &Rules, input: &Value) -> Option<bool> {
    let each = rules.rows.iter().map(|row| match row {
        Row::Group(rules) => holds(rules, input),
        Row::One(condition) => {
            let left = condition.left.as_ref().filter(|left| {
                !condition.missing && left.variable == "workflow" && left.path.len() == 2
            })?;
            let [expression::Part::Name(first), expression::Part::Name(key)] = &left.path[..]
            else {
                return None;
            };
            let value = input.get(key).filter(|_| first == "input")?;
            let words = |value: &Value| {
                value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
            };
            let order = match (value.as_f64(), condition.right.parse::<f64>()) {
                (Some(left), Ok(right)) if !condition.quoted => left.partial_cmp(&right)?,
                _ if value.is_string() == condition.quoted => {
                    words(value).as_str().cmp(&condition.right)
                }
                _ => return None,
            };
            Some(match condition.operator {
                Operator::Is => order.is_eq(),
                Operator::IsNot => order.is_ne(),
                Operator::More => order.is_gt(),
                Operator::AtLeast => order.is_ge(),
                Operator::Less => order.is_lt(),
                Operator::AtMost => order.is_le(),
                Operator::Contains => words(value).contains(&condition.right),
                Operator::Empty => value.is_null() || value == "",
            })
        }
    });
    let each: Vec<bool> = each.collect::<Option<_>>()?;
    Some(match rules.join {
        Join::All => each.into_iter().all(|holds| holds),
        Join::Any => each.into_iter().any(|holds| holds),
    })
}

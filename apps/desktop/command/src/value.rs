//! JSON as the other command line reads and writes it, which is as JavaScript does.

use serde_json::{Number, Value};

/// Reads JSON. A text cut in the middle of a character outside the basic plane, as JavaScript cuts one, is read with a
/// mark in that place and not refused.
pub fn parse(bytes: &[u8]) -> Option<Value> {
    let read = |bytes: &[u8]| serde_json::from_slice(bytes).ok().map(whole);
    read(bytes).or_else(|| read(mended(std::str::from_utf8(bytes).ok()?).as_bytes()))
}

/// JavaScript has one kind of number and writes `1.0` as `1`.
fn whole(value: Value) -> Value {
    match value {
        Value::Number(number) => Value::Number(match number.as_f64() {
            Some(float) if number.is_f64() && float.fract() == 0.0 && float.abs() < 9.0e15 => {
                (float as i64).into()
            }
            _ => number,
        }),
        Value::Array(items) => items.into_iter().map(whole).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .map(|(name, value)| (name, whole(value)))
            .collect(),
        value => value,
    }
}

/// Replaces each half of a pair of surrogates that stands alone.
fn mended(text: &str) -> String {
    let half = |at: usize| {
        let digits = text.get(at..at + 6)?.strip_prefix("\\u")?;
        u16::from_str_radix(digits, 16)
            .ok()
            .filter(|unit| (0xd800..0xe000).contains(unit))
    };
    let (mut made, mut at) = (String::with_capacity(text.len()), 0);
    while let Some(letter) = text[at..].chars().next() {
        let taken = match (letter, half(at)) {
            ('\\', Some(high))
                if high < 0xdc00 && half(at + 6).is_some_and(|low| low >= 0xdc00) =>
            {
                12
            }
            ('\\', Some(_)) => {
                made.push('\u{fffd}');
                at += 6;
                continue;
            }
            // Whatever follows belongs to it: `\\ud800` is a backslash and a word.
            ('\\', None) => 1 + text[at + 1..].chars().next().map_or(0, char::len_utf8),
            _ => letter.len_utf8(),
        };
        made.push_str(&text[at..at + taken]);
        at += taken;
    }
    made
}

pub fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// A value in a line of text: a word as it is, anything else as JSON.
pub fn shown(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// A number as someone types it. What JavaScript knows and nobody means, such as Infinity, is none.
pub fn number(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}
pub fn numeral(number: f64) -> Value {
    whole(Number::from_f64(number).map_or(Value::Null, Value::Number))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_and_broken_characters_are_read_as_javascript_reads_them() {
        let read = parse(br#"{"b":1.0,"a":[2.5,9007199254740993],"cut":"a\ud83d","whole":"\ud83d\ude00","said":"\\ud83d"}"#).unwrap();
        assert_eq!(
            read.to_string(),
            "{\"b\":1,\"a\":[2.5,9007199254740993],\"cut\":\"a\u{fffd}\",\"whole\":\"\u{1f600}\",\"said\":\"\\\\ud83d\"}"
        );
        assert_eq!(parse(b"{oops"), None);
        assert_eq!(
            (number(" 3 "), number("many"), number("inf"), numeral(3.0)),
            (Some(3.0), None, None, json!(3))
        );
    }
}

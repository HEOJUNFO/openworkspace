//! Money and plain numbers, as both languages write them. The workspace counts in ISO 4217 codes; a currency without a
//! sign of its own is written by its code.

use crate::{texts::Language, workspace::Words};
use gpui::{App, SharedString};

/// How a currency is written in English and in Chinese.
const SIGNS: [(&str, &str, &str); 12] = [
    ("USD", "$", "US$"),
    ("CNY", "CN\u{a5}", "\u{a5}"),
    ("EUR", "\u{20ac}", "\u{20ac}"),
    ("GBP", "\u{a3}", "\u{a3}"),
    ("JPY", "\u{a5}", "JP\u{a5}"),
    ("HKD", "HK$", "HK$"),
    ("TWD", "NT$", "NT$"),
    ("KRW", "\u{20a9}", "\u{20a9}"),
    ("INR", "\u{20b9}", "\u{20b9}"),
    ("AUD", "A$", "AU$"),
    ("CAD", "CA$", "CA$"),
    ("VND", "\u{20ab}", "\u{20ab}"),
];
/// The currencies that have no smaller unit.
const WHOLE: [&str; 4] = ["JPY", "KRW", "VND", "CLP"];

/// `$4,200.00`, or `US$4,200.00` in Chinese. Without a currency it is the number alone.
pub fn money(amount: f64, currency: Option<&str>, cx: &App) -> SharedString {
    write(amount, currency, cx.language()).into()
}

/// A number with its thousands apart, and at most `places` after the point, without zeros at the end.
pub fn number(value: f64, places: usize) -> String {
    let text = fixed(value, places);
    match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_owned(),
        false => text,
    }
}

fn write(amount: f64, currency: Option<&str>, language: Language) -> String {
    let Some(code) = currency.filter(|code| !code.is_empty()) else {
        return number(amount, 2);
    };
    let places = if WHOLE.contains(&code) { 0 } else { 2 };
    let sum = fixed(amount.abs(), places);
    let minus = if amount < 0. { "-" } else { "" };
    match SIGNS.iter().find(|(known, _, _)| *known == code) {
        Some((_, english, chinese)) => {
            let sign = if language == Language::Chinese {
                chinese
            } else {
                english
            };
            format!("{minus}{sign}{sum}")
        }
        None => format!("{minus}{code}\u{a0}{sum}"),
    }
}

fn fixed(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    let (whole, rest) = text.split_once('.').unwrap_or((&text, ""));
    let (minus, digits) = whole
        .strip_prefix('-')
        .map_or(("", whole), |digits| ("-", digits));
    let mut out = String::from(minus);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if !rest.is_empty() {
        out.push('.');
        out.push_str(rest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_as_it_is_read() {
        let english = |amount, code| write(amount, Some(code), Language::English);
        assert_eq!(english(4200., "USD"), "$4,200.00");
        assert_eq!(english(-1234567.5, "EUR"), "-\u{20ac}1,234,567.50");
        assert_eq!(english(980., "JPY"), "\u{a5}980");
        assert_eq!(english(12., "CHF"), "CHF\u{a0}12.00");
        let chinese = |amount, code| write(amount, Some(code), Language::Chinese);
        assert_eq!(chinese(4200., "CNY"), "\u{a5}4,200.00");
        assert_eq!(chinese(4200., "USD"), "US$4,200.00");
        assert_eq!(write(1200.5, None, Language::English), "1,200.5");
        assert_eq!(number(3., 2), "3");
    }
}

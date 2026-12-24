//! A rule, taken apart into rows a form can show, put together again, and written as an expression.

use super::*;

/// A rule taken apart into rows, where it is made of nothing more.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Parted {
    pub(super) any: bool,
    pub(super) negated: bool,
    pub(super) rows: Vec<(String, String, String)>,
}
pub(super) fn part_rule(rule: &Value) -> Option<Parted> {
    let negated = rule["op"] == "not";
    let rule = if negated { &rule["rule"] } else { rule };
    let any = rule["op"] == "or";
    let leaves = if any || rule["op"] == "and" {
        rule["rules"].as_array()?.clone()
    } else {
        vec![rule.clone()]
    };
    let rows = leaves.iter().map(|leaf| {
        let operator = leaf["op"].as_str().filter(|op| OPERATORS.contains(op))?;
        let words = |value: &Value| match value.as_str() {
            Some(text) => text.to_owned(),
            None => value.to_string(),
        };
        let value = match operator {
            "exists" => String::new(),
            "in" => leaf["values"]
                .as_array()?
                .iter()
                .map(words)
                .collect::<Vec<_>>()
                .join(", "),
            _ => words(&leaf["value"]),
        };
        Some((
            leaf["attribute"].as_str()?.to_owned(),
            operator.to_owned(),
            value,
        ))
    });
    Some(Parted {
        any,
        negated,
        rows: rows.collect::<Option<_>>()?,
    })
}
/// The rule the rows make. None while a value is missing in all of them.
pub(super) fn whole_rule(parted: &Parted) -> Option<Value> {
    let leaf = |(attribute, operator, value): &(String, String, String)| {
        let value = value.trim();
        if attribute.is_empty() || (operator != "exists" && value.is_empty()) {
            return None;
        }
        Some(match operator.as_str() {
            "exists" => json!({ "op": "exists", "attribute": attribute }),
            "in" => {
                let values = value.split([',', '\u{ff0c}']).map(str::trim);
                let values: Vec<_> = values.filter(|value| !value.is_empty()).collect();
                json!({ "op": "in", "attribute": attribute, "values": values })
            }
            operator => json!({ "op": operator, "attribute": attribute, "value": value }),
        })
    };
    let mut leaves: Vec<_> = parted.rows.iter().filter_map(leaf).collect();
    let rule = match leaves.len() {
        0 => return None,
        1 => leaves.remove(0),
        _ => json!({ "op": if parted.any { "or" } else { "and" }, "rules": leaves }),
    };
    Some(if parted.negated {
        json!({ "op": "not", "rule": rule })
    } else {
        rule
    })
}
/// The rule as an expression, as the workspace writes it. `within` is how tightly what stands around it binds.
pub(super) fn in_words(rule: &Value, within: u8) -> String {
    let attribute = rule["attribute"].as_str().unwrap_or_default();
    let list = |of: &Value, by: &str, within: u8| {
        let parts = of.as_array().into_iter().flatten();
        parts
            .map(|part| in_words(part, within))
            .collect::<Vec<_>>()
            .join(by)
    };
    match rule["op"].as_str().unwrap_or_default() {
        "or" => {
            let words = list(&rule["rules"], " || ", 1);
            if within > 1 {
                format!("({words})")
            } else {
                words
            }
        }
        "and" => {
            let words = list(&rule["rules"], " && ", 2);
            if within > 2 {
                format!("({words})")
            } else {
                words
            }
        }
        "not" => {
            let words = in_words(&rule["rule"], 3);
            let plain = matches!(rule["rule"]["op"].as_str(), Some("eq" | "neq" | "in"));
            if plain {
                format!("!({words})")
            } else {
                format!("!{words}")
            }
        }
        "exists" => format!("has({attribute})"),
        "eq" => format!("{attribute} == {}", rule["value"]),
        "neq" => format!("{attribute} != {}", rule["value"]),
        "in" => {
            let values = rule["values"].as_array().into_iter().flatten();
            let values: Vec<_> = values.map(Value::to_string).collect();
            format!("{attribute} in [{}]", values.join(", "))
        }
        operator => format!("{attribute}.{operator}({})", rule["value"]),
    }
}

#[cfg(test)]
mod tests {
    use super::{Parted, in_words, part_rule, whole_rule};

    fn row(attribute: &str, operator: &str, value: &str) -> (String, String, String) {
        (attribute.into(), operator.into(), value.into())
    }

    #[test]
    fn a_rule_is_the_same_after_it_was_taken_apart() {
        let parted = Parted {
            any: true,
            negated: true,
            rows: vec![
                row("title", "contains", "Lead"),
                row("location", "in", "Berlin, Paris"),
                row("custom.tier", "exists", ""),
            ],
        };
        let rule = whole_rule(&parted).unwrap();
        assert_eq!(part_rule(&rule), Some(parted));
        assert_eq!(
            in_words(&rule, 0),
            r#"!(title.contains("Lead") || location in ["Berlin", "Paris"] || has(custom.tier))"#
        );
    }
    #[test]
    fn rows_without_a_value_are_left_out() {
        let rows = vec![row("title", "eq", ""), row("location", "neq", "Berlin")];
        let rule = whole_rule(&Parted {
            rows,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(in_words(&rule, 0), r#"location != "Berlin""#);
        assert_eq!(whole_rule(&Parted::default()), None);
    }
}

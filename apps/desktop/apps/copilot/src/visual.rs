//! What an answer shows instead of says: a chart, a few things side by side, a form. It is data only: nothing in it
//! names a place or an action. The rules are `visual` of modules/copilot/contracts/visual.ts; whatever breaks them is
//! no visual.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub name: String,
    pub values: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub text: String,
    pub progress: Option<f32>,
    pub image: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub label: String,
    /// `text`, `number`, `select`, `date` or `time`.
    pub kind: String,
    pub options: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Visual {
    /// `kind` is `bar`, `line` or `pie`.
    Chart {
        kind: String,
        title: String,
        labels: Vec<String>,
        series: Vec<Series>,
        unit: String,
    },
    /// `kind` is `metrics`, `timeline`, `columns`, `tabs`, `details` or `gallery`.
    Items {
        kind: String,
        title: String,
        items: Vec<Item>,
    },
    Form {
        title: String,
        fields: Vec<Field>,
    },
}

fn short(value: &Value, limit: usize) -> Option<String> {
    let text = value.as_str()?;
    (text.chars().count() <= limit && !text.trim().is_empty()).then(|| text.to_owned())
}
fn list(value: &Value, limit: usize) -> Option<&[Value]> {
    let list = value.as_array()?;
    (!list.is_empty() && list.len() <= limit).then_some(list)
}
/// Different short names.
fn labels(value: &Value, limit: usize) -> Option<Vec<String>> {
    let labels: Vec<_> = list(value, limit)?
        .iter()
        .map(|label| short(label, 60))
        .collect::<Option<_>>()?;
    let once = |(at, label): (usize, &String)| !labels[..at].contains(label);
    labels.iter().enumerate().all(once).then_some(labels)
}

fn item(value: &Value) -> Option<Item> {
    let progress = match &value["progress"] {
        Value::Null => None,
        progress => Some(
            progress
                .as_f64()
                .filter(|share| (0. ..=100.).contains(share))? as f32,
        ),
    };
    let image = match &value["image"] {
        Value::Null => None,
        image => Some(short(image, 180)?),
    };
    Some(Item {
        label: short(&value["label"], 100)?,
        text: short(&value["text"], 1600)?,
        progress,
        image,
    })
}

fn field(value: &Value) -> Option<Field> {
    let kind = value["type"].as_str()?;
    let options = match (kind, &value["options"]) {
        ("select", options) => labels(options, 12)?,
        ("text" | "number" | "date" | "time", Value::Null) => vec![],
        _ => return None,
    };
    Some(Field {
        label: short(&value["label"], 60)?,
        kind: kind.to_owned(),
        options,
    })
}

impl Visual {
    /// `form` says that the block itself is named one.
    pub fn parse(source: &str, form: bool) -> Option<Self> {
        if source.len() > 24_000 {
            return None;
        }
        let value: Value = serde_json::from_str(source).ok()?;
        let title = short(&value["title"], 100)?;
        let kind = match value["kind"].as_str() {
            Some(kind) if !form || kind == "form" => kind,
            None if form && value["kind"].is_null() => "form",
            _ => return None,
        };
        match kind {
            "form" => {
                let fields: Vec<_> = list(&value["fields"], 8)?
                    .iter()
                    .map(field)
                    .collect::<Option<_>>()?;
                let once = |(at, field): (usize, &Field)| {
                    fields[..at].iter().all(|other| other.label != field.label)
                };
                (fields.iter().enumerate().all(once)).then_some(Self::Form { title, fields })
            }
            "bar" | "line" | "pie" => Self::chart(kind, title, &value),
            "columns" if value["items"].is_null() => {
                // Numbers to compare sometimes arrive as a chart: each label is a column of its own.
                let Self::Chart {
                    labels,
                    series,
                    unit,
                    ..
                } = Self::chart(kind, String::new(), &value)?
                else {
                    return None;
                };
                let text = |at: usize| {
                    let rows = series.iter();
                    let rows = rows.map(|row| format!("{}: {}{unit}", row.name, row.values[at]));
                    rows.collect::<Vec<_>>().join("\n")
                };
                let items = labels.iter().enumerate().map(|(at, label)| Item {
                    label: label.clone(),
                    text: text(at),
                    progress: None,
                    image: None,
                });
                Some(Self::Items {
                    kind: kind.into(),
                    title,
                    items: items.collect(),
                })
            }
            "metrics" | "timeline" | "columns" | "tabs" | "details" | "gallery" => {
                let dated = |entry: &Value| {
                    // Some timelines name the day in a field of its own.
                    let mut entry = entry.clone();
                    let date = entry["date"].clone();
                    if kind == "timeline" && !date.is_null() {
                        if entry["label"].is_null() {
                            entry["label"] = date;
                        } else if entry["text"].is_null() {
                            entry["text"] = entry["label"].take();
                            entry["label"] = date;
                        }
                    }
                    item(&entry)
                };
                let items: Vec<_> = list(&value["items"], 12)?
                    .iter()
                    .map(dated)
                    .collect::<Option<_>>()?;
                let pictured = kind != "gallery" || items.iter().all(|item| item.image.is_some());
                pictured.then_some(Self::Items {
                    kind: kind.into(),
                    title,
                    items,
                })
            }
            _ => None,
        }
    }

    fn chart(kind: &str, title: String, value: &Value) -> Option<Self> {
        let unit = match &value["unit"] {
            Value::Null => String::new(),
            unit => (unit.as_str().filter(|unit| unit.chars().count() <= 20))?.to_owned(),
        };
        let (axis, rows) = if value["labels"].is_null() && value["series"].is_null() {
            // One row of numbers may come as a label and a value for each.
            let points = list(&value["items"], 24)?;
            let axis = points.iter().map(|point| point["label"].clone()).collect();
            let values: Vec<_> = points.iter().map(|point| point["value"].clone()).collect();
            let row = serde_json::json!([{ "name": title, "values": values }]);
            (Value::Array(axis), row)
        } else {
            (value["labels"].clone(), value["series"].clone())
        };
        let most = match kind {
            "pie" => 8,
            "columns" => 12,
            _ => 24,
        };
        let labels = labels(&axis, most)?;
        let mut series = vec![];
        for row in list(&rows, 6)? {
            let values: Vec<f64> = row["values"]
                .as_array()?
                .iter()
                .map(Value::as_f64)
                .collect::<Option<_>>()?;
            let whole = values.len() == labels.len();
            let shares = kind != "pie"
                || (values.iter().all(|value| *value >= 0.)
                    && values.iter().any(|value| *value > 0.));
            if !whole || !shares {
                return None;
            }
            series.push(Series {
                name: short(&row["name"], 60)?,
                values,
            });
        }
        Some(Self::Chart {
            kind: kind.into(),
            title,
            labels,
            series,
            unit,
        })
    }

    /// The same in words, for whoever copies the answer.
    pub fn text(&self) -> String {
        let (title, lines): (_, Vec<String>) = match self {
            Self::Chart {
                title,
                labels,
                series,
                unit,
                ..
            } => {
                let point = |row: &Series, at: usize| {
                    format!("{} {}", labels[at], amount(row.values[at], unit))
                };
                let alone = series.len() == 1 && series[0].name == *title;
                let lines = if alone {
                    (0..labels.len()).map(|at| point(&series[0], at)).collect()
                } else {
                    let row = |row: &Series| {
                        let points: Vec<_> = (0..labels.len()).map(|at| point(row, at)).collect();
                        format!("{} \u{b7} {}", row.name, points.join(", "))
                    };
                    series.iter().map(row).collect()
                };
                (title, lines)
            }
            Self::Items { title, items, .. } => {
                let line = |item: &Item| {
                    let progress = item.progress.map(|share| format!(" ({share}%)"));
                    let progress = progress.unwrap_or_default();
                    format!("{} \u{b7} {}{progress}", item.label, item.text)
                };
                (title, items.iter().map(line).collect())
            }
            Self::Form { title, fields } => (
                title,
                fields.iter().map(|field| field.label.clone()).collect(),
            ),
        };
        format!("{title}\n{}", lines.join("\n"))
    }
}

/// A number as people read it, with its unit where it stands: `$1,200`, `4.5 km`, `30%`.
pub fn amount(value: f64, unit: &str) -> String {
    let sign = if value < 0. { "-" } else { "" };
    let text = format!("{}", value.abs());
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let whole = whole
        .parse()
        .map_or(whole.to_owned(), ows_ui::texts::grouped);
    let part = if part.is_empty() {
        String::new()
    } else {
        format!(".{part}")
    };
    let mut letters = unit.chars();
    match letters.next() {
        None => format!("{sign}{whole}{part}"),
        Some(first @ ('$' | '\u{a3}' | '\u{a5}' | '\u{20ac}')) => {
            format!("{sign}{first}{whole}{part}{}", letters.as_str())
        }
        Some(first) => {
            let space = if first.is_ascii_alphabetic() { " " } else { "" };
            format!("{sign}{whole}{part}{space}{unit}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_is_read_and_a_broken_one_is_none() {
        let chart = r#"{"kind":"line","title":"Orders","labels":["Jan","Feb"],"series":[{"name":"North","values":[1200,900.5]}],"unit":"$"}"#;
        let chart = Visual::parse(chart, false).unwrap();
        assert_eq!(chart.text(), "Orders\nNorth \u{b7} Jan $1,200, Feb $900.5");
        for broken in [
            r#"{"kind":"line","title":"Orders","labels":["Jan"],"series":[{"name":"North","values":[1,2]}]}"#,
            r#"{"kind":"pie","title":"Orders","labels":["Jan"],"series":[{"name":"North","values":[-1]}]}"#,
            r#"{"kind":"script","title":"Orders"}"#,
            "[]",
        ] {
            assert_eq!(Visual::parse(broken, false), None, "{broken}");
        }
    }

    #[test]
    fn points_items_and_forms() {
        let points = r#"{"kind":"bar","title":"Open","items":[{"label":"Ada","value":3},{"label":"Lin","value":5}]}"#;
        assert_eq!(
            Visual::parse(points, false).unwrap().text(),
            "Open\nAda 3\nLin 5"
        );
        let dated =
            r#"{"kind":"timeline","title":"Plan","items":[{"date":"1 May","label":"Start"}]}"#;
        assert_eq!(
            Visual::parse(dated, false).unwrap().text(),
            "Plan\n1 May \u{b7} Start"
        );
        let form = r#"{"title":"Trip","fields":[{"label":"Where","type":"text"},{"label":"Class","type":"select","options":["A","B"]}]}"#;
        assert!(
            matches!(Visual::parse(form, true), Some(Visual::Form { fields, .. }) if fields.len() == 2)
        );
        assert_eq!(Visual::parse(form, false), None);
    }

    #[test]
    fn amounts() {
        assert_eq!(amount(-1234.5, "$"), "-$1,234.5");
        assert_eq!(
            (amount(30., "%"), amount(4., "km")),
            ("30%".into(), "4 km".into())
        );
    }
}

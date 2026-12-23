//! Writes the Rust types of the capabilities in `schema/`. An object becomes a struct, named by the field it is in; two
//! equal objects of a module become one. Where a schema offers alternatives, the struct holds the fields of all of
//! them, and `kind` or `type` says which one was meant.

use serde_json::{Map, Value};
use std::{collections::HashMap, env, fmt::Write, fs, path::Path};

const WORDS: [&str; 24] = [
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "extern", "fn",
    "for", "if", "impl", "in", "loop", "match", "mod", "move", "ref", "return", "self", "type",
    "use",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=schema");
    let mut files: Vec<_> = fs::read_dir("schema")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    let mut out = String::new();
    for file in files {
        let module = snake(file.file_stem().unwrap().to_str().unwrap());
        let capabilities: Vec<Value> =
            serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let mut types = Types::default();
        // Names of the prelude and of the capabilities themselves are no types' names.
        for name in [
            "Value", "Option", "String", "Vec", "Box", "Result", "Default", "BTreeMap",
        ] {
            types.taken.insert(name.into(), 1);
        }
        for capability in &capabilities {
            let id = capability["id"].as_str().unwrap();
            types.taken.insert(pascal(id.split_once('.').unwrap().1), 1);
        }
        let mut listed = String::new();
        for capability in &capabilities {
            let id = capability["id"].as_str().unwrap();
            let name = pascal(id.split_once('.').unwrap().1);
            types.sending = true;
            let input = types.named(&capability["input"], &format!("{name}Input"));
            types.sending = false;
            let output = &capability["output"];
            // `chat.conversation.list` answers conversations, and `chat.conversation.create` one of the same type.
            let noun = pascal(id.split('.').rev().nth(1).unwrap());
            let thing = fields(output).filter(|thing| thing.required.contains(&"id".into()));
            let output = if kind(output) == Some("array") {
                format!("Vec<{}>", types.of(&output["items"], &noun))
            } else if let Some(thing) = thing {
                types.object(thing, &noun)
            } else {
                types.named(output, &format!("{name}Output"))
            };
            writeln!(
                listed,
                "/// `{id}`\npub struct {name};\nimpl Capability for {name} {{\n    const ID: &'static str = {id:?};\n    type Input = {input};\n    type Output = {output};\n}}"
            )
            .unwrap();
        }
        writeln!(
            out,
            "#[allow(unused_imports)]\npub mod {module} {{\nuse super::{{Capability, Value}};\nuse serde::{{Deserialize, Serialize}};\nuse std::collections::BTreeMap;\n{listed}{}}}",
            types.out
        )
        .unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("api.rs"), out).unwrap();
}

#[derive(Default)]
struct Types {
    out: String,
    /// The struct of a shape, by the shape's text.
    known: HashMap<String, String>,
    taken: HashMap<String, usize>,
    /// Whether it is an input: there a field left out keeps what is, and `null` takes it away.
    sending: bool,
}

/// An object with fields, or the union of the fields of its alternatives.
struct Fields {
    fields: Map<String, Value>,
    required: Vec<String>,
}

impl Types {
    /// The type of a capability's whole input or output. One without fields is still a type of its own.
    fn named(&mut self, schema: &Value, name: &str) -> String {
        match fields(schema) {
            Some(fields) => self.object(fields, name),
            None if kind(schema) == Some("object") || schema == &Value::Object(Map::new()) => {
                if name.ends_with("Input") || kind(schema) == Some("object") {
                    self.object(
                        Fields {
                            fields: Map::new(),
                            required: vec![],
                        },
                        name,
                    )
                } else {
                    "Value".into()
                }
            }
            None => self.of(schema, name),
        }
    }

    fn of(&mut self, schema: &Value, name: &str) -> String {
        if let Some(fields) = fields(schema) {
            return self.object(fields, name);
        }
        if let Some(options) = alternatives(schema) {
            // Alternatives that are no objects: one type where they agree, and the plain value where they do not.
            // A text beside an object is the id alone of what the object is in full.
            let (whole, rest): (Vec<_>, Vec<_>) = options
                .iter()
                .cloned()
                .partition(|option| fields(option).is_some());
            if !whole.is_empty()
                && !rest.is_empty()
                && rest.iter().all(|option| kind(option) == Some("string"))
            {
                let whole = serde_json::json!({ "oneOf": whole });
                return format!("super::OrId<{}>", self.of(&whole, name));
            }
            let mut kinds: Vec<_> = options.iter().map(|option| self.of(option, name)).collect();
            kinds.dedup();
            return if kinds.len() == 1 {
                kinds.remove(0)
            } else {
                "Value".into()
            };
        }
        match kind(schema) {
            Some("string") => "String".into(),
            Some("integer") => "i64".into(),
            Some("number") => "f64".into(),
            Some("boolean") => "bool".into(),
            Some("array") => format!("Vec<{}>", self.of(&schema["items"], &singular(name))),
            Some("object") if schema["additionalProperties"].is_object() => format!(
                "BTreeMap<String, {}>",
                self.of(&schema["additionalProperties"], &singular(name))
            ),
            _ => "Value".into(),
        }
    }

    fn object(&mut self, object: Fields, name: &str) -> String {
        let shape = format!(
            "{}|{}|{}",
            Value::Object(object.fields.clone()),
            object.required.join(","),
            self.sending
        );
        let whole = name.ends_with("Input") || name.ends_with("Output");
        if !whole && let Some(known) = self.known.get(&shape) {
            return known.clone();
        }
        let taken = self.taken.entry(name.to_owned()).or_default();
        *taken += 1;
        let name = if *taken == 1 {
            name.to_owned()
        } else {
            format!("{name}{taken}")
        };
        if !whole {
            self.known.insert(shape, name.clone());
        }
        let mut body = String::new();
        for (field, schema) in &object.fields {
            let rust = field_name(field);
            let mut kind = self.of(schema, &pascal(field));
            // A shape may hold itself only through a list or a box, and schemas are finite: no box is needed.
            let mut attributes = String::new();
            if rust.trim_start_matches("r#") != field {
                write!(attributes, "rename = {field:?}").unwrap();
            }
            let optional = !object.required.contains(field);
            if optional && self.sending && nullable(schema) {
                kind = format!("Option<{kind}>");
            }
            if optional || nullable(schema) {
                kind = format!("Option<{kind}>");
                if !attributes.is_empty() {
                    attributes.push_str(", ");
                }
                attributes.push_str("skip_serializing_if = \"Option::is_none\"");
            }
            if !attributes.is_empty() {
                writeln!(body, "    #[serde({attributes})]").unwrap();
            }
            writeln!(body, "    pub {rust}: {kind},").unwrap();
        }
        writeln!(
            self.out,
            "#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(default)]\npub struct {name} {{\n{body}}}"
        )
        .unwrap();
        name
    }
}

fn kind(schema: &Value) -> Option<&str> {
    match &schema["type"] {
        Value::String(kind) => Some(kind),
        Value::Array(kinds) => kinds
            .iter()
            .filter_map(Value::as_str)
            .find(|kind| *kind != "null"),
        _ => None,
    }
}

fn nullable(schema: &Value) -> bool {
    let null = |value: &Value| value == "null";
    schema["nullable"] == true
        || schema["type"]
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(null))
        || alternatives(schema)
            .is_some_and(|options| options.iter().any(|option| null(&option["type"])))
}

fn alternatives(schema: &Value) -> Option<&Vec<Value>> {
    ["oneOf", "anyOf", "allOf"]
        .iter()
        .find_map(|key| schema[key].as_array())
}

fn fields(schema: &Value) -> Option<Fields> {
    let own = schema["properties"].as_object();
    let required = |schema: &Value| -> Vec<String> {
        schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|name| name.as_str().map(str::to_owned))
            .collect()
    };
    let mut fields_ = own.cloned().unwrap_or_default();
    let mut needed = required(schema);
    if let Some(options) = alternatives(schema) {
        let options: Vec<&Value> = options
            .iter()
            .filter(|option| option["type"] != "null" && **option != Value::Object(Map::new()))
            .collect();
        let parts: Vec<_> = options.iter().map(|option| fields(option)).collect();
        // Alternatives that only say which fields go together add nothing to the shape.
        if own.is_none() && (parts.is_empty() || parts.iter().any(Option::is_none)) {
            return None;
        }
        let all = schema.get("allOf").is_some();
        let mut common: Option<Vec<String>> = None;
        for part in parts.into_iter().flatten() {
            for (name, schema) in part.fields {
                merge(&mut fields_, name, schema);
            }
            common = Some(match common {
                None => part.required,
                Some(before) if all => before.into_iter().chain(part.required).collect(),
                Some(before) => before
                    .into_iter()
                    .filter(|name| part.required.contains(name))
                    .collect(),
            });
        }
        needed.extend(common.unwrap_or_default());
    }
    needed.retain(|name| fields_.contains_key(name));
    needed.sort();
    needed.dedup();
    (!fields_.is_empty()).then_some(Fields {
        fields: fields_,
        required: needed,
    })
}

/// Two alternatives that both have a field: the same type stays, and different ones become alternatives of the field.
fn merge(fields: &mut Map<String, Value>, name: String, schema: Value) {
    match fields.get_mut(&name) {
        None => drop(fields.insert(name, schema)),
        Some(known) if *known == schema => {}
        Some(known) => *known = serde_json::json!({ "anyOf": [known.take(), schema] }),
    }
}

fn words(text: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut before = ' ';
    for letter in text.chars() {
        if !letter.is_ascii_alphanumeric() {
            words.push(String::new());
        } else {
            if letter.is_ascii_uppercase() && before.is_ascii_lowercase() {
                words.push(String::new());
            }
            words.last_mut().unwrap().push(letter.to_ascii_lowercase());
        }
        before = letter;
    }
    words.retain(|word| !word.is_empty());
    words
}

fn pascal(text: &str) -> String {
    let name: String = words(text)
        .iter()
        .map(|word| word[..1].to_ascii_uppercase() + &word[1..])
        .collect();
    if name.starts_with(|first: char| first.is_ascii_digit()) || name.is_empty() {
        format!("N{name}")
    } else {
        name
    }
}

fn snake(text: &str) -> String {
    words(text).join("_")
}

fn field_name(field: &str) -> String {
    let name = snake(field);
    if WORDS.contains(&name.as_str()) {
        format!("r#{name}")
    } else if name.starts_with(|first: char| first.is_ascii_digit()) || name.is_empty() {
        format!("n{name}")
    } else {
        name
    }
}

fn singular(name: &str) -> String {
    if let Some(stem) = name.strip_suffix("ies") {
        format!("{stem}y")
    } else if name.ends_with("ss") || name.ends_with("us") {
        format!("{name}Item")
    } else if let Some(stem) = ["ches", "shes", "xes", "sses"].iter().find_map(|end| {
        name.ends_with(end)
            .then(|| name.strip_suffix("es").unwrap())
    }) {
        stem.to_owned()
    } else if let Some(stem) = name.strip_suffix('s') {
        stem.to_owned()
    } else {
        format!("{name}Item")
    }
}

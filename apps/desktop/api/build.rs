//! Writes the Rust types of the capabilities in `schema/`. An object becomes a struct, named by the field it is in and
//! kept with its capability; two equal objects of a module are one struct under both names. Where a schema offers alternatives, the struct holds the fields of all of
//! them, and `kind` or `type` says which one was meant.

use serde_json::{Map, Value};
use std::{collections::HashMap, env, fmt::Write, fs, path::Path};

const WORDS: [&str; 45] = [
    "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn", "else",
    "enum", "extern", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro",
    "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return", "static", "struct",
    "trait", "try", "type", "typeof", "unsafe", "unsized", "use", "virtual", "where", "while",
    "yield",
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
        let mut types = Types::of_module(&module);
        for capability in &capabilities {
            types.capability(capability);
        }
        writeln!(
            out,
            "#[allow(unused_imports)]\npub mod {module} {{\nuse super::{{Capability, Value}};\nuse std::collections::BTreeMap;\n{}}}",
            types.out
        )
        .unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("api.rs"), out).unwrap();
}

/// The types of a module. What a capability takes and answers is named after it, and what is inside of that stands in a
/// module of the capability's own: `drive.file.search` answers `drive::FileSearchOutput` with
/// `drive::file_search::File`. So a name depends on its capability alone, and stays when the client uses another one.
#[derive(Default)]
struct Types {
    module: String,
    out: String,
    /// Where the struct of a shape is, by the shape's text. Capabilities that share a shape share its struct.
    known: HashMap<String, String>,
    /// The capability at hand: its name, its module, what stands in that, the names there and their shapes.
    name: String,
    inside: String,
    own: String,
    taken: HashMap<String, usize>,
    named: HashMap<String, String>,
    /// Whether it is an input: there a field left out keeps what is, and `null` takes it away.
    sending: bool,
}

/// An object with fields, or the union of the fields of its alternatives.
struct Fields {
    fields: Map<String, Value>,
    required: Vec<String>,
}

impl Types {
    fn of_module(module: &str) -> Self {
        Self {
            module: module.to_owned(),
            ..Self::default()
        }
    }

    fn capability(&mut self, capability: &Value) {
        let id = capability["id"].as_str().unwrap();
        let name = pascal(id.split_once('.').unwrap().1);
        self.name.clone_from(&name);
        self.inside = field_name(id.split_once('.').unwrap().1);
        self.own.clear();
        self.named.clear();
        // Names the types themselves are written with are no types' names.
        self.taken = ["BTreeMap", "Option", "String", "Value", "Vec"]
            .map(|name| (name.to_owned(), 1))
            .into();
        self.sending = true;
        let input = self.named(&capability["input"], &format!("{name}Input"));
        self.sending = false;
        let output = &capability["output"];
        // `chat.conversation.list` answers conversations, and `chat.conversation.create` one of the same type.
        let noun = pascal(id.split('.').rev().nth(1).unwrap());
        let thing = fields(output).filter(|thing| thing.required.contains(&"id".into()));
        let output = if kind(output) == Some("array") {
            format!("Vec<{}>", self.of(&output["items"], &noun))
        } else if let Some(thing) = thing {
            self.object(thing, &noun)
        } else {
            self.named(output, &format!("{name}Output"))
        };
        writeln!(
            self.out,
            "/// `{id}`\npub struct {name};\nimpl Capability for {name} {{\n    const ID: &'static str = {id:?};\n    type Input = {input};\n    type Output = {output};\n}}"
        )
        .unwrap();
        if !self.own.is_empty() {
            writeln!(
                self.out,
                "/// What `{id}` takes and answers.\npub mod {} {{\nuse super::{{BTreeMap, Value}};\n{}}}",
                self.inside, self.own
            )
            .unwrap();
        }
    }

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
                return format!("crate::OrId<{}>", self.of(&whole, name));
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
        // The input and the output themselves stand beside the capability, under its name.
        let whole = [
            format!("{}Input", self.name),
            format!("{}Output", self.name),
        ];
        let whole = whole.iter().any(|whole| whole == name);
        let place = |name: &str| format!("crate::{}::{}::{name}", self.module, self.inside);
        if !whole && let Some(name) = self.named.get(&shape) {
            return place(name);
        }
        let mut name = name.to_owned();
        if !whole {
            let taken = self.taken.entry(name.clone()).or_default();
            *taken += 1;
            if *taken > 1 {
                write!(name, "{taken}").unwrap();
            }
            self.named.insert(shape.clone(), name.clone());
        }
        let place = if whole {
            format!("crate::{}::{name}", self.module)
        } else {
            place(&name)
        };
        let (mut body, mut read, mut write) = (String::new(), String::new(), String::new());
        for (field, schema) in &object.fields {
            let rust = field_name(field);
            let mut kind = self.of(schema, &pascal(field));
            // A shape may hold itself only through a list or a box, and schemas are finite: no box is needed.
            let optional = !object.required.contains(field);
            if optional && self.sending && nullable(schema) {
                kind = format!("Option<{kind}>");
            }
            if optional || nullable(schema) {
                kind = format!("Option<{kind}>");
            }
            // What an input needs is sent as `null` too: left out, it would be refused.
            let put = if optional || nullable(schema) && !self.sending {
                "put_some"
            } else {
                "put"
            };
            writeln!(read, "            {rust}: from.get({field:?}),").unwrap();
            writeln!(write, "        to.{put}({field:?}, &self.{rust});").unwrap();
            writeln!(body, "    pub {rust}: {kind},").unwrap();
        }
        if !whole && let Some(known) = self.known.get(&shape) {
            writeln!(self.own, "pub use {known} as {name};").unwrap();
            return place;
        }
        let out = if whole {
            &mut self.out
        } else {
            self.known.insert(shape, place.clone());
            &mut self.own
        };
        // Everything but the few names above is said in full: a capability may answer a `Reader` or a `Result` of its own.
        let mutable = if body.is_empty() { "" } else { "mut " };
        writeln!(
            out,
            "#[derive(Clone, Debug, Default, PartialEq)]
pub struct {name} {{
{body}}}
impl crate::wire::Wire for {name} {{
    fn read(value: Value) -> core::result::Result<Self, serde_json::Error> {{
        let {mutable}from = crate::wire::Reader::of(value);
        let read = Self {{
{read}        }};
        from.end(read)
    }}
    fn write(&self) -> Value {{
        let {mutable}to = crate::wire::Writer::default();
{write}        to.end()
    }}
}}
crate::wire::wired!({name});"
        )
        .unwrap();
        place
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
    } else if ["crate", "self", "super"].contains(&name.as_str()) {
        // These name a place, and `r#` does not make them a name of anything else.
        format!("{name}_")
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

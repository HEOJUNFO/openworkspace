//! What a step may read, by where it stands: what started the flow, what the steps before it on every way there gave,
//! and a loop's item inside the loop.

use super::{
    expression::{Part, Reference, body, is_expression},
    schedule,
    tree::{Filter, Kind, Node, Slot, read},
};
use serde_json::{Map, Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct Variable {
    pub reference: Reference,
    pub schema: Value,
}
impl Variable {
    fn new(reference: Reference, schema: Value) -> Self {
        Self { reference, schema }
    }
}

fn properties(schema: &Value) -> impl Iterator<Item = (&String, &Value)> {
    schema["properties"].as_object().into_iter().flatten()
}

fn input(path: &[&str]) -> Reference {
    let names = path.iter().map(|name| Part::from(*name));
    Reference::new("workflow", [Part::from("input")].into_iter().chain(names))
}

/// What the start of a flow gives its steps. `event` is what its event carries.
pub fn of_starter(definition: &Value, event: Option<&Value>) -> Vec<Variable> {
    let words = json!({ "type": "string" });
    if let Some(kind) = schedule::event(definition) {
        if kind == "chat.organizationgoal.addressed" {
            return vec![Variable::new(input(&["goal"]), words)];
        }
        let given = |path: &[&str]| {
            let names = path.iter().map(|name| Part::from(*name));
            let start = [Part::from("input"), Part::At(0)];
            Reference::new("workflow", start.into_iter().chain(names))
        };
        let data = event.cloned().unwrap_or(json!({ "type": "object" }));
        let mut found = vec![Variable::new(given(&["data"]), data.clone())];
        for (field, schema) in properties(&data) {
            found.push(Variable::new(given(&["data", field]), schema.clone()));
        }
        found.push(Variable::new(given(&["actorid"]), words.clone()));
        found.push(Variable::new(given(&["subject"]), words));
        return found;
    }
    let mut found = vec![];
    if schedule::is_timed(definition) {
        for day in ["yesterday", "today", "tomorrow"] {
            for edge in ["start", "end"] {
                let moment = json!({ "type": "string", "format": "date-time" });
                found.push(Variable::new(input(&["schedule", day, edge]), moment));
            }
        }
    }
    let schema = definition.pointer("/input/schema/document");
    if schedule::is_webhook(definition) {
        let schema = schema.cloned().unwrap_or(json!({ "type": "object" }));
        fields(&input(&[]), &schema, 2, &mut found);
        return found;
    }
    for (field, schema) in schema.into_iter().flat_map(properties) {
        found.push(Variable::new(input(&[field]), schema.clone()));
    }
    found
}

/// A value and its fields, some levels down.
fn fields(reference: &Reference, schema: &Value, levels: usize, found: &mut Vec<Variable>) {
    found.push(Variable::new(reference.clone(), schema.clone()));
    if levels == 0 {
        return;
    }
    for (field, schema) in properties(schema) {
        let mut inner = reference.clone();
        inner.path.push(Part::Name(field.clone()));
        fields(&inner, schema, levels - 1, found);
    }
}

fn record(fields: &Value) -> Value {
    let named = |name: &str| {
        name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
    };
    let shape = |field: &Value| match field["type"].as_str() {
        Some("date") => json!({ "type": ["string", "null"], "format": "date" }),
        Some(kind) => json!({ "type": [kind, "null"] }),
        None => json!({ "type": ["string", "null"] }),
    };
    let properties: Map<String, Value> = fields
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| named(name))
        .map(|(name, field)| (name.clone(), shape(field)))
        .collect();
    json!({ "type": "object", "properties": properties })
}

/// What a call gives. Some steps say themselves what they give: the fields of an extraction, the categories of a
/// classification, the shape of an agent's answer.
pub fn output_of(node: &Node, output: &Value) -> Value {
    let input = &node.task["with"];
    let mut output = output.clone();
    let mut declare = |field: &str, schema: Value| {
        if !output.is_object() {
            output = json!({ "type": "object" });
        }
        if !output["properties"].is_object() {
            output["properties"] = json!({});
        }
        output["properties"][field] = schema;
    };
    match node.capability() {
        Some("automation.ai.extract") => declare("values", record(&input["fields"])),
        Some("automation.ai.classify") => {
            if let Some(categories) = input["categories"].as_array() {
                declare(
                    "category",
                    json!({ "type": "string", "enum": categories.clone() }),
                );
            }
        }
        Some("automation.ai.ask") => declare(
            "items",
            match input["answer"].as_str() {
                Some("records") => json!({ "type": "array", "items": record(&input["fields"]) }),
                Some("list") => json!({ "type": "array", "items": { "type": "string" } }),
                _ => json!({ "type": "array", "maxItems": 0 }),
            },
        ),
        Some("copilot.agent.step") if input["output"].is_object() => {
            declare("answer", input["output"].clone());
        }
        _ => {}
    }
    output
}

/// The variables a step at a place may read. `output` answers what a capability gives, by the name a call has.
pub fn at(
    definition: &Value,
    slot: &Slot,
    output: &dyn Fn(&str) -> Option<Value>,
    event: Option<&Value>,
) -> Vec<Variable> {
    let mut found = of_starter(definition, event);
    visit(&read(definition), "/do", slot, output, &mut found);
    found
}

/// Whether the place was reached; what stands after it gives nothing.
fn visit(
    nodes: &[Node],
    sequence: &str,
    slot: &Slot,
    output: &dyn Fn(&str) -> Option<Value>,
    found: &mut Vec<Variable>,
) -> bool {
    for (index, node) in nodes.iter().enumerate() {
        if sequence == slot.sequence && index >= slot.index {
            return true;
        }
        for (at, (inner, steps)) in node.inside().into_iter().enumerate() {
            let within = slot.sequence == inner || slot.sequence.starts_with(&format!("{inner}/"));
            if !within {
                continue;
            }
            match &node.kind {
                Kind::Loop(_) => loops(node, found),
                Kind::Try(..) if at == 1 => {
                    let name = node.task["catch"]["as"].as_str().unwrap_or("error");
                    let error = Reference::new(name, []);
                    found.push(Variable::new(error, json!({ "type": "object" })));
                    for field in ["title", "code", "type", "status", "detail"] {
                        let kind = if field == "status" {
                            "integer"
                        } else {
                            "string"
                        };
                        let path = Reference::new(name, [field.into()]);
                        found.push(Variable::new(path, json!({ "type": kind })));
                    }
                }
                _ => {}
            }
            return visit(steps, &inner, slot, output, found);
        }
        let given = Reference::new("context", [Part::Name(node.name.clone())]);
        let exports = node.task.get("export").is_some();
        match &node.kind {
            Kind::Listen(_) if exports => found.push(Variable::new(
                given,
                json!({ "type": "array", "items": { "type": "object", "properties": {
                    "data": { "type": "object" }, "subject": { "type": "string" }, "type": { "type": "string" },
                } } }),
            )),
            Kind::Call(function) if exports => match output(function) {
                Some(schema) => fields(&given, &output_of(node, &schema), 2, found),
                None => found.push(Variable::new(given, json!({}))),
            },
            Kind::Set => {
                let schema = match Filter::of(&node.task) {
                    Some(filter) => json!({ "type": "object", "properties": {
                        "items": schema_of(&filter.list, found).unwrap_or(json!({ "type": "array" })),
                    } }),
                    None => json!({ "type": "object" }),
                };
                fields(&given, &schema, 2, found);
            }
            _ => {}
        }
    }
    sequence == slot.sequence
}

fn loops(node: &Node, found: &mut Vec<Variable>) {
    let spec = &node.task["for"];
    let item = spec["each"].as_str().unwrap_or("item");
    let list = schema_of(spec["in"].as_str().unwrap_or_default(), found);
    let schema = list.map_or(json!({}), |list| list["items"].clone());
    let schema = if schema.is_object() {
        schema
    } else {
        json!({})
    };
    fields(&Reference::new(item, []), &schema, 1, found);
    let at = spec["at"].as_str().unwrap_or("index");
    let count = json!({ "type": "integer" });
    found.push(Variable::new(Reference::new(at, []), count));
}

/// The shape of a value that is one variable.
pub fn schema_of(value: &str, variables: &[Variable]) -> Option<Value> {
    let reference = is_expression(value).then(|| Reference::read(body(value)))??;
    variables
        .iter()
        .find(|variable| variable.reference == reference)
        .map(|variable| variable.schema.clone())
}

/// The types a schema allows.
pub fn types(schema: &Value) -> Vec<&str> {
    match &schema["type"] {
        Value::String(kind) => vec![kind],
        Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    }
}

/// Whether a variable can stand where a value of `schema` is asked for. Everything can be written as a text.
pub fn fits(variable: &Variable, schema: &Value) -> bool {
    let (wanted, given) = (types(schema), types(&variable.schema));
    wanted.is_empty()
        || given.is_empty()
        || wanted.contains(&"string")
        || given
            .iter()
            .any(|kind| wanted.contains(kind) || (*kind == "integer" && wanted.contains(&"number")))
}

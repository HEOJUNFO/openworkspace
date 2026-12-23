//! Changing a design, which is kept as the server has it: a path leads to a place in it, `/chainSpec/nodes/0/label`.

use ows_api::Value;

/// Puts a value where a path leads, or takes away what is there. What lies on the way and is missing is made.
pub fn put(root: &mut Value, path: &str, value: Option<Value>) {
    let Some((parent, last)) = path.rsplit_once('/') else {
        return;
    };
    if !parent.is_empty() && root.pointer(parent).is_none_or(Value::is_null) {
        put(root, parent, Some(Value::Object(Default::default())));
    }
    match (root.pointer_mut(parent), value) {
        (Some(Value::Object(known)), Some(value)) => drop(known.insert(last.to_owned(), value)),
        (Some(Value::Object(known)), None) => drop(known.remove(last)),
        (Some(Value::Array(all)), Some(value)) => {
            if let Some(place) = last.parse::<usize>().ok().and_then(|at| all.get_mut(at)) {
                *place = value;
            }
        }
        _ => {}
    }
}

pub fn list<'a>(root: &'a Value, path: &str) -> &'a [Value] {
    root.pointer(path)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
pub fn list_mut<'a>(root: &'a mut Value, path: &str) -> &'a mut Vec<Value> {
    if !root.pointer(path).is_some_and(Value::is_array) {
        put(root, path, Some(Value::Array(vec![])));
    }
    root.pointer_mut(path)
        .and_then(Value::as_array_mut)
        .expect("a list was just put there")
}
pub fn text<'a>(root: &'a Value, path: &str) -> &'a str {
    root.pointer(path)
        .and_then(Value::as_str)
        .unwrap_or_default()
}
pub fn is_on(root: &Value, path: &str) -> bool {
    root.pointer(path)
        .and_then(Value::as_bool)
        .unwrap_or_default()
}
/// The words of a list of ids.
pub fn ids(root: &Value, path: &str) -> Vec<String> {
    list(root, path)
        .iter()
        .filter_map(|id| Some(id.as_str()?.to_owned()))
        .collect()
}

/// An id nothing else in the design has.
pub fn fresh() -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let now = std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_millis();
    format!("n{now:x}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// Gives a copied step, and all that stands in it, ids of their own.
pub fn renew(node: &mut Value) {
    node["id"] = fresh().into();
    let branches = node.get_mut("branches").and_then(Value::as_array_mut);
    for branch in branches.into_iter().flatten() {
        branch["id"] = fresh().into();
        for step in branch["steps"].as_array_mut().into_iter().flatten() {
            renew(step);
        }
    }
    for step in node
        .get_mut("defaultSteps")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        renew(step);
    }
}

fn is_said(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(all) => all.iter().any(is_said),
        _ => true,
    }
}
fn is_open_condition(condition: &Value, fields: &[Value]) -> bool {
    match text(condition, "/kind") {
        "not" => is_open_condition(&condition["condition"], fields),
        "and" | "or" => {
            let all = list(condition, "/conditions");
            all.is_empty() || all.iter().any(|one| is_open_condition(one, fields))
        }
        _ => {
            let field = text(condition, "/field");
            let known =
                field.starts_with('$') || fields.iter().any(|one| text(one, "/id") == field);
            !known || !is_said(&condition["value"])
        }
    }
}
/// Whether something in a route is still to be said: a condition, a step without a name or without its approvers.
pub fn is_open(nodes: &[Value], fields: &[Value]) -> bool {
    nodes.iter().any(|node| {
        if text(node, "/kind") == "branch" {
            let branches = list(node, "/branches");
            let open = |branch: &Value| {
                let steps = list(branch, "/steps");
                steps.is_empty()
                    || is_open(steps, fields)
                    || is_open_condition(&branch["when"], fields)
            };
            return branches.is_empty()
                || branches.iter().any(open)
                || is_open(list(node, "/defaultSteps"), fields);
        }
        let target = &node["target"];
        let nobody = match text(target, "/kind") {
            "users" => list(target, "/userIds").is_empty(),
            "group" => text(target, "/groupId").is_empty(),
            "department_heads" => list(target, "/departmentIds").len() < 2,
            _ => false,
        };
        nobody || text(node, "/label").trim().is_empty()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_path_leads_into_what_is_there_and_makes_what_is_not() {
        let mut design = json!({ "nodes": [{ "label": "One" }] });
        put(&mut design, "/nodes/0/label", Some("Two".into()));
        put(&mut design, "/nodes/0/target/level", Some(2.into()));
        put(&mut design, "/nodes/4", Some(1.into()));
        assert_eq!(
            design,
            json!({ "nodes": [{ "label": "Two", "target": { "level": 2 } }] })
        );
        put(&mut design, "/nodes/0/target", None);
        assert_eq!(design["nodes"][0], json!({ "label": "Two" }));
        list_mut(&mut design, "/more").push(1.into());
        assert_eq!(design["more"], json!([1]));
    }

    #[test]
    fn a_route_is_open_until_everything_is_said() {
        let fields = [json!({ "id": "cost" })];
        let step = json!({ "kind": "step", "label": "Lead", "target": { "kind": "manager" } });
        assert!(!is_open(std::slice::from_ref(&step), &fields));
        assert!(is_open(
            &[
                json!({ "kind": "step", "label": "Lead", "target": { "kind": "users", "userIds": [] } })
            ],
            &fields
        ));
        let branch = |value: Value| {
            json!({ "kind": "branch", "branches": [{ "when": { "kind": "leaf", "field": "cost", "op": "gt", "value": value },
                "steps": [step.clone()] }], "defaultSteps": [] })
        };
        assert!(is_open(&[branch("".into())], &fields));
        assert!(!is_open(&[branch(0.into())], &fields), "nought is a value");
        assert!(is_open(&[branch(10.into())], &[]), "the field is gone");
    }

    #[test]
    fn a_copy_has_ids_of_its_own() {
        let node = json!({ "id": "a", "branches": [{ "id": "b", "steps": [{ "id": "c" }] }], "defaultSteps": [{ "id": "d" }] });
        let mut copy = node.clone();
        renew(&mut copy);
        for path in [
            "/id",
            "/branches/0/id",
            "/branches/0/steps/0/id",
            "/defaultSteps/0/id",
        ] {
            assert_ne!(copy.pointer(path), node.pointer(path));
        }
    }
}

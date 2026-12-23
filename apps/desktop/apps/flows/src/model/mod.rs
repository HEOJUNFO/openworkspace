//! A flow's definition as the page's editor reads and changes it (`modules/automation/contracts`): an Open Workflow
//! document whose `do` is a tree of sequences. Nothing here draws. A flow saved here opens unchanged on the page, so
//! each function writes what its counterpart there writes; `tests/as_the_page.json` holds the two together.

use serde_json::{Value, json};

pub mod condition;
pub mod expression;
pub mod inputs;
pub mod schedule;
pub mod tree;
pub mod variables;

/// Sets what a JSON pointer names, making the objects on the way to it, or takes it out.
pub fn put(definition: &mut Value, pointer: &str, value: Option<Value>) {
    let mut parts = pointer
        .split('/')
        .skip(1)
        .map(|part| part.replace("~1", "/").replace("~0", "~"))
        .peekable();
    let mut at = definition;
    while let Some(part) = parts.next() {
        let last = parts.peek().is_none();
        if let Value::Array(items) = at {
            let place = part.parse::<usize>().unwrap_or(items.len());
            match (items.get(place).is_some(), last) {
                (true, false) => at = &mut items[place],
                (_, false) => return,
                (true, true) => {
                    match value {
                        Some(value) => items[place] = value,
                        None => drop(items.remove(place)),
                    }
                    return;
                }
                (false, true) => return items.extend(value),
            }
            continue;
        }
        if !at.is_object() {
            if value.is_none() {
                return;
            }
            *at = json!({});
        }
        let Value::Object(fields) = at else { return };
        if !last {
            at = fields.entry(part).or_insert_with(|| json!({}));
            continue;
        }
        match value {
            Some(value) => drop(fields.insert(part, value)),
            None => drop(fields.shift_remove(&part)),
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        condition::{self, Join, Row, Rules},
        expression::Part,
        tree::{self, Control, Slot},
        variables,
    };
    use serde_json::{Value, json};

    #[test]
    fn a_field_is_put_where_its_pointer_says() {
        let mut task = json!({ "call": "a", "with": { "list": ["x", "y"] } });
        super::put(&mut task, "/with/list/1", Some(json!("z")));
        super::put(&mut task, "/with/list/2", Some(json!("w")));
        super::put(&mut task, "/with/list/0", None);
        super::put(&mut task, "/with/a~1b/c", Some(json!(1)));
        super::put(&mut task, "/without/c", None);
        assert_eq!(
            task,
            json!({ "call": "a", "with": { "list": ["z", "w"], "a/b": { "c": 1 } }, "without": {} })
        );
    }

    fn page() -> Value {
        serde_json::from_str(include_str!("../../tests/as_the_page.json")).unwrap()
    }

    #[test]
    fn an_edit_writes_what_the_page_writes() {
        let page = page();
        let first = &page["steps"][0]["makes"];
        let mut definition = first.clone();
        definition["do"] = json!([]);
        for step in page["steps"].as_array().unwrap() {
            let does = step["does"].as_array().unwrap();
            let words = |at: usize| does[at].as_str().unwrap();
            let slot = |at: usize| Slot {
                sequence: words(at).to_owned(),
                index: does[at + 1].as_u64().unwrap() as usize,
            };
            let done = match words(0) {
                "insert" => {
                    let over = does.get(4).and_then(Value::as_str);
                    let kind = match words(3) {
                        "choice" => Some(Control::Choice),
                        "loop" => Some(Control::Loop),
                        "filter" => Some(Control::Filter),
                        "wait" => Some(Control::Wait),
                        "listen" => Some(Control::Listen),
                        "try" => Some(Control::Try),
                        _ => None,
                    };
                    let (name, task) = match kind {
                        Some(kind) => tree::control(&definition, kind, over, ("Yes", "Otherwise")),
                        None => tree::call(&definition, over.unwrap()),
                    };
                    tree::insert(&mut definition, &slot(1), &name, task).map(drop)
                }
                "path" => tree::add_path(&mut definition, words(1), words(2)),
                "unpath" => tree::remove_path(&mut definition, words(1), words(2)),
                "condition" => tree::set_condition(&mut definition, words(1), words(2), words(3)),
                "move" => tree::shift(&mut definition, words(1), &slot(2)).map(drop),
                "remove" => tree::remove(&mut definition, words(1)).map(drop),
                other => panic!("{other}"),
            };
            assert!(done.is_some(), "{does:?}");
            // As texts: the order of the fields counts too.
            assert_eq!(
                definition.to_string(),
                step["makes"].to_string(),
                "{does:?}"
            );
        }
        let output = |_: &str| {
            Some(json!({ "type": "object", "properties": {
                "rows": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string" } } } },
                "file": { "type": "object", "properties": { "id": { "type": "string" }, "owner": { "type": "object", "properties": { "id": { "type": "string" } } } } },
            } }))
        };
        for place in page["variables"].as_array().unwrap() {
            let at = place["at"].as_str().unwrap();
            let read: Vec<_> = variables::at(&definition, &tree::slot(at), &output, None)
                .iter()
                .map(|found| {
                    let path = found.reference.path.iter().map(|part| match part {
                        Part::Name(name) => json!(name),
                        Part::At(at) => json!(at),
                    });
                    json!({ "variable": found.reference.variable, "path": path.collect::<Vec<_>>(), "schema": found.schema })
                })
                .collect();
            assert_eq!(json!(read), place["reads"], "{at}");
        }
    }

    #[test]
    fn conditions_read_as_on_the_page() {
        let page = page();
        for (key, item) in [("conditions", false), ("items", true)] {
            for case in page[key].as_array().unwrap() {
                let when = case["when"].as_str().unwrap();
                let writes = condition::read(when, item)
                    .map(|read| condition::write(&read, item, read.quoted));
                assert_eq!(json!(writes), case["writes"], "{when}");
            }
        }
        fn shape(rules: &Rules) -> Value {
            let rows = rules.rows.iter().map(|row| match row {
                Row::One(_) => Value::Null,
                Row::Group(rules) => shape(rules),
            });
            let join = if rules.join == Join::All { "and" } else { "or" };
            json!({ "join": join, "always": rules.always, "parts": rules.parts, "rows": rows.collect::<Vec<_>>() })
        }
        for case in page["rules"].as_array().unwrap() {
            let when = case["when"].as_str().unwrap();
            let read = condition::rules(when).as_ref().map(shape);
            assert_eq!(json!(read), case["reads"], "{when}");
        }
    }

    #[test]
    fn a_copy_reads_itself() {
        let mut definition = json!({ "do": [
            { "read": { "call": "a.b.c", "export": tree::export("read") } },
            { "each": { "for": { "in": "${ $context.read.rows }" }, "do": [
                { "find": { "call": "a.b.d", "export": tree::export("find") } },
                { "say": { "call": "a.b.e", "with": { "text": "${ $context.find.x + $context.read.y }" } } },
            ] } },
        ] });
        assert_eq!(
            tree::copy(&mut definition, "/do/1/each").unwrap(),
            "/do/2/each2"
        );
        let copy = &definition["do"][2]["each2"];
        assert_eq!(copy["for"]["in"], "${ $context.read.rows }");
        assert_eq!(copy["do"][0]["find2"]["export"], tree::export("find2"));
        let text = &copy["do"][1]["say2"]["with"]["text"];
        assert_eq!(text, "${ $context.find2.x + $context.read.y }");
    }
}

//! The three parts of a skill, and the flows its instructions name. The flows stand at the end of the instructions,
//! as `modules/copilot/contracts/skill-flows.ts` writes them, so that both clients and the agent read the same.

use ows_client::Api;
use serde_json::{Value, json};
use std::collections::HashSet;

/// A flow a skill may start: which version, so that one that changed is looked at again.
#[derive(Clone, Debug, PartialEq)]
pub struct Linked {
    pub id: String,
    pub name: String,
    pub revision: u64,
}

fn escaped(name: &str) -> String {
    let mut out = String::new();
    // A name stands on one line.
    for letter in name
        .split(['\r', '\n'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
    {
        if ['\\', '[', ']', '<', '>'].contains(&letter) {
            out.push('\\');
        }
        out.push(letter);
    }
    out
}

/// One line of the list, or none where it is something else.
fn linked(line: &str) -> Option<Linked> {
    let rest = line.strip_prefix("- [")?;
    let mut name = String::new();
    let mut letters = rest.char_indices();
    let end = loop {
        match letters.next()? {
            (_, '\\') => {
                let (_, letter) = letters.next()?;
                ['\\', '[', ']', '<', '>'].contains(&letter).then_some(())?;
                name.push(letter);
            }
            (at, ']') => break at,
            (_, '[' | '<' | '>') => return None,
            (_, letter) => name.push(letter),
        }
    };
    let link = rest[end..].strip_prefix("](#/flows/f/")?;
    let (id, version) = link.split_once(" \"Studio flow v")?;
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "_.~-".contains(letter);
    let version = version.strip_suffix("\")")?;
    let whole = !name.is_empty() && !id.is_empty() && id.chars().all(plain);
    let revision = version
        .parse()
        .ok()
        .filter(|_| !version.starts_with(['0', '+']))?;
    whole.then(|| Linked {
        id: id.to_owned(),
        name,
        revision,
    })
}

/// What the person wrote, and the flows after it.
pub fn read(instructions: &str) -> (&str, Vec<Linked>) {
    let Some(start) = instructions.rfind("\n\n") else {
        return (instructions, vec![]);
    };
    let mut seen = HashSet::new();
    let flows: Option<Vec<_>> = instructions[start + 2..]
        .split('\n')
        .map(|line| linked(line).filter(|flow| seen.insert(flow.id.clone())))
        .collect();
    match flows {
        Some(flows) => (&instructions[..start], flows),
        None => (instructions, vec![]),
    }
}

pub fn write(body: &str, flows: &[Linked]) -> String {
    if flows.is_empty() {
        return body.to_owned();
    }
    let lines = flows.iter().map(|flow| {
        let (name, id, revision) = (escaped(&flow.name), &flow.id, flow.revision);
        format!("- [{name}](#/flows/f/{id} \"Studio flow v{revision}\")")
    });
    let lines: Vec<_> = lines.collect();
    format!("{body}\n\n{}", lines.join("\n"))
}

/// The flows a skill can name: those that are started by hand and run as the person.
pub fn flows(api: &Api) -> Vec<Linked> {
    let input = json!({ "format": "document", "starter": "manual", "activeAsCaller": true });
    let found = api.call_value("automation.flow.list", &input);
    let found = found.unwrap_or_default();
    let flow = |flow: &Value| {
        Some(Linked {
            id: flow["id"].as_str()?.to_owned(),
            name: flow["name"].as_str()?.to_owned(),
            revision: flow["activeRevision"].as_u64()?,
        })
    };
    found
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(flow)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flows_at_the_end_of_instructions() {
        let flow = |id: &str, name: &str| Linked {
            id: id.into(),
            name: name.into(),
            revision: 3,
        };
        let flows = [flow("f-1", "Weekly [draft]"), flow("f-2", "Send")];
        let written = write("Do this.\n\nThen that.", &flows);
        let last = "- [Weekly \\[draft\\]](#/flows/f/f-1 \"Studio flow v3\")\n- [Send](#/flows/f/f-2 \"Studio flow v3\")";
        assert_eq!(written, format!("Do this.\n\nThen that.\n\n{last}"));
        assert_eq!(read(&written), ("Do this.\n\nThen that.", flows.to_vec()));
    }

    #[test]
    fn a_list_of_something_else_stays_in_the_text() {
        for text in [
            "Do this.",
            "Do this.\n\n- [A page](https://example.com)",
            "Do this.\n\n- [Twice](#/flows/f/a \"Studio flow v1\")\n- [Twice](#/flows/f/a \"Studio flow v1\")",
            "Do this.\n\n- [Old](#/flows/f/a \"Studio flow v0\")",
        ] {
            assert_eq!(read(text), (text, vec![]));
        }
    }
}

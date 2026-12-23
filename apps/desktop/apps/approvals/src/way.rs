//! The way through a form of several sections. An answer may lead past some of them; what stands in a section nobody
//! comes to is not sent, and the server refuses it.

use crate::model::{Answers, Branch, Field, Section};
use ows_api::Value;

/// The section that follows, or none where the form ends. The last choice that was answered with a way of its own
/// decides, then the section itself, then the order of the sections.
pub fn after(
    at: usize,
    sections: &[Section],
    fields: &[Field],
    answers: &Answers,
) -> Option<usize> {
    let section = &sections[at];
    let mut within: Vec<_> = fields
        .iter()
        .filter(|field| is_in(field, section, sections))
        .collect();
    within.sort_by(|a, b| a.order.unwrap_or(0.).total_cmp(&b.order.unwrap_or(0.)));
    let mut chosen = within.into_iter().filter_map(|field| {
        if !matches!(field.r#type.as_str(), "multiple_choice" | "dropdown") {
            return None;
        }
        let said = answers.get(&field.id)?.as_str()?.trim();
        let choice = field
            .options
            .iter()
            .find(|choice| choice.label == said || choice.id == said);
        choice?.branch.clone()
    });
    let branch = chosen.next_back().or_else(|| section.next_action.clone());
    match branch {
        Some(Branch { kind, .. }) if kind == "submit" => None,
        Some(Branch { kind, section_id }) if kind == "goto" => sections
            .iter()
            .position(|section| Some(&section.id) == section_id.as_ref()),
        _ => (at + 1 < sections.len()).then_some(at + 1),
    }
}

/// Whether a field stands in a section. One that names none stands in the first.
pub fn is_in(field: &Field, section: &Section, sections: &[Section]) -> bool {
    match &field.section_id {
        Some(id) => *id == section.id,
        None => sections.first().is_some_and(|first| first.id == section.id),
    }
}

/// The sections the answers lead through, from the first to the end. A way that turns in a circle ends where it does.
pub fn walked(sections: &[Section], fields: &[Field], answers: &Answers) -> Vec<usize> {
    let mut way = vec![];
    let mut next = (!sections.is_empty()).then_some(0);
    while let Some(at) = next {
        if way.contains(&at) {
            break;
        }
        way.push(at);
        next = after(at, sections, fields, answers);
    }
    way
}

/// What is sent: the answers in the sections one comes to.
pub fn said(sections: &[Section], fields: &[Field], answers: &Answers) -> Answers {
    if sections.len() < 2 {
        return answers.clone();
    }
    let way = walked(sections, fields, answers);
    let reached = |id: &String| {
        let field = fields.iter().find(|field| field.id == *id);
        field.is_none_or(|field| way.iter().any(|at| is_in(field, &sections[*at], sections)))
    };
    answers
        .iter()
        .filter(|(id, _)| reached(id))
        .map(|(id, value)| (id.clone(), value.clone()))
        .collect()
}

/// What a form begins with: the first of a list that has no empty choice, one empty row, a box that is not ticked.
pub fn begun(fields: &[Field]) -> Answers {
    let first = |field: &Field| match field.r#type.as_str() {
        "single_select" => field
            .options
            .first()
            .map(|choice| choice.label.clone().into()),
        "line_items" => {
            let row = field.columns().iter().map(|column| {
                let numeric = matches!(column.r#type.as_str(), "number" | "currency");
                (
                    column.id.clone(),
                    if numeric { 0.into() } else { "".into() },
                )
            });
            let row = Value::Object(row.collect());
            Some(if takes_total(field) {
                serde_json::json!({ "rows": [row], "total": 0 })
            } else {
                Value::Array(vec![row])
            })
        }
        "checkbox" => Some(false.into()),
        _ => None,
    };
    fields
        .iter()
        .filter_map(|field| Some((field.id.clone(), first(field)?)))
        .collect()
}

/// Whether rows are saved with their total. Older templates save the rows alone.
pub fn takes_total(field: &Field) -> bool {
    !field.line_item_columns.is_empty() && field.columns.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Choice;

    fn form() -> (Vec<Section>, Vec<Field>) {
        let section = |id: &str, order: f64| Section {
            id: id.into(),
            order,
            ..Default::default()
        };
        let goto = |id: &str| {
            Some(Branch {
                kind: "goto".into(),
                section_id: Some(id.into()),
            })
        };
        let choice = |label: &str, branch| Choice {
            id: label.to_lowercase(),
            label: label.into(),
            branch,
        };
        let trip = Field {
            id: "trip".into(),
            r#type: "dropdown".into(),
            section_id: Some("one".into()),
            options: vec![choice("Yes", goto("travel")), choice("No", goto("rest"))],
            ..Default::default()
        };
        let hotel = Field {
            id: "hotel".into(),
            r#type: "short_answer".into(),
            section_id: Some("travel".into()),
            ..Default::default()
        };
        let note = Field {
            id: "note".into(),
            r#type: "paragraph".into(),
            section_id: Some("rest".into()),
            ..Default::default()
        };
        (
            vec![
                section("one", 0.),
                section("travel", 1.),
                section("rest", 2.),
            ],
            vec![trip, hotel, note],
        )
    }

    #[test]
    fn an_answer_leads_past_a_section() {
        let (sections, fields) = form();
        let answers = |trip: &str| -> Answers {
            [("trip", trip), ("hotel", "Any"), ("note", "None")]
                .map(|(id, said)| (id.to_owned(), said.into()))
                .into_iter()
                .collect()
        };
        assert_eq!(walked(&sections, &fields, &answers("Yes")), [0, 1, 2]);
        assert_eq!(walked(&sections, &fields, &answers("No")), [0, 2]);
        let sent = said(&sections, &fields, &answers("No"));
        assert!(!sent.contains_key("hotel") && sent.contains_key("note"));
    }

    #[test]
    fn a_circle_ends() {
        let (mut sections, fields) = form();
        sections[2].next_action = Some(Branch {
            kind: "goto".into(),
            section_id: Some("one".into()),
        });
        assert_eq!(walked(&sections, &fields, &Answers::new()), [0, 1, 2]);
        sections[0].next_action = Some(Branch {
            kind: "submit".into(),
            section_id: None,
        });
        assert_eq!(walked(&sections, &fields, &Answers::new()), [0]);
    }
}

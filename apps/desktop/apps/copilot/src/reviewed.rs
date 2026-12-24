//! What a notification of the agent is about: one delivery, out of everything it told. The page shows it inside the
//! notification (`modules/copilot/client/Reminder.tsx`); here the notification leads to `agent/talk?notice=<reference>`.

use ows_api::copilot::agent_conversation_get::Notice;

/// The notices of the delivery, with only the projects it told of. A later look may have replaced a project in an
/// earlier notice: the project says itself which delivery it belongs to.
pub fn delivered(all: &[Notice], reference: &str) -> Vec<Notice> {
    let of = |name: &Option<String>| name.as_deref() == Some(reference);
    let kept = all.iter().filter_map(|notice| {
        let Some(projects) = &notice.projects else {
            return (notice.id == reference || of(&notice.due_group)).then(|| notice.clone());
        };
        let mut projects = projects.clone();
        projects.retain(|project| {
            let told = project.reminder.as_ref().unwrap_or(&notice.id) == reference;
            let due = project.due_groups.iter().flatten();
            told || due.into_iter().any(|group| group == reference)
        });
        if projects.is_empty() {
            return None;
        }
        let mut notice = notice.clone();
        if let Some(agenda) = &mut notice.agenda {
            agenda.retain(|slot| projects.iter().any(|project| project.id == slot.project_id));
        }
        notice.projects = Some(projects);
        Some(notice)
    });
    kept.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_delivery_has_its_own_projects_and_tasks() {
        let project = |id: &str, more: serde_json::Value| {
            let mut project = json!({ "id": id, "title": id, "items": [] });
            let fields = project.as_object_mut().unwrap();
            fields.extend(more.as_object().unwrap().clone());
            project
        };
        let slot = |project: &str| json!({ "projectId": project, "taskId": "t", "title": "t", "version": 1 });
        let all: Vec<Notice> = serde_json::from_value(json!([
            { "id": "first", "kind": "projects", "at": 1, "title": "Two projects", "projects": [
                project("hall", json!({})),
                project("line", json!({ "reminder": "second" })),
                project("yard", json!({ "dueGroups": ["today"] })),
            ], "agenda": [slot("hall"), slot("line")] },
            { "id": "third", "kind": "due", "at": 2, "title": "A task", "dueGroup": "today",
                "todo": { "id": "t", "title": "Order parts" } },
        ]))
        .unwrap();
        let told = |reference: &str| {
            let told = delivered(&all, reference).into_iter();
            let told = told.map(|notice| {
                let projects = notice.projects.into_iter().flatten();
                let projects: Vec<_> = projects.map(|project| project.id).collect();
                let slots = notice.agenda.map_or(0, |agenda| agenda.len());
                (notice.id, projects.join(" "), slots)
            });
            told.collect::<Vec<_>>()
        };
        assert_eq!(told("first"), [("first".into(), "hall yard".into(), 1)]);
        assert_eq!(told("second"), [("first".into(), "line".into(), 1)]);
        let today = [
            ("first".into(), "yard".into(), 0),
            ("third".into(), String::new(), 0),
        ];
        assert_eq!(told("today"), today);
        assert!(told("gone").is_empty());
    }
}

//! What a template is designed from: nothing, a starter, or a template there is.

use crate::{
    edit::list,
    model::{Starter, Template},
};
use ows_api::Value;
use ows_ui::Words;
use serde_json::json;

/// What a design begins with.
pub struct Begin {
    pub(super) id: Option<String>,
    pub(super) revision: Option<i64>,
    pub(super) slug: String,
    pub(super) design: Value,
    /// What it is a draft of, for the one that is kept on this computer.
    pub(super) of: String,
    pub(super) advanced: bool,
}
impl Begin {
    pub fn blank(category: String, cx: &gpui::App) -> Self {
        let words = |id: &str| cx.text(id).to_string();
        let design = json!({
            "name": "", "description": "", "category": category, "scopeDepartmentId": "",
            "submitterAudience": { "kind": "everyone" },
            "formSchema": { "fields": [
                { "id": "title", "label": words("approvals.draft.title"), "type": "short_text", "required": true },
                { "id": "reason", "label": words("approvals.draft.details"), "type": "paragraph" },
            ] },
            "chainSpec": { "showUpcomingProgress": true, "nodes": [
                { "id": "step-1", "kind": "step", "label": words("approvals.draft.manager"), "mode": "any_one",
                    "target": { "kind": "manager", "level": 1 } },
            ] },
            "specialCases": rules(&Value::Null), "departmentOverrides": [],
            "reportingBaseFileId": "", "reportingBaseTableId": "",
        });
        Self {
            id: None,
            revision: None,
            slug: String::new(),
            design,
            of: "new".into(),
            advanced: false,
        }
    }
    /// A starter, in the language of whoever begins with it. Its slug is taken once.
    pub fn starter(starter: &Starter, category: String, taken: bool, cx: &gpui::App) -> Self {
        let starter = starter.localized(cx);
        let design = json!({
            "name": starter.name, "description": starter.description, "category": category, "scopeDepartmentId": "",
            "submitterAudience": { "kind": "everyone" }, "formSchema": starter.form_schema,
            "chainSpec": starter.chain_spec, "specialCases": rules(&starter.special_cases), "departmentOverrides": [],
            "reportingBaseFileId": "", "reportingBaseTableId": "",
        });
        let of = format!("starter {}", starter.slug);
        let slug = if taken { String::new() } else { starter.slug };
        Self {
            id: None,
            revision: None,
            slug,
            design,
            of,
            advanced: !starter.simple,
        }
    }
    pub fn template(template: &Template, copy: bool, cx: &gpui::App) -> Self {
        let name = if copy {
            cx.text_with(
                "approvals.routing.duplicate",
                &[("name", template.title(cx).into())],
            )
            .to_string()
        } else {
            template.name.clone()
        };
        let audience = Some(&template.submitter_audience).filter(|audience| audience.is_object());
        let design = json!({
            "name": name, "description": template.description, "category": template.category,
            "scopeDepartmentId": template.scope_department_id.clone().unwrap_or_default(),
            "submitterAudience": audience.cloned().unwrap_or_else(|| json!({ "kind": "everyone" })),
            "formSchema": template.form_schema, "chainSpec": template.chain_spec,
            "specialCases": rules(&template.special_cases), "departmentOverrides": template.department_overrides,
            "reportingBaseFileId": template.reporting_base_file_id.clone().unwrap_or_default(),
            "reportingBaseTableId": template.reporting_base_table_id.clone().unwrap_or_default(),
        });
        let steps = list(&template.chain_spec, "/nodes").len();
        Self {
            id: (!copy).then(|| template.id.clone()),
            revision: (!copy).then_some(template.updated_at),
            slug: if copy {
                String::new()
            } else {
                template.slug.clone()
            },
            design,
            of: format!("{} {}", if copy { "copy" } else { "edit" }, template.id),
            advanced: steps != 1,
        }
    }
}

/// The rules of a template, with what older ones do not say.
pub fn rules(given: &Value) -> Value {
    let mut rules = json!({
        "approverIsSubmitter": "escalate_next_level", "duplicateApprover": "auto_pass",
        "noApproverFound": "escalate_department_tree",
        "timeouts": { "remindAfterHours": 24, "escalateAfterHours": 72, "action": "escalate_next_level" },
        "awayDelegate": { "enabled": true, "checkCalendarOoo": true },
        "separationOfDuties": { "enforceRoleConflicts": true, "blockSubmitterAsApprover": true },
    });
    fn lay(over: &mut Value, given: &Value) {
        match (over, given) {
            (Value::Object(over), Value::Object(given)) => {
                for (key, value) in given {
                    lay(over.entry(key.clone()).or_insert(Value::Null), value);
                }
            }
            (_, Value::Null) => {}
            (over, given) => *over = given.clone(),
        }
    }
    lay(&mut rules, given);
    rules
}

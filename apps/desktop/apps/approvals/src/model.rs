//! What the server says about approvals. Its description calls these answers objects and no more, so their fields are
//! written here, after the contract in `platform/core/src/approvals.ts`. A template's form and route are kept as they
//! came besides, so that whoever changes one part leaves the others alone.

use ows_api::{Capability, Value, approvals as api};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Map;

/// The answers to a form, by the ids of its fields.
pub type Answers = Map<String, Value>;

/// A capability whose answer is one of the types below. What it takes is the generated type.
macro_rules! answers {
    ($($name:ident => $answer:ty,)*) => {$(
        pub struct $name;
        impl Capability for $name {
            const ID: &'static str = <api::$name as Capability>::ID;
            type Input = <api::$name as Capability>::Input;
            type Output = $answer;
        }
    )*};
}
answers! {
    HubList => HubPage,
    RequestGet => Request,
    RequestPreview => Preview,
    RequestCreate => Request,
    RequestDecide => Request,
    RequestReturn => Request,
    RequestResubmit => Request,
    RequestWithdraw => Request,
    RequestComment => Comment,
    RequestSummarize => Summary,
    ApproverAdd => Request,
    TemplateStarters => Starters,
    TemplateList => Templates,
    TemplateGet => TemplateWithVersions,
    TemplatePublish => Template,
    TemplateArchive => Template,
    CategoryList => Catalog,
    CategoryChange => Catalog,
    ReportGet => Report,
    ReportSave => Saved,
    DelegateGet => Away,
    DelegateSet => Away,
    AgentDelegationList => AgentDelegations,
    AgentDelegationSet => Value,
}

/// The same where a design goes in as a whole: it is kept as the server has it, so it is not taken apart here.
macro_rules! designs {
    ($($name:ident => $answer:ty,)*) => {$(
        pub struct $name;
        impl Capability for $name {
            const ID: &'static str = <api::$name as Capability>::ID;
            type Input = Value;
            type Output = $answer;
        }
    )*};
}
designs! {
    TemplateCreate => Template,
    TemplateUpdate => Template,
    TemplateReview => Review,
    TemplateSimulate => Review,
    TemplateGenerate => Review,
    ReportingSync => Synced,
}

/// What other modules answer, with the fields that are shown here.
pub struct Departments;
impl Capability for Departments {
    const ID: &'static str = "organization.department.list";
    type Input = Value;
    type Output = DepartmentList;
}
pub struct Members;
impl Capability for Members {
    const ID: &'static str = "organization.member.list";
    type Input = Value;
    type Output = Vec<Member>;
}

pub struct GroupList;
impl Capability for GroupList {
    const ID: &'static str = "organization.group.list";
    type Input = Value;
    type Output = Vec<Named>;
}
pub struct RoleList;
impl Capability for RoleList {
    const ID: &'static str = "organization.role.list";
    type Input = Value;
    type Output = Roles;
}
/// The files of the person, of which only the names are read.
pub struct FileList;
impl Capability for FileList {
    const ID: &'static str = "drive.file.list";
    type Input = Value;
    type Output = Vec<Named>;
}

/// Types that are read as the contract writes them. What a server of another version leaves out is empty.
macro_rules! shapes {
    ($($(#[$note:meta])* $name:ident { $($(#[$inner:meta])* $field:ident: $kind:ty,)* })*) => {$(
        $(#[$note])*
        #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[serde(default, rename_all = "camelCase")]
        pub struct $name { $($(#[$inner])* pub $field: $kind,)* }
    )*};
}
shapes! {
    Named { id: String, name: String, }
    HubPage { items: Vec<HubItem>, has_more: bool, }
    /// One line of the hub: a request of a template, a file, a flow, or a question of the workspace itself.
    HubItem {
        id: String,
        kind: String,
        classification: Option<Named>,
        progress_only: Option<Progress>,
        subject_ref_id: String,
        title: String,
        status: String,
        requester: Named,
        template_name: Option<String>,
        current_step_label: Option<String>,
        /// The step that waits for this person. A decision names it, so that it never lands on a later one.
        actionable_step_id: Option<String>,
        amount: Option<f64>,
        currency: Option<String>,
        summary: Option<String>,
        can_decide: bool,
        #[serde(rename = "ap3RequestId")]
        ap3_request_id: Option<String>,
        file_id: Option<String>,
        file_version_number: Option<i64>,
        due_at: Option<i64>,
        link: String,
        created_at: i64,
        updated_at: i64,
        completed_at: Option<i64>,
    }
    Progress { current: i64, total: i64, approved: i64, required: i64, }

    Request {
        id: String,
        classification: Option<Named>,
        leave_cover: Option<Cover>,
        template_id: String,
        template_slug: String,
        template_version: Option<i64>,
        template_name: Option<String>,
        title: String,
        requester_id: String,
        requester_name: String,
        status: String,
        form_schema: Option<Schema>,
        form_values: Answers,
        field_file_versions: std::collections::BTreeMap<String, i64>,
        attachments: Vec<Attachment>,
        related_request_ids: Vec<String>,
        copy_to: Vec<Person>,
        steps: Vec<Step>,
        comments: Vec<Comment>,
        resubmission_count: i64,
        can_decide: bool,
        can_return: bool,
        can_withdraw: bool,
        can_resubmit: bool,
        can_add_approver: bool,
        can_comment: bool,
        created_at: i64,
        updated_at: i64,
    }
    Attachment {
        file_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        version_number: Option<i64>,
    }
    Cover {
        delegate_user_id: String,
        template_ids: Option<Vec<String>>,
        transfer_pending: Option<bool>,
    }
    Person { user_id: String, name: String, }
    Step {
        id: String,
        step_order: i64,
        label: String,
        mode: String,
        status: String,
        assigned_users: Vec<Assigned>,
        due_at: Option<i64>,
        decisions: Vec<Decision>,
        notes: Vec<String>,
    }
    Assigned {
        user_id: String,
        name: String,
        role_name: Option<String>,
        on_behalf_of_name: Option<String>,
    }
    Decision {
        user_id: String,
        user_name: Option<String>,
        decision: String,
        comment: Option<String>,
        on_behalf_of_name: Option<String>,
        decided_by_agent: Option<Named>,
        decided_at: i64,
    }
    Comment {
        id: String,
        author_id: String,
        author_name: String,
        body: String,
        kind: String,
        created_at: i64,
    }
    Summary {
        summary: String,
        risks: Vec<String>,
        policy_checks: Vec<String>,
        suggested_comment: Option<String>,
        decision_notice: String,
    }

    Preview {
        template_id: String,
        template_version: i64,
        computed_values: Answers,
        amount: Option<f64>,
        currency: Option<String>,
        steps: Vec<PreviewStep>,
        copy_to: Vec<Person>,
        warnings: Vec<String>,
        blocking_errors: Vec<String>,
        field_errors: Vec<FieldError>,
    }
    FieldError { field_id: String, message: String, }
    PreviewStep {
        step_order: i64,
        label: String,
        mode: String,
        approvers: Vec<Approver>,
        auto_pass_candidate: bool,
        skipped_reason: Option<String>,
        notes: Vec<String>,
    }
    Approver {
        user_id: String,
        name: String,
        role_name: Option<String>,
        approval_limit: Option<Money>,
        delegated_from_name: Option<String>,
    }
    Money { amount: f64, currency: String, }

    Templates { templates: Vec<Template>, can_manage_templates: bool, }
    TemplateWithVersions { template: Template, versions: Vec<Value>, }
    Template {
        id: String,
        slug: String,
        name: String,
        description: String,
        category: String,
        published_category: Option<String>,
        can_edit: bool,
        status: String,
        active_version: i64,
        scope_department_id: Option<String>,
        department_overrides: Vec<Value>,
        submitter_audience: Value,
        form_schema: Value,
        chain_spec: Value,
        special_cases: Value,
        reporting_base_file_id: Option<String>,
        reporting_base_table_id: Option<String>,
        updated_at: i64,
    }
    Starters { starters: Vec<Starter>, }
    Starter {
        slug: String,
        category: String,
        name: String,
        name_zh: String,
        description: String,
        description_zh: String,
        form_schema: Value,
        chain_spec: Value,
        special_cases: Value,
        simple: bool,
    }
    Review {
        design: Design,
        active_version: i64,
        revision: Option<i64>,
        review_key: Option<String>,
        issues: Vec<Issue>,
        changes: Vec<String>,
        questions: Vec<String>,
        samples: Vec<Answers>,
        previews: Vec<Preview>,
    }
    Design { name: String, form_schema: Value, chain_spec: Value, special_cases: Value, submitter_audience: Value, }
    Issue { severity: String, code: String, message: String, }

    Catalog {
        revision: i64,
        categories: Vec<Category>,
        can_manage: bool,
        can_analyze: bool,
        departments: Vec<Named>,
    }
    Category {
        id: String,
        name: String,
        icon: String,
        enabled: bool,
        merged_into: Option<String>,
        template_count: Option<i64>,
    }
    Report {
        template_options: Vec<Named>,
        total: Measure,
        categories: Vec<Measure>,
        departments: Vec<Measure>,
        templates: Vec<Measure>,
        stages: Vec<Measure>,
        trend: Vec<Measure>,
        presets: Vec<Preset>,
        revision: i64,
        date_from: i64,
        date_to: i64,
    }
    Measure {
        id: String,
        name: String,
        total: i64,
        pending: i64,
        overdue: i64,
        completed: i64,
        returned: i64,
        duration: f64,
    }
    Preset { id: String, name: String, filter: api::report_save::Filter, frequency: String, }
    Saved { id: String, }
    Synced { table_id: String, synced_count: i64, }
    Roles { roles: Vec<Named>, }

    Away { delegate: Option<Delegate>, }
    Delegate {
        delegate_user_id: String,
        delegate_user_name: Option<String>,
        template_ids: Option<Vec<String>>,
        transfer_pending: Option<bool>,
        leave_request_id: Option<String>,
        starts_at: i64,
        ends_at: i64,
        reason: Option<String>,
        active: bool,
    }
    AgentDelegations { delegations: Vec<AgentDelegation>, }
    AgentDelegation {
        id: String,
        template_id: String,
        template_name: Option<String>,
        allow_approve: bool,
        allow_decline: bool,
        max_amount: Option<f64>,
        currency: Option<String>,
    }
    DepartmentList { departments: Vec<Department>, }
    Department { id: String, name: String, display_path: Option<String>, }
    Member { user_id: String, name: String, }

    /// A form: its fields, and the pages they are on where it has several.
    Schema {
        fields: Vec<Field>,
        questions: Vec<Question>,
        sections: Vec<Section>,
        leave_dates: Option<Value>,
        amount_field_id: Option<String>,
        currency_field_id: Option<String>,
        default_currency: Option<String>,
    }
    Field {
        id: String,
        label: String,
        r#type: String,
        required: bool,
        description: Option<String>,
        placeholder: Option<String>,
        options: Vec<Choice>,
        allow_other: bool,
        currency: Option<String>,
        currency_code: Option<String>,
        read_only: bool,
        section_id: Option<String>,
        order: Option<f64>,
        scale_min: Option<i64>,
        scale_max: Option<i64>,
        scale_min_label: Option<String>,
        scale_max_label: Option<String>,
        rating_max: Option<i64>,
        grid_rows: Vec<GridLine>,
        grid_columns: Vec<GridLine>,
        columns: Vec<Column>,
        line_item_columns: Vec<Column>,
        line_item_currency: Option<String>,
        total_field_id: Option<String>,
        validation: Validation,
    }
    /// The same field as the forms module writes it: only its name is another.
    Question {
        title: String,
        #[serde(flatten)]
        field: Field,
    }
    Validation { min: Option<f64>, max: Option<f64>, max_files: Option<usize>, }
    GridLine { id: String, label: String, }
    Column { id: String, label: String, r#type: String, required: bool, }
    Section {
        id: String,
        title: String,
        description: Option<String>,
        order: f64,
        next_action: Option<Branch>,
    }
    /// Where a form goes on: `continue`, `submit`, or `goto` a section.
    Branch { kind: String, section_id: Option<String>, }
}

/// A choice of a field. Older templates write the label alone.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<Branch>,
}
impl<'de> Deserialize<'de> for Choice {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(from)?;
        Ok(match value {
            Value::String(label) => Self {
                id: String::new(),
                label,
                branch: None,
            },
            other => Self {
                id: other["id"].as_str().unwrap_or_default().to_owned(),
                label: other["label"].as_str().unwrap_or_default().to_owned(),
                branch: serde_json::from_value(other["branch"].clone()).ok(),
            },
        })
    }
}

impl Schema {
    pub fn of(form: &Value) -> Self {
        serde_json::from_value(form.clone()).unwrap_or_default()
    }
    /// Its fields, whichever of the two ways it writes them in.
    pub fn fields(&self) -> Vec<Field> {
        if !self.fields.is_empty() {
            return self.fields.clone();
        }
        let named = |question: &Question| Field {
            label: question.title.clone(),
            ..question.field.clone()
        };
        self.questions.iter().map(named).collect()
    }
    /// The amount the form asks to have approved, and its currency.
    pub fn amount(&self, answers: &Answers) -> Option<(f64, Option<String>)> {
        let value = answers.get(self.amount_field_id.as_ref()?)?;
        let chosen = self.currency_field_id.as_ref();
        let chosen = chosen.and_then(|id| answers.get(id)?.as_str());
        let currency = value["currency"].as_str().or(chosen);
        let currency = currency.or(self.default_currency.as_deref());
        let amount = value.as_f64().or_else(|| value["amount"].as_f64());
        let amount = amount.or_else(|| value["total"].as_f64())?;
        Some((amount, currency.map(str::to_owned)))
    }
}
impl Field {
    pub fn columns(&self) -> &[Column] {
        if self.line_item_columns.is_empty() {
            &self.columns
        } else {
            &self.line_item_columns
        }
    }
    pub fn currency(&self) -> Option<&str> {
        self.currency_code.as_deref().or(self.currency.as_deref())
    }
}

impl Department {
    /// Where it stands among the departments. The slash the server begins with says nothing to a reader.
    pub fn path(&self) -> &str {
        let path = self.display_path.as_ref().unwrap_or(&self.name);
        path.trim_start_matches('/')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_in_either_way() {
        let old = serde_json::json!({ "fields": [{ "id": "a", "label": "A", "type": "single_select",
            "options": ["One", { "id": "2", "label": "Two", "branch": { "kind": "submit" } }] }],
            "amountFieldId": "a" });
        let fields = Schema::of(&old).fields();
        assert_eq!(fields[0].options[0].label, "One");
        assert_eq!(fields[0].options[1].branch.as_ref().unwrap().kind, "submit");
        let new = serde_json::json!({ "questions": [{ "id": "a", "title": "A", "type": "rating", "ratingMax": 4 }] });
        let fields = Schema::of(&new).fields();
        assert_eq!(
            (fields[0].label.as_str(), fields[0].rating_max),
            ("A", Some(4))
        );
    }

    #[test]
    fn the_amount_that_is_asked_for() {
        let schema = Schema {
            amount_field_id: Some("cost".into()),
            default_currency: Some("EUR".into()),
            ..Default::default()
        };
        let answers = |value: Value| Answers::from_iter([("cost".to_owned(), value)]);
        let amount = |value| schema.amount(&answers(value));
        assert_eq!(amount(12.5.into()), Some((12.5, Some("EUR".into()))));
        let sum = serde_json::json!({ "total": 3, "currency": "CNY" });
        assert_eq!(amount(sum), Some((3., Some("CNY".into()))));
        assert_eq!(amount(Value::Null), None);
    }
}

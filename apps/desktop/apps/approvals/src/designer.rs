//! Making and changing a template: who may use it, what it asks for, who decides and by which rules. The quick setup
//! shows what most templates need, the advanced one everything. The design is kept as the server has it, so that parts
//! nobody touched stay as they were.

mod begin;
mod controls;
mod draw;

use crate::{
    about::About,
    edit::{self, fresh, is_open, list, text},
    model::{
        GroupList, Named as Entry, RoleList, Template, TemplateCreate, TemplateGet, TemplateUpdate,
    },
    tools,
};
use gpui::{
    Context, Entity, EventEmitter, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::{input::InputState, scroll::ScrollableElement};
use ows_api::Value;
use ows_ui::{
    Calls, Named, Words, Workspace,
    parts::{column, toast, toast_problem},
    pick::People,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;

pub use begin::{Begin, rules};

pub enum Said {
    /// The template was saved.
    Saved,
    Left,
}

/// What a line of text is written into the design as.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Text,
    /// A number, or nothing where the line is empty.
    Number,
    /// Names with commas between them; each gets an id that begins with this word.
    Names(&'static str),
    /// What a condition compares with: a number where the field holds one, and a list for `in`.
    Compared {
        numeric: bool,
        several: bool,
    },
}
impl Kind {
    fn read(self, text: &str) -> Option<Value> {
        let parts = || {
            text.split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
        };
        let number = || {
            text.trim()
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .map(whole)
        };
        match self {
            Self::Text => Some(text.into()),
            Self::Number => number(),
            Self::Names(word) => {
                let names = parts()
                    .enumerate()
                    .map(|(at, name)| json!({ "id": format!("{word}_{}", at + 1), "label": name }));
                Some(names.collect::<Vec<_>>().into())
            }
            Self::Compared { several: true, .. } => {
                Some(parts().map(Value::from).collect::<Vec<_>>().into())
            }
            Self::Compared { numeric, .. } => {
                number().filter(|_| numeric).or_else(|| Some(text.into()))
            }
        }
    }
    fn write(self, value: Option<&Value>) -> String {
        match value {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Number(number)) => number.to_string(),
            Some(Value::Array(all)) => {
                let names = all
                    .iter()
                    .map(|one| one["label"].as_str().or(one.as_str()).unwrap_or_default());
                names.collect::<Vec<_>>().join(", ")
            }
            _ => String::new(),
        }
    }
}
/// A whole number is written without a point.
fn whole(number: f64) -> Value {
    if number.fract() == 0. && number.abs() < 1e15 {
        json!(number as i64)
    } else {
        json!(number)
    }
}

/// What is kept on this computer until it is saved.
#[derive(Serialize, Deserialize)]
struct Draft {
    original: Value,
    design: Value,
    advanced: bool,
}

pub struct Designer {
    pub about: Entity<About>,
    pub roles: Vec<Entry>,
    pub groups: Vec<Entry>,
    pub design: Value,
    original: Value,
    pub id: Option<String>,
    pub revision: Option<i64>,
    pub slug: String,
    of: String,
    restored: bool,
    pub advanced: bool,
    /// The fields text is written in, by the places in the design they write to.
    lines: HashMap<String, (Entity<InputState>, Subscription)>,
    /// The same for people, and whether the names of some were not known yet.
    people: HashMap<String, (Entity<People>, bool, Subscription)>,
    pub versions: Vec<Value>,
    pub compared: usize,
    /// The step whose settings are open.
    pub open: Option<String>,
    /// The routes of the quick setup that were left for another, to come back to.
    pub left: HashMap<String, Value>,
    pub before: Vec<Value>,
    pub after: Vec<Value>,
    typing: Option<String>,
    pub report_file: Option<String>,
    pub busy: bool,
    _heard: Vec<Subscription>,
}
impl EventEmitter<Said> for Designer {}

impl Designer {
    pub fn new(begin: Begin, about: Entity<About>, cx: &mut Context<Self>) -> Self {
        let key = key_of(&begin.of);
        let workspace = Workspace::of(cx);
        let kept = workspace
            .store
            .answer::<Option<Draft>>(&workspace.account(), &key)
            .flatten();
        let kept = kept.filter(|kept| kept.original == begin.design);
        let restored = kept.is_some();
        let (design, advanced) = kept.map_or((begin.design.clone(), begin.advanced), |kept| {
            (kept.design, kept.advanced)
        });
        let heard = vec![cx.observe(&about, |this: &mut Self, _, cx| {
            this.people.retain(|_, (_, nameless, _)| !*nameless);
            cx.notify();
        })];
        let mut this = Self {
            about,
            roles: vec![],
            groups: vec![],
            design,
            original: begin.design,
            id: begin.id,
            revision: begin.revision,
            slug: begin.slug,
            of: begin.of,
            restored,
            advanced,
            lines: HashMap::new(),
            people: HashMap::new(),
            versions: vec![],
            compared: 0,
            open: None,
            left: HashMap::new(),
            before: vec![],
            after: vec![],
            typing: None,
            report_file: None,
            busy: false,
            _heard: heard,
        };
        cx.read::<RoleList>("", json!({}), |this, answer, _| {
            if let Ok(answer) = answer {
                this.roles = answer.roles;
            }
        });
        cx.read::<GroupList>("", json!({}), |this, answer, _| {
            if let Ok(groups) = answer {
                this.groups = groups;
            }
        });
        this.read_versions(cx);
        this.read_report_file(cx);
        this
    }
    fn read_versions(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.id.clone() else { return };
        cx.call::<TemplateGet>(
            ows_api::approvals::TemplateGetInput { id },
            |this, answer, cx| {
                if let Ok(answer) = answer {
                    (this.versions, this.compared) = (answer.versions, 0);
                }
                cx.notify();
            },
        );
    }

    /// Whether anything differs from what is saved.
    pub fn is_changed(&self) -> bool {
        self.design != self.original
    }
    fn keep(&self, cx: &Context<Self>) {
        let draft = self.is_changed().then(|| Draft {
            original: self.original.clone(),
            design: self.design.clone(),
            advanced: self.advanced,
        });
        let workspace = Workspace::of(cx);
        workspace
            .store
            .keep(&workspace.account(), &key_of(&self.of), &draft);
    }
    fn remember(&mut self) {
        self.before.push(self.design.clone());
        let more = self.before.len().saturating_sub(30);
        self.before.drain(..more);
        self.after.clear();
    }
    /// Changes the design. The fields are made anew, because the places they write to may have moved.
    pub fn change(&mut self, cx: &mut Context<Self>, act: impl FnOnce(&mut Value)) {
        self.remember();
        act(&mut self.design);
        self.refresh(cx);
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.lines.clear();
        self.people.clear();
        self.typing = None;
        self.keep(cx);
        cx.notify();
    }
    pub fn put(&mut self, path: &str, value: impl Into<Value>, cx: &mut Context<Self>) {
        let value = value.into();
        self.change(cx, |design| edit::put(design, path, Some(value)));
    }
    /// The results went to a table of the file, which the server wrote into the template.
    pub fn synced(&mut self, revision: Option<i64>, table: String, cx: &mut Context<Self>) {
        self.revision = revision;
        self.original["reportingBaseFileId"] = self.design["reportingBaseFileId"].clone();
        self.original["reportingBaseTableId"] = table.as_str().into();
        self.put("/reportingBaseTableId", table, cx);
    }
    /// What is typed into one field is one step back.
    fn type_in(&mut self, path: &str, value: Option<Value>, cx: &mut Context<Self>) {
        if self.typing.as_deref() != Some(path) {
            self.remember();
            self.typing = Some(path.to_owned());
        }
        edit::put(&mut self.design, path, value);
        self.keep(cx);
        cx.notify();
    }
    pub fn undo(&mut self, back: bool, cx: &mut Context<Self>) {
        let (from, to) = if back {
            (&mut self.before, &mut self.after)
        } else {
            (&mut self.after, &mut self.before)
        };
        if let Some(design) = from.pop() {
            to.push(std::mem::replace(&mut self.design, design));
            self.refresh(cx);
        }
    }

    pub fn fields(&self) -> &[Value] {
        list(&self.design, "/formSchema/fields")
    }

    /// Whether it says enough to be saved.
    fn is_whole(&self) -> bool {
        let route = |at: &Value| {
            let nodes = list(at, "/nodes");
            !nodes.is_empty() && !is_open(nodes, self.fields())
        };
        let others = list(&self.design, "/departmentOverrides");
        let audience = &self.design["submitterAudience"];
        let someone = text(audience, "/kind") == "everyone" || !list(audience, "/ids").is_empty();
        route(&self.design["chainSpec"])
            && someone
            && others
                .iter()
                .all(|one| one["chainSpec"].is_null() || route(&one["chainSpec"]))
    }
    /// What the server reviews, simulates and changes.
    pub fn input(&self) -> Value {
        let part = |name: &str| self.design[name].clone();
        let mut input = json!({
            "scopeDepartmentId": Some(text(&self.design, "/scopeDepartmentId")).filter(|id| !id.is_empty()),
            "design": {
                "name": part("name"), "formSchema": part("formSchema"), "chainSpec": part("chainSpec"),
                "specialCases": part("specialCases"), "departmentOverrides": part("departmentOverrides"),
                "submitterAudience": part("submitterAudience"),
            },
        });
        if let Some(id) = &self.id {
            input["id"] = id.clone().into();
        }
        if let Some(revision) = self.revision {
            input["expectedRevision"] = revision.into();
        }
        input
    }
    /// Takes a design the assistant changed.
    pub fn take(&mut self, design: &Value, cx: &mut Context<Self>) {
        let design = design.clone();
        self.advanced = true;
        self.change(cx, |known| {
            for name in ["name", "formSchema", "chainSpec"] {
                known[name] = design[name].clone();
            }
            known["specialCases"] = rules(&design["specialCases"]);
        });
    }

    pub fn save(&mut self, publish: bool, window: &mut Window, cx: &mut Context<Self>) {
        let trimmed = |name: &str| text(&self.design, &format!("/{name}")).trim().to_owned();
        let some = |name: &str| Some(trimmed(name)).filter(|text| !text.is_empty());
        let mut input = self.design.clone();
        for (name, value) in [
            ("name", trimmed("name")),
            ("description", trimmed("description")),
        ] {
            input[name] = value.into();
        }
        for name in ["reportingBaseFileId", "reportingBaseTableId"] {
            input[name] = json!(some(name));
        }
        input["timeoutConfig"] = self.design["specialCases"]["timeouts"].clone();
        input["publish"] = publish.into();
        self.busy = true;
        cx.notify();
        let took = move |this: &mut Self,
                         answer: ows_ui::Answer<Template>,
                         window: &mut Window,
                         cx: &mut Context<Self>| {
            this.busy = false;
            match answer {
                Ok(template) => {
                    // The draft on this computer is of the template that was opened.
                    this.original = this.design.clone();
                    this.keep(cx);
                    (this.id, this.revision, this.slug) = (
                        Some(template.id.clone()),
                        Some(template.updated_at),
                        template.slug.clone(),
                    );
                    this.of = format!("edit {}", template.id);
                    this.restored = false;
                    let word = if publish {
                        "approvals.templates.publishedNotice"
                    } else {
                        "approvals.templates.savedNotice"
                    };
                    toast(cx.text(word), window, cx);
                    this.read_versions(cx);
                    cx.emit(Said::Saved);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        };
        match &self.id {
            Some(id) => {
                input["id"] = id.clone().into();
                input["expectedRevision"] = json!(self.revision);
                // Where a template belongs is settled when it is made.
                edit::put(&mut input, "/scopeDepartmentId", None);
                cx.call_in::<TemplateUpdate>(window, input, took);
            }
            None => {
                input["scopeDepartmentId"] = json!(some("scopeDepartmentId"));
                if !self.slug.is_empty() {
                    input["slug"] = self.slug.clone().into();
                }
                cx.call_in::<TemplateCreate>(window, input, took);
            }
        }
    }

    /// The names of what a route may lead to.
    pub fn names(&self, cx: &Context<Self>) -> tools::Names {
        tools::Names {
            about: self.about.clone(),
            departments: self.departments(cx),
            roles: self.roles.clone(),
            groups: self.groups.clone(),
        }
    }
}

fn key_of(of: &str) -> String {
    format!("approvals design {of}")
}

/// A step of a route that begins with nobody chosen.
pub fn step(label: SharedString, mode: &str, target: Value) -> Value {
    json!({ "id": fresh(), "kind": "step", "label": label.as_ref(), "mode": mode, "target": target })
}

impl Render for Designer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let basics = self.draw_basics(window, cx);
        let fields = if self.advanced {
            self.draw_fields(window, cx)
        } else {
            self.draw_simple_fields(window, cx)
        };
        let route = self.draw_chain(window, cx);
        let rest = if self.advanced {
            self.draw_rest(window, cx)
        } else {
            vec![]
        };
        let page = column()
            .max_w(px(900.))
            .mx_auto()
            .gap(px(20.))
            .p(px(20.))
            .pb(px(88.))
            .child(basics)
            .child(fields)
            .child(route)
            .children(rest);
        column()
            .size_full()
            .child(self.draw_head(cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().overflow_y_scrollbar().child(page))
                    .named("design"),
            )
            .child(self.draw_foot(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_written_as_its_place_holds_it() {
        assert_eq!(Kind::Number.read("12"), Some(json!(12)));
        assert_eq!(Kind::Number.read(""), None);
        assert_eq!(
            Kind::Names("row").read("One, , Two"),
            Some(json!([{ "id": "row_1", "label": "One" }, { "id": "row_2", "label": "Two" }]))
        );
        let compared = |numeric, several| Kind::Compared { numeric, several };
        assert_eq!(compared(true, false).read("4.5"), Some(json!(4.5)));
        assert_eq!(compared(false, false).read("4.5"), Some(json!("4.5")));
        assert_eq!(compared(false, true).read("a, b"), Some(json!(["a", "b"])));
        assert_eq!(
            Kind::Names("row").write(Some(&json!([{ "label": "One" }, { "label": "Two" }]))),
            "One, Two"
        );
    }

    #[test]
    fn rules_an_older_template_does_not_say_are_the_usual_ones() {
        let rules = rules(
            &json!({ "duplicateApprover": "require_each", "timeouts": { "remindAfterHours": 4 } }),
        );
        assert_eq!(rules["duplicateApprover"], "require_each");
        assert_eq!(
            rules["timeouts"],
            json!({ "remindAfterHours": 4, "escalateAfterHours": 72, "action": "escalate_next_level" })
        );
        assert_eq!(rules["awayDelegate"]["enabled"], true);
    }
}

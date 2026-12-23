//! Making and changing a template: who may use it, what it asks for, who decides and by which rules. The quick setup
//! shows what most templates need, the advanced one everything. The design is kept as the server has it, so that parts
//! nobody touched stay as they were.

use crate::{
    about::About,
    edit::{self, fresh, ids, is_on, is_open, list, text},
    model::{
        GroupList, Named as Entry, RoleList, Starter, Template, TemplateCreate, TemplateGet,
        TemplateUpdate,
    },
    starters, tools,
};
use gpui::{
    AppContext, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::Value;
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{
        column, field, heading, icon_button, main_head, part, pointed, quiet, row, symbol, toast,
        toast_problem,
    },
    pick::{Chosen, People, Someone, choice_button},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;

pub enum Said {
    /// The template was saved.
    Saved,
    Left,
}

/// What a design begins with.
pub struct Begin {
    id: Option<String>,
    revision: Option<i64>,
    slug: String,
    design: Value,
    /// What it is a draft of, for the one that is kept on this computer.
    of: String,
    advanced: bool,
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

    /// What a place says in the person's language, where its words are those of a starter.
    fn shown(&self, path: &str, kind: Kind, cx: &Context<Self>) -> String {
        let raw = kind.write(self.design.pointer(path));
        let part = match path {
            "/name" | "/description" => path[1..].to_owned(),
            _ if path.ends_with("/label") => {
                let owner = path.trim_end_matches("/label");
                let id = text(&self.design, &format!("{owner}/id"));
                match path.contains("/chainSpec") {
                    true => format!("node.{id}"),
                    false if path.contains("/options/") => return raw,
                    false => format!("field.{id}"),
                }
            }
            _ => return raw,
        };
        starters::say(&self.slug, &part, &raw, cx)
    }
    /// The field that writes to a place of the design.
    pub fn line(
        &mut self,
        path: &str,
        kind: Kind,
        hint: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let state = match self.lines.get(path) {
            Some((state, _)) => state.clone(),
            None => {
                let shown = self.shown(path, kind, cx);
                let state = cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint.into())
                        .default_value(shown)
                });
                let to = path.to_owned();
                let heard = cx.subscribe(
                    &state,
                    move |this: &mut Self, state, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            let value = kind.read(&state.read(cx).value());
                            this.type_in(&to, value, cx);
                        }
                    },
                );
                self.lines.insert(path.to_owned(), (state.clone(), heard));
                state
            }
        };
        div()
            .relative()
            .child(Input::new(&state).small())
            .named(format!("at {path}"))
    }
    /// The field that writes people to a place of the design.
    pub fn people(
        &mut self,
        path: &str,
        hint: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let people = match self.people.get(path) {
            Some((people, _, _)) => people.clone(),
            None => {
                let ids = ids(&self.design, path);
                self.about
                    .update(cx, |about, cx| about.learn(ids.clone(), cx));
                let about = self.about.read(cx);
                let nameless = ids.iter().any(|id| about.person(id).is_none());
                let chosen = ids.iter().map(|id| {
                    let name = about
                        .person(id)
                        .cloned()
                        .unwrap_or_else(|| "\u{2026}".into());
                    Someone::person(id.clone(), name)
                });
                let chosen: Vec<_> = chosen.collect();
                let people = cx.new(|cx| People::new(hint, window, cx).patient().having(chosen));
                let to = path.to_owned();
                let heard =
                    cx.subscribe(&people, move |this: &mut Self, people, _: &Chosen, cx| {
                        let ids = people.read(cx).ids();
                        this.type_in(&to, Some(ids.into()), cx);
                    });
                self.people
                    .insert(path.to_owned(), (people.clone(), nameless, heard));
                people
            }
        };
        div().relative().child(people).named(format!("at {path}"))
    }
    /// A button with choices, and what a choice does.
    pub fn choice(
        &self,
        name: impl Into<SharedString>,
        value: &str,
        choices: Vec<(String, SharedString)>,
        act: impl Fn(&mut Self, String, &mut Context<Self>) + Clone + 'static,
        cx: &Context<Self>,
    ) -> Div {
        let this = cx.entity();
        row().child(choice_button(
            name,
            &value.to_owned(),
            choices,
            move |chosen, _, cx| this.update(cx, |this, cx| act(this, chosen, cx)),
        ))
    }
    /// The same for a place of the design that holds one of a few words.
    pub fn word(&self, path: &str, value: &str, words: &[(&str, &str)], cx: &Context<Self>) -> Div {
        let choices = words
            .iter()
            .map(|(word, id)| (word.to_string(), cx.text(id)))
            .collect();
        let to = path.to_owned();
        self.choice(
            format!("at {path}"),
            value,
            choices,
            move |this, chosen, cx| this.put(&to, chosen, cx),
            cx,
        )
    }
    pub fn tick(
        &self,
        path: &str,
        label: impl Into<SharedString>,
        on: bool,
        cx: &Context<Self>,
    ) -> Div {
        let (to, id) = (path.to_owned(), SharedString::from(path.to_owned()));
        let tick = Checkbox::new(id)
            .label(label.into())
            .checked(on)
            .on_click(cx.listener(move |this, on: &bool, _, cx| this.put(&to, *on, cx)));
        pointed(tick, format!("at {path}"))
    }

    /// Several departments, roles or groups at a place, each with a way to take it off, and a button for more.
    pub fn several(
        &self,
        path: &str,
        all: &[(String, SharedString)],
        add: SharedString,
        cx: &Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let ids = ids(&self.design, path);
        let chips = ids.iter().enumerate().map(|(at, id)| {
            let name = all
                .iter()
                .find(|(known, _)| known == id)
                .map_or_else(|| SharedString::from(id.clone()), |(_, name)| name.clone());
            let to = path.to_owned();
            row()
                .gap(px(4.))
                .pl(px(10.))
                .rounded_full()
                .bg(paint.surface_container_high)
                .child(name.clone())
                .child(
                    icon_button(
                        SharedString::from(format!("off {path} {at}")),
                        "close",
                        cx.text("approvals.action.remove"),
                    )
                    .xsmall()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change(cx, |design| drop(edit::list_mut(design, &to).remove(at)))
                    })),
                )
        });
        let chips: Vec<_> = chips.collect();
        let rest = all.iter().filter(|(id, _)| !ids.contains(id)).cloned();
        let choices = std::iter::once((String::new(), add)).chain(rest).collect();
        let to = path.to_owned();
        let more = self.choice(
            format!("at {path}"),
            "",
            choices,
            move |this, chosen, cx| {
                if !chosen.is_empty() {
                    this.change(cx, |design| edit::list_mut(design, &to).push(chosen.into()));
                }
            },
            cx,
        );
        row().flex_wrap().gap(px(6.)).children(chips).child(more)
    }
    pub fn departments(&self, cx: &Context<Self>) -> Vec<(String, SharedString)> {
        let all = self.about.read(cx).departments.iter();
        all.map(|one| (one.id.clone(), one.path().to_owned().into()))
            .collect()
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

    fn draw_basics(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let name = self.line("/name", Kind::Text, "", window, cx);
        let categories = self
            .about
            .read(cx)
            .categories()
            .iter()
            .filter(|one| one.enabled);
        let categories = categories
            .map(|one| (one.id.clone(), SharedString::from(&one.name)))
            .collect();
        let category = text(&self.design, "/category").to_owned();
        let category = self.choice(
            "at /category",
            &category,
            categories,
            |this, chosen, cx| this.put("/category", chosen, cx),
            cx,
        );
        let departments = self.departments(cx);
        let scope = text(&self.design, "/scopeDepartmentId").to_owned();
        let everywhere = cx.text("approvals.designer.orgWide");
        let place: gpui::AnyElement = if self.id.is_some() {
            let named = departments
                .iter()
                .find(|(id, _)| *id == scope)
                .map(|(_, name)| name.clone());
            div().child(named.unwrap_or(everywhere)).into_any_element()
        } else {
            let choices = std::iter::once((String::new(), everywhere))
                .chain(departments.clone())
                .collect();
            let act = |this: &mut Self, chosen: String, cx: &mut Context<Self>| {
                this.put("/scopeDepartmentId", chosen, cx)
            };
            self.choice("at /scopeDepartmentId", &scope, choices, act, cx)
                .into_any_element()
        };
        let about = self.advanced.then(|| {
            let line = self.line("/description", Kind::Text, "", window, cx);
            field(cx.text("approvals.designer.description"), line, cx)
        });
        let audience = self.draw_audience(&departments, window, cx);
        let body = column()
            .gap(px(14.))
            .child(field(cx.text("approvals.designer.name"), name, cx))
            .children(about)
            .child(
                row()
                    .items_start()
                    .gap(px(24.))
                    .child(field(cx.text("approvals.classification"), category, cx))
                    .child(field(
                        cx.text("approvals.designer.scopeDepartment"),
                        place,
                        cx,
                    )),
            )
            .child(audience);
        part(cx.text("approvals.designer.basics"), None, body, cx)
    }
    fn draw_audience(
        &mut self,
        departments: &[(String, SharedString)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        const KINDS: [(&str, &str); 5] = [
            ("everyone", "approvals.routing.everyone"),
            ("departments", "approvals.routing.departments"),
            ("groups", "approvals.routing.groups"),
            ("roles", "approvals.routing.roles"),
            ("users", "approvals.routing.users"),
        ];
        let kind = text(&self.design, "/submitterAudience/kind").to_owned();
        let choices = KINDS
            .iter()
            .map(|(kind, word)| (kind.to_string(), cx.text(word)))
            .collect();
        let act = |this: &mut Self, kind: String, cx: &mut Context<Self>| {
            this.put("/submitterAudience", json!({ "kind": kind, "ids": [] }), cx);
        };
        let who = self.choice("at /submitterAudience/kind", &kind, choices, act, cx);
        let named = |all: &[Entry]| {
            all.iter()
                .map(|one| (one.id.clone(), SharedString::from(&one.name)))
                .collect::<Vec<_>>()
        };
        let path = "/submitterAudience/ids";
        let members = match kind.as_str() {
            "users" => Some(self.people(path, cx.text("approvals.form.pickPerson"), window, cx)),
            "departments" => Some(self.several(
                path,
                departments,
                cx.text("approvals.form.selectDepartment"),
                cx,
            )),
            "groups" => Some(self.several(
                path,
                &named(&self.groups),
                cx.text("approvals.designer.pickGroup"),
                cx,
            )),
            "roles" => Some(self.several(
                path,
                &named(&self.roles),
                cx.text("approvals.author.noRole"),
                cx,
            )),
            _ => None,
        };
        let below = (kind == "departments").then(|| {
            let path = "/submitterAudience/includeDescendants";
            let on = self.design.pointer(path).and_then(Value::as_bool) != Some(false);
            self.tick(path, cx.text("approvals.routing.sub"), on, cx)
        });
        let nobody = members.is_some() && list(&self.design, path).is_empty();
        column()
            .gap(px(10.))
            .child(field(cx.text("approvals.routing.who"), who, cx))
            .children(members)
            .children(below)
            .children(nobody.then(|| {
                div()
                    .text_color(paint.error)
                    .child(cx.text("approvals.routing.missing"))
            }))
    }

    /// The fields of the quick setup: only their names, and whether they have to be filled in.
    fn draw_simple_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let lines = (0..self.fields().len()).map(|at| {
            let path = format!("/formSchema/fields/{at}");
            let kind = cx.text(&format!(
                "approvals.fieldType.{}",
                text(&self.design, &format!("{path}/type"))
            ));
            let label = self.line(&format!("{path}/label"), Kind::Text, "", window, cx);
            let required = self.tick(
                &format!("{path}/required"),
                cx.text("approvals.designer.required"),
                is_on(&self.design, &format!("{path}/required")),
                cx,
            );
            row()
                .items_end()
                .gap(px(16.))
                .child(div().flex_1().child(field(kind, label, cx)))
                .child(div().pb(px(6.)).child(required))
        });
        let lines: Vec<_> = lines.collect();
        part(
            cx.text("approvals.routing.fields"),
            None,
            column().gap(px(12.)).children(lines),
            cx,
        )
    }

    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let mode = if self.advanced {
            "approvals.setup.simple"
        } else {
            "approvals.setup.advanced"
        };
        let step = |name: &'static str,
                    icon: &'static str,
                    word: &str,
                    back: bool,
                    off: bool,
                    cx: &mut Context<Self>| {
            icon_button(name, icon, cx.text(word))
                .disabled(off)
                .on_click(cx.listener(move |this, _, _, cx| this.undo(back, cx)))
                .named(name)
        };
        let title = match text(&self.design, "/name") {
            "" => cx.text("approvals.templates.create"),
            name => starters::say(&self.slug, "name", name, cx).into(),
        };
        main_head(cx)
            .child(
                icon_button(
                    "leave-design",
                    "arrow_back",
                    cx.text("approvals.author.back"),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Left)))
                .named("leave-design"),
            )
            .child(div().flex_1().min_w_0().child(heading(title)))
            .child(step(
                "undo",
                "undo",
                "approvals.author.undo",
                true,
                self.before.is_empty(),
                cx,
            ))
            .child(step(
                "redo",
                "redo",
                "approvals.author.redo",
                false,
                self.after.is_empty(),
                cx,
            ))
            .child(
                Button::new("assistant")
                    .outline()
                    .icon(symbol("wand_stars"))
                    .label(cx.text("approvals.author.assistant"))
                    .on_click(cx.listener(|this, _, window, cx| tools::assist(this, window, cx)))
                    .named("assistant"),
            )
            .child(
                Button::new("setup")
                    .outline()
                    .label(cx.text(mode))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.advanced = !this.advanced;
                        this.keep(cx);
                        cx.notify();
                    }))
                    .named("setup"),
            )
    }
    fn draw_foot(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let whole = self.is_whole();
        let ready = !self.busy && whole && !text(&self.design, "/name").trim().is_empty();
        let word = if self.restored {
            "approvals.chooser.restored"
        } else {
            "approvals.chooser.kept"
        };
        let state = self.is_changed().then(|| quiet(cx.text(word), cx));
        let wrong = (!whole).then(|| {
            div()
                .text_color(paint.error)
                .child(cx.text("approvals.routing.validation"))
        });
        row()
            .flex_none()
            .gap(px(10.))
            .px(px(16.))
            .py(px(10.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(
                Button::new("publish")
                    .primary()
                    .label(cx.text("approvals.action.savePublish"))
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, window, cx| {
                        let view = cx.entity();
                        tools::review(
                            this.input(),
                            this.names(cx),
                            window,
                            cx,
                            move |_, window, cx| {
                                view.update(cx, |this, cx| this.save(true, window, cx));
                            },
                        );
                    }))
                    .named("publish"),
            )
            .child(
                Button::new("save-draft")
                    .outline()
                    .label(cx.text("approvals.action.saveDraft"))
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, window, cx| this.save(false, window, cx)))
                    .named("save-draft"),
            )
            .child(
                Button::new("simulate")
                    .outline()
                    .icon(symbol("play_arrow"))
                    .label(cx.text("approvals.author.simulation"))
                    .on_click(cx.listener(|this, _, window, cx| tools::simulate(this, window, cx)))
                    .named("simulate"),
            )
            .children(self.is_changed().then(|| {
                Button::new("discard-design")
                    .ghost()
                    .label(cx.text("approvals.chooser.discard"))
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        // It can be taken back with undo.
                        let original = this.original.clone();
                        this.change(cx, |design| *design = original);
                    }))
                    .named("discard-design")
            }))
            .child(column().flex_1().min_w_0().children(state).children(wrong))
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

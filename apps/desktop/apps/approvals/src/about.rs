//! What every part of the app asks for: the categories and rights of the person, the templates, the departments, the
//! names of people, and how many requests wait.

use crate::model::{
    Catalog, Category, CategoryList, Department, Departments, HubList, Members, Starter, Template,
    TemplateList, TemplateStarters, Templates,
};
use gpui::{App, Context, Subscription};
use ows_api::approvals as api;
use ows_ui::{Calls, Loaded, Workspace};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub struct About {
    pub catalog: Loaded<Catalog>,
    pub templates: Loaded<Templates>,
    pub starters: Loaded<Vec<Starter>>,
    pub departments: Vec<Department>,
    pub waiting: usize,
    people: BTreeMap<String, String>,
    asked: BTreeSet<String>,
    _follow: Subscription,
}
impl About {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let follow = cx.follow(
            &[
                "approvals.",
                "drive.approval",
                "automation.decision",
                "workspace.request",
            ],
            Self::read,
        );
        let mut this = Self {
            catalog: Loaded::Waiting,
            templates: Loaded::Waiting,
            starters: Loaded::Waiting,
            departments: vec![],
            waiting: 0,
            people: BTreeMap::new(),
            asked: BTreeSet::new(),
            _follow: follow,
        };
        this.read(cx);
        cx.read::<TemplateStarters>("", api::TemplateStartersInput {}, |this, answer, _| {
            this.starters.take(answer.map(|answer| answer.starters));
        });
        cx.read::<Departments>("", json!({}), |this, answer, _| {
            if let Ok(answer) = answer {
                this.departments = answer.departments;
            }
        });
        this
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<CategoryList>("", api::CategoryListInput {}, |this, answer, _| {
            this.catalog.take(answer);
        });
        let input = api::TemplateListInput {
            include_all: Some(true),
            ..Default::default()
        };
        cx.read::<TemplateList>("", input, |this, answer, _| this.templates.take(answer));
        let input = api::HubListInput {
            view: Some("awaiting_me".into()),
            state: Some("pending".into()),
            limit: Some(100),
            ..Default::default()
        };
        cx.read::<HubList>("waiting", input, |this, answer, _| {
            if let Ok(answer) = answer {
                this.waiting = answer.items.len();
            }
        });
    }

    /// Whether this person manages templates: administrators do, and those a template or its scope names.
    pub fn manages(&self, cx: &App) -> bool {
        let named = self
            .templates
            .ready()
            .is_some_and(|templates| templates.can_manage_templates);
        named || Workspace::of(cx).me.administers()
    }
    pub fn can_order(&self) -> bool {
        self.catalog
            .ready()
            .is_some_and(|catalog| catalog.can_manage)
    }
    pub fn can_analyze(&self) -> bool {
        self.catalog
            .ready()
            .is_some_and(|catalog| catalog.can_analyze)
    }
    /// The templates a request can be made from.
    pub fn published(&self) -> Vec<Template> {
        let all = self
            .templates
            .ready()
            .into_iter()
            .flat_map(|all| &all.templates);
        all.filter(|template| template.status == "published")
            .cloned()
            .collect()
    }
    pub fn categories(&self) -> &[Category] {
        self.catalog
            .ready()
            .map_or(&[], |catalog| &catalog.categories)
    }
    /// A category's name; one that was removed has only its id.
    pub fn category(&self, id: &str) -> String {
        let known = self.categories().iter().find(|category| category.id == id);
        known.map_or(id, |category| &category.name).to_owned()
    }
    pub fn department(&self, id: &str) -> Option<String> {
        let known = self
            .departments
            .iter()
            .find(|department| department.id == id)?;
        Some(known.name.clone())
    }
    pub fn person(&self, id: &str) -> Option<&String> {
        self.people.get(id)
    }
    /// Asks for the names of people that are known by their ids alone, once each.
    pub fn learn(&mut self, ids: impl IntoIterator<Item = String>, cx: &mut Context<Self>) {
        let ids: Vec<_> = ids
            .into_iter()
            .filter(|id| !id.is_empty() && self.asked.insert(id.clone()))
            .collect();
        if ids.is_empty() {
            return;
        }
        cx.call::<Members>(json!({ "ids": ids }), |this, answer, cx| {
            for member in answer.into_iter().flatten() {
                this.people.insert(member.user_id, member.name);
            }
            cx.notify();
        });
    }
}

//! Who decides, step by step, with the conditions that lead another way. The page draws it as a chart; here it is a
//! list that is set in, which says the same and is worked with the keyboard.

mod node;
mod parts;

use crate::{
    designer::{Designer, step},
    edit::{self, fresh, is_on, list, renew, text},
};
use gpui::{Context, Div, FontWeight, Window, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    parts::{column, field, part, quiet, row},
};
use serde_json::json;

const NODES: &str = "/chainSpec/nodes";
/// Who a step can go to.
const TARGETS: [&str; 9] = [
    "manager",
    "users",
    "department_head",
    "department_heads",
    "manager_chain",
    "organization_head",
    "group",
    "role",
    "template_admins",
];
const OPERATORS: [&str; 8] = ["eq", "neq", "gt", "gte", "lt", "lte", "contains", "in"];

fn is_numeric(field: &Value) -> bool {
    matches!(
        text(field, "/type"),
        "currency" | "number" | "rating" | "linear_scale"
    )
}
fn blank_condition(field: &str) -> Value {
    json!({ "kind": "leaf", "field": field, "op": "eq", "value": "" })
}

impl Designer {
    fn currency(&self) -> &str {
        Some(text(&self.design, "/formSchema/defaultCurrency"))
            .filter(|code| !code.is_empty())
            .unwrap_or("USD")
    }
    fn amount(&self) -> Option<String> {
        Some(text(&self.design, "/formSchema/amountFieldId").to_owned()).filter(|id| !id.is_empty())
    }
    /// What a kind of target begins with.
    fn target(&self, kind: &str) -> Value {
        match kind {
            "users" => json!({ "kind": kind, "userIds": [] }),
            "department_heads" => json!({ "kind": kind, "departmentIds": [] }),
            "group" => json!({ "kind": kind, "groupId": "" }),
            "role" => {
                json!({ "kind": kind, "roleId": self.roles.first().map(|role| role.id.clone()).unwrap_or_default() })
            }
            "manager_chain" => {
                json!({ "kind": kind, "stopRule": self.stop(if self.amount().is_some() { "until_approval_limit" } else { "levels" }) })
            }
            "manager" => json!({ "kind": kind, "level": 1 }),
            _ => json!({ "kind": kind }),
        }
    }
    /// Where the way up the managers ends.
    fn stop(&self, kind: &str) -> Value {
        match kind {
            "levels" => json!({ "kind": kind, "maxLevels": 2 }),
            "until_department_level" => json!({ "kind": kind, "targetDepth": 1 }),
            "until_approval_limit" => {
                json!({ "kind": kind, "source": "manager_chain", "currency": self.currency() })
            }
            _ => json!({ "kind": kind, "title": "" }),
        }
    }
    fn new_node(&self, kind: &str, cx: &Context<Self>) -> Value {
        if kind != "branch" {
            let mode = if kind == "department_heads" {
                "all"
            } else {
                "any_one"
            };
            return step(
                cx.text(&format!("approvals.target.{kind}")),
                mode,
                self.target(kind),
            );
        }
        let sum = self.amount();
        let first = self
            .fields()
            .first()
            .map(|field| text(field, "/id").to_owned())
            .unwrap_or_default();
        let when = match &sum {
            Some(field) => json!({ "kind": "leaf", "field": field, "op": "gt", "value": "" }),
            None => blank_condition(&first),
        };
        let target = if sum.is_some() {
            self.target("manager_chain")
        } else {
            json!({ "kind": "manager", "level": 2 })
        };
        json!({
            "id": fresh(), "kind": "branch", "label": cx.text("approvals.draft.condition").as_ref(), "defaultSteps": [],
            "branches": [{ "id": fresh(), "label": cx.text("approvals.draft.branch").as_ref(), "when": when,
                "steps": [step(cx.text("approvals.draft.escalated"), "any_one", target)] }],
        })
    }
    fn insert(&mut self, path: &str, at: usize, node: Value, cx: &mut Context<Self>) {
        self.open = Some(text(&node, "/id").to_owned());
        self.change(cx, |design| edit::list_mut(design, path).insert(at, node));
    }

    /// The five ways the quick setup offers. Any other route is a custom one.
    fn preset(&self) -> &'static str {
        let kind = |node: &Value| {
            Some(text(node, "/target/kind").to_owned())
                .filter(|_| text(node, "/kind") != "branch")
                .unwrap_or_default()
        };
        let kinds: Vec<_> = list(&self.design, NODES).iter().map(kind).collect();
        let kinds: Vec<_> = kinds.iter().map(String::as_str).collect();
        match kinds.as_slice() {
            ["manager"] => "manager",
            ["department_head"] => "department_head",
            ["users"] => "users",
            ["department_heads"] => "department_heads",
            ["manager", "department_head"] => "sequence",
            _ => "custom",
        }
    }
    fn take_preset(&mut self, chosen: String, cx: &mut Context<Self>) {
        let now = self.design.pointer(NODES).cloned().unwrap_or_default();
        self.left.insert(self.preset().to_owned(), now);
        let kinds: &[&str] = match chosen.as_str() {
            "sequence" => &["manager", "department_head"],
            "custom" => &[],
            kind => &[kind],
        };
        let nodes = match self.left.get(&chosen) {
            Some(nodes) => nodes.clone(),
            None => kinds
                .iter()
                .map(|kind| self.new_node(kind, cx))
                .collect::<Vec<_>>()
                .into(),
        };
        self.change(cx, |design| edit::put(design, NODES, Some(nodes)));
    }

    /// The button between two steps that puts another there.
    fn draw_insert(&self, path: &str, at: usize, cx: &Context<Self>) -> Div {
        let kinds = TARGETS.iter().map(|kind| {
            (
                kind.to_string(),
                cx.text(&format!("approvals.target.{kind}")),
            )
        });
        let none = (String::new(), cx.text("approvals.designer.addStep"));
        let choices = std::iter::once(none)
            .chain(kinds)
            .chain([("branch".into(), cx.text("approvals.designer.addBranch"))])
            .collect();
        let to = path.to_owned();
        let button = self.choice(
            format!("insert {path} {at}"),
            "",
            choices,
            move |this, kind, cx| {
                if !kind.is_empty() {
                    let node = this.new_node(&kind, cx);
                    this.insert(&to, at, node, cx);
                }
            },
            cx,
        );
        row().child(button)
    }

    fn draw_route(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let count = list(&self.design, path).len();
        let nodes: Vec<_> = (0..count)
            .map(|at| self.draw_node(path, at, count, window, cx))
            .collect();
        column()
            .gap(px(8.))
            .children(nodes)
            .child(self.draw_insert(path, count, cx))
    }

    pub fn draw_chain(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let shows = "/chainSpec/showUpcomingProgress";
        let progress = self.tick(
            shows,
            cx.text("approvals.setup.progress"),
            is_on(&self.design, shows),
            cx,
        );
        let title = if self.advanced {
            "approvals.designer.chainHeading"
        } else {
            "approvals.designer.nav.chain"
        };
        let body = if self.advanced {
            self.draw_whole_chain(window, cx)
        } else {
            self.draw_simple_chain(window, cx)
        };
        part(
            cx.text(title),
            None,
            column().gap(px(14.)).child(progress).child(body),
            cx,
        )
    }
    fn draw_simple_chain(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        const WAYS: [(&str, &str); 5] = [
            ("manager", "approvals.target.manager"),
            ("sequence", "approvals.routing.sequence"),
            ("department_head", "approvals.target.department_head"),
            ("users", "approvals.target.users"),
            ("department_heads", "approvals.target.department_heads"),
        ];
        let preset = self.preset();
        let mut choices: Vec<_> = WAYS
            .iter()
            .map(|(way, word)| (way.to_string(), cx.text(word)))
            .collect();
        if preset == "custom" || self.left.contains_key("custom") {
            choices.insert(0, ("custom".into(), cx.text("approvals.routing.custom")));
        }
        let way = self.choice(
            "route",
            preset,
            choices,
            |this, chosen, cx| this.take_preset(chosen, cx),
            cx,
        );
        let count = list(&self.design, NODES).len();
        let steps: Vec<_> = if preset == "custom" {
            let words = cx.text_with("approvals.setup.preserved", &[("count", count.into())]);
            vec![quiet(words, cx)]
        } else {
            (0..count)
                .map(|at| {
                    let place = format!("{NODES}/{at}");
                    let label = text(&self.design, &format!("{place}/label")).to_owned();
                    let label = crate::starters::say(
                        &self.slug,
                        &format!("node.{}", text(&self.design, &format!("{place}/id"))),
                        &label,
                        cx,
                    );
                    column()
                        .gap(px(8.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{}. {label}", at + 1)),
                        )
                        .child(self.draw_target(&place, window, cx))
                })
                .collect()
        };
        column()
            .gap(px(14.))
            .child(field(cx.text("approvals.routing.method"), way, cx))
            .children(steps)
    }
    fn draw_whole_chain(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let route = self.draw_route(NODES, window, cx);
        let copies = self.people(
            "/chainSpec/copyToUserIds",
            cx.text("approvals.new.copyToPlaceholder"),
            window,
            cx,
        );
        let count = list(&self.design, "/departmentOverrides").len();
        let names = self.departments(cx);
        let others = (0..count).map(|at| {
            let path = format!("/departmentOverrides/{at}");
            let id = text(&self.design, &format!("{path}/departmentId")).to_owned();
            let name = names
                .iter()
                .find(|(known, _)| *known == id)
                .map_or_else(|| id.clone().into(), |(_, name)| name.clone());
            let below = format!("{path}/includeDescendants");
            let below = self.tick(
                &below,
                cx.text("approvals.routing.sub"),
                is_on(&self.design, &below),
                cx,
            );
            let own = self
                .design
                .pointer(&format!("{path}/chainSpec"))
                .is_some_and(Value::is_object);
            let route = if own {
                self.draw_route(&format!("{path}/chainSpec/nodes"), window, cx)
            } else {
                quiet(cx.text("approvals.author.inherited"), cx)
            };
            column()
                .gap(px(10.))
                .p(px(12.))
                .rounded(px(8.))
                .bg(paint.surface_container)
                .child(
                    row()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex_1()
                                .font_weight(FontWeight::MEDIUM)
                                .child(name.clone()),
                        )
                        .child(
                            Button::new(("remove-other", at))
                                .ghost()
                                .small()
                                .label(cx.text("approvals.author.removeOverride"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.change(cx, |design| {
                                        drop(
                                            edit::list_mut(design, "/departmentOverrides")
                                                .remove(at),
                                        )
                                    });
                                }))
                                .named(format!("remove-route {name}")),
                        ),
                )
                .child(below)
                .child(route)
        });
        let others: Vec<_> = others.collect();
        let used: Vec<_> = list(&self.design, "/departmentOverrides")
            .iter()
            .map(|one| text(one, "/departmentId").to_owned())
            .collect();
        let rest = names.into_iter().filter(|(id, _)| !used.contains(id));
        let choices = std::iter::once((String::new(), cx.text("approvals.author.addOverride")))
            .chain(rest)
            .collect();
        // Another route begins as a copy of the main one.
        let add = self.choice(
            "add-route",
            "",
            choices,
            |this, id, cx| {
                if id.is_empty() {
                    return;
                }
                let mut chain = this.design["chainSpec"].clone();
                for node in edit::list_mut(&mut chain, "/nodes") {
                    renew(node);
                }
                let other =
                    json!({ "departmentId": id, "includeDescendants": false, "chainSpec": chain });
                this.change(cx, |design| {
                    edit::list_mut(design, "/departmentOverrides").push(other)
                });
            },
            cx,
        );
        let head = |word: &str, help: &str| {
            column()
                .gap(px(4.))
                .child(div().font_weight(FontWeight::MEDIUM).child(cx.text(word)))
                .child(quiet(cx.text(help), cx))
        };
        column()
            .gap(px(14.))
            .child(route)
            .child(head("approvals.author.cc", "approvals.author.ccHelp"))
            .child(copies)
            .child(head(
                "approvals.author.section.departmentOverrides",
                "approvals.author.overrideHelp",
            ))
            .children(others)
            .child(row().child(add))
    }
}

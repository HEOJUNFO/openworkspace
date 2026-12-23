//! Who decides, step by step, with the conditions that lead another way. The page draws it as a chart; here it is a
//! list that is set in, which says the same and is worked with the keyboard.

use crate::{
    designer::{Designer, Kind, step},
    edit::{self, fresh, is_on, list, renew, text},
    model::Named as Entry,
    outline::{condition_words, target_words},
};
use gpui::{Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    parts::{chip, column, field, icon_button, part, quiet, row, symbol},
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

    fn draw_node(
        &mut self,
        path: &str,
        at: usize,
        count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let place = format!("{path}/{at}");
        let node = self.design.pointer(&place).cloned().unwrap_or_default();
        let id = text(&node, "/id").to_owned();
        let is_branch = text(&node, "/kind") == "branch";
        let label = match text(&node, "/label") {
            "" => cx.text("approvals.designer.branchTitle").to_string(),
            label => crate::starters::say(&self.slug, &format!("node.{id}"), label, cx),
        };
        let open = self.open.as_ref() == Some(&id);
        let words = if is_branch {
            cx.text("approvals.author.firstMatch")
        } else {
            target_words(&node["target"], &self.names(cx), cx)
        };
        let several = matches!(
            text(&node, "/target/kind"),
            "users" | "department_heads" | "group" | "role"
        );
        let mode = several.then(|| {
            let mode = if text(&node, "/mode") == "all" {
                "approvals.mode.all"
            } else {
                "approvals.mode.any_one"
            };
            chip(
                cx.text(mode),
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        });
        let moved = |icon: &'static str, word: &str, to: Option<usize>, cx: &mut Context<Self>| {
            let list = path.to_owned();
            icon_button(
                SharedString::from(format!("{icon} {id}")),
                icon,
                cx.text(word),
            )
            .small()
            .disabled(to.is_none())
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(to) = to {
                    this.change(cx, |design| edit::list_mut(design, &list).swap(at, to));
                }
            }))
        };
        let up = moved(
            "arrow_upward",
            "approvals.routing.up",
            at.checked_sub(1),
            cx,
        )
        .named(format!("up {label}"));
        let down = moved(
            "arrow_downward",
            "approvals.routing.down",
            Some(at + 1).filter(|to| *to < count),
            cx,
        )
        .named(format!("down {label}"));
        let (from, twin) = (path.to_owned(), node.clone());
        let copy = icon_button(
            SharedString::from(format!("copy {id}")),
            "content_copy",
            cx.text("approvals.author.copy"),
        )
        .small()
        .on_click(cx.listener(move |this, _, _, cx| {
            let mut twin = twin.clone();
            renew(&mut twin);
            this.insert(&from, at + 1, twin, cx);
        }))
        .named(format!("copy {label}"));
        let from = path.to_owned();
        let remove = icon_button(
            SharedString::from(format!("remove {id}")),
            "delete",
            cx.text("approvals.action.remove"),
        )
        .small()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.change(cx, |design| drop(edit::list_mut(design, &from).remove(at)))
        }))
        .named(format!("remove {label}"));
        let toggle = {
            let id = id.clone();
            icon_button(
                SharedString::from(format!("open {id}")),
                "edit",
                cx.text("approvals.action.edit"),
            )
            .small()
            .selected(open)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open = if this.open.as_ref() == Some(&id) {
                    None
                } else {
                    Some(id.clone())
                };
                cx.notify();
            }))
        };
        let head = row()
            .gap(px(10.))
            .child(symbol(if is_branch { "account_tree" } else { "person" }).size(px(18.)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{}. {label}", at + 1)),
                    )
                    .child(quiet(words, cx)),
            )
            .children(mode)
            .child(toggle.named(format!("edit {label}")))
            .child(up)
            .child(down)
            .child(copy)
            .child(remove);
        let name = open.then(|| {
            let line = self.line(&format!("{place}/label"), Kind::Text, "", window, cx);
            field(cx.text("approvals.detail.stepLabel"), line, cx)
        });
        let settings = (open && !is_branch).then(|| self.draw_target(&place, window, cx));
        let branches = is_branch.then(|| self.draw_branches(&place, open, window, cx));
        column()
            .gap(px(12.))
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(if open {
                paint.primary
            } else {
                paint.outline_variant
            })
            .bg(paint.surface)
            .child(head)
            .children(name)
            .children(settings)
            .children(branches)
    }

    fn draw_branches(
        &mut self,
        place: &str,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let count = list(&self.design, &format!("{place}/branches")).len();
        let lane = || {
            column()
                .gap(px(8.))
                .pl(px(14.))
                .border_l_2()
                .border_color(paint.outline_variant)
        };
        let lanes = (0..count).map(|at| {
            let all = format!("{place}/branches");
            let when = format!("{all}/{at}/when");
            let acts = open.then(|| {
                let swap =
                    |icon: &'static str, word: &str, to: Option<usize>, cx: &mut Context<Self>| {
                        let all = all.clone();
                        icon_button(
                            SharedString::from(format!("{icon} {all} {at}")),
                            icon,
                            cx.text(word),
                        )
                        .small()
                        .disabled(to.is_none())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(to) = to {
                                this.change(cx, |design| edit::list_mut(design, &all).swap(at, to));
                            }
                        }))
                    };
                let gone = all.clone();
                row()
                    .gap(px(4.))
                    .child(swap(
                        "arrow_upward",
                        "approvals.routing.up",
                        at.checked_sub(1),
                        cx,
                    ))
                    .child(swap(
                        "arrow_downward",
                        "approvals.routing.down",
                        Some(at + 1).filter(|to| *to < count),
                        cx,
                    ))
                    .child(
                        icon_button(
                            SharedString::from(format!("remove {all} {at}")),
                            "delete",
                            cx.text("approvals.action.remove"),
                        )
                        .small()
                        .disabled(count < 2)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change(cx, |design| {
                                drop(edit::list_mut(design, &gone).remove(at))
                            });
                        })),
                    )
            });
            let condition = if open {
                self.draw_condition(&when, window, cx)
            } else {
                let words = condition_words(
                    &self.design.pointer(&when).cloned().unwrap_or_default(),
                    self.fields(),
                    cx,
                );
                div().text_color(paint.primary).child(words)
            };
            let steps = self.draw_route(&format!("{all}/{at}/steps"), window, cx);
            lane()
                .child(
                    row()
                        .items_start()
                        .gap(px(8.))
                        .child(div().flex_1().min_w_0().child(condition))
                        .children(acts),
                )
                .child(quiet(cx.text("approvals.routing.then"), cx))
                .child(steps)
        });
        let lanes: Vec<_> = lanes.collect();
        let more = open.then(|| {
            let all = format!("{place}/branches");
            row().child(
                Button::new(SharedString::from(format!("another {place}")))
                    .ghost()
                    .small()
                    .icon(symbol("add"))
                    .label(cx.text("approvals.routing.another"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let field = this.fields().first().map(|field| text(field, "/id").to_owned()).unwrap_or_default();
                        let label = cx.text("approvals.draft.branch");
                        let one = step(cx.text("approvals.draft.step"), "any_one", json!({ "kind": "manager", "level": 1 }));
                        let branch = json!({ "id": fresh(), "label": label.as_ref(), "when": blank_condition(&field), "steps": [one] });
                        this.change(cx, |design| edit::list_mut(design, &all).push(branch));
                    }))
                    .named(format!("another {place}")),
            )
        });
        let rest = format!("{place}/defaultSteps");
        let none = list(&self.design, &rest)
            .is_empty()
            .then(|| quiet(cx.text("approvals.routing.skip"), cx));
        let rest = self.draw_route(&rest, window, cx);
        column()
            .gap(px(14.))
            .children(open.then(|| quiet(cx.text("approvals.author.help.branch"), cx)))
            .children(lanes)
            .children(more)
            .child(
                lane()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text("approvals.routing.otherwise")),
                    )
                    .children(none)
                    .child(rest),
            )
    }

    /// A condition, or several that are joined, or one that is turned round.
    fn draw_condition(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let expression = self.design.pointer(path).cloned().unwrap_or_default();
        let first = self
            .fields()
            .first()
            .map(|field| text(field, "/id").to_owned())
            .unwrap_or_default();
        let act = |name: String, word: &str, next: Value, cx: &mut Context<Self>| {
            let to = path.to_owned();
            Button::new(SharedString::from(name.clone()))
                .ghost()
                .xsmall()
                .label(cx.text(word))
                .on_click(cx.listener(move |this, _, _, cx| this.put(&to, next.clone(), cx)))
                .named(name)
        };
        let group = || {
            column()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(paint.surface_container)
        };
        match text(&expression, "/kind") {
            "not" => {
                let inside = self.draw_condition(&format!("{path}/condition"), window, cx);
                let back = act(
                    format!("include {path}"),
                    "approvals.author.include",
                    expression["condition"].clone(),
                    cx,
                );
                group()
                    .child(quiet(cx.text("approvals.routing.not"), cx))
                    .child(inside)
                    .child(row().child(back))
            }
            kind @ ("and" | "or") => {
                let words = [
                    ("and", "approvals.routing.and"),
                    ("or", "approvals.routing.or"),
                ];
                let join = self.word(&format!("{path}/kind"), kind, &words, cx);
                let count = list(&expression, "/conditions").len();
                let all = (0..count).map(|at| {
                    let mut rest = list(&expression, "/conditions").to_vec();
                    rest.remove(at);
                    // One that is left alone needs nothing around it.
                    let next = if rest.len() == 1 {
                        rest.remove(0)
                    } else {
                        json!({ "kind": kind, "conditions": rest })
                    };
                    let remove = act(
                        format!("remove {path} {at}"),
                        "approvals.action.remove",
                        next,
                        cx,
                    );
                    row()
                        .items_start()
                        .gap(px(8.))
                        .child(div().flex_1().min_w_0().child(self.draw_condition(
                            &format!("{path}/conditions/{at}"),
                            window,
                            cx,
                        )))
                        .child(remove)
                });
                let all: Vec<_> = all.collect();
                let mut more = expression.clone();
                edit::list_mut(&mut more, "/conditions").push(blank_condition(&first));
                let more = act(
                    format!("add {path}"),
                    "approvals.author.addCondition",
                    more,
                    cx,
                );
                group()
                    .child(row().child(join))
                    .children(all)
                    .child(row().child(more))
            }
            _ => {
                let both = json!({ "kind": "and", "conditions": [expression.clone(), blank_condition(&first)] });
                let round = json!({ "kind": "not", "condition": expression.clone() });
                let both = act(
                    format!("add {path}"),
                    "approvals.author.addCondition",
                    both,
                    cx,
                );
                let round = act(format!("not {path}"), "approvals.routing.not", round, cx);
                let line = self.draw_comparison(path, &expression, window, cx);
                column()
                    .gap(px(4.))
                    .child(line)
                    .child(row().gap(px(4.)).child(both).child(round))
            }
        }
    }
    fn draw_comparison(
        &mut self,
        path: &str,
        one: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (id, operator) = (text(one, "/field").to_owned(), text(one, "/op").to_owned());
        let known = self
            .fields()
            .iter()
            .find(|field| text(field, "/id") == id)
            .cloned();
        let numeric = known.as_ref().is_some_and(is_numeric);
        let mut fields: Vec<_> = self
            .fields()
            .iter()
            .map(|field| {
                (
                    text(field, "/id").to_owned(),
                    SharedString::from(text(field, "/label").to_owned()),
                )
            })
            .collect();
        if known.is_none() {
            let word = if id.starts_with('$') {
                id.clone().into()
            } else {
                cx.text("approvals.routing.fieldMissing")
            };
            fields.insert(0, (id.clone(), word));
        }
        let to = path.to_owned();
        let what = self.choice(
            format!("at {path}/field"),
            &id,
            fields,
            move |this, field, cx| this.put(&to, blank_condition(&field), cx),
            cx,
        );
        let fits = |one: &&&str| match **one {
            now if now == operator => true,
            "gt" | "gte" | "lt" | "lte" => numeric || known.is_none(),
            "contains" => !numeric,
            _ => true,
        };
        let operators = OPERATORS
            .iter()
            .filter(fits)
            .map(|one| {
                (
                    one.to_string(),
                    cx.text(&format!("approvals.routing.{one}")),
                )
            })
            .collect();
        let to = path.to_owned();
        let how = self.choice(
            format!("at {path}/op"),
            &operator,
            operators,
            move |this, chosen, cx| {
                this.change(cx, |design| {
                    // A list is compared as one, and everything else is not.
                    let value = design
                        .pointer(&format!("{to}/value"))
                        .cloned()
                        .unwrap_or_default();
                    let value = match (chosen == "in", value) {
                        (true, Value::Array(all)) => all.into(),
                        (true, value) if value == "" => json!([]),
                        (true, value) => json!([value]),
                        (false, Value::Array(all)) => all.into_iter().next().unwrap_or("".into()),
                        (false, value) => value,
                    };
                    edit::put(design, &format!("{to}/op"), Some(chosen.into()));
                    edit::put(design, &format!("{to}/value"), Some(value));
                });
            },
            cx,
        );
        let options: Vec<_> = known
            .iter()
            .flat_map(|field| list(field, "/options"))
            .map(|one| {
                one["label"]
                    .as_str()
                    .or(one.as_str())
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        let place = format!("{path}/value");
        let value = if !options.is_empty() && matches!(operator.as_str(), "eq" | "neq") {
            let now = text(one, "/value").to_owned();
            let mut choices = vec![(String::new(), cx.text("approvals.designer.condValue"))];
            choices.extend(
                options
                    .into_iter()
                    .map(|label| (label.clone(), label.into())),
            );
            self.choice(
                format!("at {place}"),
                &now,
                choices,
                move |this, chosen, cx| this.put(&place, chosen, cx),
                cx,
            )
        } else {
            let kind = Kind::Compared {
                numeric,
                several: operator == "in",
            };
            let hint = cx.text("approvals.designer.condValue");
            self.line(&place, kind, hint, window, cx).w(px(160.))
        };
        row()
            .flex_wrap()
            .gap(px(8.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text("approvals.routing.if")),
            )
            .child(what)
            .child(how)
            .child(value)
    }

    /// Who a step goes to, and how many of them have to agree.
    fn draw_target(&mut self, place: &str, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let path = format!("{place}/target");
        let target = self.design.pointer(&path).cloned().unwrap_or_default();
        let kind = text(&target, "/kind").to_owned();
        let several = matches!(
            kind.as_str(),
            "users" | "department_heads" | "group" | "role"
        );
        let who = self.advanced.then(|| {
            let kinds = TARGETS
                .iter()
                .map(|kind| {
                    (
                        kind.to_string(),
                        cx.text(&format!("approvals.target.{kind}")),
                    )
                })
                .collect();
            let to = place.to_owned();
            let act = move |this: &mut Self, kind: String, cx: &mut Context<Self>| {
                let target = this.target(&kind);
                this.change(cx, |design| {
                    edit::put(design, &format!("{to}/target"), Some(target));
                    if kind == "department_heads" {
                        edit::put(design, &format!("{to}/mode"), Some("all".into()));
                    }
                });
            };
            let button = self.choice(format!("at {path}/kind"), &kind, kinds, act, cx);
            field(cx.text("approvals.designer.targetKind"), button, cx)
        });
        let mode = several.then(|| {
            let words = [
                ("any_one", "approvals.mode.any_one"),
                ("all", "approvals.mode.all"),
            ];
            let now = text(&self.design, &format!("{place}/mode")).to_owned();
            field(
                cx.text("approvals.designer.stepMode"),
                self.word(&format!("{place}/mode"), &now, &words, cx),
                cx,
            )
        });
        let level = (self.advanced && kind == "manager").then(|| {
            let line = self.line(&format!("{path}/level"), Kind::Number, "1", window, cx);
            field(cx.text("approvals.routing.level"), line.w(px(80.)), cx)
        });
        let help = self
            .advanced
            .then(|| quiet(cx.text(&format!("approvals.author.help.{kind}")), cx));
        let rule = several.then(|| {
            let all = text(&self.design, &format!("{place}/mode")) == "all";
            quiet(
                cx.text(if all {
                    "approvals.author.all"
                } else {
                    "approvals.author.any_one"
                }),
                cx,
            )
        });
        let named = |all: &[Entry]| {
            all.iter()
                .map(|one| (one.id.clone(), SharedString::from(&one.name)))
                .collect::<Vec<_>>()
        };
        let one_of = |this: &Self,
                      name: &str,
                      none: &str,
                      all: Vec<(String, SharedString)>,
                      cx: &Context<Self>| {
            let to = format!("{path}/{name}");
            let now = text(&target, &format!("/{name}")).to_owned();
            let choices = std::iter::once((String::new(), cx.text(none)))
                .chain(all)
                .collect();
            let act = move |this: &mut Self, chosen: String, cx: &mut Context<Self>| {
                this.change(cx, |design| {
                    edit::put(design, &to, (!chosen.is_empty()).then(|| chosen.into()))
                });
            };
            this.choice(format!("at {path}/{name}"), &now, choices, act, cx)
        };
        let settings = match kind.as_str() {
            "users" => Some(self.people(
                &format!("{path}/userIds"),
                cx.text("approvals.detail.pickApproverPlaceholder"),
                window,
                cx,
            )),
            "department_heads" => {
                let add = cx.text("approvals.form.selectDepartment");
                let chosen = self.several(
                    &format!("{path}/departmentIds"),
                    &self.departments(cx),
                    add,
                    cx,
                );
                Some(
                    column()
                        .gap(px(6.))
                        .child(chosen)
                        .child(quiet(cx.text("approvals.setup.departments"), cx)),
                )
            }
            "department_head" => Some(one_of(
                self,
                "departmentId",
                "approvals.author.requesterDept",
                self.departments(cx),
                cx,
            )),
            "group" => Some(one_of(
                self,
                "groupId",
                "approvals.designer.pickGroup",
                named(&self.groups),
                cx,
            )),
            "role" => Some(one_of(
                self,
                "roleId",
                "approvals.author.noRole",
                named(&self.roles),
                cx,
            )),
            "manager_chain" => Some(self.draw_stop(&format!("{path}/stopRule"), window, cx)),
            _ => None,
        };
        column()
            .gap(px(10.))
            .child(
                row()
                    .items_start()
                    .gap(px(16.))
                    .children(who)
                    .children(mode)
                    .children(level),
            )
            .children(help)
            .children(rule)
            .children(settings)
    }
    fn draw_stop(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let rule = self.design.pointer(path).cloned().unwrap_or_default();
        let kind = text(&rule, "/kind").to_owned();
        let kinds = [
            "levels",
            "until_title_or_role",
            "until_department_level",
            "until_approval_limit",
        ];
        let kinds = kinds.iter().filter(|one| {
            **one != "until_approval_limit" || **one == kind || self.amount().is_some()
        });
        let kinds = kinds
            .map(|kind| {
                (
                    kind.to_string(),
                    cx.text(&format!("approvals.stopRule.{kind}")),
                )
            })
            .collect();
        let to = path.to_owned();
        let act = move |this: &mut Self, kind: String, cx: &mut Context<Self>| {
            let stop = this.stop(&kind);
            this.put(&to, stop, cx);
        };
        let button = self.choice(format!("at {path}/kind"), &kind, kinds, act, cx);
        let detail = match kind.as_str() {
            "levels" => {
                let line = self
                    .line(&format!("{path}/maxLevels"), Kind::Number, "2", window, cx)
                    .w(px(80.));
                field(cx.text("approvals.designer.maxLevels"), line, cx)
            }
            "until_department_level" => {
                let line = self
                    .line(
                        &format!("{path}/targetDepth"),
                        Kind::Number,
                        "1",
                        window,
                        cx,
                    )
                    .w(px(80.));
                field(cx.text("approvals.author.depth"), line, cx)
            }
            "until_approval_limit" => {
                let sum = self.amount().and_then(|id| {
                    self.fields()
                        .iter()
                        .find(|field| text(field, "/id") == id)
                        .cloned()
                });
                let label = sum.map_or_else(
                    || cx.text("approvals.routing.fieldMissing"),
                    |field| text(&field, "/label").to_owned().into(),
                );
                let currency = Some(text(&rule, "/currency"))
                    .filter(|code| !code.is_empty())
                    .unwrap_or(self.currency());
                quiet(
                    cx.text_with(
                        "approvals.author.basis",
                        &[
                            ("field", label.as_ref().into()),
                            ("currency", currency.into()),
                        ],
                    ),
                    cx,
                )
            }
            _ => {
                let title = self
                    .line(&format!("{path}/title"), Kind::Text, "", window, cx)
                    .w(px(220.));
                let role = text(&rule, "/roleId").to_owned();
                let none = (String::new(), cx.text("approvals.author.noRole"));
                let roles = self
                    .roles
                    .iter()
                    .map(|role| (role.id.clone(), SharedString::from(&role.name)));
                let to = format!("{path}/roleId");
                let act = move |this: &mut Self, chosen: String, cx: &mut Context<Self>| {
                    this.change(cx, |design| {
                        edit::put(design, &to, (!chosen.is_empty()).then(|| chosen.into()))
                    });
                };
                let role = self.choice(
                    format!("at {path}/roleId"),
                    &role,
                    std::iter::once(none).chain(roles).collect(),
                    act,
                    cx,
                );
                let place = format!("{path}/untilDepartmentHead");
                let head = self.tick(
                    &place,
                    cx.text("approvals.author.headStop"),
                    is_on(&rule, "/untilDepartmentHead"),
                    cx,
                );
                column()
                    .gap(px(10.))
                    .child(
                        row()
                            .items_start()
                            .gap(px(16.))
                            .child(field(cx.text("approvals.author.title"), title, cx))
                            .child(field(cx.text("approvals.designer.orgRole"), role, cx)),
                    )
                    .child(head)
            }
        };
        column()
            .gap(px(10.))
            .child(field(cx.text("approvals.designer.stopRule"), button, cx))
            .child(quiet(cx.text(&format!("approvals.author.{kind}")), cx))
            .child(detail)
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

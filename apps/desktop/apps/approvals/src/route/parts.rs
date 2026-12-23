//! What a step says: whom it asks, under which condition, and how long it waits.

use super::{OPERATORS, TARGETS, blank_condition, is_numeric};
use crate::{
    designer::{Designer, Kind},
    edit::{self, is_on, list, text},
    model::Named as Entry,
};
use gpui::{Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    parts::{column, field, quiet, row},
};
use serde_json::json;

impl Designer {
    /// A condition, or several that are joined, or one that is turned round.
    pub(super) fn draw_condition(
        &mut self,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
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
    pub(super) fn draw_target(
        &mut self,
        place: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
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
}

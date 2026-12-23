//! The conditions of a choice: rules that all or any must hold, and groups of rules in them. An expression the form
//! has no rules for stays the text it is.

use super::{
    Editor,
    fields::link,
    text::{Kind, Line},
};
use crate::model::{
    condition::{self, Condition, DEEPEST, Join, Operator, Row, Rules, UNFINISHED},
    expression::{Piece, body, value},
    tree::Filter,
    variables::{schema_of, types},
};
use gpui::{Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, quiet, row},
};
use serde_json::{Value, json};
use std::rc::Rc;

/// Writes a whole condition. A group writes its part into the one it is in.
type Write = Rc<dyn Fn(&mut Editor, String, &mut Context<Editor>)>;

fn operators(cx: &Context<Editor>) -> Vec<(String, SharedString)> {
    let place = |operator: Operator| {
        let at = Operator::ALL.iter().position(|one| *one == operator);
        at.unwrap_or_default().to_string()
    };
    Operator::ALL
        .into_iter()
        .map(|operator| (place(operator), cx.text(operator.label())))
        .collect()
}
fn operator(place: &str) -> Operator {
    let place: usize = place.parse().unwrap_or_default();
    Operator::ALL.get(place).copied().unwrap_or(Operator::Is)
}
fn place(operator: Operator) -> String {
    let at = Operator::ALL.iter().position(|one| *one == operator);
    at.unwrap_or_default().to_string()
}

impl Editor {
    pub(super) fn condition(
        &mut self,
        key: &str,
        when: &str,
        write: impl Fn(&mut Self, String, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let write: Write = Rc::new(write);
        if let Some(rules) = condition::rules(when) {
            return self.rules(key, &rules, write, 1, window, cx);
        }
        let simple = write.clone();
        let typed = self.typed(
            Line::new(key, Kind::Plain, when.into()),
            move |this, value, cx| {
                let value = value.as_ref().and_then(Value::as_str).unwrap_or_default();
                write(this, value.to_owned(), cx);
            },
            window,
            cx,
        );
        let button = link("simple", "refresh", cx.text("flows.panel.simpleCondition"))
            .on_click(cx.listener(move |this, _, _, cx| simple(this, UNFINISHED.to_owned(), cx)));
        column()
            .w_full()
            .gap(px(6.))
            .child(typed)
            .child(row().child(button.named("simple")))
    }

    fn rules(
        &mut self,
        key: &str,
        rules: &Rules,
        write: Write,
        depth: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let editable = self.is_editable();
        let (parts, join) = (Rc::new(rules.parts.clone()), rules.join);
        // The condition with one of its parts another, or without it.
        let with = {
            let (parts, write) = (parts.clone(), write.clone());
            Rc::new(
                move |this: &mut Self, at: usize, part: Option<String>, cx: &mut Context<Self>| {
                    let mut parts = parts.as_ref().clone();
                    match part {
                        Some(part) => parts[at] = part,
                        None => drop(parts.remove(at)),
                    }
                    write(this, condition::joined(&parts, join), cx);
                },
            )
        };
        let several = rules.rows.len() > 1;
        let mut form = column().w_full().gap(px(10.));
        if rules.always {
            form = form.child(quiet(cx.text("flows.condition.always"), cx));
        }
        if several {
            let modes = [
                (Join::All, "all", "flows.condition.all"),
                (Join::Any, "any", "flows.condition.any"),
            ];
            form = form.child(row().gap(px(6.)).children(modes.map(|(mode, name, label)| {
                let (parts, write) = (parts.clone(), write.clone());
                let name = format!("{name} {key}");
                crate::draw::pill(name, cx.text(label), mode == join, cx).when(editable, |pill| {
                    pill.on_click(cx.listener(move |this, _, _, cx| {
                        write(this, condition::joined(&parts, mode), cx);
                    }))
                })
            })));
        }
        for (at, rule) in rules.rows.iter().enumerate() {
            let number = [("index", (at + 1).into())];
            let place = format!("{key}.{at}");
            let remove = with.clone();
            let remove = |id: &str, cx: &mut Context<Self>| {
                (several && editable).then(|| {
                    let name = format!("drop {place}");
                    link(name.clone(), "delete", cx.text(id))
                        .on_click(cx.listener(move |this, _, _, cx| remove(this, at, None, cx)))
                        .named(name)
                })
            };
            let head = |label: SharedString| {
                row().justify_between().child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(paint.on_surface_variant)
                        .child(label),
                )
            };
            let card = column()
                .w_full()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(10.))
                .border_1()
                .border_color(paint.outline_variant);
            form = form.child(match rule {
                Row::Group(inner) => {
                    let label = cx.text_with("flows.condition.group", &number);
                    let with = with.clone();
                    let write: Write = Rc::new(move |this, when, cx| {
                        with(this, at, Some(format!("({})", body(&when))), cx);
                    });
                    let head = head(label).children(remove("flows.condition.removeGroup", cx));
                    card.child(head)
                        .child(self.rules(&place, inner, write, depth + 1, window, cx))
                }
                Row::One(rule) => {
                    let label = match several {
                        true => cx.text_with("flows.condition.index", &number),
                        false => cx.text("flows.panel.variable"),
                    };
                    let with = with.clone();
                    let write = move |this: &mut Self, when: String, cx: &mut Context<Self>| {
                        with(this, at, Some(body(&when).to_owned()), cx);
                    };
                    let head = head(label).children(remove("flows.condition.remove", cx));
                    card.child(head)
                        .child(self.rule(&place, rule, Rc::new(write), window, cx))
                }
            });
        }
        if rules.always || !editable {
            return form;
        }
        let add = |id: &str, name: &str, part: String, cx: &mut Context<Self>| {
            let (parts, write) = (parts.clone(), write.clone());
            let name = format!("{name} {key}");
            link(name.clone(), "add", cx.text(id))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let mut parts = parts.as_ref().clone();
                    parts.push(part.clone());
                    write(this, condition::joined(&parts, join), cx);
                }))
                .named(name)
        };
        let group = match join {
            Join::All => "(() or ())",
            Join::Any => "(() and ())",
        };
        form.child(
            row()
                .gap(px(4.))
                .child(add(
                    "flows.condition.add",
                    "add-rule",
                    body(UNFINISHED).to_owned(),
                    cx,
                ))
                .when(depth < DEEPEST, |actions| {
                    actions.child(add(
                        "flows.condition.addGroup",
                        "add-group",
                        group.to_owned(),
                        cx,
                    ))
                }),
        )
    }

    /// One rule: a variable, how it is compared, and with what.
    fn rule(
        &mut self,
        key: &str,
        rule: &Condition,
        write: Write,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let schema = rule.left.as_ref().and_then(|left| {
            let text = value(&[Piece::Variable(left.clone())]);
            schema_of(&text, &self.variables)
        });
        let kinds: Vec<String> = types(schema.as_ref().unwrap_or(&Value::Null))
            .into_iter()
            .map(str::to_owned)
            .collect();
        let has = |kind: &str| kinds.iter().any(|one| one == kind);
        let (words, numeric) = (has("string"), has("number") || has("integer"));
        let yes_or_no = has("boolean") && !words;
        let before = rule.clone();
        let set = Rc::new(
            move |this: &mut Self, mut next: Condition, cx: &mut Context<Self>| {
                // "Contains" compares text. Back at equality, the value is of the field's own kind again.
                if before.operator == Operator::Contains
                    && matches!(next.operator, Operator::Is | Operator::IsNot)
                {
                    if yes_or_no {
                        next.quoted = false;
                        if !matches!(next.right.as_str(), "true" | "false") {
                            next.right.clear();
                        }
                    } else if numeric && !words && next.right.parse::<f64>().is_err() {
                        next.right.clear();
                    }
                }
                let text = words || next.quoted && !numeric;
                write(this, condition::write(&next, false, text), cx);
            },
        );
        let form = column().w_full().gap(px(8.));
        let left = format!("left {key}");
        let Some(reference) = &rule.left else {
            let (set, rule) = (set.clone(), rule.clone());
            let pick = move |this: &mut Self, one, _: &mut Window, cx: &mut Context<Self>| {
                let mut next = rule.clone();
                next.left = Some(one);
                next.missing = false;
                set(this, next, cx);
            };
            return form.children(self.variable(&left, &Value::Null, false, cx, pick));
        };
        let (clear, cleared) = (set.clone(), rule.clone());
        let chip = self.chip(&left, reference, cx, move |this, _, cx| {
            let mut next = cleared.clone();
            next.left = None;
            clear(this, next, cx);
        });
        let (compare, compared) = (set.clone(), rule.clone());
        let how = self.select(
            format!("operator {key}"),
            operators(cx),
            &place(rule.operator),
            cx,
            move |this, chosen, _, cx| {
                let mut next = compared.clone();
                next.operator = operator(&chosen);
                compare(this, next, cx);
            },
        );
        let line = row().gap(px(6.)).items_start().child(how);
        let right = format!("right {key}");
        let equal = matches!(rule.operator, Operator::Is | Operator::IsNot);
        let line = if rule.operator == Operator::Empty {
            line
        } else if yes_or_no && !rule.quoted && equal {
            let options = vec![
                (String::new(), "\u{2014}".into()),
                ("true".to_owned(), cx.text("flows.panel.yes")),
                ("false".to_owned(), cx.text("flows.panel.no")),
            ];
            let rule = rule.clone();
            line.child(self.select(
                right,
                options,
                &rule.right.clone(),
                cx,
                move |this, chosen, _, cx| {
                    let mut next = rule.clone();
                    next.right = chosen;
                    set(this, next, cx);
                },
            ))
        } else {
            let number = numeric && rule.operator != Operator::Contains && !rule.quoted;
            let kind = if number { Kind::Number } else { Kind::Plain };
            let value = match (number, serde_json::from_str(&rule.right)) {
                (true, Ok(value @ Value::Number(_))) => value,
                (true, _) => Value::Null,
                _ => json!(rule.right),
            };
            let rule = rule.clone();
            let typed = self.typed(
                Line::new(&right, kind, value).hint(cx.text("flows.panel.compareWith")),
                move |this, value, cx| {
                    let mut next = rule.clone();
                    next.right = match value {
                        Some(Value::String(text)) => text,
                        Some(number) => number.to_string(),
                        None => String::new(),
                    };
                    set(this, next, cx);
                },
                window,
                cx,
            );
            line.child(typed.flex_1())
        };
        form.child(chip).child(line)
    }

    /// Keep some of a list: the list, a field of its items, and what the field must be.
    pub(super) fn filter(
        &mut self,
        pointer: &str,
        filter: &Filter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        use super::{
            faces::NO_LIST,
            fields::{labeled, reference},
        };
        let write = {
            let pointer = pointer.to_owned();
            Rc::new(
                move |this: &mut Self, filter: Filter, cx: &mut Context<Self>| {
                    let mut task = this.at(&pointer);
                    filter.write(&mut task);
                    this.change(
                        &format!("{pointer}/filter"),
                        |definition| crate::model::tree::replace(definition, &pointer, task),
                        cx,
                    );
                },
            )
        };
        let list = reference(&filter.list.as_str().into());
        let source = match list {
            Some(list) => {
                let (write, filter) = (write.clone(), filter.clone());
                self.chip("list", &list, cx, move |this, _, cx| {
                    let list = NO_LIST.to_owned();
                    write(
                        this,
                        Filter {
                            list,
                            ..filter.clone()
                        },
                        cx,
                    );
                })
            }
            None => {
                let (write, filter) = (write.clone(), filter.clone());
                let lists = json!({ "type": "array" });
                let pick = self.variable("list", &lists, false, cx, move |this, one, _, cx| {
                    let list = crate::model::expression::written(&one.written());
                    write(
                        this,
                        Filter {
                            list,
                            ..filter.clone()
                        },
                        cx,
                    );
                });
                div().children(pick)
            }
        };
        let form = column().w_full().gap(px(14.)).child(labeled(
            cx.text("flows.panel.filterList"),
            source,
            cx,
        ));
        let item = schema_of(&filter.list, &self.variables);
        let item = item.map(|list| list["items"].clone()).unwrap_or_default();
        let plain = condition::read(&filter.when, true).filter(|rule| {
            rule.left
                .as_ref()
                .is_none_or(|left| left.variable == "item" && left.path.len() <= 1)
        });
        let Some(rule) = plain else {
            let (write, filter) = (write.clone(), filter.clone());
            let typed = self.typed(
                Line::new("when", Kind::Plain, filter.when.clone().into()),
                move |this, value, cx| {
                    let when = value.as_ref().and_then(Value::as_str).unwrap_or_default();
                    if crate::model::expression::is_expression(when) {
                        let when = when.to_owned();
                        write(
                            this,
                            Filter {
                                when,
                                ..filter.clone()
                            },
                            cx,
                        );
                    }
                },
                window,
                cx,
            );
            return form.child(labeled(cx.text("flows.panel.filterField"), typed, cx));
        };
        let field = rule
            .left
            .as_ref()
            .and_then(|left| match left.path.first()? {
                crate::model::expression::Part::Name(name) => Some(name.clone()),
                crate::model::expression::Part::At(at) => Some(at.to_string()),
            });
        let field = field.unwrap_or_default();
        let set = {
            let (write, filter, item) = (write.clone(), filter.clone(), item.clone());
            Rc::new(
                move |this: &mut Self,
                      field: &str,
                      operator,
                      right: String,
                      cx: &mut Context<Self>| {
                    use crate::model::expression::{Part, Reference};
                    let path = (!field.is_empty()).then(|| Part::from(field));
                    let rule = Condition {
                        left: Some(Reference::new("item", path)),
                        operator,
                        right,
                        quoted: false,
                        ..Condition::default()
                    };
                    let schema = match field {
                        "" => &item,
                        field => &item["properties"][field],
                    };
                    let when = condition::write(&rule, true, schema["type"] == "string");
                    write(
                        this,
                        Filter {
                            when,
                            ..filter.clone()
                        },
                        cx,
                    );
                },
            )
        };
        let known = item["properties"].as_object().into_iter().flatten();
        let known: Vec<_> = known
            .map(|(name, _)| (name.clone(), SharedString::from(name.clone())))
            .collect();
        let (how, right) = (rule.operator, rule.right.clone());
        // The names are known where the step that finds the list says them; others are typed.
        let which = if known.is_empty() {
            let (set, right) = (set.clone(), right.clone());
            self.typed(
                Line::new("filter-field", Kind::Plain, field.clone().into())
                    .hint(cx.text("flows.panel.wholeItem")),
                move |this, value, cx| {
                    let field = value.as_ref().and_then(Value::as_str).unwrap_or_default();
                    set(this, field, how, right.clone(), cx);
                },
                window,
                cx,
            )
        } else {
            let mut options = vec![(String::new(), cx.text("flows.panel.wholeItem"))];
            options.extend(known);
            let (set, right) = (set.clone(), right.clone());
            self.select(
                "filter-field",
                options,
                &field,
                cx,
                move |this, field, _, cx| {
                    set(this, &field, how, right.clone(), cx);
                },
            )
        };
        let (compare, of, same) = (set.clone(), field.clone(), right.clone());
        let how_choice = self.select(
            "filter-operator",
            operators(cx),
            &place(how),
            cx,
            move |this, chosen, _, cx| compare(this, &of, operator(&chosen), same.clone(), cx),
        );
        let form = form
            .child(labeled(cx.text("flows.panel.filterField"), which, cx))
            .child(labeled(cx.text("flows.panel.operator"), how_choice, cx));
        if how == Operator::Empty {
            return form;
        }
        let typed = self.typed(
            Line::new("filter-value", Kind::Plain, right.into()),
            move |this, value, cx| {
                let right = value.as_ref().and_then(Value::as_str).unwrap_or_default();
                set(this, &field, how, right.to_owned(), cx);
            },
            window,
            cx,
        );
        form.child(labeled(cx.text("flows.panel.compareWith"), typed, cx))
    }
}

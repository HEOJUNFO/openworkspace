//! The dialog of a group whose members follow a rule: conditions on what the directory says of people, put together
//! row by row or written as an expression, and who fits it right now.

use crate::common::*;
use gpui::{Role, Subscription};
use gpui_component::WindowExt as _;
use gpui_component::{
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    spinner::Spinner,
};
use ows_api::Capability;
use ows_api::organization::{
    GroupDynamicCreate, GroupDynamicPreview, GroupDynamicPreviewOutput as Fits, GroupDynamicUpdate,
    group_dynamic_get::Dynamic,
};
use ows_ui::{
    CallError, Calls,
    pick::{People, Someone, choice_button},
};
use serde_json::json;

const ATTRIBUTES: [&str; 9] = [
    "department",
    "department_and_below",
    "title",
    "manager",
    "costCenter",
    "location",
    "employeeType",
    "memberOf",
    "custom",
];
const OPERATORS: [&str; 6] = ["eq", "neq", "in", "contains", "startsWith", "exists"];

/// One condition: what is looked at, how, and against what.
struct Row {
    attribute: String,
    /// The key of the organization's own attribute.
    key: Entity<InputState>,
    operator: String,
    value: Entity<InputState>,
    /// A department or a group that was chosen.
    chosen: String,
    manager: Entity<People>,
}
/// A rule taken apart into rows, where it is made of nothing more.
#[derive(Debug, Default, PartialEq)]
struct Parted {
    any: bool,
    negated: bool,
    rows: Vec<(String, String, String)>,
}
fn part_rule(rule: &Value) -> Option<Parted> {
    let negated = rule["op"] == "not";
    let rule = if negated { &rule["rule"] } else { rule };
    let any = rule["op"] == "or";
    let leaves = if any || rule["op"] == "and" {
        rule["rules"].as_array()?.clone()
    } else {
        vec![rule.clone()]
    };
    let rows = leaves.iter().map(|leaf| {
        let operator = leaf["op"].as_str().filter(|op| OPERATORS.contains(op))?;
        let words = |value: &Value| match value.as_str() {
            Some(text) => text.to_owned(),
            None => value.to_string(),
        };
        let value = match operator {
            "exists" => String::new(),
            "in" => leaf["values"]
                .as_array()?
                .iter()
                .map(words)
                .collect::<Vec<_>>()
                .join(", "),
            _ => words(&leaf["value"]),
        };
        Some((
            leaf["attribute"].as_str()?.to_owned(),
            operator.to_owned(),
            value,
        ))
    });
    Some(Parted {
        any,
        negated,
        rows: rows.collect::<Option<_>>()?,
    })
}
/// The rule the rows make. None while a value is missing in all of them.
fn whole_rule(parted: &Parted) -> Option<Value> {
    let leaf = |(attribute, operator, value): &(String, String, String)| {
        let value = value.trim();
        if attribute.is_empty() || (operator != "exists" && value.is_empty()) {
            return None;
        }
        Some(match operator.as_str() {
            "exists" => json!({ "op": "exists", "attribute": attribute }),
            "in" => {
                let values = value.split([',', '\u{ff0c}']).map(str::trim);
                let values: Vec<_> = values.filter(|value| !value.is_empty()).collect();
                json!({ "op": "in", "attribute": attribute, "values": values })
            }
            operator => json!({ "op": operator, "attribute": attribute, "value": value }),
        })
    };
    let mut leaves: Vec<_> = parted.rows.iter().filter_map(leaf).collect();
    let rule = match leaves.len() {
        0 => return None,
        1 => leaves.remove(0),
        _ => json!({ "op": if parted.any { "or" } else { "and" }, "rules": leaves }),
    };
    Some(if parted.negated {
        json!({ "op": "not", "rule": rule })
    } else {
        rule
    })
}

/// The rule as an expression, as the workspace writes it. `within` is how tightly what stands around it binds.
fn in_words(rule: &Value, within: u8) -> String {
    let attribute = rule["attribute"].as_str().unwrap_or_default();
    let list = |of: &Value, by: &str, within: u8| {
        let parts = of.as_array().into_iter().flatten();
        parts
            .map(|part| in_words(part, within))
            .collect::<Vec<_>>()
            .join(by)
    };
    match rule["op"].as_str().unwrap_or_default() {
        "or" => {
            let words = list(&rule["rules"], " || ", 1);
            if within > 1 {
                format!("({words})")
            } else {
                words
            }
        }
        "and" => {
            let words = list(&rule["rules"], " && ", 2);
            if within > 2 {
                format!("({words})")
            } else {
                words
            }
        }
        "not" => {
            let words = in_words(&rule["rule"], 3);
            let plain = matches!(rule["rule"]["op"].as_str(), Some("eq" | "neq" | "in"));
            if plain {
                format!("!({words})")
            } else {
                format!("!{words}")
            }
        }
        "exists" => format!("has({attribute})"),
        "eq" => format!("{attribute} == {}", rule["value"]),
        "neq" => format!("{attribute} != {}", rule["value"]),
        "in" => {
            let values = rule["values"].as_array().into_iter().flatten();
            let values: Vec<_> = values.map(Value::to_string).collect();
            format!("{attribute} in [{}]", values.join(", "))
        }
        operator => format!("{attribute}.{operator}({})", rule["value"]),
    }
}

pub struct RuleEditor {
    /// The group whose rule it is. None for a new one.
    group: Option<String>,
    form: Entity<Form>,
    written: bool,
    any: bool,
    negated: bool,
    rows: Vec<Row>,
    expression: Entity<TextareaState>,
    fits: Option<Fits>,
    busy: bool,
    problem: Option<SharedString>,
    _heard: Vec<Subscription>,
}

impl RuleEditor {
    fn new(group: Option<&Dynamic>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let form = Form::new(window, cx, |form| {
            let of = |value: Option<&String>| value.cloned().unwrap_or_default();
            let name = group.map(|group| group.name.clone()).unwrap_or_default();
            form.line("name", "admin.organization.name", &name).needed();
            if group.is_none() {
                form.yes("policy", "admin.organization.groups.policyOnly", false);
            }
            let email = of(group.and_then(|group| group.email.as_ref()));
            let description = of(group.and_then(|group| group.description.as_ref()));
            form.line("email", "admin.organization.groups.address", &email);
            if group.is_none() {
                form.when("policy", &["false"]);
            }
            form.line(
                "description",
                "admin.organization.description",
                &description,
            );
        });
        let example = cx.text("admin.organization.dynamic.celExample");
        let words = group
            .map(|group| group.expression.clone())
            .unwrap_or_default();
        let expression = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(example)
                .default_value(words)
        });
        let rule = group.and_then(|group| serde_json::to_value(&group.rule).ok());
        let parted = rule.as_ref().and_then(part_rule);
        let written = group.is_some() && parted.is_none();
        let mut parted = parted.unwrap_or_default();
        if parted.rows.is_empty() {
            parted
                .rows
                .push(("title".into(), "eq".into(), String::new()));
        }
        let mut editor = Self {
            group: group.map(|group| group.id.clone()),
            form,
            written,
            any: parted.any,
            negated: parted.negated,
            rows: vec![],
            expression: expression.clone(),
            fits: None,
            busy: false,
            problem: None,
            _heard: vec![cx.subscribe(&expression, |this, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.changed(cx);
                }
            })],
        };
        for row in parted.rows {
            editor.add_row(row, window, cx);
        }
        editor
    }

    /// What was found no longer belongs to what is asked now.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.fits = None;
        self.problem = None;
        cx.notify();
    }
    fn add_row(
        &mut self,
        (attribute, operator, value): (String, String, String),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let own = attribute.strip_prefix("custom.").map(str::to_owned);
        let attribute = if own.is_some() {
            "custom".to_owned()
        } else {
            attribute
        };
        let hints = [
            cx.text("admin.organization.dynamic.customKeyPlaceholder"),
            cx.text("admin.organization.dynamic.valuePlaceholder"),
            cx.text("admin.organization.dynamic.chooseManager"),
        ];
        let [key_hint, value_hint, manager_hint] = hints;
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(key_hint)
                .default_value(own.unwrap_or_default())
        });
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(value_hint)
                .default_value(value.clone())
        });
        let boss = (attribute == "manager" && !value.is_empty())
            .then(|| Someone::person(value.clone(), Known::person(&value, cx).to_string()));
        let manager = cx.new(|cx| {
            People::new(manager_hint, window, cx)
                .one()
                .patient()
                .having(boss.into_iter().collect())
        });
        for input in [&key, &input] {
            let heard = cx.subscribe(input, |this, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.changed(cx);
                }
            });
            self._heard.push(heard);
        }
        self.rows.push(Row {
            attribute,
            key,
            operator,
            value: input,
            chosen: value,
            manager,
        });
    }

    /// Whether the value of a row is one of a list, and not typed.
    fn is_chosen(row: &Row) -> bool {
        matches!(row.operator.as_str(), "eq" | "neq")
            && matches!(
                row.attribute.as_str(),
                "department" | "department_and_below" | "memberOf" | "manager"
            )
    }
    fn parted(&self, cx: &App) -> Parted {
        let rows = self.rows.iter().map(|row| {
            let attribute = match row.attribute.as_str() {
                "custom" => {
                    let key = row.key.read(cx).value().trim().to_lowercase();
                    if key.is_empty() {
                        key
                    } else {
                        format!("custom.{key}")
                    }
                }
                attribute => attribute.to_owned(),
            };
            let value = if !Self::is_chosen(row) {
                row.value.read(cx).value().to_string()
            } else if attribute == "manager" {
                row.manager
                    .read(cx)
                    .ids()
                    .into_iter()
                    .next()
                    .unwrap_or_default()
            } else {
                row.chosen.clone()
            };
            (attribute, row.operator.clone(), value)
        });
        Parted {
            any: self.any,
            negated: self.negated,
            rows: rows.collect(),
        }
    }
    /// What is sent of the rule: its rows, or its words.
    fn rule(&self, cx: &App) -> Option<(&'static str, Value)> {
        if self.written {
            let words = self.expression.read(cx).value().trim().to_owned();
            return (!words.is_empty()).then(|| ("expression", words.into()));
        }
        whole_rule(&self.parted(cx)).map(|rule| ("rule", rule))
    }

    /// Asks who fits the rule, and goes on with the answer.
    fn look(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Fits, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some((name, rule)) = self.rule(cx) else {
            self.problem = Some(cx.text("admin.dynamic.empty"));
            return cx.notify();
        };
        let mut input = json!({ name: rule });
        if let Some(group) = &self.group {
            input["excludeGroupId"] = group.clone().into();
        }
        self.changed(cx);
        self.busy = true;
        let work = move |api: Api| api.call_value(GroupDynamicPreview::ID, &input);
        cx.work_in(window, work, |this, answer, window, cx| {
            this.busy = false;
            let read = |fits| serde_json::from_value::<Fits>(fits);
            let fits = answer.and_then(|fits| {
                read(fits).map_err(|error| CallError::Unreadable(error.to_string()))
            });
            match fits {
                Ok(fits) => then(this, fits, window, cx),
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }

    /// Goes on in words, or in rows. What was written is read by the workspace; a rule that is more than rows stays in
    /// words.
    fn turn(&mut self, written: bool, window: &mut Window, cx: &mut Context<Self>) {
        if written == self.written {
            return;
        }
        if written {
            if let Some(rule) = whole_rule(&self.parted(cx)) {
                let words = in_words(&rule, 0);
                self.expression
                    .update(cx, |input, cx| input.set_value(words, window, cx));
            }
            self.written = true;
            return self.changed(cx);
        }
        if self.rule(cx).is_none() {
            self.written = false;
            return self.changed(cx);
        }
        self.look(window, cx, |this, fits, window, cx| {
            let rule = serde_json::to_value(&fits.rule).ok();
            let Some(parted) = rule.as_ref().and_then(part_rule) else {
                this.problem = Some(cx.text("admin.dynamic.onlyWritten"));
                return;
            };
            (this.any, this.negated, this.written) = (parted.any, parted.negated, false);
            this.rows.clear();
            for row in parted.rows {
                this.add_row(row, window, cx);
            }
        });
    }

    fn draw_row(&self, at: usize, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        let named = |prefix: &str, values: &[&'static str], cx: &App| {
            let values = values
                .iter()
                .map(|value| ((*value).to_owned(), cx.text(&format!("{prefix}{value}"))));
            values.collect::<Vec<_>>()
        };
        let change = |set: fn(&mut Row, String)| {
            let view = cx.weak_entity();
            move |value: String, _: &mut Window, cx: &mut App| {
                let _ = view.update(cx, |this, cx| {
                    set(&mut this.rows[at], value);
                    this.changed(cx);
                });
            }
        };
        let attributes = named("admin.organization.dynamic.attr.", &ATTRIBUTES, cx);
        let operators = named("admin.organization.dynamic.op.", &OPERATORS, cx);
        let attribute = choice_button(
            "attribute",
            &row.attribute,
            attributes,
            change(|row, value| {
                row.attribute = value;
                row.chosen.clear();
            }),
        );
        let operator = choice_button(
            "operator",
            &row.operator,
            operators,
            change(|row, value| row.operator = value),
        );
        let list = |list: &[Choice], empty: &str, cx: &App| {
            let first = (String::new(), cx.text(empty));
            let list = list.iter().map(|one| (one.value.clone(), one.name.clone()));
            std::iter::once(first).chain(list).collect::<Vec<_>>()
        };
        let known = Known::of(cx);
        let value = if row.operator == "exists" {
            quiet(cx.text("admin.organization.dynamic.noValueNeeded"), cx).into_any_element()
        } else if !Self::is_chosen(row) {
            Input::new(&row.value).into_any_element()
        } else if row.attribute == "manager" {
            row.manager.clone().into_any_element()
        } else {
            let choices = if row.attribute == "memberOf" {
                list(&known.groups, "admin.organization.dynamic.chooseGroup", cx)
            } else {
                list(
                    &known.departments,
                    "admin.organization.dynamic.chooseDepartment",
                    cx,
                )
            };
            choice_button(
                "value",
                &row.chosen,
                choices,
                change(|row, value| row.chosen = value),
            )
            .into_any_element()
        };
        let remove = (self.rows.len() > 1).then(|| {
            icon_button(
                "remove-condition",
                "delete",
                cx.text("admin.organization.dynamic.removeCondition"),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.rows.remove(at);
                this.changed(cx);
            }))
            .named(format!("remove condition {}", at + 1))
        });
        row_of()
            .id(("condition", at))
            .role(Role::Group)
            .child(attribute)
            .children(
                (row.attribute == "custom").then(|| div().w(px(130.)).child(Input::new(&row.key))),
            )
            .child(operator)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w(px(160.))
                    .child(value)
                    .named("value"),
            )
            .children(remove)
            .named(format!("condition {}", at + 1))
            .into_any_element()
    }
    fn draw_rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows: Vec<_> = (0..self.rows.len())
            .map(|at| self.draw_row(at, &self.rows[at], cx))
            .collect();
        let ways = vec![
            (false, cx.text("admin.organization.dynamic.matchAll")),
            (true, cx.text("admin.organization.dynamic.matchAny")),
        ];
        let view = cx.weak_entity();
        let any = choice_button("logic", &self.any, ways, move |any, _, cx| {
            let _ = view.update(cx, |this, cx| {
                this.any = any;
                this.changed(cx);
            });
        });
        let negated = Checkbox::new("negated")
            .checked(self.negated)
            .label(cx.text("admin.organization.dynamic.negateRule"))
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.negated = *on;
                this.changed(cx);
            }));
        let add = press(
            "add-condition",
            "admin.organization.dynamic.addCondition",
            cx,
        )
        .small()
        .icon(symbol("add"))
        .on_click(cx.listener(|this, _, window, cx| {
            this.add_row(("title".into(), "eq".into(), String::new()), window, cx);
            this.changed(cx);
        }));
        let words = whole_rule(&self.parted(cx)).map(|rule| {
            quiet(in_words(&rule, 0), cx)
                .font_family("Menlo")
                .text_size(px(12.))
        });
        column()
            .gap(px(10.))
            .child(row().gap(px(12.)).child(any).child(negated))
            .children(rows)
            .child(row().child(add))
            .children(words)
            .into_any_element()
    }
    fn draw_fits(&self, cx: &App) -> Option<AnyElement> {
        let fits = self.fits.as_ref()?;
        let rows = fits.members.iter().map(|member| {
            let under = [&member.title, &member.department_path];
            let under: Vec<_> = under.into_iter().flatten().cloned().collect();
            who(
                &member.user_id,
                &member.name,
                None,
                Some(&under.join(" \u{b7} ")),
                cx,
            )
        });
        let rows: Vec<_> = rows.collect();
        let none = rows
            .is_empty()
            .then(|| quiet(cx.text("admin.organization.dynamic.previewEmpty"), cx));
        let title = counted(
            "admin.organization.dynamic.previewCount",
            fits.match_count as usize,
            cx,
        );
        Some(
            block(title, None, vec![], cx)
                .children(none)
                .children(rows)
                .into_any_element(),
        )
    }
}
fn row_of() -> Div {
    row().gap(px(8.)).items_center().flex_wrap()
}

impl Render for RuleEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let modes = vec![
            (false, cx.text("admin.organization.dynamic.modeVisual")),
            (true, cx.text("admin.organization.dynamic.modeCel")),
        ];
        let view = cx.weak_entity();
        let mode = choice_button("mode", &self.written, modes, move |written, window, cx| {
            let _ = view.update(cx, |this, cx| this.turn(written, window, cx));
        });
        let rule = if self.written {
            column()
                .gap(px(6.))
                .child(
                    div()
                        .relative()
                        .child(Textarea::new(&self.expression))
                        .named("expression"),
                )
                .child(quiet(cx.text("admin.organization.dynamic.celHint"), cx))
                .into_any_element()
        } else {
            self.draw_rows(cx)
        };
        let look = press(
            "preview-rule",
            "admin.organization.dynamic.previewAction",
            cx,
        )
        .disabled(self.busy)
        .on_click(cx.listener(|this, _, window, cx| {
            this.look(window, cx, |this, fits, _, _| this.fits = Some(fits));
        }));
        let problem = self.problem.clone();
        column()
            .gap(px(14.))
            .child(quiet(cx.text("admin.organization.dynamic.lead"), cx))
            .child(self.form.clone())
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("admin.organization.dynamic.ruleHeading")),
                    )
                    .child(mode),
            )
            .child(rule)
            .child(
                row()
                    .gap(px(10.))
                    .child(look)
                    .children(self.busy.then(Spinner::new)),
            )
            .children(problem.map(|words| note("error", words, Tone::Bad, cx).named("problem")))
            .children(self.draw_fits(cx))
    }
}

/// Opens the dialog, and goes on with the id of the group once it is kept.
pub fn edit(
    group: Option<Dynamic>,
    then: impl Fn(String, &mut Window, &mut App) + Clone + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (title, action) = if group.is_some() {
        (
            "admin.organization.dynamic.editTitle",
            "admin.organization.save",
        )
    } else {
        (
            "admin.organization.dynamic.createTitle",
            "admin.organization.create",
        )
    };
    let editor = cx.new(|cx| RuleEditor::new(group.as_ref(), window, cx));
    let shown = editor.clone();
    let most = window.viewport_size().height - px(220.);
    Ask::new(cx.text(title), cx.text(action)).width(760.).open(
        move |_, _| {
            use gpui_component::scroll::ScrollableElement;
            div()
                .max_h(most)
                .overflow_y_scrollbar()
                .child(div().pr(px(2.)).child(shown.clone()))
                .into_any_element()
        },
        move |window, cx| {
            let then = then.clone();
            editor.update(cx, |editor, cx| editor.save(then, window, cx));
            false
        },
        window,
        cx,
    );
}
impl RuleEditor {
    /// Keeps the group. The dialog goes once the workspace took it.
    fn save(
        &mut self,
        then: impl Fn(String, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        let Some(given) = self.form.update(cx, |form, cx| form.given(cx)) else {
            return;
        };
        let Some((name, rule)) = self.rule(cx) else {
            self.problem = Some(cx.text("admin.dynamic.empty"));
            return cx.notify();
        };
        let mut input = json!({ "name": given.text("name"), name: rule });
        let id = match &self.group {
            Some(group) => {
                input["id"] = group.clone().into();
                input["email"] = given.some("email").into();
                input["description"] = given.some("description").into();
                GroupDynamicUpdate::ID
            }
            None => {
                input["policyOnly"] = given.yes("policy").into();
                for field in ["email", "description"] {
                    if let Some(value) = given.some(field) {
                        input[field] = value.into();
                    }
                }
                GroupDynamicCreate::ID
            }
        };
        self.busy = true;
        self.problem = None;
        cx.notify();
        let work = move |api: Api| api.call_value(id, &input);
        cx.work_in(window, work, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(saved) => {
                    window.close_dialog(cx);
                    toast(cx.text("admin.organization.saved"), window, cx);
                    let id = saved["id"].as_str().unwrap_or_default().to_owned();
                    window.defer(cx, move |window, cx| then(id, window, cx));
                }
                Err(error) => this.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Parted, in_words, part_rule, whole_rule};

    fn row(attribute: &str, operator: &str, value: &str) -> (String, String, String) {
        (attribute.into(), operator.into(), value.into())
    }

    #[test]
    fn a_rule_is_the_same_after_it_was_taken_apart() {
        let parted = Parted {
            any: true,
            negated: true,
            rows: vec![
                row("title", "contains", "Lead"),
                row("location", "in", "Berlin, Paris"),
                row("custom.tier", "exists", ""),
            ],
        };
        let rule = whole_rule(&parted).unwrap();
        assert_eq!(part_rule(&rule), Some(parted));
        assert_eq!(
            in_words(&rule, 0),
            r#"!(title.contains("Lead") || location in ["Berlin", "Paris"] || has(custom.tier))"#
        );
    }
    #[test]
    fn rows_without_a_value_are_left_out() {
        let rows = vec![row("title", "eq", ""), row("location", "neq", "Berlin")];
        let rule = whole_rule(&Parted {
            rows,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(in_words(&rule, 0), r#"location != "Berlin""#);
        assert_eq!(whole_rule(&Parted::default()), None);
    }
}

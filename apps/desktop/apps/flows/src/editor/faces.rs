//! What each card of the chart says of its step, and what the checks found, in the person's words.

use super::{Editor, Finding};
use crate::{
    catalog::ASK,
    chart::Face,
    model::{
        expression::is_expression,
        inputs,
        schedule::Start,
        tree::{Filter, Kind, Node, STARTER, walk},
    },
    words,
};
use gpui::{Context, SharedString};
use ows_api::Capability;
use ows_ui::{Language, Words};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// What a list or an event that nobody has chosen yet is written as.
pub const NO_LIST: &str = "${ [] }";

impl Editor {
    /// The cards while the flow is edited.
    pub(super) fn lines(&mut self, cx: &mut Context<Self>) -> HashMap<String, Face> {
        let nodes = self.nodes.clone();
        let mut faces = HashMap::new();
        for node in walk(&nodes) {
            let line = self.line(node, cx);
            let face = Face {
                line: shortened(line).into(),
                ..Face::default()
            };
            faces.insert(node.pointer.clone(), face);
        }
        let start = Face {
            line: self.start_line(cx).into(),
            ..Face::default()
        };
        faces.insert(STARTER.to_owned(), start);
        for finding in self.findings.iter().flatten() {
            let Some(face) = self.card_of(finding).and_then(|card| faces.get_mut(&card)) else {
                continue;
            };
            let worse = face.problem.as_ref().is_none_or(|(error, _)| !error);
            if worse && (finding.error || face.problem.is_none()) {
                // What a step does outside is said in its panel; its card keeps its line.
                let said = finding.error.then(|| finding.message.clone());
                face.problem = Some((finding.error, said.unwrap_or_else(|| face.line.clone())));
            }
        }
        faces
    }

    /// The card a finding is about: the innermost step its pointer leads into, or what starts the flow.
    pub(super) fn card_of(&self, finding: &Finding) -> Option<String> {
        let pointer = finding.pointer.as_str();
        let leads = |node: &&Node| {
            pointer == node.pointer
                || pointer
                    .strip_prefix(node.pointer.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
        };
        let nodes = walk(&self.nodes);
        let step = nodes
            .into_iter()
            .filter(leads)
            .max_by_key(|node| node.pointer.len());
        if let Some(step) = step {
            return Some(step.pointer.clone());
        }
        let starts = ["/schedule", "/input", "/document/metadata"];
        starts
            .iter()
            .any(|start| pointer.starts_with(start))
            .then(|| STARTER.to_owned())
    }

    fn start_line(&self, cx: &Context<Self>) -> String {
        let definition = &self.definition;
        let catalog = self.catalog.read(cx);
        match Start::of(definition) {
            Start::Agent => {
                let any = definition.pointer("/schedule/on/any");
                let count = any.and_then(Value::as_array).map_or(0, Vec::len);
                let metadata = &definition["document"]["metadata"];
                let condition = metadata[super::starter::AGENT]["condition"].as_str();
                let condition = condition.unwrap_or_default().to_owned();
                let said = [("condition", condition.into()), ("count", count.into())];
                cx.text_with("flows.starter.agentLine", &said).into()
            }
            _ => {
                let event = catalog.starts(definition);
                let name = words::starter(
                    definition,
                    event.map(|event| event.description.as_str()),
                    cx,
                );
                let filter = definition.pointer("/schedule/on/one/with/data");
                let filter = filter.and_then(Value::as_object).into_iter().flatten();
                let filter: Vec<_> = filter
                    .filter(|(_, value)| !value.is_object())
                    .map(|(key, value)| format!("{key} = {}", plain(value)))
                    .collect();
                let mut said = vec![name];
                if !filter.is_empty() {
                    said.push(filter.join(", "));
                }
                said.join(" \u{b7} ")
            }
        }
    }

    fn line(&mut self, node: &Node, cx: &mut Context<Self>) -> String {
        let task = &node.task;
        match &node.kind {
            Kind::Call(function) => {
                let action = words::id_of(function).to_owned();
                let none = Map::new();
                let input = task["with"].as_object().unwrap_or(&none).clone();
                match action.as_str() {
                    ASK => self.asks(&input, cx),
                    _ => self.given(&action, function, &input, cx),
                }
            }
            Kind::Branch(_, paths) => match paths.first().and_then(|path| path.when.as_deref()) {
                _ if paths.len() > 2 => {
                    let count = [("count", paths.len().into())];
                    cx.text_with("flows.condition.first", &count).into()
                }
                Some(when) => words::condition(when, cx),
                None => String::new(),
            },
            Kind::Loop(_) => match task["for"]["in"].as_str() {
                None | Some(NO_LIST) => cx.text("flows.step.chooseList").into(),
                Some(_) => {
                    let source = words::value(&task["for"]["in"], None, &Value::Null, cx);
                    cx.text_with("flows.step.loopLine", &[("source", source.into())])
                        .into()
                }
            },
            Kind::Wait => {
                let length = words::length(&task["wait"], cx);
                cx.text_with("flows.step.waitLine", &[("duration", length.into())])
                    .into()
            }
            Kind::Listen(event) => {
                let event = event.as_deref().filter(|event| !event.is_empty());
                let name = match event {
                    Some(kind) => {
                        let known = self.catalog.read(cx).event(kind).cloned();
                        let known = known.as_ref().map(|event| event.description.as_str());
                        words::of_event(kind, known, cx)
                    }
                    None => cx.text("flows.step.chooseEvent"),
                };
                let limit = match task["timeout"].get("after") {
                    Some(after) => {
                        let length = words::length(after, cx);
                        cx.text_with("flows.step.limit", &[("duration", length.into())])
                    }
                    None => cx.text("flows.step.defaultLimit"),
                };
                format!("{name} \u{b7} {limit}")
            }
            Kind::Try(..) => cx.text("flows.step.tryLine").into(),
            Kind::Set => match Filter::of(task) {
                Some(filter) => {
                    let list = match filter.list.as_str() {
                        NO_LIST => cx.text("flows.step.chooseList").into(),
                        list => words::value(&list.into(), None, &Value::Null, cx),
                    };
                    let condition = crate::model::condition::read(&filter.when, true);
                    let chosen = condition.filter(|condition| condition.left.is_some());
                    match chosen {
                        Some(condition) => {
                            let condition = words::comparison(&condition, cx);
                            let keep = [("condition", condition.into())];
                            format!("{list} \u{b7} {}", cx.text_with("flows.step.keep", &keep))
                        }
                        None => list,
                    }
                }
                None => words::value(&task["set"], None, &Value::Null, cx),
            },
            Kind::Unknown(what) => cx
                .text_with("flows.chart.unknown", &[("kind", (*what).into())])
                .into(),
            Kind::Raise | Kind::Group(_) => String::new(),
        }
    }

    /// The first two inputs of a step, files and connections by their names.
    fn given(
        &mut self,
        action: &str,
        function: &str,
        input: &Map<String, Value>,
        cx: &mut Context<Self>,
    ) -> String {
        let schema = self.catalog.read(cx).function(function).cloned();
        let schema = schema.map(|function| function.input["properties"].clone());
        let schema = schema.unwrap_or_default();
        let mut said = vec![];
        for (key, value) in inputs::on_card(action, input) {
            if action == "office.tool.submit" {
                said.push(match value.as_str() {
                    Some(id) if !is_expression(id) => words::step(id, cx).to_string(),
                    _ => words::value(value, None, &Value::Null, cx),
                });
                continue;
            }
            let attached =
                inputs::Attached::of(action, Some(value)).filter(|_| key == "attachments");
            let (value, target) = match attached {
                Some(attached) => (Value::Array(attached.ids()), Some(inputs::Target::File)),
                None => (value.clone(), inputs::target(action, key)),
            };
            let known = schema.get(key).map(|_| format!("{action}.{key}"));
            let known = known.as_deref();
            let label = match target {
                Some(target) => cx.text(inputs::label(target, key)),
                None => words::of_input(known, "label", key, cx),
            };
            let shown = if target.is_some() {
                let items = match &value {
                    Value::Array(items) => items.clone(),
                    one => vec![one.clone()],
                };
                let mut names = vec![];
                for item in &items {
                    names.push(match item.as_str().filter(|id| !is_expression(id)) {
                        Some(id) => self
                            .file_name(id, cx)
                            .unwrap_or_else(|| cx.text("flows.drive.reference"))
                            .to_string(),
                        None => words::value(item, None, &Value::Null, cx),
                    });
                }
                names.join(", ")
            } else {
                let literal = value.as_str().filter(|text| !is_expression(text));
                match literal.and_then(|id| self.connection_name(action, key, id, cx)) {
                    Some(name) => name.into(),
                    None => words::value(&value, known, &schema[key], cx),
                }
            };
            let line = [("label", label.to_string().into()), ("value", shown.into())];
            said.push(cx.text_with("flows.panel.inputSummary", &line).into());
        }
        said.join(" \u{b7} ")
    }

    /// Whom an approval asks, how long it waits, and what it says.
    fn asks(&mut self, input: &Map<String, Value>, cx: &mut Context<Self>) -> String {
        let mut said: Vec<String> = vec![];
        match input.get("approvers") {
            Some(Value::Array(people)) if !people.is_empty() => {
                let mut names = vec![];
                for person in people {
                    names.push(match person.as_str() {
                        Some(id) if !is_expression(id) => {
                            self.person_name(id, cx).map(String::from)
                        }
                        _ => Some(words::value(person, None, &Value::Null, cx)),
                    });
                }
                let all: Option<Vec<_>> = names.into_iter().collect();
                said.push(match all.filter(|names| names.len() <= 3) {
                    Some(names) => names.join(", "),
                    None => cx
                        .text_with("flows.step.approvers", &[("count", people.len().into())])
                        .into(),
                });
                if people.len() > 1 {
                    said.push(cx.text("flows.step.firstReply").into());
                }
            }
            Some(whom @ Value::String(_)) => said.push(words::value(whom, None, &Value::Null, cx)),
            _ => said.push(cx.text("flows.step.runner").into()),
        }
        if input.get("requirePerson") == Some(&Value::Bool(true)) {
            said.push(cx.text("flows.step.inPerson").into());
        }
        let limit = match input.get("timeoutSeconds") {
            Some(Value::Number(seconds)) => words::length(&json!({ "seconds": seconds }), cx),
            Some(other) => words::value(other, None, &Value::Null, cx),
            None => String::new(),
        };
        said.push(if limit.is_empty() {
            cx.text("flows.step.defaultLimit").into()
        } else {
            cx.text_with("flows.step.limit", &[("duration", limit.into())])
                .into()
        });
        if let Some(message) = input.get("message") {
            said.push(words::value(message, None, &Value::Null, cx));
        }
        said.join(" \u{b7} ")
    }

    /// The name of an outside account, a service or a data node a step names by its id.
    fn connection_name(
        &mut self,
        action: &str,
        key: &str,
        id: &str,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        use super::outside::{is_connector, is_service};
        let named = |list: &Value, id: &str| {
            let found = list.as_array()?.iter().find(|entry| entry["id"] == id)?;
            found["name"]
                .as_str()
                .map(|name| SharedString::from(name.to_owned()))
        };
        match key {
            "connector" | "connection" if is_connector(action) => {
                let offered = self
                    .fact(ows_api::automation::ConnectorList::ID, json!({}), cx)
                    .ready()?;
                let connectors = offered["connectors"].as_array()?;
                let linked = connectors
                    .iter()
                    .find_map(|connector| named(&connector["organization"], id));
                named(&offered["connectors"], id).or(linked)
            }
            "connection" if is_service(action) => {
                let list = self
                    .fact(ows_api::automation::ConnectionList::ID, json!({}), cx)
                    .ready()?;
                named(&list, id)
            }
            "nodeId" => {
                let list = self
                    .fact(ows_api::automation::DatanodeList::ID, json!({}), cx)
                    .ready()?;
                named(&list["nodes"], id)
            }
            "connectionId" => {
                let input = json!({ "layer": "personal" });
                let list = self
                    .fact(ows_api::automation::DataconnectionList::ID, input, cx)
                    .ready()?;
                named(&list["connections"], id)
            }
            _ => None,
        }
    }

    /// A finding in the person's words, with what to do about it: the server's own words are English.
    pub(super) fn explained(&self, finding: &Value, cx: &Context<Self>) -> Finding {
        let text = |key: &str| finding[key].as_str().unwrap_or_default().to_owned();
        let (code, pointer) = (text("code"), text("pointer"));
        let own = |id: &str, detail: String| match cx.language() {
            Language::English if !detail.is_empty() => detail.into(),
            _ => cx.text(id),
        };
        let nodes = walk(&self.nodes);
        let (at, key) = pointer.split_once("/with/").unwrap_or((&pointer, ""));
        let step = nodes.iter().find(|node| node.pointer == at);
        let action = step.and_then(|step| match &step.kind {
            Kind::Call(function) => Some((function.as_str(), words::step(function, cx))),
            _ => None,
        });
        let both = |message: SharedString, fix: SharedString| (message, fix);
        let said = match (code.as_str(), action) {
            ("business_scope", _) => Some(both(
                cx.text("flows.checks.businessScope"),
                cx.text("flows.checks.restoreScope"),
            )),
            ("no_steps", _) => Some(both(
                cx.text("flows.checks.noSteps"),
                cx.text("flows.checks.addStep"),
            )),
            ("condition_incomplete", _) => Some(both(
                cx.text("flows.condition.incomplete"),
                cx.text("flows.condition.complete"),
            )),
            ("expression_invalid" | "variable_unavailable", _) => {
                let id = match code.as_str() {
                    "expression_invalid" => "flows.checks.expression",
                    _ => "flows.checks.unavailableVariable",
                };
                Some(both(
                    own(id, text("message")),
                    own("flows.checks.reselectVariable", text("fix")),
                ))
            }
            ("skills_unavailable", _) => Some(both(
                cx.text("flows.skills.unavailable"),
                cx.text("flows.skills.remove"),
            )),
            ("skill_off", _) => {
                let skill = finding["skillName"].as_str();
                let message = match (step, skill) {
                    (Some(step), Some(skill)) => cx.text_with(
                        "flows.skills.checkNamed",
                        &[
                            ("step", step.name.clone().into()),
                            ("name", skill.to_owned().into()),
                        ],
                    ),
                    _ => cx.text("flows.skills.checkMissing"),
                };
                Some(both(message, cx.text("flows.skills.reselect")))
            }
            ("acts_outside" | "cannot_undo", Some((_, name))) if key.is_empty() => {
                let id = match code.as_str() {
                    "acts_outside" => "flows.checks.external",
                    _ => "flows.checks.destructive",
                };
                Some(both(
                    cx.text_with(id, &[("action", name.to_string().into())]),
                    cx.text("flows.checks.testConfirm"),
                ))
            }
            (
                "input_missing" | "input_invalid" | "input_unknown" | "type_mismatch",
                Some((function, name)),
            ) if !key.is_empty() => Some(self.about_input(&code, function, name, key, cx)),
            _ => None,
        };
        let (message, fix) = said.unwrap_or_else(|| (text("message").into(), text("fix").into()));
        Finding {
            error: finding["severity"] == "error",
            pointer,
            message,
            fix,
        }
    }
    fn about_input(
        &self,
        code: &str,
        function: &str,
        name: SharedString,
        key: &str,
        cx: &Context<Self>,
    ) -> (SharedString, SharedString) {
        let action = words::id_of(function);
        let path = format!("{action}.{key}");
        let target = inputs::target(action, key);
        let field = match target {
            Some(target) => cx.text(inputs::label(target, key)),
            None => words::of_input(Some(&path), "label", key, cx),
        }
        .to_string();
        let one = |id: &str, field: String| cx.text_with(id, &[("field", field.into())]);
        let two = |id: &str, field: String| {
            let said = [("action", name.to_string().into()), ("field", field.into())];
            cx.text_with(id, &said)
        };
        match code {
            "input_unknown" => (
                two("flows.checks.unknownInput", key.to_owned()),
                one("flows.checks.removeInput", key.to_owned()),
            ),
            "type_mismatch" => (
                one("flows.checks.inputMismatch", field.clone()),
                one("flows.checks.changeVariable", field),
            ),
            "input_invalid" => {
                let schema = self.catalog.read(cx).function(function);
                let choices =
                    schema.and_then(|function| words::choices(&function.input["properties"][key]));
                let fix = match choices.filter(|choices| choices.len() <= 10) {
                    Some(choices) => {
                        let names = choices
                            .iter()
                            .map(|choice| words::option(Some(&path), choice, cx).to_string());
                        let names = names.collect::<Vec<_>>().join(" \u{b7} ");
                        let said = [("field", field.clone().into()), ("choices", names.into())];
                        cx.text_with("flows.checks.choiceInput", &said)
                    }
                    None => one("flows.checks.changeInput", field.clone()),
                };
                (one("flows.checks.invalidInput", field), fix)
            }
            _ => {
                let fix = match target {
                    Some(_) => cx.text("flows.drive.fix"),
                    None => one("flows.checks.fillInput", field.clone()),
                };
                (two("flows.checks.missingInput", field), fix)
            }
        }
    }
}

fn plain(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}
fn shortened(line: String) -> String {
    match line.char_indices().nth(120) {
        Some((end, _)) => line[..end].to_owned(),
        None => line.replace('\n', " "),
    }
}

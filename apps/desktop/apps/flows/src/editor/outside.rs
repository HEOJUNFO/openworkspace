//! Accounts and data outside the workspace: which one a step uses, what it does there, and whether it can be reached.
//! A step names a connection and never an address or a key.

use super::{
    Editor, Fact,
    call::Action,
    fields::{Field, hint, labeled, link, wrong},
};
use crate::{connections::data, model::expression::is_expression};
use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use ows_ui::{
    Calls, Named, Paints, Words, open,
    parts::{chip, column, row},
};
use serde_json::{Value, json};
use std::rc::Rc;

/// A query written in the step itself.
pub const QUERY: &str = "automation.datasync.adhoc";
const READ: &str = "automation.datanode.read";
const WRITE: &str = "automation.datanode.write";
const SYNC: &str = "automation.datasync.sync";
const CONNECTORS: &str = "automation.connector.list";
const OPERATIONS: &str = "automation.connection.operations";
const PERSONAL: &str = "automation.dataconnection.list";
const NODES: &str = "automation.datanode.list";

/// An operation of a connector the person signed in to.
pub fn is_connector(action: &str) -> bool {
    matches!(
        action,
        "automation.connection.read" | "automation.connection.write"
    )
}
/// A service the organization connected for its flows.
pub fn is_service(action: &str) -> bool {
    matches!(
        action,
        "automation.connection.call" | "automation.connection.wait"
    )
}
pub fn is_data(action: &str) -> bool {
    matches!(action, READ | WRITE | SYNC)
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}
fn list(fact: &Option<Rc<Value>>, key: &str) -> Vec<Value> {
    let Some(known) = fact else {
        return vec![];
    };
    let list = if key.is_empty() { known } else { &known[key] };
    list.as_array().cloned().unwrap_or_default()
}

fn badge(text: SharedString, cx: &Context<Editor>) -> Div {
    let paint = cx.paint();
    chip(text, paint.surface_container_high, paint.on_surface_variant)
}

/// How a connection is tried, and what is said of it.
#[derive(Clone, Copy)]
enum Trial {
    /// The service is asked.
    Service,
    /// Whether it is still the person's to use; nothing is asked of the service.
    Access,
    /// The data is read once.
    Read,
}
impl Trial {
    fn words(self) -> [&'static str; 3] {
        match self {
            Self::Service => ["flows.hub.test", "flows.hub.success", "flows.hub.failed"],
            Self::Access => [
                "flows.hub.checkAccess",
                "flows.hub.allowed",
                "flows.hub.denied",
            ],
            Self::Read => [
                "flows.hub.testRead",
                "flows.hub.readOK",
                "flows.hub.readFailed",
            ],
        }
    }
}

impl Editor {
    /// A button that tries a connection. `holds` reads the answer.
    fn trial(
        &mut self,
        trial: Trial,
        id: &'static str,
        input: Value,
        holds: impl Fn(&Value) -> bool + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let [ask, good, bad] = trial.words();
        let key = format!("trial {id} {input}");
        let state = self.manual.get(&key).cloned().unwrap_or_default();
        let busy = state == "busy";
        let label = cx.text(if busy {
            "flows.connections.testing"
        } else {
            ask
        });
        let holds = Rc::new(holds);
        let button = link("try-connection", "check_circle", label).on_click(cx.listener({
            let key = key.clone();
            move |this, _, _, cx| {
                if this.manual.get(&key).is_some_and(|state| state == "busy") {
                    return;
                }
                this.manual.insert(key.clone(), "busy".to_owned());
                let (input, key, holds) = (input.clone(), key.clone(), holds.clone());
                cx.work(
                    move |api| api.call_value(id, &input),
                    move |this, answer, cx| {
                        let good = answer.is_ok_and(|answer| holds(&answer));
                        let state = if good { "good" } else { "bad" };
                        this.manual.insert(key.clone(), state.to_owned());
                        cx.notify();
                    },
                );
                cx.notify();
            }
        }));
        row()
            .gap(px(6.))
            .child(button.named("try-connection"))
            .children((state == "good").then(|| hint(cx.text(good), cx)))
            .children((state == "bad").then(|| wrong(cx.text(bad), cx)))
    }

    /// A step that calls a service of the organization: the connection, and one of its operations.
    pub(super) fn service(&mut self, base: &str, cx: &mut Context<Self>) -> Div {
        const USABLE: &str = "automation.connection.list";
        let known = self.fact(USABLE, json!({}), cx).ready();
        let connections = list(&known, "");
        let input = self.at(base);
        let (chosen, operation) = (text(&input, "connection"), text(&input, "operation"));
        let connection = connections.iter().find(|one| text(one, "id") == chosen);
        let choose = (String::new(), cx.text("flows.panel.choose"));
        let mut options = vec![choose.clone()];
        if !chosen.is_empty() && connection.is_none() {
            options.push((chosen.to_owned(), cx.text("flows.connectors.unavailable")));
        }
        let named = connections.iter().map(|one| {
            let name = SharedString::from(text(one, "name").to_owned());
            (text(one, "id").to_owned(), name)
        });
        options.extend(named);
        let place = base.to_owned();
        let select = self.select(
            format!("{base}/connection"),
            options,
            chosen,
            cx,
            move |this, id, _, cx| {
                let clear = ["operation", "query", "body", "headers"];
                this.exchange(&place, &clear, &[("connection", id.into())], cx);
            },
        );
        let id = chosen.to_owned();
        let trial = connection.is_some().then(|| {
            let is_there = move |answer: &Value| {
                let all = answer.as_array();
                all.is_some_and(|all| all.iter().any(|one| one["id"] == id.as_str()))
            };
            self.trial(Trial::Access, USABLE, json!({}), is_there, cx)
        });
        let approval = connection.is_some_and(|one| one["needsApproval"] == true);
        let none = known.is_some() && connections.is_empty();
        let first = labeled(
            format!("{} *", cx.text("flows.panel.connection")),
            select,
            cx,
        )
        .child(hint(cx.text("flows.panel.connectionHint"), cx))
        .children(trial)
        .children(none.then(|| hint(cx.text("flows.panel.noConnections"), cx)))
        .children(approval.then(|| hint(cx.text("flows.panel.connectionApproval"), cx)))
        .children(self.problem_at(&format!("{base}/connection"), cx));
        let mut options = vec![choose.clone()];
        let operations = connection.and_then(|one| one["operations"].as_array());
        let operations = operations.into_iter().flatten();
        let named: Vec<_> = operations
            .map(|one| {
                let (name, said) = (text(one, "name"), text(one, "description"));
                let label = match said {
                    "" => name.to_owned(),
                    said => format!("{name}: {said}"),
                };
                (name.to_owned(), SharedString::from(label))
            })
            .collect();
        if !operation.is_empty() && !named.iter().any(|(name, _)| name == operation) {
            options.push((operation.to_owned(), operation.to_owned().into()));
        }
        options.extend(named);
        let place = format!("{base}/operation");
        let at = place.clone();
        let select = self.select(at, options, operation, cx, move |this, name, _, cx| {
            this.put(&place, Some(name.into()), cx);
        });
        column().w_full().gap(px(16.)).child(first).child(
            labeled(
                format!("{} *", cx.text("flows.panel.operation")),
                select,
                cx,
            )
            .children(self.problem_at(&format!("{base}/operation"), cx)),
        )
    }

    /// A step that uses a connector: whose account, and which operation. A step without a connection uses the account
    /// of whoever runs the flow; another account is never put in its place.
    pub(super) fn connector(
        &mut self,
        action: &Rc<Action>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let base = action.base.as_str();
        let by_hand = format!("by hand {base}");
        let manual = self.manual.contains_key(&by_hand);
        let label = cx.text(if manual {
            "flows.connectors.chooseAccount"
        } else {
            "flows.connectors.manual"
        });
        let toggle = link("by-hand", "edit", label).on_click(cx.listener(move |this, _, _, cx| {
            if this.manual.remove(&by_hand).is_none() {
                this.manual.insert(by_hand.clone(), String::new());
            }
            cx.notify();
        }));
        let toggle = row().child(toggle.named("by-hand"));
        let form = column().w_full().gap(px(16.));
        if manual {
            return form
                .child(toggle)
                .child(self.inputs(action, &[], window, cx));
        }
        let reads = action.id == "automation.connection.read";
        let connectors = self.fact(CONNECTORS, json!({}), cx);
        let operations = self.fact(OPERATIONS, json!({}), cx);
        let waiting = matches!(operations, Fact::Waiting);
        let failed = matches!(operations, Fact::Failed);
        let connectors = list(&connectors.ready(), "connectors");
        let operations: Vec<Value> = list(&operations.ready(), "")
            .into_iter()
            .filter(|one| one["reads"] == reads)
            .collect();
        let input = self.at(base);
        let selected = operations.iter().find(|one| {
            one["connector"] == input["connector"]
                && match input["connection"].as_str() {
                    None => one["kind"] == "personal",
                    Some(connection) => one["connection"] == connection,
                }
        });
        // Each account once, however many operations it has.
        let mut accounts: Vec<&Value> = vec![];
        for one in &operations {
            if !accounts
                .iter()
                .any(|known| known["connection"] == one["connection"])
            {
                accounts.push(one);
            }
        }
        let name = |one: &Value| {
            let app = text(one, "connectorName").to_owned();
            let connector = connectors
                .iter()
                .find(|known| known["id"] == one["connector"]);
            let connector = connector.unwrap_or(&Value::Null);
            if one["kind"] == "organization" {
                let known = connector["organization"].as_array().into_iter().flatten();
                let mut known = known.filter(|known| known["id"] == one["connection"]);
                let name = known
                    .next()
                    .map_or(text(one, "connection"), |known| text(known, "name"));
                let words = [("app", app.into()), ("name", name.to_owned().into())];
                return cx
                    .text_with("flows.connectors.orgChoice", &words)
                    .to_string();
            }
            if connector["signIn"] == "none" {
                return app;
            }
            if one["connection"] != input["connection"] {
                let words = [("app", app.into())];
                return cx
                    .text_with("flows.connectors.runnerChoice", &words)
                    .to_string();
            }
            let account = connector["connection"]["account"].as_str();
            let personal = cx.text("flows.connectors.personal").to_string();
            format!("{app} \u{b7} {}", account.unwrap_or(&personal))
        };
        let names: Vec<_> = accounts.iter().map(|one| name(one)).collect();
        let mut options = vec![(
            String::new(),
            cx.text(if input["connector"].is_null() {
                "flows.panel.choose"
            } else {
                "flows.connectors.unavailable"
            }),
        )];
        for (one, name) in accounts.iter().zip(&names) {
            let id = text(one, "connection");
            let twice = names.iter().filter(|other| *other == name).count() > 1;
            let label = match twice {
                true => format!("{name} \u{b7} {id}"),
                false => name.clone(),
            };
            options.push((id.to_owned(), label.into()));
        }
        let current = selected.map_or("", |one| text(one, "connection"));
        let (place, all, before) = (base.to_owned(), operations.clone(), input.clone());
        let select = self.select(
            format!("{base}/connector"),
            options,
            current,
            cx,
            move |this, id, _, cx| {
                let Some(one) = all.iter().find(|one| text(one, "connection") == id) else {
                    return;
                };
                let mut next = json!({ "connector": one["connector"] });
                if one["kind"] == "organization" {
                    next["connection"] = one["connection"].clone();
                }
                // The operation stays where the other account offers it as well.
                let same = one["connector"] == before["connector"]
                    && all.iter().any(|other| {
                        other["connection"] == one["connection"]
                            && other["operation"] == before["operation"]
                    });
                if same {
                    next["operation"] = before["operation"].clone();
                    if let Some(arguments) = before.get("arguments") {
                        next["arguments"] = arguments.clone();
                    }
                }
                this.put(&place, Some(next), cx);
            },
        );
        let trial = selected.map(|one| {
            let connector = connectors
                .iter()
                .find(|known| known["id"] == one["connector"]);
            let is_server = connector.is_some_and(|known| known["kind"] == "mcp");
            if is_server {
                let input = json!({
                    "connector": one["connector"],
                    "connection": one["connection"],
                });
                let check = "automation.connector.check";
                return self.trial(Trial::Service, check, input, |_| true, cx);
            }
            let one = one.clone();
            let is_there = move |answer: &Value| {
                answer.as_array().is_some_and(|all| {
                    all.iter().any(|other| {
                        ["reads", "connector", "connection"]
                            .iter()
                            .all(|key| other[key] == one[key])
                    })
                })
            };
            self.trial(Trial::Access, OPERATIONS, json!({}), is_there, cx)
        });
        let manage = link("manage", "settings", cx.text("flows.hub.manage")).on_click(cx.listener(
            |_, _, window, cx| {
                open(crate::route("connections"), window, cx);
            },
        ));
        let none = !waiting && !failed && accounts.is_empty();
        let label = format!("{} *", cx.text("flows.connectors.accountChoice"));
        let form = form.child(
            labeled(label, select, cx)
                .child(row().child(manage.named("manage")))
                .children(trial)
                .children(waiting.then(|| hint(cx.text("flows.loading"), cx)))
                .children(failed.then(|| wrong(cx.text("flows.hub.loadFailed"), cx)))
                .children(none.then(|| hint(cx.text("flows.connectors.noMatching"), cx)))
                .children(self.problem_at(&format!("{base}/connector"), cx)),
        );
        let offered = operations
            .iter()
            .filter(|one| !current.is_empty() && one["connection"] == current);
        let offered: Vec<&Value> = offered.collect();
        let chosen = text(&input, "operation");
        let operation = offered.iter().find(|one| text(one, "operation") == chosen);
        let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
        if !chosen.is_empty() && operation.is_none() {
            options.push((chosen.to_owned(), chosen.to_owned().into()));
        }
        options.extend(offered.iter().map(|one| {
            let name = text(one, "operation");
            let title = one["title"].as_str().unwrap_or(name);
            (name.to_owned(), title.to_owned().into())
        }));
        let place = base.to_owned();
        let at = format!("{base}/operation");
        let select = self.select(at.clone(), options, chosen, cx, move |this, id, _, cx| {
            this.exchange(&place, &["arguments"], &[("operation", id.into())], cx);
        });
        let said = operation.map(|one| text(one, "description").to_owned());
        let said = said.filter(|said| !said.is_empty());
        let form = form
            .child(
                labeled(
                    format!("{} *", cx.text("flows.panel.operation")),
                    select,
                    cx,
                )
                .children(said.map(|said| hint(said, cx)))
                .children(self.problem_at(&at, cx)),
            )
            .child(toggle);
        if operation.is_none() && input.get("arguments").is_none() {
            return form;
        }
        let schema = operation.map(|one| one["input"].clone());
        let schema = schema.unwrap_or_else(|| json!({ "type": "object" }));
        let label = cx.text("flows.connectors.parameters");
        let at = format!("{base}/arguments");
        let object = self.object(&at, None, &schema, true, window, cx);
        form.child(labeled(label, object, cx).children(self.problem_at(&at, cx)))
    }

    /// The person's own data connections that a step can use.
    fn sources(
        &mut self,
        sql_only: bool,
        write: bool,
        cx: &mut Context<Self>,
    ) -> (Vec<Value>, bool) {
        const POLICY: &str = "automation.dataconnection.personal.policy";
        let policy = self.fact(POLICY, json!({}), cx).ready();
        let policy = policy.as_deref().unwrap_or(&Value::Null).clone();
        let asks = policy["outboundWritePolicy"] == "ask_first";
        let known = self
            .fact(PERSONAL, json!({ "layer": "personal" }), cx)
            .ready();
        let allowed = policy["allowed"] == true;
        let mut sources = list(&known, "connections");
        sources.retain(|one| {
            let http = one["kind"] == "http";
            allowed
                && one["enabled"] == true
                && !(sql_only && http)
                && (!write || asks && (http || one["accessMode"] == "read_write"))
        });
        (sources, allowed && (!write || asks))
    }

    fn data_label(one: &Value, cx: &Context<Self>) -> SharedString {
        let kind = cx.text(&format!("flows.datasync.kind.{}", text(one, "kind")));
        format!("{} \u{b7} {kind}", text(one, "name")).into()
    }

    /// Asks for a new connection of the person's own, and uses it.
    fn add_source(
        sql_only: bool,
        write: bool,
        chosen: impl Fn(&mut Self, Value, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Div {
        let chosen = Rc::new(chosen);
        let button = link("add-source", "add", cx.text("flows.datasync.personal.add"));
        let button = button.on_click(cx.listener(move |_, _, window, cx| {
            let (editor, chosen) = (cx.entity().downgrade(), chosen.clone());
            let made = move |id: String, _: &mut Window, cx: &mut gpui::App| {
                let chosen = chosen.clone();
                editor
                    .update(cx, |this, cx| {
                        this.forget(PERSONAL);
                        // The step needs the kind of the new connection, which its list says.
                        cx.work(
                            |api| api.call_value(PERSONAL, &json!({ "layer": "personal" })),
                            move |this, answer, cx| {
                                let known = answer.ok().map(Rc::new);
                                let found = list(&known, "connections");
                                let found = found.into_iter().find(|one| text(one, "id") == id);
                                if let Some(found) = found {
                                    chosen(this, found, cx);
                                }
                            },
                        );
                    })
                    .ok();
            };
            data::add(write, sql_only, made, window, cx);
        }));
        row().child(button.named("add-source"))
    }

    fn try_source(&mut self, one: &Value, cx: &mut Context<Self>) -> Div {
        let input = json!({ "id": one["id"] });
        let test = "automation.dataconnection.test";
        self.trial(
            Trial::Service,
            test,
            input,
            |answer| answer["ok"] == true,
            cx,
        )
    }

    /// The database a query written in the step goes to.
    pub(super) fn database(&mut self, base: &str, cx: &mut Context<Self>) -> Div {
        let (sources, may_add) = self.sources(true, false, cx);
        let nodes = self.fact(NODES, json!({}), cx);
        let failed = matches!(nodes, Fact::Failed);
        let nodes = list(&nodes.ready(), "nodes");
        let at = format!("{base}/connectionId");
        let value = self.at(&at);
        let chosen = value.as_str().unwrap_or_default();
        let mut options: Vec<(String, SharedString)> = sources
            .iter()
            .map(|one| (text(one, "id").to_owned(), Self::data_label(one, cx)))
            .collect();
        // A published node may let its connection be asked other questions too.
        for node in nodes.iter().filter(|node| node["allowAdhocSql"] == true) {
            let id = text(node, "adhocConnectionId");
            if !id.is_empty() && !options.iter().any(|(known, _)| known == id) {
                options.push((id.to_owned(), text(node, "name").to_owned().into()));
            }
        }
        let known = options.iter().any(|(id, _)| id == chosen);
        let none = cx.text(if chosen.is_empty() {
            "flows.panel.choose"
        } else {
            "flows.connectors.unavailable"
        });
        options.insert(0, (String::new(), none));
        let place = at.clone();
        let current = if known { chosen } else { "" };
        let select = self.select(at.clone(), options, current, cx, move |this, id, _, cx| {
            this.put(&place, (!id.is_empty()).then(|| id.into()), cx);
        });
        let place = at.clone();
        let add = may_add.then(|| {
            let write = move |this: &mut Self, one: Value, cx: &mut Context<Self>| {
                this.put(&place, Some(one["id"].clone()), cx);
            };
            Self::add_source(true, false, write, cx)
        });
        let trial = known.then(|| self.try_source(&json!({ "id": chosen }), cx));
        labeled(format!("{} *", cx.text("flows.hub.database")), select, cx)
            .children(add)
            .children(trial)
            .children(failed.then(|| wrong(cx.text("flows.hub.loadFailed"), cx)))
            .children(self.problem_at(&at, cx))
    }

    /// A step that reads or writes data: through a connection of the person's own, or a published node. A node shows
    /// its name, its labels and what it asks for, and never where the data is.
    pub(super) fn data(
        &mut self,
        action: &Rc<Action>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        const SOURCE: [&str; 7] = [
            "connectionId",
            "nodeId",
            "nodeVersion",
            "queryTemplate",
            "parameters",
            "http",
            "approvalRequestId",
        ];
        let base = action.base.as_str();
        let write = action.id == WRITE;
        let input = self.at(base);
        let (sources, may_add) = self.sources(false, write, cx);
        let known = self.fact(NODES, json!({}), cx);
        let failed = matches!(known, Fact::Failed);
        let known = known.ready();
        let mode = if write { "write" } else { "read" };
        let nodes: Vec<Value> = list(&known, "nodes")
            .into_iter()
            .filter(|node| node["accessMode"] == mode)
            .collect();
        let source = sources
            .iter()
            .find(|one| one["id"] == input["connectionId"])
            .cloned();
        let pick = {
            let place = base.to_owned();
            Rc::new(
                move |this: &mut Self, one: &Value, cx: &mut Context<Self>| {
                    let mut set = vec![("connectionId", one["id"].clone())];
                    if one["kind"] == "http" {
                        let method = if write { "POST" } else { "GET" };
                        set.push(("http", json!({ "method": method, "path": "/" })));
                    }
                    this.exchange(&place, &SOURCE, &set, cx);
                },
            )
        };
        let mut form = column().w_full().gap(px(16.));
        if !write || may_add || !sources.is_empty() || !input["connectionId"].is_null() {
            let none = if input["connectionId"].is_null() {
                "flows.hub.useNode"
            } else {
                "flows.connectors.unavailable"
            };
            let mut options = vec![(String::new(), cx.text(none))];
            options.extend(
                sources
                    .iter()
                    .map(|one| (text(one, "id").to_owned(), Self::data_label(one, cx))),
            );
            let current = source.as_ref().map_or("", |one| text(one, "id"));
            let (all, choose, place) = (sources.clone(), pick.clone(), base.to_owned());
            let select = self.select(
                format!("{base}/connectionId"),
                options,
                current,
                cx,
                move |this, id, _, cx| match all.iter().find(|one| text(one, "id") == id) {
                    Some(one) => choose(this, one, cx),
                    None => this.exchange(&place, &SOURCE, &[], cx),
                },
            );
            let choose = pick.clone();
            let add = may_add.then(|| {
                let used = move |this: &mut Self, one: Value, cx: &mut Context<Self>| {
                    choose(this, &one, cx);
                };
                Self::add_source(false, write, used, cx)
            });
            let trial = source.as_ref().map(|one| self.try_source(one, cx));
            form = form.child(
                labeled(cx.text("flows.hub.personal"), select, cx)
                    .children(add)
                    .children(trial)
                    .children(self.problem_at(&format!("{base}/connectionId"), cx)),
            );
        }
        form = form.children(failed.then(|| wrong(cx.text("flows.hub.loadFailed"), cx)));
        if let Some(source) = &source {
            let personal = self.own_query(base, source["kind"] == "http", write, window, cx);
            form = form.child(personal);
        } else {
            form = form.child(self.published(
                base,
                write,
                &nodes,
                known.is_some(),
                &SOURCE,
                window,
                cx,
            ));
        }
        if action.id == SYNC {
            form = form.child(self.input(action, "targetFileId", window, cx));
        }
        form
    }

    /// What is asked of a connection of the person's own: a request, or a query.
    fn own_query(
        &mut self,
        base: &str,
        http: bool,
        write: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let words = json!({ "type": "string" });
        let mut form = column().w_full().gap(px(16.));
        if http {
            let request = format!("{base}/http");
            if write {
                let at = format!("{request}/method");
                let value = self.at(&at);
                let methods = ["POST", "PUT", "PATCH", "DELETE"];
                let options = methods.map(|name| (name.to_owned(), name.into())).to_vec();
                let current = value.as_str().unwrap_or("POST");
                let place = at.clone();
                let select = self.select(at, options, current, cx, move |this, name, _, cx| {
                    this.put(&place, Some(name.into()), cx);
                });
                form = form.child(labeled(cx.text("flows.datasync.httpMethod"), select, cx));
            }
            let mut fields = vec![
                ("path", "flows.datasync.httpPath", false),
                ("rowsPath", "flows.hub.rowsPath", false),
                ("queryParams", "flows.hub.queryParams", true),
            ];
            if write {
                fields.push(("bodyTemplate", "flows.hub.body", true));
            }
            for (key, label, is_json) in fields {
                let at = format!("{request}/{key}");
                let control = match is_json {
                    true => self.json(&at, &Value::Null, window, cx),
                    false => self.words(&at, &words, None, window, cx),
                };
                let field = labeled(cx.text(label), control, cx);
                form = form.child(field.children(self.problem_at(&at, cx)));
            }
        } else {
            let at = format!("{base}/queryTemplate");
            let example = cx.text("flows.hub.sqlExample");
            let query = self.words(&at, &words, Some(example), window, cx);
            form = form.child(
                labeled(format!("{} *", cx.text("flows.hub.sql")), query, cx)
                    .child(hint(cx.text("flows.hub.sqlParams"), cx))
                    .children(self.problem_at(&at, cx)),
            );
        }
        let open = json!({ "type": "object", "additionalProperties": true });
        let at = format!("{base}/parameters");
        let values = self.object(&at, None, &open, true, window, cx);
        form.child(labeled(cx.text("flows.hub.parameters"), values, cx))
    }

    #[allow(clippy::too_many_arguments)]
    fn published(
        &mut self,
        base: &str,
        write: bool,
        nodes: &[Value],
        is_known: bool,
        source: &'static [&'static str],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let input = self.at(base);
        let chosen = text(&input, "nodeId");
        let node = nodes.iter().find(|node| text(node, "id") == chosen);
        let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
        if !chosen.is_empty() && node.is_none() {
            options.push((chosen.to_owned(), cx.text("flows.connectors.unavailable")));
        }
        options.extend(nodes.iter().map(|node| {
            let label = format!("{} (v{})", text(node, "name"), node["currentVersion"]);
            (text(node, "id").to_owned(), label.into())
        }));
        let (place, all) = (base.to_owned(), nodes.to_vec());
        let at = format!("{base}/nodeId");
        let select = self.select(at.clone(), options, chosen, cx, move |this, id, _, cx| {
            let found = all.iter().find(|node| text(node, "id") == id);
            let set = found.map(|node| {
                vec![
                    ("nodeId", node["id"].clone()),
                    ("nodeVersion", node["currentVersion"].clone()),
                ]
            });
            this.exchange(&place, source, &set.unwrap_or_default(), cx);
        });
        let none = is_known && nodes.is_empty();
        let field = labeled(
            format!("{} *", cx.text("flows.datasync.step.node")),
            select,
            cx,
        )
        .children(none.then(|| hint(cx.text("flows.datasync.step.noNodes"), cx)))
        .children(self.problem_at(&at, cx));
        let form = column().w_full().gap(px(16.));
        let Some(node) = node else {
            return form.child(field);
        };
        // A write is never tried for real, nor a read whose values are known only when the flow runs.
        let values = &input["parameters"];
        let given = values.as_object().into_iter().flatten();
        let open = given
            .filter_map(|(_, value)| value.as_str())
            .any(is_expression);
        let trial = if write || open {
            let id = chosen.to_owned();
            let is_there = move |answer: &Value| {
                let nodes = answer["nodes"].as_array().into_iter().flatten();
                nodes.into_iter().any(|node| node["id"] == id.as_str())
            };
            self.trial(Trial::Access, NODES, json!({}), is_there, cx)
        } else {
            let ask = json!({
                "nodeId": chosen,
                "nodeVersion": input["nodeVersion"],
                "parameters": if values.is_object() { values.clone() } else { json!({}) },
            });
            self.trial(Trial::Read, READ, ask, |_| true, cx)
        };
        let version = match &input["nodeVersion"] {
            Value::Null => &node["currentVersion"],
            version => version,
        };
        let label = node["sensitivityLabelName"].as_str().map(|label| {
            let words = [("name", label.to_owned().into())];
            cx.text_with("flows.datasync.labelBadge", &words)
        });
        let bound = node["callerBoundFields"].as_array().into_iter().flatten();
        let bound: Vec<_> = bound.filter_map(Value::as_str).collect();
        let bound = (!bound.is_empty()).then(|| {
            let words = [("fields", bound.join(", ").into())];
            hint(cx.text_with("flows.datasync.step.callerBound", &words), cx)
        });
        let said = text(node, "description").to_owned();
        let card = column()
            .gap(px(6.))
            .p(px(12.))
            .rounded(px(10.))
            .border_1()
            .border_color(cx.paint().outline_variant)
            .child(
                row()
                    .gap(px(6.))
                    .child(div().child(text(node, "name").to_owned()))
                    .child(badge(format!("v{version}").into(), cx))
                    .children(label.map(|label| badge(label, cx))),
            )
            .children((!said.is_empty()).then(|| hint(said, cx)))
            .children(bound);
        let mut form = form.child(field.child(trial)).child(card);
        let asked = node["parameterSchema"].as_array().cloned();
        for one in asked.unwrap_or_default() {
            let name = text(&one, "name").to_owned();
            let mut schema = match text(&one, "type") {
                kind @ ("number" | "integer" | "boolean") => json!({ "type": kind }),
                _ => json!({ "type": "string" }),
            };
            let options = one["options"].as_array().filter(|all| !all.is_empty());
            if let (Some(options), "string") = (options, text(&schema, "type")) {
                schema["enum"] = options.clone().into();
            }
            if !text(&one, "description").is_empty() {
                schema["description"] = one["description"].clone();
            }
            let label = match text(&one, "label") {
                "" => name.clone(),
                label => label.to_owned(),
            };
            let at = format!("{base}/parameters/{}", crate::model::tree::escaped(&name));
            let field = Field::new(at, None, &label, &schema);
            form = form.child(self.field(field.required(one["required"] == true), window, cx));
        }
        form
    }
}

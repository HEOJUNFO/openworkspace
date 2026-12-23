//! The tree of a definition and the edits the flowchart makes. Edits put in, move and take out whole steps at the places
//! between them, so that no step can be made that nothing reaches. A step is named by its JSON Pointer.

use super::{
    condition::UNFINISHED,
    expression::{body, is_expression, written},
};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

/// The pointer of what starts the flow, which is no step.
pub const STARTER: &str = "starter";
pub const ROOT: &str = "/do";

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub pointer: String,
    pub task: Value,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub enum Kind {
    /// `office.sheet.read:1@default`.
    Call(String),
    Set,
    Raise,
    /// A choice between paths, by the name of its `switch`.
    Branch(String, Vec<Path>),
    Loop(Vec<Node>),
    Group(Vec<Node>),
    Wait,
    Listen(Option<String>),
    /// Steps, and those taken when one of them fails.
    Try(Vec<Node>, Vec<Node>),
    /// A task a program wrote that this chart has no form for.
    Unknown(&'static str),
}

#[derive(Clone, Debug)]
pub struct Path {
    pub name: String,
    /// A run records the case, whose name can differ from that of the task it goes to.
    pub case: String,
    pub label: String,
    /// The condition; the path taken otherwise has none.
    pub when: Option<String>,
    pub sequence: String,
    pub steps: Vec<Node>,
}

/// A place between steps: a sequence's pointer and the index in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Slot {
    pub sequence: String,
    pub index: usize,
}

pub fn escaped(part: &str) -> String {
    part.replace('~', "~0").replace('/', "~1")
}

pub fn pointer(sequence: &str, index: usize, name: &str) -> String {
    format!("{sequence}/{index}/{}", escaped(name))
}

/// The one field of a step's or a case's entry.
fn entry(entry: &Value) -> Option<(&String, &Value)> {
    entry.as_object()?.iter().next()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

const KINDS: [&str; 12] = [
    "call", "switch", "for", "fork", "try", "wait", "listen", "emit", "run", "set", "raise", "do",
];

fn kind(task: &Value) -> &'static str {
    KINDS
        .into_iter()
        .find(|kind| task.get(kind).is_some())
        .unwrap_or("unknown")
}

/// The paths of a choice, without their steps; nothing where the `do` is none.
fn paths(tasks: &[Value], pointer: &str) -> Option<(String, Vec<Path>)> {
    let (switch, task) = entry(tasks.first()?)?;
    let cases = task.get("switch")?.as_array()?;
    if tasks.len() < 2 || cases.len() != tasks.len() - 1 {
        return None;
    }
    let mut found = vec![];
    for (index, (step, case)) in tasks[1..].iter().zip(cases).enumerate() {
        let (name, task) = entry(step)?;
        let (case, rule) = entry(case)?;
        let last = index + 2 == tasks.len();
        let leaves = task.get("then").and_then(Value::as_str);
        let when = rule.get("when").and_then(Value::as_str);
        let fits = kind(task) == "do"
            && rule.get("then").and_then(Value::as_str) == Some(name)
            && leaves == if last { None } else { Some("exit") }
            && !(last && when.is_some());
        if !fits {
            return None;
        }
        let label = task.pointer("/metadata/label").and_then(Value::as_str);
        found.push(Path {
            name: name.clone(),
            case: case.clone(),
            label: label.unwrap_or(name).to_owned(),
            // A program may have left a comparison out: its author repairs it in place.
            when: (!last).then(|| when.unwrap_or(UNFINISHED).to_owned()),
            sequence: format!("{pointer}/do/{}/{}/do", index + 1, escaped(name)),
            steps: vec![],
        });
    }
    Some((switch.clone(), found))
}

fn sequence(tasks: &[Value], at: &str) -> Vec<Node> {
    let read = |(index, step): (usize, &Value)| {
        let (name, task) = entry(step)?;
        let pointer = pointer(at, index, name);
        let inner = |key: &str| sequence(list(task, key), &format!("{pointer}/{key}"));
        let kind = match kind(task) {
            "call" => Kind::Call(task["call"].as_str().unwrap_or_default().to_owned()),
            "set" => Kind::Set,
            "raise" => Kind::Raise,
            "for" => Kind::Loop(inner("do")),
            "wait" => Kind::Wait,
            "listen" => Kind::Listen(
                task.pointer("/listen/to/one/with/type")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            ),
            "try" => {
                let after = task.get("catch").map_or(&[][..], |catch| list(catch, "do"));
                Kind::Try(
                    inner("try"),
                    sequence(after, &format!("{pointer}/catch/do")),
                )
            }
            "do" => match paths(list(task, "do"), &pointer) {
                Some((switch, mut paths)) => {
                    for (path, step) in paths.iter_mut().zip(&list(task, "do")[1..]) {
                        let steps = entry(step).map_or(&[][..], |(_, task)| list(task, "do"));
                        path.steps = sequence(steps, &path.sequence);
                    }
                    Kind::Branch(switch, paths)
                }
                None => Kind::Group(inner("do")),
            },
            other => Kind::Unknown(other),
        };
        Some(Node {
            name: name.clone(),
            pointer,
            task: task.clone(),
            kind,
        })
    };
    tasks.iter().enumerate().filter_map(read).collect()
}

pub fn read(definition: &Value) -> Vec<Node> {
    sequence(list(definition, "do"), ROOT)
}

impl Node {
    /// The steps inside it, by the pointers of their sequences.
    pub fn inside(&self) -> Vec<(String, &[Node])> {
        let at = |key: &str| format!("{}/{key}", self.pointer);
        match &self.kind {
            Kind::Loop(steps) | Kind::Group(steps) => vec![(at("do"), steps)],
            Kind::Try(steps, after) => vec![(at("try"), steps), (at("catch/do"), after)],
            Kind::Branch(_, paths) => paths
                .iter()
                .map(|path| (path.sequence.clone(), path.steps.as_slice()))
                .collect(),
            _ => vec![],
        }
    }
    /// The pointer a run records the step by: of a choice, that of its `switch`.
    pub fn recorded(&self) -> String {
        match &self.kind {
            Kind::Branch(switch, _) => format!("{}/do/0/{}", self.pointer, escaped(switch)),
            _ => self.pointer.clone(),
        }
    }
    /// The capability a call names, without its version and catalog.
    pub fn capability(&self) -> Option<&str> {
        match &self.kind {
            Kind::Call(name) => name.split(':').next(),
            _ => None,
        }
    }
}

/// Every step, each before those inside it.
pub fn walk(nodes: &[Node]) -> Vec<&Node> {
    let mut found = vec![];
    for node in nodes {
        found.push(node);
        for (_, steps) in node.inside() {
            found.extend(walk(steps));
        }
    }
    found
}

/// Every name in use. Names are one of a kind in the whole flow, so that `$context.<name>` means one step.
pub fn names(definition: &Value) -> HashSet<String> {
    fn visit(tasks: &[Value], names: &mut HashSet<String>) {
        for (name, task) in tasks.iter().filter_map(entry) {
            names.insert(name.clone());
            visit(list(task, "do"), names);
            visit(list(task, "try"), names);
            if let Some(catch) = task.get("catch") {
                visit(list(catch, "do"), names);
            }
        }
    }
    let mut names = HashSet::new();
    visit(list(definition, "do"), &mut names);
    names
}

/// A name from `base` that is not taken: `addRow`, then `addRow2`.
pub fn unique(taken: &HashSet<String>, base: &str) -> String {
    let mut clean = String::new();
    let mut raise = false;
    for letter in base.chars() {
        if !letter.is_ascii_alphanumeric() {
            raise = true;
        } else if std::mem::take(&mut raise) {
            clean.push(letter.to_ascii_uppercase());
        } else {
            clean.push(letter);
        }
    }
    let clean = clean.trim_start_matches(|letter: char| !letter.is_ascii_alphabetic());
    let clean = if clean.is_empty() { "step" } else { clean };
    let start = clean[..1].to_ascii_lowercase() + &clean[1..];
    let mut name = start.clone();
    let mut count = 2;
    while taken.contains(&name) {
        name = format!("{start}{count}");
        count += 1;
    }
    name
}

pub fn unique_in(definition: &Value, base: &str) -> String {
    unique(&names(definition), base)
}

/// The place of a step, and its name.
fn place(pointer: &str) -> Option<(Slot, String)> {
    let (rest, name) = pointer.rsplit_once('/')?;
    let (sequence, index) = rest.rsplit_once('/')?;
    let slot = Slot {
        sequence: sequence.to_owned(),
        index: index.parse().ok()?,
    };
    Some((slot, name.replace("~1", "/").replace("~0", "~")))
}

pub fn slot(pointer: &str) -> Slot {
    place(pointer).map_or_else(
        || Slot {
            sequence: ROOT.to_owned(),
            index: 0,
        },
        |(slot, _)| slot,
    )
}

pub fn task<'a>(definition: &'a Value, pointer: &str) -> Option<&'a Value> {
    definition.pointer(pointer).filter(|task| task.is_object())
}

fn tasks<'a>(definition: &'a mut Value, sequence: &str) -> Option<&'a mut Vec<Value>> {
    definition.pointer_mut(sequence)?.as_array_mut()
}

fn step(name: &str, task: Value) -> Value {
    Value::Object(Map::from_iter([(name.to_owned(), task)]))
}

/// Puts a step in at a place and answers its pointer.
pub fn insert(definition: &mut Value, slot: &Slot, name: &str, task: Value) -> Option<String> {
    let tasks = tasks(definition, &slot.sequence)?;
    let at = slot.index.min(tasks.len());
    tasks.insert(at, step(name, task));
    Some(pointer(&slot.sequence, at, name))
}

/// Takes a step out with everything in it.
pub fn remove(definition: &mut Value, pointer: &str) -> Option<Value> {
    task(definition, pointer)?;
    let slot = slot(pointer);
    Some(tasks(definition, &slot.sequence)?.remove(slot.index))
}

/// Moves a step to another place and answers where it is then. A step does not go inside itself.
pub fn shift(definition: &mut Value, from: &str, to: &Slot) -> Option<String> {
    if to.sequence.starts_with(&format!("{from}/")) {
        return None;
    }
    tasks(definition, &to.sequence)?;
    let (source, name) = place(from)?;
    // Taking the step out moves what stands after it in its sequence one up, also in the pointers through it.
    let (mut sequence, mut index) = (to.sequence.clone(), to.index);
    let moved = remove(definition, from)?;
    if sequence == source.sequence {
        index -= usize::from(source.index < index);
    } else if let Some(rest) = sequence.strip_prefix(&format!("{}/", source.sequence)) {
        let (at, rest) = rest.split_once('/')?;
        if let Ok(at) = at.parse::<usize>()
            && at > source.index
        {
            sequence = format!("{}/{}/{rest}", source.sequence, at - 1);
        }
    }
    let tasks = tasks(definition, &sequence)?;
    let at = index.min(tasks.len());
    tasks.insert(at, moved);
    Some(pointer(&sequence, at, &name))
}

pub fn replace(definition: &mut Value, pointer: &str, task: Value) {
    if let Some(place) = definition.pointer_mut(pointer) {
        *place = task;
    }
}

/// A copy of a step beside it. Everything in the copy has a name of its own, and what it reads of itself follows.
pub fn copy(definition: &mut Value, pointer: &str) -> Option<String> {
    fn rename(task: &mut Value, taken: &mut HashSet<String>, named: &mut Vec<(String, String)>) {
        for key in ["do", "try"] {
            if let Some(tasks) = task.get_mut(key).and_then(Value::as_array_mut) {
                for step in tasks {
                    rename_step(step, taken, named);
                }
            }
        }
        if let Some(tasks) = task.pointer_mut("/catch/do").and_then(Value::as_array_mut) {
            for step in tasks {
                rename_step(step, taken, named);
            }
        }
    }
    fn rename_step(
        step: &mut Value,
        taken: &mut HashSet<String>,
        named: &mut Vec<(String, String)>,
    ) {
        let Some((name, task)) = entry(step).map(|(name, task)| (name.clone(), task.clone()))
        else {
            return;
        };
        let new = unique(taken, &name);
        taken.insert(new.clone());
        named.push((name, new.clone()));
        let mut task = task;
        rename(&mut task, taken, named);
        *step = self::step(&new, task);
    }
    fn follow(value: &mut Value, named: &[(String, String)]) {
        match value {
            Value::String(text) if is_expression(text) => {
                *text = renamed(text, named);
            }
            Value::String(_) => {}
            Value::Array(items) => items.iter_mut().for_each(|item| follow(item, named)),
            Value::Object(fields) => {
                // A choice names the tasks of its paths by plain words.
                if let Some(Value::String(then)) = fields.get_mut("then")
                    && let Some((_, new)) = named.iter().find(|(old, _)| old == then)
                {
                    *then = new.clone();
                }
                if let Some(Value::Array(cases)) = fields.get_mut("switch") {
                    for case in cases {
                        if let Some((name, rule)) =
                            entry(case).map(|(name, rule)| (name.clone(), rule.clone()))
                            && let Some((_, new)) = named.iter().find(|(old, _)| *old == name)
                        {
                            *case = step(new, rule);
                        }
                    }
                }
                fields.values_mut().for_each(|value| follow(value, named));
            }
            _ => {}
        }
    }
    let slot = slot(pointer);
    let mut step = tasks(definition, &slot.sequence)?.get(slot.index)?.clone();
    let mut taken = names(definition);
    let mut named = vec![];
    rename_step(&mut step, &mut taken, &mut named);
    follow(&mut step, &named);
    let (name, task) = entry(&step).map(|(name, task)| (name.clone(), task.clone()))?;
    let after = Slot {
        index: slot.index + 1,
        ..slot
    };
    insert(definition, &after, &name, task)
}

/// An expression with the steps it reads, and the one it hands on, by their new names.
fn renamed(text: &str, named: &[(String, String)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("$context") {
        let after = &rest[at + "$context".len()..];
        let before = [".", " + { "]
            .into_iter()
            .find(|before| after.starts_with(before))
            .unwrap_or_default();
        let after = &after[before.len()..];
        let word = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
        let (name, after) =
            after.split_at(after.find(|letter| !word(letter)).unwrap_or(after.len()));
        let new = named
            .iter()
            .find(|(old, _)| old == name && !before.is_empty());
        out.push_str(&rest[..at]);
        out.push_str("$context");
        out.push_str(before);
        out.push_str(new.map_or(name, |(_, new)| new));
        rest = after;
    }
    out + rest
}

/// What a call hands on, so that the steps after it read its output as `$context.<name>`.
pub fn export(name: &str) -> Value {
    json!({ "as": written(&format!("$context + {{ {name}: . }}")) })
}

/// A choice with two paths, the second taken otherwise.
pub fn choice(definition: &Value, yes: &str, no: &str) -> (String, Value) {
    let mut taken = names(definition);
    let mut take = |base: &str| {
        let name = unique(&taken, base);
        taken.insert(name.clone());
        name
    };
    let name = take("checkIf");
    let switch = take(&format!("{name}Condition"));
    let first = take(&format!("{name}Yes"));
    let last = take(&format!("{name}No"));
    let cases = [
        step(&first, json!({ "when": UNFINISHED, "then": first })),
        step(&last, json!({ "then": last })),
    ];
    let steps = [
        step(&switch, json!({ "switch": cases })),
        step(
            &first,
            json!({ "do": [], "then": "exit", "metadata": { "label": yes } }),
        ),
        step(&last, json!({ "do": [], "metadata": { "label": no } })),
    ];
    (name, json!({ "do": steps }))
}

fn cases<'a>(definition: &'a mut Value, block: &str) -> Option<&'a mut Vec<Value>> {
    let tasks = tasks(definition, &format!("{block}/do"))?;
    let (_, switch) = tasks.first_mut()?.as_object_mut()?.iter_mut().next()?;
    switch.get_mut("switch")?.as_array_mut()
}

/// Adds a path to a choice, before the one taken otherwise.
pub fn add_path(definition: &mut Value, block: &str, label: &str) -> Option<()> {
    let (_, base) = place(block)?;
    let name = unique_in(definition, &format!("{base}Path"));
    let cases = cases(definition, block)?;
    let last = cases.len().checked_sub(1)?;
    let case = json!({ "when": UNFINISHED, "then": name });
    cases.insert(last, step(&name, case));
    let tasks = tasks(definition, &format!("{block}/do"))?;
    let path = json!({ "do": [], "then": "exit", "metadata": { "label": label } });
    tasks.insert(tasks.len() - 1, step(&name, path));
    Some(())
}

/// Takes a path out with its steps. A choice keeps two; the last of them is the one taken otherwise.
pub fn remove_path(definition: &mut Value, block: &str, path: &str) -> Option<()> {
    let tasks = tasks(definition, &format!("{block}/do"))?;
    let index = tasks
        .iter()
        .position(|step| entry(step).is_some_and(|(name, _)| name == path))?;
    if tasks.len() <= 3 || index == 0 {
        return None;
    }
    let last = index + 1 == tasks.len();
    tasks.remove(index);
    let mut falls = None;
    if last {
        let (name, task) = tasks.last_mut()?.as_object_mut()?.iter_mut().next()?;
        task.as_object_mut()?.shift_remove("then");
        falls = Some(name.clone());
    }
    let cases = cases(definition, block)?;
    cases.remove(index - 1);
    if let Some(name) = falls {
        let case = cases.last_mut()?;
        let (key, _) = entry(case)?;
        *case = step(&key.clone(), json!({ "then": name }));
    }
    Some(())
}

pub fn set_condition(definition: &mut Value, block: &str, path: &str, when: &str) -> Option<()> {
    let cases = cases(definition, block)?;
    let kept = cases.len().checked_sub(1)?;
    for case in &mut cases[..kept] {
        let (_, rule) = case.as_object_mut()?.iter_mut().next()?;
        if rule.get("then").and_then(Value::as_str) == Some(path) {
            rule["when"] = when.into();
        }
    }
    Some(())
}

/// What a filter keeps of a list. The step is an ordinary `set` with `map` and `select`; its metadata only lets the
/// editor show it as the two again.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub list: String,
    pub when: String,
}
impl Filter {
    fn written(&self) -> String {
        written(&format!(
            "({}) | map(select({}))",
            body(&self.list),
            body(&self.when)
        ))
    }
    pub fn of(task: &Value) -> Option<Self> {
        let kept = task.pointer("/metadata/listFilter")?;
        let text = |key: &str| kept[key].as_str().filter(|text| is_expression(text));
        let filter = Self {
            list: text("list")?.to_owned(),
            when: text("when")?.to_owned(),
        };
        let set = task.get("set")?.as_object()?;
        (set.len() == 1 && set.get("items")?.as_str()? == filter.written()).then_some(filter)
    }
    pub fn write(&self, task: &mut Value) {
        task["set"] = json!({ "items": self.written() });
        if !task["metadata"].is_object() {
            task["metadata"] = json!({});
        }
        task["metadata"]["listFilter"] = json!({ "list": self.list, "when": self.when });
    }
}

/// The steps that are no capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    Choice,
    Loop,
    Filter,
    Wait,
    Listen,
    Try,
}

/// A new step of a kind, with the name it takes.
pub fn control(
    definition: &Value,
    control: Control,
    over: Option<&str>,
    paths: (&str, &str),
) -> (String, Value) {
    let named = |base: &str| unique_in(definition, base);
    let over = over.unwrap_or("${ [] }");
    match control {
        Control::Choice => choice(definition, paths.0, paths.1),
        Control::Loop => (
            named("forEach"),
            json!({ "for": { "each": "item", "in": over, "at": "index" }, "do": [] }),
        ),
        Control::Filter => {
            let name = named("filter");
            let mut task = json!({ "set": {}, "export": export(&name) });
            let filter = Filter {
                list: over.to_owned(),
                when: "${ true }".to_owned(),
            };
            filter.write(&mut task);
            (name, task)
        }
        Control::Wait => (named("wait"), json!({ "wait": "PT1H" })),
        Control::Listen => {
            let name = named("waitFor");
            let task = json!({ "listen": { "to": { "one": { "with": { "type": "" } } } }, "export": export(&name) });
            (name, task)
        }
        Control::Try => (
            named("tryThis"),
            json!({ "try": [], "catch": { "as": "error", "do": [] } }),
        ),
    }
}

/// A new step that calls a capability: `office.sheet.read` becomes `sheetRead`.
pub fn call(definition: &Value, function: &str) -> (String, Value) {
    let id = function.split(':').next().unwrap_or(function);
    let base = id.split_once('.').map_or(id, |(_, rest)| rest);
    let name = unique_in(definition, base);
    let task = json!({ "call": function, "with": {}, "export": export(&name) });
    (name, task)
}

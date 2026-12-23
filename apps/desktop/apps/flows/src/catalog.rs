//! What a flow may start on and what its steps may call: the workspace's own list, for this person. Everything that
//! names, offers or checks a step reads it here, so it is asked for once.

use crate::{
    model::{
        expression::{Part, Reference},
        schedule::{CHAT_MESSAGE, OCCURRENCE_DUE, OWN_MENTION, Start, TABLE_RECORD, event},
        tree::{Control, Kind, Node, Slot, read, walk},
        variables::{self, Variable},
    },
    words,
};
use gpui::{App, AppContext, Context, Entity, SharedString};
use ows_api::automation::{
    FunctionList, StarterList, function_list::Function, starter_list::Starter as Event,
};
use ows_ui::{CallError, Language, Words, workspace::Calls};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

pub const SEND_MESSAGE: &str = "chat.flowmessage.send";
pub const ASK: &str = "automation.decision.ask";
pub const WAIT_UNTIL: &str = "automation.time.until";
pub const ADD_RECORD: &str = "office.range.append";
pub const FIND_RECORDS: &str = "automation.table.find";
pub const AGENT_STEP: &str = "copilot.agent.step";
pub const MAIL_ARRIVED: &str = "mail.message.arrived";

pub fn is_sheet_range(event: &str) -> bool {
    matches!(
        event,
        "office.sheet.range.edited" | "office.sheet.range.changed"
    )
}
pub fn is_folder_item(event: &str) -> bool {
    matches!(
        event,
        "files.folder.item.added" | "files.folder.item.edited"
    )
}
pub fn is_reaction(event: &str) -> bool {
    matches!(event, "chat.reaction.added" | "chat.reaction.removed")
}

/// What a step is for, by which the library is filtered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    Event,
    Query,
    Action,
    Ai,
    Logic,
    Data,
    Human,
    Wait,
}
impl Sort {
    pub const ALL: [Self; 8] = [
        Self::Event,
        Self::Query,
        Self::Action,
        Self::Ai,
        Self::Logic,
        Self::Data,
        Self::Human,
        Self::Wait,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Event => "flows.catalog.event",
            Self::Query => "flows.catalog.query",
            Self::Action => "flows.catalog.action",
            Self::Ai => "flows.ai.group",
            Self::Logic => "flows.add.logic",
            Self::Data => "flows.catalog.data",
            Self::Human => "flows.catalog.human",
            Self::Wait => "flows.catalog.wait",
        }
    }
    fn of_call(id: &str, effect: &str) -> Self {
        if id.starts_with("automation.ai.") || id == AGENT_STEP {
            Self::Ai
        } else if id == ASK {
            Self::Human
        } else if id == WAIT_UNTIL || id == "automation.connection.wait" {
            Self::Wait
        } else if effect == "none" {
            Self::Query
        } else {
            Self::Action
        }
    }
}

const CONTROLS: [(Control, &str, Sort, &str, &str, &str); 6] = [
    (
        Control::Choice,
        "checkIf",
        Sort::Logic,
        "flows.step.checkIf",
        "flows.add.checkIfLine",
        "flows.search.condition",
    ),
    (
        Control::Loop,
        "loop",
        Sort::Logic,
        "flows.step.forEach",
        "flows.add.loopLine",
        "flows.search.loop",
    ),
    (
        Control::Filter,
        "filter",
        Sort::Data,
        "flows.step.filter",
        "flows.add.filterLine",
        "flows.search.filter",
    ),
    (
        Control::Wait,
        "wait",
        Sort::Wait,
        "flows.step.wait",
        "flows.add.waitLine",
        "flows.search.wait",
    ),
    (
        Control::Listen,
        "listen",
        Sort::Wait,
        "flows.step.listen",
        "flows.add.listenLine",
        "flows.search.listen",
    ),
    (
        Control::Try,
        "try",
        Sort::Logic,
        "flows.step.try",
        "flows.add.tryLine",
        "flows.search.onFailure",
    ),
];

/// Other words a person may look for a step by, `words|other words`.
fn also(id: &str) -> Option<&'static str> {
    Some(match id {
        ASK => "flows.search.approval",
        WAIT_UNTIL => "flows.search.waitUntil",
        SEND_MESSAGE => "flows.catalog.sendChat",
        CHAT_MESSAGE => "flows.catalog.receiveChat",
        ADD_RECORD => "flows.search.appendRow",
        FIND_RECORDS => "flows.search.findRows",
        TABLE_RECORD => "flows.search.rowAdded",
        OCCURRENCE_DUE => "flows.search.meetingDue",
        "files.folder.item.added" => "flows.search.folderItemAdded",
        "translation.document.create" => "flows.search.translateDocument",
        "translation.message.translate" => "flows.search.translateMessage",
        "automation.ai.ask" => "flows.search.ask",
        "automation.ai.extract" => "flows.search.extract",
        "automation.ai.summarize" => "flows.search.summarize",
        "automation.ai.classify" => "flows.search.classify",
        "automation.ai.write" => "flows.search.write",
        "automation.ai.decide" => "flows.search.decide",
        "automation.ai.document" => "flows.search.writeDocument",
        "automation.ai.research" => "flows.search.research",
        AGENT_STEP => "flows.search.askAgent",
        "mail.message.send" => "flows.catalog.sendMail",
        MAIL_ARRIVED => "flows.catalog.receiveMail",
        "calendar.event.create" => "flows.search.scheduleMeeting",
        "files.file.created" => "flows.search.fileCreated",
        "drive.folder.create" => "flows.search.createFolder",
        "office.document.create" => "flows.search.createFile",
        "todos.item.create" => "flows.search.createTask",
        _ => {
            return CONTROLS
                .iter()
                .find(|control| control.1 == id)
                .map(|control| control.5);
        }
    })
}
/// In the person's language and in English, which many type anyway.
fn aliases(id: &str, cx: &App) -> Vec<String> {
    let Some(words) = also(id) else {
        return vec![];
    };
    let (own, english) = (cx.text(words), Language::English.text(words));
    let both = if own == english {
        own.to_string()
    } else {
        format!("{own}|{english}")
    };
    both.to_lowercase()
        .split('|')
        .map(|word| word.trim().to_owned())
        .filter(|word| !word.is_empty())
        .collect()
}

const COMMON: [&str; 8] = [
    "mail.message.send",
    MAIL_ARRIVED,
    SEND_MESSAGE,
    CHAT_MESSAGE,
    "files.file.created",
    OCCURRENCE_DUE,
    "office.document.create",
    "calendar.event.create",
];

/// The apps' groups, by the ids of their modules, so that they are the same in every language.
pub fn group(module: &str) -> &'static str {
    match module {
        "mail" | "outbound" | "chat" | "calendar" | "contacts" | "notifications" => {
            "flows.groups.communication"
        }
        "drive" | "files" | "office" | "exchange" | "sites" | "forms" | "nextcloud" | "media" => {
            "flows.groups.files"
        }
        "meet" | "rtc" | "minutes" | "recording" | "transcription" | "translation" => {
            "flows.groups.meetings"
        }
        "automation" | "projects" | "approvals" | "decisions" | "todos" | "workbench" => {
            "flows.groups.work"
        }
        "copilot" | "knowledge" | "models" | "agent" | "agents" | "skills" => "flows.groups.ai",
        "workspace" | "organization" | "identity" | "admin" | "authorization" | "region"
        | "localization" | "security" => "flows.groups.workspace",
        _ => "flows.groups.other",
    }
}

#[derive(Clone)]
pub enum Choice {
    /// A block of the flow itself, and the list a suggestion found for it.
    Control(Control, Option<String>),
    Call(Rc<Function>),
    Event(Rc<Event>),
}
/// One thing that can be chosen, with the words it is found by.
#[derive(Clone)]
pub struct Entry {
    pub id: String,
    pub choice: Choice,
    pub sort: Sort,
    pub module: String,
    pub app: SharedString,
    pub group: SharedString,
    pub label: SharedString,
    pub hint: SharedString,
    pub common: bool,
    names: Vec<String>,
    terms: String,
}
impl Entry {
    pub fn is_ready(&self) -> bool {
        match &self.choice {
            Choice::Call(function) => function.availability.state == "ready",
            _ => true,
        }
    }
    pub fn icon(&self) -> &'static str {
        match &self.choice {
            Choice::Control(control, _) => match control {
                Control::Choice => "call_split",
                Control::Loop => "repeat",
                Control::Filter => "filter_list",
                Control::Wait => "schedule",
                Control::Listen => "notifications",
                Control::Try => "shield",
            },
            _ => words::icon(&self.id),
        }
    }
    /// How near it is to what is looked for, from 0; none where it is not it.
    pub fn rank(&self, query: &str) -> Option<usize> {
        if query.is_empty() {
            return Some(0);
        }
        let named = |fits: &dyn Fn(&str) -> bool| self.names.iter().any(|name| fits(name));
        if named(&|name| name == query) {
            Some(1)
        } else if named(&|name| name.starts_with(query)) {
            Some(2)
        } else if named(&|name| name.contains(query)) {
            Some(3)
        } else if self.app.to_lowercase() == query {
            Some(4)
        } else if self.terms.contains(query) {
            Some(5)
        } else {
            query
                .split_whitespace()
                .all(|word| self.terms.contains(word))
                .then_some(6)
        }
    }
}

#[derive(Default)]
pub struct Catalog {
    functions: Option<Vec<Rc<Function>>>,
    events: Option<Vec<Rc<Event>>>,
    named: HashMap<String, usize>,
    pub entries: Rc<Vec<Entry>>,
    language: Option<Language>,
    pub problem: Option<CallError>,
    /// The steps the person chose lately, and those they marked.
    recent: Vec<String>,
    favorites: Vec<String>,
}

fn shortcuts(list: &str, cx: &App) -> String {
    let me = &ows_ui::Workspace::of(cx).me;
    format!("flows {list} {}", me.user.id)
}

impl Catalog {
    pub fn open(cx: &mut App) -> Entity<Self> {
        words::learn_names();
        let (recent, favorites) = (shortcuts("recent", cx), shortcuts("favorites", cx));
        let store = &ows_ui::Workspace::of(cx).store;
        let kept = |name: &str| store.choice::<Vec<String>>(name).unwrap_or_default();
        let (recent, favorites) = (kept(&recent), kept(&favorites));
        cx.new(|cx| {
            let mut this = Self {
                recent,
                favorites,
                ..Self::default()
            };
            this.read(cx);
            this
        })
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        self.problem = None;
        cx.call::<FunctionList>(Default::default(), |this, answer, cx| match answer {
            Ok(functions) => {
                this.functions = Some(functions.into_iter().map(Rc::new).collect());
                this.arrange(cx);
            }
            Err(error) => {
                this.problem = Some(error);
                cx.notify();
            }
        });
        cx.call::<StarterList>(Default::default(), |this, answer, cx| match answer {
            Ok(events) => {
                this.events = Some(events.into_iter().map(Rc::new).collect());
                this.arrange(cx);
            }
            Err(error) => {
                this.problem = Some(error);
                cx.notify();
            }
        });
    }
    /// Whether both lists are here.
    pub fn is_ready(&self) -> bool {
        self.functions.is_some() && self.events.is_some()
    }

    fn arrange(&mut self, cx: &mut Context<Self>) {
        let functions = self.functions.iter().flatten().enumerate();
        self.named = functions
            .map(|(at, function)| (function.name.clone(), at))
            .collect();
        self.entries = Rc::new(self.build(cx));
        self.language = Some(cx.language());
        cx.notify();
    }
    /// Names everything again where the person changed the language meanwhile.
    pub fn in_language(&mut self, cx: &mut Context<Self>) {
        if self
            .language
            .is_some_and(|language| language != cx.language())
        {
            self.arrange(cx);
        }
    }

    fn build(&self, cx: &App) -> Vec<Entry> {
        let logic = cx.text(Sort::Logic.label());
        let entry = |choice,
                     id: &str,
                     sort: Sort,
                     module: &str,
                     group: Option<SharedString>,
                     label: SharedString,
                     hint: SharedString,
                     more: &str| {
            let app = if module.is_empty() {
                SharedString::default()
            } else {
                words::module(module, cx)
            };
            let mut names = vec![label.to_lowercase(), id.to_lowercase()];
            names.extend(aliases(id, cx));
            let group = group.unwrap_or_else(|| app.clone());
            let kind = cx.text(sort.label());
            let terms = format!("{} {app} {kind} {hint} {more}", names.join(" ")).to_lowercase();
            Entry {
                id: id.to_owned(),
                common: group == logic || sort == Sort::Ai || COMMON.contains(&id),
                choice,
                sort,
                module: module.to_owned(),
                app,
                group,
                label,
                hint,
                names,
                terms,
            }
        };
        let mut entries: Vec<Entry> = CONTROLS
            .iter()
            .map(|(control, id, sort, label, hint, _)| {
                let choice = Choice::Control(*control, None);
                entry(
                    choice,
                    id,
                    *sort,
                    "",
                    Some(logic.clone()),
                    cx.text(label),
                    cx.text(hint),
                    "",
                )
            })
            .collect();
        for function in self.functions.iter().flatten() {
            let id = function.id.as_str();
            let sort = Sort::of_call(id, &function.effect);
            if id.starts_with("automation.ai.") && function.availability.state == "not_enabled" {
                continue;
            }
            let (group, hint) = match id {
                ASK => (Some(logic.clone()), cx.text("flows.add.askLine")),
                WAIT_UNTIL => (Some(logic.clone()), cx.text("flows.add.waitUntilLine")),
                _ => (
                    (sort == Sort::Ai).then(|| cx.text(Sort::Ai.label())),
                    words::hint(id, &function.description, &function.effect, cx),
                ),
            };
            let own = words::description(id, &function.description, cx);
            let more = format!("{} {own}", function.description);
            let module = id.split('.').next().unwrap_or_default();
            let choice = Choice::Call(function.clone());
            entries.push(entry(
                choice,
                id,
                sort,
                module,
                group,
                words::step(id, cx),
                hint,
                &more,
            ));
        }
        for event in self.events.iter().flatten() {
            let label = words::of_event(&event.r#type, Some(&event.description), cx);
            let hint = cx.text(Sort::Event.label());
            let choice = Choice::Event(event.clone());
            entries.push(entry(
                choice,
                &event.r#type,
                Sort::Event,
                &event.module,
                None,
                label,
                hint,
                &event.description,
            ));
        }
        entries
    }

    pub fn function(&self, name: &str) -> Option<&Rc<Function>> {
        self.functions.as_ref()?.get(*self.named.get(name)?)
    }
    pub fn event(&self, kind: &str) -> Option<&Rc<Event>> {
        let events = self.events.as_ref()?;
        events.iter().find(|event| event.r#type == kind)
    }
    /// The event that starts a flow, where the workspace knows it.
    pub fn starts(&self, definition: &Value) -> Option<&Rc<Event>> {
        self.event(event(definition)?)
    }
    pub fn effect(&self, id: &str) -> Option<&str> {
        let functions = self.functions.as_ref()?;
        let known = functions.iter().find(|function| function.id == id);
        known.map(|function| function.effect.as_str())
    }

    pub fn recent(&self) -> &[String] {
        &self.recent
    }
    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|one| one == id)
    }
    pub fn used(&mut self, id: &str, cx: &mut Context<Self>) {
        self.recent.retain(|one| one != id);
        self.recent.insert(0, id.to_owned());
        self.recent.truncate(20);
        let name = shortcuts("recent", cx);
        ows_ui::Workspace::of(cx).store.choose(&name, &self.recent);
        cx.notify();
    }
    pub fn mark(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.is_favorite(id) {
            self.favorites.retain(|one| one != id);
        } else {
            self.favorites.push(id.to_owned());
        }
        let name = shortcuts("favorites", cx);
        ows_ui::Workspace::of(cx)
            .store
            .choose(&name, &self.favorites);
        cx.notify();
    }

    /// What a step at a place may read: what started the flow, and what the steps before it found.
    pub fn variables(&self, definition: &Value, slot: &Slot) -> Vec<Variable> {
        let event = self.starts(definition).map(|event| &event.data);
        variables::at(
            definition,
            slot,
            &|name| self.function(name).map(|function| function.output.clone()),
            event,
        )
    }

    /// The steps that fit best at a place, each with why: by the nearest result, then by what started the flow.
    pub fn suggested(&self, definition: &Value, slot: &Slot, cx: &App) -> Vec<Suggested> {
        let mut found: Vec<Suggested> = vec![];
        let starter = event(definition).unwrap_or_default();
        let on_event = definition.pointer("/schedule/on").is_some();
        let mut suggest = |id: &str, reason: &str, source: Option<&Reference>| {
            if found.iter().any(|one| one.id == id) {
                return;
            }
            let list = matches!(id, "loop" | "filter").then_some(source).flatten();
            found.push(Suggested {
                id: id.to_owned(),
                reason: match source {
                    Some(source) => {
                        cx.text_with(reason, &[("source", words::chip(source, cx).into())])
                    }
                    None => cx.text(reason),
                },
                list: list.map(Reference::written),
            });
        };
        for variable in self.variables(definition, slot).iter().rev() {
            let (schema, source) = (&variable.schema, &variable.reference);
            // An event carries who did it and where besides what it is about; its purpose is looked at below.
            if source.variable == "workflow" && on_event {
                continue;
            }
            let types = variables::types(schema);
            let last = source.path.last();
            if types.contains(&"array") && schema["maxItems"] != 0 {
                suggest("loop", "flows.suggest.loop", Some(source));
                suggest("filter", "flows.suggest.filter", Some(source));
            } else if types.contains(&"boolean") || schema["enum"].is_array() {
                suggest("checkIf", "flows.suggest.condition", Some(source));
            } else if types.contains(&"string")
                && ["text", "body", "content"]
                    .iter()
                    .any(|name| last == Some(&Part::from(*name)))
            {
                suggest(
                    "automation.ai.extract",
                    "flows.suggest.extract",
                    Some(source),
                );
                suggest(ASK, "flows.suggest.review", Some(source));
            }
        }
        let by_starter: &[(&str, &str)] = match starter {
            CHAT_MESSAGE | OWN_MENTION | "identity.platform.mention.received" | MAIL_ARRIVED => &[
                ("automation.ai.summarize", "flows.suggest.summary"),
                ("automation.ai.extract", "flows.suggest.fields"),
                ("checkIf", "flows.suggest.route"),
                (ADD_RECORD, "flows.suggest.log"),
            ],
            OCCURRENCE_DUE => &[
                (SEND_MESSAGE, "flows.suggest.reminder"),
                ("checkIf", "flows.suggest.meeting"),
            ],
            kind if kind == TABLE_RECORD || is_sheet_range(kind) => &[
                ("checkIf", "flows.suggest.record"),
                (ASK, "flows.suggest.reviewRecord"),
                (SEND_MESSAGE, "flows.suggest.notifyRecord"),
            ],
            kind if matches!(kind, "files.file.created" | "files.file.saved")
                || is_folder_item(kind) =>
            {
                &[
                    (ASK, "flows.suggest.reviewFile"),
                    (SEND_MESSAGE, "flows.suggest.notifyFile"),
                    ("checkIf", "flows.suggest.file"),
                ]
            }
            _ => match Start::of(definition) {
                Start::Timed => &[(FIND_RECORDS, "flows.suggest.schedule")],
                Start::Webhook => &[("checkIf", "flows.suggest.event")],
                _ if !starter.is_empty() => &[("checkIf", "flows.suggest.event")],
                _ => &[],
            },
        };
        for (id, reason) in by_starter {
            suggest(id, reason, None);
        }
        found
    }
}

#[derive(Clone, Debug)]
pub struct Suggested {
    pub id: String,
    pub reason: SharedString,
    pub list: Option<String>,
}

/// What a flow is made of, for the filters of the list and its search.
pub struct Made {
    pub start: Start,
    /// The apps it works with, by their names.
    pub apps: HashSet<SharedString>,
    pub sorts: HashSet<Sort>,
    pub calls: HashSet<String>,
    terms: String,
}
impl Made {
    pub fn of(definition: &Value, catalog: &Catalog, cx: &App) -> Self {
        let start = Start::of(definition);
        let mut this = Self {
            start,
            apps: HashSet::new(),
            sorts: HashSet::new(),
            calls: HashSet::new(),
            terms: cx.text(start.label()).to_string(),
        };
        let mut also = |words: &str| {
            this.terms.push(' ');
            this.terms.push_str(words);
        };
        let mut include = |id: &str| {
            let app = words::module(id, cx);
            also(id);
            also(&app);
            also(&aliases(id, cx).join(" "));
            this.apps.insert(app);
        };
        if let Some(kind) = event(definition).filter(|kind| !kind.is_empty()) {
            include(kind);
        }
        let nodes = read(definition);
        for node in walk(&nodes) {
            if let Some(id) = node.capability() {
                include(id);
            }
            if let Kind::Listen(Some(kind)) = &node.kind {
                include(kind);
            }
        }
        for node in walk(&nodes) {
            this.sorts.insert(Self::sort(node, catalog));
            this.terms.push(' ');
            this.terms.push_str(&words::node_title(node, cx));
            this.calls.extend(node.capability().map(str::to_owned));
        }
        this.terms = this.terms.to_lowercase();
        this
    }
    fn sort(node: &Node, catalog: &Catalog) -> Sort {
        match &node.kind {
            Kind::Call(name) => {
                let id = words::id_of(name);
                Sort::of_call(id, catalog.effect(id).unwrap_or("write"))
            }
            Kind::Wait | Kind::Listen(_) => Sort::Wait,
            Kind::Set => Sort::Data,
            _ => Sort::Logic,
        }
    }
    pub fn has(&self, name: &str, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        let name = name.to_lowercase();
        query
            .split_whitespace()
            .all(|word| name.contains(word) || self.terms.contains(word))
    }
}

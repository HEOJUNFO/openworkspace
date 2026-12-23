//! Knowledge: what may be indexed, how it is searched, the organization's own terms and what they stand for, and the
//! facts on which two sources disagree.

mod conflicts;
mod indexing;
mod mappings;
mod review;
mod search;
mod terms;

use crate::{common::*, module::find_asked};
use conflicts::Conflicts;
use indexing::Place;
use ows_api::{
    admin::{
        IndexingGet, IndexingGetInput, IndexingGetOutput as State, IndexingModules,
        IndexingModulesInput, indexing_modules::Indexing, setting_list::ModuleDisplay,
    },
    automation::{
        ConnectionList, ConnectionListInput, ConnectionOperations, ConnectionOperationsInput,
    },
    knowledge::{
        OntologyDescribe, OntologyDescribeInput, OntologyDescribeOutput as Catalog,
        OntologySettings, OntologySettingsInput, OntologySettingsOutput as Mappings,
        OntologySuggestions, OntologySuggestionsInput, OntologySuggestionsOutput as Suggestions,
        SearchbackendStatus, SearchbackendStatusInput, SearchbackendStatusOutput as Backend,
    },
};
use terms::Term;

type Page = Board<Knowledge>;

/// The settings that a tab shows beside what they are about.
const ELSEWHERE: &[&str] = &[
    "knowledge.ocrEnabled",
    "knowledge.ocrMode",
    "knowledge.ocrLocalTier",
    "knowledge.ocrUrl",
    "knowledge.ocrRegion",
    "knowledge.ocrCredential",
];
const SUGGESTS: &str = "knowledge.suggestOntologyTypes";

pub struct Knowledge {
    settings: Entity<Settings>,
    reads: search::Reads,
    terms: Entity<Records<Term>>,
    conflicts: Conflicts,
    /// Where the next suggested topics begin.
    after: Option<String>,
}
/// What its administrators read. Who only settles conflicts or changes a setting has none of it.
pub struct Whole {
    sources: Vec<(Indexing, State)>,
    backend: Backend,
    catalog: Catalog,
    mappings: Mappings,
    /// The outside services whose records a type can stand for.
    connections: Vec<Choice>,
    suggested: Option<Suggestions>,
}

/// The connections and connectors the person may use. Without the right to any, there are none to choose.
fn connections(api: &Api) -> Vec<Choice> {
    let own = api.call::<ConnectionList>(&ConnectionListInput {});
    let own = own.unwrap_or_default().into_iter();
    let mut choices: Vec<_> = own.map(|one| Choice::from((one.id, one.name))).collect();
    let reads = api.call::<ConnectionOperations>(&ConnectionOperationsInput::default());
    let reads = reads
        .unwrap_or_default()
        .into_iter()
        .filter(|one| one.reads);
    for one in reads {
        if !choices.iter().any(|choice| choice.value == one.connector) {
            choices.push(Choice::from((one.connector, one.connector_name)));
        }
    }
    choices
}
/// A source by its name in the person's language.
fn source_name(name: Option<(&String, Option<&String>)>, id: &str) -> SharedString {
    let name = name.map(|(name, translated)| translated.unwrap_or(name).clone());
    name.unwrap_or_else(|| id.to_owned()).into()
}
fn shown(display: Option<&ModuleDisplay>, id: &str, cx: &App) -> SharedString {
    let language = cx.language().tag();
    let name = display.map(|display| {
        let translated = display.translations.as_ref();
        (
            &display.name,
            translated.and_then(|names| names.get(language)),
        )
    });
    source_name(name, id)
}

impl Knowledge {
    pub fn new(window: &mut Window, cx: &mut Context<Page>) -> Self {
        Self {
            settings: Settings::of_module("knowledge", ELSEWHERE, window, cx),
            reads: search::Reads::new(window, cx),
            terms: terms::list(window, cx),
            conflicts: conflicts::list(window, cx),
            after: None,
        }
    }
}
impl Sheet for Knowledge {
    type Read = Option<Whole>;
    const FOLLOWS: &'static [&'static str] = &["knowledge.", admin!("indexing"), admin!("setting")];

    fn read(&self, _: &Route, cx: &App) -> Reading<Self::Read> {
        let whole = Known::is_whole(cx);
        let suggests = crate::settings::find(SUGGESTS, cx);
        let suggests = suggests.is_some_and(|it| it.effective.value == Some(Value::Bool(true)));
        let after = self.after.clone();
        reading(move |api| {
            if !whole {
                return Ok(None);
            }
            let mut sources = vec![];
            for module in api.call::<IndexingModules>(&IndexingModulesInput {})? {
                let state = api.call::<IndexingGet>(&IndexingGetInput {
                    module: module.module.clone(),
                    place: None,
                })?;
                sources.push((module, state));
            }
            let suggested = suggests
                .then(|| api.call::<OntologySuggestions>(&OntologySuggestionsInput { after }));
            Ok(Some(Whole {
                sources,
                backend: api.call::<SearchbackendStatus>(&SearchbackendStatusInput {})?,
                catalog: api.call::<OntologyDescribe>(&OntologyDescribeInput {})?,
                mappings: api.call::<OntologySettings>(&OntologySettingsInput {})?,
                connections: connections(api),
                suggested: suggested.transpose()?,
            }))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        let settings = Known::of(cx).settings.ready();
        let setting = settings.and_then(|settings| {
            settings
                .iter()
                .find(|setting| setting.module == "knowledge")
        });
        let name = setting.map(|setting| crate::settings::module_name(setting, cx));
        name.unwrap_or_else(|| cx.text("admin.knowledge.title"))
    }
    fn tabs(&self, read: &Self::Read) -> Vec<(&'static str, &'static str)> {
        let mut tabs = vec![];
        if read.is_some() {
            tabs.extend([
                ("indexing", "admin.indexing.title"),
                ("search", "admin.knowledge.search"),
                ("terms", "admin.ontology.title"),
                ("mappings", "admin.mappings.title"),
            ]);
        }
        tabs.push(("conflicts", "admin.conflicts.title"));
        tabs.push(("settings", "admin.knowledge.settings"));
        tabs
    }
    fn actions(board: &Page, read: &Self::Read, cx: &mut Context<Page>) -> Parts {
        match (board.tab(), read) {
            ("terms", _) => vec![also(
                "graph",
                "admin.ontology.view.graph",
                cx,
                |_, _, cx| {
                    // The graph is drawn with a tool of the web, which the browser has.
                    open_in_browser(&Route::of(["admin", "knowledge"]), cx);
                },
            )],
            ("mappings", Some(read)) => mappings::actions(read, cx),
            _ => vec![],
        }
    }
    fn draw(board: &Page, read: &Self::Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        match (board.tab(), read) {
            ("indexing", Some(read)) => Body::Parts(indexing::draw(board, read, cx)),
            ("search", Some(read)) => Body::Parts(search::draw(board, read, cx)),
            ("mappings", Some(read)) => Body::Parts(mappings::draw(board, read, cx)),
            ("terms", _) => filling(vec![], board.sheet.terms.clone()),
            ("conflicts", _) => filling(
                vec![lead("admin.conflicts.lead", cx)],
                board.sheet.conflicts.clone(),
            ),
            _ => Body::Parts(vec![board.sheet.settings.clone().into_any_element()]),
        }
    }
    fn went(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
        find_asked(&board.at, &board.sheet.settings, window, cx);
    }
    fn again(&mut self, cx: &mut Context<Page>) {
        self.terms.update(cx, |list, cx| list.again(cx));
        self.conflicts.update(cx, |list, cx| list.again(cx));
    }
}

/// Opens where a place of the source is chosen, whose content is kept out of the index or let in again.
fn places(board: &mut Page, source: &'static str, window: &mut Window, cx: &mut Context<Page>) {
    board.beside::<Place>(source, window, cx, move |window, cx| {
        Place::new(source, window, cx)
    });
}

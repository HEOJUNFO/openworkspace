//! The organization's own terms: each stands for one that a module declares, with its own meaning, states and fields.
//! What is changed is kept as a draft, which nobody meets before it is published.

use super::{Page, Whole, review::Review};
use crate::common::*;
use ows_api::knowledge::{
    OntologyChange, OntologyChangeInput, OntologyPreviewInput, OntologyPropose,
    OntologyProposeInput,
    ontology_change::{Field as NewField, Mapping as NewMapping, Outside as NewOutside},
    ontology_graph::{Field, Mapping, Outside},
    ontology_suggestions::Suggestion,
};

/// What of a thing can be given a name of the organization's own.
const FIELDS: [&str; 5] = ["id", "type", "name", "principal", "resourceId"];
pub const OWN: &str = "org.";
/// The one type whose things are told apart by what they are about.
const TOPIC: &str = "Topic";

pub fn taken(mappings: &[Mapping]) -> Vec<NewMapping> {
    let mappings = mappings.iter().cloned();
    let taken = mappings.map(|one| NewMapping {
        aliases: one.aliases,
        states: one.states,
        watch_states: one.watch_states,
        outside: one.outside.map(|outside| NewOutside {
            connection_id: outside.connection_id,
            record_type: outside.record_type,
        }),
        id: one.id,
        kind: one.kind,
        source: one.source,
        description: one.description,
        topic: one.topic,
        fields: one.fields.map(|fields| {
            let fields = fields.into_iter().map(|field| NewField {
                name: field.name,
                source: field.source,
            });
            fields.collect()
        }),
        owner_id: one.owner_id,
    });
    taken.collect()
}
/// Keeps the terms as the draft.
fn keep(api: &Api, workspace: String, revision: i64, mappings: Vec<NewMapping>) -> Answer<()> {
    api.call::<OntologyChange>(&OntologyChangeInput {
        expected_workspace: workspace,
        expected_revision: revision,
        action: "draft".into(),
        mappings: Some(mappings),
        ..Default::default()
    })?;
    Ok(())
}

pub fn actions(read: &Whole, cx: &mut Context<Page>) -> Parts {
    let mut actions = vec![];
    if !read.mappings.versions.is_empty() {
        actions.push(also("history", "admin.mappings.history", cx, go_back));
    }
    if !read.mappings.mappings.is_empty() || read.mappings.revision != read.mappings.published {
        actions.push(also("preview", "admin.mappings.preview", cx, preview));
    }
    for (kind, label) in [
        ("relation", "admin.mappings.addRelation"),
        ("type", "admin.mappings.addType"),
    ] {
        actions.push(also(kind, label, cx, move |board, window, cx| {
            let new = Mapping {
                id: OWN.into(),
                kind: kind.into(),
                ..Default::default()
            };
            edit(board, None, new, window, cx);
        }));
    }
    actions
}

/// The term an organization would make of one that a module declares.
pub fn made_of(source: &str, is_type: bool) -> Mapping {
    let letters: String = source.chars().filter(char::is_ascii_alphanumeric).collect();
    let mut letters = letters.chars();
    let first = letters.next().map(|first| match is_type {
        true => first.to_ascii_uppercase(),
        false => first.to_ascii_lowercase(),
    });
    let name: String = first.into_iter().chain(letters).collect();
    Mapping {
        id: format!("{OWN}{name}"),
        kind: if is_type { "type" } else { "relation" }.into(),
        source: source.to_owned(),
        ..Default::default()
    }
}

pub fn draw(board: &Page, read: &Whole, cx: &mut Context<Page>) -> Parts {
    let state_now = &read.mappings;
    let (label, tone) = match (state_now.revision, state_now.published) {
        (draft, published) if draft != published => ("admin.mappings.draft", Tone::Look),
        (_, 0) => ("admin.mappings.emptyStatus", Tone::Plain),
        _ => ("admin.mappings.published", Tone::Good),
    };
    let numbers = [
        ("draft", state_now.revision.into()),
        ("active", state_now.published.into()),
    ];
    let numbers = cx.text_with("admin.mappings.revisions", &numbers);
    let status = row()
        .gap_2()
        .child(state(cx.text(label), tone, cx))
        .child(quiet(numbers, cx));
    let mut parts = vec![lead("admin.mappings.lead", cx), status.into_any_element()];
    if let Some(suggested) = &read.suggested {
        let next = suggested.next_after.clone();
        parts.push(draw_topics(board, &suggested.suggestions, next, cx));
    }
    if state_now.mappings.is_empty() {
        let title = cx.text("admin.mappings.emptyTitle");
        let part = block(title, Some(cx.text("admin.mappings.emptyBody")), vec![], cx);
        parts.push(part.into_any_element());
        return parts;
    }
    let terms = state_now.mappings.iter().enumerate();
    let terms = terms.map(|(at, one)| draw_term(board, at, one, cx));
    let terms = terms.collect();
    parts.push(lines(terms, cx).into_any_element());
    parts
}
fn draw_term(board: &Page, at: usize, one: &Mapping, cx: &mut Context<Page>) -> AnyElement {
    let (icon, kind) = match one.kind.as_str() {
        "type" => ("category", "admin.mappings.type"),
        _ => ("link", "admin.mappings.relation"),
    };
    let mut stands = format!("{} \u{2190} {}", cx.text(kind), one.source);
    if let Some(outside) = &one.outside {
        stands = format!("{stands} \u{b7} {}", outside.record_type);
    }
    let mut under: Vec<SharedString> = vec![stands.into()];
    if !one.description.is_empty() {
        under.push(one.description.clone().into());
    }
    let named = [
        ("admin.mappings.aliases", &one.aliases),
        ("admin.mappings.states", &one.states),
        ("admin.mappings.watchStates", &one.watch_states),
    ];
    for (label, named) in named {
        if let Some(named) = named.as_ref().filter(|named| !named.is_empty()) {
            under.push(format!("{}: {}", cx.text(label), named.join(", ")).into());
        }
    }
    if let Some(owner) = &one.owner_id {
        let label = cx.text("admin.mappings.ownerId");
        under.push(format!("{label}: {}", Known::person(owner, cx)).into());
    }
    let (now, id) = (one.clone(), one.id.clone());
    let change = tool(
        format!("edit {id}"),
        "edit",
        "admin.mappings.edit",
        board,
        cx,
        move |board, window, cx| edit(board, Some(at), now.clone(), window, cx),
    );
    let remove = tool(
        format!("remove {id}"),
        "delete",
        "admin.mappings.remove",
        board,
        cx,
        move |board, window, cx| remove(board, at, window, cx),
    );
    line(Some(front(icon, cx)), id, under, vec![change, remove], cx).into_any_element()
}
/// What many messages of the person are about, each of which can become a type of the organization's.
fn draw_topics(
    board: &Page,
    topics: &[Suggestion],
    next: Option<String>,
    cx: &mut Context<Page>,
) -> AnyElement {
    let mut actions = vec![also(
        "topics",
        "admin.mappings.refreshTopics",
        cx,
        |board, _, cx| {
            board.sheet.after = None;
            board.again(cx);
        },
    )];
    if next.is_some() {
        actions.push(also(
            "more-topics",
            "admin.mappings.moreTopics",
            cx,
            move |board, _, cx| {
                board.sheet.after = next.clone();
                board.again(cx);
            },
        ));
    }
    let part = block(cx.text("admin.mappings.recurring"), None, actions, cx);
    if topics.is_empty() {
        let none = quiet(cx.text("admin.mappings.noTopics"), cx);
        return part.child(none).into_any_element();
    }
    let rows = topics.iter().map(|topic| {
        let count = with(
            "admin.mappings.topicCount",
            "count",
            topic.count.to_string(),
            cx,
        );
        let label = topic.label.clone();
        let make = tool(
            format!("draft {label}"),
            "add",
            "admin.mappings.prepareType",
            board,
            cx,
            move |board, window, cx| propose(board, label.clone(), window, cx),
        );
        line(None, topic.label.clone(), [count], vec![make], cx).into_any_element()
    });
    let rows = rows.collect();
    part.child(lines(rows, cx)).into_any_element()
}
fn propose(board: &mut Page, label: String, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(read)) = board.read.ready() else {
        return;
    };
    let input = OntologyProposeInput {
        label,
        expected_workspace: here(cx).unwrap_or_default(),
        expected_revision: read.mappings.revision,
    };
    let said = "admin.mappings.draft";
    board.act(said, window, cx, move |api| {
        api.call::<OntologyPropose>(&input)
    });
}
fn remove(board: &mut Page, at: usize, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(read)) = board.read.ready() else {
        return;
    };
    let mut mappings = taken(&read.mappings.mappings);
    let gone = mappings.remove(at);
    let words = (
        with("admin.knowledge.removeTitle", "name", gone.id, cx),
        cx.text("admin.knowledge.removeLead"),
        cx.text("admin.mappings.remove"),
    );
    let (workspace, revision) = (here(cx).unwrap_or_default(), read.mappings.revision);
    board.sure(
        words,
        true,
        "admin.mappings.draft",
        window,
        cx,
        move |api| keep(api, workspace.clone(), revision, mappings.clone()),
    );
}

/// The fields of a term by where each takes its value from.
fn names(fields: &[Field], source: &str) -> String {
    let names = fields.iter().filter(|field| field.source == source);
    let names: Vec<_> = names.map(|field| field.name.as_str()).collect();
    names.join(", ")
}
/// Changes a term, or makes a new one where `at` is nothing. The draft is kept with it.
pub fn edit(
    board: &mut Page,
    at: Option<usize>,
    now: Mapping,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let Some(Some(read)) = board.read.ready() else {
        return;
    };
    let is_type = now.kind == "type";
    let types = read
        .catalog
        .types
        .iter()
        .map(|one| (&one.id, &one.description));
    let relations = read
        .catalog
        .relations
        .iter()
        .map(|one| (&one.id, &one.description));
    let sources: Vec<_> = if is_type {
        types.collect()
    } else {
        relations.collect()
    };
    let sources = sources.into_iter().filter(|(id, _)| !id.starts_with(OWN));
    let sources: Vec<Choice> = sources
        .map(|(id, says)| Choice::from((id.clone(), id.clone())).with(says.clone()))
        .collect();
    let mut places = read.connections.clone();
    let outside = now.outside.clone().unwrap_or(Outside {
        connection_id: String::new(),
        record_type: String::new(),
    });
    let known = places
        .iter()
        .any(|place| place.value == outside.connection_id);
    if !known && !outside.connection_id.is_empty() {
        let id = outside.connection_id.clone();
        places.push(Choice::from((id.clone(), id)).with(cx.text("admin.mappings.unavailable")));
    }
    let list = |values: &Option<Vec<String>>| values.clone().unwrap_or_default().join(", ");
    let owner = now
        .owner_id
        .as_ref()
        .map(|id| Someone::person(id.clone(), Known::person(id, cx)));
    let fields = now.fields.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        let hint = if is_type {
            "admin.mappings.typeHint"
        } else {
            "admin.mappings.relationHint"
        };
        form.line("id", "admin.mappings.id", &now.id)
            .needed()
            .help(hint)
            .pick("source", "admin.mappings.source", &now.source, sources)
            .needed()
            .line(
                "description",
                "admin.mappings.description",
                &now.description,
            );
        if !is_type {
            return;
        }
        form.line(
            "topic",
            "admin.mappings.topicMatch",
            now.topic.as_deref().unwrap_or_default(),
        )
        .when("source", &[TOPIC])
        .people("owner", "admin.mappings.ownerId", |people| {
            people.one().having(owner.into_iter().collect())
        })
        .heading("admin.mappings.business")
        .note("admin.mappings.vocabularyHint")
        .line("aliases", "admin.mappings.aliases", &list(&now.aliases))
        .line("states", "admin.mappings.states", &list(&now.states))
        .line(
            "watched",
            "admin.mappings.watchStates",
            &list(&now.watch_states),
        )
        .yes("outside", "admin.mappings.outside", now.outside.is_some())
        .help("admin.mappings.connectionHint")
        .pick(
            "connection",
            "admin.mappings.connection",
            &outside.connection_id,
            places,
        )
        .when("outside", &["true"])
        .line("record", "admin.mappings.recordType", &outside.record_type)
        .when("outside", &["true"])
        .heading("admin.mappings.addField")
        .note("admin.knowledge.fieldsHelp");
        for source in FIELDS {
            form.line(
                source,
                &format!("admin.knowledge.field.{source}"),
                &names(&fields, source),
            );
        }
    });
    let mappings = taken(&read.mappings.mappings);
    let (workspace, revision) = (here(cx).unwrap_or_default(), read.mappings.revision);
    let title = match (at.is_some(), is_type) {
        (true, _) => "admin.mappings.edit",
        (_, true) => "admin.mappings.addType",
        _ => "admin.mappings.addRelation",
    };
    let ask = asking(title, "admin.mappings.save", cx).width(580.);
    let unknown = cx.text("admin.knowledge.unknownStates");
    board.ask(
        ask,
        form,
        "admin.mappings.draft",
        window,
        cx,
        move |api, given| {
            let new = made(&now.kind, given);
            let states = new.states.clone().unwrap_or_default();
            let watched = new.watch_states.iter().flatten();
            if watched.into_iter().any(|state| !states.contains(state)) {
                return Err(gone(unknown.clone()));
            }
            let mut mappings = mappings.clone();
            match at {
                Some(at) => mappings[at] = new,
                None => mappings.push(new),
            }
            keep(api, workspace.clone(), revision, mappings)
        },
    );
}
fn made(kind: &str, given: &Given) -> NewMapping {
    let list = |name: &str| Some(given.apart(name)).filter(|words| !words.is_empty());
    let source = given.text("source");
    let fields = FIELDS.iter().flat_map(|source| {
        let names = given.apart(source).into_iter();
        names.map(|name| NewField {
            name,
            source: (*source).to_owned(),
        })
    });
    let fields: Vec<_> = fields.collect();
    let outside = given.yes("outside").then(|| NewOutside {
        connection_id: given.text("connection"),
        record_type: given.text("record"),
    });
    NewMapping {
        id: given.text("id"),
        kind: kind.to_owned(),
        topic: given
            .some("topic")
            .filter(|_| source == TOPIC && outside.is_none()),
        source,
        description: given.text("description"),
        aliases: list("aliases"),
        states: list("states"),
        watch_states: list("watched"),
        outside,
        fields: Some(fields).filter(|fields| !fields.is_empty()),
        owner_id: given.person("owner"),
    }
}

/// Shows what the draft would change, and what a term would say of one thing the person knows.
fn preview(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(read)) = board.read.ready() else {
        return;
    };
    let mappings = taken(&read.mappings.mappings);
    let terms = mappings
        .iter()
        .map(|one| Choice::from((one.id.clone(), one.id.clone())));
    let none = cx.text("admin.mappings.noSample");
    let terms = std::iter::once(Choice::from((String::new(), none))).chain(terms);
    let terms: Vec<_> = terms.collect();
    let form = Form::new(window, cx, |form| {
        form.note("admin.knowledge.previewLead")
            .pick("term", "admin.mappings.sampleTerm", "", terms)
            .line("example", "admin.mappings.entity", "");
    });
    let ask = asking("admin.mappings.preview", "admin.mappings.preview", cx);
    let work = move |api: &Api, given: &Given| {
        let example = given.some("example").zip(given.some("term"));
        let (example, term) = example.unzip();
        let input = OntologyPreviewInput {
            mappings: Some(mappings.clone()),
            term,
            example: example.map(|id| ows_api::knowledge::ontology_apply::Example {
                id: Some(id),
                ..Default::default()
            }),
            ..Default::default()
        };
        Review::of(api, input)
    };
    board.ask_then(ask, form, window, cx, work, show);
}
/// Shows what an earlier version would change, which can then be published again.
fn go_back(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(Some(read)) = board.read.ready() else {
        return;
    };
    let versions = read.mappings.versions.iter();
    let versions = versions.filter(|version| **version != read.mappings.published);
    let versions: Vec<_> = versions
        .map(|version| Choice::from((version.to_string(), version.to_string())))
        .collect();
    if versions.is_empty() {
        return toast(cx.text("admin.knowledge.noEarlier"), window, cx);
    }
    let form = Form::new(window, cx, |form| {
        form.pick("version", "admin.mappings.chooseVersion", "", versions)
            .needed();
    });
    let ask = asking(
        "admin.mappings.history",
        "admin.mappings.previewRestore",
        cx,
    );
    let work = |api: &Api, given: &Given| {
        let input = OntologyPreviewInput {
            version: given.whole("version"),
            ..Default::default()
        };
        Review::of(api, input)
    };
    board.ask_then(ask, form, window, cx, work, show);
}
fn show(board: &mut Page, review: Review, window: &mut Window, cx: &mut Context<Page>) {
    board.beside::<Review>("review", window, cx, |_, _| review);
}

#[cfg(test)]
mod tests {
    use super::made_of;

    #[test]
    fn a_term_is_made_of_a_modules_own() {
        assert_eq!(made_of("Document", true).id, "org.Document");
        assert_eq!(made_of("ownedBy", false).id, "org.ownedBy");
        assert_eq!(made_of("crm:deal-stage", true).id, "org.Crmdealstage");
        assert_eq!(made_of("Owns", false).id, "org.owns");
    }
}

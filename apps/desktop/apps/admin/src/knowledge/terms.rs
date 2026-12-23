//! The terms knowledge is kept in: what kinds of things there are and how they relate, who declares each, and
//! examples of it that the person may see.

use super::{
    Page,
    mappings::{self, OWN},
    source_name,
};
use crate::common::*;
use ows_api::knowledge::{
    EntityRelated, EntityRelatedInput, EntityRelatedOutput as Related, EntitySearch,
    EntitySearchInput, OntologyDescribe, OntologyDescribeInput,
    entity_search::Entity as Thing,
    ontology_describe::{Relation, Type},
    ontology_suggestions::EvidenceItem,
};

#[derive(Clone)]
pub struct Term {
    id: String,
    is_type: bool,
    description: String,
    module: String,
    module_name: String,
    /// The kinds of resources a type stands for, or the events a relation comes from.
    resources: Vec<String>,
    events: Vec<String>,
}

fn of_type(one: Type, tag: &str) -> Term {
    let display = one.module_display.as_ref().map(|display| {
        let translated = display.translations.as_ref();
        (&display.name, translated.and_then(|names| names.get(tag)))
    });
    Term {
        module_name: source_name(display, &one.module).to_string(),
        id: one.id,
        is_type: true,
        description: one.description,
        module: one.module,
        resources: one.resources,
        events: one.lifecycle.unwrap_or_default(),
    }
}
fn of_relation(one: Relation, tag: &str) -> Term {
    let display = one.module_display.as_ref().map(|display| {
        let translated = display.translations.as_ref();
        (&display.name, translated.and_then(|names| names.get(tag)))
    });
    Term {
        module_name: source_name(display, &one.module).to_string(),
        id: one.id,
        is_type: false,
        description: one.description,
        module: one.module,
        resources: vec![],
        events: one.events,
    }
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Term>> {
    let opened = on(cx, |board: &mut Page, term: Term, window, cx| {
        let id = term.id.clone();
        let list = &board.sheet.terms;
        list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
        board.beside::<One>(id, window, cx, |window, cx| One::new(term, window, cx));
    });
    let (map_type, map_relation) = (on_one(cx, map), on_one(cx, map));
    let tag = cx.language().tag();
    let kinds = [
        ("types", "admin.ontology.types"),
        ("relations", "admin.ontology.relations"),
    ];
    let kinds = kinds.map(|(kind, name)| Choice::from((kind, cx.text(name))));
    let kinds = all_and("admin.knowledge.allTerms", kinds, cx);
    cx.new(|cx| {
        Records::<Term>::new(
            |term| term.id.clone(),
            move |api, _| {
                let all = api.call::<OntologyDescribe>(&OntologyDescribeInput {})?;
                let types = all.types.into_iter().map(|one| of_type(one, tag));
                let relations = all.relations.into_iter().map(|one| of_relation(one, tag));
                Ok(types.chain(relations).collect::<Vec<_>>().into())
            },
            window,
            cx,
        )
        .column("admin.ontology.term", |term, _| term.id.clone().into())
        .drawn(|term, cx| two(term.id.clone(), term.description.clone(), cx))
        .column("admin.knowledge.kind", |term, cx| kind(term, cx))
        .wide(120.)
        .column("admin.knowledge.declaredBy", |term, _| {
            term.module_name.clone().into()
        })
        .wide(150.)
        .found_by(|term, _| format!("{} {}", term.description, term.module).into())
        .searched("admin.mappings.filter", window, cx)
        .filtered("kind", kinds)
        .fits(|term, query, _| match query.get("kind").as_deref() {
            Some("types") => term.is_type,
            Some("relations") => !term.is_type,
            _ => true,
        })
        .opens(move |term, window, cx| opened(term.clone(), window, cx))
        .act(
            "map-type",
            "add",
            "admin.ontology.graph.createFromNode",
            map_type,
        )
        .may(|term, _| term.is_type && !term.id.starts_with(OWN))
        .act(
            "map-relation",
            "add",
            "admin.ontology.graph.createFromEdge",
            map_relation,
        )
        .may(|term, _| !term.is_type && !term.id.starts_with(OWN))
        .says("account_tree", "admin.mappings.noResults", None)
    })
}
/// Begins a term of the organization's own that stands for this one.
fn map(board: &mut Page, term: Term, window: &mut Window, cx: &mut Context<Page>) {
    let new = mappings::made_of(&term.id, term.is_type);
    mappings::edit(board, None, new, window, cx);
}
fn kind(term: &Term, cx: &App) -> SharedString {
    cx.text(if term.is_type {
        "admin.mappings.type"
    } else {
        "admin.mappings.relation"
    })
}

/// A term beside the list, and what the person can see that is an example of it.
struct One {
    term: Term,
    examples: Entity<Records<Thing>>,
    chosen: Option<String>,
}
impl One {
    fn new(term: Term, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let choose = on(cx, |board: &mut Board<Self>, example: Thing, _, cx| {
            let id = example.id.clone();
            let list = &board.sheet.examples;
            list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
            board.sheet.chosen = Some(id);
            board.again(cx);
        });
        let of = term.is_type.then(|| term.id.clone());
        let examples = cx.new(|cx| {
            Records::<Thing>::new(
                |example| example.id.clone(),
                move |api, query| {
                    let Some(words) = query.words() else {
                        return Ok(vec![].into());
                    };
                    let found = api.call::<EntitySearch>(&EntitySearchInput {
                        query: words,
                        r#type: of.clone(),
                        limit: Some(20),
                        ..Default::default()
                    })?;
                    Ok(found.entities.into())
                },
                window,
                cx,
            )
            .column("admin.ontology.example", |example, _| name(example))
            .drawn(|example, cx| two(name(example), example.r#type.clone(), cx))
            .asked("admin.ontology.examples", window, cx)
            .opens(move |example, window, cx| choose(example.clone(), window, cx))
            .says("search", "admin.ontology.empty", None)
        });
        Self {
            term,
            examples,
            chosen: None,
        }
    }
}
fn name(thing: &Thing) -> SharedString {
    let name = thing.name.clone().filter(|name| !name.is_empty());
    name.unwrap_or_else(|| thing.id.clone()).into()
}
impl Sheet for One {
    type Read = Option<Related>;

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        let (chosen, term) = (self.chosen.clone(), self.term.clone());
        reading(move |api| {
            let Some(id) = chosen else {
                return Ok(None);
            };
            let input = EntityRelatedInput {
                id: Some(id),
                relations: (!term.is_type).then(|| vec![term.id.clone()]),
                limit: Some(10),
                ..Default::default()
            };
            Ok(Some(api.call::<EntityRelated>(&input)?))
        })
    }
    fn title(&self, _: Option<&Self::Read>, _: &App) -> SharedString {
        self.term.id.clone().into()
    }
    fn draw(
        board: &Board<Self>,
        related: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let term = &board.sheet.term;
        let by = term.module_name.clone();
        let mut said = vec![
            term.description.clone().into(),
            with("admin.ontology.declared", "module", by, cx),
        ];
        let names = [
            ("admin.ontology.resources", &term.resources),
            ("admin.ontology.events", &term.events),
        ];
        for (id, names) in names {
            if !names.is_empty() {
                said.push(with(id, "names", names.join(", "), cx));
            }
        }
        let said = said.into_iter().map(|said| words(said));
        let mut top = column().px(px(16.)).pt(px(8.)).gap(px(6.)).children(said);
        if let Some(related) = related {
            top = top.child(draw_related(related, cx));
        }
        filling(vec![top.into_any_element()], board.sheet.examples.clone())
    }
}
fn draw_related(related: &Related, cx: &App) -> AnyElement {
    if related.relations.is_empty() {
        return quiet(cx.text("admin.ontology.noRelations"), cx).into_any_element();
    }
    let end = |id: &str| {
        let ends = std::iter::once(&related.entity).chain(&related.entities);
        let found = ends.into_iter().find(|one| one.id == id);
        found.map_or_else(|| id.to_owned().into(), name)
    };
    let rows = related.relations.iter().enumerate().map(|(at, one)| {
        let title = format!(
            "{} \u{2192} {} \u{2192} {}",
            end(&one.from),
            one.r#type,
            end(&one.to)
        );
        let sources = one.sources.iter().enumerate();
        let back = sources.flat_map(|(nth, source)| cited(source, (at, nth), cx));
        let back = row().flex_wrap().gap_2().children(back.collect::<Vec<_>>());
        column()
            .gap_1()
            .py_1()
            .child(title)
            .child(back)
            .into_any_element()
    });
    lines(rows.collect(), cx).into_any_element()
}
/// The places a relation was read from, each by a link that opens it.
fn cited(source: &EvidenceItem, at: (usize, usize), cx: &App) -> Parts {
    let mut places: Vec<(SharedString, String)> = vec![];
    if let Some(anchor) = source.passage.as_ref().map(|passage| &passage.anchor) {
        if let ("message", Some(room)) = (anchor.kind.as_str(), &anchor.conversation) {
            let thread = anchor.thread.as_ref().map(|thread| format!("/t/{thread}"));
            let thread = thread.unwrap_or_default();
            let message = &source.resource.id;
            let link = format!("#/chat/c/{room}{thread}/m/{message}");
            places.push((cx.text("admin.ontology.openMessage"), link));
        }
        let minutes = anchor.href.as_ref().filter(|_| anchor.kind == "minutes");
        if let Some(link) = minutes {
            places.push((cx.text("admin.ontology.openMinutes"), link.clone()));
        }
    }
    for action in source.follow_through.iter().flatten() {
        let id = if action.todo.state == "done" {
            "admin.ontology.completedBy"
        } else {
            "admin.ontology.confirmedBy"
        };
        let by = with(id, "name", action.owner.name.clone(), cx);
        places.push((
            format!("{} ({by})", action.todo.title).into(),
            action.todo.href.clone(),
        ));
        if let Some(link) = action
            .speech
            .href
            .as_ref()
            .filter(|_| action.basis == "sharedSpeech")
        {
            places.push((cx.text("admin.ontology.sharedSpeech"), link.clone()));
        }
        if let Some(delivered) = &action.delivered {
            let label = cx.text("admin.ontology.reviewedReport");
            places.push((label, delivered.href.clone()));
        }
    }
    let links = places
        .into_iter()
        .enumerate()
        .filter_map(|(nth, (label, link))| {
            let route = Route::parse(&link, "")?;
            let id = SharedString::from(format!("cited {} {} {nth}", at.0, at.1));
            let link = Button::new(id.clone()).link().small().label(label);
            let link = link.on_click(move |_, window, cx| open(route.clone(), window, cx));
            Some(link.named(id).into_any_element())
        });
    links.collect()
}

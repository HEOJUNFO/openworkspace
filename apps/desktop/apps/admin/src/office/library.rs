//! The template library: the templates people may begin a file with, those the workspace comes with and those the
//! organization made, and the categories they stand in.

use super::{
    categories,
    starters::{KINDS, STARTERS, Starter},
};
use crate::common::*;
use ows_api::office::{
    TemplateBuiltinHidden, TemplateBuiltinHiddenInput, TemplateBuiltinVisibility,
    TemplateBuiltinVisibilityInput, TemplateOrgCover, TemplateOrgCoverInput, TemplateOrgDelete,
    TemplateOrgDeleteInput, TemplateOrgList, TemplateOrgListInput, TemplateOrgPublish,
    TemplateOrgPublishInput, TemplateOrgUpdate, TemplateOrgUpdateInput, TemplateTypeList,
    TemplateTypeListInput, TemplateTypeListOutput as Access,
    template_builtin_hidden::Builtin as Hidden, template_org_list::Org as Shared,
    template_org_publish::Slide, template_org_update::File as Label, template_type_list::Type,
};
use ows_ui::picture::picture;
use serde_json::json;

pub(super) type Page = Board<Library>;

pub struct Library {
    list: Entity<Records<Entry>>,
    /// The kind of files and the audience whose categories are shown.
    pub(super) kind: &'static str,
    pub(super) place: Option<String>,
}
#[derive(Clone, Default)]
pub struct Read {
    pub(super) access: Access,
    pub(super) shared: Vec<Shared>,
    pub(super) hidden: Vec<Hidden>,
}
/// A template of either origin, as the list shows it. What the workspace comes with is hidden for one audience.
#[derive(Clone)]
struct Entry {
    from: Origin,
    /// The category it was put into, or the one that stands for its usual one.
    category: Option<Type>,
    removed: bool,
    place: Place,
}
#[derive(Clone)]
enum Origin {
    Shared(Box<Shared>),
    BuiltIn(&'static Starter),
}
impl Entry {
    fn key(&self) -> String {
        match &self.from {
            Origin::Shared(one) => one.id.clone(),
            Origin::BuiltIn(one) => format!("{}:{}", one.kind, one.id),
        }
    }
    fn kind(&self) -> &str {
        match &self.from {
            Origin::Shared(one) => &one.kind,
            Origin::BuiltIn(one) => one.kind,
        }
    }
    fn shared(&self) -> Option<&Shared> {
        match &self.from {
            Origin::Shared(one) => Some(one),
            Origin::BuiltIn(_) => None,
        }
    }
    fn title(&self, cx: &App) -> SharedString {
        match &self.from {
            Origin::Shared(one) => one.title.clone().into(),
            Origin::BuiltIn(one) => starter_text(one, "name", cx),
        }
    }
    fn detail(&self, cx: &App) -> SharedString {
        match &self.from {
            Origin::Shared(one) => one.description.clone().into(),
            Origin::BuiltIn(one) => starter_text(one, "subtitle", cx),
        }
    }
    fn category(&self, cx: &App) -> SharedString {
        match (&self.from, &self.category) {
            (Origin::Shared(one), _) => one.category.clone().into(),
            (_, Some(category)) => category_name(category, cx),
            (Origin::BuiltIn(one), None) => default_category(one.category, cx),
        }
    }
    fn audience(&self, cx: &App) -> SharedString {
        let Origin::Shared(one) = &self.from else {
            return cx.text("admin.office.admin.library.builtin");
        };
        if let Some(name) = &one.department_name {
            return name.clone().into();
        }
        let scope = one.scope.as_deref().unwrap_or("organization");
        cx.text(&format!("admin.office.admin.library.{scope}"))
    }
    fn is_retired(&self) -> bool {
        self.category
            .as_ref()
            .is_some_and(|category| category.archived)
    }
}
/// Whom a category or a change is for.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Place {
    pub scope: String,
    pub department: Option<String>,
}
impl Place {
    pub fn of(id: &str) -> Self {
        match id.strip_prefix("department/") {
            Some(department) => Self {
                scope: "department".into(),
                department: Some(department.to_owned()),
            },
            None => Self {
                scope: id.to_owned(),
                department: None,
            },
        }
    }
    pub fn holds(&self, scope: Option<&str>, department: Option<&String>) -> bool {
        scope == Some(self.scope.as_str()) && department == self.department.as_ref()
    }
}

pub(super) fn read(api: &Api) -> Answer<Read> {
    let all = TemplateOrgListInput {
        include_archived: Some(true),
        managed_only: Some(true),
        ..Default::default()
    };
    let mut shared = api.call::<TemplateOrgList>(&all)?;
    shared.sort_by(|one, other| other.created_at.total_cmp(&one.created_at));
    Ok(Read {
        access: api.call::<TemplateTypeList>(&TemplateTypeListInput {})?,
        hidden: api.call::<TemplateBuiltinHidden>(&TemplateBuiltinHiddenInput {
            managed_only: Some(true),
            kind: None,
        })?,
        shared,
    })
}
fn first_place(access: &Access) -> Option<String> {
    match access {
        Access {
            organization: true, ..
        } => Some("organization".into()),
        Access {
            deployment: true, ..
        } => Some("deployment".into()),
        _ => access
            .departments
            .first()
            .map(|one| format!("department/{}", one.id)),
    }
}
/// Whom the person may set the library up for.
pub(super) fn places(access: &Access, cx: &App) -> Vec<Choice> {
    let mut places = vec![];
    for (may, id) in [
        (access.organization, "organization"),
        (access.deployment, "deployment"),
    ] {
        if may {
            let name = cx.text(&format!("admin.office.admin.library.{id}"));
            places.push(Choice::from((id, name)));
        }
    }
    places.extend(access.departments.iter().map(|one| {
        let name = one.name.trim_start_matches('/').to_owned();
        Choice::from((format!("department/{}", one.id), name))
    }));
    places
}
pub(super) fn starter_text(starter: &Starter, part: &str, cx: &App) -> SharedString {
    let id = starter.id;
    let id = match starter.kind {
        "site" => format!("admin.sites.template.site.{id}.{part}"),
        "form" => format!("admin.forms.template.form.{id}.{part}"),
        kind => format!("admin.office.template.{kind}.{id}.{part}"),
    };
    cx.language()
        .text_if(&id)
        .map(|text| text.to_string().into())
        .unwrap_or_default()
}
pub(super) fn default_category(id: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.workspace.templates.category.{id}"))
}
/// One that only orders or retires a category of the workspace keeps its translated name until someone renames it.
pub(super) fn category_name(category: &Type, cx: &App) -> SharedString {
    if category.default_category.as_ref() == Some(&category.name) {
        return default_category(&category.name, cx);
    }
    category.name.clone().into()
}
pub(super) fn kind_label(kind: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.kind.{kind}"))
}

fn entries(read: &Read, place: &Place) -> Vec<Entry> {
    let types = &read.access.types;
    let shared = read.shared.iter().map(|one| Entry {
        category: types
            .iter()
            .find(|of| Some(&of.id) == one.type_id.as_ref())
            .cloned(),
        removed: one.status == "archived",
        from: Origin::Shared(Box::new(one.clone())),
        place: place.clone(),
    });
    let mine = types
        .iter()
        .filter(|one| place.holds(Some(&one.scope), one.department_id.as_ref()));
    let mine: Vec<_> = mine.collect();
    let built_in = STARTERS.iter().map(|one| {
        let of_kind = || mine.iter().filter(|other| other.kind == one.kind);
        let chosen = of_kind().find(|other| {
            let ids = other.starter_ids.as_deref().unwrap_or_default();
            ids.iter().any(|id| id == one.id)
        });
        let usual =
            || of_kind().find(|other| other.default_category.as_deref() == Some(one.category));
        Entry {
            category: chosen.or_else(usual).map(|category| (*category).clone()),
            removed: is_hidden(read, one, place),
            from: Origin::BuiltIn(one),
            place: place.clone(),
        }
    });
    shared.chain(built_in).collect()
}
pub(super) fn is_hidden(read: &Read, starter: &Starter, place: &Place) -> bool {
    read.hidden.iter().any(|one| {
        one.kind == starter.kind
            && one.id == starter.id
            && place.holds(one.scope.as_deref(), one.department_id.as_ref())
    })
}
fn state_of(entry: &Entry, cx: &App) -> (SharedString, Tone) {
    if entry.is_retired() && !entry.removed {
        return (
            cx.text("admin.office.admin.library.typeRetired"),
            Tone::Look,
        );
    }
    let tone = if entry.removed {
        Tone::Plain
    } else {
        Tone::Good
    };
    let words = match entry.shared() {
        Some(one) => cx.text(&format!("admin.office.admin.docMgmt.status.{}", one.status)),
        None if entry.removed => cx.text("admin.office.admin.library.hidden"),
        None => cx.text("admin.office.admin.library.active"),
    };
    (words, tone)
}

/// Takes templates out of the library, or puts them back. Files made from them stay as they are.
fn turn(board: &mut Page, entries: Vec<Entry>, window: &mut Window, cx: &mut Context<Page>) {
    let Some(one) = entries.first() else {
        return;
    };
    let removes = !one.removed;
    let work = {
        let entries = entries.clone();
        move |api: &Api| {
            for entry in entries.iter().filter(|entry| entry.removed != removes) {
                match &entry.from {
                    Origin::Shared(shared) => {
                        api.call::<TemplateOrgUpdate>(&TemplateOrgUpdateInput {
                            id: shared.id.clone(),
                            expected_version: shared.version,
                            status: Some(if removes { "archived" } else { "published" }.into()),
                            ..Default::default()
                        })?;
                    }
                    Origin::BuiltIn(one) => {
                        api.call::<TemplateBuiltinVisibility>(&TemplateBuiltinVisibilityInput {
                            id: one.id.into(),
                            kind: one.kind.into(),
                            scope: entry.place.scope.clone(),
                            department_id: entry.place.department.clone(),
                            hidden: removes,
                        })?;
                    }
                }
            }
            Ok(())
        }
    };
    if !removes {
        return board.act("admin.library.restored", window, cx, work);
    }
    let title = if entries.len() == 1 {
        with(
            "admin.library.removeTitle",
            "name",
            one.title(cx).to_string(),
            cx,
        )
    } else {
        cx.text_with(
            "admin.library.removeSome",
            &[("count", entries.len().into())],
        )
    };
    let words = (
        title,
        cx.text("admin.library.removeLead"),
        cx.text("admin.office.admin.library.remove"),
    );
    board.sure(words, true, "admin.library.removed", window, cx, work);
}

impl Made for Library {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let power = on(cx, turn);
        let opened = on(cx, |board: &mut Page, entry: Entry, window, cx| {
            board.beside::<One>(entry.key(), window, cx, |_, _| One { entry });
        });
        let change = on_one(cx, |board: &mut Page, entry: Entry, window, cx| {
            publish(board, entry.shared().cloned(), window, cx);
        });
        let delete = on_one(cx, |board: &mut Page, entry: Entry, window, cx| {
            let Some(shared) = entry.shared().cloned() else {
                return;
            };
            let words = (
                with("admin.library.deleteTitle", "name", shared.title, cx),
                cx.text("admin.library.deleteLead"),
                cx.text("admin.office.admin.docMgmt.deleteTemplate"),
            );
            let input = TemplateOrgDeleteInput {
                id: shared.id,
                expected_version: Some(shared.version),
            };
            let said = "admin.office.admin.docMgmt.templateDeleted";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<TemplateOrgDelete>(&input)
            });
        });
        let products = choices("admin.kind.", KINDS, cx);
        let products = all_and("admin.office.admin.library.products", products, cx);
        let sources = ["builtin", "shared", "inactive"].map(|source| {
            let id = format!("admin.office.admin.library.{source}");
            Choice::from((source, cx.text(&id)))
        });
        let sources = all_and("admin.office.admin.library.sources", sources, cx);
        let list = cx.new(|cx| {
            Records::<Entry>::new(
                Entry::key,
                |api, query| {
                    let read = read(api)?;
                    let place = query.get("place").or_else(|| first_place(&read.access));
                    let place = place.map(|place| Place::of(&place)).unwrap_or_default();
                    Ok(entries(&read, &place).into())
                },
                window,
                cx,
            )
            .column("admin.office.admin.docMgmt.templateTitle", |entry, cx| {
                entry.title(cx)
            })
            .drawn(|entry, cx| two(entry.title(cx), entry.detail(cx), cx))
            .column("admin.office.admin.library.product", |entry, cx| {
                kind_label(entry.kind(), cx)
            })
            .wide(120.)
            .column(
                "admin.office.admin.docMgmt.templateCategory",
                |entry, cx| entry.category(cx),
            )
            .wide(150.)
            .column("admin.office.admin.library.origin", |entry, cx| {
                entry.audience(cx)
            })
            .wide(130.)
            .column("admin.office.admin.docMgmt.templateStatus", |entry, cx| {
                state_of(entry, cx).0
            })
            .drawn(|entry, cx| {
                let (words, tone) = state_of(entry, cx);
                chip_in(words, tone, cx)
            })
            .wide(120.)
            .searched("admin.office.admin.library.search", window, cx)
            .filtered("kind", products)
            .filtered("source", sources)
            .fits(|entry, query, _| {
                let kind = query.get("kind").is_none_or(|kind| kind == entry.kind());
                let source = match query.get("source").as_deref() {
                    Some("builtin") => entry.shared().is_none(),
                    Some("shared") => entry.shared().is_some(),
                    Some(_) => entry.removed || entry.is_retired(),
                    None => true,
                };
                kind && source
            })
            .opens(move |entry, window, cx| opened(entry.clone(), window, cx))
            .act("turn", "archive", "admin.library.turn", power)
            .many()
            .act("edit", "edit", "admin.office.admin.library.edit", change)
            .may(|entry, _| entry.shared().is_some())
            .act(
                "delete",
                "delete",
                "admin.office.admin.docMgmt.deleteTemplate",
                delete,
            )
            .may(|entry, _| entry.shared().is_some())
            .says("dataset", "admin.office.admin.library.noMatches", None)
        });
        Self {
            list,
            kind: KINDS[0],
            place: None,
        }
    }
}
impl Library {
    /// Whom the page speaks of: what was chosen, or the first the person may set up.
    pub(super) fn place(&self, read: &Read, cx: &App) -> Option<Choice> {
        let mut places = places(&read.access, cx);
        let chosen = places
            .iter()
            .position(|place| Some(&place.value) == self.place.as_ref());
        (!places.is_empty()).then(|| places.swap_remove(chosen.unwrap_or(0)))
    }
}
impl Sheet for Library {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["office.template"];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(read)
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.office.admin.docMgmt.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.office.admin.docMgmt.lead"))
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("templates", "admin.office.admin.library.templates"),
            ("categories", "admin.office.admin.library.manage"),
        ]
    }
    fn actions(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
        let mut actions = vec![];
        let places = places(&read.access, cx);
        if let Some(place) = board.sheet.place(read, cx).filter(|_| places.len() > 1) {
            actions.push(choose_place(place, places, cx));
        }
        actions.push(if board.tab() == "categories" {
            let label = "admin.office.admin.library.newCategory";
            first("category", label, cx, |board, window, cx| {
                categories::edit(board, None, window, cx);
            })
        } else {
            first(
                "add",
                "admin.office.admin.library.add",
                cx,
                |board, window, cx| {
                    publish(board, None, window, cx);
                },
            )
        });
        actions
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let Some(place) = board.sheet.place(read, cx) else {
            let none = quiet(cx.text("admin.office.admin.library.empty"), cx);
            return Body::Parts(vec![none.into_any_element()]);
        };
        let place = Place::of(&place.value);
        if board.tab() == "categories" {
            return Body::Parts(categories::draw(board, read, &place, cx));
        }
        filling(vec![], board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
/// The audience the built-in templates and the categories are set up for.
fn choose_place(now: Choice, places: Vec<Choice>, cx: &mut Context<Page>) -> AnyElement {
    use gpui_component::menu::{DropdownMenu, PopupMenuItem};
    let page = cx.weak_entity();
    let label = format!(
        "{}: {}",
        cx.text("admin.office.admin.library.manageFor"),
        now.name
    );
    Button::new("place")
        .outline()
        .label(label)
        .dropdown_caret(true)
        .named("place")
        .dropdown_menu(move |mut menu, _, _| {
            for place in &places {
                let (page, value) = (page.clone(), place.value.clone());
                let item = PopupMenuItem::new(place.name.clone())
                    .checked(place.value == now.value)
                    .on_click(move |_, _, cx| {
                        let value = value.clone();
                        let _ = page.update(cx, |board, cx| {
                            board.sheet.list.update(cx, |list, cx| {
                                list.filter("place", value.clone(), cx);
                                list.again(cx);
                            });
                            board.sheet.place = Some(value);
                            cx.notify();
                        });
                    });
                menu = menu.item(item);
            }
            menu
        })
        .into_any_element()
}

/// Publishes a template from a file in Drive or from a few words, or changes one. A template's own file is made in the
/// browser, where the editors that read other formats are.
fn publish(board: &mut Page, now: Option<Shared>, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let kinds: Vec<_> = KINDS.into_iter().filter(|kind| *kind != "form").collect();
    let kind = now.as_ref().map_or("doc", |one| one.kind.as_str());
    let own = read.access.types.iter().filter(|one| {
        let is_free = one.default_category.is_none() && !one.archived && one.kind != "form";
        is_free
            || now
                .as_ref()
                .is_some_and(|now| now.type_id.as_ref() == Some(&one.id))
    });
    let own = own.map(|one| {
        let name = category_name(one, cx);
        Choice::from((one.id.clone(), name)).with(kind_label(&one.kind, cx).to_string())
    });
    // A category says the kind and the audience. Without one, the template is for the whole organization.
    let mut categories: Vec<Choice> = own.collect();
    if read.access.organization {
        let name = cx.text("admin.office.admin.library.organization");
        categories.insert(0, Choice::from((String::new(), name)));
    }
    if categories.is_empty() {
        return toast(cx.text("admin.office.admin.library.empty"), window, cx);
    }
    let kinds = kinds
        .into_iter()
        .map(|kind| Choice::from((kind, kind_label(kind, cx))));
    let kinds: Vec<_> = kinds.collect();
    let general = cx.text("admin.office.admin.docMgmt.defaultCategory");
    let hint = |id: &str| cx.text(&format!("admin.office.admin.docMgmt.{id}"));
    let (title_hint, content_hint) = (
        hint("templateTitlePlaceholder"),
        hint("templateContentPlaceholder"),
    );
    let is_new = now.is_none();
    let was = now.clone().unwrap_or_default();
    let types = read.access.types.clone();
    let form = Form::new(window, cx, |form| {
        const NONE: &[&str] = &[""];
        let label = "admin.office.admin.docMgmt.templateTitle";
        form.line("title", label, &was.title)
            .needed()
            .hint(title_hint);
        if is_new {
            let first = categories[0].value.clone();
            form.pick(
                "type",
                "admin.office.admin.library.type",
                &first,
                categories,
            )
            .pick("kind", "admin.office.admin.library.kind", kind, kinds)
            .when("type", NONE);
        }
        if was.type_id.is_none() {
            let category = if is_new {
                general.to_string()
            } else {
                was.category.clone()
            };
            form.line(
                "category",
                "admin.office.admin.docMgmt.templateCategory",
                &category,
            )
            .when("type", NONE);
        }
        let label = "admin.office.admin.docMgmt.templateDescription";
        form.lines("description", label, &was.description)
            .heading(if is_new {
                "admin.library.content"
            } else {
                "admin.office.admin.library.replace"
            })
            .line("source", "admin.library.source", "")
            .help("admin.library.sourceHelp");
        if is_new {
            form.lines("content", "admin.office.admin.docMgmt.templateContent", "")
                .hint(content_hint);
        }
        form.note("admin.library.uploads").yes(
            "rights",
            "admin.office.admin.library.rights",
            false,
        );
    });
    let ask = match now {
        Some(_) => asking("admin.office.admin.library.editTitle", "ui.save", cx),
        None => asking(
            "admin.office.admin.library.add",
            "admin.library.publish",
            cx,
        ),
    };
    let said = match now {
        Some(_) => "admin.office.admin.docMgmt.templateUpdated",
        None => "admin.office.admin.docMgmt.templatePublished",
    };
    let ask = ask.width(580.);
    let first = cx.text("admin.library.rightsFirst");
    board.ask(ask, form, said, window, cx, move |api, given| {
        if !given.yes("rights") {
            return Err(gone(first.clone()));
        }
        let source = given.some("source").map(|link| file_of(&link));
        if let Some(now) = &now {
            api.call::<TemplateOrgUpdate>(&TemplateOrgUpdateInput {
                id: now.id.clone(),
                expected_version: now.version,
                title: given.some("title"),
                description: Some(given.text("description")),
                category: given.some("category").filter(|_| now.type_id.is_none()),
                source_file_id: source,
                ..Default::default()
            })?;
            return Ok(());
        }
        let type_id = given.some("type");
        let of = types.iter().find(|one| Some(&one.id) == type_id.as_ref());
        let kind = of.map_or_else(|| given.text("kind"), |one| one.kind.clone());
        let mut input = TemplateOrgPublishInput {
            title: given.text("title"),
            description: given.some("description"),
            category: given.some("category").filter(|_| type_id.is_none()),
            type_id,
            source_file_id: source,
            ..Default::default()
        };
        if input.source_file_id.is_none() {
            fill(&mut input, &kind, given.some("content"));
        }
        input.kind = Some(kind);
        api.call::<TemplateOrgPublish>(&input)?;
        Ok(())
    });
}
/// What a template begins with, of the words that were written for it.
fn fill(input: &mut TemplateOrgPublishInput, kind: &str, content: Option<String>) {
    let Some(content) = content else {
        return;
    };
    match kind {
        "doc" | "smartdoc" => input.text = Some(content),
        "site" => {
            input.files = Some(vec![Label {
                path: "index.html".into(),
                content,
            }]);
        }
        "sheet" => {
            let rows = content.lines().map(|line| {
                let cells = line.split(',').map(|cell| json!(cell.trim()));
                cells.collect()
            });
            input.rows = Some(rows.collect());
        }
        "slide" => {
            input.slides = Some(vec![Slide {
                layout: Some("title_and_body".into()),
                title: Some(input.title.clone()),
                body: Some(content),
                notes: None,
            }]);
        }
        _ => {}
    }
}

/// A template beside the list: its cover as people see it, and what is known of it.
struct One {
    entry: Entry,
}
impl Sheet for One {
    type Read = Option<(String, Option<String>)>;
    const FOLLOWS: &'static [&'static str] = &["office.template"];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        let shared = self.entry.shared().cloned();
        reading(move |api| {
            let Some(shared) = &shared else {
                return Ok(None);
            };
            let cover = api.call::<TemplateOrgCover>(&TemplateOrgCoverInput {
                id: shared.id.clone(),
                version: shared.version,
                managed_only: Some(true),
            })?;
            Ok(Some((cover.state, cover.image)))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        self.entry.title(cx)
    }
    fn draw(
        board: &Board<Self>,
        cover: &Self::Read,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let entry = &board.sheet.entry;
        let mut parts: Parts = vec![];
        if let Some((state, image)) = cover {
            let image = image.as_ref().and_then(|image| picture(image, window, cx));
            let frame = div()
                .w_full()
                .border_1()
                .border_color(cx.paint().outline_variant);
            parts.push(match image {
                Some(image) => frame.child(image.w_full()).into_any_element(),
                None => {
                    let id = format!("admin.office.admin.library.cover.{state}");
                    let said = cx.language().text_if(&id).map(|text| text.to_string());
                    quiet(said.unwrap_or_default(), cx).into_any_element()
                }
            });
        }
        let label = |id: &str| cx.text(&format!("admin.office.admin.{id}"));
        let mut told = vec![
            (label("library.product"), kind_label(entry.kind(), cx)),
            (label("docMgmt.templateCategory"), entry.category(cx)),
            (label("library.origin"), entry.audience(cx)),
            (label("docMgmt.templateStatus"), state_of(entry, cx).0),
            (label("docMgmt.templateDescription"), entry.detail(cx)),
        ];
        if let Some(shared) = entry.shared() {
            let changed = cx.long(shared.updated_at as i64).into();
            told.push((cx.text("admin.library.changed"), changed));
        }
        parts.push(facts(told, cx).into_any_element());
        Body::Parts(parts)
    }
}

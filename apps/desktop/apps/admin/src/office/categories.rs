//! The categories of the template library, for one kind of files and one audience: which templates stand in each, and
//! in what order they are shown.

use super::{
    library::{
        Page, Place, Read, category_name, default_category, is_hidden, kind_label, starter_text,
    },
    starters::{KINDS, STARTERS, Starter},
};
use crate::common::*;
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use ows_api::office::{
    TemplateTypeCreate, TemplateTypeCreateInput, TemplateTypeUpdate, TemplateTypeUpdateInput,
    template_type_list::Type,
};

/// A category as it is shown: one that was made, or one of the workspace's own that nobody changed yet.
#[derive(Clone)]
pub struct Category {
    made: Option<Type>,
    usual: Option<String>,
    position: i64,
}
impl Category {
    fn id(&self) -> String {
        match &self.made {
            Some(made) => made.id.clone(),
            None => format!("default:{}", self.usual.as_deref().unwrap_or_default()),
        }
    }
    fn name(&self, cx: &App) -> SharedString {
        match (&self.made, &self.usual) {
            (Some(made), _) => category_name(made, cx),
            (None, Some(usual)) => default_category(usual, cx),
            (None, None) => SharedString::default(),
        }
    }
    /// The name to keep where only the order changes: one of the workspace's own keeps the id its name is found by.
    fn kept_name(&self) -> String {
        let made = self.made.as_ref().map(|made| made.name.clone());
        made.or_else(|| self.usual.clone()).unwrap_or_default()
    }
    fn is_retired(&self) -> bool {
        self.made.as_ref().is_some_and(|made| made.archived)
    }
}
fn made<'a>(read: &'a Read, kind: &'a str, place: &'a Place) -> impl Iterator<Item = &'a Type> {
    read.access.types.iter().filter(move |one| {
        one.kind == kind && place.holds(Some(&one.scope), one.department_id.as_ref())
    })
}
fn starters(kind: &str) -> impl Iterator<Item = &'static Starter> + use<'_> {
    STARTERS.iter().filter(move |one| one.kind == kind)
}
/// The category a template was moved to, if any.
fn chosen<'a>(read: &'a Read, place: &'a Place, one: &'a Starter) -> Option<&'a Type> {
    made(read, one.kind, place).find(|category| {
        let ids = category.starter_ids.as_deref().unwrap_or_default();
        ids.iter().any(|id| id == one.id)
    })
}
fn categories(read: &Read, kind: &str, place: &Place) -> Vec<Category> {
    let mut all: Vec<_> = made(read, kind, place)
        .map(|one| Category {
            usual: one.default_category.clone(),
            position: one.position,
            made: Some(one.clone()),
        })
        .collect();
    let mut usual: Vec<&str> = vec![];
    for one in starters(kind) {
        if !usual.contains(&one.category) {
            usual.push(one.category);
        }
    }
    for (at, category) in usual.into_iter().enumerate() {
        if all.iter().any(|one| one.usual.as_deref() == Some(category)) {
            continue;
        }
        all.push(Category {
            made: None,
            usual: Some(category.to_owned()),
            // The workspace's own stand after what the organization puts first.
            position: 1000 + at as i64 * 10,
        });
    }
    all.sort_by_key(|one| one.position);
    all
}
fn holds(read: &Read, place: &Place, category: &Category, one: &Starter) -> bool {
    match chosen(read, place, one) {
        Some(chosen) => Some(&chosen.id) == category.made.as_ref().map(|made| &made.id),
        None => category.usual.as_deref() == Some(one.category),
    }
}

pub fn draw(board: &Page, read: &Read, place: &Place, cx: &mut Context<Page>) -> Parts {
    let kind = board.sheet.kind;
    let page = cx.weak_entity();
    let choose = Button::new("kind")
        .label(kind_label(kind, cx))
        .dropdown_caret(true)
        .named("kind")
        .dropdown_menu(move |mut menu, _, cx| {
            for one in KINDS {
                let page = page.clone();
                let item = PopupMenuItem::new(kind_label(one, cx))
                    .checked(one == kind)
                    .on_click(move |_, _, cx| {
                        let _ = page.update(cx, |board, cx| {
                            board.sheet.kind = one;
                            cx.notify();
                        });
                    });
                menu = menu.item(item);
            }
            menu
        });
    let mut parts = vec![div().child(choose).into_any_element()];
    let all = categories(read, kind, place);
    let last = all.len().saturating_sub(1);
    for (at, category) in all.iter().enumerate() {
        parts.push(draw_category(
            board,
            read,
            place,
            category,
            (at == 0, at == last),
            cx,
        ));
    }
    parts
}
fn draw_category(
    board: &Page,
    read: &Read,
    place: &Place,
    category: &Category,
    (is_first, is_last): (bool, bool),
    cx: &mut Context<Page>,
) -> AnyElement {
    let kind = board.sheet.kind;
    let id = category.made.as_ref().map(|made| made.id.clone());
    let own = starters(kind).filter(|one| holds(read, place, category, one));
    let own: Vec<_> = own.collect();
    let shared = read
        .shared
        .iter()
        .filter(|one| one.kind == kind && one.type_id == id);
    let shared: Vec<_> = shared.filter(|_| id.is_some()).collect();
    let count = own
        .iter()
        .filter(|one| !is_hidden(read, one, place))
        .count()
        + shared
            .iter()
            .filter(|one| one.status == "published")
            .count();
    let retired = category.is_retired();
    let origin = cx.text(if category.usual.is_some() {
        "admin.office.admin.library.defaultCategory"
    } else {
        "admin.office.admin.library.customCategory"
    });
    let count_said = cx.text_with(
        "admin.office.admin.library.count",
        &[("count", count.into())],
    );
    let lead = format!("{origin} \u{b7} {count_said}");
    let key = category.id();
    let mut back = vec![];
    if retired {
        let word = cx.text("admin.office.admin.library.retired");
        back.push(state(word, Tone::Look, cx).into_any_element());
    }
    for (may, up, icon, label) in [
        (!is_first, true, "arrow_upward", "admin.category.up"),
        (!is_last, false, "arrow_downward", "admin.category.down"),
    ] {
        if may {
            let one = category.clone();
            back.push(tool(
                format!("{icon} {key}"),
                icon,
                label,
                board,
                cx,
                move |board, window, cx| {
                    step(board, &one, up, window, cx);
                },
            ));
        }
    }
    let one = category.clone();
    let label = "admin.office.admin.library.edit";
    back.push(tool(
        format!("edit {key}"),
        "edit",
        label,
        board,
        cx,
        move |board, window, cx| {
            edit(board, Some(one.clone()), window, cx);
        },
    ));
    let one = category.clone();
    let (icon, label) = if retired {
        ("undo", "admin.office.admin.library.restore")
    } else {
        ("archive", "admin.office.admin.library.retire")
    };
    back.push(tool(
        format!("retire {key}"),
        icon,
        label,
        board,
        cx,
        move |board, window, cx| {
            turn(board, &one, window, cx);
        },
    ));
    let part = block(category.name(cx), Some(lead.into()), back, cx);
    if retired || count == 0 {
        let id = if retired { "retiredHint" } else { "emptyHint" };
        let hint = cx.text(&format!("admin.office.admin.library.{id}"));
        return part.child(quiet(hint, cx)).into_any_element();
    }
    let own = own.into_iter().map(|one| {
        let title = starter_text(one, "name", cx);
        if is_hidden(read, one, place) {
            let hidden = cx.text("admin.office.admin.library.hidden");
            return format!("{title} ({hidden})");
        }
        title.to_string()
    });
    let shared = shared.iter().map(|one| one.title.clone());
    let names: Vec<_> = shared.chain(own).collect();
    part.child(names.join(" \u{b7} ")).into_any_element()
}

/// Sends a change of a category. One of the workspace's own is made ours by the first change.
struct Change {
    name: Option<String>,
    position: Option<i64>,
    starters: Option<Vec<String>>,
    archived: Option<bool>,
}
fn save(
    api: &Api,
    category: Option<&Category>,
    kind: &str,
    place: &Place,
    change: Change,
) -> Answer<()> {
    if let Some(made) = category.and_then(|category| category.made.as_ref()) {
        api.call::<TemplateTypeUpdate>(&TemplateTypeUpdateInput {
            id: made.id.clone(),
            expected_version: made.version,
            name: change.name,
            position: change.position,
            starter_ids: change.starters,
            archived: change.archived,
        })?;
        return Ok(());
    }
    let position = change
        .position
        .or(category.map(|category| category.position));
    let kept = || category.map(Category::kept_name);
    api.call::<TemplateTypeCreate>(&TemplateTypeCreateInput {
        name: change.name.or_else(kept).unwrap_or_default(),
        position,
        starter_ids: change.starters,
        default_category: category.and_then(|category| category.usual.clone()),
        kind: kind.into(),
        archived: change.archived,
        scope: place.scope.clone(),
        department_id: place.department.clone(),
    })?;
    Ok(())
}
const SAVED: &str = "admin.office.admin.library.success";

/// Puts a category before the one above it, or after the one below.
fn step(
    board: &mut Page,
    category: &Category,
    up: bool,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let Some((read, place)) = now(board, cx) else {
        return;
    };
    let kind = board.sheet.kind;
    let all = categories(&read, kind, &place);
    let Some(at) = all.iter().position(|one| one.id() == category.id()) else {
        return;
    };
    let Some(other) =
        (if up { at.checked_sub(1) } else { Some(at + 1) }).and_then(|at| all.get(at))
    else {
        return;
    };
    let past = if up {
        other.position - 1
    } else {
        other.position + 1
    };
    let category = category.clone();
    board.act(SAVED, window, cx, move |api| {
        save(
            api,
            Some(&category),
            kind,
            &place,
            Change {
                name: None,
                position: Some(past.clamp(0, 9999)),
                starters: None,
                archived: None,
            },
        )
    });
}
/// What was read, and whom the page speaks of.
fn now(board: &Page, cx: &App) -> Option<(Read, Place)> {
    let read = board.read.ready()?.clone();
    let place = board.sheet.place(&read, cx)?;
    Some((read, Place::of(&place.value)))
}
fn turn(board: &mut Page, category: &Category, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let Some(audience) = board.sheet.place(read, cx) else {
        return;
    };
    let (kind, place) = (board.sheet.kind, Place::of(&audience.value));
    let retired = category.is_retired();
    let one = category.clone();
    let work = move |api: &Api| {
        save(
            api,
            Some(&one),
            kind,
            &place,
            Change {
                name: None,
                position: None,
                starters: None,
                archived: Some(!retired),
            },
        )
    };
    if retired {
        return board.act(SAVED, window, cx, work);
    }
    let words = (
        with(
            "admin.office.admin.library.retireTitle",
            "name",
            category.name(cx).to_string(),
            cx,
        ),
        with(
            "admin.office.admin.library.retireHint",
            "audience",
            audience.name.to_string(),
            cx,
        ),
        cx.text("admin.office.admin.library.retire"),
    );
    board.sure(words, true, SAVED, window, cx, work);
}
/// Makes a category, or changes one: its name, its place and the built-in templates that stand in it.
pub fn edit(
    board: &mut Page,
    category: Option<Category>,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let Some((read, place)) = now(board, cx) else {
        return;
    };
    let kind = board.sheet.kind;
    let id = category.as_ref().map(Category::id);
    let usual = category
        .as_ref()
        .and_then(|category| category.usual.clone());
    let own: Vec<String> = category
        .as_ref()
        .and_then(|category| category.made.as_ref()?.starter_ids.clone())
        .unwrap_or_default();
    // What stands here by itself cannot be taken away here, and what another category took is moved there.
    let free = starters(kind).filter(|one| match chosen(&read, &place, one) {
        Some(other) => Some(&other.id) == id.as_ref(),
        None => usual.as_deref() != Some(one.category),
    });
    let free = free.map(|one| {
        let under = default_category(one.category, cx).to_string();
        Choice::from((one.id, starter_text(one, "name", cx))).with(under)
    });
    let free: Vec<Choice> = free.collect();
    let shown: Vec<String> = free.iter().map(|one| one.value.clone()).collect();
    let name = category
        .as_ref()
        .map(|category| category.name(cx))
        .unwrap_or_default();
    let position = category.as_ref().map_or(0, |category| category.position);
    let hint = if usual.is_some() {
        "admin.office.admin.library.defaultHint"
    } else {
        "admin.office.admin.library.starterHint"
    };
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.office.admin.library.typeName", &name)
            .needed()
            .number(
                "position",
                "admin.office.admin.library.rank",
                Some(position),
            )
            .ticks("starters", "admin.library.starters", own.clone(), free)
            .note(hint);
    });
    let title = match category {
        Some(_) => "admin.office.admin.library.editCategory",
        None => "admin.office.admin.library.newCategory",
    };
    let ask = asking(title, "ui.save", cx).width(560.);
    board.ask(ask, form, SAVED, window, cx, move |api, given| {
        let written = given.text("name");
        // The name of one of the workspace's own is translated: it is kept by its id until someone writes another.
        let kept = category.as_ref().map(Category::kept_name);
        let name = if written == name.as_ref() {
            kept.unwrap_or(written)
        } else {
            written
        };
        let mut starters = given.many("starters");
        // A template that is gone from the workspace stays noted, as in the page.
        starters.extend(own.iter().filter(|id| !shown.contains(id)).cloned());
        save(
            api,
            category.as_ref(),
            kind,
            &place,
            Change {
                name: Some(name),
                position: given.whole("position").map(|at| at.clamp(0, 9999)),
                starters: Some(starters),
                archived: None,
            },
        )
    });
}

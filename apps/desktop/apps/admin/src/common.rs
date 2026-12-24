//! What the pages of the console are written with: the shared parts, and what they say and show in the same way.

pub use crate::{
    catalog::Made,
    known::Known,
    settings::{Scope, Settings},
};
pub use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement,
    SharedString, Styled, Window, div, prelude::*, px,
};
pub use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
pub use ows_client::{Api, CallError, api::Answer};
pub use ows_ui::{
    Named, Paints, Route, When, Words, Workspace,
    board::{
        Board, Body, Reading, Sheet, also, asking, asking_twice, counted, filling, first, lead,
        nothing, on, on_one, press, press_first, reading, with,
    },
    cards::{
        Tone, block, copied, copied_secret, covered, facts, figure, figures, front, line, lines,
        meter, note, shown_once, state, table, tell, words,
    },
    cells::{chip_in, two, who},
    files,
    form::{Choice, Form, Given, Making, choices},
    open,
    parts::{Ask, Parts, column, icon_button, quiet, row, symbol, toast},
    pick::Someone,
    records::{Batch, Records},
    workspace::open_in_browser,
};
pub use serde_json::Value;
use std::{fs::File, io, path::Path};

/// A moment of the workspace as a date and a time, or nothing.
pub fn when(ms: Option<f64>, cx: &App) -> SharedString {
    ms.map(|ms| cx.long(ms as i64)).unwrap_or_default()
}
/// The same for a moment the server writes as text, such as `2027-01-31T09:00:00Z`.
pub fn at(written: &str, cx: &App) -> SharedString {
    let at = written.parse::<jiff::Timestamp>();
    at.map(|at| cx.long(at.as_millisecond()))
        .unwrap_or_default()
}
pub fn day(ms: Option<f64>, cx: &App) -> SharedString {
    ms.map(|ms| cx.clock().date(ms as i64).into())
        .unwrap_or_default()
}

/// The choice that stands for all, before the others of a filter.
pub fn all_and(
    all: &str,
    choices: impl IntoIterator<Item = Choice>,
    cx: &App,
) -> Vec<(String, SharedString)> {
    let mut filter = vec![(String::new(), cx.text(all))];
    filter.extend(
        choices
            .into_iter()
            .map(|choice| (choice.value, choice.name)),
    );
    filter
}

/// What the settings of a page are headed with, where there are any the person may see.
pub fn managed(settings: &Entity<Settings>, cx: &App) -> Option<AnyElement> {
    (settings.read(cx).count(cx) > 0).then(|| {
        block(cx.text("admin.settings.of"), None, vec![], cx)
            .child(settings.clone())
            .into_any_element()
    })
}

/// The organization a change is meant for: the server refuses it where the person changed to another one meanwhile.
pub fn here(cx: &App) -> Option<String> {
    let here = Workspace::of(cx).me.workspace.as_ref();
    here.map(|here| here.id.clone())
}

/// Goes to another page of the console.
pub fn go(page: &str, window: &mut Window, cx: &mut App) {
    open(Route::of(["admin", "p", page]), window, cx);
}

/// What a page says when what it is about is no longer there.
pub fn gone(words: SharedString) -> CallError {
    CallError::Refused(Box::new(ows_client::api::Refused {
        code: "not_found".into(),
        message: words.into(),
        ..Default::default()
    }))
}

/// The head of a small table: its columns by their texts, and how wide each is where it does not share the rest.
pub fn heads(columns: &[(&str, Option<f32>)], cx: &App) -> Vec<(SharedString, Option<f32>)> {
    let columns = columns.iter();
    columns
        .map(|(label, width)| (cx.text(label), *width))
        .collect()
}

/// A secret that is shown once, in a dialog that goes only when the person is done with it.
pub fn secret(
    title: impl Into<SharedString>,
    lead: impl Into<SharedString>,
    secret: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) {
    let (lead, secret) = (lead.into(), secret.into());
    tell(
        title,
        520.,
        move |_, cx| shown_once(lead.clone(), secret.clone(), cx).into_any_element(),
        window,
        cx,
    );
}

/// Values to take along to another program, such as an address and an id, in a dialog. A secret among them is shown
/// this once, and `lead` says so.
pub fn handed(
    title: impl Into<SharedString>,
    lead: impl Into<SharedString>,
    values: Vec<(&'static str, &'static str, String)>,
    window: &mut Window,
    cx: &mut App,
) {
    let lead = lead.into();
    let values: Vec<_> = values
        .into_iter()
        .filter(|(.., value)| !value.is_empty())
        .map(|(id, label, value)| (id, cx.text(label), value))
        .collect();
    tell(
        title,
        600.,
        move |_, cx| {
            let values = values.iter().map(|(id, label, value)| {
                column().gap(px(4.)).child(quiet(label.clone(), cx)).child(
                    if id.contains("secret") {
                        copied_secret(*id, value.clone(), cx)
                    } else {
                        copied(*id, value.clone(), cx)
                    },
                )
            });
            column()
                .gap(px(14.))
                .child(quiet(lead.clone(), cx))
                .children(values)
                .into_any_element()
        },
        window,
        cx,
    );
}

/// A small button at the end of a line, which does something to what the line is about.
pub fn tool<S: Sheet>(
    id: impl Into<SharedString>,
    icon: &str,
    label: &str,
    board: &Board<S>,
    cx: &Context<Board<S>>,
    run: impl Fn(&mut Board<S>, &mut Window, &mut Context<Board<S>>) + 'static,
) -> AnyElement {
    let id = id.into();
    icon_button(id.clone(), icon, cx.text(label))
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| run(board, window, cx)))
        .named(id)
        .into_any_element()
}

/// Writes what is at an address of the workspace to a file, piece by piece.
pub fn save(api: &Api, address: &str, path: &Path) -> Answer<()> {
    let lost = |error: io::Error| CallError::Unreadable(error.to_string());
    let (_, mut content) = api.open(address)?;
    let mut file = File::create(path).map_err(lost)?;
    io::copy(&mut content, &mut file).map_err(lost)?;
    Ok(())
}

/// People and groups by their ids, as a field for people holds them.
pub fn whom(people: &[String], groups: &[String], cx: &App) -> Vec<Someone> {
    let people = people.iter();
    let people = people.map(|id| Someone::person(id.clone(), Known::person(id, cx)));
    let groups = groups.iter().map(|id| Someone {
        kind: "group".into(),
        ..Someone::person(id.clone(), Known::group(id, cx))
    });
    people.chain(groups).collect()
}
/// The other way round: who a field for people holds, the people and the groups apart.
pub fn people_and_groups(chosen: Vec<Someone>) -> (Vec<String>, Vec<String>) {
    let (groups, people): (Vec<_>, Vec<_>) =
        chosen.into_iter().partition(|one| one.kind == "group");
    let ids = |all: Vec<Someone>| all.into_iter().map(|one| one.id).collect();
    (ids(people), ids(groups))
}
/// Whom something is given to, in few words.
pub fn whom_in_short(everyone: bool, people: usize, groups: usize, cx: &App) -> SharedString {
    if everyone {
        return cx.text("admin.flows.connections.everyone");
    }
    if people + groups == 0 {
        return cx.text("admin.flows.connections.nobody");
    }
    let given = [
        ("people", people.to_string().into()),
        ("groups", groups.to_string().into()),
    ];
    cx.text_with("admin.flows.connections.some", &given)
}

/// The id of a file, of an address of it as the browser and the application write them, or as it is.
pub fn file_of(given: &str) -> String {
    let after = ["/d/", "#/open/", "?id=", "&id="].iter();
    let found = after.filter_map(|before| given.split_once(before));
    let id = found.map(|(_, id)| id).next().unwrap_or(given).trim();
    let ends = |letter: char| !(letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-'));
    id.split(ends).next().unwrap_or_default().to_owned()
}
#[cfg(test)]
mod tests {
    use super::file_of;

    #[test]
    fn a_file_is_known_by_its_id_and_by_its_address() {
        for given in [
            "budget-1",
            " budget-1 ",
            "https://work.example.com/#/open/budget-1?tab=2",
            "https://work.example.com/d/budget-1/edit",
            "https://work.example.com/open?x=1&id=budget-1",
        ] {
            assert_eq!(file_of(given), "budget-1", "{given}");
        }
    }
}

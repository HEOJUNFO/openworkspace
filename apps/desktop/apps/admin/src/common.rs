//! What the pages of the console are written with: the shared parts, and what they say and show in the same way.

pub use crate::{
    catalog::Made,
    known::Known,
    settings::{Scope, Settings, ask_api},
};
pub use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement,
    SharedString, Styled, Window, div, prelude::*, px,
};
pub use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
pub use ows_client::{Api, api::Answer};
pub use ows_ui::{
    Named, Paints, Route, When, Words, Workspace,
    board::{
        Board, Body, Reading, Sheet, also, asking, asking_twice, counted, filling, first, lead,
        nothing, on, on_one, press, press_first, reading, with,
    },
    cards::{
        Tone, block, copied, facts, figure, figures, front, line, lines, meter, note, shown_once,
        state, table, tell, words,
    },
    cells::{chip_in, two, who},
    files,
    form::{Choice, Form, Given, Making, choices},
    open,
    parts::{Ask, Parts, column, icon_button, quiet, row, symbol, toast},
    records::{Batch, Records},
    workspace::open_in_browser,
};
pub use serde_json::Value;

/// A moment of the workspace as a date and a time, or nothing.
pub fn when(ms: Option<f64>, cx: &App) -> SharedString {
    ms.map(|ms| cx.long(ms as i64)).unwrap_or_default()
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
pub fn gone(words: SharedString) -> ows_client::CallError {
    ows_client::CallError::Refused(Box::new(ows_client::api::Refused {
        code: "not_found".into(),
        message: words.into(),
        ..Default::default()
    }))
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
                column()
                    .gap(px(4.))
                    .child(quiet(label.clone(), cx))
                    .child(copied(id, value.clone(), cx))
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

//! Which apps the assistant reads and works in, and which model answers the person.

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, SharedString, Window, div};
use gpui_component::Disableable;
use ows_api::{
    copilot::{AppsStatus, AppsStatusInput, AppsStatusOutput},
    models::{
        KeyGet, KeyGetInput, KeyGetOutput, PersonalGet, PersonalGetInput, PersonalGetOutput,
        PersonalSet, PersonalSetInput, personal_set::Model,
    },
};
use ows_ui::{
    Route, Words, Workspace,
    board::{Board, Body, Reading, Sheet, press, reading},
    cards::{Tone, block, front, line, lines, note, state},
    parts::quiet,
    pick::choice_button,
    workspace::open_in_browser,
};
use serde_json::json;

pub struct Connected;

impl Sheet for Connected {
    type Read = AppsStatusOutput;
    const FOLLOWS: &'static [&'static str] = &["automation.connector.", "workspace.module."];

    fn read(&self, _: &Route, _: &App) -> Reading<AppsStatusOutput> {
        reading(|api| api.call::<AppsStatus>(&AppsStatusInput::default()))
    }
    fn title(&self, _: Option<&AppsStatusOutput>, cx: &App) -> SharedString {
        cx.text("copilot.bp29.apps.title")
    }

    fn draw(
        _: &Board<Self>,
        read: &AppsStatusOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let connected = read.apps.iter().filter(|app| app.connected);
        let rows = connected.map(|app| {
            let given = [("count", app.capabilities_count.into())];
            let actions = cx.text_with("copilot.own.actions", &given);
            line(Some(front("apps", cx)), &app.name, [actions], vec![], cx).into_any_element()
        });
        let rows: Vec<_> = rows.collect();
        let title = [("count", rows.len().into())];
        let title = cx.text_with("copilot.bp29.apps.connected", &title);
        let private = &read.private_ai;
        let restricted =
            private.allowed_models_restricted || !private.private_data_kinds.is_empty();
        let (bound, hint) = match restricted {
            true => ("privateBoundary", "privateHint"),
            false => ("orgIsolated", "orgHint"),
        };
        let connectors = [
            ("crm", read.connectors.crm.into()),
            ("code", read.connectors.code.into()),
        ];
        let connectors = cx.text_with("copilot.bp29.apps.connectors", &connectors);
        let me = &Workspace::of(cx).me;
        let admin = me
            .workspace
            .as_ref()
            .is_some_and(|one| one.role == "owner" || one.role == "admin");
        let mut actions = vec![];
        if admin {
            let manage =
                press("manage-connectors", "copilot.own.manage", cx).on_click(|_, _, cx| {
                    open_in_browser(&Route::of(["admin", "p", "automation.connectors"]), cx);
                });
            actions.push(manage.into_any_element());
        }
        Body::Parts(vec![
            block(
                cx.text(&format!("copilot.bp29.apps.{bound}")),
                Some(cx.text(&format!("copilot.bp29.apps.{hint}"))),
                vec![],
                cx,
            )
            .into_any_element(),
            block(title, None, vec![], cx)
                .child(lines(rows, cx))
                .into_any_element(),
            block(
                cx.text("copilot.settings.connected.organizationTitle"),
                Some(connectors),
                actions,
                cx,
            )
            .into_any_element(),
        ])
    }
}

pub struct Models;

pub struct Served {
    personal: PersonalGetOutput,
    key: Option<KeyGetOutput>,
}

impl Sheet for Models {
    type Read = Served;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<Served> {
        reading(|api| {
            Ok(Served {
                personal: api.call::<PersonalGet>(&PersonalGetInput::default())?,
                key: api.call::<KeyGet>(&KeyGetInput::default()).ok(),
            })
        })
    }
    fn title(&self, _: Option<&Served>, cx: &App) -> SharedString {
        cx.text("copilot.keys.title")
    }

    fn draw(
        board: &Board<Self>,
        read: &Served,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![chosen(&read.personal, cx)];
        let key = read
            .key
            .as_ref()
            .filter(|key| key.mode != "off" || key.saved);
        parts.extend(key.map(|key| own_key(board, key, cx)));
        Body::Parts(parts)
    }
}

/// The model the organization offers that answers the person, and what each use is served by.
fn chosen(read: &PersonalGetOutput, cx: &mut Context<Board<Models>>) -> AnyElement {
    let own = read.model.as_ref();
    let own = own.map(|model| (model.connection.clone(), model.model.clone()));
    let mut choices = vec![(None, cx.text("copilot.keys.default"))];
    choices.extend(read.choices.iter().map(|choice| {
        let name = format!("{} \u{00b7} {}", choice.name, choice.connection_name);
        let model = (choice.connection.clone(), choice.model.clone());
        (Some(model), name.into())
    }));
    let (version, view) = (read.version, cx.entity());
    let choice = match read.allowed {
        true => choice_button("model", &own, choices, move |model, window, cx| {
            let input = PersonalSetInput {
                model: model.map(|(connection, model)| Model { connection, model }),
                expected_version: Some(version),
            };
            view.update(cx, |board, cx| {
                board.act("copilot.own.modelSaved", window, cx, move |api| {
                    api.call::<PersonalSet>(&input)
                });
            });
        })
        .into_any_element(),
        false => quiet(cx.text("copilot.read.locked"), cx).into_any_element(),
    };
    let uses = read.uses.iter().map(|one| {
        let served = one
            .serving
            .as_ref()
            .map(|model| SharedString::from(&model.model));
        let served = served.or_else(|| one.notice.as_ref().map(SharedString::from));
        let tone = if one.own { Tone::Good } else { Tone::Plain };
        let back = served.map(|served| state(served, tone, cx).into_any_element());
        line(None, &one.label, [], back.into_iter().collect(), cx).into_any_element()
    });
    let uses = lines(uses.collect(), cx);
    block(
        cx.text("copilot.keys.enterprise"),
        Some(cx.text("copilot.own.modelLead")),
        vec![choice],
        cx,
    )
    .child(uses)
    .into_any_element()
}

/// The person's own key. It is entered in the browser alone: a key is typed nowhere else.
fn own_key(
    board: &Board<Models>,
    key: &KeyGetOutput,
    cx: &mut Context<Board<Models>>,
) -> AnyElement {
    let sources = key.sources.iter();
    let sources = sources.map(|source| cx.text(&format!("copilot.keys.{source}")).to_string());
    let sources = [("apps", sources.collect::<Vec<_>>().join(", ").into())];
    let reach = match key.mode.as_str() {
        "off" => cx.text("copilot.keys.suspended"),
        "custom" => cx.text_with("copilot.keys.custom", &sources),
        mode => cx.text(&format!("copilot.keys.{mode}")),
    };
    let bound = key.active.as_ref().map(|active| {
        let provider = key.providers.iter().find(|one| one.id == active.preset);
        let provider = provider.map_or(&active.preset, |provider| &provider.name);
        let given = [("name", provider.into()), ("model", (&active.model).into())];
        div().child(cx.text_with("copilot.keys.bound", &given))
    });
    let mut actions = vec![];
    if key.saved {
        let clear = press("clear-key", "copilot.keys.clear", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| {
                let ask = (
                    cx.text("copilot.keys.clear"),
                    cx.text("copilot.own.clearKey.lead"),
                    cx.text("copilot.keys.clear"),
                );
                board.sure(ask, true, "copilot.own.keyRemoved", window, cx, |api| {
                    api.call_value("models.key.set", &json!({ "credential": null }))
                });
            }));
        actions.push(clear.into_any_element());
    }
    if key.mode != "off" {
        let enter = press("enter-key", "copilot.own.enterKey", cx)
            .on_click(|_, _, cx| open_in_browser(&Route::of(["agent", "models"]), cx));
        actions.push(enter.into_any_element());
    }
    block(cx.text("copilot.keys.personal"), Some(reach), actions, cx)
        .children(bound)
        .child(note("info", cx.text("copilot.keys.hint"), Tone::Plain, cx))
        .into_any_element()
}

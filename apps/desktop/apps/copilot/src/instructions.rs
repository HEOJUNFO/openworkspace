//! How the agent answers the person: the name, the language, the style and the instructions, each with where it comes
//! from. A file, `agent.md`, holds the same and can be read in and written out.

use gpui::{App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use gpui_component::Disableable;
use ows_api::copilot::{
    ProfileRead, ProfileReadInput, ProfileReadOutput, ProfileUpdate, ProfileUpdateInput,
    ProfileUpdateOutput, profile_read::Name, profile_update::Items,
};
use ows_client::Api;
use ows_ui::{
    Route, Words,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, lines, note},
    files,
    form::{Choice, Form, choices},
    parts::{Ask, column, quiet, toast, toast_note},
};

const STYLES: [&str; 5] = ["balanced", "concise", "detailed", "friendly", "formal"];
const FILE: &str = "agent.md";

#[derive(Default)]
pub struct Instructions {
    /// What of the last change did not take effect, and why.
    left: Vec<SharedString>,
}

/// The four things with what holds.
fn items(read: &ProfileReadOutput) -> [(&'static str, Option<&Name>); 4] {
    let items = &read.profile.items;
    [
        ("name", items.name.as_ref()),
        ("language", items.language.as_ref()),
        ("style", items.style.as_ref()),
        ("instructions", items.instructions.as_ref()),
    ]
}

impl Sheet for Instructions {
    type Read = ProfileReadOutput;
    const FOLLOWS: &'static [&'static str] = &["copilot.profile."];

    fn read(&self, _: &Route, _: &App) -> Reading<ProfileReadOutput> {
        reading(|api| api.call::<ProfileRead>(&ProfileReadInput::default()))
    }
    fn title(&self, _: Option<&ProfileReadOutput>, cx: &App) -> SharedString {
        cx.text("copilot.settings.tab.profile")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.profile.intro"))
    }

    fn draw(
        board: &Board<Self>,
        read: &ProfileReadOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![];
        if let Some(policy) = &read.profile.policy {
            let text = div().child(SharedString::from(policy.text.clone().unwrap_or_default()));
            let title = cx.text("copilot.profile.policy");
            parts.push(
                block(title, None, vec![], cx)
                    .child(text)
                    .into_any_element(),
            );
        }
        let left = board.sheet.left.iter();
        parts
            .extend(left.map(|text| note("info", text.clone(), Tone::Look, cx).into_any_element()));
        let rows = items(read).into_iter().filter_map(|(id, item)| {
            let item = item?;
            let value = match (id, &item.value) {
                ("style", Some(style)) => cx.text(&format!("copilot.profile.style.{style}")),
                ("language", None) => cx.text("copilot.profile.languagePlaceholder"),
                (_, Some(value)) => value.into(),
                (_, None) => "\u{2013}".into(),
            };
            let source = match &item.locked {
                Some(reason) => {
                    cx.text_with("copilot.profile.locked", &[("reason", reason.into())])
                }
                None => cx.text(&format!("copilot.profile.source.{}", item.source)),
            };
            let words = column()
                .gap(px(2.))
                .child(div().whitespace_normal().child(value))
                .child(quiet(source, cx));
            Some(
                column()
                    .w_full()
                    .py(px(10.))
                    .gap(px(2.))
                    .child(quiet(cx.text(&format!("copilot.profile.{id}")), cx))
                    .child(words)
                    .into_any_element(),
            )
        });
        let rows = lines(rows.collect(), cx);
        let change = press_first("change-instructions", "copilot.own.change", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| change(board, window, cx)));
        let title = cx.text("copilot.profile.title");
        let import = press("import-instructions", "copilot.profile.import", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|board, _, window, cx| import(board, window, cx)));
        let export = press("export-instructions", "copilot.profile.export", cx)
            .on_click(cx.listener(|board, _, window, cx| export(board, window, cx)));
        let actions = vec![
            import.into_any_element(),
            export.into_any_element(),
            change.into_any_element(),
        ];
        parts.push(
            block(title, None, actions, cx)
                .child(rows)
                .into_any_element(),
        );
        Body::Parts(parts)
    }
}

/// Says that it was saved, and keeps on screen what was not.
fn changed(
    board: &mut Board<Instructions>,
    answer: ProfileUpdateOutput,
    window: &mut Window,
    cx: &mut Context<Board<Instructions>>,
) {
    let skipped = answer.skipped.iter().map(|one| {
        let item = cx.text(&format!("copilot.profile.{}", one.item));
        let given = [
            ("item", item.to_string().into()),
            ("reason", (&one.reason).into()),
        ];
        cx.text_with("copilot.profile.skipped", &given)
    });
    let problems = answer.problems.iter().map(SharedString::from);
    board.sheet.left = skipped.chain(problems).collect();
    toast(cx.text("copilot.profile.saved"), window, cx);
}

fn change(
    board: &mut Board<Instructions>,
    window: &mut Window,
    cx: &mut Context<Board<Instructions>>,
) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let own = &read.profile.person;
    let own = [&own.name, &own.language, &own.style, &own.instructions];
    let own = own.map(|value| value.clone().unwrap_or_default());
    // What the organization locked is not asked for.
    let free = items(read).map(|(_, item)| item.is_none_or(|item| item.locked.is_none()));
    let before = own.clone();
    let form = Form::new(window, cx, |form| {
        if free[0] {
            form.line("name", "copilot.profile.name", &own[0]);
        }
        if free[1] {
            let hint = form.app().text("copilot.profile.languagePlaceholder");
            form.line("language", "copilot.profile.language", &own[1])
                .hint(hint);
        }
        if free[2] {
            let inherit = form.app().text("copilot.profile.style.inherit");
            let mut styles = vec![Choice::from((String::new(), inherit.to_string()))];
            styles.extend(choices("copilot.profile.style.", STYLES, form.app()));
            form.one("style", "copilot.profile.style", &own[2], styles);
        }
        if free[3] {
            let hint = form.app().text("copilot.profile.instructionsPlaceholder");
            form.lines("instructions", "copilot.profile.instructions", &own[3])
                .hint(hint);
        }
    });
    let ask = Ask::new(
        cx.text("copilot.profile.title"),
        cx.text("copilot.profile.save"),
    )
    .width(560.);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        move |api, given| {
            // Only what is different is sent. An emptied field gives the item back to the organization.
            let item = |at: usize, name: &str| {
                let value = given.some(name).map(|value| value.trim().to_owned());
                let same = value.clone().unwrap_or_default() == before[at];
                (free[at] && !same).then_some(value)
            };
            api.call::<ProfileUpdate>(&ProfileUpdateInput {
                scope: "person".into(),
                markdown: None,
                items: Some(Items {
                    name: item(0, "name"),
                    language: item(1, "language"),
                    style: item(2, "style"),
                    instructions: item(3, "instructions"),
                }),
            })
        },
        changed,
    );
}

fn import(_: &mut Board<Instructions>, window: &mut Window, cx: &mut Context<Board<Instructions>>) {
    files::choose(false, window, cx, |board, paths, window, cx| {
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return toast_note(cx.text("copilot.own.unreadable"), window, cx);
        };
        let input = ProfileUpdateInput {
            scope: "person".into(),
            markdown: Some(text),
            items: None,
        };
        let work = move |api: &Api| api.call::<ProfileUpdate>(&input);
        board.act_then(window, cx, work, changed);
    });
}

fn export(_: &mut Board<Instructions>, window: &mut Window, cx: &mut Context<Board<Instructions>>) {
    files::place(FILE, window, cx, |board, path, window, cx| {
        let text = board
            .read
            .ready()
            .and_then(|read| read.markdown.person.clone());
        let written = std::fs::write(&path, text.unwrap_or_default()).is_ok();
        let said = if written { "exported" } else { "unwritable" };
        toast(cx.text(&format!("copilot.own.{said}")), window, cx);
    });
}

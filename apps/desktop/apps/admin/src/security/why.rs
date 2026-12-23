//! Security, Access: whether a person may do something with a file, and every reason why.

use crate::common::*;
use ows_api::admin::{
    AccessExplain, AccessExplainInput, AccessExplainOutput as Answered,
    access_explain::{Open, Reason},
};
use ows_ui::parts::empty;

pub struct Why {
    /// What was asked last: the person, by id and by name, and the file.
    person: Option<ows_ui::pick::Someone>,
    file: String,
    answer: Option<Answered>,
}
impl Made for Why {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self {
            person: None,
            file: String::new(),
            answer: None,
        }
    }
}
fn ask(board: &mut Board<Why>, window: &mut Window, cx: &mut Context<Board<Why>>) {
    let (person, file) = (board.sheet.person.clone(), board.sheet.file.clone());
    let form = Form::new(window, cx, |form| {
        let hint = form.app().text("admin.access.fileHint");
        form.people("person", "admin.access.person", |people| {
            people.one().having(person.into_iter().collect())
        })
        .needed()
        .line("file", "admin.access.file", &file)
        .needed()
        .hint(hint);
    });
    let words = asking("admin.access.title", "admin.access.explain", cx);
    let work = |api: &Api, given: &Given| {
        let person = given.people("person").into_iter().next();
        let file = file_of(&given.text("file"));
        let user = person
            .as_ref()
            .map(|person| person.id.clone())
            .unwrap_or_default();
        let input = AccessExplainInput {
            user,
            file: file.clone(),
        };
        Ok((person, file, api.call::<AccessExplain>(&input)?))
    };
    board.ask_then(words, form, window, cx, work, |board, found, _, cx| {
        let (person, file, answer) = found;
        board.sheet = Why {
            person,
            file,
            answer: Some(answer),
        };
        cx.notify();
    });
}
impl Sheet for Why {
    type Read = ();
    const FOLLOWS: &'static [&'static str] = &[];

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        reading(|_| Ok(()))
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.page.console.access")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.access.lead"))
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![first("explain", "admin.why.ask", cx, ask)]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let Some(answer) = &board.sheet.answer else {
            let none = cx.text("admin.why.none");
            return Body::Whole(empty("policy", none, None, cx).into_any_element());
        };
        Body::Parts(vec![
            draw_actions(answer, cx),
            draw_settings(answer, cx),
            draw_reasons(
                "admin.access.protection",
                "admin.access.noProtection",
                &answer.more,
                cx,
            ),
            draw_reasons(
                "admin.access.revocations",
                "admin.access.noRevocations",
                &answer.revocations,
                cx,
            ),
        ])
    }
}
fn said(reason: &Reason, cx: &App) -> String {
    let kind = cx.text(&format!("admin.access.kind.{}", reason.kind));
    let at = when(reason.at, cx);
    format!("{kind} {} {at}", reason.message).trim().to_owned()
}
fn draw_actions(answer: &Answered, cx: &App) -> AnyElement {
    let person = &answer.person;
    let name = person.name.clone().unwrap_or_else(|| person.id.clone());
    let title = with("admin.access.answer", "person", name, cx);
    let role = match &answer.role {
        Some(_) if answer.owner => cx.text("admin.access.owner"),
        Some(role) => {
            let named = cx.language().text_if(&format!("admin.why.role.{role}"));
            let role = named.map_or_else(|| role.clone(), |named| named.to_string());
            with("admin.access.role", "role", role, cx)
        }
        None => cx.text("admin.access.noRole"),
    };
    let file = answer
        .file
        .name
        .clone()
        .unwrap_or_else(|| answer.file.id.clone());
    let actions = &answer.actions;
    let rows = [
        ("open", &actions.open),
        ("change", &actions.change),
        ("download", &actions.download),
        ("share", &actions.share),
    ];
    let rows = rows.map(|(action, found): (&str, &Open)| {
        let (words_of, tone) = if found.allowed {
            ("admin.access.yes", Tone::Good)
        } else {
            ("admin.access.no", Tone::Bad)
        };
        let reasons = found.reasons.iter().map(|reason| words(said(reason, cx)));
        vec![
            words(cx.text(&format!("admin.access.action.{action}"))),
            state(cx.text(words_of), tone, cx).into_any_element(),
            column().gap(px(4.)).children(reasons).into_any_element(),
        ]
    });
    let columns = [
        ("admin.access.action", Some(150.)),
        ("admin.access.allowed", Some(100.)),
        ("admin.access.reasons", None),
    ];
    block(
        title,
        Some(format!("{file} \u{b7} {role}").into()),
        vec![],
        cx,
    )
    .child(table(heads(&columns, cx), rows.into(), cx))
    .into_any_element()
}
fn draw_settings(answer: &Answered, cx: &App) -> AnyElement {
    let rows = answer.settings.iter().map(|setting| {
        let of = |field: &str| match setting.get(field) {
            Some(Value::String(words)) => words.clone(),
            Some(Value::Null) | None => String::new(),
            Some(value) => value.to_string(),
        };
        let mut from = of("from");
        let place = of("where");
        if !place.is_empty() {
            from = format!("{from} ({place})");
        }
        if setting.get("locked").and_then(Value::as_bool) == Some(true) {
            from = format!("{from} \u{b7} {}", cx.text("admin.access.locked"));
        }
        let key = of("key");
        let named = crate::settings::find(&key, cx);
        let named = named.map(|setting| crate::settings::value::label(&setting, cx));
        vec![
            words(named.unwrap_or_else(|| key.into())),
            words(of("value")),
            words(from),
        ]
    });
    let columns = [
        ("admin.access.setting", None),
        ("admin.access.value", Some(140.)),
        ("admin.access.from", None),
    ];
    block(cx.text("admin.access.settings"), None, vec![], cx)
        .child(table(heads(&columns, cx), rows.collect(), cx))
        .into_any_element()
}
fn draw_reasons(title: &str, none: &str, reasons: &[Reason], cx: &App) -> AnyElement {
    let part = block(cx.text(title), None, vec![], cx);
    if reasons.is_empty() {
        return part.child(quiet(cx.text(none), cx)).into_any_element();
    }
    part.children(reasons.iter().map(|reason| words(said(reason, cx))))
        .into_any_element()
}

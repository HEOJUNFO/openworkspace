//! Reporting, Operations: what the server runs on, what it cannot do, and where the providers keep and compute data.

use crate::{common::*, settings::value};
use ows_api::region::{
    OperationsGet, OperationsGetInput, OperationsGetOutput as Report,
    operations_get::{Check, PendingItem as Pending, Provider},
};

pub struct Operations;
impl Made for Operations {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

impl Sheet for Operations {
    type Read = Report;
    const FOLLOWS: &'static [&'static str] = &[admin!("deployment.setting"), "region."];

    fn read(&self, _: &Route, _: &App) -> Reading<Report> {
        reading(|api| api.call::<OperationsGet>(&OperationsGetInput {}))
    }
    fn title(&self, _: Option<&Report>, cx: &App) -> SharedString {
        cx.text("admin.operations.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.operations.lead"))
    }
    fn draw(
        _: &Board<Self>,
        report: &Report,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        Body::Parts(vec![
            draw_checks(&report.checks, cx),
            draw_runtime(report, cx),
            draw_pending(&report.pending, cx),
            draw_providers(&report.providers, cx),
            draw_languages(report, cx),
        ])
    }
}
fn draw_checks(checks: &[Check], cx: &App) -> AnyElement {
    let columns = [
        ("admin.operations.check", Some(190.)),
        ("admin.operations.state", Some(110.)),
        ("admin.operations.affects", Some(120.)),
        ("admin.operations.says", None),
    ];
    let rows = checks.iter().map(|check| {
        let key = format!("admin.operations.check.{}", check.id);
        let name = cx.text(&key);
        let name = if name == key {
            check.id.clone().into()
        } else {
            name
        };
        let tone = match check.state.as_str() {
            "ok" => Tone::Good,
            "degraded" => Tone::Look,
            _ => Tone::Bad,
        };
        vec![
            words(name),
            chip_in(
                cx.text(&format!("admin.operations.state.{}", check.state)),
                tone,
                cx,
            ),
            words(cx.text(&format!("admin.operations.affects.{}", check.affects))),
            words(check.message.clone()),
        ]
    });
    let rows = rows.collect();
    block(cx.text("admin.operations.checks"), None, vec![], cx)
        .child(table(heads(&columns, cx), rows, cx))
        .into_any_element()
}
fn draw_runtime(report: &Report, cx: &App) -> AnyElement {
    let (runtime, zones) = (&report.runtime, &report.time_zones);
    let known = |value: &Option<String>| match value {
        Some(value) => value.clone().into(),
        None => cx.text("admin.operations.unknown"),
    };
    let mut icu = known(&runtime.icu).to_string();
    if !runtime.full_icu {
        icu = format!("{icu} ({})", cx.text("admin.operations.smallIcu"));
    }
    let given = [
        ("release", zones.tzdb.clone().into()),
        ("zones", zones.zones.into()),
    ];
    let fonts = if report.fonts.managed {
        report.fonts.families.join(", ").into()
    } else {
        cx.text("admin.operations.noFonts")
    };
    let rows = vec![
        (
            cx.text("admin.operations.region"),
            report.region.id.clone().into(),
        ),
        ("Node.js".into(), runtime.node.clone().into()),
        ("ICU".into(), icu.into()),
        ("Unicode".into(), known(&runtime.unicode)),
        ("CLDR".into(), known(&runtime.cldr)),
        (
            cx.text("admin.operations.tzdb"),
            cx.text_with("admin.operations.zones", &given),
        ),
        (cx.text("admin.operations.fonts"), fonts),
    ];
    block(cx.text("admin.operations.runtime"), None, vec![], cx)
        .child(facts(rows, cx))
        .into_any_element()
}
fn draw_pending(pending: &[Pending], cx: &App) -> AnyElement {
    let rows = pending.iter().map(|setting| {
        let settings = Known::of(cx).settings.ready();
        let known = settings.and_then(|all| all.iter().find(|one| one.key == setting.key));
        let name = known.map_or_else(
            || setting.label.clone().into(),
            |known| value::label(known, cx),
        );
        line(None, name, [setting.key.clone().into()], vec![], cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let none = rows
        .is_empty()
        .then(|| quiet(cx.text("admin.operations.nonePending"), cx));
    block(cx.text("admin.operations.pending"), None, vec![], cx)
        .children(none)
        .child(lines(rows, cx))
        .into_any_element()
}
fn draw_providers(providers: &[Provider], cx: &App) -> AnyElement {
    let card = block(cx.text("admin.operations.providers"), None, vec![], cx);
    if providers.is_empty() {
        let words = cx.text("admin.operations.noProviders");
        return card.child(quiet(words, cx)).into_any_element();
    }
    let columns = [
        ("admin.operations.provider", None),
        ("admin.operations.kind", Some(100.)),
        ("admin.operations.providerRegion", Some(170.)),
        ("admin.operations.does", Some(150.)),
        ("admin.operations.policy", Some(110.)),
    ];
    let rows = providers.iter().map(|provider| {
        let mut region = match &provider.region {
            Some(region) => region.clone(),
            None => cx.text("admin.operations.notDeclared").to_string(),
        };
        if provider.private {
            region = format!("{region}, {}", cx.text("admin.operations.private"));
        }
        let does = [
            provider
                .stores
                .then(|| cx.text("admin.operations.stores").to_string()),
            provider
                .processes
                .then(|| cx.text("admin.operations.processes").to_string()),
        ];
        let does: Vec<_> = does.into_iter().flatten().collect();
        let (allowed, tone) = if provider.allowed {
            ("admin.operations.allowed", Tone::Good)
        } else {
            ("admin.operations.notAllowed", Tone::Bad)
        };
        vec![
            two(provider.name.clone(), provider.id.clone(), cx),
            words(provider.kind.clone()),
            words(region),
            words(does.join(", ")),
            chip_in(cx.text(allowed), tone, cx),
        ]
    });
    let rows = rows.collect();
    card.child(table(heads(&columns, cx), rows, cx))
        .into_any_element()
}
/// Which texts the page itself lacks only the page can say; what the server has stands here.
fn draw_languages(report: &Report, cx: &App) -> AnyElement {
    let columns = [
        ("admin.operations.language", None),
        ("admin.operations.texts", Some(220.)),
        ("admin.operations.formats", Some(140.)),
    ];
    let rows = report.languages.iter().map(|language| {
        let texts = if language.texts == "fallback" {
            "admin.operations.fallback"
        } else {
            "admin.operations.ownTexts"
        };
        let formats = if language.formats {
            "admin.operations.yes"
        } else {
            "admin.operations.no"
        };
        vec![
            two(language.name.clone(), language.tag.clone(), cx),
            words(cx.text(texts)),
            words(cx.text(formats)),
        ]
    });
    let rows = rows.collect();
    block(cx.text("admin.operations.languages"), None, vec![], cx)
        .child(table(heads(&columns, cx), rows, cx))
        .into_any_element()
}

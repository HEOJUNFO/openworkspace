//! How content is searched: the index beside the database or the one of an outside cluster, and what reads scans.

use super::{Page, Whole};
use crate::{common::*, settings::find};
use ows_api::knowledge::{
    OcrTest, OcrTestInput, SearchRebuild, SearchRebuildInput, SearchbackendStatusOutput as Backend,
    SearchbackendTest, SearchbackendTestInput,
};

/// What PaddleOCR publishes of its models: the accuracy over all, over the text of screens, and the time for a page.
const MODELS: [(&str, f64, f64, i64); 3] = [
    ("Tiny", 0.735, 0.712, 200),
    ("Small", 0.813, 0.797, 590),
    ("Medium", 0.832, 0.825, 1400),
];

/// The settings of what reads scans. Which of them matter follows from the way that is chosen.
pub struct Reads {
    mode: Entity<Settings>,
    here: Entity<Settings>,
    outside: Entity<Settings>,
}
impl Reads {
    pub fn new(window: &mut Window, cx: &mut Context<Page>) -> Self {
        const OUTSIDE: &[&str] = &[
            "knowledge.ocrUrl",
            "knowledge.ocrRegion",
            "knowledge.ocrCredential",
        ];
        Self {
            mode: Settings::named(&["knowledge.ocrMode"], window, cx),
            here: Settings::named(&["knowledge.ocrLocalTier"], window, cx),
            outside: Settings::named(OUTSIDE, window, cx),
        }
    }
}
/// The way scans are read now. A deployment from before the choice of a way keeps the switch it had.
fn mode(cx: &App) -> &'static str {
    let Some(setting) = find("knowledge.ocrMode", cx) else {
        return "off";
    };
    let before = find("knowledge.ocrEnabled", cx);
    let was_on = before.is_some_and(|before| before.effective.value == Some(Value::Bool(true)));
    let never_chosen = setting.effective.source == "default" && setting.own.is_none();
    match setting.effective.value.as_ref().and_then(Value::as_str) {
        _ if never_chosen && was_on => "remote",
        Some("remote") => "remote",
        Some("local") => "local",
        _ => "off",
    }
}

pub fn draw(board: &Page, read: &Whole, cx: &mut Context<Page>) -> Parts {
    vec![draw_index(&read.backend, cx), draw_reading(board, cx)]
}
fn draw_index(backend: &Backend, cx: &mut Context<Page>) -> AnyElement {
    let mut actions = vec![also(
        "refresh",
        "admin.searchBackend.refresh",
        cx,
        |board, _, cx| {
            board.again(cx);
        },
    )];
    if Known::is_deployment(cx) {
        actions.push(also(
            "test",
            "admin.searchBackend.test",
            cx,
            |board, window, cx| {
                let work = |api: &Api| api.call::<SearchbackendTest>(&SearchbackendTestInput {});
                board.act_then(window, cx, work, |_, answer, window, cx| {
                    let id = format!("admin.searchBackend.result.{}", answer.state);
                    toast(cx.text(&id), window, cx);
                });
            },
        ));
    }
    let title = cx.text("admin.searchBackend.title");
    let part = block(title, None, actions, cx);
    let outside = backend.enabled.then(|| {
        let (id, tone) = match () {
            () if !backend.configured => ("admin.searchBackend.missing", Tone::Look),
            () if backend.current => ("admin.searchBackend.current", Tone::Good),
            () => ("admin.searchBackend.sync", Tone::Look),
        };
        note("dns", cx.text(id), tone, cx)
    });
    let local = backend.local.as_ref().map(|local| {
        let given = [
            ("docs", local.docs.into()),
            ("lag", local.lag.into()),
            ("bytes", local.disk_bytes.into()),
        ];
        let mut back = vec![];
        if local.state != "fallback_database" && local.state != "catching_up" {
            back.push(also("rebuild", "admin.searchBackend.rebuild", cx, rebuild));
        }
        let state = cx.text(&format!("admin.searchBackend.{}", local.state));
        let figures = cx.text_with("admin.searchBackend.statistics", &given);
        line(None, state, [figures], back, cx)
    });
    part.children(outside).children(local).into_any_element()
}
fn rebuild(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let words = (
        cx.text("admin.knowledge.rebuildTitle"),
        cx.text("admin.knowledge.rebuildLead"),
        cx.text("admin.searchBackend.rebuild"),
    );
    board.sure(
        words,
        false,
        "admin.knowledge.rebuilding",
        window,
        cx,
        |api| api.call::<SearchRebuild>(&SearchRebuildInput {}),
    );
}
fn draw_reading(board: &Page, cx: &mut Context<Page>) -> AnyElement {
    let (mode, runs_it) = (mode(cx), Known::is_deployment(cx));
    let mut actions = vec![];
    if runs_it && mode != "off" {
        actions.push(also(
            "read-test",
            "admin.ocr.test",
            cx,
            move |board, window, cx| {
                let work = |api: &Api| api.call::<OcrTest>(&OcrTestInput {});
                board.act_then(window, cx, work, move |_, answer, window, cx| {
                    let id = match (answer.state.as_str(), mode) {
                        ("ready", "local") => "admin.ocr.localReady",
                        ("ready", _) => "admin.ocr.ready",
                        ("not_configured", "local") => "admin.ocr.localMissing",
                        ("not_configured", _) => "admin.ocr.missing",
                        _ => "admin.ocr.failed",
                    };
                    toast(cx.text(id), window, cx);
                });
            },
        ));
    }
    let reads = &board.sheet.reads;
    let part = block(cx.text("admin.ocr.title"), None, actions, cx);
    let part = part.child(reads.mode.clone());
    match mode {
        "local" => part.child(reads.here.clone()).child(draw_models(cx)),
        "remote" if runs_it => part.child(reads.outside.clone()),
        _ => part,
    }
    .into_any_element()
}
fn draw_models(cx: &App) -> AnyElement {
    let columns = [
        ("admin.ocr.model", None),
        ("admin.ocr.overall", Some(150.)),
        ("admin.ocr.screen", Some(130.)),
        ("admin.ocr.time", Some(110.)),
    ];
    let share = |share: f64| words(format!("{:.1}%", share * 100.));
    let rows = MODELS.iter().map(|(name, overall, screen, time)| {
        vec![
            words(*name),
            share(*overall),
            share(*screen),
            words(time.to_string()),
        ]
    });
    let title = cx.text("admin.ocr.reference");
    let lead = cx.text("admin.ocr.benchmark");
    block(title, Some(lead), vec![], cx)
        .child(table(heads(&columns, cx), rows.collect(), cx))
        .into_any_element()
}

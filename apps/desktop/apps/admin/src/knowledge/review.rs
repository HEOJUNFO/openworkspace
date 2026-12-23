//! Beside the terms: what a draft or an earlier version changes, before it is published for everyone.

use crate::common::*;
use gpui_component::ActiveTheme;
use ows_api::knowledge::{
    OntologyChange, OntologyChangeInput, OntologyPreview, OntologyPreviewInput,
    OntologyPreviewOutput as Changes, OntologySettings, OntologySettingsInput,
    OntologySettingsOutput as Mappings, ontology_preview::Sample,
};

pub struct Review {
    changes: Changes,
    /// The earlier version this is of, or nothing for the draft.
    version: Option<i64>,
}
impl Review {
    pub fn of(api: &Api, input: OntologyPreviewInput) -> Answer<Self> {
        let version = input.version;
        let changes = api.call::<OntologyPreview>(&input)?;
        Ok(Self { changes, version })
    }
}
impl Sheet for Review {
    type Read = Mappings;

    fn read(&self, _: &Route, _: &App) -> Reading<Mappings> {
        reading(|api| api.call::<OntologySettings>(&OntologySettingsInput {}))
    }
    fn title(&self, _: Option<&Mappings>, cx: &App) -> SharedString {
        cx.text("admin.mappings.impact")
    }
    fn draw(
        board: &Board<Self>,
        now: &Mappings,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Self { changes, version } = &board.sheet;
        let mut parts = vec![];
        let kinds = [
            ("admin.mappings.added", &changes.added),
            ("admin.mappings.changed", &changes.changed),
            ("admin.mappings.removed", &changes.removed),
        ];
        for (label, terms) in kinds {
            if !terms.is_empty() {
                parts.push(words(with(label, "items", terms.join(", "), cx)));
            }
        }
        let same = parts.is_empty();
        if same {
            parts.push(quiet(cx.text("admin.mappings.same"), cx).into_any_element());
        }
        if let Some(flows) = changes.flows.as_ref().filter(|flows| !flows.is_empty()) {
            let links = flows.iter().map(|flow| {
                let id = flow.id.clone();
                let link = Button::new(SharedString::from(format!("flow {id}")))
                    .link()
                    .label(flow.name.clone());
                let link = link.on_click(move |_, window, cx| {
                    open(Route::of(["flows", "f", id.as_str()]), window, cx);
                });
                row().child(link)
            });
            let links = column().items_start().children(links.collect::<Vec<_>>());
            let title = cx.text("admin.mappings.flows");
            parts.push(
                block(title, None, vec![], cx)
                    .child(links)
                    .into_any_element(),
            );
        }
        if let Some(sample) = &changes.sample {
            parts.push(draw_sample(sample, cx));
        }
        if version.is_some() || now.revision != now.published {
            let label = match version {
                Some(_) => "admin.mappings.restore",
                None => "admin.mappings.publish",
            };
            let button = press_first("publish", label, cx)
                .disabled(board.busy)
                .on_click(cx.listener(|board, _, window, cx| publish(board, window, cx)));
            parts.push(row().child(button).into_any_element());
        }
        Body::Parts(parts)
    }
}
fn draw_sample(sample: &Sample, cx: &App) -> AnyElement {
    let entity = &sample.entity;
    let name = entity.name.clone().unwrap_or_else(|| entity.id.clone());
    let fields = sample.fields.iter();
    let fields = fields.map(|(name, value)| (name.clone().into(), value.clone().into()));
    let whole = serde_json::to_string_pretty(sample).unwrap_or_default();
    let data = div()
        .w_full()
        .overflow_hidden()
        .text_size(px(12.))
        .font_family(cx.theme().mono_font_family.clone())
        .child(whole);
    block(name, None, vec![], cx)
        .child(facts(fields.collect(), cx))
        .child(quiet(cx.text("admin.mappings.details"), cx))
        .child(data)
        .into_any_element()
}
fn publish(board: &mut Board<Review>, window: &mut Window, cx: &mut Context<Board<Review>>) {
    let Some(now) = board.read.ready() else {
        return;
    };
    let version = board.sheet.version;
    let input = OntologyChangeInput {
        expected_workspace: here(cx).unwrap_or_default(),
        expected_revision: now.revision,
        action: if version.is_some() {
            "restore"
        } else {
            "publish"
        }
        .into(),
        version,
        ..Default::default()
    };
    let words = (
        cx.text("admin.knowledge.publishTitle"),
        cx.text("admin.knowledge.publishLead"),
        cx.text(match version {
            Some(_) => "admin.mappings.restore",
            None => "admin.mappings.publish",
        }),
    );
    let said = "admin.mappings.published";
    board.sure(words, false, said, window, cx, move |api| {
        api.call::<OntologyChange>(&input)
    });
}

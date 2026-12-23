//! Apps, Setup help: Copilot is turned on for the organization here. The conversation itself, in which the assistant
//! draws the choices of each step, is held in the browser.

use crate::{common::*, intelligence::usable_reason};
use ows_api::models::{
    FeatureEnable, FeatureEnableInput, FeatureList, FeatureListInput,
    feature_enable::Use as Chosen, feature_list::Feature, use_update::Model as Asked,
};

const COPILOT: &str = "copilot.assistant";

pub struct SetupHelp;
type Page = Board<SetupHelp>;

impl Made for SetupHelp {
    fn new(_: &mut Window, _: &mut Context<Page>) -> Self {
        Self
    }
}
/// The models the uses that are on would take, once each of them has one.
fn proposed(feature: &Feature) -> Option<Vec<String>> {
    let uses = feature.uses.iter().filter(|one| one.enabled);
    let models = uses.map(|one| one.proposal.as_ref().map(|model| model.model.clone()));
    let mut models: Vec<_> = models.collect::<Option<_>>()?;
    models.dedup();
    (!feature.withheld && !models.is_empty()).then_some(models)
}

impl Sheet for SetupHelp {
    type Read = Option<Feature>;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<Option<Feature>> {
        reading(|api| {
            let found = api.call::<FeatureList>(&FeatureListInput {})?;
            Ok(found.features.into_iter().find(|one| one.id == COPILOT))
        })
    }
    fn title(&self, _: Option<&Option<Feature>>, cx: &App) -> SharedString {
        cx.text("admin.page.copilot.setup")
    }
    fn draw(_: &Page, feature: &Option<Feature>, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let part = match feature {
            Some(feature) if feature.enabled => {
                let begin = first("begin", "admin.assistant.openHelp", cx, |_, _, cx| {
                    open_in_browser(&Route::of(["admin", "p", "copilot.setup"]), cx);
                });
                let title = cx.text("admin.copilot.setup.help.intro");
                let about = cx.text("admin.assistant.helpInBrowser");
                block(title, Some(about), vec![begin], cx)
            }
            Some(feature) => match proposed(feature) {
                Some(models) => draw_consent(feature, &models.join(", "), cx),
                None => draw_missing(usable_reason(feature), cx),
            },
            None => draw_missing(None, cx),
        };
        Body::Parts(vec![part.into_any_element()])
    }
}
fn draw_missing(reason: Option<SharedString>, cx: &mut Context<Page>) -> Div {
    let models = also(
        "models",
        "admin.copilot.setup.help.models",
        cx,
        |_, window, cx| {
            go("models.ai", window, cx);
        },
    );
    let title = cx.text("admin.copilot.setup.help.missing");
    block(title, reason, vec![models], cx)
}
fn draw_consent(feature: &Feature, models: &str, cx: &mut Context<Page>) -> Div {
    let uses = feature.uses.iter().filter(|one| one.enabled);
    let chosen = uses.map(|one| Chosen {
        r#use: one.id.clone(),
        model: one.proposal.as_ref().map(|model| Asked {
            connection: model.connection.clone(),
            model: model.model.clone(),
        }),
        ..Default::default()
    });
    let input = FeatureEnableInput {
        feature: feature.id.clone(),
        expected_version: feature.version,
        uses: Some(chosen.collect()),
    };
    let label = "admin.copilot.setup.help.enable";
    let enable = first("enable", label, cx, move |board, window, cx| {
        let input = input.clone();
        let said = "admin.intelligence.featureOn";
        board.act(said, window, cx, move |api| {
            api.call::<FeatureEnable>(&input)
        });
    });
    let about = with("admin.copilot.setup.help.enableAbout", "model", models, cx);
    block(
        cx.text("admin.page.copilot.setup"),
        Some(about),
        vec![enable],
        cx,
    )
}

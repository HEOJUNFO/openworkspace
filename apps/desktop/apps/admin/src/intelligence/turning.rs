//! AI models, Features: turning a feature on, each of its uses with the model it takes.

use super::{
    asked, feature_about, feature_name, label,
    page::{Intelligence, Read},
    roles::role_name,
    sends, usable,
};
use crate::common::*;
use ows_api::models::{
    FeatureEnable, FeatureEnableInput,
    feature_enable::Use as Chosen,
    feature_list::{Feature, Use},
};

/// Fields for the uses of a feature, which has a handful: what each takes, and why where it is not its role's.
const MODELS: [&str; 8] = [
    "model-0", "model-1", "model-2", "model-3", "model-4", "model-5", "model-6", "model-7",
];
const REASONS: [&str; 8] = [
    "reason-0", "reason-1", "reason-2", "reason-3", "reason-4", "reason-5", "reason-6", "reason-7",
];
const FOLLOW: &str = "role";

/// The use takes its role's model, as long as the role has one.
fn may_follow(one: &Use) -> bool {
    one.proposal_follows_role && one.proposal.is_some()
}

pub fn turn_on(
    board: &mut Board<Intelligence>,
    feature: &Feature,
    read: &Read,
    window: &mut Window,
    cx: &mut Context<Board<Intelligence>>,
) {
    let uses = feature.uses.iter().filter(|one| one.enabled);
    let uses: Vec<Use> = uses.take(MODELS.len()).cloned().collect();
    let runs = cx.text(&format!(
        "admin.models.features.runs.{}.about",
        feature.runs
    ));
    let about = feature_about(feature, cx);
    let told = format!("{about}\n{runs} {}", sends(feature, cx));
    let form = Form::new(window, cx, |form| {
        form.note_of(told);
        for (at, one) in uses.iter().enumerate() {
            let cx = form.app();
            let mut models = usable(&read.models, &read.connections, &one.kind, &one.needs);
            if let Some(proposal) = one.proposal.as_ref().filter(|_| may_follow(one)) {
                let given = [
                    ("role", role_name(&one.role, cx).to_string().into()),
                    ("model", label(&read.models, proposal).into()),
                ];
                let follows = cx.text_with("admin.models.features.followOption", &given);
                models.insert(0, Choice::from((FOLLOW, follows)));
            }
            let now = match &one.proposal {
                Some(_) if may_follow(one) => FOLLOW.to_owned(),
                Some(proposal) => super::key_of(proposal),
                None => String::new(),
            };
            let named = with("admin.models.uses.modelOf", "use", one.label.clone(), cx);
            form.pick(MODELS[at], "admin.models.uses.model", &now, models)
                .called(named)
                .needed()
                .help("admin.models.features.proposalWhy")
                .line(REASONS[at], "admin.models.features.overrideReason", "");
        }
        if feature.uses.is_empty() {
            form.note("admin.models.features.needsModel");
        }
    });
    let name = feature_name(feature, cx);
    let title = with("admin.models.features.turnOnTitle", "feature", name, cx);
    let ask = Ask::new(title, cx.text("admin.models.features.turnOn")).width(580.);
    let (id, version) = (feature.id.clone(), feature.version);
    let said = "admin.intelligence.featureOn";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let chosen = uses.iter().enumerate().map(|(at, one)| {
            let model = given.text(MODELS[at]);
            if model == FOLLOW {
                return Chosen {
                    r#use: one.id.clone(),
                    follows_role: Some(true),
                    ..Default::default()
                };
            }
            Chosen {
                r#use: one.id.clone(),
                model: asked(&model),
                override_reason: given.some(REASONS[at]),
                ..Default::default()
            }
        });
        api.call::<FeatureEnable>(&FeatureEnableInput {
            feature: id.clone(),
            expected_version: version,
            uses: Some(chosen.collect()),
        })
    });
}

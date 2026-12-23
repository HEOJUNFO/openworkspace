//! AI models, Quick set-up: first the model of each role, then the features to turn on with it.

use super::{
    asked, feature_name, key_of,
    page::{Intelligence, Read},
    roles::role_name,
    sends, usable,
};
use crate::common::*;
use ows_api::models::{
    FeatureList, FeatureListInput, RoleUpdate, RoleUpdateInput, SetupConfirm, SetupConfirmInput,
    feature_list::Feature,
};

type Page = Board<Intelligence>;
/// The roles, which are the fields of the first step.
const ROLES: [&str; 8] = [
    "chat",
    "fast",
    "vision",
    "embedding",
    "speech",
    "transcription",
    "translation",
    "image",
];

pub fn begin(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready().cloned() else {
        return;
    };
    let roles = read.roles.iter().filter(|role| !role.hidden);
    let roles: Vec<_> = roles
        .filter_map(|role| {
            let field = ROLES.into_iter().find(|name| *name == role.role)?;
            Some((field, role.clone()))
        })
        .collect();
    let form = Form::new(window, cx, |form| {
        form.note("admin.models.setup.rolesLead");
        for (field, role) in &roles {
            let cx = form.app();
            let unset = cx.text("admin.models.roles.unset");
            let mut models = vec![Choice::from((String::new(), unset))];
            models.extend(usable(&read.models, &read.connections, field, &[]));
            let name = role_name(field, cx);
            let now = role.model.as_ref().map(key_of).unwrap_or_default();
            form.pick(field, "admin.models.roles.model", &now, models)
                .called(name);
        }
    });
    let ask = asking(
        "admin.models.setup.stepRoles",
        "admin.models.setup.nextFeatures",
        cx,
    );
    board.ask_then(
        ask.width(580.),
        form,
        window,
        cx,
        move |api, given| {
            for (field, role) in &roles {
                let chosen = given.text(field);
                let now = role.model.as_ref().map(key_of).unwrap_or_default();
                let own = role.source == "organization" || chosen.is_empty();
                if chosen == now && own {
                    continue;
                }
                api.call::<RoleUpdate>(&RoleUpdateInput {
                    role: role.role.clone(),
                    expected_version: Some(role.version),
                    model: Some(asked(&chosen)),
                    ..Default::default()
                })?;
            }
            Ok(api.call::<FeatureList>(&FeatureListInput {})?.features)
        },
        move |board, features, window, cx| choose(board, &read, &features, window, cx),
    );
}
/// A feature that can be turned on as it is: every use that is on has a model proposed.
fn is_ready(feature: &Feature) -> bool {
    let mut uses = feature.uses.iter().filter(|one| one.enabled).peekable();
    !feature.withheld
        && feature.setup_issue.is_none()
        && uses.peek().is_some()
        && uses.all(|one| one.proposal.is_some())
}
fn choose(
    board: &mut Page,
    read: &Read,
    features: &[Feature],
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let off = features.iter().filter(|feature| !feature.enabled);
    let (ready, waiting): (Vec<_>, Vec<_>) = off.partition(|feature| is_ready(feature));
    if ready.is_empty() && waiting.is_empty() {
        return toast(cx.text("admin.models.setup.allOn"), window, cx);
    }
    let choices_of = |runs: &str| {
        let ready = ready.iter().filter(|feature| feature.runs == runs);
        let choices = ready.map(|feature| {
            let models = feature.uses.iter().filter_map(|one| one.proposal.as_ref());
            let model = models.map(|model| super::label(&read.models, model)).next();
            let told = format!(
                "{} \u{b7} {}",
                model.unwrap_or_default(),
                sends(feature, cx)
            );
            Choice::from((feature.id.clone(), feature_name(feature, cx))).with(told)
        });
        choices.collect::<Vec<_>>()
    };
    let (on_demand, by_itself) = (choices_of("asked"), choices_of("itself"));
    let proposed = ready
        .iter()
        .filter(|one| one.proposed && one.runs == "asked");
    let proposed: Vec<_> = proposed.map(|one| one.id.clone()).collect();
    let more = (!waiting.is_empty()).then(|| {
        let count = waiting.len().to_string();
        let title = with(
            "admin.models.setup.features.unavailableSummary",
            "count",
            count,
            cx,
        );
        let each = waiting.iter().map(|feature| {
            let why = match &feature.setup_issue {
                _ if feature.withheld => cx.text("admin.models.features.withheldWhy"),
                Some(issue) => issue.clone().into(),
                None => cx.text("admin.models.setup.noProposal"),
            };
            format!("{}: {why}", feature_name(feature, cx))
        });
        format!("{title}\n{}", each.collect::<Vec<_>>().join("\n"))
    });
    let form = Form::new(window, cx, |form| {
        form.note("admin.models.setup.lead");
        if !on_demand.is_empty() {
            let label = "admin.models.setup.features.groupOnDemand";
            form.ticks("asked", label, proposed, on_demand);
        }
        if !by_itself.is_empty() {
            let label = "admin.models.setup.features.groupBackground";
            form.ticks("itself", label, [], by_itself);
        }
        if let Some(more) = more {
            form.note_of(more);
        }
    });
    // A feature that needs another is not turned on without it, and the other is never added silently: it may send more.
    let needs = features.iter().flat_map(|feature| {
        let needed = feature.setup_requires.iter().flatten();
        needed.map(|other| (feature.id.clone(), other.clone()))
    });
    let needs: Vec<_> = needs.collect();
    let on: Vec<_> = features
        .iter()
        .filter(|one| one.enabled)
        .map(|one| one.id.clone())
        .collect();
    let words = features.iter().map(|feature| {
        let name = feature_name(feature, cx);
        let words = with(
            "admin.models.setup.features.alsoSelect",
            "feature",
            name,
            cx,
        );
        (feature.id.clone(), words)
    });
    let words: Vec<_> = words.collect();
    let ask = asking(
        "admin.models.setup.stepFeatures",
        "admin.models.setup.confirm",
        cx,
    );
    let said = "admin.intelligence.featuresOn";
    board.ask(
        ask.width(620.),
        form,
        said,
        window,
        cx,
        move |api, given| {
            let mut chosen = given.many("asked");
            chosen.extend(given.many("itself"));
            let lacking = needs.iter().find(|(feature, other)| {
                chosen.contains(feature) && !chosen.contains(other) && !on.contains(other)
            });
            if let Some((_, other)) = lacking {
                let words = words.iter().find(|(id, _)| id == other);
                return Err(gone(
                    words.map(|(_, words)| words.clone()).unwrap_or_default(),
                ));
            }
            if chosen.is_empty() {
                return Ok(());
            }
            api.call::<SetupConfirm>(&SetupConfirmInput {
                features: chosen,
                recommended_only: None,
            })?;
            Ok(())
        },
    );
}

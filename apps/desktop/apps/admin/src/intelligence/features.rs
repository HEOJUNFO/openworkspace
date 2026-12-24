//! AI models, Features: every AI feature of the modules that are installed, what it sends to a model and when it runs,
//! and beside the list one of them with each of its uses.

use super::{
    asked, chip, feature_about, feature_name, key_of, label,
    page::{Intelligence, Read, may_turn},
    roles::role_name,
    sends, turning, usable,
};
use crate::{common::*, pages::SPECS};
use gpui_component::switch::Switch;
use ows_api::models::{
    ConnectionList, ConnectionListInput, FeatureAcknowledge, FeatureAcknowledgeInput,
    FeatureDisable, FeatureDisableInput, FeatureList, FeatureListInput, ModelList, ModelListInput,
    SetupConfirm, SetupConfirmInput, UseUpdate, UseUpdateInput,
    connection_list::Connection,
    feature_list::{Feature, Use},
    model_list::Model,
    use_update::Model as Asked,
};
use std::collections::BTreeMap;

type Page = Board<Intelligence>;

pub fn draw(board: &Page, read: &Read, cx: &mut Context<Page>) -> Parts {
    let mut parts = vec![lead("admin.models.features.lead", cx)];
    parts.extend(draw_arrived(&read.features, cx));
    let recommended = read
        .features
        .iter()
        .filter(|one| one.recommended == Some(true) && !one.enabled);
    let recommended: Vec<_> = recommended.collect();
    if !recommended.is_empty() && may_turn(cx) && !read.roles.is_empty() {
        parts.push(draw_recommended(&recommended, cx));
    }
    if !read.roles.is_empty() {
        let follows = quiet(cx.text("admin.models.features.rolesNotice"), cx);
        parts.push(follows.into_any_element());
    }
    if read.features.is_empty() {
        let none = quiet(cx.text("admin.models.features.none"), cx);
        parts.push(none.into_any_element());
    }
    let mut modules: BTreeMap<&str, Vec<&Feature>> = BTreeMap::new();
    for feature in &read.features {
        modules.entry(&feature.module).or_default().push(feature);
    }
    for (module, features) in modules {
        let rows = features
            .into_iter()
            .map(|feature| draw_feature(board, feature, read, cx));
        let rows = rows.collect();
        let title = module_name(module, cx);
        parts.push(
            block(title, None, vec![], cx)
                .child(lines(rows, cx))
                .into_any_element(),
        );
    }
    parts
}
/// What came with a module or an upgrade, told until one of the administrators has seen it.
fn draw_arrived(features: &[Feature], cx: &mut Context<Page>) -> Option<AnyElement> {
    let arrived = features.iter().filter(|feature| feature.new);
    let names: Vec<_> = arrived
        .map(|feature| feature_name(feature, cx).to_string())
        .collect();
    if names.is_empty() || !may_turn(cx) {
        return None;
    }
    let given = [
        ("count", names.len().into()),
        ("names", names.join(", ").into()),
    ];
    let words = cx.text_with("admin.models.features.arrived", &given);
    let seen = also(
        "seen",
        "admin.models.features.gotIt",
        cx,
        |board, window, cx| {
            board.act("", window, cx, |api| {
                api.call::<FeatureAcknowledge>(&FeatureAcknowledgeInput {})
            });
        },
    );
    let told = note("campaign", words, Tone::Plain, cx).child(seen);
    Some(told.into_any_element())
}
/// The name of a module, as its settings say it. One without settings has the name of its page.
fn module_name(module: &str, cx: &App) -> SharedString {
    let settings = Known::of(cx).settings.ready();
    let setting = settings.and_then(|all| all.iter().find(|one| one.module == module));
    if let Some(setting) = setting {
        return crate::settings::module_name(setting, cx);
    }
    let mut pages = SPECS.iter();
    let page = pages.find(|page| page.id.split('.').next() == Some(module));
    page.map_or_else(|| module.to_owned().into(), |page| page.name(cx))
}
fn draw_recommended(features: &[&Feature], cx: &mut Context<Page>) -> AnyElement {
    let names = features.iter().map(|feature| feature_name(feature, cx));
    let names = names.collect::<Vec<_>>().join(", ");
    let ids: Vec<_> = features.iter().map(|feature| feature.id.clone()).collect();
    let label = "admin.models.setup.recommendations.enable";
    let enable = first("recommended", label, cx, move |board, window, cx| {
        let input = SetupConfirmInput {
            features: ids.clone(),
            recommended_only: Some(true),
        };
        let said = "admin.models.setup.recommendations.done";
        board.act(said, window, cx, move |api| {
            api.call::<SetupConfirm>(&input)
        });
    });
    let mut kinds: Vec<&str> = Vec::new();
    for kind in features.iter().flat_map(|feature| &feature.sends) {
        if !kinds.contains(&kind.as_str()) {
            kinds.push(kind);
        }
    }
    let kinds = kinds
        .iter()
        .map(|kind| cx.text(&format!("admin.models.features.send.{kind}")));
    let kinds = kinds.collect::<Vec<_>>().join(", ");
    let mut models: Vec<&str> = Vec::new();
    let uses = features
        .iter()
        .flat_map(|feature| &feature.uses)
        .filter(|one| one.enabled);
    for proposal in uses.filter_map(|one| one.proposal.as_ref()) {
        if !models.contains(&proposal.model.as_str()) {
            models.push(&proposal.model);
        }
    }
    let given = [("data", kinds.into()), ("models", models.join(", ").into())];
    let data = cx.text_with("admin.models.setup.recommendations.data", &given);
    let title = with(
        "admin.models.setup.recommendations.list",
        "names",
        names,
        cx,
    );
    let mut part = block(title, Some(data), vec![enable], cx);
    if features.iter().any(|feature| feature.runs == "itself") {
        let meetings = cx.text("admin.models.setup.recommendations.meetings");
        part = part.child(quiet(meetings, cx));
    }
    part.into_any_element()
}
fn draw_feature(
    board: &Page,
    feature: &Feature,
    read: &Read,
    cx: &mut Context<Page>,
) -> AnyElement {
    let runs = cx.text(&format!("admin.models.features.runs.{}", feature.runs));
    let calls = counted(
        "admin.models.features.callsValue",
        feature.calls.max(0) as usize,
        cx,
    );
    let told = format!("{runs} \u{b7} {} \u{b7} {calls}", sends(feature, cx));
    let mut under = vec![feature_about(feature, cx), told.into()];
    under.extend(feature.uses.iter().map(|one| taken(one, &read.models, cx)));
    // Several uses of a feature mostly take the same model.
    under.dedup();
    if let Some(issue) = feature.setup_issue.as_ref().filter(|_| feature.enabled) {
        under.push(issue.clone().into());
    }
    let mut back = Vec::new();
    if feature.new {
        back.push(state(cx.text("admin.models.features.new"), Tone::Look, cx).into_any_element());
    }
    if feature.withheld {
        under.push(cx.text("admin.models.features.withheldWhy"));
        let withheld = cx.text("admin.models.features.withheld");
        back.push(state(withheld, Tone::Plain, cx).into_any_element());
    } else if feature.enabled {
        back.push(chip_of(&feature.availability.state, cx));
    }
    let id = feature.id.clone();
    let name = format!("details {id}");
    let label = "admin.models.features.details";
    back.push(tool(
        name,
        "tune",
        label,
        board,
        cx,
        move |board, window, cx| {
            let id = id.clone();
            board.beside::<One>(id.clone(), window, cx, move |_, _| One { id });
        },
    ));
    let one = feature.clone();
    let switch = Switch::new(SharedString::from(format!("turn {}", feature.id)))
        .checked(feature.enabled)
        .disabled(feature.withheld || board.busy || !may_turn(cx))
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            turn(board, &one, *on, window, cx);
        }));
    back.push(
        div()
            .child(switch)
            .named(format!("turn {}", feature.id))
            .into_any_element(),
    );
    line(None, feature_name(feature, cx), under, back, cx).into_any_element()
}
fn chip_of(availability: &str, cx: &App) -> AnyElement {
    if availability == "ready" {
        return chip_in(cx.text("admin.models.features.ready"), Tone::Good, cx);
    }
    chip(availability, cx)
}
/// The model a use takes, and whose choice that is.
fn taken(one: &Use, models: &[Model], cx: &App) -> SharedString {
    let role = role_name(&one.role, cx);
    if one.follows_role {
        let follows = with("admin.models.features.followsRole", "role", role, cx);
        return match &one.model {
            Some(model) => format!("{follows} \u{b7} {}", label(models, model)).into(),
            None => follows,
        };
    }
    if let Some(model) = &one.model {
        let owns = cx.text("admin.models.features.overridesRole");
        return format!("{owns} \u{b7} {}", label(models, model)).into();
    }
    match &one.proposal {
        Some(proposal) if one.proposal_follows_role => {
            let given = [
                ("role", role.to_string().into()),
                ("model", label(models, proposal).into()),
            ];
            cx.text_with("admin.models.features.proposedFollows", &given)
        }
        Some(proposal) => with(
            "admin.models.features.proposed",
            "model",
            label(models, proposal),
            cx,
        ),
        None => cx.text("admin.models.features.noProposal"),
    }
}
/// Turning a feature on asks which model it takes. Turning it off takes it from everyone, which is asked first.
fn turn(
    board: &mut Page,
    feature: &Feature,
    on: bool,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    if on {
        let Some(read) = board.read.ready().cloned() else {
            return;
        };
        return turning::turn_on(board, feature, &read, window, cx);
    }
    let name = feature_name(feature, cx);
    let words = (
        with("admin.intelligence.featureOffTitle", "name", name, cx),
        cx.text("admin.intelligence.featureOffLead"),
        cx.text("admin.intelligence.turnOff"),
    );
    let input = FeatureDisableInput {
        feature: feature.id.clone(),
        expected_version: feature.version,
    };
    let said = "admin.intelligence.featureOff";
    board.sure(words, true, said, window, cx, move |api| {
        api.call::<FeatureDisable>(&input)
    });
}

/// One feature with its uses, beside the list.
struct One {
    id: String,
}
struct OneRead {
    feature: Option<Feature>,
    models: Vec<Model>,
    connections: Vec<Connection>,
}
impl Sheet for One {
    type Read = OneRead;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<OneRead> {
        let id = self.id.clone();
        reading(move |api| {
            let all = api.call::<FeatureList>(&FeatureListInput {})?.features;
            Ok(OneRead {
                feature: all.into_iter().find(|feature| feature.id == id),
                models: api.call::<ModelList>(&ModelListInput::default())?,
                connections: api.call::<ConnectionList>(&ConnectionListInput {})?,
            })
        })
    }
    fn title(&self, read: Option<&OneRead>, cx: &App) -> SharedString {
        let feature = read.and_then(|read| read.feature.as_ref());
        feature
            .map(|feature| feature_name(feature, cx))
            .unwrap_or_default()
    }
    fn draw(
        board: &Board<Self>,
        read: &OneRead,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let Some(feature) = &read.feature else {
            let none = quiet(cx.text("admin.models.features.none"), cx);
            return Body::Parts(vec![none.into_any_element()]);
        };
        let mut parts = vec![quiet(feature_about(feature, cx), cx).into_any_element()];
        for one in &feature.uses {
            parts.push(draw_use(board, one, read, cx));
        }
        Body::Parts(parts)
    }
}
fn draw_use(
    board: &Board<One>,
    one: &Use,
    read: &OneRead,
    cx: &mut Context<Board<One>>,
) -> AnyElement {
    let may = may_turn(cx);
    let id = one.id.clone();
    let now = one.clone();
    let switch = Switch::new(SharedString::from(format!("use {id}")))
        .checked(one.enabled)
        .disabled(board.busy || !may)
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            let input = UseUpdateInput {
                r#use: now.id.clone(),
                expected_version: now.version,
                enabled: Some(*on),
                ..Default::default()
            };
            change(board, input, window, cx);
        }));
    let switch = div()
        .child(switch)
        .named(format!("use {id}"))
        .into_any_element();
    let mut part = block(
        one.label.clone(),
        Some(one.description.clone().into()),
        vec![switch],
        cx,
    )
    .child(words(taken(one, &read.models, cx)));
    let why = match (&one.override_by, &one.override_reason) {
        (Some(who), Some(reason)) => {
            let given = [
                ("who", who.clone().into()),
                ("reason", reason.clone().into()),
            ];
            Some(cx.text_with("admin.models.features.overrideMeta", &given))
        }
        (Some(who), None) => Some(with(
            "admin.models.features.overrideMetaBy",
            "who",
            who.clone(),
            cx,
        )),
        (None, reason) => reason.clone().map(SharedString::from),
    };
    part = part.children(why.filter(|_| !one.follows_role).map(|why| quiet(why, cx)));
    if one.availability.state != "ready" {
        let reason = one.availability.reason.clone().unwrap_or_default();
        part = part.child(
            row()
                .gap(px(8.))
                .child(chip(&one.availability.state, cx))
                .child(quiet(reason, cx)),
        );
    }
    let fallbacks = one.fallbacks.iter().enumerate().map(|(at, model)| {
        let mut left = one.fallbacks.clone();
        left.remove(at);
        let now = one.clone();
        let remove = tool(
            format!("drop {id} {at}"),
            "close",
            "admin.models.remove",
            board,
            cx,
            move |board, window, cx| {
                let input = UseUpdateInput {
                    r#use: now.id.clone(),
                    expected_version: now.version,
                    fallbacks: Some(left.iter().filter_map(|one| asked(&key_of(one))).collect()),
                    ..Default::default()
                };
                change(board, input, window, cx);
            },
        );
        let name = with(
            "admin.intelligence.fallback",
            "model",
            label(&read.models, model),
            cx,
        );
        line(None, name, [], vec![remove], cx).into_any_element()
    });
    let fallbacks: Parts = fallbacks.collect();
    if !fallbacks.is_empty() {
        part = part.child(lines(fallbacks, cx));
    }
    if may && feature_is_on(read) {
        part = part.child(draw_choices(one, read, cx));
    }
    part.into_any_element()
}
fn feature_is_on(read: &OneRead) -> bool {
    read.feature.as_ref().is_some_and(|feature| feature.enabled)
}
fn draw_choices(one: &Use, read: &OneRead, cx: &mut Context<Board<One>>) -> Div {
    let models = usable(&read.models, &read.connections, &one.kind, &one.needs);
    let mut actions = Vec::new();
    if !one.follows_role {
        let now = one.clone();
        let button = Button::new(SharedString::from(format!("follow {}", one.id)))
            .outline()
            .small()
            .label(cx.text("admin.models.features.followRole"))
            .on_click(cx.listener(move |board, _, window, cx| {
                let input = UseUpdateInput {
                    r#use: now.id.clone(),
                    expected_version: now.version,
                    follows_role: Some(true),
                    ..Default::default()
                };
                change(board, input, window, cx);
            }));
        actions.push(
            button
                .named(format!("follow {}", one.id))
                .into_any_element(),
        );
    }
    if models.is_empty() {
        return row().gap(px(8.)).children(actions);
    }
    let (now, all) = (one.clone(), models.clone());
    let own = Button::new(SharedString::from(format!("own {}", one.id)))
        .outline()
        .small()
        .label(cx.text("admin.models.features.override"))
        .on_click(cx.listener(move |board, _, window, cx| {
            choose_own(board, &now, all.clone(), window, cx);
        }));
    actions.push(own.named(format!("own {}", one.id)).into_any_element());
    let taken = |choice: &Choice| {
        let keys = one.fallbacks.iter().chain(&one.model).map(key_of);
        keys.into_iter().any(|key| key == choice.value)
    };
    let left: Vec<_> = models.into_iter().filter(|choice| !taken(choice)).collect();
    if !left.is_empty() {
        let now = one.clone();
        let add = Button::new(SharedString::from(format!("fallback {}", one.id)))
            .outline()
            .small()
            .label(cx.text("admin.models.uses.add"))
            .on_click(cx.listener(move |board, _, window, cx| {
                add_fallback(board, &now, left.clone(), window, cx);
            }));
        actions.push(add.named(format!("fallback {}", one.id)).into_any_element());
    }
    row().flex_wrap().gap(px(8.)).children(actions)
}
fn change(
    board: &mut Board<One>,
    input: UseUpdateInput,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    board.act("ui.saved", window, cx, move |api| {
        api.call::<UseUpdate>(&input)
    });
}
fn choose_own(
    board: &mut Board<One>,
    one: &Use,
    models: Vec<Choice>,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let now = one
        .model
        .as_ref()
        .or(one.proposal.as_ref())
        .map(key_of)
        .unwrap_or_default();
    let reason = one.override_reason.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        form.pick("model", "admin.models.uses.model", &now, models)
            .needed()
            .line("reason", "admin.models.features.overrideReason", &reason);
    });
    let title = with("admin.models.uses.modelOf", "use", one.label.clone(), cx);
    let ask = Ask::new(title, cx.text("admin.models.save"));
    let (id, version) = (one.id.clone(), one.version);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        api.call::<UseUpdate>(&UseUpdateInput {
            r#use: id.clone(),
            expected_version: version,
            model: Some(asked(&given.text("model"))),
            override_reason: Some(given.some("reason")),
            ..Default::default()
        })
    });
}
fn add_fallback(
    board: &mut Board<One>,
    one: &Use,
    left: Vec<Choice>,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let form = Form::new(window, cx, |form| {
        form.pick("model", "admin.models.uses.model", "", left)
            .needed();
    });
    let ask = asking("admin.models.uses.add", "admin.models.save", cx);
    let now = one.clone();
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let mut fallbacks: Vec<Asked> = now
            .fallbacks
            .iter()
            .filter_map(|one| asked(&key_of(one)))
            .collect();
        fallbacks.extend(asked(&given.text("model")));
        api.call::<UseUpdate>(&UseUpdateInput {
            r#use: now.id.clone(),
            expected_version: now.version,
            fallbacks: Some(fallbacks),
            ..Default::default()
        })
    });
}

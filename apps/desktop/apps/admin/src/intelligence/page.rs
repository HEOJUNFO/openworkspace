//! Apps, AI models: the connections to whoever runs models, the models, the role each plays, the features that use
//! them, what is allowed, and every call.

use super::{connections, features, offers, or_nothing, policies, roles, setup, usage};
use crate::common::*;
use ows_api::models::{
    ConnectionList, ConnectionListInput, FeatureList, FeatureListInput, ModelList, ModelListInput,
    PolicyGet, PolicyGetInput, PolicyGetOutput as Policy, PresetList, PresetListInput, RoleList,
    RoleListInput, connection_list::Connection, feature_list::Feature, model_list::Model,
    preset_list::Preset, role_list::Role, usage_list::Usage,
};

pub struct Intelligence {
    pub(super) offers: Entity<Records<Model>>,
    pub(super) calls: Entity<Records<Usage>>,
    pub(super) limits: Entity<Settings>,
}
#[derive(Clone)]
pub struct Read {
    pub(super) connections: Vec<Connection>,
    pub(super) models: Vec<Model>,
    pub(super) presets: Vec<Preset>,
    /// Empty until a model answers.
    pub(super) roles: Vec<Role>,
    pub(super) features: Vec<Feature>,
    pub(super) policy: Policy,
}
impl Made for Intelligence {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            offers: offers::list(window, cx),
            calls: usage::list(window, cx),
            limits: policies::limits(window, cx),
        }
    }
}
/// Whether the person may change which model does what and what it may cost.
pub(super) fn may_choose(cx: &App) -> bool {
    Known::may("models.budget.manage", cx)
}
pub(super) fn may_turn(cx: &App) -> bool {
    Known::may("models.features.manage", cx)
}

impl Sheet for Intelligence {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["models."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            Ok(Read {
                connections: or_nothing(api.call::<ConnectionList>(&ConnectionListInput {}))?,
                models: or_nothing(api.call::<ModelList>(&ModelListInput::default()))?,
                presets: or_nothing(api.call::<PresetList>(&PresetListInput {}))?,
                roles: or_nothing(api.call::<RoleList>(&RoleListInput {}))?.roles,
                features: or_nothing(api.call::<FeatureList>(&FeatureListInput {}))?.features,
                policy: or_nothing(api.call::<PolicyGet>(&PolicyGetInput {}))?,
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.models.title")
    }
    fn tabs(&self, read: &Read) -> Vec<(&'static str, &'static str)> {
        let mut tabs = Vec::new();
        if !read.roles.is_empty() {
            tabs.push(("roles", "admin.models.tab.roles"));
        }
        tabs.extend([
            ("connections", "admin.models.tab.connections"),
            ("models", "admin.models.tab.models"),
            ("features", "admin.models.tab.features"),
            ("policies", "admin.models.tab.policies"),
            ("usage", "admin.models.tab.usage"),
        ]);
        tabs
    }
    fn actions(board: &Board<Self>, read: &Read, cx: &mut Context<Board<Self>>) -> Parts {
        let has_models = read.models.iter().any(|model| model.enabled);
        match board.tab() {
            "roles" | "features" if has_models && !read.roles.is_empty() && may_choose(cx) => {
                vec![first("set-up", "admin.models.setup.open", cx, setup::begin)]
            }
            "connections" if Known::is_deployment(cx) => {
                let label = "admin.models.connections.add";
                vec![first("connect", label, cx, connections::add)]
            }
            _ => vec![],
        }
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match board.tab() {
            "connections" => Body::Parts(connections::draw(board, read, cx)),
            "models" => filling(
                vec![lead("admin.models.models.lead", cx)],
                board.sheet.offers.clone(),
            ),
            "features" => Body::Parts(features::draw(board, read, cx)),
            "policies" => Body::Parts(policies::draw(board, read, cx)),
            "usage" => filling(
                vec![
                    lead("admin.models.usage.lead", cx),
                    lead("admin.models.usage.outside", cx),
                ],
                board.sheet.calls.clone(),
            ),
            _ => Body::Parts(roles::draw(board, read, cx)),
        }
    }
    /// What the web keeps in tabs of this page and has pages of its own here is found by the same address.
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let page = match board.at.part(0) {
            Some("learning" | "feedback") => "models.learning",
            Some("releases") => "models.releases",
            _ => return,
        };
        window.defer(cx, move |window, cx| go(page, window, cx));
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.offers.update(cx, |list, cx| list.again(cx));
        self.calls.update(cx, |list, cx| list.again(cx));
        Known::refresh(cx);
    }
}

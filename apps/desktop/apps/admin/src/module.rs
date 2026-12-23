//! The page of a module that has settings and nothing else.

use crate::{
    known::Known,
    settings::{self, Settings},
};
use gpui::{App, Context, Entity, IntoElement, SharedString, Window};
use ows_ui::{
    Route,
    board::{Board, Body, Reading, Sheet, nothing},
};

pub struct ModuleSettings {
    module: String,
    settings: Entity<Settings>,
}
impl ModuleSettings {
    pub fn new(module: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let known = Known::entity(cx);
        cx.observe(&known, |_, _, cx| cx.notify()).detach();
        Self {
            settings: Settings::of_module(&module, &[], window, cx),
            module,
        }
    }
}
impl Sheet for ModuleSettings {
    type Read = ();

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        let settings = Known::of(cx).settings.ready();
        let setting = settings.and_then(|settings| {
            settings
                .iter()
                .find(|setting| setting.module == self.module)
        });
        setting.map_or_else(
            || self.module.clone().into(),
            |setting| settings::module_name(setting, cx),
        )
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        Body::Parts(vec![board.sheet.settings.clone().into_any_element()])
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        find_asked(&board.at, &board.sheet.settings, window, cx);
    }
}

/// A link to a setting names it, and the list finds it.
pub fn find_asked(at: &Route, settings: &Entity<Settings>, window: &mut Window, cx: &mut App) {
    if let Some(key) = at.get("setting").map(str::to_owned) {
        settings.update(cx, |settings, cx| settings.find(&key, window, cx));
    }
}

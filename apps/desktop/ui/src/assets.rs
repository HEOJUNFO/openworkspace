//! What the client draws from: its own icons, and those of the components.

use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let Some(name) = path
            .strip_prefix("symbols/")
            .and_then(|name| name.strip_suffix(".svg"))
        else {
            return gpui_kit_assets::Assets.load(path);
        };
        let icon = ICONS.binary_search_by_key(&name, |(name, _)| name);
        debug_assert!(icon.is_ok(), "{name} is not in icons/names.txt");
        Ok(icon.ok().map(|at| Cow::Borrowed(ICONS[at].1)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit_assets::Assets.list(path)
    }
}

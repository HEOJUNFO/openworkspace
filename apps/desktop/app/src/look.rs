//! The packs' colors on the components' roles (decision 0138, item 6).

use crate::palette::{Colors, PALETTES, Palette};
use gpui::{App, Global, Hsla, WindowAppearance, rgba};
use gpui_component::{Theme, ThemeMode};

/// The palette in use, and light or dark.
#[derive(Clone, Copy)]
pub struct Look {
    pub palette: &'static Palette,
    pub dark: bool,
}
impl Global for Look {}

pub fn hsla(color: u32) -> Hsla {
    rgba(color).into()
}

impl Look {
    /// The first palette, light or dark as the system is.
    pub fn of_system(appearance: WindowAppearance) -> Self {
        let dark = matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        Self {
            palette: &PALETTES[0],
            dark,
        }
    }

    /// `slack.plum:dark`, as the start's `--look` gives it.
    pub fn parse(look: &str) -> Option<Self> {
        let (id, mode) = look.split_once(':')?;
        let dark = match mode {
            "light" => false,
            "dark" => true,
            _ => return None,
        };
        Some(Self {
            palette: PALETTES.iter().find(|palette| palette.id == id)?,
            dark,
        })
    }

    pub fn colors(&self) -> &'static Colors {
        self.palette.colors(self.dark)
    }

    pub fn apply(self, cx: &mut App) {
        Theme::change(
            if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            None,
            cx,
        );
        let colors = self.colors();
        Theme::update(cx, |theme| {
            let mut tokens = theme.semantic_tokens();
            let roles = &mut tokens.colors;
            roles.background = hsla(colors.surface);
            roles.foreground = hsla(colors.on_surface);
            roles.surface = hsla(colors.surface);
            roles.surface_foreground = hsla(colors.on_surface);
            roles.primary = hsla(colors.primary);
            roles.primary_foreground = hsla(colors.on_primary);
            roles.secondary = hsla(colors.surface_hover);
            roles.secondary_foreground = hsla(colors.on_surface);
            roles.muted = hsla(colors.surface_hover);
            roles.muted_foreground = hsla(colors.on_surface_variant);
            roles.accent = hsla(colors.surface_hover);
            roles.accent_foreground = hsla(colors.on_surface);
            roles.destructive = hsla(colors.error);
            roles.border = hsla(colors.outline_variant);
            roles.input = hsla(colors.outline);
            roles.ring = hsla(colors.focus_ring);
            theme.apply_semantic_tokens(&tokens);
            // The primary button has roles of its own beside the shared ones.
            theme.button_primary = hsla(colors.primary);
            theme.button_primary_hover = hsla(colors.primary).opacity(0.92);
            theme.button_primary_active = hsla(colors.primary).opacity(0.86);
            theme.button_primary_foreground = hsla(colors.on_primary);
            theme.link = hsla(colors.primary);
            theme.link_hover = hsla(colors.primary);
            theme.link_active = hsla(colors.primary);
            theme.caret = hsla(colors.primary);
            // A field shows its focus once: by its border (docs/ui/frontend-standards.md).
            theme.focus_ring = false;
        });
        cx.set_global(self);
    }
}

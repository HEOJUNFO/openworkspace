//! The packs' colors on the components' roles (decision 0138, item 6).

use crate::palette::{Colors, PALETTES, Paint, Palette};
use gpui::{Anchor, App, Global, Hsla, WindowAppearance, px, rgba};
use gpui_component::{Theme, ThemeMode};

/// The palette in use, and light or dark.
#[derive(Clone, Copy)]
pub struct Look {
    pub palette: &'static Palette,
    pub dark: bool,
}
impl Global for Look {}

struct Painted(Paint);
impl Global for Painted {}

/// The colors in use, by role, wherever there is an `App`. Nothing else names a color.
pub trait Paints {
    fn paint(&self) -> Paint;
}
impl Paints for App {
    fn paint(&self) -> Paint {
        self.global::<Painted>().0
    }
}

pub fn hsla(color: u32) -> Hsla {
    rgba(color).into()
}

impl Look {
    /// A palette by its id, or the first where there is none of that name.
    pub fn new(palette: &str, dark: bool) -> Self {
        let palette = PALETTES.iter().find(|known| known.id == palette);
        Self {
            palette: palette.unwrap_or(&PALETTES[0]),
            dark,
        }
    }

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
            // A button of no variant is the page's outlined one: a line around the surface, and a row's color under the
            // pointer. The components' own `outline()` mixes these from the line's color, which is far too dark: no
            // button of ours asks for it.
            theme.button = hsla(colors.surface);
            theme.button_hover = hsla(colors.surface_hover);
            theme.button_active = hsla(colors.primary_container);
            theme.button_foreground = hsla(colors.on_surface);
            // What destroys is filled, as on the page: the components' pale one looks as if it could not be pressed.
            theme.button_danger = hsla(colors.error);
            theme.button_danger_hover = hsla(colors.error).opacity(0.92);
            theme.button_danger_active = hsla(colors.error).opacity(0.86);
            theme.button_danger_foreground = hsla(colors.on_error);
            theme.link = hsla(colors.primary);
            theme.link_hover = hsla(colors.primary);
            theme.link_active = hsla(colors.primary);
            theme.caret = hsla(colors.primary);
            // A field shows its focus once: by its border (docs/ui/frontend-standards.md).
            theme.focus_ring = false;
            theme.font_size = px(14.);
            // What was done is said at the foot of the side, as on the page: over the content's head it would cover its
            // buttons, and at the right of its foot the one that sends what is being written. It leaves the rail free.
            theme.notification.placement = Anchor::BottomLeft;
            theme.notification.margins.left = px(72. + 16.);
            theme.selection = hsla(colors.primary).opacity(0.22);
        });
        cx.set_global(self);
        cx.set_global(Painted(colors.into()));
        cx.refresh_windows();
    }
}

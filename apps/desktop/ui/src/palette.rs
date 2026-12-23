//! The colors of the installed interface packs, by role, in light and dark. `build.rs` writes the table.

pub struct Palette {
    pub id: &'static str,
    pub light: Colors,
    pub dark: Colors,
}

include!(concat!(env!("OUT_DIR"), "/palettes.rs"));

impl Palette {
    pub fn colors(&self, dark: bool) -> &Colors {
        if dark { &self.dark } else { &self.light }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2's contrast of two opaque colors.
    fn contrast(one: u32, two: u32) -> f64 {
        let light = |color: u32| {
            let part = |shift: u32| {
                let part = f64::from(color >> shift & 0xff) / 255.0;
                if part <= 0.04045 {
                    part / 12.92
                } else {
                    ((part + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * part(24) + 0.7152 * part(16) + 0.0722 * part(8)
        };
        let (one, two) = (light(one) + 0.05, light(two) + 0.05);
        one.max(two) / one.min(two)
    }

    #[test]
    fn every_palette_can_be_read_in_light_and_dark() {
        for palette in &PALETTES {
            for dark in [false, true] {
                let colors = palette.colors(dark);
                for (text, ground) in [
                    (colors.on_surface, colors.surface),
                    (colors.on_surface_variant, colors.surface),
                    (colors.on_surface_variant, colors.page),
                    (colors.on_primary, colors.primary),
                    (colors.primary, colors.surface),
                    (colors.on_error, colors.error),
                    (colors.on_error_container, colors.error_container),
                    (colors.on_primary_container, colors.primary_container),
                    (colors.on_chrome, colors.chrome),
                ] {
                    assert!(
                        contrast(text, ground) >= 4.5,
                        "{} dark={dark}: {text:08x} on {ground:08x}",
                        palette.id
                    );
                }
                assert!(
                    contrast(colors.outline, colors.surface) >= 3.0,
                    "{} dark={dark}",
                    palette.id
                );
            }
        }
        let mut ids: Vec<_> = PALETTES.iter().map(|palette| palette.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), PALETTES.len());
    }
}

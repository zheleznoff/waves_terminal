mod presets;

pub use presets::{find_palette_index, PALETTES};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: (self.r as f32 + (other.r as f32 - self.r as f32) * t).round() as u8,
            g: (self.g as f32 + (other.g as f32 - self.g as f32) * t).round() as u8,
            b: (self.b as f32 + (other.b as f32 - self.b as f32) * t).round() as u8,
        }
    }

    #[inline]
    pub fn scale(self, factor: f32) -> Self {
        Self {
            r: (self.r as f32 * factor).clamp(0.0, 255.0).round() as u8,
            g: (self.g as f32 * factor).clamp(0.0, 255.0).round() as u8,
            b: (self.b as f32 * factor).clamp(0.0, 255.0).round() as u8,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub id: &'static str,
    pub name: &'static str,
    pub bg_abyss: Rgb,
    pub bg_mid: Rgb,
    pub bg_shallow: Rgb,
    pub bg_wet_sand: Rgb,
    pub bg_dry_sand: Rgb,
    pub fg_abyss: Rgb,
    pub fg_mid: Rgb,
    pub fg_shallow: Rgb,
    pub fg_crest: Rgb,
    pub fg_foam_soft: Rgb,
    pub fg_foam_bright: Rgb,
    pub fg_sparkle: Rgb,
    pub fg_wet_sand: Rgb,
    pub fg_wet_glint: Rgb,
    pub fg_dry_sand: Rgb,
    pub hud_fg: Rgb,
    pub hud_accent: Rgb,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_lerp_endpoints_and_midpoint() {
        let a = Rgb::new(0, 100, 200);
        let b = Rgb::new(100, 200, 0);
        assert_eq!(a.lerp(b, 0.0), a);
        assert_eq!(a.lerp(b, 1.0), b);
        assert_eq!(a.lerp(b, 0.5), Rgb::new(50, 150, 100));
    }

    #[test]
    fn palette_lookup_is_case_insensitive() {
        assert_eq!(find_palette_index("aegean"), Some(0));
        assert_eq!(find_palette_index("MOONLIT"), Some(1));
        assert_eq!(find_palette_index("Golden Coast"), Some(2));
        assert_eq!(find_palette_index("unknown"), None);
    }
}

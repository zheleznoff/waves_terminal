use crate::palette::{Palette, Rgb};
use crate::sim::TidePhase;

use super::shader::ShadedCell;

pub struct HudOverlay {
    chars: Vec<char>,
    start_x: usize,
    alpha: f32,
}

impl HudOverlay {
    pub fn build(
        width: usize,
        height: usize,
        phase: TidePhase,
        palette_name: &str,
        speed: f32,
        paused: bool,
        alpha: f32,
    ) -> Option<Self> {
        if alpha <= 0.02 || height < 5 || width < 28 {
            return None;
        }

        let phase_label = if paused { "пауза" } else { phase.label_ru() };
        let full = format!(
            " ~ {} | {} | {:.1}x | [c] тема [b] фон [+/-] темп [space] пауза [h] скрыть [q] выход ",
            phase_label, palette_name, speed
        );
        let compact = format!(
            " ~ {} | {} | [c] тема [+/-] темп [q] выход ",
            phase_label, palette_name
        );
        let tiny = format!(" ~ {} | [c] [q] ", phase_label);

        let max_len = width.saturating_sub(2);
        let text = if full.chars().count() <= max_len {
            full
        } else if compact.chars().count() <= max_len {
            compact
        } else if tiny.chars().count() <= max_len {
            tiny
        } else {
            return None;
        };

        let chars: Vec<char> = text.chars().collect();
        let start_x = width.saturating_sub(chars.len() + 1);

        Some(Self {
            chars,
            start_x,
            alpha: alpha.clamp(0.0, 1.0),
        })
    }

    #[inline]
    pub fn apply_to_cell(&self, x: usize, palette: &Palette, cell: &mut ShadedCell) {
        if x < self.start_x {
            return;
        }
        let idx = x - self.start_x;
        if idx >= self.chars.len() {
            return;
        }

        let hc = self.chars[idx];
        let base_bg: Rgb = cell.bg.unwrap_or(palette.bg_dry_sand);
        let hud_color = if hc == '~' || hc == '[' || hc == ']' {
            palette.hud_accent
        } else {
            palette.hud_fg
        };

        cell.fg = base_bg.lerp(hud_color, self.alpha);
        if hc != ' ' || self.alpha > 0.35 {
            cell.ch = hc;
        }
    }
}

use crate::palette::{Palette, Rgb};
use crate::sim::{smoothstep, CellSample, WaveDirection};

#[derive(Debug, Clone, Copy)]
pub struct Lighting {
    light: (f32, f32, f32),
    view: (f32, f32, f32),
    half: (f32, f32, f32),
}

impl Lighting {
    pub fn for_direction(direction: WaveDirection) -> Self {
        let (dx, dy) = direction.flow_vector();
        let lx = -dx * 0.68;
        let ly = -dy * 0.68;
        let lz = 0.733;
        let inv_l = 1.0 / (lx * lx + ly * ly + lz * lz).sqrt();
        let light = (lx * inv_l, ly * inv_l, lz * inv_l);

        let vx = dx * 0.30;
        let vy = dy * 0.30;
        let vz = 0.954;
        let inv_v = 1.0 / (vx * vx + vy * vy + vz * vz).sqrt();
        let view = (vx * inv_v, vy * inv_v, vz * inv_v);

        let hx = light.0 + view.0;
        let hy = light.1 + view.1;
        let hz = light.2 + view.2;
        let inv_h = 1.0 / (hx * hx + hy * hy + hz * hz).sqrt();
        let half = (hx * inv_h, hy * inv_h, hz * inv_h);

        Self { light, view, half }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ShadedCell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Option<Rgb>,
}

#[inline]
pub fn shade_cell(cell: CellSample, p: &Palette, light: &Lighting, use_bg: bool) -> ShadedCell {
    if cell.depth > 0.0 {
        shade_water(cell, p, light, use_bg)
    } else {
        shade_shore(cell, p, light, use_bg)
    }
}

#[inline]
fn shade_water(cell: CellSample, p: &Palette, light: &Lighting, use_bg: bool) -> ShadedCell {
    let ndotl = (cell.nx * light.light.0 + cell.ny * light.light.1 + cell.nz * light.light.2)
        .clamp(0.0, 1.0);
    let ndotv = (cell.nx * light.view.0 + cell.ny * light.view.1 + cell.nz * light.view.2)
        .clamp(0.0, 1.0);
    let ndoth = (cell.nx * light.half.0 + cell.ny * light.half.1 + cell.nz * light.half.2)
        .clamp(0.0, 1.0);

    let diffuse = ndotl.powf(1.45);
    let fresnel = (1.0 - ndotv).powf(2.6);
    let specular = ndoth.powf(52.0);
    let sss = smoothstep(0.45, 0.94, cell.height) * smoothstep(0.02, 0.38, cell.depth);

    let shallow_to_mid = smoothstep(0.0, 0.30, cell.depth);
    let mid_to_abyss = smoothstep(0.26, 0.76, cell.depth);
    let opacity = 1.0 - (-cell.depth * 9.5).exp();

    let water_bg = p
        .bg_shallow
        .lerp(p.bg_mid, shallow_to_mid)
        .lerp(p.bg_abyss, mid_to_abyss);
    let bg_lift = (diffuse * 0.22 + sss * 0.24 + specular * 0.32 + cell.foam * 0.26).clamp(0.0, 0.62);
    let lit_bg = water_bg.lerp(p.bg_shallow.scale(1.38), bg_lift);
    let blended_bg = p.bg_wet_sand.lerp(lit_bg, opacity);
    let bg = if use_bg { Some(blended_bg) } else { None };

    if cell.foam > 0.26 {
        let f = cell.foam;
        let ch = if f > 0.86 {
            '*'
        } else if f > 0.68 {
            '='
        } else if f > 0.46 {
            '~'
        } else if f > 0.34 {
            '-'
        } else {
            '.'
        };

        let fg = p
            .fg_shallow
            .lerp(p.fg_foam_soft, smoothstep(0.26, 0.60, f))
            .lerp(p.fg_foam_bright, smoothstep(0.58, 0.92, f));
        let soft_fg = blended_bg.lerp(fg, smoothstep(0.24, 0.52, f));
        return ShadedCell { ch, fg: soft_fg, bg };
    }

    let lum = (diffuse * 0.42
        + cell.height * 0.28
        + fresnel * 0.16
        + sss * 0.16
        + specular * 0.50
        - 0.16)
        .clamp(0.0, 1.0);

    let depth_fg = p
        .fg_shallow
        .lerp(p.fg_mid, shallow_to_mid)
        .lerp(p.fg_abyss, mid_to_abyss);

    let raw_fg = depth_fg
        .lerp(p.fg_shallow, (sss * 0.65 + fresnel * 0.35).clamp(0.0, 1.0))
        .lerp(p.fg_crest, smoothstep(0.50, 0.90, lum))
        .lerp(p.fg_sparkle, smoothstep(0.42, 0.90, specular));

    let visibility = (smoothstep(0.08, 0.65, lum) * (0.35 + 0.65 * opacity)).clamp(0.0, 1.0);
    let fg = blended_bg.lerp(raw_fg, 0.28 + 0.72 * visibility);

    let energy = (lum * (0.30 + 0.70 * opacity)).clamp(0.0, 1.0);
    let ch = if specular > 0.76 && energy > 0.76 {
        '*'
    } else if energy > 0.68 {
        '='
    } else if energy > 0.46 {
        '~'
    } else if energy > 0.28 {
        '-'
    } else if energy > 0.16 {
        '.'
    } else {
        ' '
    };

    ShadedCell { ch, fg, bg }
}

#[inline]
fn shade_shore(cell: CellSample, p: &Palette, light: &Lighting, use_bg: bool) -> ShadedCell {
    let wet = cell.wetness.clamp(0.0, 1.0);
    let shore_bg = p.bg_dry_sand.lerp(p.bg_wet_sand, wet.powf(1.2));
    let bg = if use_bg { Some(shore_bg) } else { None };

    if cell.foam > 0.30 {
        let f = cell.foam;
        let ch = if f > 0.72 {
            '~'
        } else if f > 0.48 {
            '-'
        } else {
            '.'
        };
        let target_fg = p
            .fg_wet_glint
            .lerp(p.fg_foam_soft, smoothstep(0.30, 0.68, f));
        let fg = shore_bg.lerp(target_fg, smoothstep(0.28, 0.66, f) * 0.85);
        return ShadedCell { ch, fg, bg };
    }

    if wet > 0.22 {
        let ndotl = (cell.nx * light.light.0 + cell.ny * light.light.1 + cell.nz * light.light.2)
            .clamp(0.0, 1.0);
        let sheen = (wet * (0.50 + 0.50 * ndotl)).clamp(0.0, 1.0);

        let ch = if sheen > 0.76 && cell.grain > 0.58 {
            '-'
        } else if sheen > 0.48 && cell.grain > 0.74 {
            '.'
        } else {
            ' '
        };
        let fg = shore_bg.lerp(p.fg_wet_sand, smoothstep(0.22, 0.85, sheen) * 0.75);
        return ShadedCell { ch, fg, bg };
    }

    let ch = if cell.grain > 0.975 { '.' } else { ' ' };
    let fg = shore_bg.lerp(p.fg_dry_sand, 0.55);

    ShadedCell { ch, fg, bg }
}

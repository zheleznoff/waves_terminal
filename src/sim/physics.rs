use std::f32::consts::TAU;

use super::noise::{fbm2, grad_noise2, hash2, sea_octave, smoothstep};
use super::{CellSample, WaveDirection, WaveSim};

const TERMINAL_CHAR_ASPECT: f32 = 0.48;

impl WaveSim {
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.12);
        self.time += dt;
        let t = self.time;

        let primary_period = self.params.tide_period.clamp(6.0, 60.0);
        let macro_period = primary_period * 2.8;
        let secondary_period = primary_period * 0.6;

        let phase_a = (t * TAU) / primary_period;
        let warped_a = phase_a + 0.25 * phase_a.sin();
        let tide_a = 0.5 - 0.5 * warped_a.cos();

        let prev_phase_a = ((t - 0.05) * TAU) / primary_period;
        let prev_warped_a = prev_phase_a + 0.25 * prev_phase_a.sin();
        let prev_tide_a = 0.5 - 0.5 * prev_warped_a.cos();
        let tide_velocity = (tide_a - prev_tide_a) / 0.05;

        let macro_mod = 0.5 + 0.5 * ((t * TAU) / macro_period).sin();

        let phase_b = (t * TAU) / secondary_period + 2.3;
        let warped_b = phase_b + 0.22 * phase_b.sin();
        let tide_b = 0.5 - 0.5 * warped_b.cos();
        let vel_b = (warped_b.sin() * (1.0 + 0.22 * phase_b.cos())) * 0.5;

        self.tide_level = (tide_a * 0.82 + macro_mod * 0.18).clamp(0.0, 1.0);
        self.tide_velocity = tide_velocity;

        let shore_base_a = 0.30 + tide_a * (0.44 + 0.09 * macro_mod);
        let shore_base_b = 0.16 + tide_b * 0.38;
        let flood_boost = (tide_velocity * 2.4).clamp(-0.35, 1.0);
        let b_advancing = smoothstep(-0.08, 0.30, vel_b);

        let w = self.width.max(1);
        let h = self.height.max(1);
        let inv_w = 1.0 / w as f32;
        let inv_h = 1.0 / h as f32;

        let diag_span = ((w as f32 * TERMINAL_CHAR_ASPECT).hypot(h as f32)).max(14.0);
        let world_scale = (3.8 / diag_span.powf(0.55)) * self.params.wave_scale.clamp(0.5, 2.5);
        let foam_gain = self.params.foam_intensity.clamp(0.0, 2.0);
        let direction = self.params.direction;
        let (dir_x, dir_y) = direction.flow_vector();

        for y in 0..h {
            let ny = (y as f32 + 0.5) * inv_h;
            let wy = y as f32 * world_scale;

            for x in 0..w {
                let nx = (x as f32 + 0.5) * inv_w;
                let wx = x as f32 * TERMINAL_CHAR_ASPECT * world_scale;

                let (coast_progress, crest_param) = coastal_coords(direction, nx, ny);

                let shore_curve_a = 0.050 * (crest_param * 3.2 + t * 0.16).sin()
                    + 0.028 * (crest_param * 6.4 - t * 0.21 + 1.1).sin()
                    + 0.055 * (fbm2(crest_param * 2.4, t * 0.09) - 0.5);

                let shore_curve_b = 0.044 * (crest_param * 3.8 - t * 0.18 + 2.4).sin()
                    + 0.042 * (fbm2(crest_param * 2.8 + 9.2, t * 0.12) - 0.5);

                let depth_a = (shore_base_a + shore_curve_a) - coast_progress;
                let depth_b = (shore_base_b + shore_curve_b) - coast_progress;
                let depth = depth_a.max(depth_b);

                let ocean_h = sample_ocean_height(wx, wy, dir_x, dir_y, t);
                let swell_damp = smoothstep(-0.04, 0.24, depth);
                let surface_h = ocean_h * (0.18 + 0.82 * swell_damp);

                let idx = y * w + x;
                self.heights[idx] = surface_h;

                let flow_x = wx - t * 0.22 * dir_x;
                let flow_y = wy - t * 0.22 * dir_y;
                let f1 = grad_noise2(flow_x * 2.3, flow_y * 2.3);
                let f2 = grad_noise2(flow_x * 4.7 + 7.3, flow_y * 4.7 - 3.1);
                let lace_ridge = 1.0 - (f1 * 2.0 - 1.0).abs();
                let lace = (lace_ridge * 0.64 + f2 * 0.36).clamp(0.0, 1.0);

                let lip_width = 0.048 + 0.018 * flood_boost.max(0.0);
                let edge_a = if depth_a > 0.0 {
                    let norm = (depth_a / lip_width).clamp(0.0, 1.0);
                    let lip = (1.0 - smoothstep(0.0, 0.32, norm)) * (0.64 + 0.36 * lace);
                    let filigree =
                        (1.0 - smoothstep(0.16, 1.0, norm)) * smoothstep(0.54, 0.90, lace) * 0.52;
                    (lip.max(filigree) * (0.80 + 0.20 * flood_boost.max(0.0))).clamp(0.0, 1.0)
                } else {
                    0.0
                };

                let edge_b = if depth_b > 0.0 && depth_b < 0.055 && b_advancing > 0.06 {
                    let norm = (depth_b / 0.055).clamp(0.0, 1.0);
                    ((1.0 - smoothstep(0.0, 0.42, norm)) * (0.62 + 0.38 * lace) * b_advancing * 0.78)
                        .clamp(0.0, 1.0)
                } else {
                    0.0
                };

                let whitecap = if depth > 0.18 {
                    smoothstep(0.80, 0.97, ocean_h)
                        * smoothstep(0.55, 0.90, lace)
                        * smoothstep(0.18, 0.38, depth)
                        * 0.38
                } else {
                    0.0
                };

                let wet = &mut self.wetness[idx];
                if depth > 0.0 {
                    *wet = (*wet + dt * 5.0).min(1.0);
                } else {
                    let dry_rate = 0.095 + 0.045 * f1;
                    *wet = (*wet - dt * dry_rate).max(0.0);
                }

                let trail = &mut self.foam_trail[idx];
                let deposit = (edge_a * 0.84).max(edge_b * 0.66);
                if deposit > *trail {
                    *trail = deposit;
                } else {
                    let decay = if depth > 0.0 { 0.45 } else { 0.72 };
                    *trail = (*trail - dt * decay * (0.75 + 0.55 * (1.0 - lace))).max(0.0);
                }

                let foam = (edge_a
                    .max(edge_b * 0.90)
                    .max(*trail * (0.55 + 0.45 * lace))
                    .max(whitecap)
                    * foam_gain)
                    .clamp(0.0, 1.0);

                self.cells[idx] = CellSample {
                    depth,
                    height: surface_h,
                    nx: 0.0,
                    ny: 0.0,
                    nz: 1.0,
                    foam,
                    wetness: *wet,
                    grain: hash2(x as u32, y as u32),
                };
            }
        }

        let slope_x = 1.65 / TERMINAL_CHAR_ASPECT;
        let slope_y = 1.65;

        for y in 0..h {
            let ym = y.saturating_sub(1);
            let yp = (y + 1).min(h - 1);

            for x in 0..w {
                let xm = x.saturating_sub(1);
                let xp = (x + 1).min(w - 1);

                let dh_dx = (self.heights[y * w + xp] - self.heights[y * w + xm]) * 0.5;
                let dh_dy = (self.heights[yp * w + x] - self.heights[ym * w + x]) * 0.5;

                let nx = -dh_dx * slope_x;
                let ny = -dh_dy * slope_y;
                let nz = 1.0_f32;
                let inv_len = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();

                let cell = &mut self.cells[y * w + x];
                cell.nx = nx * inv_len;
                cell.ny = ny * inv_len;
                cell.nz = nz * inv_len;
            }
        }
    }
}

#[inline]
fn coastal_coords(direction: WaveDirection, nx: f32, ny: f32) -> (f32, f32) {
    match direction {
        WaveDirection::TopLeftToBottomRight => corner_coords(nx, ny),
        WaveDirection::TopRightToBottomLeft => corner_coords(1.0 - nx, ny),
        WaveDirection::BottomRightToTopLeft => corner_coords(1.0 - nx, 1.0 - ny),
        WaveDirection::BottomLeftToTopRight => corner_coords(nx, 1.0 - ny),
        WaveDirection::LeftToRight => edge_coords(nx, ny),
        WaveDirection::RightToLeft => edge_coords(1.0 - nx, ny),
        WaveDirection::TopToBottom => edge_coords(ny, nx),
        WaveDirection::BottomToTop => edge_coords(1.0 - ny, nx),
    }
}

#[inline]
fn corner_coords(mx: f32, my: f32) -> (f32, f32) {
    let rx = mx + 0.24;
    let ry = my + 0.24;
    let radial = (rx.hypot(ry) - 0.3394) / 1.415;
    let diag = 0.5 * (mx + my);
    let progress = (radial * 0.65 + diag * 0.35).clamp(0.0, 1.25);
    let crest_param = ry.atan2(rx);
    (progress, crest_param)
}

#[inline]
fn edge_coords(along: f32, across: f32) -> (f32, f32) {
    let centered = (across - 0.5) * 2.0;
    let gentle_bow = 0.06 * centered * centered;
    let progress = (along + gentle_bow).clamp(0.0, 1.25);
    let crest_param = across * 1.55;
    (progress, crest_param)
}

#[inline]
fn sample_ocean_height(wx: f32, wy: f32, dir_x: f32, dir_y: f32, t: f32) -> f32 {
    let drift = t * 0.34;
    let flow_x = wx - drift * dir_x;
    let flow_y = wy - drift * dir_y;

    let mut px = flow_x * 0.46;
    let mut py = flow_y * 0.46;
    let mut amp = 0.56;
    let mut choppy = 1.95;
    let mut h = 0.0;
    let mut norm = 0.0;

    for i in 0..3 {
        let local_t = t * (0.30 + i as f32 * 0.12);
        let d1 = sea_octave(px + local_t * 0.55, py + local_t * 0.55, choppy);
        let d2 = sea_octave(px - local_t * 0.34, py + local_t * 0.24, choppy);
        h += (d1 + d2) * 0.5 * amp;
        norm += amp;

        let rx = 1.62 * px + 1.18 * py;
        let ry = -1.18 * px + 1.62 * py;
        px = rx;
        py = ry;
        amp *= 0.44;
        choppy = 1.0 + (choppy - 1.0) * 0.78;
    }

    let seascape = h / norm;

    let u = wx * dir_x + wy * dir_y;
    let v = -wx * dir_y + wy * dir_x;
    let warp = (fbm2(wx * 0.20 - t * 0.04 * dir_x, wy * 0.20 - t * 0.04 * dir_y) - 0.5) * 1.4;
    let long_swell = (0.5 + 0.5 * (u * 0.85 - t * 0.55 + warp + 0.35 * (v * 0.45).sin()).sin())
        .powf(1.4);

    (seascape * 0.76 + long_swell * 0.24).clamp(0.0, 1.0)
}

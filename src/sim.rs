pub mod noise;
mod physics;
mod types;

pub use noise::smoothstep;
pub use types::{CellSample, SimParams, TidePhase, WaveDirection};

pub struct WaveSim {
    width: usize,
    height: usize,
    params: SimParams,
    pub time: f32,
    pub tide_level: f32,
    pub tide_velocity: f32,
    heights: Vec<f32>,
    wetness: Vec<f32>,
    foam_trail: Vec<f32>,
    cells: Vec<CellSample>,
}

impl WaveSim {
    pub fn new(width: usize, height: usize) -> Self {
        Self::with_params(width, height, SimParams::default())
    }

    pub fn with_params(width: usize, height: usize, params: SimParams) -> Self {
        let len = width * height;
        let mut sim = Self {
            width,
            height,
            params,
            time: 0.0,
            tide_level: 0.5,
            tide_velocity: 0.0,
            heights: vec![0.0; len],
            wetness: vec![0.0; len],
            foam_trail: vec![0.0; len],
            cells: vec![CellSample::default(); len],
        };

        for _ in 0..30 {
            sim.step(0.08);
        }
        sim
    }

    pub fn direction(&self) -> WaveDirection {
        self.params.direction
    }

    pub fn set_direction(&mut self, direction: WaveDirection) {
        self.params.direction = direction;
    }

    pub fn resize(&mut self, new_w: usize, new_h: usize) {
        if new_w == self.width && new_h == self.height {
            return;
        }
        let old_w = self.width.max(1);
        let old_h = self.height.max(1);
        let new_len = new_w * new_h;
        let mut new_wet = vec![0.0; new_len];
        let mut new_foam = vec![0.0; new_len];

        for y in 0..new_h {
            let sy = (y * old_h) / new_h.max(1);
            for x in 0..new_w {
                let sx = (x * old_w) / new_w.max(1);
                let src = sy * old_w + sx;
                let dst = y * new_w + x;
                if src < self.wetness.len() {
                    new_wet[dst] = self.wetness[src];
                    new_foam[dst] = self.foam_trail[src];
                }
            }
        }

        self.width = new_w;
        self.height = new_h;
        self.heights.resize(new_len, 0.0);
        self.wetness = new_wet;
        self.foam_trail = new_foam;
        self.cells.resize(new_len, CellSample::default());
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn cells(&self) -> &[CellSample] {
        &self.cells
    }

    pub fn phase(&self) -> TidePhase {
        if self.tide_velocity > 0.015 {
            TidePhase::Flood
        } else if self.tide_velocity < -0.015 {
            TidePhase::Ebb
        } else if self.tide_level > 0.55 {
            TidePhase::High
        } else {
            TidePhase::Low
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eight_directions_flow_from_source_toward_opposite_side() {
        let w = 60;
        let h = 20;
        let sample_at = |sim: &WaveSim, x: usize, y: usize| sim.cells()[y * w + x].depth;

        let checks = [
            (WaveDirection::TopLeftToBottomRight, (0, 0), (w - 1, h - 1)),
            (WaveDirection::TopRightToBottomLeft, (w - 1, 0), (0, h - 1)),
            (WaveDirection::BottomRightToTopLeft, (w - 1, h - 1), (0, 0)),
            (WaveDirection::BottomLeftToTopRight, (0, h - 1), (w - 1, 0)),
            (WaveDirection::LeftToRight, (0, h / 2), (w - 1, h / 2)),
            (WaveDirection::RightToLeft, (w - 1, h / 2), (0, h / 2)),
            (WaveDirection::TopToBottom, (w / 2, 0), (w / 2, h - 1)),
            (WaveDirection::BottomToTop, (w / 2, h - 1), (w / 2, 0)),
        ];

        for (dir, (sx, sy), (tx, ty)) in checks {
            let params = SimParams {
                direction: dir,
                ..SimParams::default()
            };
            let sim = WaveSim::with_params(w, h, params);
            assert!(
                sample_at(&sim, sx, sy) > sample_at(&sim, tx, ty),
                "direction {:?} should be deeper at source ({},{}) than target ({},{})",
                dir,
                sx,
                sy,
                tx,
                ty
            );
        }
    }

    #[test]
    fn surface_normals_are_normalized() {
        let sim = WaveSim::new(50, 20);
        for cell in sim.cells() {
            let len = (cell.nx * cell.nx + cell.ny * cell.ny + cell.nz * cell.nz).sqrt();
            assert!((len - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn resize_updates_dimensions_and_preserves_cell_count() {
        let mut sim = WaveSim::new(40, 20);
        sim.resize(80, 30);
        assert_eq!(sim.width(), 80);
        assert_eq!(sim.height(), 30);
        assert_eq!(sim.cells().len(), 80 * 30);
    }
}

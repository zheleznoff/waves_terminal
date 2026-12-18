#[derive(Debug, Clone, Copy)]
pub struct SimParams {
    pub tide_period: f32,
    pub wave_scale: f32,
    pub foam_intensity: f32,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            tide_period: 20.0,
            wave_scale: 1.0,
            foam_intensity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CellSample {
    pub depth: f32,
    pub height: f32,
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
    pub foam: f32,
    pub wetness: f32,
    pub grain: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TidePhase {
    Flood,
    High,
    Ebb,
    Low,
}

impl TidePhase {
    pub fn label(self) -> &'static str {
        match self {
            TidePhase::Flood => "rising tide",
            TidePhase::High => "high tide",
            TidePhase::Ebb => "ebbing tide",
            TidePhase::Low => "low tide",
        }
    }
}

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
    pub fn label_ru(self) -> &'static str {
        match self {
            TidePhase::Flood => "прилив",
            TidePhase::High => "высокая вода",
            TidePhase::Ebb => "отлив",
            TidePhase::Low => "тихая вода",
        }
    }
}

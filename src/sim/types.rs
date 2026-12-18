use std::f32::consts::FRAC_1_SQRT_2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WaveDirection {
    #[default]
    TopLeftToBottomRight,
    TopRightToBottomLeft,
    BottomRightToTopLeft,
    BottomLeftToTopRight,
    LeftToRight,
    RightToLeft,
    TopToBottom,
    BottomToTop,
}

impl WaveDirection {
    pub const ALL: [WaveDirection; 8] = [
        WaveDirection::TopLeftToBottomRight,
        WaveDirection::TopRightToBottomLeft,
        WaveDirection::BottomRightToTopLeft,
        WaveDirection::BottomLeftToTopRight,
        WaveDirection::LeftToRight,
        WaveDirection::RightToLeft,
        WaveDirection::TopToBottom,
        WaveDirection::BottomToTop,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::TopLeftToBottomRight => 1,
            Self::TopRightToBottomLeft => 2,
            Self::BottomRightToTopLeft => 3,
            Self::BottomLeftToTopRight => 4,
            Self::LeftToRight => 5,
            Self::RightToLeft => 6,
            Self::TopToBottom => 7,
            Self::BottomToTop => 8,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::TopLeftToBottomRight => "tl-br",
            Self::TopRightToBottomLeft => "tr-bl",
            Self::BottomRightToTopLeft => "br-tl",
            Self::BottomLeftToTopRight => "bl-tr",
            Self::LeftToRight => "l-r",
            Self::RightToLeft => "r-l",
            Self::TopToBottom => "t-b",
            Self::BottomToTop => "b-t",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::TopLeftToBottomRight => "Top-Left -> Bottom-Right",
            Self::TopRightToBottomLeft => "Top-Right -> Bottom-Left",
            Self::BottomRightToTopLeft => "Bottom-Right -> Top-Left",
            Self::BottomLeftToTopRight => "Bottom-Left -> Top-Right",
            Self::LeftToRight => "Left -> Right",
            Self::RightToLeft => "Right -> Left",
            Self::TopToBottom => "Top -> Bottom",
            Self::BottomToTop => "Bottom -> Top",
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[self.index() % Self::ALL.len()]
    }

    pub fn flow_vector(self) -> (f32, f32) {
        match self {
            Self::TopLeftToBottomRight => (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
            Self::TopRightToBottomLeft => (-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
            Self::BottomRightToTopLeft => (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
            Self::BottomLeftToTopRight => (FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
            Self::LeftToRight => (1.0, 0.0),
            Self::RightToLeft => (-1.0, 0.0),
            Self::TopToBottom => (0.0, 1.0),
            Self::BottomToTop => (0.0, -1.0),
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "1" | "tl-br" | "tl" | "se" => Some(Self::TopLeftToBottomRight),
            "2" | "tr-bl" | "tr" | "sw" => Some(Self::TopRightToBottomLeft),
            "3" | "br-tl" | "br" | "nw" => Some(Self::BottomRightToTopLeft),
            "4" | "bl-tr" | "bl" | "ne" => Some(Self::BottomLeftToTopRight),
            "5" | "l-r" | "lr" | "left" | "e" => Some(Self::LeftToRight),
            "6" | "r-l" | "rl" | "right" | "w" => Some(Self::RightToLeft),
            "7" | "t-b" | "tb" | "top" | "down" | "s" => Some(Self::TopToBottom),
            "8" | "b-t" | "bt" | "bottom" | "up" | "n" => Some(Self::BottomToTop),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SimParams {
    pub tide_period: f32,
    pub wave_scale: f32,
    pub foam_intensity: f32,
    pub direction: WaveDirection,
}

impl Default for SimParams {
    fn default() -> Self {
        Self {
            tide_period: 20.0,
            wave_scale: 1.0,
            foam_intensity: 1.0,
            direction: WaveDirection::default(),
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

//! 배지 그리기 기본 도구

pub mod badges;
mod format;
pub mod mascot;

pub use format::{format_commas, format_compact, format_short};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl Sky {
    pub const fn at_hour(hour: u32) -> Self {
        match hour {
            6..=11 => Self::Dawn,
            12..=17 => Self::Day,
            18..=21 => Self::Dusk,
            _ => Self::Night,
        }
    }

    pub const fn default_for(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self::Day,
            Mode::Dark => Self::Night,
        }
    }

    pub const fn mode(self) -> Mode {
        match self {
            Self::Dawn | Self::Day => Mode::Light,
            Self::Dusk | Self::Night => Mode::Dark,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Dawn => "dawn",
            Self::Day => "day",
            Self::Dusk => "dusk",
            Self::Night => "night",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub mode: Mode,
    pub sky: Sky,
}

impl Look {
    pub const fn plain(mode: Mode) -> Self {
        Self {
            mode,
            sky: Sky::default_for(mode),
        }
    }

    pub const fn dynamic(sky: Sky) -> Self {
        Self {
            mode: sky.mode(),
            sky,
        }
    }
}

//! 마스코트(TOCHI, BURNIE) 스프라이트 에셋을 읽는다.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::OnceLock;

const TOCHI_JSON: &str = include_str!("../../assets/tochi.json");
const BURNIE_JSON: &str = include_str!("../../assets/burnie.json");

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MascotKind {
    #[default]
    Tochi,
    Burnie,
}

impl MascotKind {
    /// 배지에 쓰는 대문자 이름이다.
    pub fn name(self) -> &'static str {
        match self {
            MascotKind::Tochi => "TOCHI",
            MascotKind::Burnie => "BURNIE",
        }
    }
}

impl FromStr for MascotKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "tochi" => Ok(MascotKind::Tochi),
            "burnie" => Ok(MascotKind::Burnie),
            _ => Err(format!("알 수 없는 마스코트: {s} (tochi 또는 burnie)")),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Palettes {
    pub light: HashMap<char, String>,
    pub dark: HashMap<char, String>,
}

#[derive(Debug, Deserialize)]
pub struct Motion {
    #[serde(rename = "type")]
    pub kind: String,
    pub amplitude_px: f64,
    pub period_s: f64,
}

#[derive(Debug, Deserialize)]
pub struct Aura {
    pub glow: u32,
    pub embers: u32,
}

#[derive(Debug, Deserialize)]
pub struct Stage {
    pub id: u8,
    pub name: String,
    pub expression: String,
    pub frames: Vec<Vec<String>>,
    pub blink: Vec<String>,
    pub motion: Motion,
    pub aura: Aura,
}

#[derive(Debug, Deserialize, Default)]
pub struct Particles {
    #[serde(default)]
    pub ember: Vec<String>,
    #[serde(default)]
    pub spark: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Mascot {
    #[serde(skip)]
    kind: MascotKind,
    pub palettes: Palettes,
    pub levels: Vec<Stage>,
    #[serde(default)]
    pub particles: Particles,
}

impl Mascot {
    pub fn name(&self) -> &'static str {
        self.kind.name()
    }

    /// `level_for`로 구한 레벨의 이름이다.
    pub fn stage_name(&self, level: u8) -> &str {
        &self.stage(level).name
    }

    pub(super) fn stage(&self, level: u8) -> &Stage {
        self.levels
            .iter()
            .find(|stage| stage.id == level)
            .expect("마스코트에 해당 레벨이 없다")
    }

    /// 내장 에셋이다.
    pub fn builtin(kind: MascotKind) -> &'static Mascot {
        static TOCHI: OnceLock<Mascot> = OnceLock::new();
        static BURNIE: OnceLock<Mascot> = OnceLock::new();
        let (cell, json) = match kind {
            MascotKind::Tochi => (&TOCHI, TOCHI_JSON),
            MascotKind::Burnie => (&BURNIE, BURNIE_JSON),
        };
        cell.get_or_init(|| {
            let mut mascot: Self =
                serde_json::from_str(json).expect("마스코트 에셋 형식이 올바르지 않다");
            mascot.kind = kind;
            mascot
        })
    }
}

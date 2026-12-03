//! 배지 테마와 SVG 렌더러.

mod achievement_card;
mod compact;
mod kiln_gauge;
mod scene_card;
mod svg;

use chrono::NaiveDate;

use crate::level::{level_for, LEVEL_THRESHOLDS};

use super::{format_commas, mascot::Mascot, Look, Mode};
use svg::{box_path, path, rect, reveal, Element};

const MAX_LEVEL: u8 = (LEVEL_THRESHOLDS.len() - 1) as u8;

#[derive(Debug)]
pub struct BadgeData {
    pub total: u64,
    pub streak: u32,
    pub start: NaiveDate,
    pub daily: Vec<u64>,
    pub login: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    SceneCard,
    Compact,
    KilnGauge,
    AchievementCard,
}

impl Theme {
    pub const ALL: [Self; 4] = [
        Self::SceneCard,
        Self::Compact,
        Self::KilnGauge,
        Self::AchievementCard,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            Self::SceneCard => "scene-card",
            Self::Compact => "compact",
            Self::KilnGauge => "kiln-gauge",
            Self::AchievementCard => "achievement-card",
        }
    }

    const fn size(self) -> (i32, i32) {
        match self {
            Self::SceneCard => (846, 225),
            Self::Compact => (336, 64),
            Self::KilnGauge => (448, 146),
            Self::AchievementCard => (504, 174),
        }
    }
}

fn level_label(level: u8) -> String {
    format!("LV.{level}/{MAX_LEVEL}")
}

struct BadgeColors {
    paper: &'static str,
    ink: &'static str,
    sub: &'static str,
    rule: &'static str,
    accent: &'static str,
    tray: &'static str,
    chalk: &'static str,
    key: &'static str,
    coal: [&'static str; 5],
}

fn colors(mode: Mode) -> BadgeColors {
    match mode {
        Mode::Light => BadgeColors {
            paper: "#f9edda",
            ink: "#382b3b",
            sub: "#695468",
            rule: "#cab49e",
            accent: "#a33f39",
            tray: "#30253b",
            chalk: "#fff1d9",
            key: "#d5bfd3",
            coal: ["#4c3b52", "#925066", "#cb665d", "#fa9969", "#ffdb94"],
        },
        Mode::Dark => BadgeColors {
            paper: "#182330",
            ink: "#fff0d9",
            sub: "#b5c4d1",
            rule: "#425464",
            accent: "#ffae78",
            tray: "#182330",
            chalk: "#fff0d9",
            key: "#b5c4d1",
            coal: ["#344253", "#874854", "#c65e52", "#f39460", "#ffd58a"],
        },
    }
}

fn paper_coal(mode: Mode, colors: &BadgeColors) -> &[&'static str; 5] {
    const PAPER_COAL: [&str; 5] = ["#deceba", "#98504e", "#c26842", "#e68e40", "#f7bc50"];
    match mode {
        Mode::Light => &PAPER_COAL,
        Mode::Dark => &colors.coal,
    }
}

fn coal_strip(
    defs: &mut Element,
    parent: &mut Element,
    name: &str,
    bins: &[usize],
    (x, y): (i32, i32),
    (step, size): (i32, i32),
    ramp: &[&str; 5],
) {
    let mut empty = String::new();
    let mut lit: Vec<(usize, String)> = Vec::new();
    let mut glints = String::new();
    for (i, &grade) in bins.iter().enumerate() {
        let px = x + i as i32 * step;
        box_path(&mut empty, px, y, size, size);
        if grade != 0 {
            // Emit the layers in the order their grades first appear.
            let index = lit
                .iter()
                .position(|&(seen, _)| seen == grade)
                .unwrap_or_else(|| {
                    lit.push((grade, String::new()));
                    lit.len() - 1
                });
            box_path(&mut lit[index].1, px, y, size, size);
        }
        if grade >= 3 && size >= 5 {
            box_path(&mut glints, px + 1, y + 1, size / 2, 1);
        }
    }
    path(parent, &empty, ramp[0]);
    let width = (bins.len() as i32 - 1) * step + size;
    let hot = reveal(defs, parent, name, (x, y, width, step), step as usize);
    for (grade, commands) in lit {
        path(hot, &commands, ramp[grade]);
    }
    if !glints.is_empty() {
        path(hot, &glints, "#ffe6b1");
    }
}

fn latest_bins(bins: &[usize], count: usize) -> Vec<usize> {
    let recent = &bins[bins.len().saturating_sub(count)..];
    let mut padded = vec![0; count - recent.len()];
    padded.extend_from_slice(recent);
    padded
}

type DrawBadge = fn(&mut Element, &mut Element, Look, &BadgeData, &Mascot, u8);

/// 배지 테마를 SVG 문서로 그린다.
pub fn render_badge(theme: Theme, look: Look, data: &BadgeData, mascot: &Mascot) -> String {
    let (draw, description): (DrawBadge, _) = match theme {
        Theme::SceneCard => (
            scene_card::scene_card,
            "52 weeks of daily token usage by the campfire.",
        ),
        Theme::Compact => (compact::compact, "Seven coals show the last seven days."),
        Theme::KilnGauge => (
            kiln_gauge::kiln_gauge,
            "The tube measures progress within the level. The 14 vents show daily burn.",
        ),
        Theme::AchievementCard => (
            achievement_card::achievement_card,
            "Streak milestone and the most recent 21 days of token usage.",
        ),
    };
    let (w, h) = theme.size();
    let level = level_for(data.total);
    let mode_name = match look.mode {
        Mode::Light => "light",
        Mode::Dark => "dark",
    };
    let border = match theme {
        Theme::KilnGauge => kiln_gauge::rim_color(look.mode),
        _ => colors(look.mode).rule,
    };
    let mut root = Element::new(
        "svg",
        [
            ("xmlns", "http://www.w3.org/2000/svg"),
            ("width", &w.to_string()),
            ("height", &h.to_string()),
            ("viewBox", &format!("0 0 {w} {h}")),
            ("shape-rendering", "crispEdges"),
            ("role", "img"),
            ("aria-labelledby", "title desc"),
        ],
    );
    root.node("title", [("id", "title")]).set_text(format!(
        "{} · {} {} · {} tokens burned",
        mascot.name(),
        level_label(level),
        mascot.stage(level).name,
        format_commas(data.total),
    ));
    root.node("desc", [("id", "desc")]).set_text(format!(
        "{}, {mode_name}. Level {level}, {} day streak. {description}",
        theme.slug(),
        data.streak,
    ));

    let mut defs = Element::new("defs", []);
    let clip = defs.node("clipPath", [("id", "frame")]);
    rect(clip, 0, 0, w, h, "white", 10);
    let mut card = Element::new("g", [("clip-path", "url(#frame)")]);
    draw(&mut defs, &mut card, look, data, mascot, level);
    let rim = rect(&mut card, 0, 0, w, h, "none", 10);
    rim.add_attr("stroke", border);
    rim.add_attr("stroke-width", "2");
    root.push(defs);
    root.push(card);
    root.document()
}

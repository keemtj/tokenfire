//! 터미널 폭에 맞춰 마스코트, 로고와 레벨 정보를 그린다.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;
use tokenfire_core::render::format_commas;
use tokenfire_core::render::mascot::{Mascot, MascotKind, Palettes};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const LOGO_JSON: &str = include_str!("../assets/logo.json");
const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
pub(crate) const ACCENT: [u8; 3] = [255, 173, 84];
pub(crate) const RAIL: [u8; 3] = [130, 144, 166];
const GAP: usize = 3;

#[derive(Debug)]
pub struct HeaderInfo {
    pub mascot: MascotKind,
    pub level: u8,
    pub stage_name: String,
    pub total: u64,
    pub login: Option<String>,
    /// 최고 레벨이면 `None`이다.
    pub progress: Option<f64>,
}

impl HeaderInfo {
    pub fn new(mascot: MascotKind, total: u64, login: Option<String>) -> Self {
        let level = tokenfire_core::level::level_for(total);
        Self {
            mascot,
            level,
            stage_name: Mascot::builtin(mascot).stage_name(level).into(),
            total,
            login,
            progress: tokenfire_core::level::progress(total),
        }
    }

    pub(crate) fn preview(&self, width: usize) -> String {
        let mut summary = Summary::new(self);
        summary.login = None;
        summary.compact(width)
    }
}

#[derive(Deserialize)]
struct Logo {
    palettes: Palettes,
    variants: HashMap<String, Vec<String>>,
}

fn logo() -> &'static Logo {
    static LOGO: OnceLock<Logo> = OnceLock::new();
    LOGO.get_or_init(|| serde_json::from_str(LOGO_JSON).expect("로고 에셋 형식이 올바르지 않다"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Ink {
    rgb: [u8; 3],
    index: Option<u8>,
}

impl Ink {
    fn new(rgb: [u8; 3], truecolor: bool) -> Self {
        let index = (!truecolor).then(|| nearest_xterm(rgb));
        Self { rgb, index }
    }

    fn from_hex(hex: &str, truecolor: bool) -> Option<Self> {
        let hex = hex.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let red = u8::from_str_radix(&hex[..2], 16).ok()?;
        let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let blue = u8::from_str_radix(&hex[4..], 16).ok()?;
        Some(Self::new([red, green, blue], truecolor))
    }

    fn sgr(self, code: u8) -> String {
        if let Some(index) = self.index {
            format!("{code};5;{index}")
        } else {
            let [red, green, blue] = self.rgb;
            format!("{code};2;{red};{green};{blue}")
        }
    }
}

fn nearest_xterm(rgb: [u8; 3]) -> u8 {
    let cube = (0..216).map(|index| [CUBE[index / 36], CUBE[index / 6 % 6], CUBE[index % 6]]);
    let grays = (8..=238).step_by(10).map(|gray| [gray; 3]);
    let (index, _) = cube
        .chain(grays)
        .enumerate()
        .min_by_key(|(_, candidate)| {
            rgb.iter()
                .zip(candidate)
                .map(|(&source, &target)| (i32::from(source) - i32::from(target)).pow(2))
                .sum::<i32>()
        })
        .expect("256색 팔레트가 비어 있지 않다");
    16 + index as u8
}

fn paint(value: &str, foreground: Option<Ink>, background: Option<Ink>, bold: bool) -> String {
    if value.is_empty() || (!bold && foreground.is_none() && background.is_none()) {
        return value.to_owned();
    }
    let parameters = [
        bold.then(|| "1".to_owned()),
        foreground.map(|ink| ink.sgr(38)),
        background.map(|ink| ink.sgr(48)),
    ];
    let parameters: Vec<_> = parameters.into_iter().flatten().collect();
    format!("\x1b[{}m{value}\x1b[0m", parameters.join(";"))
}

pub(crate) fn style_text(value: &str, rgb: Option<[u8; 3]>, bold: bool, truecolor: bool) -> String {
    paint(value, rgb.map(|rgb| Ink::new(rgb, truecolor)), None, bold)
}

/// 두 픽셀 행을 반칸 블록 한 줄로 그린다. `.`과 없는 픽셀은 투명하다.
pub fn half_blocks(
    rows: &[String],
    palette: &HashMap<char, String>,
    truecolor: bool,
) -> Vec<String> {
    let palette: HashMap<_, _> = palette
        .iter()
        .filter(|&(&pixel, _)| pixel != '.')
        .filter_map(|(&pixel, hex)| Some((pixel, Ink::from_hex(hex, truecolor)?)))
        .collect();
    let pixels = |row: &str| -> Vec<_> {
        row.chars()
            .map(|pixel| palette.get(&pixel).copied())
            .collect()
    };
    rows.chunks(2)
        .map(|pair| {
            let upper = pixels(&pair[0]);
            let lower = pixels(pair.get(1).map_or("", String::as_str));
            let cells: Vec<_> = (0..upper.len().max(lower.len()))
                .map(|column| {
                    let top = upper.get(column).copied().flatten();
                    let bottom = lower.get(column).copied().flatten();
                    match (top, bottom) {
                        (Some(top), Some(bottom)) if top == bottom => ('█', Some(top), None),
                        (Some(_), _) => ('▀', top, bottom),
                        (None, Some(_)) => ('▄', bottom, None),
                        (None, None) => (' ', None, None),
                    }
                })
                .collect();
            let mut line = String::new();
            for run in cells
                .chunk_by(|&(_, fg, bg), &(_, next_fg, next_bg)| (fg, bg) == (next_fg, next_bg))
            {
                let glyphs: String = run.iter().map(|&(glyph, _, _)| glyph).collect();
                let (_, foreground, background) = run[0];
                line.push_str(&paint(&glyphs, foreground, background, false));
            }
            line
        })
        .collect()
}

fn crop_and_scale(rows: &[String], max_width: usize, max_height: usize) -> Vec<String> {
    let (mut left, mut top, mut right, mut bottom) = (usize::MAX, rows.len(), 0, 0);
    for (y, row) in rows.iter().enumerate() {
        for (x, _) in row.bytes().enumerate().filter(|&(_, pixel)| pixel != b'.') {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    if left > right || max_width == 0 || max_height == 0 {
        return Vec::new();
    }
    let width = right - left + 1;
    let height = bottom - top + 1;
    let scale = (max_width as f64 / width as f64)
        .min(max_height as f64 / height as f64)
        .min(1.0);
    let scaled_width = ((width as f64 * scale).round() as usize).max(1);
    let scaled_height = ((height as f64 * scale).round() as usize).max(1);
    let source = |offset, length, scaled| (2 * offset + 1) * length / (2 * scaled);
    (0..scaled_height)
        .map(|y| {
            let row = rows[top + source(y, height, scaled_height)].as_bytes();
            (0..scaled_width)
                .map(|x| char::from(row[left + source(x, width, scaled_width)]))
                .collect()
        })
        .collect()
}

fn take_columns(value: &str, width: usize) -> &str {
    let mut room = width;
    for (index, ch) in value.char_indices() {
        let size = ch.width().unwrap_or(0);
        if size > room {
            return &value[..index];
        }
        room -= size;
    }
    value
}

pub(crate) fn clip(value: &str, width: usize) -> String {
    if value.width() <= width {
        value.to_owned()
    } else if width == 0 {
        String::new()
    } else {
        format!("{}…", take_columns(value, width - 1))
    }
}

pub(crate) fn wrap_to_fit(value: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut line = String::new();
    for mut word in value.split_whitespace() {
        if !line.is_empty() {
            if line.width() + 1 + word.width() <= width {
                line.push(' ');
                line.push_str(word);
                continue;
            }
            lines.push(std::mem::take(&mut line));
        }
        while word.width() > width {
            let piece = take_columns(word, width);
            let bytes = if piece.is_empty() {
                lines.push("…".into());
                word.chars().next().unwrap().len_utf8()
            } else {
                lines.push(piece.to_owned());
                piece.len()
            };
            word = &word[bytes..];
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

struct Summary {
    level: String,
    identity: String,
    total: String,
    tokens: String,
    login: Option<String>,
}

impl Summary {
    fn new(info: &HeaderInfo) -> Self {
        let level = format!("Lv.{}", info.level);
        let total = format_commas(info.total);
        let identity = format!("{level} {}", info.stage_name.replace('\x1b', ""));
        let tokens = format!("{total} tokens");
        let login = info
            .login
            .as_deref()
            .map(|login| format!("@{}", login.replace('\x1b', "")));
        Self {
            level,
            identity,
            total,
            tokens,
            login,
        }
    }

    fn fields(&self) -> impl Iterator<Item = &str> {
        [self.identity.as_str(), self.tokens.as_str()]
            .into_iter()
            .chain(self.login.as_deref())
    }

    fn compact(&self, width: usize) -> String {
        let focused = format!("{} · {}", self.identity, self.tokens);
        let shortest = format!("{} · {}", self.level, self.total);
        let candidates = [
            self.fields().collect::<Vec<_>>().join(" · "),
            focused,
            format!("{} · {}", self.identity, self.total),
            format!("{} · {}", self.level, self.tokens),
        ];
        candidates
            .into_iter()
            .find(|line| line.width() <= width)
            .unwrap_or_else(|| clip(&shortest, width))
    }

    fn lines(&self, width: usize) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for field in self.fields() {
            if let Some(last) = lines.last_mut() {
                if last.width() + 3 + field.width() <= width {
                    last.push_str(" · ");
                    last.push_str(field);
                    continue;
                }
            }
            lines.extend(wrap_to_fit(field, width));
        }
        lines
    }
}

fn progress_line(info: &HeaderInfo, width: usize, truecolor: bool) -> String {
    let accent = Some(Ink::new(ACCENT, truecolor));
    let Some(fraction) = info.progress else {
        return paint("MAX", accent, None, true);
    };
    let fraction = fraction.clamp(0.0, 1.0);
    // 경계의 부동소수점 오차 때문에 반올림이나 채움 칸이 밀리지 않도록 한다.
    let percent = ((fraction * 100.0).next_up().round() as u8).min(99);
    let label = format!("{percent}% → Lv.{}", u16::from(info.level) + 1);
    let slots = width.saturating_sub(label.width() + 1).min(14);
    let filled = (fraction * slots as f64).next_up().floor() as usize;
    let fill = paint(&"━".repeat(filled), accent, None, false);
    let rail = paint(
        &"░".repeat(slots - filled),
        Some(Ink::new(RAIL, truecolor)),
        None,
        false,
    );
    format!("{fill}{rail} {label}")
}

/// 레벨과 누적 사용량을 폭에 맞춰 터미널 헤더로 그린다.
pub fn render_header(info: &HeaderInfo, width: usize, truecolor: bool) -> Vec<String> {
    let summary = Summary::new(info);
    render_layout(
        info.mascot,
        info.level,
        width,
        truecolor,
        |room| summary.compact(room),
        |room| {
            let mut lines = summary.lines(room);
            lines.push(progress_line(info, room, truecolor));
            lines
        },
    )
}

/// 첫 동기화 전에는 레벨 0 마스코트와 전달받은 안내를 그린다.
pub fn render_unsynced_header(
    mascot: MascotKind,
    message: &str,
    width: usize,
    truecolor: bool,
) -> Vec<String> {
    render_layout(
        mascot,
        0,
        width,
        truecolor,
        |room| clip(message, room),
        |room| wrap_to_fit(message, room),
    )
}

fn render_layout(
    mascot: MascotKind,
    level: u8,
    width: usize,
    truecolor: bool,
    compact: impl FnOnce(usize) -> String,
    details: impl FnOnce(usize) -> Vec<String>,
) -> Vec<String> {
    let inset = if width >= 12 { "  " } else { "" };
    if width < 40 {
        return vec![format!("{inset}{}", compact(width - inset.len()))];
    }

    let logo_variant = match width {
        102.. => Some(("wide", 20)),
        78.. => Some(("standard", 20)),
        60.. => Some(("compact", 18)),
        _ => None,
    };
    let (mut art_width, mut art_height) = (12, 14);
    let mut right = Vec::new();
    if let Some((variant, max_art_width)) = logo_variant {
        let logo = logo();
        let rows = &logo.variants[variant];
        art_width = max_art_width.min(width - inset.len() - GAP - rows[0].len());
        art_height = 22;
        right = half_blocks(rows, &logo.palettes.dark, truecolor);
        right.push(String::new());
    }

    let mascot = Mascot::builtin(mascot);
    let art_rows = mascot_rows(mascot, level, art_width, art_height);
    let sprite_width = art_rows.first().map_or(0, String::len);
    let left = half_blocks(&art_rows, &mascot.palettes.dark, truecolor);
    let left_pad = (art_width - sprite_width) / 2;
    let right_column = inset.len() + art_width + GAP;
    right.extend(details(width - right_column));

    let height = left.len().max(right.len());
    let left_start = (height - left.len()) / 2;
    let right_start = (height - right.len()) / 2;
    (0..height)
        .map(|row| {
            let mut line = String::new();
            let mut left_end = 0;
            if let Some(art) = row
                .checked_sub(left_start)
                .and_then(|index| left.get(index))
            {
                line.push_str(inset);
                line.push_str(&" ".repeat(left_pad));
                line.push_str(art);
                left_end = inset.len() + left_pad + sprite_width;
            }
            if let Some(content) = row
                .checked_sub(right_start)
                .and_then(|index| right.get(index))
            {
                if !content.is_empty() {
                    line.push_str(&" ".repeat(right_column - left_end));
                    line.push_str(content);
                }
            }
            line
        })
        .collect()
}

fn mascot_rows(mascot: &Mascot, level: u8, width: usize, height: usize) -> Vec<String> {
    mascot
        .levels
        .iter()
        .find(|stage| stage.id == level)
        .and_then(|stage| stage.frames.first())
        .map_or_else(Vec::new, |rows| crop_and_scale(rows, width, height))
}

pub(crate) fn mascot_icon(kind: MascotKind, level: u8, truecolor: bool) -> Vec<String> {
    let mascot = Mascot::builtin(kind);
    half_blocks(
        &mascot_rows(mascot, level, 12, 12),
        &mascot.palettes.dark,
        truecolor,
    )
}

#[cfg(test)]
mod tests {
    use super::{half_blocks, render_header, HeaderInfo, LOGO_JSON};
    use std::collections::HashMap;
    use std::fs;
    use std::path::Path;
    use tokenfire_core::level::progress;
    use tokenfire_core::render::mascot::MascotKind;
    use unicode_width::UnicodeWidthStr;

    fn sample() -> HeaderInfo {
        HeaderInfo {
            mascot: MascotKind::Tochi,
            level: 5,
            stage_name: "High Bonfire".into(),
            total: 34_567_890_123,
            login: Some("tokenfire".into()),
            progress: progress(34_567_890_123),
        }
    }

    fn strip_sgr(line: &str) -> String {
        let mut parts = line.split('\x1b');
        let mut plain = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            plain.push_str(part.split_once('m').expect("SGR 시퀀스").1);
        }
        plain
    }

    fn has_blocks(line: &str) -> bool {
        line.contains(['▀', '▄', '█'])
    }

    #[test]
    fn header_width_tiers() {
        let info = sample();
        let wide = render_header(&info, 80, true);
        assert!(wide.len() >= 4);
        let top = strip_sgr(&wide[0]);
        assert!(top.chars().skip(19).any(|ch| "▀▄█".contains(ch)));
        assert!(wide
            .iter()
            .any(|line| strip_sgr(line).ends_with("━━━━━━░░░░░░░░ 49% → Lv.6")));

        let middle: Vec<_> = render_header(&info, 50, true)
            .iter()
            .map(|line| strip_sgr(line))
            .collect();
        assert!(middle.iter().any(|line| has_blocks(line)));
        assert!(middle
            .iter()
            .all(|line| !line.chars().skip(17).any(|ch| "▀▄█".contains(ch))));

        let compact = render_header(&info, 30, true);
        assert_eq!(compact.len(), 1);
        assert!(!has_blocks(&compact[0]));
    }

    #[test]
    fn header_lines_fit_width() {
        let mut info = sample();
        info.stage_name = format!("{} e\u{301}", "긴단계이름".repeat(8));
        info.login = Some("a2345678901234567890123456789012345678x".into());
        for mascot in [MascotKind::Tochi, MascotKind::Burnie] {
            info.mascot = mascot;
            for width in [
                0, 1, 8, 11, 12, 30, 39, 40, 50, 59, 60, 77, 78, 80, 101, 102, 120,
            ] {
                for truecolor in [false, true] {
                    for line in render_header(&info, width, truecolor) {
                        let plain = strip_sgr(&line);
                        assert!(plain.width() <= width, "{width}: {plain:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn half_blocks_use_default_background_for_transparency() {
        let rows = ["rrg..".into(), "rg.gg".into(), "g".into()];
        let palette = HashMap::from([('r', "#FF0000".into()), ('g', "#00FF00".into())]);
        let lines = half_blocks(&rows, &palette, true);
        assert_eq!(strip_sgr(&lines[0]), "█▀▀▄▄");
        assert_eq!(strip_sgr(&lines[1]), "▀");
        assert!(lines[0].contains("\x1b[38;2;255;0;0;48;2;0;255;0m▀\x1b[0m"));
        assert!(lines[0].ends_with("\x1b[38;2;0;255;0m▀▄▄\x1b[0m"));
        let lines = half_blocks(&rows, &palette, false);
        assert!(lines[0].starts_with("\x1b[38;5;196m█\x1b[0m"));
        assert!(lines[0].ends_with("\x1b[38;5;46m▀▄▄\x1b[0m"));
    }

    #[test]
    fn logo_asset_matches_design() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let design = fs::read_to_string(root.join("../../design/terminal/logo.json")).unwrap();
        assert_eq!(LOGO_JSON, design);
    }
}

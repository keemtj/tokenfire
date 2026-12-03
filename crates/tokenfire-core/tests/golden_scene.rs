#[path = "common/xmlcmp.rs"]
mod xmlcmp;

use serde::Deserialize;
use std::fs;
use std::path::Path;
use tokenfire_core::render::badges::{render_badge, BadgeData, Theme};
use tokenfire_core::render::mascot::{Mascot, MascotKind};
use tokenfire_core::render::{Look, Mode, Sky};

#[derive(Deserialize)]
struct Input {
    total: u64,
    streak: u32,
    start: chrono::NaiveDate,
    daily: Vec<u64>,
    login: Option<String>,
}

#[test]
fn scene_calendar_tray_uses_the_mode_palette_for_every_sky() {
    let data = BadgeData {
        total: 34_567_890_123,
        streak: 1,
        start: chrono::NaiveDate::from_ymd_opt(2025, 11, 30).unwrap(),
        daily: vec![34_567_890_123],
        login: None,
    };
    let mascot = Mascot::builtin(MascotKind::Tochi);
    for sky in [Sky::Dawn, Sky::Day, Sky::Dusk, Sky::Night] {
        for (mode, border, background) in [
            (Mode::Light, "#6D8D87", "#EFF8F4"),
            (Mode::Dark, "#344253", "#182330"),
        ] {
            let look = Look { mode, sky };
            let svg = render_badge(Theme::SceneCard, look, &data, mascot);
            assert!(
                svg.contains(&format!(
                    r#"<rect x="218" y="91" width="604" height="122" fill="{border}""#
                )),
                "{look:?}: 달력 테두리"
            );
            assert!(
                svg.contains(&format!(
                    r#"<rect x="219" y="92" width="602" height="120" fill="{background}""#
                )),
                "{look:?}: 달력 바탕"
            );
            if mode == Mode::Light {
                for color in [
                    "#3A5A58", "#914330", "#788E8B", "#8E494E", "#AF503C", "#BF6A25", "#E5A332",
                ] {
                    assert!(
                        svg.contains(&format!(r#"fill="{color}""#)),
                        "{look:?}: {color}"
                    );
                }
                assert!(
                    svg.contains(
                        r##"<rect x="18" y="204" width="128" height="16" fill="#30253b""##
                    ),
                    "{look:?}: 레벨 표시 바탕"
                );
            }
        }
    }
}

#[test]
fn scene_card_matches_all_goldens() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    for case in ["sample", "maximum", "empty", "short"] {
        let input: Input = serde_json::from_str(
            &fs::read_to_string(golden.join(format!("scene-card-{case}.json"))).unwrap(),
        )
        .unwrap();
        let data = BadgeData {
            total: input.total,
            streak: input.streak,
            start: input.start,
            daily: input.daily,
            login: input.login,
        };
        for kind in [MascotKind::Tochi, MascotKind::Burnie] {
            let mascot = Mascot::builtin(kind);
            let name = kind.name().to_ascii_lowercase();
            let fixed = [
                ("light".to_owned(), Look::plain(Mode::Light)),
                ("dark".to_owned(), Look::plain(Mode::Dark)),
            ];
            let dynamic = [Sky::Dawn, Sky::Day, Sky::Dusk, Sky::Night]
                .into_iter()
                .map(|sky| (format!("dynamic-{}", sky.name()), Look::dynamic(sky)));
            for (suffix, look) in fixed.into_iter().chain(dynamic) {
                let filename = format!("scene-card-{case}-{name}-{suffix}.svg");
                let expected = fs::read_to_string(golden.join(&filename)).unwrap();
                let actual = render_badge(Theme::SceneCard, look, &data, mascot);
                assert!(
                    actual.starts_with("<?xml version='1.0' encoding='utf-8'?>\n"),
                    "{filename}"
                );
                assert!(actual.len() < 200_000, "{filename}: {} bytes", actual.len());
                assert!(!actual.contains("<text"), "{filename}: uses SVG text");
                xmlcmp::assert_normalized_eq(&expected, &actual, &filename);
            }
        }
    }
}

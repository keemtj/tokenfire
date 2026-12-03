#[path = "common/xmlcmp.rs"]
mod xmlcmp;

use serde::Deserialize;
use std::fs;
use std::path::Path;
use tokenfire_core::render::badges::{render_badge, BadgeData, Theme};
use tokenfire_core::render::mascot::{Mascot, MascotKind};
use tokenfire_core::render::Mode;

#[derive(Deserialize)]
struct Input {
    total: u64,
    streak: u32,
    start: chrono::NaiveDate,
    daily: Vec<u64>,
}

fn assert_theme_matches_goldens(theme: Theme) {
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
        };
        for kind in [MascotKind::Tochi, MascotKind::Burnie] {
            let mascot = Mascot::builtin(kind);
            let name = kind.name().to_ascii_lowercase();
            for (name_mode, mode) in [("light", Mode::Light), ("dark", Mode::Dark)] {
                let filename = format!("{}-{case}-{name}-{name_mode}.svg", theme.slug());
                let expected = fs::read_to_string(golden.join(&filename)).unwrap();
                let actual = render_badge(theme, mode, &data, mascot);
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

#[test]
fn compact_matches_all_goldens() {
    assert_theme_matches_goldens(Theme::Compact);
}

#[test]
fn kiln_gauge_matches_all_goldens() {
    assert_theme_matches_goldens(Theme::KilnGauge);
}

#[test]
fn achievement_card_matches_all_goldens() {
    assert_theme_matches_goldens(Theme::AchievementCard);
}

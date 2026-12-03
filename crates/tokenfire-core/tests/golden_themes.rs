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
                let filename = format!("{}-{case}-{name}-{suffix}.svg", theme.slug());
                let expected = fs::read_to_string(golden.join(&filename)).unwrap();
                let actual = render_badge(theme, look, &data, mascot);
                assert!(
                    actual.starts_with("<?xml version='1.0' encoding='utf-8'?>\n"),
                    "{filename}"
                );
                assert!(actual.len() < 200_000, "{filename}: {} bytes", actual.len());
                assert!(!actual.contains("<text"), "{filename}: uses SVG text");
                assert_eq!(
                    actual.contains(r#"<g id="signature">"#),
                    data.login.is_some(),
                    "{filename}"
                );
                xmlcmp::assert_normalized_eq(&expected, &actual, &filename);
            }
        }
    }
}

#[test]
fn no_login_no_signature() {
    let data = BadgeData {
        total: 34_567_890_123,
        streak: 1,
        start: chrono::NaiveDate::from_ymd_opt(2025, 11, 30).unwrap(),
        daily: vec![34_567_890_123],
        login: None,
    };
    let mascot = Mascot::builtin(MascotKind::Tochi);
    for theme in Theme::ALL {
        let svg = render_badge(theme, Look::plain(Mode::Light), &data, mascot);
        assert!(!svg.contains(r#"id="signature""#), "{}", theme.slug());
    }
}

#[test]
fn sky_boundaries() {
    use Sky::*;
    let cases = [
        (5, Night),
        (6, Dawn),
        (11, Dawn),
        (12, Day),
        (17, Day),
        (18, Dusk),
        (21, Dusk),
        (22, Night),
        (0, Night),
    ];
    for (hour, sky) in cases {
        assert_eq!(Sky::at_hour(hour), sky, "{hour}시");
    }
}

#[test]
fn dynamic_mode_follows_sky() {
    assert_eq!(Sky::Dawn.mode(), Mode::Light);
    assert_eq!(Sky::Day.mode(), Mode::Light);
    assert_eq!(Sky::Dusk.mode(), Mode::Dark);
    assert_eq!(Sky::Night.mode(), Mode::Dark);
}

#[test]
fn plain_looks_use_day_and_night() {
    assert_eq!(Look::plain(Mode::Light).sky, Sky::Day);
    assert_eq!(Look::plain(Mode::Dark).sky, Sky::Night);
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

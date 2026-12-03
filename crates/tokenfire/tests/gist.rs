use std::collections::BTreeMap;

use tokenfire::gist::{gist_body, on_missing_gist, GistError, NextStep};
use tokenfire::snippet::{badge_snippet, picture_snippet, theme_snippet};
use tokenfire_core::render::badges::Theme;

#[test]
fn snippet_matches_spec_format() {
    let s = picture_snippet("someone", "abc123", "Lv.3 Campfire, 12.4M tokens burned");
    assert!(s.contains(r#"<source media="(prefers-color-scheme: dark)" srcset="https://gist.githubusercontent.com/someone/abc123/raw/card-dark.svg">"#));
    assert!(
        s.contains(r#"src="https://gist.githubusercontent.com/someone/abc123/raw/card-light.svg""#)
    );
    assert!(s.starts_with("<picture>") && s.trim_end().ends_with("</picture>"));
}

#[test]
fn snippet_escapes_quotes_in_alt() {
    let s = picture_snippet("someone", "abc123", r#"say "hi""#);
    assert!(s.contains(r#"alt="say &quot;hi&quot;""#));
}

#[test]
fn deleted_gist_never_recreated_silently() {
    assert!(matches!(on_missing_gist(false), NextStep::Abort(_)));
    assert!(matches!(
        on_missing_gist(true),
        NextStep::CreateAfterConfirm
    ));
}

#[test]
fn status_mapping() {
    assert!(matches!(
        GistError::from_status(404, String::new()),
        GistError::NotFound
    ));
    assert!(matches!(
        GistError::from_status(401, String::new()),
        GistError::Unauthorized
    ));
    assert!(matches!(
        GistError::from_status(500, "x".into()),
        GistError::Other(500, _)
    ));
}

#[test]
fn body_shape() {
    let mut files = BTreeMap::new();
    files.insert("card-light.svg".to_string(), "<svg/>".to_string());
    let v = gist_body("tokenfire badge", true, &files);
    assert_eq!(v["files"]["card-light.svg"]["content"], "<svg/>");
    assert_eq!(v["description"], "tokenfire badge");
    assert_eq!(v["public"], true);
}

#[test]
fn timeout_constants_are_pinned() {
    use std::time::Duration;
    use tokenfire::gist::{agent_config, CONNECT_TIMEOUT, GH_TOKEN_TIMEOUT, GLOBAL_TIMEOUT};
    assert_eq!(GLOBAL_TIMEOUT, Duration::from_secs(60));
    assert_eq!(CONNECT_TIMEOUT, Duration::from_secs(15));
    assert_eq!(GH_TOKEN_TIMEOUT, Duration::from_secs(30));
    let cfg = agent_config();
    assert_eq!(cfg.timeouts().global, Some(GLOBAL_TIMEOUT));
    assert_eq!(cfg.timeouts().connect, Some(CONNECT_TIMEOUT));
}

#[test]
fn command_with_timeout_is_killed() {
    use std::process::Command;
    use std::time::{Duration, Instant};
    use tokenfire::gist::run_with_timeout;
    let mut cmd = Command::new("sleep");
    cmd.arg("30");
    let started = Instant::now();
    let err = run_with_timeout(cmd, Duration::from_millis(300)).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn command_within_timeout_returns_output() {
    use std::process::Command;
    use std::time::Duration;
    use tokenfire::gist::run_with_timeout;
    let mut cmd = Command::new("echo");
    cmd.arg("hello");
    let out = run_with_timeout(cmd, Duration::from_secs(10)).unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "hello");
}

#[test]
fn consent_text_explains_both_gists_and_account() {
    let text = tokenfire::sync::consent_text("someone");
    assert!(text.contains("@someone"));
    assert!(text.contains("secret gist"));
    assert!(text.contains("날짜별"));
    assert!(text.contains("기기"));
    assert!(text.contains("주소를 아는"));
    assert!(text.contains("전체 토큰"));
    assert!(text.contains("SVG 12장") && text.contains("마스코트"));
    assert!(!text.contains("가중"));
}

#[test]
fn log_lines_carry_timestamps() {
    use chrono::{Local, TimeZone};
    let now = Local.with_ymd_and_hms(2026, 12, 2, 4, 0, 1).unwrap();
    let start = tokenfire::sync::log_start_line(now, true, false);
    assert!(start.starts_with("[2026-12-02 04:00:01"));
    assert!(start.contains("예약"));
    let ok = tokenfire::sync::log_end_line(now, Ok::<(), String>(()));
    assert!(ok.starts_with("[2026-12-02 04:00:01") && ok.contains("완료"));
    let err = tokenfire::sync::log_end_line(now, Err("boom"));
    assert!(err.contains("실패") && err.contains("boom"));
}

#[test]
fn badge_snippet_points_to_badge_files() {
    let s = badge_snippet("someone", "abc123", "x");
    assert!(s.contains("abc123/raw/badge-dark.svg") && s.contains("abc123/raw/badge-light.svg"));
    assert!(s.starts_with("<picture>") && s.trim_end().ends_with("</picture>"));
}

#[test]
fn theme_snippets_point_to_the_matching_light_and_dark_files() {
    for (theme, slug) in [
        (Theme::SceneCard, "scene-card"),
        (Theme::Compact, "compact"),
        (Theme::KilnGauge, "kiln-gauge"),
        (Theme::AchievementCard, "achievement-card"),
    ] {
        let base = "https://gist.githubusercontent.com/someone/abc123/raw";
        let snippet = theme_snippet("someone", "abc123", "x", theme);
        assert_eq!(
            snippet,
            format!(
                "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"{base}/{slug}-dark.svg\">\n  <img alt=\"x\" src=\"{base}/{slug}-light.svg\">\n</picture>\n"
            )
        );
    }
}

#[test]
fn snippet_rejects_an_unknown_theme_before_reading_config() {
    let temp = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_tokenfire"))
        .args(["snippet", "--theme", "foo"])
        .env("TOKENFIRE_HOME", temp.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    for expected in [
        "foo",
        "scene-card",
        "compact",
        "kiln-gauge",
        "achievement-card",
    ] {
        assert!(message.contains(expected), "{message}");
    }
    assert!(!temp.path().join("config.json").exists());
}

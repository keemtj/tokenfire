use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use tokenfire_core::ledger::DayEntry;
use tokenfire_core::stats::{
    compare_report, parse_daily_model_tokens, parse_stats_snapshot, snapshot_usable, StatsSnapshot,
};
use tokenfire_core::{Agent, TokenCounts};

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 2, 0, 0, 0).unwrap()
}

fn snap(model: &str, counts: TokenCounts) -> StatsSnapshot {
    StatsSnapshot {
        as_of: d("2026-11-17"),
        per_model: BTreeMap::from([(model.to_string(), counts)]),
        imported_at: now(),
    }
}

fn day(date: &str, model: &str, counts: TokenCounts) -> DayEntry {
    DayEntry {
        date: d(date),
        agent: Agent::ClaudeCode,
        model: model.to_string(),
        counts,
    }
}

#[test]
fn parses_snapshot_fields() {
    let s = parse_stats_snapshot(r#"{"lastComputedDate":"2026-11-17","modelUsage":{"claude-x":{"inputTokens":1,"outputTokens":2,"cacheCreationInputTokens":3,"cacheReadInputTokens":4,"costUSD":0.5}}}"#, now()).unwrap();
    assert_eq!(s.as_of, d("2026-11-17"));
    assert_eq!(
        s.per_model["claude-x"],
        TokenCounts {
            input: 1,
            output: 2,
            cache_write: 3,
            cache_read: 4
        }
    );
}

#[test]
fn missing_fields_are_errors() {
    assert!(parse_stats_snapshot("{}", now()).is_err());
    assert!(parse_stats_snapshot(r#"{"lastComputedDate":"2026-11-17"}"#, now()).is_err());
    assert!(parse_stats_snapshot(r#"{"modelUsage":{}}"#, now()).is_err());
    assert!(parse_stats_snapshot(r#"{"lastComputedDate":"nope","modelUsage":{}}"#, now()).is_err());
    assert!(parse_stats_snapshot("not json", now()).is_err());
}

#[test]
fn parses_daily_model_tokens() {
    let m = parse_daily_model_tokens(
        r#"{"dailyModelTokens":[{"date":"2026-11-01","tokensByModel":{"a":10,"b":5}},{"date":"2026-11-02","tokensByModel":{"a":7}}]}"#,
    );
    assert_eq!(m[&d("2026-11-01")]["a"], 10);
    assert_eq!(m[&d("2026-11-01")]["b"], 5);
    assert_eq!(m[&d("2026-11-02")]["a"], 7);
    assert!(parse_daily_model_tokens("{}").is_empty());
    assert!(parse_daily_model_tokens("garbage").is_empty());
}

#[test]
fn snapshot_smaller_than_logs_is_unusable() {
    let s = snap(
        "m",
        TokenCounts {
            input: 500_000_000,
            ..Default::default()
        },
    );
    let days = vec![day(
        "2026-11-10",
        "m",
        TokenCounts {
            input: 2_000_000_000,
            ..Default::default()
        },
    )];
    let r = compare_report(&s, &BTreeMap::new(), &days, d("2026-11-01"));
    assert!(!snapshot_usable(&r));
}

#[test]
fn snapshot_close_to_logs_is_usable_and_small_models_ignored() {
    let s = snap(
        "m",
        TokenCounts {
            input: 1_900_000_000,
            ..Default::default()
        },
    );
    let days = vec![day(
        "2026-11-10",
        "m",
        TokenCounts {
            input: 2_000_000_000,
            ..Default::default()
        },
    )];
    assert!(snapshot_usable(&compare_report(
        &s,
        &BTreeMap::new(),
        &days,
        d("2026-11-01")
    )));

    // 로그 합계가 10억 미만인 모델은 판단에서 제외한다.
    let s = snap(
        "m",
        TokenCounts {
            input: 1,
            ..Default::default()
        },
    );
    let days = vec![day(
        "2026-11-10",
        "m",
        TokenCounts {
            input: 999_999_999,
            ..Default::default()
        },
    )];
    assert!(snapshot_usable(&compare_report(
        &s,
        &BTreeMap::new(),
        &days,
        d("2026-11-01")
    )));
}

#[test]
fn logs_after_as_of_are_excluded_and_daily_candidates_listed() {
    let s = snap(
        "m",
        TokenCounts {
            input: 5,
            ..Default::default()
        },
    );
    let c = TokenCounts {
        input: 1,
        output: 2,
        cache_write: 3,
        cache_read: 4,
    };
    let days = vec![day("2026-11-16", "m", c), day("2026-11-18", "m", c)];
    let daily = BTreeMap::from([(d("2026-11-16"), BTreeMap::from([("m".to_string(), 3u64)]))]);
    let r = compare_report(&s, &daily, &days, d("2026-11-16"));
    assert_eq!(r.models[0].logs_until_as_of, c);
    assert_eq!(r.daily.len(), 1);
    let row = &r.daily[0];
    assert_eq!(
        (
            row.stats,
            row.input_output,
            row.with_cache_write,
            row.with_cache_read
        ),
        (3, 3, 6, 10)
    );
    let text = r.to_string();
    assert!(text.contains("2026-11-16") && text.contains("m"));
}

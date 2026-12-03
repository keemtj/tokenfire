use std::collections::BTreeMap;

use chrono::{FixedOffset, NaiveDate, TimeZone, Utc};
use tempfile::tempdir;
use tokenfire_core::cache::MessageCache;
use tokenfire_core::ledger::{
    all_time, all_time_by_model, build_days, daily_totals, family_share, DayEntry, DeviceLedger,
};
use tokenfire_core::stats::StatsSnapshot;
use tokenfire_core::{Agent, Family, TokenCounts, UsageRecord};

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn kst() -> FixedOffset {
    FixedOffset::east_opt(9 * 3600).unwrap()
}

fn tc(input: u64) -> TokenCounts {
    TokenCounts {
        input,
        ..Default::default()
    }
}

fn day(date: &str, agent: Agent, model: &str, counts: TokenCounts) -> DayEntry {
    DayEntry {
        date: d(date),
        agent,
        model: model.to_string(),
        counts,
    }
}

fn ledger(days: Vec<DayEntry>, snapshot: Option<StatsSnapshot>) -> DeviceLedger {
    DeviceLedger {
        schema_version: 1,
        device_id: "dev1".to_string(),
        device_label: "mac".to_string(),
        utc_offset: "+09:00".to_string(),
        parser_version: 1,
        updated_at: Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap(),
        days,
        stats_snapshot: snapshot,
    }
}

fn snapshot(as_of: &str, models: &[(&str, TokenCounts)]) -> StatsSnapshot {
    StatsSnapshot {
        as_of: d(as_of),
        per_model: models
            .iter()
            .map(|(m, c)| (m.to_string(), *c))
            .collect::<BTreeMap<_, _>>(),
        imported_at: Utc.with_ymd_and_hms(2026, 11, 18, 0, 0, 0).unwrap(),
    }
}

fn rec(
    agent: Agent,
    id: &str,
    model: &str,
    at: chrono::DateTime<Utc>,
    raw: &[(&str, u64)],
) -> UsageRecord {
    UsageRecord {
        agent,
        message_id: id.to_string(),
        model: model.to_string(),
        occurred_at: at,
        raw: raw.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

#[test]
fn buckets_by_local_date_not_utc() {
    let mut cache = MessageCache::default();
    cache.upsert(rec(
        Agent::ClaudeCode,
        "m1",
        "claude-x",
        Utc.with_ymd_and_hms(2026, 11, 30, 15, 30, 0).unwrap(),
        &[("input_tokens", 10)],
    ));
    assert_eq!(build_days(&cache, kst())[0].date, d("2026-12-01"));
}

#[test]
fn build_days_sums_per_date_agent_model_with_agent_mapping() {
    let mut cache = MessageCache::default();
    let t = Utc.with_ymd_and_hms(2026, 12, 1, 3, 0, 0).unwrap();
    cache.upsert(rec(
        Agent::ClaudeCode,
        "a",
        "claude-x",
        t,
        &[("input_tokens", 10), ("cache_read_input_tokens", 50)],
    ));
    cache.upsert(rec(
        Agent::ClaudeCode,
        "b",
        "claude-x",
        t,
        &[("input_tokens", 5), ("output_tokens", 2)],
    ));
    cache.upsert(rec(
        Agent::Codex,
        "c",
        "gpt-x",
        t,
        &[
            ("input_tokens", 100),
            ("cached_input_tokens", 40),
            ("output_tokens", 7),
        ],
    ));
    let days = build_days(&cache, kst());
    assert_eq!(days.len(), 2);
    assert_eq!(
        days[0],
        day(
            "2026-12-01",
            Agent::ClaudeCode,
            "claude-x",
            TokenCounts {
                input: 15,
                output: 2,
                cache_write: 0,
                cache_read: 50
            }
        )
    );
    assert_eq!(
        days[1],
        day(
            "2026-12-01",
            Agent::Codex,
            "gpt-x",
            TokenCounts {
                input: 60,
                output: 7,
                cache_write: 0,
                cache_read: 40
            }
        )
    );
}

#[test]
fn snapshot_fills_history_without_double_counting() {
    let l = ledger(
        vec![
            day("2026-11-10", Agent::ClaudeCode, "claude-x", tc(300)),
            day("2026-11-20", Agent::ClaudeCode, "claude-x", tc(50)),
        ],
        Some(snapshot("2026-11-17", &[("claude-x", tc(1000))])),
    );
    assert_eq!(all_time(&l).input, 1050);
}

#[test]
fn logs_win_when_snapshot_is_smaller() {
    let l = ledger(
        vec![day("2026-11-10", Agent::ClaudeCode, "claude-x", tc(300))],
        Some(snapshot("2026-11-17", &[("claude-x", tc(100))])),
    );
    assert_eq!(all_time(&l).input, 300);
}

#[test]
fn snapshot_never_touches_codex() {
    let l = ledger(
        vec![
            day("2026-11-10", Agent::Codex, "gpt-x", tc(300)),
            day("2026-11-20", Agent::Codex, "gpt-x", tc(50)),
        ],
        Some(snapshot("2026-11-17", &[("gpt-x", tc(9999))])),
    );
    let by_model = all_time_by_model(&l);
    assert_eq!(by_model[&(Agent::Codex, "gpt-x".to_string())], tc(350));
}

#[test]
fn model_missing_from_snapshot_uses_daily_sums() {
    let l = ledger(
        vec![day("2026-11-10", Agent::ClaudeCode, "claude-new", tc(70))],
        Some(snapshot("2026-11-17", &[("claude-x", tc(1000))])),
    );
    let by_model = all_time_by_model(&l);
    assert_eq!(
        by_model[&(Agent::ClaudeCode, "claude-new".to_string())],
        tc(70)
    );
    // 로그에 없는 스냅샷 모델도 스냅샷 값 그대로 남는다.
    assert_eq!(
        by_model[&(Agent::ClaudeCode, "claude-x".to_string())],
        tc(1000)
    );
}

#[test]
fn daily_series_has_zero_for_missing_days() {
    let l = ledger(
        vec![
            day("2026-11-30", Agent::ClaudeCode, "claude-x", tc(200)),
            day("2026-11-30", Agent::Codex, "gpt-x", tc(70)),
        ],
        // 스냅샷은 날짜별 시계열에 쓰지 않는다.
        Some(snapshot("2026-11-17", &[("claude-x", tc(5000))])),
    );
    assert_eq!(daily_totals(&l, d("2026-12-01"), 3), vec![0, 270, 0]);
}

#[test]
fn daily_totals_and_family_share_count_cache_in_full() {
    let cached = TokenCounts {
        input: 0,
        output: 0,
        cache_write: 0,
        cache_read: 1_000,
    };
    let l = ledger(
        vec![
            day("2026-12-01", Agent::ClaudeCode, "claude-x", cached),
            day("2026-12-01", Agent::Codex, "gpt-x", tc(1_000)),
        ],
        None,
    );
    assert_eq!(daily_totals(&l, d("2026-12-01"), 1), vec![2_000]);
    assert_eq!(
        family_share(&l),
        vec![(Family::Claude, 50), (Family::Gpt, 50)]
    );
}

#[test]
fn family_share_sums_to_100() {
    let l = ledger(
        vec![
            day("2026-12-01", Agent::ClaudeCode, "claude-x", tc(72)),
            day("2026-12-01", Agent::Codex, "gpt-x", tc(28)),
        ],
        None,
    );
    assert_eq!(
        family_share(&l),
        vec![(Family::Claude, 72), (Family::Gpt, 28)]
    );
}

#[test]
fn family_share_uses_largest_remainder_and_drops_zero() {
    let l = ledger(
        vec![
            day("2026-12-01", Agent::ClaudeCode, "claude-x", tc(1)),
            day("2026-12-01", Agent::Codex, "gpt-x", tc(1)),
            day("2026-12-01", Agent::Codex, "mystery", tc(1)),
        ],
        None,
    );
    let shares = family_share(&l);
    assert_eq!(shares.iter().map(|(_, p)| *p as u32).sum::<u32>(), 100);
    assert_eq!(shares.len(), 3);

    let only_claude = ledger(
        vec![day("2026-12-01", Agent::ClaudeCode, "claude-x", tc(5))],
        None,
    );
    assert_eq!(family_share(&only_claude), vec![(Family::Claude, 100)]);
    assert!(family_share(&ledger(vec![], None)).is_empty());
}

#[test]
fn ledger_round_trips_through_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("ledger.json");
    let l = ledger(
        vec![day("2026-11-10", Agent::ClaudeCode, "claude-x", tc(300))],
        Some(snapshot("2026-11-17", &[("claude-x", tc(100))])),
    );
    l.save(&path).unwrap();
    assert_eq!(DeviceLedger::load(&path).unwrap(), l);
}

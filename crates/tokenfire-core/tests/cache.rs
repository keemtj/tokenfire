use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use tokenfire_core::cache::MessageCache;
use tokenfire_core::{Agent, UsageRecord};

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, hour, 0, 0).unwrap()
}

fn rec_for(agent: Agent, id: &str, hour: u32, raw: &[(&str, u64)]) -> UsageRecord {
    UsageRecord {
        agent,
        message_id: id.to_string(),
        model: "claude-sonnet".to_string(),
        occurred_at: at(hour),
        raw: raw
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn rec(id: &str, raw: &[(&str, u64)]) -> UsageRecord {
    rec_for(Agent::ClaudeCode, id, 10, raw)
}

#[test]
fn upsert_dedupes_by_message_and_keeps_field_max() {
    let mut c = MessageCache::default();
    c.upsert(rec("msg_A", &[("output_tokens", 5)]));
    c.upsert(rec("msg_A", &[("output_tokens", 7)]));
    assert_eq!(c.len(), 1);
    assert_eq!(c.iter().next().unwrap().raw["output_tokens"], 7);
}

#[test]
fn upsert_merges_fields_and_keeps_earlier_time() {
    let mut c = MessageCache::default();
    c.upsert(rec_for(
        Agent::ClaudeCode,
        "msg_A",
        12,
        &[("input_tokens", 9), ("output_tokens", 5)],
    ));
    c.upsert(rec_for(
        Agent::ClaudeCode,
        "msg_A",
        8,
        &[("input_tokens", 3), ("cache_read", 4)],
    ));
    let m = c.iter().next().unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(m.occurred_at, at(8));
    assert_eq!(m.raw["input_tokens"], 9);
    assert_eq!(m.raw["output_tokens"], 5);
    assert_eq!(m.raw["cache_read"], 4);
}

#[test]
fn saved_file_has_no_raw_message_id_and_roundtrips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.jsonl");
    let mut c = MessageCache::default();
    c.upsert(rec("msg_A", &[("output_tokens", 7)]));
    c.upsert(rec_for(Agent::Codex, "msg_B", 11, &[("input_tokens", 2)]));
    c.save(&path).unwrap();

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(!text.contains("msg_A"));
    assert!(!text.contains("msg_B"));
    assert_eq!(text.lines().count(), 2);
    let line: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(line["key"].as_str().unwrap().len(), 32);

    let loaded = MessageCache::load(&path).unwrap();
    assert_eq!(loaded.len(), 2);
    let a: Vec<_> = c.iter().cloned().collect();
    let b: Vec<_> = loaded.iter().cloned().collect();
    assert_eq!(a, b);
}

#[test]
fn load_missing_file_gives_empty_cache() {
    let dir = tempfile::tempdir().unwrap();
    let c = MessageCache::load(&dir.path().join("none.jsonl")).unwrap();
    assert_eq!(c.len(), 0);
}

#[test]
fn same_id_in_different_agents_are_different_messages() {
    let mut c = MessageCache::default();
    c.upsert(rec_for(
        Agent::ClaudeCode,
        "msg_X",
        10,
        &[("output_tokens", 1)],
    ));
    c.upsert(rec_for(Agent::Codex, "msg_X", 10, &[("output_tokens", 1)]));
    assert_eq!(c.len(), 2);
}

#[test]
fn agent_serde_names_are_pinned_for_cache_format() {
    assert_eq!(
        serde_json::to_string(&Agent::ClaudeCode).unwrap(),
        "\"claude_code\""
    );
    assert_eq!(serde_json::to_string(&Agent::Codex).unwrap(), "\"codex\"");
    assert_eq!(
        serde_json::from_str::<Agent>("\"claude_code\"").unwrap(),
        Agent::ClaudeCode
    );
    assert_eq!(
        serde_json::from_str::<Agent>("\"codex\"").unwrap(),
        Agent::Codex
    );
}

use std::collections::BTreeMap;
use std::fs;

use tokenfire_core::cache::MessageCache;
use tokenfire_core::collect::codex::{
    codex_counts, codex_log_files, parse_codex_file, parse_codex_log, read_codex_log,
};
use tokenfire_core::{Agent, TokenCounts};

const USAGE_LINE: &str = r#"{"timestamp":"2026-11-30T15:30:00Z","type":"token_usage_record","payload":{"turn_id":"t1","response_id":"resp_1","usage":{"input_tokens":1000,"cached_input_tokens":600,"cache_write_input_tokens":100,"output_tokens":50,"reasoning_output_tokens":20,"total_tokens":1050,"details":{"x":1}}}}"#;
const CONTEXT_LINE: &str = r#"{"timestamp":"2026-11-30T15:29:59Z","type":"turn_context","payload":{"turn_id":"t1","model":"gpt-6.2-sol","instructions":"SECRET_PROMPT"}}"#;
const LEGACY_LOG: &str = include_str!("fixtures/codex-token-count.jsonl");
const COMPRESSED_LOG: &[u8] = include_bytes!("fixtures/codex-token-count.jsonl.zst");

#[test]
fn legacy_token_count_uses_last_usage_or_cumulative_delta() {
    let out = parse_codex_file(LEGACY_LOG);
    assert_eq!(out.skipped_lines, 0);
    assert_eq!(out.records.len(), 3);
    for (record, total, model, time) in [
        (
            &out.records[0],
            12_000_000_000_u64,
            "unknown",
            "2026-11-30T15:00:02Z",
        ),
        (
            &out.records[1],
            22_000_000_000,
            "gpt-5",
            "2026-11-30T15:00:06Z",
        ),
        (
            &out.records[2],
            34_567_890_123,
            "gpt-5.1",
            "2026-11-30T15:00:08Z",
        ),
    ] {
        assert_eq!(record.agent, Agent::Codex);
        assert_eq!(record.message_id, format!("token_count:{time}:{total}"));
        assert_eq!(record.model, model);
        assert_eq!(
            record.occurred_at,
            time.parse::<chrono::DateTime<chrono::Utc>>().unwrap()
        );
    }
    let counts = out
        .records
        .iter()
        .map(|record| codex_counts(&record.raw))
        .fold(TokenCounts::default(), |total, counts| total + counts);
    assert_eq!(
        counts,
        TokenCounts {
            input: 20_800_000_000,
            output: 3_567_890_123,
            cache_write: 200_000_000,
            cache_read: 10_000_000_000,
        }
    );
    assert_eq!(counts.total(), 34_567_890_123);
    let delta = &out.records[2].raw;
    assert_eq!(delta["total_tokens"], 12_567_890_123);
    assert_eq!(delta["reasoning_output_tokens"], 100_000_000);
}

#[test]
fn mixed_file_keeps_legacy_prefix_and_supersedes_from_first_modern_turn() {
    let start = r#"{"timestamp":"2026-11-30T15:29:58Z","type":"event_msg","payload":{"type":"task_started","turn_id":"t1"}}"#;
    let overlap = r#"{"timestamp":"2026-11-30T15:29:58.500Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"total_tokens":34567891173},"last_token_usage":{"input_tokens":1000,"cached_input_tokens":600,"cache_write_input_tokens":100,"output_tokens":50,"total_tokens":1050}}}}"#;
    let later = overlap.replace("15:29:58.500Z", "15:30:01Z");
    let modern = format!("{CONTEXT_LINE}\n{USAGE_LINE}\n{{\"type\":");
    let expected = parse_codex_file(LEGACY_LOG);
    let expected_modern = parse_codex_file(&modern);
    let mixed = format!(
        "{LEGACY_LOG}{start}\n{overlap}\n{CONTEXT_LINE}\n{USAGE_LINE}\n{later}\n{{\"type\":"
    );
    let parsed = parse_codex_log(&mixed);
    assert_eq!(parsed.outcome.skipped_lines, expected_modern.skipped_lines);
    assert_eq!(parsed.outcome.records.len(), 4);
    assert_eq!(parsed.outcome.records[..3], expected.records);
    assert_eq!(parsed.outcome.records[3..], expected_modern.records);
    assert_eq!(
        parsed.superseded_ids,
        [
            "token_count:2026-11-30T15:29:58.500Z:34567891173",
            "token_count:2026-11-30T15:30:01Z:34567891173",
        ]
    );

    let without_start = format!("{LEGACY_LOG}{CONTEXT_LINE}\n{overlap}\n{USAGE_LINE}\n");
    let parsed = parse_codex_log(&without_start);
    assert_eq!(parsed.outcome.records[..3], expected.records);
    assert_eq!(parsed.outcome.records[3..], expected_modern.records);
    assert_eq!(
        parsed.superseded_ids,
        ["token_count:2026-11-30T15:29:58.500Z:34567891173"]
    );
}

#[test]
fn incomplete_modern_record_does_not_drop_legacy_usage() {
    let incomplete_record = r#"{"type":"token_usage_record","payload":null}"#;
    let mixed = format!("{LEGACY_LOG}{incomplete_record}");
    let parsed = parse_codex_log(&mixed);
    assert_eq!(parsed.outcome, parse_codex_file(LEGACY_LOG));
    assert!(parsed.superseded_ids.is_empty());
}

#[test]
fn compressed_log_matches_plain_copy_and_deduplicates_events() {
    let dir = tempfile::tempdir().unwrap();
    let sessions = dir.path().join("sessions");
    let archived = dir.path().join("archived_sessions");
    fs::create_dir(&sessions).unwrap();
    fs::create_dir(&archived).unwrap();
    fs::write(sessions.join("rollout.jsonl"), LEGACY_LOG).unwrap();
    fs::write(archived.join("rollout.jsonl.zst"), COMPRESSED_LOG).unwrap();

    let expected = parse_codex_file(LEGACY_LOG);
    let files = codex_log_files(dir.path());
    assert_eq!(files.len(), 2);
    let mut cache = MessageCache::default();
    for file in files {
        let content = read_codex_log(&file).unwrap();
        assert_eq!(content, LEGACY_LOG);
        let parsed = parse_codex_file(&content);
        assert_eq!(parsed, expected);
        for record in parsed.records {
            cache.upsert(record);
        }
    }
    assert_eq!(cache.len(), 3);
    assert_eq!(
        cache
            .iter()
            .map(|record| codex_counts(&record.raw).total())
            .sum::<u64>(),
        34_567_890_123
    );
}

#[test]
fn invalid_compressed_log_does_not_return_partial_content() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("broken.jsonl.zst");
    fs::write(&file, &COMPRESSED_LOG[..COMPRESSED_LOG.len() - 1]).unwrap();
    assert!(read_codex_log(&file).is_err());
}

#[test]
fn maps_codex_usage_without_double_counting_cache() {
    let raw = BTreeMap::from([
        ("input_tokens".to_string(), 1000),
        ("cached_input_tokens".to_string(), 600),
        ("cache_write_input_tokens".to_string(), 100),
        ("output_tokens".to_string(), 50),
        ("reasoning_output_tokens".to_string(), 20),
        ("total_tokens".to_string(), 1050),
    ]);
    assert_eq!(
        codex_counts(&raw),
        TokenCounts {
            input: 300,
            output: 50,
            cache_write: 100,
            cache_read: 600
        }
    );
}

#[test]
fn input_never_goes_below_zero() {
    let raw = BTreeMap::from([
        ("input_tokens".to_string(), 100),
        ("cached_input_tokens".to_string(), 600),
    ]);
    assert_eq!(codex_counts(&raw).input, 0);
}

#[test]
fn links_model_by_turn_id_even_if_context_comes_later() {
    let content = format!("{USAGE_LINE}\n{CONTEXT_LINE}\n");
    let out = parse_codex_file(&content);
    assert_eq!(out.records.len(), 1);
    assert_eq!(out.records[0].model, "gpt-6.2-sol");
    assert_eq!(out.records[0].message_id, "resp_1");
    assert_eq!(out.records[0].agent, Agent::Codex);
    assert_eq!(out.records[0].raw["cached_input_tokens"], 600);
    assert!(!out.records[0].raw.contains_key("details"));
}

#[test]
fn unknown_model_when_turn_context_missing() {
    let out = parse_codex_file(&format!("{USAGE_LINE}\n"));
    assert_eq!(out.records[0].model, "unknown");
}

#[test]
fn skips_truncated_line_and_never_carries_content() {
    let content = format!("{CONTEXT_LINE}\n{USAGE_LINE}\n{{\"type\":\"token_us");
    let out = parse_codex_file(&content);
    assert_eq!(out.skipped_lines, 1);
    assert!(!serde_json::to_string(&out.records)
        .unwrap()
        .contains("SECRET_PROMPT"));
}

#[cfg(unix)]
#[test]
fn finds_jsonl_under_sessions_and_archived_sessions_without_following_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    for rel in [
        "sessions/2026/11/a.jsonl",
        "sessions/2026/11/b.jsonl.zst",
        "archived_sessions/b.jsonl",
        "other/z.jsonl",
        "sessions/note.txt",
        "sessions/note.txt.zst",
    ] {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("leak.jsonl"), "").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("sessions/link")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("leak.jsonl"),
        dir.path().join("sessions/leak.jsonl"),
    )
    .unwrap();

    let mut found: Vec<String> = codex_log_files(dir.path())
        .iter()
        .map(|p| {
            p.strip_prefix(dir.path())
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            "archived_sessions/b.jsonl",
            "sessions/2026/11/a.jsonl",
            "sessions/2026/11/b.jsonl.zst"
        ]
    );
}

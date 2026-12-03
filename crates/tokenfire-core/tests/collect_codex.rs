use std::collections::BTreeMap;
use std::fs;

use tokenfire_core::collect::codex::{codex_counts, codex_log_files, parse_codex_file};
use tokenfire_core::{Agent, TokenCounts};

const USAGE_LINE: &str = r#"{"timestamp":"2026-11-30T15:30:00Z","type":"token_usage_record","payload":{"turn_id":"t1","response_id":"resp_1","usage":{"input_tokens":1000,"cached_input_tokens":600,"cache_write_input_tokens":100,"output_tokens":50,"reasoning_output_tokens":20,"total_tokens":1050,"details":{"x":1}}}}"#;
const CONTEXT_LINE: &str = r#"{"timestamp":"2026-11-30T15:29:59Z","type":"turn_context","payload":{"turn_id":"t1","model":"gpt-6.2-sol","instructions":"SECRET_PROMPT"}}"#;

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

#[test]
fn finds_jsonl_under_sessions_and_archived_sessions_without_following_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    for rel in [
        "sessions/2026/11/a.jsonl",
        "archived_sessions/b.jsonl",
        "other/z.jsonl",
        "sessions/note.txt",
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
        ["archived_sessions/b.jsonl", "sessions/2026/11/a.jsonl"]
    );
}

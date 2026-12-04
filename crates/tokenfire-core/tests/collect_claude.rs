use std::fs;

use tokenfire_core::collect::claude::{claude_counts, claude_log_files, parse_claude_file};
use tokenfire_core::TokenCounts;

const FIXTURE: &str = concat!(
    r#"{"type":"assistant","requestId":"req_1","timestamp":"2026-11-30T15:30:00Z","message":{"id":"msg_A","model":"claude-opus-5-5","content":[{"type":"text","text":"SECRET_PROMPT"}],"usage":{"input_tokens":10,"output_tokens":5,"cache_creation_input_tokens":100,"cache_read_input_tokens":1000,"server_tool_use":{"web_search_requests":0}}}}"#,
    "\n",
    r#"{"type":"assistant","requestId":"req_1","timestamp":"2026-11-30T15:30:01Z","message":{"id":"msg_A","model":"claude-opus-5-5","usage":{"input_tokens":10,"output_tokens":5,"cache_creation_input_tokens":100,"cache_read_input_tokens":1000}}}"#,
    "\n",
    r#"{"type":"user","timestamp":"2026-11-30T15:29:00Z","message":{"content":"SECRET_PROMPT"}}"#,
    "\n",
    r#"{"type":"assistant","timestamp":"2026-11-30T15:31:00Z","message":{"id":"msg_B","model":"claude-opus-5-5"}}"#,
    "\n",
    r#"{"type":"assistant","mess"#,
);

#[test]
fn parses_assistant_usage_and_skips_truncated_line() {
    let out = parse_claude_file(FIXTURE);
    assert_eq!(out.records.len(), 2);
    assert_eq!(out.skipped_lines, 1);
    assert_eq!(out.records[0].message_id, "msg_A");
    assert!(!out.records[0].raw.contains_key("server_tool_use"));
    assert_eq!(
        claude_counts(&out.records[0].raw),
        TokenCounts {
            input: 10,
            output: 5,
            cache_write: 100,
            cache_read: 1000
        }
    );
}

#[test]
fn records_never_carry_content() {
    let out = parse_claude_file(FIXTURE);
    assert!(!serde_json::to_string(&out.records)
        .unwrap()
        .contains("SECRET_PROMPT"));
}

#[test]
fn finds_jsonl_files_recursively_under_projects() {
    let dir = tempfile::tempdir().unwrap();
    for rel in [
        "projects/a/x.jsonl",
        "projects/b/c/y.jsonl",
        "other/z.jsonl",
        "projects/a/note.txt",
    ] {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    let mut found = claude_log_files(dir.path());
    found.sort();
    let expected = vec![
        dir.path().join("projects/a/x.jsonl"),
        dir.path().join("projects/b/c/y.jsonl"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn missing_message_id_falls_back_to_request_id() {
    let line = r#"{"type":"assistant","requestId":"req_9","timestamp":"2026-11-30T15:30:00Z","message":{"model":"claude-opus-5-5","usage":{"input_tokens":1}}}"#;
    let out = parse_claude_file(line);
    assert_eq!(out.records.len(), 1);
    assert_eq!(out.records[0].message_id, "req_9");
}

#[cfg(unix)]
#[test]
fn walk_terminates_on_symlink_to_parent_and_still_finds_real_files() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("projects/a/x.jsonl");
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::write(&real, "").unwrap();
    std::os::unix::fs::symlink(
        dir.path().join("projects"),
        dir.path().join("projects/a/loop"),
    )
    .unwrap();
    assert_eq!(claude_log_files(dir.path()), vec![real]);
}

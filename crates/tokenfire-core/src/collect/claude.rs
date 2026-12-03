//! Claude Code 로그(`~/.claude/projects/**/*.jsonl`) 수집기

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::{jsonl_files_under, ParseOutcome};
use crate::{Agent, TokenCounts, UsageRecord};

/// 로그 내용에서 사용량 기록만 추려 낸다. 프롬프트와 응답 본문은 읽지 않는다.
pub fn parse_claude_file(content: &str) -> ParseOutcome {
    let mut outcome = ParseOutcome::default();
    for line in content.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str::<Value>(line) {
            Ok(value) => outcome.records.extend(record_from(&value)),
            Err(_) => outcome.skipped_lines += 1,
        }
    }
    outcome
}

fn record_from(value: &Value) -> Option<UsageRecord> {
    if value.get("type")?.as_str()? != "assistant" {
        return None;
    }
    let message = value.get("message")?;
    let usage = message.get("usage")?.as_object()?;
    let message_id = message
        .get("id")
        .and_then(Value::as_str)
        .or_else(|| value.get("requestId").and_then(Value::as_str))?;
    let occurred_at: DateTime<Utc> = value.get("timestamp")?.as_str()?.parse().ok()?;
    let model = message
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let raw = usage
        .iter()
        .filter_map(|(key, field)| Some((key.clone(), field.as_u64()?)))
        .collect();
    Some(UsageRecord {
        agent: Agent::ClaudeCode,
        message_id: message_id.to_string(),
        model: model.to_string(),
        occurred_at,
        raw,
    })
}

/// `message.usage`의 숫자 필드를 토큰 종류별 개수로 옮긴다.
pub fn claude_counts(raw: &BTreeMap<String, u64>) -> TokenCounts {
    let get = |key: &str| raw.get(key).copied().unwrap_or(0);
    TokenCounts {
        input: get("input_tokens"),
        output: get("output_tokens"),
        cache_write: get("cache_creation_input_tokens"),
        cache_read: get("cache_read_input_tokens"),
    }
}

/// `projects/` 아래의 모든 `*.jsonl` 파일을 재귀적으로 찾는다. 심볼릭 링크는 따라가지 않는다.
pub fn claude_log_files(claude_dir: &Path) -> Vec<PathBuf> {
    jsonl_files_under(&claude_dir.join("projects"))
}

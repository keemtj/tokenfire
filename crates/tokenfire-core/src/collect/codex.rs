//! Codex 로그(`~/.codex/sessions`, `~/.codex/archived_sessions`) 수집기

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::{jsonl_files_under, ParseOutcome};
use crate::{Agent, TokenCounts, UsageRecord};

const UNKNOWN_MODEL: &str = "unknown";

/// 로그 내용에서 사용량 기록만 추려 낸다. 프롬프트와 응답 본문은 읽지 않는다.
///
/// 모델 이름은 `turn_context` 줄에 있으므로, 먼저 `turn_id → model` 맵을 만들고
/// 그다음 사용량 줄을 읽는다. 줄 순서는 결과에 영향을 주지 않는다.
pub fn parse_codex_file(content: &str) -> ParseOutcome {
    let mut outcome = ParseOutcome::default();
    let mut values = Vec::new();
    for line in content.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str::<Value>(line) {
            Ok(value) => values.push(value),
            Err(_) => outcome.skipped_lines += 1,
        }
    }

    let models: HashMap<&str, &str> = values.iter().filter_map(turn_model).collect();
    outcome.records.extend(
        values
            .iter()
            .filter_map(|value| record_from(value, &models)),
    );
    outcome
}

fn turn_model(value: &Value) -> Option<(&str, &str)> {
    if value.get("type")?.as_str()? != "turn_context" {
        return None;
    }
    let payload = value.get("payload")?;
    Some((
        payload.get("turn_id")?.as_str()?,
        payload.get("model")?.as_str()?,
    ))
}

fn record_from(value: &Value, models: &HashMap<&str, &str>) -> Option<UsageRecord> {
    if value.get("type")?.as_str()? != "token_usage_record" {
        return None;
    }
    let payload = value.get("payload")?;
    let message_id = payload.get("response_id")?.as_str()?;
    let usage = payload.get("usage")?.as_object()?;
    let occurred_at: DateTime<Utc> = value.get("timestamp")?.as_str()?.parse().ok()?;
    let model = payload
        .get("turn_id")
        .and_then(Value::as_str)
        .and_then(|turn_id| models.get(turn_id).copied())
        .unwrap_or(UNKNOWN_MODEL);
    let raw = usage
        .iter()
        .filter_map(|(key, field)| Some((key.clone(), field.as_u64()?)))
        .collect();
    Some(UsageRecord {
        agent: Agent::Codex,
        message_id: message_id.to_string(),
        model: model.to_string(),
        occurred_at,
        raw,
    })
}

/// `payload.usage`의 숫자 필드를 토큰 종류별 개수로 옮긴다.
///
/// `input_tokens`에는 캐시 읽기·쓰기가 포함되어 있으므로 이중 집계하지 않도록 뺀다.
/// `output_tokens`에는 추론 토큰이 이미 들어 있다.
pub fn codex_counts(raw: &BTreeMap<String, u64>) -> TokenCounts {
    let get = |key: &str| raw.get(key).copied().unwrap_or(0);
    let cache_read = get("cached_input_tokens");
    let cache_write = get("cache_write_input_tokens");
    TokenCounts {
        input: get("input_tokens")
            .saturating_sub(cache_read)
            .saturating_sub(cache_write),
        output: get("output_tokens"),
        cache_write,
        cache_read,
    }
}

/// `sessions/`와 `archived_sessions/` 아래의 모든 `*.jsonl` 파일을 찾는다.
pub fn codex_log_files(codex_dir: &Path) -> Vec<PathBuf> {
    ["sessions", "archived_sessions"]
        .iter()
        .flat_map(|name| jsonl_files_under(&codex_dir.join(name)))
        .collect()
}

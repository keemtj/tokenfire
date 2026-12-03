//! Codex 로그(`~/.codex/sessions`, `~/.codex/archived_sessions`) 수집기

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use ruzstd::decoding::errors::{FrameDecoderError, ReadFrameHeaderError};
use ruzstd::decoding::StreamingDecoder;
use serde_json::{Map, Value};

use super::{log_files_under, ParseOutcome};
use crate::{Agent, TokenCounts, UsageRecord};

const UNKNOWN_MODEL: &str = "unknown";

/// 로그 내용에서 사용량 기록만 추려 낸다. 프롬프트와 응답 본문은 읽지 않는다.
pub fn parse_codex_file(content: &str) -> ParseOutcome {
    parse_codex_log(content).outcome
}

pub struct ParsedCodexLog {
    pub outcome: ParseOutcome,
    /// 첫 새 형식 턴부터 캐시에서 제거할 옛 형식 기록의 ID다.
    pub superseded_ids: Vec<String>,
}

/// 첫 새 형식 턴 전에는 누적 이벤트를 쓰고, 그 턴부터 새 형식을 우선한다.
pub fn parse_codex_log(content: &str) -> ParsedCodexLog {
    let mut outcome = ParseOutcome::default();
    let mut values = Vec::new();
    for line in content.lines().filter(|line| !line.trim().is_empty()) {
        match serde_json::from_str::<Value>(line) {
            Ok(value) => match value["type"].as_str() {
                Some("token_usage_record" | "turn_context") => values.push(value),
                Some("event_msg")
                    if starts_turn(&value) || value["payload"]["type"] == "token_count" =>
                {
                    values.push(value);
                }
                _ => {}
            },
            Err(_) => outcome.skipped_lines += 1,
        }
    }

    let models: HashMap<&str, &str> = values.iter().filter_map(turn_model).collect();
    let mut modern = values
        .iter()
        .enumerate()
        .filter_map(|(index, value)| record_from(value, &models).map(|record| (index, record)));
    let superseded_ids = if let Some((index, first)) = modern.next() {
        let boundary = first_modern_turn_start(&values, index);
        outcome.records = legacy_records(&values[..boundary]);
        outcome.records.push(first);
        outcome.records.extend(modern.map(|(_, record)| record));
        values[boundary..]
            .iter()
            .filter_map(legacy_usage)
            .map(|usage| usage.id())
            .collect()
    } else {
        outcome.records = legacy_records(&values);
        Vec::new()
    };
    ParsedCodexLog {
        outcome,
        superseded_ids,
    }
}

fn starts_turn(value: &Value) -> bool {
    value["type"] == "event_msg" && value["payload"]["type"] == "task_started"
}

fn turn_id(value: &Value) -> Option<&str> {
    value["payload"]["turn_id"].as_str()
}

fn first_modern_turn_start(values: &[Value], first: usize) -> usize {
    let preceding = &values[..first];
    let recorded_turn = turn_id(&values[first]);
    let preceding_marker = preceding
        .iter()
        .rposition(|value| starts_turn(value) || value["type"] == "turn_context");
    let inferred_turn =
        recorded_turn.or_else(|| preceding_marker.and_then(|index| turn_id(&preceding[index])));
    if let Some(turn) = inferred_turn {
        let task = preceding
            .iter()
            .rposition(|value| starts_turn(value) && turn_id(value) == Some(turn));
        let context = preceding
            .iter()
            .rposition(|value| value["type"] == "turn_context" && turn_id(value) == Some(turn));
        // 새 사용량 기록보다 먼저 나온 누적 이벤트도 같은 턴이면 교체한다.
        if let Some(start) = [task, context].into_iter().flatten().min() {
            return start;
        }
    }
    preceding_marker
        .filter(|&index| recorded_turn.is_none() || turn_id(&preceding[index]).is_none())
        .unwrap_or(first)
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
    Some(UsageRecord {
        agent: Agent::Codex,
        message_id: message_id.to_string(),
        model: model.to_string(),
        occurred_at,
        raw: numeric_fields(usage)
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    })
}

fn numeric_fields(usage: &Map<String, Value>) -> impl Iterator<Item = (&str, u64)> {
    usage
        .iter()
        .filter_map(|(key, field)| Some((key.as_str(), field.as_u64()?)))
}

struct LegacyUsage<'a> {
    timestamp: &'a str,
    occurred_at: DateTime<Utc>,
    total_tokens: u64,
    totals: &'a Map<String, Value>,
    last: Option<&'a Map<String, Value>>,
}

impl LegacyUsage<'_> {
    fn id(&self) -> String {
        format!("token_count:{}:{}", self.timestamp, self.total_tokens)
    }
}

fn legacy_usage(value: &Value) -> Option<LegacyUsage<'_>> {
    if value["type"] != "event_msg" || value["payload"]["type"] != "token_count" {
        return None;
    }
    let timestamp = value["timestamp"].as_str()?;
    let info = &value["payload"]["info"];
    let totals = info["total_token_usage"].as_object()?;
    Some(LegacyUsage {
        timestamp,
        occurred_at: timestamp.parse().ok()?,
        total_tokens: totals.get("total_tokens")?.as_u64()?,
        totals,
        last: info["last_token_usage"].as_object(),
    })
}

fn legacy_records(values: &[Value]) -> Vec<UsageRecord> {
    let mut records = Vec::new();
    let mut model = UNKNOWN_MODEL;
    let mut previous = None;
    let mut previous_total = 0;
    for value in values {
        if value["type"] == "turn_context" {
            model = value["payload"]["model"].as_str().unwrap_or(UNKNOWN_MODEL);
            continue;
        }
        let Some(usage) = legacy_usage(value) else {
            continue;
        };
        if usage.total_tokens == previous_total {
            continue;
        }
        let old = previous.replace(usage.totals);
        if usage.total_tokens > previous_total {
            let raw = if let Some(last) = usage.last {
                numeric_fields(last)
                    .map(|(key, value)| (key.to_owned(), value))
                    .collect()
            } else {
                numeric_fields(usage.totals)
                    .map(|(key, value)| {
                        let before = old
                            .and_then(|totals| totals.get(key))
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        (key.to_owned(), value.saturating_sub(before))
                    })
                    .collect()
            };
            records.push(UsageRecord {
                agent: Agent::Codex,
                message_id: usage.id(),
                model: model.to_owned(),
                occurred_at: usage.occurred_at,
                raw,
            });
        }
        previous_total = usage.total_tokens;
    }
    records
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

fn is_compressed_log(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "zst")
        && Path::new(path.file_stem().unwrap_or_default())
            .extension()
            .is_some_and(|ext| ext == "jsonl")
}

/// `sessions/`와 `archived_sessions/` 아래의 JSONL 및 압축 JSONL을 찾는다.
pub fn codex_log_files(codex_dir: &Path) -> Vec<PathBuf> {
    ["sessions", "archived_sessions"]
        .into_iter()
        .flat_map(|name| {
            log_files_under(&codex_dir.join(name), |path| {
                path.extension().is_some_and(|ext| ext == "jsonl") || is_compressed_log(path)
            })
        })
        .collect()
}

/// 압축 파일은 프레임이 여러 개여도 이어서 읽는다.
pub fn read_codex_log(path: &Path) -> io::Result<String> {
    if !is_compressed_log(path) {
        return fs::read_to_string(path);
    }
    let mut file = BufReader::new(File::open(path)?);
    let mut decoded = Vec::new();
    while !file.fill_buf()?.is_empty() {
        match StreamingDecoder::new(&mut file) {
            Ok(mut decoder) => {
                decoder.read_to_end(&mut decoded)?;
                if let Some(checksum) = decoder.decoder.get_checksum_from_data() {
                    if decoder.decoder.get_calculated_checksum() != Some(checksum) {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "압축 로그의 체크섬이 일치하지 않습니다.",
                        ));
                    }
                }
            }
            Err(FrameDecoderError::ReadFrameHeaderError(ReadFrameHeaderError::SkipFrame {
                length,
                ..
            })) => {
                let length = u64::from(length);
                if io::copy(&mut (&mut file).take(length), &mut io::sink())? != length {
                    return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
                }
            }
            Err(error) => return Err(io::Error::new(io::ErrorKind::InvalidData, error)),
        }
    }
    String::from_utf8(decoded).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

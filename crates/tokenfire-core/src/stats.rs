//! 에이전트가 제공한 통계 스냅샷이다. 로그가 지워진 과거 사용량을 채우는 데 쓴다.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ledger::DayEntry;
use crate::model::TokenCounts;

/// `as_of`(포함)까지의 모델별 누적 토큰이다.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatsSnapshot {
    pub as_of: NaiveDate,
    pub per_model: BTreeMap<String, TokenCounts>,
    pub imported_at: DateTime<Utc>,
}

/// 통계 파일을 읽는 과정에서 생기는 오류다.
#[derive(Debug)]
pub enum StatsError {
    Json(serde_json::Error),
    Missing(&'static str),
    BadDate(String),
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StatsError::Json(e) => write!(f, "통계 파일 JSON 오류: {e}"),
            StatsError::Missing(k) => write!(f, "통계 파일에 `{k}` 항목이 없습니다"),
            StatsError::BadDate(s) => write!(f, "통계 파일의 날짜 형식이 올바르지 않습니다: {s}"),
        }
    }
}

impl std::error::Error for StatsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StatsError::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for StatsError {
    fn from(e: serde_json::Error) -> Self {
        StatsError::Json(e)
    }
}

fn parse_date(s: &str) -> Result<NaiveDate, StatsError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| StatsError::BadDate(s.to_string()))
}

fn field_u64(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}

/// 통계 파일의 `lastComputedDate`와 `modelUsage`로 스냅샷을 만든다.
pub fn parse_stats_snapshot(
    json: &str,
    imported_at: DateTime<Utc>,
) -> Result<StatsSnapshot, StatsError> {
    let root: Value = serde_json::from_str(json)?;
    let as_of = parse_date(
        root.get("lastComputedDate")
            .and_then(Value::as_str)
            .ok_or(StatsError::Missing("lastComputedDate"))?,
    )?;
    let usage = root
        .get("modelUsage")
        .and_then(Value::as_object)
        .ok_or(StatsError::Missing("modelUsage"))?;
    let per_model = usage
        .iter()
        .map(|(model, v)| {
            let counts = TokenCounts {
                input: field_u64(v, "inputTokens"),
                output: field_u64(v, "outputTokens"),
                cache_write: field_u64(v, "cacheCreationInputTokens"),
                cache_read: field_u64(v, "cacheReadInputTokens"),
            };
            (model.clone(), counts)
        })
        .collect();
    Ok(StatsSnapshot {
        as_of,
        per_model,
        imported_at,
    })
}

/// `dailyModelTokens`를 날짜별·모델별 토큰 수로 읽는다. 읽을 수 없는 항목은 건너뛴다.
pub fn parse_daily_model_tokens(json: &str) -> BTreeMap<NaiveDate, BTreeMap<String, u64>> {
    let mut out: BTreeMap<NaiveDate, BTreeMap<String, u64>> = BTreeMap::new();
    let Ok(root) = serde_json::from_str::<Value>(json) else {
        return out;
    };
    let Some(items) = root.get("dailyModelTokens").and_then(Value::as_array) else {
        return out;
    };
    for item in items {
        let Some(date) = item
            .get("date")
            .and_then(Value::as_str)
            .and_then(|s| parse_date(s).ok())
        else {
            continue;
        };
        let Some(by_model) = item.get("tokensByModel").and_then(Value::as_object) else {
            continue;
        };
        let day = out.entry(date).or_default();
        for (model, n) in by_model {
            if let Some(n) = n.as_u64() {
                *day.entry(model.clone()).or_default() += n;
            }
        }
    }
    out
}

/// 모델별로 스냅샷과 `as_of` 이하 로그 합을 나란히 둔 행이다.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelComparison {
    pub model: String,
    pub snapshot: TokenCounts,
    pub logs_until_as_of: TokenCounts,
}

/// 날짜·모델별 통계 값과 로그 후보 세 가지다. 후보는 `input+output`, 여기에 cache_write를 더한 값,
/// 다시 cache_read까지 더한 값 순서로 누적한다.
#[derive(Debug, Clone, PartialEq)]
pub struct DailyComparison {
    pub date: NaiveDate,
    pub model: String,
    pub stats: u64,
    pub input_output: u64,
    pub with_cache_write: u64,
    pub with_cache_read: u64,
}

/// 스냅샷과 로그를 비교한 보고서다.
#[derive(Debug, Clone, PartialEq)]
pub struct CompareReport {
    pub as_of: NaiveDate,
    pub models: Vec<ModelComparison>,
    pub daily: Vec<DailyComparison>,
}

/// 스냅샷과 로그를 모델별로, 그리고 `from..=as_of`의 날짜·모델별로 비교한다.
pub fn compare_report(
    snap: &StatsSnapshot,
    daily: &BTreeMap<NaiveDate, BTreeMap<String, u64>>,
    days: &[DayEntry],
    from: NaiveDate,
) -> CompareReport {
    let mut logs: BTreeMap<String, TokenCounts> = BTreeMap::new();
    let mut by_day: BTreeMap<(NaiveDate, String), TokenCounts> = BTreeMap::new();
    for e in days.iter().filter(|e| e.date <= snap.as_of) {
        *logs.entry(e.model.clone()).or_default() += e.counts;
        if e.date >= from {
            *by_day.entry((e.date, e.model.clone())).or_default() += e.counts;
        }
    }

    let model_names: BTreeSet<&String> = snap.per_model.keys().chain(logs.keys()).collect();
    let models = model_names
        .into_iter()
        .map(|m| ModelComparison {
            model: m.clone(),
            snapshot: snap.per_model.get(m).copied().unwrap_or_default(),
            logs_until_as_of: logs.get(m).copied().unwrap_or_default(),
        })
        .collect();

    let mut keys: BTreeSet<(NaiveDate, String)> = by_day.keys().cloned().collect();
    if from <= snap.as_of {
        for (date, per_model) in daily.range(from..=snap.as_of) {
            keys.extend(per_model.keys().map(|m| (*date, m.clone())));
        }
    }
    let daily_rows = keys
        .into_iter()
        .map(|(date, model)| {
            let c = by_day
                .get(&(date, model.clone()))
                .copied()
                .unwrap_or_default();
            let io = c.input + c.output;
            DailyComparison {
                stats: daily
                    .get(&date)
                    .and_then(|m| m.get(&model))
                    .copied()
                    .unwrap_or(0),
                input_output: io,
                with_cache_write: io + c.cache_write,
                with_cache_read: io + c.cache_write + c.cache_read,
                date,
                model,
            }
        })
        .collect();

    CompareReport {
        as_of: snap.as_of,
        models,
        daily: daily_rows,
    }
}

impl fmt::Display for CompareReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "스냅샷 기준일: {}", self.as_of)?;
        writeln!(
            f,
            "{:<32} {:>16} {:>16}",
            "모델", "스냅샷(합계)", "로그(합계)"
        )?;
        for m in &self.models {
            writeln!(
                f,
                "{:<32} {:>16} {:>16}",
                m.model,
                m.snapshot.total(),
                m.logs_until_as_of.total()
            )?;
        }
        writeln!(f)?;
        writeln!(
            f,
            "{:<10} {:<32} {:>14} {:>14} {:>14} {:>14}",
            "날짜", "모델", "통계", "in+out", "+cache_write", "+cache_read"
        )?;
        for r in &self.daily {
            writeln!(
                f,
                "{:<10} {:<32} {:>14} {:>14} {:>14} {:>14}",
                r.date, r.model, r.stats, r.input_output, r.with_cache_write, r.with_cache_read
            )?;
        }
        Ok(())
    }
}

/// 로그 합계가 10억 이상인 모델 중 스냅샷이 로그의 90% 미만인 모델이 있으면 false다.
pub fn snapshot_usable(r: &CompareReport) -> bool {
    r.models.iter().all(|m| {
        let logs = m.logs_until_as_of.total();
        logs < 1_000_000_000 || m.snapshot.total() as u128 * 10 >= logs as u128 * 9
    })
}

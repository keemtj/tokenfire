//! 기기별 원장과 집계 함수다. 원장에는 메시지 ID나 그 해시를 넣지 않는다.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use chrono::{DateTime, Days, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::cache::MessageCache;
use crate::collect::claude::claude_counts;
use crate::collect::codex::codex_counts;
use crate::model::{family_of, Agent, Family, TokenCounts};
use crate::stats::StatsSnapshot;

/// 로컬 날짜·에이전트·모델 하나의 합계다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayEntry {
    pub date: NaiveDate,
    pub agent: Agent,
    pub model: String,
    pub counts: TokenCounts,
}

/// 기기 하나의 원장이다.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceLedger {
    pub schema_version: u32,
    pub device_id: String,
    pub device_label: String,
    /// 날짜를 나눈 기준이 되는 UTC 오프셋이다. 예: `"+09:00"`.
    pub utc_offset: String,
    pub parser_version: u32,
    pub updated_at: DateTime<Utc>,
    pub days: Vec<DayEntry>,
    pub stats_snapshot: Option<StatsSnapshot>,
}

impl DeviceLedger {
    /// 파일에서 원장을 읽는다.
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        serde_json::from_str(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// 임시 파일에 쓴 뒤 이름을 바꿔 교체한다.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut tmp_name = path.file_name().unwrap_or_default().to_os_string();
        tmp_name.push(".tmp");
        let tmp = path.with_file_name(tmp_name);
        let json = serde_json::to_string_pretty(self).map_err(io::Error::from)?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)
    }
}

/// 캐시의 메시지를 로컬 날짜·에이전트·모델별로 더한다. 날짜, 에이전트, 모델 순으로 정렬한다.
pub fn build_days(cache: &MessageCache, offset: FixedOffset) -> Vec<DayEntry> {
    let mut sums: BTreeMap<(NaiveDate, Agent, String), TokenCounts> = BTreeMap::new();
    for m in cache.iter() {
        let counts = match m.agent {
            Agent::ClaudeCode => claude_counts(&m.raw),
            Agent::Codex => codex_counts(&m.raw),
        };
        let date = m.occurred_at.with_timezone(&offset).date_naive();
        *sums.entry((date, m.agent, m.model.clone())).or_default() += counts;
    }
    sums.into_iter()
        .map(|((date, agent, model), counts)| DayEntry {
            date,
            agent,
            model,
            counts,
        })
        .collect()
}

/// 모델별 누적 토큰이다. Claude Code 모델은 스냅샷이 있으면 로그와 겹치는 구간을 이중 집계하지 않는다.
pub fn all_time_by_model(l: &DeviceLedger) -> BTreeMap<(Agent, String), TokenCounts> {
    let mut totals: BTreeMap<(Agent, String), TokenCounts> = BTreeMap::new();
    let mut up_to_as_of: BTreeMap<String, TokenCounts> = BTreeMap::new();
    let mut after_as_of: BTreeMap<String, TokenCounts> = BTreeMap::new();

    for e in &l.days {
        let snap = l
            .stats_snapshot
            .as_ref()
            .filter(|_| e.agent == Agent::ClaudeCode);
        match snap {
            Some(s) if s.per_model.contains_key(&e.model) => {
                let bucket = if e.date <= s.as_of {
                    &mut up_to_as_of
                } else {
                    &mut after_as_of
                };
                *bucket.entry(e.model.clone()).or_default() += e.counts;
            }
            _ => *totals.entry((e.agent, e.model.clone())).or_default() += e.counts,
        }
    }

    if let Some(s) = &l.stats_snapshot {
        for (model, snap_counts) in &s.per_model {
            let history =
                snap_counts.max_fields(&up_to_as_of.get(model).copied().unwrap_or_default());
            let recent = after_as_of.get(model).copied().unwrap_or_default();
            *totals
                .entry((Agent::ClaudeCode, model.clone()))
                .or_default() += history + recent;
        }
    }
    totals
}

/// 모든 모델의 누적 토큰 합계다.
pub fn all_time(l: &DeviceLedger) -> TokenCounts {
    all_time_by_model(l)
        .into_values()
        .fold(TokenCounts::default(), |a, b| a + b)
}

/// `end`까지 `n`일의 날짜별 전체 토큰이다. 오래된 날부터 늘어놓고, 기록 없는 날은 0이다.
/// 스냅샷은 날짜별 값이 없으므로 로그 기록만 쓴다.
pub fn daily_totals(l: &DeviceLedger, end: NaiveDate, n: usize) -> Vec<u64> {
    let mut by_date: BTreeMap<NaiveDate, u64> = BTreeMap::new();
    for e in &l.days {
        *by_date.entry(e.date).or_default() += e.counts.total();
    }
    (0..n)
        .rev()
        .map(|back| {
            end.checked_sub_days(Days::new(back as u64))
                .and_then(|date| by_date.get(&date).copied())
                .unwrap_or(0)
        })
        .collect()
}

/// 누적 전체 토큰의 계열별 백분율이다. 최대 잉여 방식으로 합을 100에 맞추고, 0%는 뺀다.
pub fn family_share(l: &DeviceLedger) -> Vec<(Family, u8)> {
    let mut weights: BTreeMap<Family, u64> = BTreeMap::new();
    for ((_, model), counts) in all_time_by_model(l) {
        *weights.entry(family_of(&model)).or_default() += counts.total();
    }
    let total: u64 = weights.values().sum();
    if total == 0 {
        return Vec::new();
    }

    let mut shares: Vec<(Family, u64, u64)> = weights
        .into_iter()
        .map(|(family, w)| (family, w * 100 / total, w * 100 % total))
        .collect();
    let leftover = 100 - shares.iter().map(|s| s.1).sum::<u64>();
    let mut order: Vec<usize> = (0..shares.len()).collect();
    order.sort_by(|&a, &b| shares[b].2.cmp(&shares[a].2));
    for &i in order.iter().take(leftover as usize) {
        shares[i].1 += 1;
    }

    let mut result: Vec<(Family, u8)> = shares
        .into_iter()
        .filter(|s| s.1 > 0)
        .map(|(family, pct, _)| (family, pct as u8))
        .collect();
    result.sort_by_key(|entry| std::cmp::Reverse(entry.1));
    result
}

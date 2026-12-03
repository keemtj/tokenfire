use std::collections::BTreeMap;
use std::ops::{Add, AddAssign};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 파서 출력 형식의 버전이다. 캐시 무효화 기준으로 쓴다.
pub const PARSER_VERSION: u32 = 1;

/// 사용량을 기록한 코딩 에이전트다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Agent {
    ClaudeCode,
    Codex,
}

/// 모델 계열이다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    Claude,
    Gpt,
    Other,
}

/// 모델 이름의 접두사로 계열을 판별한다.
pub fn family_of(model: &str) -> Family {
    if model.starts_with("claude") {
        Family::Claude
    } else if ["gpt", "o1", "o3", "o4", "codex"]
        .iter()
        .any(|prefix| model.starts_with(prefix))
    {
        Family::Gpt
    } else {
        Family::Other
    }
}

/// 토큰 종류별 개수다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenCounts {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

impl TokenCounts {
    /// 전체 토큰이다: `input + output + cache_write + cache_read`(가중치 없음, 넘치면 `u64::MAX`).
    pub fn total(&self) -> u64 {
        self.input
            .saturating_add(self.output)
            .saturating_add(self.cache_write)
            .saturating_add(self.cache_read)
    }

    /// 필드마다 더 큰 값을 취한 새 값을 돌려준다.
    pub fn max_fields(&self, other: &Self) -> Self {
        Self {
            input: self.input.max(other.input),
            output: self.output.max(other.output),
            cache_write: self.cache_write.max(other.cache_write),
            cache_read: self.cache_read.max(other.cache_read),
        }
    }
}

impl Add for TokenCounts {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            input: self.input + rhs.input,
            output: self.output + rhs.output,
            cache_write: self.cache_write + rhs.cache_write,
            cache_read: self.cache_read + rhs.cache_read,
        }
    }
}

impl AddAssign for TokenCounts {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

/// 메시지 하나의 사용량 기록이다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageRecord {
    pub agent: Agent,
    pub message_id: String,
    pub model: String,
    pub occurred_at: DateTime<Utc>,
    pub raw: BTreeMap<String, u64>,
}

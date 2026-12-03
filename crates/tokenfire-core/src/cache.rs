//! 로컬 메시지 캐시다. 메시지 ID는 해시한 키로만 저장하며, 이 파일은 로컬에만 둔다.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::{Agent, UsageRecord};

/// 캐시에 저장된 메시지 하나다. 원본 메시지 ID는 들어 있지 않다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedMessage {
    pub agent: Agent,
    pub model: String,
    pub occurred_at: DateTime<Utc>,
    pub raw: BTreeMap<String, u64>,
}

/// 디스크에 기록되는 한 줄(JSONL)의 형식이다.
#[derive(Serialize, Deserialize)]
struct Line {
    key: String,
    agent: Agent,
    model: String,
    occurred_at: DateTime<Utc>,
    raw: BTreeMap<String, u64>,
}

/// 메시지 키로 중복을 제거하는 캐시다.
#[derive(Debug, Default)]
pub struct MessageCache {
    messages: BTreeMap<String, CachedMessage>,
}

fn agent_name(agent: Agent) -> &'static str {
    match agent {
        Agent::ClaudeCode => "claude_code",
        Agent::Codex => "codex",
    }
}

/// `hex(sha256("<agent>:<message_id>"))`의 앞 32글자다.
fn message_key(agent: Agent, message_id: &str) -> String {
    let digest = Sha256::digest(format!("{}:{}", agent_name(agent), message_id).as_bytes());
    hex::encode(digest)[..32].to_string()
}

impl MessageCache {
    /// 파일에서 캐시를 읽는다. 파일이 없으면 빈 캐시를 돌려준다.
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let mut cache = Self::default();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let l: Line = serde_json::from_str(line)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            cache.messages.insert(
                l.key,
                CachedMessage {
                    agent: l.agent,
                    model: l.model,
                    occurred_at: l.occurred_at,
                    raw: l.raw,
                },
            );
        }
        Ok(cache)
    }

    /// JSONL로 저장한다. 임시 파일에 쓴 뒤 이름을 바꿔 교체한다.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut tmp_name = path.file_name().unwrap_or_default().to_os_string();
        tmp_name.push(".tmp");
        let tmp = path.with_file_name(tmp_name);
        let mut out = io::BufWriter::new(fs::File::create(&tmp)?);
        for (key, m) in &self.messages {
            let line = Line {
                key: key.clone(),
                agent: m.agent,
                model: m.model.clone(),
                occurred_at: m.occurred_at,
                raw: m.raw.clone(),
            };
            serde_json::to_writer(&mut out, &line).map_err(io::Error::from)?;
            out.write_all(b"\n")?;
        }
        out.flush()?;
        drop(out);
        fs::rename(&tmp, path)
    }

    /// 기록을 넣는다. 같은 키가 있으면 `raw`는 필드별 최댓값, `occurred_at`은 더 이른 값을 남긴다.
    pub fn upsert(&mut self, rec: UsageRecord) {
        let key = message_key(rec.agent, &rec.message_id);
        match self.messages.get_mut(&key) {
            Some(existing) => {
                for (field, value) in rec.raw {
                    let slot = existing.raw.entry(field).or_insert(0);
                    *slot = (*slot).max(value);
                }
                existing.occurred_at = existing.occurred_at.min(rec.occurred_at);
            }
            None => {
                self.messages.insert(
                    key,
                    CachedMessage {
                        agent: rec.agent,
                        model: rec.model,
                        occurred_at: rec.occurred_at,
                        raw: rec.raw,
                    },
                );
            }
        }
    }

    pub fn remove(&mut self, agent: Agent, message_id: &str) {
        self.messages.remove(&message_key(agent, message_id));
    }

    pub fn iter(&self) -> impl Iterator<Item = &CachedMessage> {
        self.messages.values()
    }

    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

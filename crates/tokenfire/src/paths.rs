//! 로컬 파일 위치다.

use std::env;
use std::path::PathBuf;

/// tokenfire 작업 폴더와 에이전트 로그 폴더의 위치다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub home: PathBuf,
    pub claude_dir: PathBuf,
    pub codex_dir: PathBuf,
}

fn from_var_or(var: &str, default_under_home: &str) -> PathBuf {
    match env::var_os(var) {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => dirs::home_dir()
            .unwrap_or_default()
            .join(default_under_home),
    }
}

impl Paths {
    /// `TOKENFIRE_HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME`을 읽고, 없으면 홈 폴더 아래 기본 위치를 쓴다.
    pub fn from_env() -> Paths {
        Paths {
            home: from_var_or("TOKENFIRE_HOME", ".tokenfire"),
            claude_dir: from_var_or("CLAUDE_CONFIG_DIR", ".claude"),
            codex_dir: from_var_or("CODEX_HOME", ".codex"),
        }
    }

    pub fn config_file(&self) -> PathBuf {
        self.home.join("config.json")
    }

    pub fn cache_file(&self) -> PathBuf {
        self.home.join("messages.jsonl")
    }

    pub fn lock_file(&self) -> PathBuf {
        self.home.join("sync.lock")
    }

    pub fn ledger_file(&self, device_id: &str) -> PathBuf {
        self.home.join(format!("ledger-{device_id}.json"))
    }

    pub fn stats_cache_file(&self) -> PathBuf {
        self.claude_dir.join("stats-cache.json")
    }
}

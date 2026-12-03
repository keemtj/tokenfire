//! 에이전트별 로그 수집기

pub mod claude;
pub mod codex;

use std::fs;
use std::path::{Path, PathBuf};

use crate::UsageRecord;

/// 로그 파일 하나를 읽은 결과다.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParseOutcome {
    pub records: Vec<UsageRecord>,
    /// JSON으로 읽지 못해 건너뛴 줄의 수다.
    pub skipped_lines: usize,
}

/// `dir` 아래의 모든 `*.jsonl` 파일을 재귀적으로 찾는다. 심볼릭 링크는 따라가지 않는다.
pub(crate) fn jsonl_files_under(dir: &Path) -> Vec<PathBuf> {
    log_files_under(dir, |path| {
        path.extension().is_some_and(|ext| ext == "jsonl")
    })
}

pub(crate) fn log_files_under(dir: &Path, accepts: fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut files = Vec::new();
    walk(dir, accepts, &mut files);
    files
}

fn walk(dir: &Path, accepts: fn(&Path) -> bool, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            walk(&path, accepts, files);
        } else if file_type.is_file() && accepts(&path) {
            files.push(path);
        }
    }
}

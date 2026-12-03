//! 다른 동기화가 잠금을 쥔 동안 CLI가 거절하는지 확인한다.
//! 자식 프로세스를 띄우면 fork가 같은 프로세스의 다른 스레드가 쥔 잠금 파일 기술자를 잠시 복제해
//! 잠금이 제때 풀리지 않을 수 있으므로, 잠금을 쓰는 다른 테스트와 분리된 파일(별도 프로세스)에 둔다.
//! 이 파일에는 테스트를 하나만 둔다.

use tokenfire::paths::Paths;
use tokenfire::sync::SyncLock;

#[test]
fn cli_refuses_a_second_sync_while_locked() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let paths = Paths {
        home: root.join("tf"),
        claude_dir: root.join("claude"),
        codex_dir: root.join("codex"),
    };
    std::fs::create_dir_all(&paths.home).unwrap();
    let held = SyncLock::acquire(&paths).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_tokenfire"))
        .args(["sync", "--dry-run"])
        .env("TOKENFIRE_LANG", "ko")
        .env("TOKENFIRE_HOME", &paths.home)
        .env("CLAUDE_CONFIG_DIR", &paths.claude_dir)
        .env("CODEX_HOME", &paths.codex_dir)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("다른 동기화가 이미 실행 중"));
    drop(held);
}

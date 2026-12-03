use std::process::{Command, Output};
#[cfg(target_os = "macos")]
use std::{fs, os::unix::fs::PermissionsExt};

use tokenfire::config::Config;
use tokenfire::paths::Paths;

struct Fixture {
    dir: tempfile::TempDir,
    paths: Paths,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths {
            home: dir.path().join("tokenfire"),
            claude_dir: dir.path().join("claude"),
            codex_dir: dir.path().join("codex"),
        };
        let mut cfg = Config::load_or_init(&paths).unwrap();
        cfg.github_login = Some("tokenfire".into());
        cfg.last_version = Some("1.1.0".into());
        cfg.save(&paths).unwrap();
        Self { dir, paths }
    }

    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        cmd.env("TOKENFIRE_HOME", &self.paths.home)
            .env("HOME", self.dir.path())
            .env("TOKENFIRE_LANG", "ko")
            .env("CLAUDE_CONFIG_DIR", &self.paths.claude_dir)
            .env("CODEX_HOME", &self.paths.codex_dir)
            .env("GH_CONFIG_DIR", self.dir.path().join("gh"))
            .env("TERM", "xterm-256color")
            .env("COLORTERM", "truecolor")
            .env_remove("NO_COLOR")
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .env_remove("GH_ENTERPRISE_TOKEN")
            .env_remove("GITHUB_ENTERPRISE_TOKEN");
        cmd
    }

    fn pipe(&self, args: &[&str]) -> Output {
        self.command(env!("CARGO_BIN_EXE_tokenfire"))
            .args(args)
            .output()
            .unwrap()
    }

    #[cfg(target_os = "macos")]
    fn tty(&self, args: &[&str], width: &str, no_color: bool) -> Output {
        let bin = self.dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let gh = bin.join("gh");
        fs::write(&gh, "#!/bin/sh\nexit 1\n").unwrap();
        fs::set_permissions(&gh, fs::Permissions::from_mode(0o700)).unwrap();
        let mut cmd = self.command("/usr/bin/script");
        cmd.env(
            "PATH",
            std::env::join_paths([bin.as_path(), "/usr/bin".as_ref(), "/bin".as_ref()]).unwrap(),
        );
        cmd.args(["-qe", "/dev/null", "/bin/sh", "-c"])
            .arg("/bin/stty cols \"$1\" rows 24; shift; exec \"$@\"")
            .args(["sh", width, env!("CARGO_BIN_EXE_tokenfire")])
            .args(args);
        if no_color {
            cmd.env("NO_COLOR", "1");
        }
        cmd.output().unwrap()
    }

    fn seed_ledger(&self) {
        let output = self.pipe(&["sync", "--dry-run"]);
        assert!(output.status.success(), "{output:?}");
    }
}

fn stdout(output: Output) -> String {
    assert!(output.status.success(), "{output:?}");
    terminal_text(output.stdout)
}

fn terminal_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap()
        .trim_start_matches("^D\u{8}\u{8}")
        .to_owned()
}

#[cfg(target_os = "macos")]
fn strip_sgr(line: &str) -> String {
    let mut parts = line.split('\x1b');
    let mut plain = parts.next().unwrap().to_owned();
    for part in parts {
        plain.push_str(part.split_once('m').unwrap().1);
    }
    plain
}

fn has_art(text: &str) -> bool {
    text.contains(['▀', '▄', '█'])
}

#[test]
fn piped_commands_use_plain_output() {
    let env = Fixture::new();
    env.seed_ledger();
    for args in [&[][..], &["status"][..], &["mascot", "burnie"][..]] {
        let text = stdout(env.pipe(args));
        assert!(!text.contains('\x1b'), "{text:?}");
        assert!(!has_art(&text), "{text:?}");
    }
    let preview = stdout(env.pipe(&["sync", "--dry-run"]));
    assert!(preview.starts_with("미리 보기: Lv.0"), "{preview:?}");
    assert_eq!(preview.lines().count(), 1);
}

#[cfg(target_os = "macos")]
#[test]
fn tty_headers_and_no_color_fallback() {
    let env = Fixture::new();
    let empty = stdout(env.tty(&[], "80", false));
    assert!(has_art(&empty) && empty.contains("아직 동기화하지 않았습니다."));
    env.seed_ledger();
    for args in [&[][..], &["status"][..]] {
        let text = stdout(env.tty(args, "80", false));
        assert!(has_art(text.lines().next().unwrap()), "{text:?}");
        assert!(text.contains("\x1b[38;2;"));
        let plain = stdout(env.tty(args, "80", true));
        assert!(!plain.contains('\x1b') && !has_art(&plain), "{plain:?}");

        let narrow = stdout(env.tty(args, "30", false));
        assert!(narrow
            .lines()
            .next()
            .unwrap()
            .trim_start()
            .starts_with("Lv.0"));
        assert!(!has_art(&narrow), "{narrow:?}");
    }
    let preview = stdout(env.tty(&["sync", "--dry-run"], "80", false));
    assert!(preview.contains("🔥") && preview.contains("미리 보기: Lv.0"));
    assert_eq!(preview.lines().count(), 1);
    assert!(!has_art(&preview));
}

#[cfg(target_os = "macos")]
#[test]
fn manual_sync_renders_header_before_steps_without_auth() {
    let env = Fixture::new();
    let output = env.tty(&["sync"], "80", false);
    assert!(!output.status.success(), "{output:?}");
    let text = terminal_text(output.stdout);
    assert!(has_art(text.lines().next().unwrap()), "{text:?}");
    let plain = strip_sgr(&text);
    assert!(plain.contains("✓ 로그를 읽었습니다."));
    assert!(plain.contains("✓ 카드를 그렸습니다."));
    assert!(plain.contains("✗ GitHub 인증에 실패했습니다."));
    assert!(env.paths.home.join("out/profile.json").is_file());
}

#[cfg(target_os = "macos")]
#[test]
fn snippet_decorations_leave_markdown_lines_intact() {
    let env = Fixture::new();
    env.seed_ledger();
    let missing = env.tty(&["snippet"], "80", false);
    assert!(!missing.status.success());
    let missing = strip_sgr(&terminal_text(missing.stdout));
    assert!(missing.contains("✗ 연결된 공개 gist가 없습니다."));
    assert!(missing.contains("› tokenfire sync를 실행해 gist를 만들어 주세요."));

    let mut cfg = Config::load_or_init(&env.paths).unwrap();
    cfg.public_gist_id = Some("0123456789abcdef".into());
    cfg.save(&env.paths).unwrap();
    for args in [&["snippet"][..], &["snippet", "--dynamic"][..]] {
        let plain = stdout(env.pipe(args));
        let styled = strip_sgr(&stdout(env.tty(args, "80", false)));
        let lines: Vec<_> = styled.lines().collect();
        assert!(lines[0].starts_with("── README 스니펫"));
        assert!(lines[lines.len() - 2].chars().all(|ch| ch == '─'));
        assert_eq!(lines[lines.len() - 1], "복사: tokenfire snippet | pbcopy");
        assert!(plain.lines().all(|line| line.starts_with("[![")));
        assert_eq!(plain.lines().collect::<Vec<_>>(), lines[1..lines.len() - 2]);
        let no_color = stdout(env.tty(args, "80", true));
        assert!(!no_color.contains('\x1b'));
        assert_eq!(
            no_color.lines().collect::<Vec<_>>(),
            plain.lines().collect::<Vec<_>>()
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn mascot_and_import_use_their_own_styled_steps() {
    let env = Fixture::new();
    let mascot = stdout(env.tty(&["mascot", "burnie"], "80", false));
    assert!(has_art(mascot.lines().next().unwrap()));
    assert!(strip_sgr(&mascot).contains("✓ 마스코트를 burnie로 바꿨습니다."));

    fs::create_dir_all(&env.paths.claude_dir).unwrap();
    fs::write(
        env.paths.stats_cache_file(),
        r#"{"lastComputedDate":"2026-11-17","modelUsage":{},"dailyModelTokens":[]}"#,
    )
    .unwrap();
    let imported = strip_sgr(&stdout(env.tty(&["import-stats", "--force"], "80", false)));
    let mut lines = imported.lines();
    assert_eq!(lines.next(), Some("  ✓ 통계 파일을 읽었습니다."));
    assert_eq!(lines.next(), Some("  ✓ 카드와 프로필을 다시 그렸습니다."));
    assert_eq!(lines.next(), Some(""));
    assert_eq!(lines.next(), Some("  ✓ 통계 스냅샷을 다시 가져왔습니다."));
}

#[cfg(target_os = "macos")]
#[test]
fn scheduled_output_on_tty_preserves_log_lines() {
    let env = Fixture::new();
    let text = stdout(env.tty(&["sync", "--dry-run", "--non-interactive"], "80", false));
    assert!(text
        .lines()
        .next()
        .unwrap()
        .ends_with("동기화를 시작합니다 (예약 실행, dry-run)."));
    assert!(text
        .lines()
        .last()
        .unwrap()
        .ends_with("동기화를 완료했습니다."));
    assert!(text.contains("읽은 로그 파일 0개, 건너뛴 줄 0줄"));
    assert!(!text.contains('\x1b') && !has_art(&text));
}

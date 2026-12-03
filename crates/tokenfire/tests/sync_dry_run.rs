use std::fs;
use std::path::PathBuf;
use std::process::Command;

use chrono::{DateTime, Days, Local, TimeZone};
use tokenfire::config::Config;
use tokenfire::paths::Paths;
use tokenfire::sync::{collect_and_render, resolve_login, SyncError, SyncLock};
use tokenfire_core::render::badges::{render_badge, BadgeData, Theme};
use tokenfire_core::render::mascot::{Mascot, MascotKind};
use tokenfire_core::render::{Look, Mode, Sky};

const CLAUDE_LOG: &str = r#"{"type":"assistant","timestamp":"2026-11-20T10:00:00Z","message":{"id":"msg_SECRET","model":"claude-opus-5-5","content":[{"type":"text","text":"SECRET_PROMPT"}],"usage":{"input_tokens":10,"output_tokens":5,"cache_creation_input_tokens":100,"cache_read_input_tokens":1000}}}
"#;

const CODEX_LOG: &str = concat!(
    r#"{"timestamp":"2026-11-21T09:00:00Z","type":"turn_context","payload":{"turn_id":"t1","model":"gpt-6.2-sol"}}"#,
    "\n",
    r#"{"timestamp":"2026-11-21T09:00:01Z","type":"token_usage_record","payload":{"turn_id":"t1","response_id":"resp_SECRET","usage":{"input_tokens":1000,"cached_input_tokens":600,"cache_write_input_tokens":100,"output_tokens":50}}}"#,
    "\n",
);

const SMALL_STATS: &str = r#"{"lastComputedDate":"2026-11-17","modelUsage":{"claude-opus-5-5":{"inputTokens":1000,"outputTokens":500,"cacheCreationInputTokens":10000,"cacheReadInputTokens":100000}},"dailyModelTokens":[]}"#;
const BIG_STATS: &str = r#"{"lastComputedDate":"2026-11-17","modelUsage":{"claude-opus-5-5":{"inputTokens":9000000,"outputTokens":5000000,"cacheCreationInputTokens":10000000,"cacheReadInputTokens":100000000}},"dailyModelTokens":[]}"#;

const LEGACY_CODEX_LOG: &str = concat!(
    r#"{"timestamp":"2026-11-21T08:59:00Z","type":"session_meta","payload":{"id":"source"}}"#,
    "\n",
    r#"{"timestamp":"2026-11-21T08:59:01Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":34000000000,"output_tokens":567890123,"total_tokens":34567890123}}}}"#,
    "\n",
);
const CODEX_TURN_OVERLAP: &str = r#"{"timestamp":"2026-11-21T09:00:00.500Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":34000001000,"output_tokens":567890173,"total_tokens":34567891173},"last_token_usage":{"input_tokens":1000,"cached_input_tokens":500,"cache_write_input_tokens":100,"output_tokens":50,"total_tokens":1050}}}}"#;

struct Env {
    dir: tempfile::TempDir,
    paths: Paths,
}

impl Env {
    fn new() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let paths = Paths {
            home: root.join("tf"),
            claude_dir: root.join("claude"),
            codex_dir: root.join("codex"),
        };
        let env = Env { dir, paths };
        write(&env.claude_log(), CLAUDE_LOG);
        write(
            &env.paths.codex_dir.join("sessions/2026/11/b.jsonl"),
            CODEX_LOG,
        );
        write(&env.paths.claude_dir.join("stats-cache.json"), SMALL_STATS);
        fs::create_dir_all(&env.paths.home).unwrap();
        env
    }

    fn claude_log(&self) -> PathBuf {
        self.paths.claude_dir.join("projects/p/a.jsonl")
    }

    fn root_str(&self) -> &str {
        self.dir.path().to_str().unwrap()
    }

    fn cli(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tokenfire"));
        cmd.env("TOKENFIRE_HOME", &self.paths.home)
            .env("TOKENFIRE_LANG", "ko")
            .env("CLAUDE_CONFIG_DIR", &self.paths.claude_dir)
            .env("CODEX_HOME", &self.paths.codex_dir)
            .env("GH_CONFIG_DIR", self.dir.path().join("gh"))
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .env_remove("GH_ENTERPRISE_TOKEN")
            .env_remove("GITHUB_ENTERPRISE_TOKEN");
        cmd
    }

    fn config_with_login(&self) -> Config {
        let mut cfg = Config::load_or_init(&self.paths).unwrap();
        cfg.github_login = Some("tokenfire".into());
        cfg.save(&self.paths).unwrap();
        cfg
    }

    fn run(&self) -> Result<(tokenfire::sync::Rendered, tokenfire::sync::SyncReport), SyncError> {
        let cfg = Config::load_or_init(&self.paths).unwrap();
        collect_and_render(&self.paths, &cfg, now())
    }

    fn total(&self) -> u64 {
        self.run().unwrap().1.total_tokens
    }
}

fn write(path: &std::path::Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn now() -> DateTime<Local> {
    Local.with_ymd_and_hms(2026, 12, 2, 13, 0, 0).unwrap()
}

#[test]
fn resolve_login_prefers_cached() {
    let env = Env::new();
    let mut cfg = Config::load_or_init(&env.paths).unwrap();
    cfg.github_login = Some("a".into());
    let login = resolve_login(&mut cfg, || panic!("저장한 로그인을 써야 한다"));
    assert_eq!(login.as_deref(), Some("a"));
}

#[test]
fn resolve_login_fetches_and_saves() {
    let env = Env::new();
    let mut cfg = Config::load_or_init(&env.paths).unwrap();
    let login = resolve_login(&mut cfg, || Some("b".into()));
    assert_eq!(login.as_deref(), Some("b"));
    assert_eq!(cfg.github_login.as_deref(), Some("b"));
}

#[test]
fn dry_run_without_gh_has_no_signature() {
    let env = Env::new();
    let out = env.dir.path().join("out");
    let result = env
        .cli()
        .args(["sync", "--dry-run", "--out"])
        .arg(&out)
        .env("PATH", env.dir.path())
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let svgs = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "svg"));
    assert_eq!(
        svgs.inspect(|path| {
            let svg = fs::read_to_string(path).unwrap();
            assert!(!svg.contains(r#"id="signature""#), "{path:?}");
        })
        .count(),
        16,
    );
    assert_eq!(Config::load_or_init(&env.paths).unwrap().github_login, None);
}

#[test]
fn dry_run_writes_dynamic_files() {
    let env = Env::new();
    let out = render_to_disk(&env);
    for theme in Theme::ALL {
        let svg = fs::read_to_string(out.join(format!("{}-dynamic.svg", theme.slug()))).unwrap();
        assert!(svg.contains(r#"id="signature""#), "{}", theme.slug());
        let light = fs::read_to_string(out.join(format!("{}-light.svg", theme.slug()))).unwrap();
        assert!(svg == light, "{}", theme.slug());
    }
    let profile: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("profile.json")).unwrap()).unwrap();
    assert_eq!(profile["sky"], "day");
}

#[test]
fn dynamic_upgrade_notice_for_older_direct_syncs_with_a_public_gist() {
    let cases = [
        (true, false, None, true),
        (true, false, Some("1.0.0"), true),
        (true, false, Some("1.1.0-rc.1"), true),
        (true, false, Some("1.1.0"), false),
        (true, false, Some("1.10.0"), false),
        (true, true, None, false),
        (false, false, None, false),
    ];
    for (public_gist, scheduled, version, notice) in cases {
        let env = Env::new();
        let mut cfg = env.config_with_login();
        cfg.public_gist_id = public_gist.then(|| "public-id".into());
        cfg.last_version = version.map(str::to_owned);
        cfg.save(&env.paths).unwrap();

        let mut cli = env.cli();
        cli.args(["sync", "--dry-run"]);
        if scheduled {
            cli.arg("--non-interactive");
        }
        let result = cli.output().unwrap();
        assert!(result.status.success(), "{result:?}");
        assert_eq!(
            String::from_utf8(result.stdout)
                .unwrap()
                .lines()
                .any(|line| line == "다이나믹 배지 4장이 공개 gist에 추가로 올라갑니다."),
            notice,
            "{public_gist}, {scheduled}, {version:?}",
        );
        if notice {
            cfg.last_version = Some(env!("CARGO_PKG_VERSION").into());
        }
        if !scheduled {
            cfg.lang = Some("ko".into());
        }
        assert_eq!(Config::load_or_init(&env.paths).unwrap(), cfg);
    }
}

#[test]
fn plain_output_has_no_escape() {
    let env = Env::new();
    fs::write(env.paths.claude_dir.join("stats-cache.json"), "{").unwrap();
    let output = env
        .cli()
        .args(["sync", "--dry-run"])
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .env_remove("NO_COLOR")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(!output.stdout.contains(&0x1b));
    assert!(!output.stderr.contains(&0x1b));
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .starts_with("미리 보기: Lv."));
    assert!(String::from_utf8(output.stderr).unwrap().contains("경고:"));
}

#[test]
fn non_interactive_log_lines_unchanged() {
    use tokenfire::sync::{log_end_line, log_start_line};

    let now = now();
    let stamp = now.format("%Y-%m-%d %H:%M:%S %:z");
    assert_eq!(
        log_start_line(now, true, false),
        format!("[{stamp}] 동기화를 시작합니다 (예약 실행).")
    );
    assert_eq!(
        log_end_line(now, Ok::<(), &str>(())),
        format!("[{stamp}] 동기화를 완료했습니다.")
    );
    assert_eq!(
        log_end_line(now, Err("실패 원인")),
        format!("[{stamp}] 동기화에 실패했습니다: 실패 원인")
    );
}

#[test]
fn dry_run_is_idempotent() {
    let env = Env::new();
    let (r1, s1) = env.run().unwrap();
    let (r2, s2) = env.run().unwrap();
    assert_eq!(s1.total_tokens, s2.total_tokens);
    assert_eq!(
        r1.public_files["profile.json"],
        r2.public_files["profile.json"]
    );
    let profile: serde_json::Value =
        serde_json::from_str(&r1.public_files["profile.json"]).unwrap();
    assert_eq!(profile["total_tokens"].as_u64().unwrap(), s1.total_tokens);
    assert!(profile.get("weighted_total").is_none());
    assert_eq!(profile["level"].as_u64().unwrap(), s1.level as u64);
    assert!(profile["stage_name"].is_string() && profile["updated_at"].is_string());
    assert!(s1.total_tokens > 0);
    assert_eq!(s1.files, 2);
}

#[test]
fn deleting_logs_does_not_shrink_totals() {
    let env = Env::new();
    let before = env.total();
    fs::remove_file(env.claude_log()).unwrap();
    assert_eq!(env.total(), before);
}

#[test]
fn stats_snapshot_is_imported_once() {
    let env = Env::new();
    let first = env.total();
    write(&env.paths.claude_dir.join("stats-cache.json"), BIG_STATS);
    assert_eq!(env.total(), first);
}

#[test]
fn sync_preserves_forked_prefix_and_replaces_cached_overlap_in_either_file_order() {
    let (context, modern) = CODEX_LOG.split_once('\n').unwrap();
    let prefix = LEGACY_CODEX_LOG.replace("\"source\"", "\"fork\"");
    let legacy_fork = format!("{prefix}{context}\n{CODEX_TURN_OVERLAP}\n");
    let mixed_fork = format!("{legacy_fork}{modern}");

    for source_first in [true, false] {
        let env = Env::new();
        fs::remove_dir_all(&env.paths.claude_dir).unwrap();
        let active = env.paths.codex_dir.join("sessions/2026/11/b.jsonl");
        let archived = env.paths.codex_dir.join("archived_sessions/b.jsonl");
        let (source, fork) = if source_first {
            (active, archived)
        } else {
            (archived, active)
        };
        write(&source, LEGACY_CODEX_LOG);
        write(&fork, &legacy_fork);
        assert_eq!(env.total(), 34_567_891_173);

        write(&fork, &mixed_fork);
        assert_eq!(env.total(), 34_567_891_173, "source_first={source_first}");
        assert_eq!(env.total(), 34_567_891_173);
        assert_eq!(
            fs::read_to_string(env.paths.cache_file())
                .unwrap()
                .lines()
                .count(),
            2
        );
    }
}

#[test]
fn sync_adds_legacy_prefix_without_changing_existing_modern_cache_rows() {
    let env = Env::new();
    let (_, report) = env.run().unwrap();
    let old_cache = fs::read_to_string(env.paths.cache_file()).unwrap();
    let source = env.paths.codex_dir.join("sessions/2026/11/b.jsonl");
    write(&source, &format!("{LEGACY_CODEX_LOG}{CODEX_LOG}"));

    let (_, mixed_report) = env.run().unwrap();
    assert_eq!(
        mixed_report.total_tokens,
        report.total_tokens + 34_567_890_123
    );
    let mixed_cache = fs::read_to_string(env.paths.cache_file()).unwrap();
    assert_eq!(mixed_cache.lines().count(), old_cache.lines().count() + 1);
    assert!(old_cache
        .lines()
        .all(|line| mixed_cache.lines().any(|row| row == line)));

    let without_prefix = Env::new();
    let (baseline, report) = without_prefix.run().unwrap();
    let source = without_prefix
        .paths
        .codex_dir
        .join("sessions/2026/11/b.jsonl");
    let (context, modern) = CODEX_LOG.split_once('\n').unwrap();
    write(
        &source,
        &format!("{context}\n{CODEX_TURN_OVERLAP}\n{modern}"),
    );
    let (mixed, mixed_report) = without_prefix.run().unwrap();
    assert_eq!(mixed_report.total_tokens, report.total_tokens);
    assert_eq!(mixed.ledger_json, baseline.ledger_json);
}

#[test]
fn outputs_contain_no_paths_or_message_ids() {
    let env = Env::new();
    let (r, _) = env.run().unwrap();
    for s in r.public_files.values().chain([&r.ledger_json]) {
        assert!(!s.contains(env.root_str()) && !s.contains("msg_") && !s.contains("resp_"));
        assert!(!s.contains("SECRET"));
    }
    let local = fs::read_to_string(env.paths.home.join("messages.jsonl")).unwrap();
    assert!(!local.contains("msg_SECRET") && !local.contains("resp_SECRET"));
}

#[test]
fn unreadable_log_file_is_a_warning_not_a_failure() {
    let env = Env::new();
    write(&env.paths.claude_dir.join("projects/p/bad.jsonl"), "");
    fs::write(
        env.paths.claude_dir.join("projects/p/bad.jsonl"),
        [0xff, 0xfe, 0x00],
    )
    .unwrap();
    let (_, report) = env.run().unwrap();
    assert!(report.warnings.iter().any(|w| w.contains("읽지 못")));
    assert!(!report.warnings.iter().any(|w| w.contains(env.root_str())));
}

#[test]
fn second_concurrent_sync_is_refused_with_a_clear_message() {
    let env = Env::new();
    let _held = SyncLock::acquire(&env.paths).unwrap();
    match env.run() {
        Err(SyncError::Locked) => {}
        other => panic!("잠금 오류여야 하는데: {:?}", other.map(|_| ())),
    }
    assert!(SyncError::Locked.to_string().contains("다른 동기화"));
    // 자식 프로세스를 띄우는 확인은 fork가 잠금 파일 기술자를 잠시 복제하므로 sync_lock_cli.rs에서 따로 돈다.
    drop(_held);
    assert!(env.run().is_ok());
}

#[test]
fn config_is_created_once_and_reused() {
    let env = Env::new();
    let a = Config::load_or_init(&env.paths).unwrap();
    let b = Config::load_or_init(&env.paths).unwrap();
    assert_eq!(a.device_id, b.device_id);
    assert_eq!(a.device_label, format!("darwin-{}", &a.device_id[..4]));
    assert!(a.stats_import);
}

#[test]
fn outputs_are_written_while_the_lock_is_held() {
    let env = Env::new();
    let cfg = Config::load_or_init(&env.paths).unwrap();
    let lock = SyncLock::acquire(&env.paths).unwrap();
    let (rendered, _) = tokenfire::sync::collect_locked(&lock, &env.paths, &cfg, now()).unwrap();
    let out = env.dir.path().join("out");
    tokenfire::sync::write_outputs(&lock, &out, &rendered).unwrap();
    let body = tokenfire::gist::gist_body("tokenfire badge", true, &rendered.public_files);
    assert_eq!(body["files"].as_object().unwrap().len(), 17);
    for (name, contents) in &rendered.public_files {
        assert_eq!(body["files"][name]["content"], contents.as_str());
        assert_eq!(&fs::read_to_string(out.join(name)).unwrap(), contents);
    }
    // 쓰는 동안에도 잠금이 유지되어 다른 동기화는 들어오지 못한다.
    assert!(matches!(
        SyncLock::acquire(&env.paths),
        Err(SyncError::Locked)
    ));
    assert!(
        out.join("card-light.svg").is_file()
            && out.join("badge-dark.svg").is_file()
            && out.join("profile.json").is_file()
    );
    drop(lock);
    assert!(SyncLock::acquire(&env.paths).is_ok());
}

#[test]
fn run_sync_writes_files_under_a_single_lock() {
    let env = Env::new();
    env.config_with_login();
    let out = env.dir.path().join("out2");
    let opts = tokenfire::sync::SyncOptions {
        dry_run: true,
        out_dir: Some(out.clone()),
        non_interactive: true,
        yes: false,
        now: now(),
    };
    tokenfire::sync::run_sync(&env.paths, &opts).unwrap();
    assert!(out.join("card-dark.svg").is_file());
    assert!(SyncLock::acquire(&env.paths).is_ok());
}

fn render_to_disk(env: &Env) -> PathBuf {
    env.config_with_login();
    let out = env.dir.path().join("out");
    let opts = tokenfire::sync::SyncOptions {
        dry_run: true,
        out_dir: Some(out.clone()),
        non_interactive: true,
        yes: false,
        now: now(),
    };
    tokenfire::sync::run_sync(&env.paths, &opts).unwrap();
    out
}

fn assert_themes(out: &std::path::Path, total: u64, daily: Vec<u64>, streak: u32) {
    let start = now().date_naive() - Days::new(364);
    let data = BadgeData {
        total,
        streak,
        start,
        daily,
        login: Some("tokenfire".into()),
    };
    let mascot = Mascot::builtin(MascotKind::Tochi);
    for theme in Theme::ALL {
        for (look, suffix) in [
            (Look::plain(Mode::Light), "light"),
            (Look::plain(Mode::Dark), "dark"),
            (Look::dynamic(Sky::at_hour(13)), "dynamic"),
        ] {
            let file = format!("{}-{suffix}.svg", theme.slug());
            let actual =
                fs::read_to_string(out.join(&file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            assert!(
                actual == render_badge(theme, look, &data, mascot),
                "{file} differs"
            );
        }
    }
}

#[test]
fn empty_dry_run_writes_all_themes_aliases_and_profile() {
    let env = Env::new();
    fs::remove_dir_all(&env.paths.claude_dir).unwrap();
    fs::remove_dir_all(&env.paths.codex_dir).unwrap();
    let out = render_to_disk(&env);
    let mut files: Vec<_> = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            "achievement-card-dark.svg",
            "achievement-card-dynamic.svg",
            "achievement-card-light.svg",
            "badge-dark.svg",
            "badge-light.svg",
            "card-dark.svg",
            "card-light.svg",
            "compact-dark.svg",
            "compact-dynamic.svg",
            "compact-light.svg",
            "kiln-gauge-dark.svg",
            "kiln-gauge-dynamic.svg",
            "kiln-gauge-light.svg",
            "profile.json",
            "scene-card-dark.svg",
            "scene-card-dynamic.svg",
            "scene-card-light.svg",
        ]
    );
    let profile: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("profile.json")).unwrap()).unwrap();
    assert_eq!(profile["mascot"], "tochi");
    assert_eq!(profile["level"], 0);
    assert_eq!(profile["total_tokens"], 0);
    assert_themes(&out, 0, vec![0; 365], 0);
    for (alias, theme) in [("card", "scene-card"), ("badge", "compact")] {
        for mode in ["light", "dark"] {
            let read = |name| fs::read(out.join(format!("{name}-{mode}.svg"))).unwrap();
            assert_eq!(read(alias), read(theme));
        }
    }
}

#[test]
fn short_history_is_padded_to_today_and_stats_fill_only_missing_dates() {
    let env = Env::new();
    fs::remove_dir_all(&env.paths.codex_dir).unwrap();
    let today = now();
    let yesterday = today - Days::new(1);
    let day_before = today.date_naive() - Days::new(2);
    let zero_day = today - Days::new(3);
    let log = CLAUDE_LOG.replace("2026-11-20T10:00:00Z", &yesterday.to_rfc3339());
    let mut zero_log: serde_json::Value = serde_json::from_str(CLAUDE_LOG).unwrap();
    zero_log["timestamp"] = serde_json::json!(zero_day.to_rfc3339());
    zero_log["message"]["id"] = serde_json::json!("msg_zero");
    zero_log["message"]["usage"] = serde_json::json!({"input_tokens": 0});
    write(&env.claude_log(), &format!("{log}{zero_log}\n"));
    let stats = serde_json::json!({
        "lastComputedDate": today.date_naive().to_string(),
        "modelUsage": {},
        "dailyModelTokens": [
            {"date": day_before.to_string(), "tokensByModel": {"model-a": 20, "model-b": 40}},
            {"date": yesterday.date_naive().to_string(), "tokensByModel": {"model-a": 90}},
            {"date": zero_day.date_naive().to_string(), "tokensByModel": {"model-a": 200}},
            {"date": (today.date_naive() - Days::new(366)).to_string(), "tokensByModel": {"model-a": 200}},
            {"date": (today.date_naive() + Days::new(1)).to_string(), "tokensByModel": {"model-a": 200}},
        ],
    });
    write(&env.paths.stats_cache_file(), &stats.to_string());
    let out = render_to_disk(&env);
    let mut daily = vec![0; 365];
    daily[362..].copy_from_slice(&[60, 1115, 0]);
    assert_themes(&out, 1115, daily, 2);
}

#[test]
fn first_day_usage_counts_toward_the_streak() {
    let env = Env::new();
    fs::remove_dir_all(&env.paths.codex_dir).unwrap();
    fs::remove_file(env.paths.stats_cache_file()).unwrap();
    let log = CLAUDE_LOG.replace("2026-11-20T10:00:00Z", &now().to_rfc3339());
    write(&env.claude_log(), &log);
    let out = render_to_disk(&env);
    let mut daily = vec![0; 365];
    daily[364] = 1115;
    assert_themes(&out, 1115, daily, 1);
}

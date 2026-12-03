use std::fs;
use std::process::{Command, Output};

use serde_json::{json, Value};
use tokenfire::config::Config;
use tokenfire::paths::Paths;

const LEGACY_CONFIG: &str = r#"{
    "device_id": "legacy-device",
    "device_label": "legacy-label",
    "public_gist_id": "public-id",
    "secret_gist_id": "secret-id",
    "stats_import": false
}"#;

struct Fixture {
    _temp: tempfile::TempDir,
    paths: Paths,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let paths = Paths {
            home: temp.path().join("tokenfire"),
            claude_dir: temp.path().join("claude"),
            codex_dir: temp.path().join("codex"),
        };
        fs::create_dir(&paths.home).unwrap();
        fs::write(paths.config_file(), LEGACY_CONFIG).unwrap();
        Self { _temp: temp, paths }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tokenfire"));
        cmd.args(args)
            .env("HOME", self._temp.path())
            .env("TOKENFIRE_HOME", &self.paths.home)
            .env("CLAUDE_CONFIG_DIR", &self.paths.claude_dir)
            .env("CODEX_HOME", &self.paths.codex_dir)
            .env("GH_CONFIG_DIR", self.paths.home.join("gh"))
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .env_remove("GH_ENTERPRISE_TOKEN")
            .env_remove("GITHUB_ENTERPRISE_TOKEN");
        cmd
    }

    fn cli(&self, args: &[&str]) -> Output {
        self.command(args)
            .env("TOKENFIRE_LANG", "ko")
            .output()
            .unwrap()
    }

    fn config_json(&self) -> Value {
        serde_json::from_slice(&fs::read(self.paths.config_file()).unwrap()).unwrap()
    }
}

#[test]
fn old_config_loads() {
    let env = Fixture::new();
    let cfg = Config::load_or_init(&env.paths).unwrap();
    assert_eq!(cfg.github_login, None);
    assert_eq!(cfg.last_version, None);
    assert_eq!(cfg.lang, None);
}

#[test]
fn legacy_config_defaults_to_tochi_and_preserves_existing_fields() {
    let env = Fixture::new();
    let cfg = Config::load_or_init(&env.paths).unwrap();
    cfg.save(&env.paths).unwrap();
    let mut expected: Value = serde_json::from_str(LEGACY_CONFIG).unwrap();
    expected["mascot"] = json!("tochi");
    expected["github_login"] = Value::Null;
    expected["last_version"] = Value::Null;
    expected["lang"] = Value::Null;
    assert_eq!(env.config_json(), expected);
}

#[test]
fn mascot_command_saves_burnie_without_changing_other_settings() {
    let env = Fixture::new();
    let output = env.cli(&["mascot", "burnie"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut expected: Value = serde_json::from_str(LEGACY_CONFIG).unwrap();
    expected["mascot"] = json!("burnie");
    expected["github_login"] = Value::Null;
    expected["last_version"] = Value::Null;
    expected["lang"] = json!("ko");
    assert_eq!(env.config_json(), expected);

    let out = env.paths.home.join("dry-run");
    let output = env.cli(&["sync", "--dry-run", "--out", out.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let profile: Value =
        serde_json::from_slice(&fs::read(out.join("profile.json")).unwrap()).unwrap();
    assert_eq!(profile["mascot"], "burnie");
    for theme in ["scene-card", "compact", "kiln-gauge", "achievement-card"] {
        assert!(fs::read_to_string(out.join(format!("{theme}-dark.svg")))
            .unwrap()
            .contains("<title id=\"title\">BURNIE · LV.0/10"));
    }
}

#[test]
fn status_saves_detected_lang_and_scheduled_sync_uses_it() {
    let env = Fixture::new();
    for (locale, stored, device) in [
        ("ko_KR.UTF-8", "ko", "기기:"),
        ("en_US.UTF-8", "en", "Device:"),
    ] {
        let output = env
            .command(&["status"])
            .env_remove("TOKENFIRE_LANG")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env("LANG", locale)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains(device));
        assert_eq!(env.config_json()["lang"], stored);
    }

    let mut cfg = Config::load_or_init(&env.paths).unwrap();
    cfg.github_login = Some("tokenfire".into());
    cfg.save(&env.paths).unwrap();
    let output = env
        .command(&["sync", "--dry-run", "--non-interactive"])
        .env("TOKENFIRE_LANG", "ko")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Log files read: 0. Lines skipped: 0."),
        "{stdout}"
    );
    assert!(stdout
        .lines()
        .next()
        .unwrap()
        .ends_with("동기화를 시작합니다 (예약 실행, dry-run)."));
    assert!(stdout
        .lines()
        .last()
        .unwrap()
        .ends_with("동기화를 완료했습니다."));
    assert_eq!(env.config_json()["lang"], "en");
}

#[test]
fn invalid_mascot_is_rejected_before_dry_run_touches_config_or_outputs() {
    let env = Fixture::new();
    let mut config = env.config_json();
    config["mascot"] = json!("foo");
    let config_text = config.to_string();
    fs::write(env.paths.config_file(), &config_text).unwrap();
    let out = env.paths.home.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(out.join("card-light.svg"), "existing card").unwrap();

    let output = env.cli(&["sync", "--dry-run", "--out", out.to_str().unwrap()]);
    assert!(!output.status.success(), "invalid mascot was accepted");
    let message = String::from_utf8_lossy(&output.stderr);
    for expected in ["mascot", "foo", "tochi", "burnie"] {
        assert!(message.contains(expected), "{message}");
    }
    assert_eq!(
        fs::read_to_string(env.paths.config_file()).unwrap(),
        config_text
    );
    assert_eq!(
        fs::read_to_string(out.join("card-light.svg")).unwrap(),
        "existing card"
    );
    assert_eq!(fs::read_dir(out).unwrap().count(), 1);
    assert!(!env.paths.cache_file().exists());
}

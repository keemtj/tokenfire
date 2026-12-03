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

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_tokenfire"))
            .args(args)
            .env("TOKENFIRE_HOME", &self.paths.home)
            .env("CLAUDE_CONFIG_DIR", &self.paths.claude_dir)
            .env("CODEX_HOME", &self.paths.codex_dir)
            .env("GH_CONFIG_DIR", self.paths.home.join("gh"))
            .env_remove("GH_TOKEN")
            .env_remove("GITHUB_TOKEN")
            .env_remove("GH_ENTERPRISE_TOKEN")
            .env_remove("GITHUB_ENTERPRISE_TOKEN")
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

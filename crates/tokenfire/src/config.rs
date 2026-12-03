//! `config.json`: 기기 식별자, gist 연결 정보, 마스코트 설정이다.

use std::fs;
use std::io;

use serde::{de, Deserialize, Deserializer, Serialize};
use tokenfire_core::render::mascot::MascotKind;

use crate::i18n::Lang;
use crate::paths::Paths;

fn default_stats_import() -> bool {
    true
}

fn deserialize_mascot<'de, D: Deserializer<'de>>(deserializer: D) -> Result<MascotKind, D::Error> {
    MascotKind::deserialize(deserializer).map_err(|e| de::Error::custom(format!("mascot: {e}")))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub device_id: String,
    pub device_label: String,
    pub public_gist_id: Option<String>,
    pub secret_gist_id: Option<String>,
    #[serde(default)]
    pub github_login: Option<String>,
    #[serde(default)]
    pub last_version: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default = "default_stats_import")]
    pub stats_import: bool,
    #[serde(default, deserialize_with = "deserialize_mascot")]
    pub mascot: MascotKind,
}

impl Config {
    /// 설정 파일을 읽고, 없으면 새 기기 식별자로 만들어 저장한다.
    pub fn load_or_init(paths: &Paths) -> io::Result<Config> {
        match fs::read_to_string(paths.config_file()) {
            Ok(text) => {
                return serde_json::from_str(&text)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let device_id = uuid::Uuid::new_v4().to_string();
        let cfg = Config {
            device_label: format!("darwin-{}", &device_id[..4]),
            device_id,
            public_gist_id: None,
            secret_gist_id: None,
            github_login: None,
            last_version: None,
            lang: None,
            stats_import: true,
            mascot: MascotKind::default(),
        };
        fs::create_dir_all(&paths.home)?;
        let json = serde_json::to_string_pretty(&cfg).map_err(io::Error::from)?;
        fs::write(paths.config_file(), json)?;
        Ok(cfg)
    }
}

impl Config {
    pub fn stored_lang(paths: &Paths) -> Option<Lang> {
        #[derive(Deserialize)]
        struct Language {
            lang: Option<String>,
        }

        let data = fs::read(paths.config_file()).ok()?;
        let saved = serde_json::from_slice::<Language>(&data).ok()?;
        Lang::from_locale(saved.lang.as_deref()?)
    }

    pub fn set_lang(&mut self, lang: Lang) -> bool {
        let code = lang.code();
        if self.lang.as_deref() == Some(code) {
            return false;
        }
        self.lang = Some(code.to_owned());
        true
    }

    pub fn save(&self, paths: &Paths) -> io::Result<()> {
        fs::create_dir_all(&paths.home)?;
        let json = serde_json::to_string_pretty(self).map_err(io::Error::from)?;
        fs::write(paths.config_file(), json)
    }
}

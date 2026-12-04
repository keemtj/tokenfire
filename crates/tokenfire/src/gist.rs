//! GitHub gist 업로드. 토큰은 `gh auth token`으로 그때그때 받고 저장하지 않는다.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::i18n::{self, Lang};

pub const PUBLIC_DESCRIPTION: &str = "tokenfire badge";
pub const SECRET_DESCRIPTION: &str = "tokenfire ledger";
const API_BASE: &str = "https://api.github.com";

/// 요청 하나가 끝나기까지 기다리는 최대 시간이다.
pub const GLOBAL_TIMEOUT: Duration = Duration::from_secs(60);
/// 연결을 맺기까지 기다리는 최대 시간이다.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// `gh auth token`이 끝나기까지 기다리는 최대 시간이다.
pub const GH_TOKEN_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub enum GistError {
    NotFound,
    Unauthorized,
    Network(String),
    Other(u16, String),
}

impl GistError {
    pub fn localized(&self, lang: Lang) -> String {
        match self {
            Self::NotFound => i18n::gist_not_found(lang).into(),
            Self::Unauthorized => i18n::gist_unauthorized(lang).into(),
            Self::Network(error) => i18n::gist_network(lang, error),
            Self::Other(code, _) => i18n::gist_status(lang, *code),
        }
    }

    pub fn from_status(code: u16, body: String) -> GistError {
        match code {
            404 => GistError::NotFound,
            401 | 403 => GistError::Unauthorized,
            _ => GistError::Other(code, body),
        }
    }
}

impl fmt::Display for GistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.localized(Lang::Ko))
    }
}

impl std::error::Error for GistError {}

/// gist가 없을 때 다음에 할 일이다.
#[derive(Debug, PartialEq, Eq)]
pub enum NextStep {
    /// 공개 범위를 설명하고 사용자 확인을 받은 뒤에만 만든다.
    CreateAfterConfirm,
    /// 조용히 다시 만들지 않고 이유를 알린 뒤 끝낸다.
    Abort(String),
}

pub fn on_missing_gist(interactive: bool) -> NextStep {
    if interactive {
        NextStep::CreateAfterConfirm
    } else {
        NextStep::Abort(i18n::gist_missing_for_schedule(Lang::Ko).into())
    }
}

/// `gh` 실행 파일 이름이다.
const GH_EXE: &str = if cfg!(windows) { "gh.exe" } else { "gh" };

/// `PATH`에 없을 때 찾아보는 운영체제별 기본 설치 위치다.
fn fallback_gh_paths() -> Vec<PathBuf> {
    if cfg!(windows) {
        let mut paths = vec![PathBuf::from(r"C:\Program Files\GitHub CLI\gh.exe")];
        if let Some(home) = dirs::home_dir() {
            paths.push(home.join(r"scoop\shims\gh.exe"));
        }
        paths
    } else if cfg!(target_os = "macos") {
        vec![
            PathBuf::from("/opt/homebrew/bin/gh"),
            PathBuf::from("/usr/local/bin/gh"),
        ]
    } else {
        vec![
            PathBuf::from("/home/linuxbrew/.linuxbrew/bin/gh"),
            PathBuf::from("/usr/local/bin/gh"),
            PathBuf::from("/usr/bin/gh"),
        ]
    }
}

/// `path_var`(`PATH` 값)에서 `gh`를 찾고, 없으면 기본 설치 위치 중 있는 것을 쓴다.
pub fn find_gh(path_var: Option<&std::ffi::OsStr>, fallbacks: &[PathBuf]) -> Option<PathBuf> {
    path_var
        .into_iter()
        .flat_map(std::env::split_paths)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join(GH_EXE))
        .chain(fallbacks.iter().cloned())
        .find(|candidate| candidate.is_file())
}

/// `gh` 실행 파일 위치다.
pub fn gh_path() -> Option<PathBuf> {
    find_gh(std::env::var_os("PATH").as_deref(), &fallback_gh_paths())
}

/// 명령을 실행하고 `limit` 안에 끝나지 않으면 종료시킨 뒤 `TimedOut` 오류를 돌려준다.
pub fn run_with_timeout(mut cmd: Command, limit: Duration) -> io::Result<Output> {
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                i18n::command_timed_out(Lang::Ko),
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stdout = Vec::new();
    if let Some(mut pipe) = child.stdout.take() {
        pipe.read_to_end(&mut stdout)?;
    }
    Ok(Output {
        status,
        stdout,
        stderr: Vec::new(),
    })
}

pub fn token_from_gh() -> Result<String, GistError> {
    token_from_gh_with_lang(Lang::Ko)
}

pub fn token_from_gh_with_lang(lang: Lang) -> Result<String, GistError> {
    let gh = gh_path().ok_or_else(|| GistError::Network(i18n::missing_gh(lang).into()))?;
    let mut cmd = Command::new(gh);
    cmd.args(["auth", "token"]);
    let out = run_with_timeout(cmd, GH_TOKEN_TIMEOUT).map_err(|e| {
        if e.kind() == io::ErrorKind::TimedOut {
            GistError::Network(i18n::token_timed_out(lang, GH_TOKEN_TIMEOUT.as_secs()))
        } else {
            GistError::Network(e.to_string())
        }
    })?;
    if !out.status.success() {
        return Err(GistError::Unauthorized);
    }
    let token = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if token.is_empty() {
        return Err(GistError::Unauthorized);
    }
    Ok(token)
}

/// 요청 본문이다: `{"description","public","files":{"<name>":{"content"}}}`.
pub fn gist_body(description: &str, public: bool, files: &BTreeMap<String, String>) -> Value {
    json!({
        "description": description,
        "public": public,
        "files": files_value(files),
    })
}

fn files_value(files: &BTreeMap<String, String>) -> Value {
    let map: serde_json::Map<String, Value> = files
        .iter()
        .map(|(name, content)| (name.clone(), json!({ "content": content })))
        .collect();
    Value::Object(map)
}

/// 모든 요청에 쓰는 ureq 설정이다. 시간 제한이 없으면 예약 실행이 잠금을 쥔 채 멈출 수 있다.
pub fn agent_config() -> ureq::config::Config {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(GLOBAL_TIMEOUT))
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .build()
}

pub struct GistClient {
    pub token: String,
    pub api_base: String,
}

impl GistClient {
    pub fn new(token: String) -> GistClient {
        GistClient {
            token,
            api_base: API_BASE.to_string(),
        }
    }

    fn agent() -> ureq::Agent {
        agent_config().into()
    }

    fn send(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, GistError> {
        let url = format!("{}{path}", self.api_base);
        let agent = Self::agent();
        let auth = format!("Bearer {}", self.token);
        let result = match (method, body) {
            ("GET", _) => agent
                .get(&url)
                .header("Authorization", &auth)
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", "tokenfire")
                .call(),
            ("PATCH", Some(b)) => agent
                .patch(&url)
                .header("Authorization", &auth)
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", "tokenfire")
                .send_json(b),
            (_, Some(b)) => agent
                .post(&url)
                .header("Authorization", &auth)
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", "tokenfire")
                .send_json(b),
            _ => unreachable!("본문 없는 쓰기 요청은 만들지 않는다"),
        };
        let mut resp = result.map_err(|e| GistError::Network(e.to_string()))?;
        let code = resp.status().as_u16();
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| GistError::Network(e.to_string()))?;
        if !(200..300).contains(&code) {
            return Err(GistError::from_status(code, text));
        }
        serde_json::from_str(&text).map_err(|e| GistError::Other(code, e.to_string()))
    }

    /// 토큰 주인의 GitHub 로그인 이름이다.
    pub fn login(&self) -> Result<String, GistError> {
        let v = self.send("GET", "/user", None)?;
        v["login"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| GistError::Other(200, "응답에 login이 없습니다.".into()))
    }

    pub fn create(
        &self,
        public: bool,
        description: &str,
        files: &BTreeMap<String, String>,
    ) -> Result<String, GistError> {
        let v = self.send(
            "POST",
            "/gists",
            Some(&gist_body(description, public, files)),
        )?;
        v["id"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| GistError::Other(201, "응답에 id가 없습니다.".into()))
    }

    pub fn update(&self, id: &str, files: &BTreeMap<String, String>) -> Result<(), GistError> {
        let body = json!({ "files": files_value(files) });
        self.send("PATCH", &format!("/gists/{id}"), Some(&body))
            .map(|_| ())
    }
}

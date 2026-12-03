//! GitHub gist 업로드. 토큰은 `gh auth token`으로 그때그때 받고 저장하지 않는다.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

pub const PUBLIC_DESCRIPTION: &str = "tokenfire badge";
pub const SECRET_DESCRIPTION: &str = "tokenfire ledger";
const DEFAULT_GH: &str = "/opt/homebrew/bin/gh";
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
        match self {
            GistError::NotFound => write!(f, "gist를 찾을 수 없습니다."),
            GistError::Unauthorized => {
                write!(
                    f,
                    "GitHub 인증에 실패했습니다. `gh auth login`으로 gist 권한을 확인해 주세요."
                )
            }
            GistError::Network(e) => write!(f, "네트워크 오류: {e}"),
            GistError::Other(code, _) => write!(f, "GitHub API가 상태 {code}를 돌려주었습니다."),
        }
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
        NextStep::Abort(
            "gist가 없거나 삭제되었습니다. 예약 실행에서는 새로 만들지 않으므로, 터미널에서 `tokenfire sync`를 직접 실행해 주세요."
                .to_string(),
        )
    }
}

/// `gh` 실행 파일 위치다. `which gh`로 찾고, 없으면 Homebrew 기본 경로를 쓴다.
pub fn gh_path() -> Option<PathBuf> {
    if let Ok(out) = Command::new("which").arg("gh").output() {
        if out.status.success() {
            let found = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !found.is_empty() {
                return Some(PathBuf::from(found));
            }
        }
    }
    let fallback = PathBuf::from(DEFAULT_GH);
    fallback.is_file().then_some(fallback)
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
                "명령이 제한 시간 안에 끝나지 않았습니다.",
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
    let gh = gh_path().ok_or_else(|| {
        GistError::Network(
            "gh를 찾지 못했습니다. GitHub CLI를 설치하고 `gh auth login`을 실행해 주세요.".into(),
        )
    })?;
    let mut cmd = Command::new(gh);
    cmd.args(["auth", "token"]);
    let out = run_with_timeout(cmd, GH_TOKEN_TIMEOUT).map_err(|e| {
        if e.kind() == io::ErrorKind::TimedOut {
            GistError::Network(format!(
                "`gh auth token`이 {}초 안에 끝나지 않았습니다.",
                GH_TOKEN_TIMEOUT.as_secs()
            ))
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

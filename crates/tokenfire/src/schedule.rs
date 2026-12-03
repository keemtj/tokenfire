//! macOS launchd 매일 04:00 자동 동기화 등록이다.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::gist::gh_path;
use crate::paths::Paths;

pub const LABEL: &str = "local.tokenfire.sync";

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// `gh`가 있는 디렉터리를 앞에 둔 PATH 값이다.
pub fn path_env(gh: &Path) -> String {
    let dir = gh
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("{dir}:/usr/bin:/bin")
}

/// launchd 에이전트 plist 본문이다. 경로는 모두 절대 경로여야 한다.
pub fn plist_xml(exe: &Path, path_env: &str, log: &Path) -> String {
    let exe = xml_escape(&exe.to_string_lossy());
    let log = xml_escape(&log.to_string_lossy());
    let path_env = xml_escape(path_env);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
        <string>sync</string>
        <string>--non-interactive</string>
    </array>
    <key>StartCalendarInterval</key>
    <dict>
        <key>Hour</key>
        <integer>4</integer>
        <key>Minute</key>
        <integer>0</integer>
    </dict>
    <key>StandardOutPath</key>
    <string>{log}</string>
    <key>StandardErrorPath</key>
    <string>{log}</string>
    <key>EnvironmentVariables</key>
    <dict>
        <key>PATH</key>
        <string>{path_env}</string>
    </dict>
    <key>RunAtLoad</key>
    <false/>
</dict>
</plist>
"#
    )
}

fn plist_path() -> io::Result<PathBuf> {
    dirs::home_dir()
        .map(|h| {
            h.join("Library/LaunchAgents")
                .join(format!("{LABEL}.plist"))
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "홈 폴더를 찾지 못했습니다."))
}

fn domain() -> io::Result<String> {
    let out = Command::new("id").arg("-u").output()?;
    let uid = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || uid.is_empty() {
        return Err(io::Error::other("사용자 ID를 확인하지 못했습니다."));
    }
    Ok(format!("gui/{uid}"))
}

fn is_loaded(domain: &str) -> bool {
    Command::new("launchctl")
        .args(["print", &format!("{domain}/{LABEL}")])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn bootout_if_loaded(domain: &str) -> io::Result<()> {
    if !is_loaded(domain) {
        return Ok(());
    }
    let out = Command::new("launchctl")
        .args(["bootout", &format!("{domain}/{LABEL}")])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(io::Error::other("launchctl bootout에 실패했습니다."))
    }
}

/// plist를 쓰고 launchd에 등록한다. 이미 등록되어 있으면 내리고 다시 올린다.
pub fn install(paths: &Paths) -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?.canonicalize()?;
    let gh = gh_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "gh를 찾지 못했습니다. GitHub CLI를 먼저 설치해 주세요.",
        )
    })?;
    let logs = paths.home.join("logs");
    std::fs::create_dir_all(&logs)?;
    let xml = plist_xml(&exe, &path_env(&gh), &logs.join("sync.log"));

    let plist = plist_path()?;
    if let Some(dir) = plist.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let domain = domain()?;
    bootout_if_loaded(&domain)?;
    std::fs::write(&plist, xml)?;
    let out = Command::new("launchctl")
        .args(["bootstrap", &domain])
        .arg(&plist)
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other(format!(
            "launchctl bootstrap에 실패했습니다: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(plist)
}

/// launchd에서 내리고 plist 파일을 지운다.
pub fn uninstall() -> io::Result<()> {
    bootout_if_loaded(&domain()?)?;
    match std::fs::remove_file(plist_path()?) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

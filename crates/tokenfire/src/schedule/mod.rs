//! 하루 네 번 자동 동기화를 운영체제의 예약 기능에 등록한다.
//!
//! macOS는 launchd, Linux는 systemd 사용자 타이머(없으면 cron), Windows는 작업 스케줄러를 쓴다.
//! 예약 파일 본문을 만드는 함수는 모든 운영체제에서 컴파일해 어디서나 테스트한다.

use std::path::{Path, PathBuf};
use std::{fs, io};

use chrono::{DateTime, Local, TimeZone};

use crate::i18n::{self, Lang};
use crate::paths::Paths;

#[cfg(target_os = "macos")]
mod launchd;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
use launchd as backend;
#[cfg(target_os = "linux")]
use linux as backend;
#[cfg(windows)]
use windows as backend;

pub const LABEL: &str = "local.tokenfire.sync";
/// systemd 단위와 Windows 작업의 이름이다.
pub const JOB_NAME: &str = "tokenfire-sync";
pub const HOURS: [u32; 4] = [6, 12, 18, 22];
/// crontab에서 tokenfire가 관리하는 줄을 찾는 표시다.
pub const CRON_MARKER: &str = "# tokenfire-sync";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed,
    AlreadyCurrent,
    Updated,
}

impl InstallOutcome {
    pub fn message(self) -> &'static str {
        self.message_with_lang(Lang::Ko)
    }

    pub fn message_with_lang(self, lang: Lang) -> &'static str {
        match self {
            Self::Installed => i18n::schedule_installed(lang),
            Self::AlreadyCurrent => i18n::schedule_already_current(lang),
            Self::Updated => i18n::schedule_updated(lang),
        }
    }
}

pub enum ScheduleStatus {
    Off,
    Current,
    NeedsUpdate,
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// `gh`가 있는 디렉터리를 앞에 둔 PATH 값이다(macOS launchd용).
pub fn path_env(gh: &Path) -> String {
    format!("{}:/usr/bin:/bin", parent_dir(gh))
}

/// `gh`가 있는 디렉터리를 앞에 둔 PATH 값이다(Linux systemd·cron용).
pub fn linux_path_env(gh: &Path) -> String {
    format!("{}:/usr/local/bin:/usr/bin:/bin", parent_dir(gh))
}

fn parent_dir(path: &Path) -> String {
    path.parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn calendar_xml() -> String {
    use std::fmt::Write;

    let mut xml = String::from("    <key>StartCalendarInterval</key>\n    <array>\n");
    for hour in HOURS {
        writeln!(
            xml,
            "        <dict>
            <key>Hour</key>
            <integer>{hour}</integer>
            <key>Minute</key>
            <integer>0</integer>
        </dict>"
        )
        .unwrap();
    }
    xml.push_str("    </array>");
    xml
}

/// 주어진 시각보다 엄격히 뒤에 오는 첫 로컬 예약 시각이다.
pub fn next_run(now: DateTime<Local>) -> DateTime<Local> {
    let mut date = now.date_naive();
    loop {
        let next = HOURS
            .into_iter()
            .filter_map(|hour| {
                let time = Local.from_local_datetime(&date.and_hms_opt(hour, 0, 0).unwrap());
                time.earliest()
                    .filter(|time| *time > now)
                    .or_else(|| time.latest().filter(|time| *time > now))
            })
            .min();
        if let Some(next) = next {
            return next;
        }
        date = date
            .succ_opt()
            .unwrap_or_else(|| panic!("{}", i18n::next_date_failed(Lang::Ko)));
    }
}

/// 패키지 관리자의 버전별 경로를 업그레이드해도 바뀌지 않는 경로로 바꾼다.
///
/// - Homebrew(macOS·Linux): `<prefix>/Cellar/tokenfire/<버전>/bin/tokenfire` → `<prefix>/opt/tokenfire/bin/tokenfire`
/// - Scoop(Windows): `<root>/apps/tokenfire/<버전>/tokenfire.exe` → `<root>/apps/tokenfire/current/tokenfire.exe`
fn launch_path(real: &Path) -> PathBuf {
    if real.is_absolute() && real.ends_with("bin/tokenfire") {
        let prefix = real
            .ancestors()
            .nth(3)
            .filter(|rack| rack.ends_with("Cellar/tokenfire"))
            .and_then(|rack| rack.ancestors().nth(2));
        if let Some(prefix) = prefix {
            return prefix.join("opt/tokenfire/bin/tokenfire");
        }
    }
    if real.is_absolute() && real.file_name().is_some_and(|name| name == "tokenfire.exe") {
        let app = real
            .ancestors()
            .nth(2)
            .filter(|app| app.ends_with("apps/tokenfire"));
        if let Some(app) = app {
            return app.join("current").join("tokenfire.exe");
        }
    }
    real.to_path_buf()
}

/// launchd 에이전트 plist 본문이다. 경로는 모두 절대 경로여야 한다.
pub fn plist_xml(exe: &Path, path_env: &str, log: &Path) -> String {
    let exe = xml_escape(&launch_path(exe).to_string_lossy());
    let log = xml_escape(&log.to_string_lossy());
    let path_env = xml_escape(path_env);
    let calendar = calendar_xml();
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
{calendar}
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

/// systemd 단위 파일 안에서 쓸 수 있게 값을 큰따옴표로 감싼다.
fn systemd_quote(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%");
    format!("\"{escaped}\"")
}

/// systemd 사용자 서비스(`tokenfire-sync.service`) 본문이다.
pub fn systemd_service(exe: &Path, path_env: &str, log: &Path) -> String {
    let exe = systemd_quote(&launch_path(exe).to_string_lossy());
    let path_env = systemd_quote(&format!("PATH={path_env}"));
    let log = log.to_string_lossy();
    format!(
        "[Unit]
Description=tokenfire badge sync

[Service]
Type=oneshot
ExecStart={exe} sync --non-interactive
Environment={path_env}
StandardOutput=append:{log}
StandardError=append:{log}
"
    )
}

/// systemd 사용자 타이머(`tokenfire-sync.timer`) 본문이다.
pub fn systemd_timer() -> String {
    let hours = HOURS.map(|hour| format!("{hour:02}")).join(",");
    format!(
        "[Unit]
Description=tokenfire badge sync four times a day

[Timer]
OnCalendar=*-*-* {hours}:00:00
Persistent=true

[Install]
WantedBy=timers.target
"
    )
}

/// 셸에서 안전하게 쓸 수 있게 작은따옴표로 감싼다.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// systemd를 쓸 수 없을 때 crontab에 넣는 한 줄이다.
pub fn cron_line(exe: &Path, path_env: &str, log: &Path) -> String {
    let hours = HOURS.map(|hour| hour.to_string()).join(",");
    let exe = shell_quote(&launch_path(exe).to_string_lossy());
    let path_env = shell_quote(path_env);
    let log = shell_quote(&log.to_string_lossy());
    format!(
        "0 {hours} * * * PATH={path_env} {exe} sync --non-interactive >> {log} 2>&1 {CRON_MARKER}"
    )
}

/// crontab 본문에서 tokenfire 줄을 `line`으로 바꾸거나(없으면 덧붙이고) `None`이면 지운다.
pub fn crontab_with(current: &str, line: Option<&str>) -> String {
    let mut lines: Vec<&str> = current
        .lines()
        .filter(|existing| !existing.trim_end().ends_with(CRON_MARKER))
        .collect();
    if let Some(line) = line {
        lines.push(line);
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// crontab 본문에 들어 있는 tokenfire 줄이다.
pub fn cron_entry(current: &str) -> Option<&str> {
    current
        .lines()
        .find(|line| line.trim_end().ends_with(CRON_MARKER))
}

/// Windows 작업 스케줄러 작업 XML이다. `cmd /c`로 실행해 로그 파일에 이어 쓴다.
pub fn task_xml(exe: &Path, log: &Path) -> String {
    use std::fmt::Write;

    let mut triggers = String::new();
    for hour in HOURS {
        write!(
            triggers,
            "
    <CalendarTrigger>
      <StartBoundary>2026-01-01T{hour:02}:00:00</StartBoundary>
      <Enabled>true</Enabled>
      <ScheduleByDay>
        <DaysInterval>1</DaysInterval>
      </ScheduleByDay>
    </CalendarTrigger>"
        )
        .unwrap();
    }
    let exe = launch_path(exe).to_string_lossy().into_owned();
    let log = log.to_string_lossy().into_owned();
    let arguments = xml_escape(&format!(
        "/d /c \"\"{exe}\" sync --non-interactive >> \"{log}\" 2>&1\""
    ));
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>tokenfire badge sync four times a day</Description>
  </RegistrationInfo>
  <Triggers>{triggers}
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <ExecutionTimeLimit>PT30M</ExecutionTimeLimit>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>cmd.exe</Command>
      <Arguments>{arguments}</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    )
}

fn decide(existing: Option<&str>, expected: &str, loaded: bool) -> InstallOutcome {
    match existing {
        None => InstallOutcome::Installed,
        Some(text) if text == expected && loaded => InstallOutcome::AlreadyCurrent,
        Some(_) => InstallOutcome::Updated,
    }
}

#[allow(dead_code)]
fn read_optional(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[allow(dead_code)]
fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = fs::write(&temp, contents).and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[allow(dead_code)]
fn remove_optional(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// 지금 실행 중인 tokenfire의 경로다.
///
/// macOS·Linux는 Homebrew의 `bin` 링크를 Cellar 경로로 풀어야 `launch_path`가 `opt` 링크로 바꿀 수 있다.
/// Windows는 `canonicalize`가 `\\?\` 접두사를 붙이므로 그대로 쓴다.
#[allow(dead_code)]
fn current_exe() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    if cfg!(windows) {
        return Ok(exe);
    }
    Ok(exe.canonicalize().unwrap_or(exe))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod backend {
    use super::*;

    fn unsupported(lang: Lang) -> io::Error {
        io::Error::new(io::ErrorKind::Unsupported, i18n::schedule_unsupported(lang))
    }

    pub fn install(_: &Paths, lang: Lang) -> io::Result<(PathBuf, InstallOutcome)> {
        Err(unsupported(lang))
    }

    pub fn refresh(_: &Paths, _: Lang) -> io::Result<bool> {
        Ok(false)
    }

    pub fn status(_: Lang) -> io::Result<ScheduleStatus> {
        Ok(ScheduleStatus::Off)
    }

    pub fn uninstall(lang: Lang) -> io::Result<()> {
        Err(unsupported(lang))
    }
}

/// 새로 등록하거나, 설정이 다르거나 내려가 있으면 다시 등록한다.
pub fn install(paths: &Paths) -> io::Result<(PathBuf, InstallOutcome)> {
    install_with_lang(paths, Lang::Ko)
}

pub fn install_with_lang(paths: &Paths, lang: Lang) -> io::Result<(PathBuf, InstallOutcome)> {
    backend::install(paths, lang)
}

/// 이미 등록된 예약의 내용이 바뀌었을 때만 다시 등록한다.
pub fn refresh_if_installed(paths: &Paths) -> io::Result<bool> {
    refresh_with_lang(paths, Lang::Ko)
}

pub fn refresh_with_lang(paths: &Paths, lang: Lang) -> io::Result<bool> {
    backend::refresh(paths, lang)
}

/// 설치 시각과 실제 등록 여부를 읽는다.
pub fn status() -> io::Result<ScheduleStatus> {
    status_with_lang(Lang::Ko)
}

pub fn status_with_lang(lang: Lang) -> io::Result<ScheduleStatus> {
    backend::status(lang)
}

/// 예약을 해제하고 예약 파일을 지운다.
pub fn uninstall() -> io::Result<()> {
    uninstall_with_lang(Lang::Ko)
}

pub fn uninstall_with_lang(lang: Lang) -> io::Result<()> {
    backend::uninstall(lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Homebrew 경로는 Unix 절대 경로라 Windows에서는 절대 경로로 보지 않는다.
    #[cfg(unix)]
    #[test]
    fn launch_path_homebrew_cellar() {
        for prefix in ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"] {
            let prefix = Path::new(prefix);
            let real = prefix.join("Cellar/tokenfire/1.2.0/bin/tokenfire");
            assert_eq!(
                launch_path(&real),
                prefix.join("opt/tokenfire/bin/tokenfire")
            );
        }
    }

    #[test]
    fn launch_path_scoop_current() {
        let root = if cfg!(windows) {
            Path::new(r"C:\Users\Kim Lee\scoop")
        } else {
            Path::new("/c/Users/Kim Lee/scoop")
        };
        let real = root.join("apps/tokenfire/1.3.0/tokenfire.exe");
        assert_eq!(
            launch_path(&real),
            root.join("apps/tokenfire/current/tokenfire.exe")
        );
        let other = root.join("apps/other/1.3.0/tokenfire.exe");
        assert_eq!(launch_path(&other), other);
    }

    #[test]
    fn launch_path_other() {
        for path in [
            "/Users/example/.cargo/bin/tokenfire",
            "/opt/homebrew/opt/tokenfire/bin/tokenfire",
            "/opt/homebrew/Cellar/other/1.2.0/bin/tokenfire",
            "/opt/homebrew/Cellar/tokenfire/1.2.0/libexec/bin/tokenfire",
            "Cellar/tokenfire/1.2.0/bin/tokenfire",
        ] {
            let path = Path::new(path);
            assert_eq!(launch_path(path), path);
        }
    }

    // Homebrew 경로는 Unix 절대 경로라 Windows에서는 절대 경로로 보지 않는다.
    #[cfg(unix)]
    #[test]
    fn plist_stays_current_across_cellar_upgrades() {
        let log = Path::new("/Users/example/.tokenfire/logs/sync.log");
        let plist = |exe| plist_xml(Path::new(exe), "/opt/homebrew/bin:/usr/bin:/bin", log);
        let installed = plist("/opt/homebrew/Cellar/tokenfire/1.2.0/bin/tokenfire");
        let upgraded = plist("/opt/homebrew/Cellar/tokenfire/1.2.1_1/bin/tokenfire");
        assert!(upgraded.contains("<string>/opt/homebrew/opt/tokenfire/bin/tokenfire</string>"));
        assert_eq!(
            decide(Some(&installed), &upgraded, true),
            InstallOutcome::AlreadyCurrent
        );
        let legacy = installed.replace(
            "/opt/homebrew/opt/tokenfire/bin/tokenfire",
            "/opt/homebrew/Cellar/tokenfire/1.1.0/bin/tokenfire",
        );
        assert_eq!(
            decide(Some(&legacy), &upgraded, true),
            InstallOutcome::Updated
        );
    }

    #[test]
    fn install_outcome_from_contents() {
        assert_eq!(decide(None, "new", false), InstallOutcome::Installed);
        assert_eq!(decide(None, "new", true), InstallOutcome::Installed);
        assert_eq!(
            decide(Some("new"), "new", true),
            InstallOutcome::AlreadyCurrent
        );
        assert_eq!(decide(Some("old"), "new", true), InstallOutcome::Updated);
        assert_eq!(decide(Some("old"), "new", false), InstallOutcome::Updated);
    }

    #[test]
    fn install_reloads_when_unloaded() {
        assert_eq!(decide(Some("new"), "new", false), InstallOutcome::Updated);
    }

    // Homebrew 경로는 Unix 절대 경로라 Windows에서는 절대 경로로 보지 않는다.
    #[cfg(unix)]
    #[test]
    fn systemd_service_uses_stable_homebrew_path_and_log() {
        let exe = Path::new("/home/linuxbrew/.linuxbrew/Cellar/tokenfire/1.3.0/bin/tokenfire");
        let gh = Path::new("/home/linuxbrew/.linuxbrew/bin/gh");
        let log = Path::new("/home/u/.tokenfire/logs/sync.log");
        let unit = systemd_service(exe, &linux_path_env(gh), log);
        assert!(unit.contains(
            "ExecStart=\"/home/linuxbrew/.linuxbrew/opt/tokenfire/bin/tokenfire\" sync --non-interactive"
        ));
        assert!(unit.contains(
            "Environment=\"PATH=/home/linuxbrew/.linuxbrew/bin:/usr/local/bin:/usr/bin:/bin\""
        ));
        assert!(unit.contains("StandardOutput=append:/home/u/.tokenfire/logs/sync.log"));
        assert!(unit.contains("StandardError=append:/home/u/.tokenfire/logs/sync.log"));
        assert!(unit.contains("Type=oneshot"));
    }

    #[test]
    fn systemd_quote_escapes_specials() {
        assert_eq!(systemd_quote(r#"a "b" \c 50%"#), r#""a \"b\" \\c 50%%""#);
    }

    #[test]
    fn systemd_timer_runs_four_times_and_catches_up() {
        let timer = systemd_timer();
        assert!(timer.contains("OnCalendar=*-*-* 06,12,18,22:00:00"));
        assert!(timer.contains("Persistent=true"));
        assert!(timer.contains("WantedBy=timers.target"));
    }

    #[test]
    fn cron_line_is_quoted_and_marked() {
        let line = cron_line(
            Path::new("/home/u/it's/tokenfire"),
            "/usr/bin:/bin",
            Path::new("/home/u/.tokenfire/logs/sync.log"),
        );
        assert_eq!(
            line,
            r#"0 6,12,18,22 * * * PATH='/usr/bin:/bin' '/home/u/it'\''s/tokenfire' sync --non-interactive >> '/home/u/.tokenfire/logs/sync.log' 2>&1 # tokenfire-sync"#
        );
        assert_eq!(
            cron_entry(&format!("MAILTO=x\n{line}\n")),
            Some(line.as_str())
        );
    }

    #[test]
    fn crontab_keeps_other_lines() {
        let current = "MAILTO=me\n0 1 * * * backup\n0 6 * * * old # tokenfire-sync\n";
        assert_eq!(
            crontab_with(current, Some("new # tokenfire-sync")),
            "MAILTO=me\n0 1 * * * backup\nnew # tokenfire-sync\n"
        );
        assert_eq!(crontab_with(current, None), "MAILTO=me\n0 1 * * * backup\n");
        assert_eq!(crontab_with("", None), "");
        assert_eq!(cron_entry("0 1 * * * backup\n"), None);
    }

    #[test]
    fn task_xml_has_four_triggers_and_quoted_command() {
        let xml = task_xml(
            Path::new(r"C:\Users\Kim Lee\scoop\apps\tokenfire\current\tokenfire.exe"),
            Path::new(r"C:\Users\Kim Lee\.tokenfire\logs\sync.log"),
        );
        assert_eq!(xml.matches("<CalendarTrigger>").count(), 4);
        for hour in ["06", "12", "18", "22"] {
            assert!(xml.contains(&format!(
                "<StartBoundary>2026-01-01T{hour}:00:00</StartBoundary>"
            )));
        }
        assert!(xml.contains("<StartWhenAvailable>true</StartWhenAvailable>"));
        assert!(xml.contains("<Command>cmd.exe</Command>"));
        assert!(xml.contains(
            r#"<Arguments>/d /c ""C:\Users\Kim Lee\scoop\apps\tokenfire\current\tokenfire.exe" sync --non-interactive &gt;&gt; "C:\Users\Kim Lee\.tokenfire\logs\sync.log" 2&gt;&amp;1"</Arguments>"#
        ));
        let mut reader = quick_xml::Reader::from_str(&xml);
        loop {
            if reader.read_event().expect("올바른 XML이어야 한다") == quick_xml::events::Event::Eof
            {
                break;
            }
        }
    }
}

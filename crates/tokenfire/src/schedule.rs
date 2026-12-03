//! launchd에 하루 네 번 자동 동기화를 등록한다.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

use chrono::{DateTime, Local, TimeZone};

use crate::gist::gh_path;
use crate::i18n::{self, Lang};
use crate::paths::Paths;

pub const LABEL: &str = "local.tokenfire.sync";
pub const HOURS: [u32; 4] = [6, 12, 18, 22];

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

/// `gh`가 있는 디렉터리를 앞에 둔 PATH 값이다.
pub fn path_env(gh: &Path) -> String {
    let dir = gh
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("{dir}:/usr/bin:/bin")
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

fn plist_path(lang: Lang) -> io::Result<PathBuf> {
    dirs::home_dir()
        .map(|h| {
            h.join("Library/LaunchAgents")
                .join(format!("{LABEL}.plist"))
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, i18n::missing_home(lang)))
}

fn domain(lang: Lang) -> io::Result<String> {
    let out = Command::new("id").arg("-u").output()?;
    let uid = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || uid.is_empty() {
        return Err(io::Error::other(i18n::missing_user_id(lang)));
    }
    Ok(format!("gui/{uid}"))
}

fn is_loaded(domain: &str) -> io::Result<bool> {
    Ok(Command::new("launchctl")
        .args(["print", &format!("{domain}/{LABEL}")])
        .output()?
        .status
        .success())
}

fn bootout(domain: &str, lang: Lang) -> io::Result<()> {
    let out = Command::new("launchctl")
        .args(["bootout", &format!("{domain}/{LABEL}")])
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(i18n::bootout_failed(lang)))
    }
}

fn bootstrap(domain: &str, plist: &Path, lang: Lang) -> io::Result<()> {
    let out = Command::new("launchctl")
        .args(["bootstrap", domain])
        .arg(plist)
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other(i18n::bootstrap_failed(
            lang,
            String::from_utf8_lossy(&out.stderr).trim(),
        )));
    }
    Ok(())
}

fn expected_plist(logs: &Path, lang: Lang) -> io::Result<String> {
    let exe = std::env::current_exe()?.canonicalize()?;
    let gh = gh_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, i18n::schedule_gh_missing(lang)))?;
    Ok(plist_xml(&exe, &path_env(&gh), &logs.join("sync.log")))
}

fn read_plist(plist: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(plist) {
        Ok(contents) => Ok(Some(contents)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn decide(existing: Option<&str>, expected: &str, loaded: bool) -> InstallOutcome {
    match existing {
        None => InstallOutcome::Installed,
        Some(xml) if xml == expected && loaded => InstallOutcome::AlreadyCurrent,
        Some(_) => InstallOutcome::Updated,
    }
}

fn write_plist(plist: &Path, contents: &[u8]) -> io::Result<()> {
    let temp = plist.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = fs::write(&temp, contents).and_then(|()| fs::rename(&temp, plist));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn remove_plist(plist: &Path) -> io::Result<()> {
    match fs::remove_file(plist) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn reload(
    plist: &Path,
    logs: &Path,
    domain: &str,
    existing: Option<&[u8]>,
    expected: &str,
    loaded: bool,
    lang: Lang,
) -> io::Result<()> {
    fs::create_dir_all(logs)?;
    if let Some(dir) = plist.parent() {
        fs::create_dir_all(dir)?;
    }
    if loaded {
        bootout(domain, lang)?;
    }
    if let Err(error) = write_plist(plist, expected.as_bytes()) {
        if loaded && existing.is_some() {
            bootstrap(domain, plist, lang)?;
        }
        return Err(error);
    }
    if let Err(error) = bootstrap(domain, plist, lang) {
        let restored = match existing {
            Some(previous) => write_plist(plist, previous).and_then(|()| {
                if loaded {
                    bootstrap(domain, plist, lang)?;
                }
                Ok(())
            }),
            None => remove_plist(plist),
        };
        return match restored {
            Ok(()) => Err(error),
            Err(restore_error) => Err(io::Error::other(i18n::schedule_restore_failed(
                lang,
                error,
                restore_error,
            ))),
        };
    }
    Ok(())
}

/// 새로 등록하거나, 설정이 다르거나 내려가 있으면 다시 등록한다.
pub fn install(paths: &Paths) -> io::Result<(PathBuf, InstallOutcome)> {
    install_with_lang(paths, Lang::Ko)
}

pub fn install_with_lang(paths: &Paths, lang: Lang) -> io::Result<(PathBuf, InstallOutcome)> {
    let plist = plist_path(lang)?;
    let existing = read_plist(&plist)?;
    let logs = paths.home.join("logs");
    let expected = expected_plist(&logs, lang)?;
    let domain = domain(lang)?;
    let loaded = is_loaded(&domain)?;
    let contents = existing.as_deref().map(String::from_utf8_lossy);
    let outcome = decide(contents.as_deref(), &expected, loaded);
    if outcome != InstallOutcome::AlreadyCurrent {
        reload(
            &plist,
            &logs,
            &domain,
            existing.as_deref(),
            &expected,
            loaded,
            lang,
        )?;
    }
    Ok((plist, outcome))
}

/// 기존 plist의 내용이 바뀌었을 때만 다시 등록한다.
pub fn refresh_if_installed(paths: &Paths) -> io::Result<bool> {
    refresh_with_lang(paths, Lang::Ko)
}

pub fn refresh_with_lang(paths: &Paths, lang: Lang) -> io::Result<bool> {
    let plist = plist_path(lang)?;
    let Some(existing) = read_plist(&plist)? else {
        return Ok(false);
    };
    let logs = paths.home.join("logs");
    let expected = expected_plist(&logs, lang)?;
    if existing == expected.as_bytes() {
        return Ok(false);
    }
    let domain = domain(lang)?;
    let loaded = is_loaded(&domain)?;
    reload(
        &plist,
        &logs,
        &domain,
        Some(&existing),
        &expected,
        loaded,
        lang,
    )?;
    Ok(true)
}

/// 설치 시각과 실제 등록 여부를 읽는다.
pub fn status() -> io::Result<ScheduleStatus> {
    status_with_lang(Lang::Ko)
}

pub fn status_with_lang(lang: Lang) -> io::Result<ScheduleStatus> {
    let Some(existing) = read_plist(&plist_path(lang)?)? else {
        return Ok(ScheduleStatus::Off);
    };
    if !is_loaded(&domain(lang)?)? {
        return Ok(ScheduleStatus::Off);
    }
    if String::from_utf8_lossy(&existing).contains(&calendar_xml()) {
        Ok(ScheduleStatus::Current)
    } else {
        Ok(ScheduleStatus::NeedsUpdate)
    }
}

/// launchd에서 내리고 plist 파일을 지운다.
pub fn uninstall() -> io::Result<()> {
    uninstall_with_lang(Lang::Ko)
}

pub fn uninstall_with_lang(lang: Lang) -> io::Result<()> {
    let domain = domain(lang)?;
    if is_loaded(&domain)? {
        bootout(&domain, lang)?;
    }
    remove_plist(&plist_path(lang)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_path_homebrew_cellar() {
        for prefix in ["/opt/homebrew", "/usr/local"] {
            let prefix = Path::new(prefix);
            let real = prefix.join("Cellar/tokenfire/1.2.0/bin/tokenfire");
            assert_eq!(
                launch_path(&real),
                prefix.join("opt/tokenfire/bin/tokenfire")
            );
        }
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
}

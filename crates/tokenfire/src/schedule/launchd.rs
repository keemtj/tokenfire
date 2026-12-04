//! macOS: launchd 사용자 에이전트로 등록한다.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

use super::{
    calendar_xml, current_exe, decide, path_env, plist_xml, read_optional, remove_optional,
    write_atomic, InstallOutcome, ScheduleStatus, LABEL,
};
use crate::gist::gh_path;
use crate::i18n::{self, Lang};
use crate::paths::Paths;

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
    let exe = current_exe()?;
    let gh = gh_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, i18n::schedule_gh_missing(lang)))?;
    Ok(plist_xml(&exe, &path_env(&gh), &logs.join("sync.log")))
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
    if loaded {
        bootout(domain, lang)?;
    }
    if let Err(error) = write_atomic(plist, expected.as_bytes()) {
        if loaded && existing.is_some() {
            bootstrap(domain, plist, lang)?;
        }
        return Err(error);
    }
    if let Err(error) = bootstrap(domain, plist, lang) {
        let restored = match existing {
            Some(previous) => write_atomic(plist, previous).and_then(|()| {
                if loaded {
                    bootstrap(domain, plist, lang)?;
                }
                Ok(())
            }),
            None => remove_optional(plist),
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

pub fn install(paths: &Paths, lang: Lang) -> io::Result<(PathBuf, InstallOutcome)> {
    let plist = plist_path(lang)?;
    let existing = read_optional(&plist)?;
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

pub fn refresh(paths: &Paths, lang: Lang) -> io::Result<bool> {
    let plist = plist_path(lang)?;
    let Some(existing) = read_optional(&plist)? else {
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

pub fn status(lang: Lang) -> io::Result<ScheduleStatus> {
    let Some(existing) = read_optional(&plist_path(lang)?)? else {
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

pub fn uninstall(lang: Lang) -> io::Result<()> {
    let domain = domain(lang)?;
    if is_loaded(&domain)? {
        bootout(&domain, lang)?;
    }
    remove_optional(&plist_path(lang)?)
}

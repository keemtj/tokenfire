//! Linux: systemd 사용자 타이머로 등록하고, 쓸 수 없으면 crontab 한 줄로 대신한다.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{
    cron_entry, cron_line, crontab_with, current_exe, decide, linux_path_env, read_optional,
    remove_optional, systemd_service, systemd_timer, write_atomic, InstallOutcome, ScheduleStatus,
    JOB_NAME,
};
use crate::gist::gh_path;
use crate::i18n::{self, Lang};
use crate::paths::Paths;

struct Units {
    service: PathBuf,
    timer: PathBuf,
}

fn units(lang: Lang) -> io::Result<Units> {
    let dir = dirs::config_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, i18n::missing_home(lang)))?
        .join("systemd/user");
    Ok(Units {
        service: dir.join(format!("{JOB_NAME}.service")),
        timer: dir.join(format!("{JOB_NAME}.timer")),
    })
}

fn timer_name() -> String {
    format!("{JOB_NAME}.timer")
}

fn command_error(command: &str, detail: impl std::fmt::Display, lang: Lang) -> io::Error {
    io::Error::other(i18n::schedule_command_failed(lang, command, detail))
}

/// 사용자 systemd에 연결할 수 있는지 본다(systemd가 꺼진 WSL이면 실패한다).
fn systemd_available() -> bool {
    Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn systemctl(args: &[&str], lang: Lang) -> io::Result<()> {
    let out = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(command_error(
            &format!("systemctl --user {}", args.join(" ")),
            String::from_utf8_lossy(&out.stderr).trim(),
            lang,
        ))
    }
}

fn timer_enabled() -> bool {
    Command::new("systemctl")
        .args(["--user", "is-enabled", "--quiet", &timer_name()])
        .status()
        .is_ok_and(|status| status.success())
}

/// crontab 본문이다. crontab이 아직 없으면 빈 문자열, `crontab` 명령이 없으면 `None`이다.
fn read_crontab() -> Option<String> {
    let out = Command::new("crontab").arg("-l").output().ok()?;
    Some(if out.status.success() {
        String::from_utf8_lossy(&out.stdout).into_owned()
    } else {
        String::new()
    })
}

fn write_crontab(contents: &str, lang: Lang) -> io::Result<()> {
    let mut child = Command::new("crontab")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .expect("stdin은 파이프로 열었다")
        .write_all(contents.as_bytes())?;
    let out = child.wait_with_output()?;
    if out.status.success() {
        Ok(())
    } else {
        Err(command_error(
            "crontab",
            String::from_utf8_lossy(&out.stderr).trim(),
            lang,
        ))
    }
}

/// 이미 들어 있는 tokenfire cron 줄을 지운다(systemd로 옮겼거나 해제할 때).
fn remove_cron_entry(lang: Lang) -> io::Result<()> {
    match read_crontab() {
        Some(current) if cron_entry(&current).is_some() => {
            write_crontab(&crontab_with(&current, None), lang)
        }
        _ => Ok(()),
    }
}

struct Expected {
    service: String,
    timer: String,
    cron: String,
}

fn expected(paths: &Paths, lang: Lang) -> io::Result<Expected> {
    let exe = current_exe()?;
    let gh = gh_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, i18n::schedule_gh_missing(lang)))?;
    let logs = paths.home.join("logs");
    std::fs::create_dir_all(&logs)?;
    let log = logs.join("sync.log");
    let path_env = linux_path_env(&gh);
    Ok(Expected {
        service: systemd_service(&exe, &path_env, &log),
        timer: systemd_timer(),
        cron: cron_line(&exe, &path_env, &log),
    })
}

fn restore(path: &Path, previous: Option<&[u8]>) -> io::Result<()> {
    match previous {
        Some(contents) => write_atomic(path, contents),
        None => remove_optional(path),
    }
}

/// 단위 파일을 쓰고 타이머를 켠다. 실패하면 이전 파일로 되돌린다.
fn apply_systemd(
    units: &Units,
    expected: &Expected,
    previous: (Option<Vec<u8>>, Option<Vec<u8>>),
    lang: Lang,
) -> io::Result<()> {
    let result = write_atomic(&units.service, expected.service.as_bytes())
        .and_then(|()| write_atomic(&units.timer, expected.timer.as_bytes()))
        .and_then(|()| systemctl(&["daemon-reload"], lang))
        .and_then(|()| systemctl(&["enable", "--now", &timer_name()], lang))
        // 이미 켜져 있던 타이머도 바뀐 시각을 바로 반영하게 다시 시작한다.
        .and_then(|()| systemctl(&["restart", &timer_name()], lang));
    if let Err(error) = result {
        let restored = restore(&units.service, previous.0.as_deref())
            .and_then(|()| restore(&units.timer, previous.1.as_deref()))
            .and_then(|()| systemctl(&["daemon-reload"], lang));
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

fn joined(service: Option<&[u8]>, timer: Option<&[u8]>) -> Option<String> {
    Some(format!(
        "{}{}",
        String::from_utf8_lossy(service?),
        String::from_utf8_lossy(timer?)
    ))
}

pub fn install(paths: &Paths, lang: Lang) -> io::Result<(PathBuf, InstallOutcome)> {
    let expected = expected(paths, lang)?;
    if systemd_available() {
        let units = units(lang)?;
        let service = read_optional(&units.service)?;
        let timer = read_optional(&units.timer)?;
        let current = joined(service.as_deref(), timer.as_deref());
        let wanted = format!("{}{}", expected.service, expected.timer);
        let outcome = decide(current.as_deref(), &wanted, timer_enabled());
        if outcome != InstallOutcome::AlreadyCurrent {
            apply_systemd(&units, &expected, (service, timer), lang)?;
        }
        remove_cron_entry(lang)?;
        return Ok((units.timer, outcome));
    }
    let Some(current) = read_crontab() else {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            i18n::schedule_no_scheduler(lang),
        ));
    };
    let outcome = decide(cron_entry(&current), &expected.cron, true);
    if outcome != InstallOutcome::AlreadyCurrent {
        write_crontab(&crontab_with(&current, Some(&expected.cron)), lang)?;
    }
    Ok((PathBuf::from("crontab"), outcome))
}

pub fn refresh(paths: &Paths, lang: Lang) -> io::Result<bool> {
    let units = units(lang)?;
    let service = read_optional(&units.service)?;
    let timer = read_optional(&units.timer)?;
    if service.is_some() || timer.is_some() {
        if !systemd_available() {
            return Ok(false);
        }
        let expected = expected(paths, lang)?;
        let current = joined(service.as_deref(), timer.as_deref());
        if current.as_deref() == Some(&format!("{}{}", expected.service, expected.timer)) {
            return Ok(false);
        }
        apply_systemd(&units, &expected, (service, timer), lang)?;
        return Ok(true);
    }
    let Some(current) = read_crontab() else {
        return Ok(false);
    };
    let Some(entry) = cron_entry(&current) else {
        return Ok(false);
    };
    let expected = expected(paths, lang)?;
    if entry == expected.cron {
        return Ok(false);
    }
    write_crontab(&crontab_with(&current, Some(&expected.cron)), lang)?;
    Ok(true)
}

pub fn status(lang: Lang) -> io::Result<ScheduleStatus> {
    let units = units(lang)?;
    if let Some(timer) = read_optional(&units.timer)? {
        if !units.service.exists() || !systemd_available() || !timer_enabled() {
            return Ok(ScheduleStatus::Off);
        }
        return Ok(if timer == systemd_timer().as_bytes() {
            ScheduleStatus::Current
        } else {
            ScheduleStatus::NeedsUpdate
        });
    }
    let Some(current) = read_crontab() else {
        return Ok(ScheduleStatus::Off);
    };
    Ok(match cron_entry(&current) {
        None => ScheduleStatus::Off,
        Some(entry) if entry.starts_with(&cron_schedule()) => ScheduleStatus::Current,
        Some(_) => ScheduleStatus::NeedsUpdate,
    })
}

/// cron 줄 앞부분(분·시 필드)이다. 실행 시각이 바뀌었는지 볼 때 쓴다.
fn cron_schedule() -> String {
    let line = cron_line(Path::new("/x"), "", Path::new("/x"));
    line.split(" PATH=").next().unwrap_or_default().to_string()
}

pub fn uninstall(lang: Lang) -> io::Result<()> {
    let units = units(lang)?;
    if units.timer.exists() || units.service.exists() {
        if systemd_available() {
            // 이미 꺼져 있으면 실패하므로 결과는 무시하고 파일을 지운다.
            let _ = systemctl(&["disable", "--now", &timer_name()], lang);
        }
        remove_optional(&units.timer)?;
        remove_optional(&units.service)?;
        if systemd_available() {
            systemctl(&["daemon-reload"], lang)?;
        }
    }
    remove_cron_entry(lang)
}

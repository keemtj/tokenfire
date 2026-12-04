//! Windows: 작업 스케줄러(`schtasks`)에 등록한다.
//!
//! 등록에 쓴 XML을 `~/.tokenfire/schedule/`에 남겨 두고, 다음에 같은 내용이면 다시 등록하지 않는다.

use std::io;
use std::path::PathBuf;
use std::process::Command;

use super::{
    current_exe, decide, read_optional, remove_optional, task_xml, write_atomic, InstallOutcome,
    ScheduleStatus, HOURS, JOB_NAME,
};
use crate::i18n::{self, Lang};
use crate::paths::Paths;

fn xml_path(paths: &Paths) -> PathBuf {
    paths.home.join("schedule").join(format!("{JOB_NAME}.xml"))
}

/// 작업 스케줄러가 읽는 UTF-16LE(BOM 포함) 바이트로 바꾼다.
fn utf16(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.replace('\n', "\r\n").encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

fn from_utf16(bytes: &[u8]) -> String {
    let body = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(bytes);
    let units: Vec<u16> = body
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    String::from_utf16_lossy(&units)
}

fn schtasks(args: &[&str], lang: Lang) -> io::Result<()> {
    let out = Command::new("schtasks").args(args).output()?;
    if out.status.success() {
        Ok(())
    } else {
        let detail = String::from_utf8_lossy(&out.stderr);
        Err(io::Error::other(i18n::schedule_command_failed(
            lang,
            "schtasks",
            detail.trim(),
        )))
    }
}

fn is_registered() -> io::Result<bool> {
    Ok(Command::new("schtasks")
        .args(["/Query", "/TN", JOB_NAME])
        .output()?
        .status
        .success())
}

fn expected(paths: &Paths) -> io::Result<Vec<u8>> {
    let exe = current_exe()?;
    let logs = paths.home.join("logs");
    std::fs::create_dir_all(&logs)?;
    Ok(utf16(&task_xml(&exe, &logs.join("sync.log"))))
}

fn register(paths: &Paths, contents: &[u8], previous: Option<&[u8]>, lang: Lang) -> io::Result<()> {
    let file = xml_path(paths);
    write_atomic(&file, contents)?;
    let file_arg = file.to_string_lossy().into_owned();
    if let Err(error) = schtasks(&["/Create", "/TN", JOB_NAME, "/XML", &file_arg, "/F"], lang) {
        let restored = match previous {
            Some(previous) => write_atomic(&file, previous),
            None => remove_optional(&file),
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
    let file = xml_path(paths);
    let existing = read_optional(&file)?;
    let expected = expected(paths)?;
    let current = existing.as_deref().map(from_utf16);
    let outcome = decide(current.as_deref(), &from_utf16(&expected), is_registered()?);
    if outcome != InstallOutcome::AlreadyCurrent {
        register(paths, &expected, existing.as_deref(), lang)?;
    }
    Ok((file, outcome))
}

pub fn refresh(paths: &Paths, lang: Lang) -> io::Result<bool> {
    let file = xml_path(paths);
    let Some(existing) = read_optional(&file)? else {
        return Ok(false);
    };
    let expected = expected(paths)?;
    if existing == expected {
        return Ok(false);
    }
    register(paths, &expected, Some(&existing), lang)?;
    Ok(true)
}

pub fn status(_lang: Lang) -> io::Result<ScheduleStatus> {
    let Some(existing) = read_optional(&xml_path(&Paths::from_env()))? else {
        return Ok(ScheduleStatus::Off);
    };
    if !is_registered()? {
        return Ok(ScheduleStatus::Off);
    }
    let text = from_utf16(&existing);
    let current = HOURS.iter().all(|hour| {
        text.contains(&format!(
            "<StartBoundary>2026-01-01T{hour:02}:00:00</StartBoundary>"
        ))
    }) && text.matches("<CalendarTrigger>").count() == HOURS.len();
    Ok(if current {
        ScheduleStatus::Current
    } else {
        ScheduleStatus::NeedsUpdate
    })
}

pub fn uninstall(lang: Lang) -> io::Result<()> {
    if is_registered()? {
        schtasks(&["/Delete", "/TN", JOB_NAME, "/F"], lang)?;
    }
    remove_optional(&xml_path(&Paths::from_env()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_round_trip_with_bom_and_crlf() {
        let bytes = utf16("<a>\n홍길동</a>\n");
        assert_eq!(&bytes[..2], &[0xFF, 0xFE]);
        assert_eq!(from_utf16(&bytes), "<a>\r\n홍길동</a>\r\n");
    }
}

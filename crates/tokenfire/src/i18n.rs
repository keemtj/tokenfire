//! 터미널 언어 판별과 사용자 문구다.

use std::fmt::{Display, Write};

use tokenfire_core::stats::{CompareReport, StatsError};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    Ko,
    #[default]
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::Ko => "ko",
            Self::En => "en",
        }
    }

    pub fn from_locale(value: &str) -> Option<Self> {
        let value = value.trim();
        let language = value.split(['.', '@']).next().unwrap_or_default();
        if language.is_empty()
            || language.eq_ignore_ascii_case("C")
            || language.eq_ignore_ascii_case("POSIX")
        {
            return None;
        }
        Some(if language.to_ascii_lowercase().starts_with("ko") {
            Self::Ko
        } else {
            Self::En
        })
    }

    pub fn system() -> Self {
        detect_lang(|key| std::env::var(key).ok(), apple_languages)
    }
}

pub fn detect_lang(
    env: impl Fn(&str) -> Option<String>,
    apple_languages: impl FnOnce() -> Option<String>,
) -> Lang {
    ["TOKENFIRE_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|key| env(key).as_deref().and_then(Lang::from_locale))
        .or_else(|| {
            let languages = apple_languages()?;
            let first = languages
                .trim()
                .trim_start_matches('(')
                .split([',', ')', '\n']);
            let mut languages = first.map(|entry| entry.trim().trim_matches('"'));
            Lang::from_locale(languages.find(|entry| !entry.is_empty())?)
        })
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn apple_languages() -> Option<String> {
    let output = std::process::Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(not(target_os = "macos"))]
fn apple_languages() -> Option<String> {
    None
}

// 문구와 양쪽 언어의 테스트 예시를 같은 선언에 둔다.
macro_rules! messages {
    ($( $name:ident $(($($arg:ident: $ty:ty = $sample:expr),+))? : $ko:literal, $en:literal; )+) => {
        $(messages!(@define $name $(($($arg: $ty),+))? : $ko, $en);)+

        #[cfg(test)]
        #[test]
        fn messages_cover_both_langs() {
            for lang in [Lang::Ko, Lang::En] {
                $(assert!(!$name(lang $(, $($sample),+)?) .is_empty(), "{}", stringify!($name));)+
            }
        }
    };
    (@define $name:ident : $ko:literal, $en:literal) => {
        pub fn $name(lang: Lang) -> &'static str {
            match lang {
                Lang::Ko => $ko,
                Lang::En => $en,
            }
        }
    };
    (@define $name:ident($($arg:ident: $ty:ty),+) : $ko:literal, $en:literal) => {
        pub fn $name(lang: Lang, $($arg: $ty),+) -> String {
            match lang {
                Lang::Ko => format!($ko, $($arg = $arg),+),
                Lang::En => format!($en, $($arg = $arg),+),
            }
        }
    };
}

messages! {
    about: "AI 코딩 토큰 사용량을 도트 불꽃으로 보여 주는 README 배지 생성기",
        "Generate a pixel-art README badge for your AI coding token usage.";
    sync_help: "로그를 모아 카드를 만들고 동기화한다", "Collect logs, render badges, and sync.";
    dry_run_help: "로컬에서 계산만 하고 gist는 건드리지 않는다", "Render locally without writing to gists.";
    out_help: "카드와 프로필을 저장할 폴더", "Directory for badges and the profile.";
    yes_help: "확인 질문 없이 공개 gist 생성을 허락한다", "Allow public gist creation without prompting.";
    non_interactive_help: "예약 실행용이다. 질문하지 않고 gist를 만들지 않는다", "Run on a schedule without prompts or gist creation.";
    status_help: "현재 상태를 보여 준다", "Show the current status.";
    snippet_help: "README 스니펫을 다시 출력한다", "Print the README snippet again.";
    theme_help: "출력할 배지 테마", "Badge theme to print.";
    dynamic_help: "다이나믹 배지 한 장을 출력한다", "Print a single dynamic badge.";
    mascot_help: "배지 마스코트를 바꾼다", "Change the badge mascot.";
    mascot_arg_help: "tochi 또는 burnie", "tochi or burnie";
    unknown_mascot(name: &str = "example"): "알 수 없는 마스코트: {name} (tochi 또는 burnie)",
        "Unknown mascot: {name} (choose tochi or burnie)";
    import_help: "Claude Code 통계 스냅샷을 다시 가져온다", "Reimport the Claude Code stats snapshot.";
    force_help: "기존 스냅샷을 덮어쓴다", "Overwrite the existing snapshot.";
    schedule_help: "하루 4번(06·12·18·22시) 자동 동기화를 켜거나 끈다", "Turn scheduled sync on or off (06:00, 12:00, 18:00, and 22:00).";
    schedule_on_help: "운영체제 예약 작업에 등록한다", "Register with the system scheduler.";
    schedule_off_help: "운영체제 예약 작업에서 해제한다", "Unregister from the system scheduler.";
    compare_help: "통계 스냅샷과 로그 합계를 나란히 비교한다", "Compare stats snapshot and log totals side by side.";

    error(detail: impl Display = "example"): "오류: {detail}", "Error: {detail}";
    warning(detail: impl Display = "example"): "경고: {detail}", "Warning: {detail}";
    io_error(detail: impl Display = "example"): "파일 입출력 오류: {detail}", "File I/O error: {detail}";
    json_error(detail: impl Display = "example"): "JSON 오류: {detail}", "JSON error: {detail}";
    sync_locked: "다른 동기화가 이미 실행 중입니다. 끝난 뒤에 다시 실행해 주세요.",
        "A sync is already in progress. Try again when it finishes.";
    mascot_changed(name: &str = "TOCHI"): "마스코트를 {name}로 바꿨습니다.", "Mascot changed to {name}.";
    force_required: "기존 스냅샷을 덮어쓰려면 --force를 함께 지정해 주세요.", "Use --force to overwrite the existing snapshot.";
    snapshot_imported: "통계 스냅샷을 다시 가져왔습니다.", "Stats snapshot reimported.";
    welcome_empty: "아직 동기화하지 않았습니다.", "No sync yet.";
    welcome_sync: "tokenfire sync  ·  사용량 동기화", "tokenfire sync  ·  Sync token usage";
    welcome_snippet: "tokenfire snippet  ·  README 스니펫 복사", "tokenfire snippet  ·  Copy the README snippet";
    welcome_help: "tokenfire --help  ·  명령 목록", "tokenfire --help  ·  List commands";
    device_label: "기기", "Device";
    last_sync_label: "마지막 동기화", "Last sync";
    next_sync_label: "다음 자동 동기화", "Next scheduled sync";
    public_gist_label: "공개 gist", "Public gist";
    mascot_label: "마스코트", "Mascot";
    snapshot_label: "통계 스냅샷", "Stats snapshot";
    none: "없음", "None";
    connected: "연결됨", "Connected";
    snapshot_date(date: impl Display = "2026-12-03"): "{date} 기준으로 가져옴", "Imported through {date}";
    device(label: &str = "example"): "기기: {label}", "Device: {label}";
    missing_ledger_status: "아직 동기화한 적이 없습니다. `tokenfire sync --dry-run`으로 먼저 확인해 보세요.",
        "No sync yet. Try `tokenfire sync --dry-run` first.";
    last_sync(stamp: impl Display = "2026-12-03 06:00"): "마지막 동기화: {stamp}", "Last sync: {stamp}";
    snapshot_as_of(date: impl Display = "2026-12-03"): "통계 스냅샷: {date} 기준으로 가져옴", "Stats snapshot: imported through {date}";
    no_snapshot: "통계 스냅샷: 없음", "Stats snapshot: none";
    public_gist_connected: "공개 gist: 연결됨", "Public gist: connected";
    public_gist_disconnected: "공개 gist: 연결 안 됨", "Public gist: disconnected";
    snippet_missing_gist: "연결된 공개 gist가 없습니다. 먼저 `tokenfire sync`로 gist를 만들어 주세요.",
        "No public gist is linked. Run `tokenfire sync` to create one.";
    snippet_missing_ledger: "동기화 기록이 없습니다. 먼저 `tokenfire sync`를 실행해 주세요.",
        "No sync history. Run `tokenfire sync` first.";
    no_linked_gist: "연결된 공개 gist가 없습니다.", "No public gist is linked.";
    link_gist_hint: "tokenfire sync를 실행해 gist를 만들어 주세요.", "Run tokenfire sync to create a gist.";
    snippet_title: "README 스니펫", "README snippet";
    snippet_copy_hint: "복사: tokenfire snippet | pbcopy", "Copy: tokenfire snippet | pbcopy";

    schedule_installed: "하루 4번(06·12·18·22시) 자동 동기화를 켰습니다.", "Scheduled sync enabled for 06:00, 12:00, 18:00, and 22:00.";
    schedule_already_current: "자동 동기화가 이미 켜져 있습니다.", "Scheduled sync is already enabled.";
    schedule_updated: "자동 동기화 시각을 06·12·18·22시로 바꿨습니다.", "Scheduled sync updated to 06:00, 12:00, 18:00, and 22:00.";
    schedule_disabled: "자동 동기화를 껐습니다.", "Scheduled sync disabled.";
    schedule_off: "자동 동기화: 꺼짐", "Scheduled sync: off";
    schedule_needs_update: "자동 동기화 시각을 갱신하려면 `tokenfire schedule on`을 실행해 주세요.",
        "Run `tokenfire schedule on` to update your sync schedule.";
    next_run(time: impl Display = "06:00"): "다음 실행: {time}", "Next run: {time}";
    schedule_next(time: impl Display = "06:00"): "자동 동기화 켜짐 · 다음 실행: {time}", "Scheduled sync enabled · Next run: {time}";
    next_date_failed: "다음 실행 날짜를 계산할 수 없습니다.", "Could not calculate the date of the next run.";
    missing_home: "홈 폴더를 찾지 못했습니다.", "Could not find the home directory.";
    missing_user_id: "사용자 ID를 확인하지 못했습니다.", "Could not determine the user ID.";
    bootout_failed: "launchctl bootout에 실패했습니다.", "launchctl bootout failed.";
    bootstrap_failed(detail: impl Display = "example"): "launchctl bootstrap에 실패했습니다: {detail}", "launchctl bootstrap failed: {detail}";
    schedule_unsupported: "이 운영체제에서는 자동 동기화를 지원하지 않습니다.", "Scheduled sync is not supported on this operating system.";
    schedule_no_scheduler: "systemd 사용자 타이머와 cron을 모두 쓸 수 없습니다. WSL이라면 /etc/wsl.conf에 [boot] 아래 systemd=true를 넣고 PowerShell에서 `wsl --shutdown`을 실행한 뒤 다시 시도해 주세요.",
        "Neither systemd user timers nor cron are available. On WSL, add systemd=true under [boot] in /etc/wsl.conf, run `wsl --shutdown` from PowerShell, then try again.";
    schedule_command_failed(command: impl Display = "systemctl", detail: impl Display = "example"): "{command} 실행에 실패했습니다: {detail}", "{command} failed: {detail}";
    schedule_gh_missing: "gh를 찾지 못했습니다. GitHub CLI를 먼저 설치해 주세요.", "Could not find gh. Install the GitHub CLI first.";
    schedule_restore_failed(original: impl Display = "example", restore: impl Display = "example"):
        "{original}\n이전 자동 동기화 설정을 복원하지 못했습니다. {restore}", "{original}\nCould not restore the previous sync schedule. {restore}";
    schedule_refresh_failed(detail: impl Display = "example"): "경고: 자동 동기화 시각을 갱신하지 못했습니다. {detail}",
        "Warning: Could not update the sync schedule. {detail}";

    gist_not_found: "gist를 찾을 수 없습니다.", "Gist not found.";
    gist_unauthorized: "GitHub 인증에 실패했습니다. `gh auth login`으로 gist 권한을 확인해 주세요.",
        "GitHub authentication failed. Run `gh auth login` and check gist permissions.";
    gist_network(detail: &str = "timeout"): "네트워크 오류: {detail}", "Network error: {detail}";
    gist_status(code: u16 = 429): "GitHub API가 상태 {code}를 돌려주었습니다.", "The GitHub API returned status {code}.";
    gist_missing_for_schedule: "gist가 없거나 삭제되었습니다. 예약 실행에서는 새로 만들지 않으므로, 터미널에서 `tokenfire sync`를 직접 실행해 주세요.",
        "A gist is missing or was deleted. Run `tokenfire sync` to create it. Scheduled runs cannot create gists.";
    missing_gh: "gh를 찾지 못했습니다. GitHub CLI를 설치하고 `gh auth login`을 실행해 주세요.",
        "Could not find gh. Install the GitHub CLI and run `gh auth login`.";
    command_timed_out: "명령이 제한 시간 안에 끝나지 않았습니다.", "The command timed out.";
    token_timed_out(seconds: u64 = 30): "`gh auth token`이 {seconds}초 안에 끝나지 않았습니다.", "`gh auth token` timed out after {seconds} seconds.";
    retry(seconds: u64 = 30, attempt: usize = 1, max: usize = 3, detail: &str = "timeout"):
        "네트워크 오류로 {seconds}초 뒤 다시 시도합니다 ({attempt}/{max}): {detail}",
        "Network error. Retrying in {seconds}s ({attempt}/{max}): {detail}";

    sync_scheduled: "예약 실행", "scheduled";
    sync_direct: "직접 실행", "manual";
    sync_started(stamp: impl Display = "2026-12-03 06:00:00 +09:00", mode: &str = "manual", dry: &str = ""):
        "[{stamp}] 동기화를 시작합니다 ({mode}{dry}).", "[{stamp}] Starting sync ({mode}{dry}).";
    sync_completed(stamp: impl Display = "2026-12-03 06:00:00 +09:00"):
        "[{stamp}] 동기화를 완료했습니다.", "[{stamp}] Sync completed.";
    sync_failed(stamp: impl Display = "2026-12-03 06:00:00 +09:00", detail: impl Display = "example"):
        "[{stamp}] 동기화에 실패했습니다: {detail}", "[{stamp}] Sync failed: {detail}";
    dynamic_notice: "다이나믹 배지 4장이 공개 gist에 추가로 올라갑니다.", "Four dynamic badges will be added to your public gist.";
    outputs_saved(path: impl Display = "out"): "카드와 프로필을 {path}에 저장했습니다.", "Saved badges and profile to {path}.";
    preview_label: "미리 보기", "Preview";
    preview_saved(path: impl Display = "out"): "저장 위치: {path}", "Saved to: {path}";
    badges_rendered: "카드를 그렸습니다.", "Rendered badges.";
    stats_read: "통계 파일을 읽었습니다.", "Read the stats file.";
    stats_badges_rendered: "카드와 프로필을 다시 그렸습니다.", "Rendered the badges and profile again.";
    consent_title: "gist 생성 안내", "Gist creation";
    consent(login: &str = "tokenfire"):
        "GitHub 계정 @{login}에 gist를 만듭니다.\n\
         1) 배지용 공개 gist: 배지 SVG 16장과 profile.json(마스코트, 레벨, 단계 이름, 누적 전체 토큰, 갱신 시각, 하늘)이 올라가며, 주소를 아는 누구나 볼 수 있습니다.\n\
         2) 기록 백업용 secret gist: 날짜별·모델별 토큰 수, 기기 ID, UTC 오프셋이 담긴 원장이 올라갑니다. 목록에는 보이지 않지만 주소를 아는 사람은 누구나 읽을 수 있습니다.\n\
         프롬프트, 응답, 파일 경로, 프로젝트 이름은 올라가지 않습니다.",
        "Create gists under GitHub account @{login}.\n\
         1) Public badge gist: 16 badge SVGs and profile.json with mascot, level, stage name, all-time token total, update time, and sky. Anyone with the URL can view it.\n\
         2) Secret backup gist: a ledger with token counts by date and model, device ID, and UTC offset. It is unlisted and anyone with the URL can view it.\n\
         Prompts, responses, file paths, and project names stay local.";
    create_gists_question: "gist를 만들까요?", "Create these gists?";
    creating_gists(login: &str = "tokenfire"): "GitHub 계정 @{login}에 공개 gist와 secret gist를 만듭니다.",
        "Creating public and secret gists under GitHub account @{login}.";
    declined_gists: "gist를 만들지 않았습니다. 로컬 파일만 갱신했습니다.", "Skipped gist creation. Updated local files only.";
    creating_secret_gist: "secret gist를 새로 만듭니다. 날짜별·모델별 토큰 수가 올라가며, 목록에는 보이지 않지만 주소를 아는 사람은 읽을 수 있습니다.",
        "Creating an unlisted backup gist with token counts by date and model. Anyone with the URL can view it.";
    gist_created: "gist를 만들었습니다.", "Gist created.";
    gist_updated: "gist를 갱신했습니다.", "Gist updated.";
    more_snippets: "다른 테마와 다이나믹 배지: tokenfire snippet --help", "More themes and dynamic badges: tokenfire snippet --help";
    sync_total(level: u8 = 5, stage: &str = "Hearthlight", total: &str = "34,567,890,123"):
        "Lv.{level} ({stage}), 누적 전체 토큰 {total}", "Lv.{level} ({stage}), {total} all-time tokens";
    logs_read(files: usize = 1, skipped: usize = 0): "읽은 로그 파일 {files}개, 건너뛴 줄 {skipped}줄", "Log files read: {files}. Lines skipped: {skipped}.";
    logs_read_step(files: usize = 1, skipped: usize = 0): "로그를 읽었습니다. · 파일 {files}개 · 건너뛴 줄 {skipped}줄", "Read logs · {files} files · {skipped} lines skipped";
    unreadable_logs(count: usize = 1): "읽지 못한 로그 파일이 {count}개 있어 건너뛰었습니다.", "Unreadable log files skipped: {count}.";
    snapshot_load_failed(detail: impl Display = "example"): "통계 스냅샷을 가져오지 못했습니다: {detail}", "Could not import the stats snapshot: {detail}";

    stats_json_error(detail: impl Display = "example"): "통계 파일 JSON 오류: {detail}", "Stats file JSON error: {detail}";
    stats_missing(key: &str = "modelUsage"): "통계 파일에 `{key}` 항목이 없습니다", "Stats file is missing `{key}`";
    stats_bad_date(date: &str = "example"): "통계 파일의 날짜 형식이 올바르지 않습니다: {date}", "Invalid date in the stats file: {date}";
    stats_unreadable: "통계 파일(stats-cache.json)을 읽지 못했습니다.", "Could not read stats-cache.json.";
    compare_logs_read(files: usize = 1): "읽은 Claude 로그 파일 {files}개", "Claude log files read: {files}";
    compare_no_models: "경고: 스냅샷에 모델이 하나도 없습니다. 비교할 수 없으므로 아래 판단을 믿지 마세요.",
        "Warning: The snapshot has no models. The comparison result is unreliable.";
    compare_no_daily: "경고: 날짜별 통계(dailyModelTokens)가 비어 있습니다. 날짜별 비교는 건너뜁니다.",
        "Warning: dailyModelTokens is empty. Skipping the daily comparison.";
    compare_as_of(date: impl Display = "2026-12-03"): "스냅샷 기준일: {date}", "Snapshot as of: {date}";
    compare_model: "모델", "Model";
    compare_snapshot_total: "스냅샷(합계)", "Snapshot (total)";
    compare_log_total: "로그(합계)", "Logs (total)";
    compare_date: "날짜", "Date";
    compare_stats_total: "통계", "Stats";
}

pub fn stats_error(lang: Lang, error: &StatsError) -> String {
    match error {
        StatsError::Json(error) => stats_json_error(lang, error),
        StatsError::Missing(key) => stats_missing(lang, key),
        StatsError::BadDate(date) => stats_bad_date(lang, date),
    }
}

pub fn comparison(lang: Lang, report: &CompareReport) -> String {
    let mut out = compare_as_of(lang, report.as_of);
    writeln!(
        out,
        "\n{:<32} {:>16} {:>16}",
        compare_model(lang),
        compare_snapshot_total(lang),
        compare_log_total(lang)
    )
    .unwrap();
    for model in &report.models {
        writeln!(
            out,
            "{:<32} {:>16} {:>16}",
            model.model,
            model.snapshot.total(),
            model.logs_until_as_of.total()
        )
        .unwrap();
    }
    writeln!(
        out,
        "\n{:<10} {:<32} {:>14} {:>14} {:>14} {:>14}",
        compare_date(lang),
        compare_model(lang),
        compare_stats_total(lang),
        "in+out",
        "+cache_write",
        "+cache_read"
    )
    .unwrap();
    for row in &report.daily {
        writeln!(
            out,
            "{:<10} {:<32} {:>14} {:>14} {:>14} {:>14}",
            row.date,
            row.model,
            row.stats,
            row.input_output,
            row.with_cache_write,
            row.with_cache_read
        )
        .unwrap();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_lang_cases() {
        for (vars, apple, expected) in [
            (
                &[("TOKENFIRE_LANG", "en"), ("LANG", "ko_KR")][..],
                None,
                Lang::En,
            ),
            (
                &[
                    ("LC_ALL", "ko_KR"),
                    ("LC_MESSAGES", "en_US"),
                    ("LANG", "en_US"),
                ][..],
                None,
                Lang::Ko,
            ),
            (
                &[
                    ("LC_ALL", "POSIX"),
                    ("LC_MESSAGES", "ko_KR"),
                    ("LANG", "en_US"),
                ][..],
                None,
                Lang::Ko,
            ),
            (&[("LANG", "ko_KR.UTF-8")][..], None, Lang::Ko),
            (&[("LANG", "ja_JP")][..], Some("ko"), Lang::En),
            (
                &[("LANG", "C")][..],
                Some("(\n   \"ko-KR\",\n   en\n)"),
                Lang::Ko,
            ),
            (&[("LANG", "C.UTF-8")][..], Some("(en, ko)"), Lang::En),
            (&[][..], None, Lang::En),
        ] {
            let result = detect_lang(
                |key| {
                    vars.iter()
                        .find(|(name, _)| *name == key)
                        .map(|(_, value)| (*value).into())
                },
                || apple.map(str::to_owned),
            );
            assert_eq!(result, expected, "{vars:?}, {apple:?}");
        }
    }
}

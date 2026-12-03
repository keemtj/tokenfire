//! 로그 수집, 원장 갱신, 카드 렌더링을 잇는 동기화 과정이다.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::PathBuf;
use std::thread;

use chrono::{DateTime, Days, Local, NaiveDate, Timelike, Utc};
use tokenfire_core::cache::MessageCache;
use tokenfire_core::collect::claude::{claude_log_files, parse_claude_file};
use tokenfire_core::collect::codex::{codex_log_files, parse_codex_file};
use tokenfire_core::collect::ParseOutcome;
use tokenfire_core::ledger::{all_time, build_days, daily_totals, DeviceLedger};
use tokenfire_core::level::level_for;
use tokenfire_core::render::badges::{render_badge, BadgeData, Theme};
use tokenfire_core::render::mascot::Mascot;
use tokenfire_core::render::{format_commas, Look, Mode, Sky};
use tokenfire_core::stats::{parse_daily_model_tokens, parse_stats_snapshot, StatsError};
use tokenfire_core::PARSER_VERSION;

use crate::config::Config;
use crate::gist::{
    on_missing_gist, token_from_gh, GistClient, GistError, NextStep, PUBLIC_DESCRIPTION,
    SECRET_DESCRIPTION,
};
use crate::paths::Paths;
use crate::retry::{with_retry, RETRY_DELAYS};
use crate::schedule::{refresh_if_installed, InstallOutcome};
use crate::snippet::{alt_text, pair_snippet};
use crate::ui::Ui;

const LEDGER_SCHEMA_VERSION: u32 = 1;
const BADGE_DAYS: usize = 365;

/// `tokenfire sync`의 실행 옵션이다.
pub struct SyncOptions {
    pub dry_run: bool,
    pub out_dir: Option<PathBuf>,
    pub non_interactive: bool,
    pub yes: bool,
    pub now: DateTime<Local>,
}

/// 렌더링한 결과물이다. 모두 경로와 메시지 ID를 담지 않는다.
pub struct Rendered {
    pub public_files: BTreeMap<String, String>,
    pub ledger_json: String,
}

pub struct SyncReport {
    pub level: u8,
    stage_name: &'static str,
    pub total_tokens: u64,
    pub files: usize,
    pub skipped_lines: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug)]
pub enum SyncError {
    Io(io::Error),
    Json(serde_json::Error),
    Stats(StatsError),
    /// 다른 동기화가 이미 실행 중이다.
    Locked,
    /// gist 업로드를 끝내지 못했다. 로컬 파일은 이미 갱신된 상태다.
    Gist(String),
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Io(e) => write!(f, "파일 입출력 오류: {e}"),
            SyncError::Json(e) => write!(f, "JSON 오류: {e}"),
            SyncError::Stats(e) => write!(f, "{e}"),
            SyncError::Gist(message) => write!(f, "{message}"),
            SyncError::Locked => {
                write!(
                    f,
                    "다른 동기화가 이미 실행 중입니다. 끝난 뒤에 다시 실행해 주세요."
                )
            }
        }
    }
}

impl std::error::Error for SyncError {}

impl From<io::Error> for SyncError {
    fn from(e: io::Error) -> Self {
        SyncError::Io(e)
    }
}

impl From<serde_json::Error> for SyncError {
    fn from(e: serde_json::Error) -> Self {
        SyncError::Json(e)
    }
}

impl From<StatsError> for SyncError {
    fn from(e: StatsError) -> Self {
        SyncError::Stats(e)
    }
}

/// `<TOKENFIRE_HOME>/sync.lock`을 독점으로 잡는 잠금이다. 값이 사라지거나 프로세스가 끝나면 풀린다.
pub struct SyncLock {
    _file: File,
}

impl SyncLock {
    pub fn acquire(paths: &Paths) -> Result<SyncLock, SyncError> {
        fs::create_dir_all(&paths.home)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(paths.lock_file())?;
        match file.try_lock() {
            Ok(()) => Ok(SyncLock { _file: file }),
            Err(TryLockError::WouldBlock) => Err(SyncError::Locked),
            Err(TryLockError::Error(e)) => Err(SyncError::Io(e)),
        }
    }
}

/// 통계 스냅샷을 가져오는 방식이다.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StatsImport {
    /// 스냅샷이 없고 설정이 켜져 있을 때만 한 번 가져온다.
    Auto,
    /// 기존 스냅샷을 버리고 다시 가져온다. 통계 파일이 없거나 읽을 수 없으면 오류다.
    Force,
}

/// 로그를 수집해 원장을 갱신하고 카드를 렌더링한다.
pub fn collect_and_render(
    paths: &Paths,
    cfg: &Config,
    now: DateTime<Local>,
) -> Result<(Rendered, SyncReport), SyncError> {
    let lock = SyncLock::acquire(paths)?;
    collect_locked(&lock, paths, cfg, now)
}

/// 이미 잡은 잠금 아래에서 `collect_and_render`와 같은 일을 한다. 잠금을 다시 잡지 않는다.
pub fn collect_locked(
    lock: &SyncLock,
    paths: &Paths,
    cfg: &Config,
    now: DateTime<Local>,
) -> Result<(Rendered, SyncReport), SyncError> {
    run(lock, paths, cfg, now, StatsImport::Auto)
}

/// 통계 스냅샷을 강제로 다시 가져온다.
pub fn force_import_stats(
    paths: &Paths,
    cfg: &Config,
    now: DateTime<Local>,
) -> Result<(Rendered, SyncReport), SyncError> {
    let lock = SyncLock::acquire(paths)?;
    force_import_locked(&lock, paths, cfg, now)
}

/// 이미 잡은 잠금 아래에서 `force_import_stats`와 같은 일을 한다.
pub fn force_import_locked(
    lock: &SyncLock,
    paths: &Paths,
    cfg: &Config,
    now: DateTime<Local>,
) -> Result<(Rendered, SyncReport), SyncError> {
    run(lock, paths, cfg, now, StatsImport::Force)
}

fn run(
    _lock: &SyncLock,
    paths: &Paths,
    cfg: &Config,
    now: DateTime<Local>,
    import: StatsImport,
) -> Result<(Rendered, SyncReport), SyncError> {
    let mut warnings = Vec::new();

    let mut cache = MessageCache::load(&paths.cache_file())?;
    let (files, skipped_lines) = collect_logs(paths, &mut cache, &mut warnings);
    cache.save(&paths.cache_file())?;

    let ledger_path = paths.ledger_file(&cfg.device_id);
    let previous = match DeviceLedger::load(&ledger_path) {
        Ok(l) => Some(l),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let now_utc = now.with_timezone(&Utc);
    let stats_text = fs::read_to_string(paths.stats_cache_file());
    let stats_daily = stats_text
        .as_deref()
        .map(parse_daily_model_tokens)
        .unwrap_or_default();
    let read_snapshot =
        || -> Result<_, SyncError> { Ok(parse_stats_snapshot(&stats_text?, now_utc)?) };
    let stats_snapshot = match (import, previous.and_then(|l| l.stats_snapshot)) {
        (StatsImport::Force, _) => Some(read_snapshot()?),
        (StatsImport::Auto, Some(snapshot)) => Some(snapshot),
        (StatsImport::Auto, None) if cfg.stats_import => match read_snapshot() {
            Ok(snapshot) => Some(snapshot),
            Err(SyncError::Io(e)) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => {
                warnings.push(format!("통계 스냅샷을 가져오지 못했습니다: {e}"));
                None
            }
        },
        (StatsImport::Auto, None) => None,
    };

    let offset = *now.offset();
    let ledger = DeviceLedger {
        schema_version: LEDGER_SCHEMA_VERSION,
        device_id: cfg.device_id.clone(),
        device_label: cfg.device_label.clone(),
        utc_offset: offset.to_string(),
        parser_version: PARSER_VERSION,
        updated_at: now_utc,
        days: build_days(&cache, offset),
        stats_snapshot,
    };
    ledger.save(&ledger_path)?;

    let data = badge_data(
        &ledger,
        now.date_naive(),
        &stats_daily,
        cfg.github_login.clone(),
    );
    let mascot = Mascot::builtin(cfg.mascot);
    let level = level_for(data.total);
    let stage_name = mascot.stage_name(level);
    let sky = Sky::at_hour(now.hour());
    let profile = serde_json::json!({
        "mascot": cfg.mascot,
        "level": level,
        "stage_name": stage_name,
        "total_tokens": data.total,
        "updated_at": now_utc.to_rfc3339(),
        "sky": sky.name(),
    });
    let mut public_files = BTreeMap::new();
    for theme in Theme::ALL {
        let alias = match theme {
            Theme::SceneCard => Some("card"),
            Theme::Compact => Some("badge"),
            _ => None,
        };
        for (mode, suffix) in [(Mode::Light, "light"), (Mode::Dark, "dark")] {
            let svg = render_badge(theme, Look::plain(mode), &data, mascot);
            if let Some(alias) = alias {
                public_files.insert(format!("{alias}-{suffix}.svg"), svg.clone());
            }
            public_files.insert(format!("{}-{suffix}.svg", theme.slug()), svg);
        }
        public_files.insert(
            format!("{}-dynamic.svg", theme.slug()),
            render_badge(theme, Look::dynamic(sky), &data, mascot),
        );
    }
    public_files.insert(
        "profile.json".into(),
        serde_json::to_string_pretty(&profile)?,
    );
    let rendered = Rendered {
        public_files,
        ledger_json: serde_json::to_string_pretty(&ledger)?,
    };
    let report = SyncReport {
        level,
        stage_name,
        total_tokens: data.total,
        files,
        skipped_lines,
        warnings,
    };
    Ok((rendered, report))
}

fn badge_data(
    ledger: &DeviceLedger,
    today: NaiveDate,
    stats_daily: &BTreeMap<NaiveDate, BTreeMap<String, u64>>,
    login: Option<String>,
) -> BadgeData {
    let start = today - Days::new((BADGE_DAYS - 1) as u64);
    let mut daily = daily_totals(ledger, today, BADGE_DAYS);
    let recorded: BTreeSet<_> = ledger.days.iter().map(|entry| entry.date).collect();
    for (&date, models) in stats_daily.range(start..=today) {
        if !recorded.contains(&date) {
            daily[(date - start).num_days() as usize] = models.values().sum();
        }
    }
    let skip_today = usize::from(daily.last() == Some(&0));
    let streak = daily
        .iter()
        .rev()
        .skip(skip_today)
        .take_while(|&&total| total != 0)
        .count() as u32;
    BadgeData {
        total: all_time(ledger).total(),
        streak,
        start,
        daily,
        login,
    }
}

/// 두 에이전트의 로그 파일을 읽어 캐시에 넣는다. 읽지 못한 파일은 개수만 경고로 남긴다.
fn collect_logs(
    paths: &Paths,
    cache: &mut MessageCache,
    warnings: &mut Vec<String>,
) -> (usize, usize) {
    type Parser = fn(&str) -> ParseOutcome;
    let sources: [(Vec<PathBuf>, Parser); 2] = [
        (claude_log_files(&paths.claude_dir), parse_claude_file),
        (codex_log_files(&paths.codex_dir), parse_codex_file),
    ];
    let (mut files, mut skipped, mut unreadable) = (0, 0, 0);
    for (list, parse) in sources {
        for file in list {
            match fs::read_to_string(&file) {
                Ok(content) => {
                    let outcome = parse(&content);
                    skipped += outcome.skipped_lines;
                    for record in outcome.records {
                        cache.upsert(record);
                    }
                    files += 1;
                }
                Err(_) => unreadable += 1,
            }
        }
    }
    if unreadable > 0 {
        warnings.push(format!(
            "읽지 못한 로그 파일이 {unreadable}개 있어 건너뛰었습니다."
        ));
    }
    (files, skipped)
}

/// 결과물을 `dir`에 파일로 쓴다. 잠금을 쥔 채로만 부를 수 있도록 잠금을 받는다.
pub fn write_outputs(_lock: &SyncLock, dir: &std::path::Path, r: &Rendered) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, contents) in &r.public_files {
        fs::write(dir.join(name), contents)?;
    }
    Ok(())
}

/// 동기화 한 번을 실행하고 요약을 `out`에 쓴다.
pub fn run_sync(paths: &Paths, opts: &SyncOptions) -> Result<(), SyncError> {
    let (ui, stderr) = if opts.non_interactive {
        (Ui::stdout().without_style(), Ui::stderr().without_style())
    } else {
        (Ui::stdout(), Ui::stderr())
    };
    ui.line(&log_start_line(
        opts.now,
        opts.non_interactive,
        opts.dry_run,
    ));
    let result = run_sync_inner(paths, opts, &ui, &stderr);
    let line = log_end_line(
        Local::now(),
        result.as_ref().map(|_| ()).map_err(|e| e.to_string()),
    );
    match &result {
        Ok(()) => ui.line(&line),
        Err(_) => stderr.line(&line),
    }
    result
}

/// 로그 파일에서 실행 시점을 알 수 있도록 시작 줄을 만든다.
pub fn log_start_line(now: DateTime<Local>, non_interactive: bool, dry_run: bool) -> String {
    let mode = if non_interactive {
        "예약 실행"
    } else {
        "직접 실행"
    };
    let dry = if dry_run { ", dry-run" } else { "" };
    format!(
        "[{}] 동기화를 시작합니다 ({mode}{dry}).",
        now.format("%Y-%m-%d %H:%M:%S %:z")
    )
}

/// 끝 줄이다. 실패하면 이유를 함께 적는다.
pub fn log_end_line<E: fmt::Display>(now: DateTime<Local>, result: Result<(), E>) -> String {
    let stamp = now.format("%Y-%m-%d %H:%M:%S %:z");
    match result {
        Ok(()) => format!("[{stamp}] 동기화를 완료했습니다."),
        Err(e) => format!("[{stamp}] 동기화에 실패했습니다: {e}"),
    }
}

/// 저장한 로그인 이름을 우선 쓰고, 처음 찾았으면 설정에 담는다.
pub fn resolve_login(cfg: &mut Config, fetch: impl FnOnce() -> Option<String>) -> Option<String> {
    if cfg.github_login.is_none() {
        cfg.github_login = fetch();
    }
    cfg.github_login.clone()
}

fn supports_dynamic_badges(version: &str) -> bool {
    let version = version.split('+').next().unwrap_or_default();
    let (core, prerelease) = version.split_once('-').unwrap_or((version, ""));
    let mut parts = core.split('.').map(str::parse::<u64>);
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch))) => {
            let number = (major, minor, patch);
            number > (1, 1, 0) || (number == (1, 1, 0) && prerelease.is_empty())
        }
        _ => false,
    }
}

struct GistSession {
    client: GistClient,
    login: Result<String, GistError>,
}

impl GistSession {
    fn connect(opts: &SyncOptions, ui: &Ui) -> Result<Self, GistError> {
        let client = GistClient::new(token_from_gh()?);
        let login = retry_gist(opts, ui, || client.login());
        Ok(Self { client, login })
    }
}

fn retry_gist<T>(
    opts: &SyncOptions,
    ui: &Ui,
    op: impl FnMut() -> Result<T, GistError>,
) -> Result<T, GistError> {
    let delays: &[_] = if opts.non_interactive {
        &RETRY_DELAYS
    } else {
        &[]
    };
    with_retry(delays, thread::sleep, |message| ui.line(&message), op)
}

fn gist_error(error: GistError) -> SyncError {
    SyncError::Gist(error.to_string())
}

fn run_sync_inner(
    paths: &Paths,
    opts: &SyncOptions,
    ui: &Ui,
    stderr: &Ui,
) -> Result<(), SyncError> {
    let lock = SyncLock::acquire(paths)?;
    let mut cfg = Config::load_or_init(paths)?;
    let mut gist = None;
    let previous_login = cfg.github_login.clone();
    resolve_login(&mut cfg, || {
        let session = gist.insert(GistSession::connect(opts, ui)).as_ref().ok()?;
        session.login.as_ref().ok().cloned()
    });
    let show_dynamic_notice = !opts.non_interactive
        && cfg.public_gist_id.is_some()
        && !cfg
            .last_version
            .as_deref()
            .is_some_and(supports_dynamic_badges);
    if show_dynamic_notice {
        cfg.last_version = Some(env!("CARGO_PKG_VERSION").into());
    }
    if cfg.github_login != previous_login || show_dynamic_notice {
        cfg.save(paths)?;
    }
    if show_dynamic_notice {
        ui.line("다이나믹 배지 4장이 공개 gist에 추가로 올라갑니다.");
    }

    let outputs = collect_locked(&lock, paths, &cfg, opts.now)?;
    let (rendered, report) = &outputs;
    let out_dir = match (&opts.out_dir, opts.dry_run) {
        (Some(dir), _) => Some(dir.clone()),
        (None, false) => Some(paths.home.join("out")),
        (None, true) => None,
    };
    if let Some(dir) = &out_dir {
        write_outputs(&lock, dir, rendered)?;
    }
    show_report(report, ui, stderr);
    if let Some(dir) = &out_dir {
        ui.ok(&format!(
            "카드와 프로필을 {}에 저장했습니다.",
            dir.display()
        ));
    }
    if !opts.dry_run {
        let upload_result = gist
            .unwrap_or_else(|| GistSession::connect(opts, ui))
            .map_err(gist_error)
            .and_then(|gist| upload(&lock, paths, &mut cfg, opts, &outputs, ui, gist));
        if !opts.non_interactive {
            match refresh_if_installed(paths) {
                Ok(true) => ui.ok(InstallOutcome::Updated.message()),
                Ok(false) => {}
                Err(error) => stderr.warn(&format!(
                    "경고: 자동 동기화 시각을 갱신하지 못했습니다. {error}"
                )),
            }
        }
        upload_result?;
    }
    Ok(())
}

/// 첫 gist 생성 전에 보여 주는 동의 문구다. 어느 계정에 무엇을 만드는지 밝힌다.
pub fn consent_text(login: &str) -> String {
    format!(
        "GitHub 계정 @{login}에 gist를 만듭니다.\n\
         1) 배지용 공개 gist: 배지 SVG 16장과 profile.json(마스코트, 레벨, 단계 이름, 누적 전체 토큰, 갱신 시각, 하늘)이 올라가며, 주소를 아는 누구나 볼 수 있습니다.\n\
         2) 기록 백업용 secret gist: 날짜별·모델별 토큰 수, 기기 ID, UTC 오프셋이 담긴 원장이 올라갑니다. 목록에는 보이지 않지만 주소를 아는 사람은 누구나 읽을 수 있습니다.\n\
         프롬프트, 응답, 파일 경로, 프로젝트 이름은 올라가지 않습니다."
    )
}

/// 계정과 공개 범위를 설명하고 `y`를 받았을 때만 true다.
fn confirm_gists(login: &str, ui: &Ui) -> bool {
    let consent = consent_text(login);
    ui.notice(&consent.lines().collect::<Vec<_>>());
    ui.prompt_yes_no("gist를 만들까요?")
}

/// 결과물을 gist에 올린다. 잠금을 쥔 채로만 부를 수 있다.
fn upload(
    _lock: &SyncLock,
    paths: &Paths,
    cfg: &mut Config,
    opts: &SyncOptions,
    (r, report): &(Rendered, SyncReport),
    ui: &Ui,
    GistSession { client, login }: GistSession,
) -> Result<(), SyncError> {
    let interactive = !opts.non_interactive;
    if let Ok(login) = &login {
        if cfg.github_login.as_ref() != Some(login) {
            cfg.github_login = Some(login.clone());
            cfg.save(paths)?;
        }
    }

    let secret_files: BTreeMap<String, String> = BTreeMap::from([(
        format!("ledger-{}.json", cfg.device_id),
        r.ledger_json.clone(),
    )]);

    // 공개 gist: 있으면 고치고, 없거나 지워졌으면 확인을 받은 뒤에만 만든다.
    let mut created_public = false;
    let mut consent_shown = false;
    let mut needs_create = cfg.public_gist_id.is_none();
    if let Some(id) = cfg.public_gist_id.clone() {
        match retry_gist(opts, ui, || client.update(&id, &r.public_files)) {
            Ok(()) => {}
            Err(GistError::NotFound) => {
                cfg.public_gist_id = None;
                cfg.save(paths)?;
                needs_create = true;
            }
            Err(e) => return Err(gist_error(e)),
        }
    }
    if needs_create {
        match on_missing_gist(interactive) {
            NextStep::Abort(reason) => return Err(SyncError::Gist(reason)),
            NextStep::CreateAfterConfirm => {
                let login = login.map_err(gist_error)?;
                if opts.yes {
                    ui.line(&format!(
                        "GitHub 계정 @{login}에 공개 gist와 secret gist를 만듭니다."
                    ));
                } else if !confirm_gists(&login, ui) {
                    ui.line("gist를 만들지 않았습니다. 로컬 파일만 갱신했습니다.");
                    return Ok(());
                }
                consent_shown = true;
                let id = retry_gist(opts, ui, || {
                    client.create(true, PUBLIC_DESCRIPTION, &r.public_files)
                })
                .map_err(gist_error)?;
                cfg.public_gist_id = Some(id);
                cfg.save(paths)?;
                created_public = true;
            }
        }
    }

    // secret gist: 원장을 올린다. 목록에만 안 보일 뿐 주소를 아는 사람은 읽을 수 있으므로,
    // 첫 동의 문구에서 설명하고, 그 뒤에 다시 만들 때는 한 줄로 알린다.
    let mut needs_secret = cfg.secret_gist_id.is_none();
    if let Some(id) = cfg.secret_gist_id.clone() {
        match retry_gist(opts, ui, || client.update(&id, &secret_files)) {
            Ok(()) => {}
            Err(GistError::NotFound) => {
                cfg.secret_gist_id = None;
                cfg.save(paths)?;
                needs_secret = true;
            }
            Err(e) => return Err(gist_error(e)),
        }
    }
    if needs_secret {
        match on_missing_gist(interactive) {
            NextStep::Abort(reason) => return Err(SyncError::Gist(reason)),
            NextStep::CreateAfterConfirm => {
                if !consent_shown {
                    ui.line("secret gist를 새로 만듭니다. 날짜별·모델별 토큰 수가 올라가며, 목록에는 보이지 않지만 주소를 아는 사람은 읽을 수 있습니다.");
                }
                let id = retry_gist(opts, ui, || {
                    client.create(false, SECRET_DESCRIPTION, &secret_files)
                })
                .map_err(gist_error)?;
                cfg.secret_gist_id = Some(id);
                cfg.save(paths)?;
            }
        }
    }

    ui.ok(if created_public {
        "gist를 만들었습니다."
    } else {
        "gist를 갱신했습니다."
    });
    if created_public {
        if let (Some(id), Some(login)) = (&cfg.public_gist_id, &cfg.github_login) {
            let alt = alt_text(
                report.level,
                report.stage_name,
                &format_commas(report.total_tokens),
            );
            ui.snippet(&pair_snippet(login, id, &alt, Theme::SceneCard.slug()));
            ui.line("다른 테마와 다이나믹 배지: tokenfire snippet --help");
        }
    }
    Ok(())
}

pub fn print_report(report: &SyncReport) {
    show_report(report, &Ui::stdout(), &Ui::stderr());
}

fn show_report(report: &SyncReport, ui: &Ui, stderr: &Ui) {
    ui.line(&format!(
        "Lv.{} ({}), 누적 전체 토큰 {}",
        report.level,
        report.stage_name,
        format_commas(report.total_tokens)
    ));
    ui.step(&format!(
        "읽은 로그 파일 {}개, 건너뛴 줄 {}줄",
        report.files, report.skipped_lines
    ));
    for w in &report.warnings {
        stderr.warn(&format!("경고: {w}"));
    }
}

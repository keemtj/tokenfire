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
use tokenfire_core::collect::codex::{codex_log_files, parse_codex_log, read_codex_log};
use tokenfire_core::ledger::{all_time, build_days, daily_totals, DeviceLedger};
use tokenfire_core::level::level_for;
use tokenfire_core::render::badges::{render_badge, BadgeData, Theme};
use tokenfire_core::render::mascot::Mascot;
use tokenfire_core::render::{format_commas, Look, Mode, Sky};
use tokenfire_core::stats::{parse_daily_model_tokens, parse_stats_snapshot, StatsError};
use tokenfire_core::{Agent, PARSER_VERSION};

use crate::config::Config;
use crate::gist::{
    on_missing_gist, token_from_gh_with_lang, GistClient, GistError, NextStep, PUBLIC_DESCRIPTION,
    SECRET_DESCRIPTION,
};
use crate::i18n::{self, Lang};
use crate::paths::Paths;
use crate::retry::{with_retry_in, RETRY_DELAYS};
use crate::schedule::{self, refresh_with_lang, InstallOutcome};
use crate::snippet::{alt_text, pair_snippet};
use crate::ui::Ui;
use crate::ui_header::HeaderInfo;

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
    GistRequest(GistError),
    MissingGist,
}

impl SyncError {
    pub fn localized(&self, lang: Lang) -> String {
        match self {
            Self::Io(error) => i18n::io_error(lang, error),
            Self::Json(error) => i18n::json_error(lang, error),
            Self::Stats(error) => i18n::stats_error(lang, error),
            Self::Gist(message) => message.clone(),
            Self::GistRequest(error) => error.localized(lang),
            Self::MissingGist => i18n::gist_missing_for_schedule(lang).into(),
            Self::Locked => i18n::sync_locked(lang).into(),
        }
    }
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.localized(Lang::Ko))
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

// 다른 스레드가 자식 프로세스를 띄우는 순간(fork 뒤 exec 전)에는 자식도 같은 파일 설명을
// 잠시 들고 있다. 파일을 닫는 것만으로는 잠금이 바로 풀리지 않으므로 명시적으로 푼다.
impl Drop for SyncLock {
    fn drop(&mut self) {
        let _ = self._file.unlock();
    }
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
    run(lock, paths, cfg, now, StatsImport::Auto, config_lang(cfg))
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
    run(lock, paths, cfg, now, StatsImport::Force, config_lang(cfg))
}

fn config_lang(cfg: &Config) -> Lang {
    cfg.lang
        .as_deref()
        .and_then(Lang::from_locale)
        .unwrap_or(Lang::Ko)
}

fn run(
    _lock: &SyncLock,
    paths: &Paths,
    cfg: &Config,
    now: DateTime<Local>,
    import: StatsImport,
    lang: Lang,
) -> Result<(Rendered, SyncReport), SyncError> {
    let mut warnings = Vec::new();

    let mut cache = MessageCache::load(&paths.cache_file())?;
    let (files, skipped_lines) = collect_logs(paths, &mut cache, &mut warnings, lang);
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
                warnings.push(i18n::snapshot_load_failed(lang, e.localized(lang)));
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
    lang: Lang,
) -> (usize, usize) {
    let sources = [
        (Agent::ClaudeCode, claude_log_files(&paths.claude_dir)),
        (Agent::Codex, codex_log_files(&paths.codex_dir)),
    ];
    let (mut files, mut skipped, mut unreadable) = (0, 0, 0);
    let mut superseded = BTreeSet::new();
    for (agent, list) in sources {
        for file in list {
            let content = match agent {
                Agent::ClaudeCode => fs::read_to_string(&file),
                Agent::Codex => read_codex_log(&file),
            };
            match content {
                Ok(content) => {
                    let outcome = match agent {
                        Agent::ClaudeCode => parse_claude_file(&content),
                        Agent::Codex => {
                            let log = parse_codex_log(&content);
                            superseded.extend(log.superseded_ids);
                            log.outcome
                        }
                    };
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
    // 분기·압축 복사본의 순서에 관계없이 새 형식 턴과 겹치는 기록만 제거한다.
    for id in superseded {
        cache.remove(Agent::Codex, &id);
    }
    if unreadable > 0 {
        warnings.push(i18n::unreadable_logs(lang, unreadable));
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
    let lang = if opts.non_interactive {
        Config::stored_lang(paths).unwrap_or_else(Lang::system)
    } else {
        Lang::system()
    };
    run_sync_with_lang(paths, opts, lang)
}

pub fn run_sync_with_lang(paths: &Paths, opts: &SyncOptions, lang: Lang) -> Result<(), SyncError> {
    let ui = Ui::stdout().with_lang(lang);
    let stderr = Ui::stderr().with_lang(lang);
    let (ui, stderr) = if opts.non_interactive {
        (ui.without_style(), stderr.without_style())
    } else {
        (ui, stderr)
    };
    let log_lang = if opts.non_interactive { Lang::Ko } else { lang };
    let timestamped = opts.non_interactive || (!ui.style && !opts.dry_run);
    if timestamped {
        ui.line(&localized_log_start(
            log_lang,
            opts.now,
            opts.non_interactive,
            opts.dry_run,
        ));
    }
    let result = run_sync_inner(paths, opts, &ui, &stderr);
    if timestamped {
        let line = localized_log_end(
            log_lang,
            Local::now(),
            result
                .as_ref()
                .map(|_| ())
                .map_err(|e| e.localized(log_lang)),
        );
        match &result {
            Ok(()) => ui.line(&line),
            Err(_) => stderr.line(&line),
        }
    }
    result
}

/// 로그 파일에서 실행 시점을 알 수 있도록 시작 줄을 만든다.
pub fn log_start_line(now: DateTime<Local>, non_interactive: bool, dry_run: bool) -> String {
    localized_log_start(Lang::Ko, now, non_interactive, dry_run)
}

fn localized_log_start(
    lang: Lang,
    now: DateTime<Local>,
    non_interactive: bool,
    dry_run: bool,
) -> String {
    let mode = if non_interactive {
        i18n::sync_scheduled(lang)
    } else {
        i18n::sync_direct(lang)
    };
    let dry = if dry_run { ", dry-run" } else { "" };
    i18n::sync_started(lang, now.format("%Y-%m-%d %H:%M:%S %:z"), mode, dry)
}

/// 끝 줄이다. 실패하면 이유를 함께 적는다.
pub fn log_end_line<E: fmt::Display>(now: DateTime<Local>, result: Result<(), E>) -> String {
    localized_log_end(Lang::Ko, now, result)
}

fn localized_log_end<E: fmt::Display>(
    lang: Lang,
    now: DateTime<Local>,
    result: Result<(), E>,
) -> String {
    let stamp = now.format("%Y-%m-%d %H:%M:%S %:z");
    match result {
        Ok(()) => i18n::sync_completed(lang, stamp),
        Err(error) => i18n::sync_failed(lang, stamp, error),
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
        let client = GistClient::new(token_from_gh_with_lang(ui.lang())?);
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
    with_retry_in(
        ui.lang(),
        delays,
        thread::sleep,
        |message| ui.line(&message),
        op,
    )
}

fn run_sync_inner(
    paths: &Paths,
    opts: &SyncOptions,
    ui: &Ui,
    stderr: &Ui,
) -> Result<(), SyncError> {
    let lock = SyncLock::acquire(paths)?;
    let lang = ui.lang();
    let mut cfg = Config::load_or_init(paths)?;
    let lang_changed = !opts.non_interactive && cfg.set_lang(lang);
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
    if lang_changed || cfg.github_login != previous_login || show_dynamic_notice {
        cfg.save(paths)?;
    }
    let outputs = run(&lock, paths, &cfg, opts.now, StatsImport::Auto, lang)?;
    let (rendered, report) = &outputs;
    let out_dir = match (&opts.out_dir, opts.dry_run) {
        (Some(dir), _) => Some(dir.clone()),
        (None, false) => Some(paths.home.join("out")),
        (None, true) => None,
    };
    if let Some(dir) = &out_dir {
        write_outputs(&lock, dir, rendered)?;
    }
    if opts.dry_run && !opts.non_interactive {
        ui.preview(&HeaderInfo::new(cfg.mascot, report.total_tokens, None));
        if let Some(dir) = &out_dir {
            ui.text(&i18n::preview_saved(lang, dir.display()));
        }
        show_warnings(report, stderr);
        if show_dynamic_notice {
            ui.text(i18n::dynamic_notice(lang));
        }
        return Ok(());
    }
    if ui.style {
        ui.header(&HeaderInfo::new(
            cfg.mascot,
            report.total_tokens,
            cfg.github_login.clone(),
        ));
        ui.line("");
    }
    if show_dynamic_notice {
        ui.text(i18n::dynamic_notice(lang));
    }
    if ui.style {
        ui.step(&i18n::logs_read_step(
            lang,
            report.files,
            report.skipped_lines,
        ));
        ui.step(i18n::badges_rendered(lang));
        if let Some(dir) = &opts.out_dir {
            ui.text(&i18n::outputs_saved(lang, dir.display()));
        }
        show_warnings(report, stderr);
    } else {
        show_report(report, ui, stderr);
        if let Some(dir) = &out_dir {
            ui.ok(&i18n::outputs_saved(lang, dir.display()));
        }
    }
    if !opts.dry_run {
        let upload_result = gist
            .unwrap_or_else(|| GistSession::connect(opts, ui))
            .map_err(SyncError::GistRequest)
            .and_then(|gist| upload(&lock, paths, &mut cfg, opts, &outputs, ui, gist));
        if !opts.non_interactive {
            match refresh_with_lang(paths, lang) {
                Ok(true) => ui.ok(InstallOutcome::Updated.message_with_lang(lang)),
                Ok(false) => {}
                Err(error) => stderr.warn(&i18n::schedule_refresh_failed(lang, error)),
            }
        }
        upload_result?;
        if ui.style {
            ui.line("");
            show_schedule(ui, stderr);
        }
    }
    Ok(())
}

/// 첫 gist 생성 전에 보여 주는 동의 문구다. 어느 계정에 무엇을 만드는지 밝힌다.
pub fn consent_text(login: &str) -> String {
    i18n::consent(Lang::Ko, login)
}

/// 계정과 공개 범위를 설명하고 `y`를 받았을 때만 true다.
fn confirm_gists(login: &str, ui: &Ui) -> bool {
    let consent = i18n::consent(ui.lang(), login);
    if ui.style {
        ui.line("");
    }
    ui.notice(
        i18n::consent_title(ui.lang()),
        &consent.lines().collect::<Vec<_>>(),
    );
    let confirmed = ui.prompt_yes_no(i18n::create_gists_question(ui.lang()));
    if ui.style {
        ui.line("");
    }
    confirmed
}

fn show_schedule(ui: &Ui, stderr: &Ui) {
    let lang = ui.lang();
    match schedule::status_with_lang(lang) {
        Ok(schedule::ScheduleStatus::Off) => ui.clock(i18n::schedule_off(lang)),
        Ok(schedule::ScheduleStatus::Current) => {
            let next = schedule::next_run(Local::now());
            ui.clock(&i18n::schedule_next(lang, next.format("%H:%M")));
        }
        Ok(schedule::ScheduleStatus::NeedsUpdate) => ui.hint(i18n::schedule_needs_update(lang)),
        Err(error) => stderr.warn(&i18n::schedule_refresh_failed(lang, error)),
    }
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
    let lang = ui.lang();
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
            Err(e) => return Err(SyncError::GistRequest(e)),
        }
    }
    if needs_create {
        match on_missing_gist(interactive) {
            NextStep::Abort(_) => return Err(SyncError::MissingGist),
            NextStep::CreateAfterConfirm => {
                let login = login.map_err(SyncError::GistRequest)?;
                if opts.yes {
                    ui.line(&i18n::creating_gists(lang, &login));
                } else if !confirm_gists(&login, ui) {
                    ui.line(i18n::declined_gists(lang));
                    return Ok(());
                }
                consent_shown = true;
                let id = retry_gist(opts, ui, || {
                    client.create(true, PUBLIC_DESCRIPTION, &r.public_files)
                })
                .map_err(SyncError::GistRequest)?;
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
            Err(e) => return Err(SyncError::GistRequest(e)),
        }
    }
    if needs_secret {
        match on_missing_gist(interactive) {
            NextStep::Abort(_) => return Err(SyncError::MissingGist),
            NextStep::CreateAfterConfirm => {
                if !consent_shown {
                    ui.line(i18n::creating_secret_gist(lang));
                }
                let id = retry_gist(opts, ui, || {
                    client.create(false, SECRET_DESCRIPTION, &secret_files)
                })
                .map_err(SyncError::GistRequest)?;
                cfg.secret_gist_id = Some(id);
                cfg.save(paths)?;
            }
        }
    }

    ui.ok(if created_public {
        i18n::gist_created(lang)
    } else {
        i18n::gist_updated(lang)
    });
    if created_public || ui.style {
        if let (Some(id), Some(login)) = (&cfg.public_gist_id, &cfg.github_login) {
            let alt = alt_text(
                report.level,
                report.stage_name,
                &format_commas(report.total_tokens),
            );
            if ui.style {
                ui.line("");
            }
            ui.snippet(&pair_snippet(login, id, &alt, Theme::SceneCard.slug()));
            ui.hint(i18n::more_snippets(lang));
        }
    }
    Ok(())
}

pub fn print_report(report: &SyncReport) {
    print_report_with_lang(report, Lang::Ko);
}

pub fn print_report_with_lang(report: &SyncReport, lang: Lang) {
    show_report(
        report,
        &Ui::stdout().with_lang(lang),
        &Ui::stderr().with_lang(lang),
    );
}

fn show_report(report: &SyncReport, ui: &Ui, stderr: &Ui) {
    let lang = ui.lang();
    ui.text(&i18n::sync_total(
        lang,
        report.level,
        report.stage_name,
        &format_commas(report.total_tokens),
    ));
    ui.text(&i18n::logs_read(lang, report.files, report.skipped_lines));
    show_warnings(report, stderr);
}

fn show_warnings(report: &SyncReport, stderr: &Ui) {
    for w in &report.warnings {
        stderr.warn(&i18n::warning(stderr.lang(), w));
    }
}

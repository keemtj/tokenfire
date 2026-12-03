use std::process::ExitCode;
use std::{fs, io, path::PathBuf};

use chrono::{Days, Local};
use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Parser, Subcommand};
use tokenfire::config::Config;
use tokenfire::gist::{token_from_gh, GistClient};
use tokenfire::paths::Paths;
use tokenfire::schedule;
use tokenfire::snippet::{alt_text, dynamic_snippet, pair_snippet};
use tokenfire::sync::{
    force_import_locked, print_report, run_sync, write_outputs, SyncLock, SyncOptions,
};
use tokenfire::ui::Ui;
use tokenfire_core::cache::MessageCache;
use tokenfire_core::collect::claude::{claude_log_files, parse_claude_file};
use tokenfire_core::ledger::{all_time, build_days, DeviceLedger};
use tokenfire_core::level::level_for;
use tokenfire_core::render::badges::Theme;
use tokenfire_core::render::format_commas;
use tokenfire_core::render::mascot::{Mascot, MascotKind};
use tokenfire_core::stats::{
    compare_report, parse_daily_model_tokens, parse_stats_snapshot, snapshot_usable,
};
use tokenfire_core::Agent;

/// AI 코딩 토큰 사용량을 도트 불꽃으로 보여 주는 README 배지 생성기
#[derive(Parser)]
#[command(name = "tokenfire", version, about, color = clap::ColorChoice::Never)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// 로그를 모아 카드를 만들고 동기화한다
    Sync {
        /// 로컬에서 계산만 하고 gist는 건드리지 않는다
        #[arg(long)]
        dry_run: bool,
        /// 카드와 프로필을 저장할 폴더
        #[arg(long)]
        out: Option<PathBuf>,
        /// 확인 질문 없이 공개 gist 생성을 허락한다
        #[arg(long)]
        yes: bool,
        /// 예약 실행용이다. 질문하지 않고 gist를 만들지 않는다
        #[arg(long)]
        non_interactive: bool,
    },
    /// 현재 상태를 보여 준다
    Status,
    /// README 스니펫을 다시 출력한다
    Snippet {
        /// 출력할 배지 테마
        #[arg(long, default_value = Theme::SceneCard.slug(), value_parser = theme_parser())]
        theme: Theme,
        /// 다이나믹 배지 한 장을 출력한다
        #[arg(long)]
        dynamic: bool,
    },
    /// 배지 마스코트를 바꾼다
    Mascot {
        /// tochi 또는 burnie
        mascot: MascotKind,
    },
    /// Claude Code 통계 스냅샷을 다시 가져온다
    ImportStats {
        /// 기존 스냅샷을 덮어쓴다
        #[arg(long)]
        force: bool,
    },
    /// 하루 4번(06·12·18·22시) 자동 동기화를 켜거나 끈다
    Schedule {
        #[command(subcommand)]
        action: ScheduleAction,
    },
    #[command(hide = true)]
    Debug {
        #[command(subcommand)]
        command: DebugCommand,
    },
}

#[derive(Subcommand)]
enum ScheduleAction {
    /// launchd에 등록한다
    On,
    /// launchd에서 해제한다
    Off,
}

#[derive(Subcommand)]
enum DebugCommand {
    /// 통계 스냅샷과 로그 합계를 나란히 비교한다
    CompareStats,
}

fn theme_parser() -> impl TypedValueParser<Value = Theme> {
    PossibleValuesParser::new(Theme::ALL.map(Theme::slug)).map(|slug| {
        Theme::ALL
            .into_iter()
            .find(|theme| theme.slug() == slug)
            .unwrap()
    })
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let scheduled = matches!(
        &cli.command,
        Some(Command::Sync {
            non_interactive: true,
            ..
        })
    );
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let stderr = Ui::stderr();
            let stderr = if scheduled {
                stderr.without_style()
            } else {
                stderr
            };
            stderr.error(&format!("오류: {message}"));
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    let paths = Paths::from_env();
    let ui = Ui::stdout();
    let Some(command) = cli.command else {
        return welcome(&paths, &ui);
    };
    match command {
        Command::Sync {
            dry_run,
            out,
            yes,
            non_interactive,
        } => {
            let opts = SyncOptions {
                dry_run,
                out_dir: out,
                non_interactive,
                yes,
                now: Local::now(),
            };
            run_sync(&paths, &opts).map_err(|e| e.to_string())
        }
        Command::Status => status(&paths, &ui),
        Command::Snippet { theme, dynamic } => snippet(&paths, theme, dynamic, &ui),
        Command::Mascot { mascot } => {
            let _lock = SyncLock::acquire(&paths).map_err(|e| e.to_string())?;
            let mut cfg = Config::load_or_init(&paths).map_err(|e| e.to_string())?;
            cfg.mascot = mascot;
            cfg.save(&paths).map_err(|e| e.to_string())?;
            ui.ok(&format!("마스코트를 {}로 바꿨습니다.", mascot.name()));
            Ok(())
        }
        Command::ImportStats { force } => {
            if !force {
                return Err("기존 스냅샷을 덮어쓰려면 --force를 함께 지정해 주세요.".into());
            }
            let lock = SyncLock::acquire(&paths).map_err(|e| e.to_string())?;
            let cfg = Config::load_or_init(&paths).map_err(|e| e.to_string())?;
            let (rendered, report) = force_import_locked(&lock, &paths, &cfg, Local::now())
                .map_err(|e| e.to_string())?;
            write_outputs(&lock, &paths.home.join("out"), &rendered).map_err(|e| e.to_string())?;
            ui.ok("통계 스냅샷을 다시 가져왔습니다.");
            print_report(&report);
            Ok(())
        }
        Command::Schedule {
            action: ScheduleAction::On,
        } => {
            let (_, outcome) = schedule::install(&paths).map_err(|e| e.to_string())?;
            ui.ok(outcome.message());
            print_next_run(&ui);
            Ok(())
        }
        Command::Schedule {
            action: ScheduleAction::Off,
        } => {
            schedule::uninstall().map_err(|e| e.to_string())?;
            ui.ok("자동 동기화를 껐습니다.");
            Ok(())
        }
        Command::Debug {
            command: DebugCommand::CompareStats,
        } => compare_stats(&paths, &ui),
    }
}

fn welcome(paths: &Paths, ui: &Ui) -> Result<(), String> {
    match stored_level_summary(paths)? {
        Some(summary) => ui.line(&summary),
        None => ui.line("아직 동기화하지 않았습니다."),
    }
    ui.line("");
    ui.line("tokenfire sync     배지를 만들고 동기화합니다.");
    ui.line("tokenfire snippet  README 스니펫을 다시 출력합니다.");
    ui.line("tokenfire --help   명령 사용법을 확인합니다.");
    Ok(())
}

fn stored_level_summary(paths: &Paths) -> Result<Option<String>, String> {
    let cfg = match fs::read(paths.config_file()) {
        Ok(data) => serde_json::from_slice::<Config>(&data).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    match DeviceLedger::load(&paths.ledger_file(&cfg.device_id)) {
        Ok(ledger) => Ok(Some(level_summary(&cfg, &ledger))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn level_summary(cfg: &Config, ledger: &DeviceLedger) -> String {
    let total = all_time(ledger).total();
    let level = level_for(total);
    let mascot = Mascot::builtin(cfg.mascot);
    format!(
        "{} · Lv.{level} {}, {} tokens",
        mascot.name(),
        mascot.stage_name(level),
        format_commas(total)
    )
}

fn status(paths: &Paths, ui: &Ui) -> Result<(), String> {
    let cfg = Config::load_or_init(paths).map_err(|e| e.to_string())?;
    ui.line(&format!("기기: {}", cfg.device_label));
    let ledger = match DeviceLedger::load(&paths.ledger_file(&cfg.device_id)) {
        Ok(l) => l,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            ui.line(
                "아직 동기화한 적이 없습니다. `tokenfire sync --dry-run`으로 먼저 확인해 보세요.",
            );
            return show_schedule_status(ui);
        }
        Err(e) => return Err(e.to_string()),
    };
    ui.line(&level_summary(&cfg, &ledger));
    ui.line(&format!(
        "마지막 동기화: {}",
        ledger
            .updated_at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
    ));
    match &ledger.stats_snapshot {
        Some(s) => ui.line(&format!("통계 스냅샷: {} 기준으로 가져옴", s.as_of)),
        None => ui.line("통계 스냅샷: 없음"),
    }
    ui.line(&format!(
        "공개 gist: {}",
        if cfg.public_gist_id.is_some() {
            "연결됨"
        } else {
            "연결 안 됨"
        }
    ));
    show_schedule_status(ui)
}

fn show_schedule_status(ui: &Ui) -> Result<(), String> {
    match schedule::status().map_err(|e| e.to_string())? {
        schedule::ScheduleStatus::Off => ui.line("자동 동기화: 꺼짐"),
        schedule::ScheduleStatus::Current => print_next_run(ui),
        schedule::ScheduleStatus::NeedsUpdate => {
            ui.line("자동 동기화 시각을 갱신하려면 `tokenfire schedule on`을 실행해 주세요.");
        }
    }
    Ok(())
}

fn print_next_run(ui: &Ui) {
    let next = schedule::next_run(Local::now());
    ui.line(&format!("다음 실행: {}", next.format("%H:%M")));
}

/// 저장된 gist ID로 README 스니펫을 다시 출력한다.
fn snippet(paths: &Paths, theme: Theme, dynamic: bool, ui: &Ui) -> Result<(), String> {
    let cfg = Config::load_or_init(paths).map_err(|e| e.to_string())?;
    let id = cfg
        .public_gist_id
        .ok_or("연결된 공개 gist가 없습니다. 먼저 `tokenfire sync`로 gist를 만들어 주세요.")?;
    let ledger = DeviceLedger::load(&paths.ledger_file(&cfg.device_id)).map_err(|_| {
        "동기화 기록이 없습니다. 먼저 `tokenfire sync`를 실행해 주세요.".to_string()
    })?;
    let total = all_time(&ledger).total();
    let level = level_for(total);
    let token = token_from_gh().map_err(|e| e.to_string())?;
    let login = GistClient::new(token).login().map_err(|e| e.to_string())?;
    let alt = alt_text(
        level,
        Mascot::builtin(cfg.mascot).stage_name(level),
        &format_commas(total),
    );
    let text = if dynamic {
        dynamic_snippet(&login, &id, &alt, theme.slug())
    } else {
        pair_snippet(&login, &id, &alt, theme.slug())
    };
    ui.snippet(&text);
    Ok(())
}

/// 로그에서 읽은 합계와 통계 파일을 비교한다. 아무것도 저장하지 않는다.
fn compare_stats(paths: &Paths, ui: &Ui) -> Result<(), String> {
    let text = std::fs::read_to_string(paths.stats_cache_file())
        .map_err(|_| "통계 파일(stats-cache.json)을 읽지 못했습니다.".to_string())?;
    let now = Local::now();
    let snapshot = parse_stats_snapshot(&text, now.to_utc()).map_err(|e| e.to_string())?;
    let daily = parse_daily_model_tokens(&text);

    let mut cache = MessageCache::default();
    let mut files = 0usize;
    for file in claude_log_files(&paths.claude_dir) {
        if let Ok(content) = std::fs::read_to_string(&file) {
            for record in parse_claude_file(&content).records {
                cache.upsert(record);
            }
            files += 1;
        }
    }
    let days: Vec<_> = build_days(&cache, *now.offset())
        .into_iter()
        .filter(|d| d.agent == Agent::ClaudeCode)
        .collect();
    let from = snapshot
        .as_of
        .checked_sub_days(Days::new(13))
        .unwrap_or(snapshot.as_of);
    let report = compare_report(&snapshot, &daily, &days, from);

    ui.step(&format!("읽은 Claude 로그 파일 {files}개"));
    if snapshot.per_model.is_empty() {
        ui.warn(
            "경고: 스냅샷에 모델이 하나도 없습니다. 비교할 수 없으므로 아래 판단을 믿지 마세요.",
        );
    }
    if daily.is_empty() {
        ui.warn("경고: 날짜별 통계(dailyModelTokens)가 비어 있습니다. 날짜별 비교는 건너뜁니다.");
    }
    ui.line(report.to_string().trim_end_matches('\n'));
    ui.line(&format!(
        "snapshot_usable: {}",
        if snapshot_usable(&report) {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    Ok(())
}

use std::process::ExitCode;
use std::sync::OnceLock;
use std::{fs, io, path::PathBuf};

use chrono::{Days, Local};
use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Parser, Subcommand};
use tokenfire::config::Config;
use tokenfire::gist::{token_from_gh_with_lang, GistClient};
use tokenfire::i18n::{self, Lang};
use tokenfire::paths::Paths;
use tokenfire::schedule;
use tokenfire::snippet::{alt_text, dynamic_snippet, pair_snippet};
use tokenfire::sync::{
    force_import_locked, print_report_with_lang, run_sync_with_lang, write_outputs, SyncError,
    SyncLock, SyncOptions,
};
use tokenfire::ui::Ui;
use tokenfire::ui_header::HeaderInfo;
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

#[derive(Parser)]
#[command(name = "tokenfire", version, about = i18n::about(cli_lang()), color = clap::ColorChoice::Never)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = i18n::sync_help(cli_lang()))]
    Sync {
        #[arg(long, help = i18n::dry_run_help(cli_lang()))]
        dry_run: bool,
        #[arg(long, help = i18n::out_help(cli_lang()))]
        out: Option<PathBuf>,
        #[arg(long, help = i18n::yes_help(cli_lang()))]
        yes: bool,
        #[arg(long, help = i18n::non_interactive_help(cli_lang()))]
        non_interactive: bool,
    },
    #[command(about = i18n::status_help(cli_lang()))]
    Status,
    #[command(about = i18n::snippet_help(cli_lang()))]
    Snippet {
        #[arg(long, default_value = Theme::SceneCard.slug(), value_parser = theme_parser(), help = i18n::theme_help(cli_lang()))]
        theme: Theme,
        #[arg(long, help = i18n::dynamic_help(cli_lang()))]
        dynamic: bool,
    },
    #[command(about = i18n::mascot_help(cli_lang()))]
    Mascot {
        #[arg(value_parser = parse_mascot, help = i18n::mascot_arg_help(cli_lang()))]
        mascot: MascotKind,
    },
    #[command(about = i18n::import_help(cli_lang()))]
    ImportStats {
        #[arg(long, help = i18n::force_help(cli_lang()))]
        force: bool,
    },
    #[command(about = i18n::schedule_help(cli_lang()))]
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
    #[command(about = i18n::schedule_on_help(cli_lang()))]
    On,
    #[command(about = i18n::schedule_off_help(cli_lang()))]
    Off,
}

#[derive(Subcommand)]
enum DebugCommand {
    #[command(about = i18n::compare_help(cli_lang()))]
    CompareStats,
}

enum CommandError {
    Message(String),
    MissingPublicGist,
}

impl From<String> for CommandError {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

fn cli_lang() -> Lang {
    static LANG: OnceLock<Lang> = OnceLock::new();
    *LANG.get_or_init(Lang::system)
}

fn parse_mascot(value: &str) -> Result<MascotKind, String> {
    value
        .parse()
        .map_err(|_| i18n::unknown_mascot(cli_lang(), value))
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
    let paths = Paths::from_env();
    let scheduled = matches!(
        &cli.command,
        Some(Command::Sync {
            non_interactive: true,
            ..
        })
    );
    let lang = if scheduled {
        Config::stored_lang(&paths).unwrap_or_else(cli_lang)
    } else {
        cli_lang()
    };
    let ui = Ui::stdout().with_lang(lang);
    let sync_or_debug = matches!(
        &cli.command,
        Some(Command::Sync { .. } | Command::Debug { .. })
    );
    let schedule_on = matches!(
        &cli.command,
        Some(Command::Schedule {
            action: ScheduleAction::On
        })
    );
    let result = run(cli, &paths, &ui).and_then(|()| {
        if !sync_or_debug && (schedule_on || paths.config_file().is_file()) {
            remember_lang(&paths, lang)?;
        }
        Ok(())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let stderr = Ui::stderr().with_lang(lang);
            let stderr = if scheduled {
                stderr.without_style()
            } else {
                stderr
            };
            match error {
                CommandError::Message(message) => stderr.error(&message),
                CommandError::MissingPublicGist => {
                    stderr.error(i18n::no_linked_gist(lang));
                    stderr.hint(i18n::link_gist_hint(lang));
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn remember_lang(paths: &Paths, lang: Lang) -> Result<(), String> {
    if Config::stored_lang(paths) == Some(lang) {
        return Ok(());
    }
    let _lock = match SyncLock::acquire(paths) {
        Ok(lock) => lock,
        Err(SyncError::Locked) => return Ok(()),
        Err(error) => return Err(error.localized(lang)),
    };
    let mut cfg = Config::load_or_init(paths).map_err(|error| error.to_string())?;
    if cfg.set_lang(lang) {
        cfg.save(paths).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn run(cli: Cli, paths: &Paths, ui: &Ui) -> Result<(), CommandError> {
    let lang = ui.lang();
    let Some(command) = cli.command else {
        return welcome(paths, ui).map_err(Into::into);
    };
    let result = match command {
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
            run_sync_with_lang(paths, &opts, lang).map_err(|e| e.localized(lang))
        }
        Command::Status => status(paths, ui),
        Command::Snippet { theme, dynamic } => return snippet(paths, theme, dynamic, ui),
        Command::Mascot { mascot } => {
            let _lock = SyncLock::acquire(paths).map_err(|e| e.localized(lang))?;
            let mut cfg = Config::load_or_init(paths).map_err(|e| e.to_string())?;
            cfg.mascot = mascot;
            cfg.set_lang(lang);
            cfg.save(paths).map_err(|e| e.to_string())?;
            if ui.style {
                let level = stored_ledger(paths, &cfg)
                    .ok()
                    .flatten()
                    .map_or(0, |ledger| level_for(all_time(&ledger).total()));
                ui.mascot_icon(mascot, level);
            }
            ui.ok(&i18n::mascot_changed(
                lang,
                &mascot.name().to_ascii_lowercase(),
            ));
            Ok(())
        }
        Command::ImportStats { force } => {
            if !force {
                return Err(i18n::force_required(lang).to_owned().into());
            }
            let lock = SyncLock::acquire(paths).map_err(|e| e.localized(lang))?;
            let mut cfg = Config::load_or_init(paths).map_err(|e| e.to_string())?;
            let lang_changed = cfg.set_lang(lang);
            let (rendered, report) = force_import_locked(&lock, paths, &cfg, Local::now())
                .map_err(|e| e.localized(lang))?;
            write_outputs(&lock, &paths.home.join("out"), &rendered).map_err(|e| e.to_string())?;
            if lang_changed {
                cfg.save(paths).map_err(|e| e.to_string())?;
            }
            if ui.style {
                ui.step(i18n::stats_read(lang));
                ui.step(i18n::stats_badges_rendered(lang));
                ui.line("");
            }
            ui.ok(i18n::snapshot_imported(lang));
            print_report_with_lang(&report, lang);
            Ok(())
        }
        Command::Schedule {
            action: ScheduleAction::On,
        } => {
            let (_, outcome) =
                schedule::install_with_lang(paths, lang).map_err(|e| e.to_string())?;
            if outcome == schedule::InstallOutcome::AlreadyCurrent {
                ui.already(outcome.message_with_lang(lang));
            } else {
                ui.ok(outcome.message_with_lang(lang));
            }
            print_next_run(ui);
            Ok(())
        }
        Command::Schedule {
            action: ScheduleAction::Off,
        } => {
            schedule::uninstall_with_lang(lang).map_err(|e| e.to_string())?;
            ui.ok(i18n::schedule_disabled(lang));
            ui.clock(&i18n::next_run(lang, i18n::none(lang)));
            Ok(())
        }
        Command::Debug {
            command: DebugCommand::CompareStats,
        } => compare_stats(paths, ui),
    };
    result.map_err(Into::into)
}

fn welcome(paths: &Paths, ui: &Ui) -> Result<(), String> {
    let lang = ui.lang();
    match fs::read(paths.config_file()) {
        Ok(data) => {
            let cfg: Config = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
            show_header(ui, &cfg, stored_ledger(paths, &cfg)?.as_ref());
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => ui.unsynced_header(MascotKind::default()),
        Err(e) => return Err(e.to_string()),
    };
    ui.line("");
    ui.hint(i18n::welcome_sync(lang));
    ui.hint(i18n::welcome_snippet(lang));
    ui.hint(i18n::welcome_help(lang));
    Ok(())
}

fn stored_ledger(paths: &Paths, cfg: &Config) -> Result<Option<DeviceLedger>, String> {
    match DeviceLedger::load(&paths.ledger_file(&cfg.device_id)) {
        Ok(ledger) => Ok(Some(ledger)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn show_header(ui: &Ui, cfg: &Config, ledger: Option<&DeviceLedger>) {
    if let Some(ledger) = ledger {
        if ui.style {
            ui.header(&HeaderInfo::new(
                cfg.mascot,
                all_time(ledger).total(),
                cfg.github_login.clone(),
            ));
        } else {
            ui.line(&level_summary(cfg, ledger));
        }
    } else {
        ui.unsynced_header(cfg.mascot);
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
    let lang = ui.lang();
    let cfg = Config::load_or_init(paths).map_err(|e| e.to_string())?;
    let ledger = stored_ledger(paths, &cfg)?;
    show_header(ui, &cfg, ledger.as_ref());
    ui.line("");
    let next = match schedule::status_with_lang(lang).map_err(|e| e.to_string())? {
        schedule::ScheduleStatus::Off => i18n::none(lang).into(),
        schedule::ScheduleStatus::Current => {
            schedule::next_run(Local::now()).format("%H:%M").to_string()
        }
        schedule::ScheduleStatus::NeedsUpdate => i18n::schedule_needs_update(lang).into(),
    };
    let missing = i18n::none(lang);
    let last = ledger.as_ref().map_or_else(
        || missing.into(),
        |ledger| {
            ledger
                .updated_at
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        },
    );
    let gist = match (&cfg.public_gist_id, &cfg.github_login) {
        (Some(id), Some(login)) => format!("https://gist.github.com/{login}/{id}"),
        (Some(_), None) => i18n::connected(lang).into(),
        (None, _) => missing.into(),
    };
    let stats = ledger
        .as_ref()
        .and_then(|ledger| ledger.stats_snapshot.as_ref())
        .map_or_else(
            || missing.into(),
            |snapshot| i18n::snapshot_date(lang, snapshot.as_of),
        );
    ui.status_rows(&[
        (i18n::last_sync_label(lang), last),
        (i18n::next_sync_label(lang), next),
        (i18n::public_gist_label(lang), gist),
        (
            i18n::mascot_label(lang),
            cfg.mascot.name().to_ascii_lowercase(),
        ),
        (i18n::device_label(lang), cfg.device_label),
        (i18n::snapshot_label(lang), stats),
    ]);
    Ok(())
}

fn print_next_run(ui: &Ui) {
    let next = schedule::next_run(Local::now());
    ui.clock(&i18n::next_run(ui.lang(), next.format("%H:%M")));
}

/// 저장된 gist ID로 README 스니펫을 다시 출력한다.
fn snippet(paths: &Paths, theme: Theme, dynamic: bool, ui: &Ui) -> Result<(), CommandError> {
    let lang = ui.lang();
    let cfg = Config::load_or_init(paths).map_err(|e| e.to_string())?;
    let id = cfg.public_gist_id.ok_or(CommandError::MissingPublicGist)?;
    let ledger = DeviceLedger::load(&paths.ledger_file(&cfg.device_id))
        .map_err(|_| i18n::snippet_missing_ledger(lang).to_owned())?;
    let total = all_time(&ledger).total();
    let level = level_for(total);
    let login = if let Some(login) = cfg.github_login {
        login
    } else {
        let token = token_from_gh_with_lang(lang).map_err(|e| e.localized(lang))?;
        GistClient::new(token)
            .login()
            .map_err(|e| e.localized(lang))?
    };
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
    let lang = ui.lang();
    let text = std::fs::read_to_string(paths.stats_cache_file())
        .map_err(|_| i18n::stats_unreadable(lang))?;
    let now = Local::now();
    let snapshot =
        parse_stats_snapshot(&text, now.to_utc()).map_err(|e| i18n::stats_error(lang, &e))?;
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

    ui.step(&i18n::compare_logs_read(lang, files));
    if snapshot.per_model.is_empty() {
        ui.warn(i18n::compare_no_models(lang));
    }
    if daily.is_empty() {
        ui.warn(i18n::compare_no_daily(lang));
    }
    ui.line(i18n::comparison(lang, &report).trim_end_matches('\n'));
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

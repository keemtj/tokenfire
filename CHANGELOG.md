# Changelog

## 1.3.0 (2026-12-04)

- Linux support (x86_64 and arm64, WSL included). Install with Homebrew on Linux (`brew install keemtj/tap/tokenfire`) or the install script (`curl -fsSL https://raw.githubusercontent.com/keemtj/tokenfire/main/install.sh | sh`). The Linux binaries are static, so they run on any distribution.
- Windows support (Windows 10/11, x86_64). Install with Scoop: `scoop bucket add keemtj https://github.com/keemtj/homebrew-tap`, then `scoop install keemtj/tokenfire`. Works in PowerShell, Command Prompt and Git Bash.
- `tokenfire schedule on` now works on every OS: a systemd user timer on Linux (or a crontab line when systemd is off), and Task Scheduler on Windows. The schedule keeps working after `brew upgrade` and `scoop update`.
- tokenfire finds `gh` on your `PATH` and in the usual install folders on each OS.
- Each release now ships Linux and Windows binaries next to the macOS ones.

## 1.2.0 (2026-12-03)

- Install with Homebrew: `brew install keemtj/tap/tokenfire`. No Rust or Command Line Tools needed, and the GitHub CLI comes with it. Update with `brew upgrade tokenfire`.
- Install with Rust from crates.io: `cargo install tokenfire`.
- The scheduled sync keeps working after `brew upgrade`.
- Each release now ships ready-made macOS binaries (Apple Silicon and Intel).
- Codex usage that was missed before is now counted: the older log format, compressed `.jsonl.zst` logs, and resumed or copied sessions without double counting. Your total may go up after the first sync.
- Clicking the badge now opens the tokenfire repository. Run `tokenfire snippet` and replace the snippet in your README to get the link.

## 1.1.0 (2026-12-03)

- Dynamic badges: every theme also comes as `<theme>-dynamic.svg`, whose sky follows the time of the last sync (dawn 06–12, day 12–18, dusk 18–22, night 22–06). `tokenfire snippet --dynamic` prints one.
- Light badges now use a day sky, so light and dark are easy to tell apart.
- Badges show your GitHub login (`@you`) in a corner.
- Scheduled sync now runs four times a day (06:00, 12:00, 18:00, 22:00). Running `tokenfire sync` or `tokenfire schedule on` moves a 1.0 schedule to the new times.
- Scheduled runs retry network errors after 30 seconds, 2 minutes and 5 minutes.
- `tokenfire snippet` prints two Markdown image lines (`#gh-light-mode-only` and `#gh-dark-mode-only`), so readers can click the badge. Old `<picture>` snippets keep working.
- CLI messages in Korean and English, chosen from your system language. Set `TOKENFIRE_LANG` to pick one.
- `profile.json` has a new `sky` field.
- A new look for the CLI: a mascot and logo header on `sync`, `status` and plain `tokenfire`, and the same style for every command. Plain text with `NO_COLOR` or when piped.
- The calendar tray on the light scene card is brighter.
- Fixed: the `SINCE` date on the achievement card could be one day late.

## 1.0.0 (2026-12-03)

- First public version.
- Collects token usage from Claude Code and Codex logs, deduplicated by message ID.
- Fills older Claude Code history from `~/.claude/stats-cache.json`.
- Two mascots, TOCHI and BURNIE, with 11 levels (Lv.0 to Lv.10).
- Four badge themes, each in light and dark: `scene-card`, `compact`, `kiln-gauge`, `achievement-card`.
- Uploads to your own GitHub gists. No server, no cost.
- Daily sync with launchd on macOS.

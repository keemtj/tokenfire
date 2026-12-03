<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <img alt="TOCHI and BURNIE, the tokenfire mascots" src="assets/readme/hero-light.svg" width="320">
  </picture>
</p>

<h1 align="center">tokenfire</h1>

<p align="center">
  <strong>Your AI coding token usage, as an animated pixel badge for your GitHub profile.</strong>
  <br>
  Counts tokens from Claude Code and Codex on your machine. <strong>No server, no cost.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/No%20Server-No%20Cost-e8590c?labelColor=333333" alt="No Server, No Cost">
  <a href="https://github.com/keemtj/tokenfire/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/keemtj/tokenfire/ci.yml?branch=main&label=CI&labelColor=333333" alt="CI status"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-666666?labelColor=333333" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS-666666?labelColor=333333" alt="Platform: macOS">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.ko.md">한국어</a> · <a href="README.ja.md">日本語</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a>
  <br>
  <a href="#quick-start">Quick Start</a> ·
  <a href="#gallery">Gallery</a> ·
  <a href="#add-it-to-your-profile-readme">Add to README</a> ·
  <a href="#faq-and-troubleshooting">FAQ</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-dark.svg">
    <img alt="The author's live tokenfire scene card, updated daily" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-light.svg">
  </picture>
</p>

- Counts tokens from **Claude Code** and **Codex** on your machine.
- A mascot grows through **11 levels** as your all-time total rises.
- **No server, no cost.** Badges live in your own GitHub gists and update once a day.
- Prompts, code and file paths never leave your machine. See [Privacy](#privacy) for exactly what is uploaded.

*The card at the top is the author's real badge, updated every day. The gallery below uses example data.*

## Contents

- [Gallery](#gallery)
- [Quick start](#quick-start)
- [Install](#install)
- [Set up your badge](#set-up-your-badge)
- [Add it to your profile README](#add-it-to-your-profile-readme)
- [Daily auto sync](#daily-auto-sync)
- [Levels](#levels)
- [Commands](#commands)
- [Privacy](#privacy)
- [FAQ and troubleshooting](#faq-and-troubleshooting)
- [Uninstall](#uninstall)
- [Contributing](#contributing)
- [License](#license)

## Gallery

There are four themes, each in light and dark. All four are uploaded on every sync, so you can switch any time by changing one URL.

Images below are shown at their real size relative to each other.

**`scene-card`** (846×225): mascot, a year of daily activity and your streak

<img alt="scene-card" src="assets/readme/scene-card-burnie-light.svg" width="761">

**`compact`** (336×64): one small line

<img alt="compact" src="assets/readme/compact-tochi-light.svg" width="302">

**`kiln-gauge`** (448×146): progress to the next level

<img alt="kiln-gauge" src="assets/readme/kiln-gauge-burnie-light.svg" width="403">

**`achievement-card`** (504×174): level, total and streak seal

<img alt="achievement-card" src="assets/readme/achievement-card-burnie-light.svg" width="454">

### Mascots

Pick one. **TOCHI** (default) is an orange flame boy. **BURNIE** is a pastel pink flame girl with a ribbon.

<img alt="TOCHI and BURNIE from Lv.0 to Lv.10" src="assets/readme/mascots.svg">

## Quick start

```sh
# 1. Install (needs Rust and the GitHub CLI)
cargo install --git https://github.com/keemtj/tokenfire tokenfire

# 2. Log in to GitHub with gist permission
gh auth login --scopes gist

# 3. Preview locally. Nothing is uploaded.
tokenfire sync --dry-run

# 4. Create your gists and get a README snippet
tokenfire sync

# 5. Update every day at 04:00 (macOS)
tokenfire schedule on
```

Paste the snippet from step 4 into your profile README. Done.

## Install

### Requirements

| What | Why |
|------|-----|
| **macOS** | The daily schedule uses launchd. Manual `tokenfire sync` works on any OS where the CLI builds, but only macOS is tested. |
| **Rust**&nbsp;(<code>cargo</code>) | To build tokenfire. Install from [rustup.rs](https://rustup.rs/). |
| **GitHub&nbsp;CLI**&nbsp;(<code>gh</code>) | tokenfire asks `gh` for a token each time it uploads. It never stores the token. Install from [cli.github.com](https://cli.github.com/). |
| **Claude&nbsp;Code**&nbsp;/&nbsp;**Codex** | The source of your usage logs. |

### Install the CLI

```sh
cargo install --git https://github.com/keemtj/tokenfire tokenfire
tokenfire --version
```

Or build from a clone:

```sh
git clone https://github.com/keemtj/tokenfire.git
cd tokenfire
cargo install --path crates/tokenfire
```

### Log in to GitHub

```sh
gh auth login --scopes gist
```

Already logged in? Add the gist scope with `gh auth refresh --scopes gist`.

## Set up your badge

### 1. Pick a mascot (optional)

```sh
tokenfire mascot burnie   # or: tokenfire mascot tochi (default)
```

### 2. Preview locally

```sh
tokenfire sync --dry-run --out ./tokenfire-preview
```

This reads your logs and writes all badges and `profile.json` into `./tokenfire-preview`. Open the SVG files in a browser. No gist is created or changed.

### 3. Create your gists

Run this in a terminal, because it asks for your consent first:

```sh
tokenfire sync
```

tokenfire creates two gists under your account:

| Gist | Visibility | Contents |
|------|------------|----------|
| Badge&nbsp;gist | **Public** | 8 theme SVGs, 4 legacy aliases, `profile.json` |
| Ledger&nbsp;gist | Secret&nbsp;(unlisted) | Your ledger: daily token counts per model, a random device ID and your UTC offset. A backup of your history. |

At the end it prints a `<picture>` snippet for your README.

> Already answered the question once and want to script it? `tokenfire sync --yes` allows creating the public gist without asking.

## Add it to your profile README

Your profile README is the `README.md` in the repository named after your username (`<you>/<you>`). If you don't have one, [create it](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme).

Print a snippet for the theme you want:

```sh
tokenfire snippet                          # scene card and compact (legacy file names)
tokenfire snippet --theme scene-card
tokenfire snippet --theme compact
tokenfire snippet --theme kiln-gauge
tokenfire snippet --theme achievement-card
```

It looks like this. The `<picture>` tag shows the dark badge to readers who use GitHub's dark mode.

```html
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dark.svg">
  <img alt="tokenfire: Lv.6 Beaconfire, 85,947,277,800 tokens burned" src="https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-light.svg">
</picture>
```

To switch themes later, replace `scene-card` in both URLs with another theme name. You don't need to sync again.

Tips:

- Keep the URLs without a commit hash (`/raw/<file>`). Then the badge always points to the newest version.
- Want it smaller? Add `width="420"` to the `<img>` tag.
- The `alt` text is fixed at the moment you paste it. Run `tokenfire snippet` again to get a fresh one if you like.

## Daily auto sync

```sh
tokenfire schedule on
```

This registers a launchd job that runs `tokenfire sync --non-interactive` every day at 04:00. If your Mac is asleep at that time, launchd runs it when it wakes. A scheduled run never asks questions and never creates gists. It only updates the ones you already have.

Check it:

```sh
launchctl list | grep tokenfire
tail ~/.tokenfire/logs/sync.log
tokenfire status
```

Turn it off with `tokenfire schedule off`.

**Several computers?** Right now one badge comes from one machine. Merging usage from several machines into one badge is planned.

**Linux or Windows?** There is no built-in schedule yet. You can run `tokenfire sync --non-interactive` from cron or Task Scheduler, but these platforms are not tested yet.

## Levels

The level is based on your all-time total tokens: input, output and cache tokens combined, summed across Claude Code and Codex.

| Level | Stage | Total tokens |
|------:|-------|-------------:|
| 0 | Cold Cinder | 0 |
| 1 | First Spark | 1 |
| 2 | Wickglow | 100,000,000 |
| 3 | Tinderflame | 1,000,000,000 |
| 4 | Hearthlight | 5,000,000,000 |
| 5 | High Bonfire | 20,000,000,000 |
| 6 | Beaconfire | 50,000,000,000 |
| 7 | Wildblaze | 150,000,000,000 |
| 8 | Dawnflare | 400,000,000,000 |
| 9 | Sunburst | 1,000,000,000,000 |
| 10 | Nova Bloom | 3,000,000,000,000 |

The thresholds may be tuned in a future version.

> Badge numbers are estimates from your local logs and may differ from what you are billed. See the [FAQ](#faq-and-troubleshooting).

The **streak** counts consecutive days with any usage, ending today (or yesterday, if you haven't used anything yet today). The streak seal on the achievement card shows the highest milestone reached: 1, 3, 7, 14, 21, 30, 60, 90, 180 or 365 days.

## Commands

| Command | What it does |
|---------|--------------|
| <code>tokenfire&nbsp;sync</code> | Collect logs, render badges and update your gists |
| <code>tokenfire&nbsp;sync&nbsp;--dry-run</code> | Compute and render locally only. Never touches gists. |
| `tokenfire sync --out <DIR>` | Save the badges and `profile.json` to this folder (default for a real sync: `~/.tokenfire/out`) |
| <code>tokenfire&nbsp;sync&nbsp;--yes</code> | Allow creating the public gist without asking |
| `tokenfire sync --non-interactive` | For scheduled runs. Asks nothing and never creates gists. |
| <code>tokenfire&nbsp;status</code> | Show the mascot, level, total, last sync and whether a gist is linked |
| `tokenfire snippet [--theme <THEME>]` | Print a README snippet. Themes: `scene-card`, `compact`, `kiln-gauge`, `achievement-card`. |
| `tokenfire mascot <tochi\|burnie>` | Change the mascot for the next sync |
| `tokenfire import-stats --force` | Re-import the Claude Code stats snapshot (see FAQ) |
| `tokenfire schedule on` / `off` | Turn the daily 04:00 sync on or off (macOS) |

### Files in the badge gist

| File | Contents |
|------|----------|
| `scene-card-light.svg`, `scene-card-dark.svg` | Scene card |
| `compact-light.svg`, `compact-dark.svg` | Compact badge |
| `kiln-gauge-light.svg`, `kiln-gauge-dark.svg` | Kiln gauge |
| `achievement-card-light.svg`, `achievement-card-dark.svg` | Achievement card |
| `card-light.svg`, `card-dark.svg` | Same as scene card (kept for older snippets) |
| `badge-light.svg`, `badge-dark.svg` | Same as compact (kept for older snippets) |
| `profile.json` | `level`, `mascot`, `stage_name`, `total_tokens`, `updated_at` |

## Privacy

```mermaid
flowchart TD
    logs["Claude Code / Codex logs<br/>~/.claude · ~/.codex"] -->|token counts only| local["Your computer<br/>~/.tokenfire"]
    local --> pub["Public gist<br/>badges · profile.json<br/><i>anyone can see</i>"]
    local --> sec["Secret gist<br/>daily counts per model · device ID · UTC offset<br/><i>anyone with the URL</i>"]
    logs -.-x|never uploaded| nx["prompts · responses · code<br/>file names · project paths"]
```

- Your GitHub token comes from `gh auth token` at upload time and is never written to disk.
- The secret gist is unlisted, but anyone who knows its URL can read it.
- The first `tokenfire sync` asks before creating anything.
- Local data lives in `~/.tokenfire` (change it with `TOKENFIRE_HOME`).

## FAQ and troubleshooting

<details>
<summary><strong>The badge on my profile doesn't change.</strong></summary>
<br>

> GitHub caches images on profile pages, so a new badge can take a few hours to appear. Open the raw gist URL directly to see the newest file. If that is also old, check `~/.tokenfire/logs/sync.log` and run `tokenfire status`.

</details>

<details>
<summary><strong>My total looks bigger than my bill.</strong></summary>
<br>

> Claude Code deletes old session logs after a while. To keep older history, tokenfire imports `~/.claude/stats-cache.json` once. That file can count more than the billed responses. Cache tokens are also counted, and they are usually the biggest part.

</details>

<details>
<summary><strong>I deleted my gist by accident.</strong></summary>
<br>

> Run `tokenfire sync` in a terminal. Scheduled runs never create gists, so you need to answer the consent prompt yourself. Your gist ID changes, so update the URLs in your README with `tokenfire snippet`.

</details>

<details>
<summary><strong><code>gh</code> is not found, or authentication fails.</strong></summary>
<br>

> Install the GitHub CLI and run `gh auth login --scopes gist`. tokenfire looks for `gh` on your `PATH` and then in `/opt/homebrew/bin/gh`.

</details>

<details>
<summary><strong>My logs are in a different folder.</strong></summary>
<br>

> Set `CLAUDE_CONFIG_DIR` or `CODEX_HOME`, the same variables those tools use.

</details>

<details>
<summary><strong>Can I use only the compact badge?</strong></summary>
<br>

> Yes. All themes are uploaded every time. Your README decides which one people see.

</details>

<details>
<summary><strong>Why is the CLI output in Korean?</strong></summary>
<br>

> The first version was made for the author's own use. English messages are planned.

</details>

## Uninstall

```sh
tokenfire schedule off
cargo uninstall tokenfire
rm -rf ~/.tokenfire
```

Then delete the two gists from [gist.github.com](https://gist.github.com/) and remove the snippet from your README.

## Contributing

Bug reports and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

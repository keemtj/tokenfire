<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <img alt="tokenfire 吉祥物 TOCHI 與 BURNIE" src="assets/readme/hero-light.svg" width="320">
  </picture>
</p>

<p align="center">
  <img alt="TOKENFIRE" src="assets/readme/logo-light.svg#gh-light-mode-only" width="420">
  <img alt="TOKENFIRE" src="assets/readme/logo-dark.svg#gh-dark-mode-only" width="420">
</p>

<h1 align="center">tokenfire</h1>

<p align="center">
  <strong>把你的 AI 寫程式 token 用量,變成 GitHub 個人頁面上會動的像素徽章。</strong>
  <br>
  從本機的 Claude Code 與 Codex 紀錄檔統計 token。<strong>不需要伺服器,完全免費。</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/No%20Server-No%20Cost-e8590c?labelColor=333333" alt="No Server, No Cost">
  <a href="https://github.com/keemtj/tokenfire/releases/latest"><img src="https://img.shields.io/github/v/release/keemtj/tokenfire?label=version&color=e8590c&labelColor=333333" alt="Latest version"></a>
  <a href="#授權"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-666666?labelColor=333333" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-666666?labelColor=333333" alt="Platform: macOS, Linux, Windows">
  <a href="https://github.com/keemtj/tokenfire/stargazers"><img src="https://img.shields.io/github/stars/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub stars"></a>
  <a href="https://github.com/keemtj/tokenfire/forks"><img src="https://img.shields.io/github/forks/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub forks"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ko.md">한국어</a> · <a href="README.ja.md">日本語</a> · <a href="README.zh-CN.md">简体中文</a> · <strong>繁體中文</strong>
  <br>
  <a href="#快速開始">快速開始</a> ·
  <a href="#展示">展示</a> ·
  <a href="#加到個人頁面-readme">加到 README</a> ·
  <a href="#常見問題與疑難排解">常見問題</a>
</p>

<p align="center">
  <img alt="作者實際的 tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-light.svg#gh-light-mode-only">
  <img alt="作者實際的 tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-dark.svg#gh-dark-mode-only">
</p>

- 從本機保留的 **Claude Code** 與 **Codex** 紀錄檔統計 token。
- 累計 token 增加時,吉祥物會經歷 **11 個等級**的成長。
- **不需要伺服器,完全免費。** 徽章存放在你自己的 GitHub gist,每天更新四次。
- **動態徽章**會跟著時段變化:清晨、白天、黃昏與夜晚。
- 提示詞、程式碼和檔案路徑絕不會離開你的電腦。實際上傳了哪些內容,請見[隱私](#隱私)。

*最上方的卡片是作者實際的徽章,每天更新四次。下方的展示使用範例資料。*

> 本譯文以英文版為基礎。如有出入,以[英文版](README.md)為準。

## 目錄

- [展示](#展示)
- [快速開始](#快速開始)
- [安裝](#安裝)
- [產生徽章](#產生徽章)
- [加到個人頁面 README](#加到個人頁面-readme)
- [自動同步](#自動同步)
- [等級](#等級)
- [指令](#指令)
- [隱私](#隱私)
- [常見問題與疑難排解](#常見問題與疑難排解)
- [解除安裝](#解除安裝)
- [參與貢獻](#參與貢獻)
- [授權](#授權)

## 展示

共有四種主題,每種都有淺色與深色版本。每次同步都會上傳全部四種,所以只要改一個 URL 就能隨時切換主題。

下方圖片依彼此實際的尺寸比例顯示。

**`scene-card`**(846×225):吉祥物、一年的每日使用紀錄與連續使用天數

<img alt="scene-card" src="assets/readme/scene-card-burnie-light.svg" width="761">

**`compact`**(336×64):小巧的單行徽章

<img alt="compact" src="assets/readme/compact-tochi-light.svg" width="302">

**`kiln-gauge`**(448×146):距離下一個等級的進度

<img alt="kiln-gauge" src="assets/readme/kiln-gauge-burnie-light.svg" width="403">

**`achievement-card`**(504×174):等級、累計量與連續使用印章

<img alt="achievement-card" src="assets/readme/achievement-card-burnie-light.svg" width="454">

### 動態徽章

每種主題也都有**動態**版本的檔案(`<theme>-dynamic.svg`)。它的天空會依上次同步的時間改變,時間以你電腦的時區為準。

| 清晨(06–12) | 白天(12–18) |
|:---:|:---:|
| <img alt="清晨的 scene-card" src="assets/readme/dynamic-dawn.svg" width="400"> | <img alt="白天的 scene-card" src="assets/readme/dynamic-day.svg" width="400"> |
| **黃昏(18–22)** | **夜晚(22–06)** |
| <img alt="黃昏的 scene-card" src="assets/readme/dynamic-dusk.svg" width="400"> | <img alt="夜晚的 scene-card" src="assets/readme/dynamic-night.svg" width="400"> |

一般的淺色與深色檔案分別使用白天與夜晚的天空,所以會跟著 GitHub 的淺色與深色模式切換。

### 吉祥物

二選一。**TOCHI**(預設)是橘色火焰男孩,**BURNIE** 是戴著蝴蝶結的粉彩色火焰女孩。

<img alt="從 Lv.0 到 Lv.10 的 TOCHI 與 BURNIE" src="assets/readme/mascots.svg">

## 快速開始

```sh
# 1. 在 macOS 或 Linux 上使用 Homebrew 安裝(會一併安裝 GitHub CLI)
#    使用 Windows,或沒有 Homebrew?請看下方的「安裝」。
brew install keemtj/tap/tokenfire

# 2. 以 gist 權限登入 GitHub
gh auth login --scopes gist

# 3. 在本機預覽,不會上傳任何東西
tokenfire sync --dry-run

# 4. 建立 gist 並取得 README 程式碼片段
tokenfire sync

# 5. 每天自動更新四次
tokenfire schedule on
```

把第 4 步拿到的程式碼片段貼到個人頁面 README 就完成了。

## 安裝

### 需求

| 項目 | 用途 |
|------|------|
| **macOS、Linux&nbsp;或&nbsp;Windows** | macOS 11 或更新版本,x86_64 或 arm64 的 Linux(包含 WSL),x86_64 的 Windows 10/11。 |
| **GitHub&nbsp;CLI**&nbsp;(<code>gh</code>) | 每次上傳時向 `gh` 取得 token,且從不儲存 token。使用 Homebrew 和 Scoop 時會自動安裝。使用其他方式時需要自行安裝([cli.github.com](https://cli.github.com/))。 |
| **Claude&nbsp;Code**&nbsp;/&nbsp;**Codex** | 用量紀錄檔的來源。請把 tokenfire 安裝在它們執行的地方。如果你在 WSL 中使用它們,也要把 tokenfire 安裝在 WSL 中。 |

### 選擇安裝方式

| 方式 | 需要 | 會安裝 `gh` | 適合 |
|------|------|:-----------:|------|
| [Homebrew](#homebrew建議)(建議) | macOS 或 Linux 上的 [Homebrew](https://brew.sh/) | 是 | macOS 和 Linux 上的大多數人。不需要 Rust。 |
| [Scoop](#scoopwindows) | Windows 上的 [Scoop](https://scoop.sh/) | 是 | Windows(PowerShell、命令提示字元或 Git Bash) |
| [安裝指令碼](#安裝指令碼linux-與-macos) | `curl` | 否 | 沒有 Homebrew 的 Linux |
| [Cargo](#cargo) | Rust([rustup.rs](https://rustup.rs/)) | 否 | 已經在用 Rust 的人 |
| [從原始碼建置](#從原始碼建置) | Rust 與 Git | 否 | 貢獻者 |

只使用一種方式。下方依方式列出安裝、更新與解除安裝的指令。更新之後請執行一次 `tokenfire sync`。它會上傳新設計的徽章,如果排程有變動也會一併更新。README 程式碼片段不需要修改,可以繼續使用。

#### Homebrew(建議)

適用於 macOS 和 Linux(包含 WSL)。在 Linux 上需要 [Homebrew on Linux](https://docs.brew.sh/Homebrew-on-Linux)。

```sh
brew install keemtj/tap/tokenfire   # 安裝(一併安裝 gh)
brew upgrade tokenfire              # 更新
brew uninstall tokenfire            # 解除安裝
```

#### Scoop(Windows)

在 PowerShell 中執行。之後在 PowerShell、命令提示字元和 Git Bash 中都可以使用 `tokenfire`。

```powershell
scoop bucket add keemtj https://github.com/keemtj/homebrew-tap
scoop install keemtj/tokenfire      # 安裝(一併安裝 gh)
scoop update tokenfire              # 更新
scoop uninstall tokenfire           # 解除安裝
```

#### 安裝指令碼(Linux 與 macOS)

下載最新版本,驗證檢查碼,並把 `tokenfire` 放到 `~/.local/bin`。要更新時,再執行一次同一行指令。

```sh
curl -fsSL https://raw.githubusercontent.com/keemtj/tokenfire/main/install.sh | sh   # 安裝或更新
rm ~/.local/bin/tokenfire                                                              # 解除安裝
```

設定 `TOKENFIRE_INSTALL_DIR` 可以安裝到其他位置,設定 `TOKENFIRE_VERSION=1.3.0` 可以指定版本。`gh` 需要自行安裝([cli.github.com](https://cli.github.com/))。

#### Cargo

```sh
cargo install tokenfire             # 安裝(然後從 cli.github.com 安裝 gh)
cargo install tokenfire --force     # 更新
cargo uninstall tokenfire           # 解除安裝
```

#### 從原始碼建置

```sh
git clone https://github.com/keemtj/tokenfire.git
cd tokenfire
cargo install --path crates/tokenfire            # 安裝
git pull && cargo install --path crates/tokenfire --force   # 更新
cargo uninstall tokenfire                        # 解除安裝
```

#### 切換安裝方式

先解除安裝舊的,再用新方式安裝,並執行一次 `tokenfire schedule on`,讓排程指向新安裝的版本。例如從 Cargo 改用 Homebrew:

```sh
cargo uninstall tokenfire
brew install keemtj/tap/tokenfire
tokenfire schedule on
```

用 `which tokenfire`(Windows 上用 `where tokenfire`)和 `tokenfire --version` 可以確認目前執行的是哪一個。

### 登入 GitHub

```sh
gh auth login --scopes gist
```

如果已經登入,用 `gh auth refresh --scopes gist` 補上 gist 權限即可。

## 產生徽章

### 1. 選擇吉祥物(選用)

```sh
tokenfire mascot burnie   # 或 tokenfire mascot tochi(預設)
```

### 2. 在本機預覽

```sh
tokenfire sync --dry-run --out ./tokenfire-preview
```

讀取紀錄檔,並把所有徽章與 `profile.json` 寫入 `./tokenfire-preview`。用瀏覽器開啟 SVG 檔案確認即可。不會建立或修改任何 gist。

### 3. 建立 gist

第一次執行會詢問你是否同意,所以請直接在終端機執行:

```sh
tokenfire sync
```

tokenfire 會在你的帳號下建立兩個 gist:

| gist | 公開範圍 | 內容 |
|------|----------|------|
| 徽章&nbsp;gist | **公開** | 8 個主題 SVG、4 個動態 SVG、4 個舊檔名別名、`profile.json` |
| 帳本&nbsp;gist | secret(不會顯示在清單中) | 帳本:依日期與模型統計的 token 數、隨機產生的裝置 ID、UTC 時差。用來備份歷史紀錄。 |

最後會輸出可貼到 README 的程式碼片段。

> 已經同意過一次、想用腳本執行?`tokenfire sync --yes` 可以不經詢問直接允許建立公開 gist。

## 加到個人頁面 README

個人頁面 README 是與你的使用者名稱同名的儲存庫(`<you>/<you>`)中的 `README.md`。如果還沒有,請依照 [GitHub 文件](https://docs.github.com/zh/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme)建立。

輸出你想用的主題的程式碼片段:

```sh
tokenfire snippet                          # scene card
tokenfire snippet --theme compact
tokenfire snippet --theme kiln-gauge
tokenfire snippet --theme achievement-card
tokenfire snippet --dynamic                # 一個動態徽章(見下方)
```

輸出如下。GitHub 在淺色模式下顯示第一行、在深色模式下顯示第二行,訪客點擊徽章會前往 tokenfire 儲存庫。

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-light.svg#gh-light-mode-only)](https://github.com/keemtj/tokenfire)
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dark.svg#gh-dark-mode-only)](https://github.com/keemtj/tokenfire)
```

想用跟著時段變化的徽章?`tokenfire snippet --dynamic` 只會輸出一行:

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dynamic.svg)](https://github.com/keemtj/tokenfire)
```

之後想換主題,只要把 URL 中的 `scene-card` 換成其他主題名稱即可,不需要重新同步。

小提醒:

- URL 不要帶 commit 雜湊,維持 `/raw/<檔名>` 的形式,徽章就會一直指向最新版本。
- 請保留結尾的 `#gh-light-mode-only` 與 `#gh-dark-mode-only`。少了它們,訪客會同時看到兩張圖片。
- 想顯示得小一點,可以改用 HTML 標籤,例如 `<img src="…/scene-card-light.svg#gh-light-mode-only" width="420">`。
- alt 文字會固定為貼上當下的值。需要新的值時,重新執行 `tokenfire snippet` 即可。
- 1.0 版的程式碼片段(使用 `<picture>`)仍然可以正常使用。

## 自動同步

```sh
tokenfire schedule on
```

這會每天在 06:00、12:00、18:00 與 22:00 執行四次 `tokenfire sync --non-interactive`。這些正是動態徽章的天空切換的時間。如果其中某個時間電腦正在睡眠或已關機,會在恢復後執行。如果網路還沒準備好,會在 30 秒、2 分鐘、5 分鐘後重試。排程執行不會詢問任何問題,也不會新建 gist,只會更新現有的 gist。

| 系統 | 註冊方式 | 確認方式 |
|------|----------|----------|
| macOS | launchd(`~/Library/LaunchAgents/local.tokenfire.sync.plist`) | `launchctl list \| grep tokenfire` |
| Linux | systemd 使用者計時器(`~/.config/systemd/user/tokenfire-sync.timer`)。沒有 systemd 時,在 crontab 中加一行。 | `systemctl --user list-timers tokenfire-sync.timer` 或 `crontab -l` |
| Windows | 工作排程器(工作名稱 `tokenfire-sync`) | `schtasks /Query /TN tokenfire-sync` |

在所有系統上,紀錄檔都在 `~/.tokenfire/logs/sync.log`,下一次執行時間可以用 `tokenfire status` 查看。

- **WSL:** 有些環境關閉了 systemd。這時如果裝有 cron,tokenfire 會使用 cron。兩者都沒有時,`tokenfire schedule on` 會說明如何開啟 systemd(在 `/etc/wsl.conf` 的 `[boot]` 下寫入 `systemd=true`,然後執行 `wsl --shutdown`)。WSL 只在開啟時才會執行,所以關閉期間錯過的執行會在下次啟動時補上。
- **Windows:** 排程同步開始時,主控台視窗可能會閃一下。

從 1.0 升級?請在終端機執行一次 `tokenfire sync`(或再執行一次 `tokenfire schedule on`),舊的 04:00 排程就會改成新的時間。

要關閉時執行 `tokenfire schedule off`。

**有好幾台電腦?** 目前一個徽章只包含一台電腦的用量。把多台電腦的用量合併到一個徽章的功能正在規劃中。

## 等級

等級依累計 token 總量決定:輸入、輸出與快取 token 全部相加,並合計 Claude Code 與 Codex 的用量。

| 等級 | 階段 | 累計 token |
|-----:|------|-----------:|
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

門檻值可能會在之後的版本中調整。

> 徽章上的數字是根據本機紀錄檔計算的估計值,可能與實際計費量不同。詳情請見[常見問題](#常見問題與疑難排解)。

**連續使用天數**是到今天為止(如果今天還沒用過,則到昨天為止)不間斷使用的天數。achievement card 上的印章會顯示已達到的最高里程碑:1、3、7、14、21、30、60、90、180 或 365 天。

## 指令

| 指令 | 功能 |
|------|------|
| <code>tokenfire&nbsp;sync</code> | 收集紀錄檔、繪製徽章並更新 gist |
| <code>tokenfire&nbsp;sync&nbsp;--dry-run</code> | 只在本機計算與繪製,不動 gist |
| `tokenfire sync --out <DIR>` | 把徽章與 `profile.json` 存到這個資料夾(正式同步的預設位置:`~/.tokenfire/out`) |
| <code>tokenfire&nbsp;sync&nbsp;--yes</code> | 不經詢問直接允許建立公開 gist |
| `tokenfire sync --non-interactive` | 供排程執行使用。不詢問任何問題,也不建立 gist |
| <code>tokenfire&nbsp;status</code> | 顯示吉祥物、等級、累計量、上次同步時間,以及是否已連結 gist |
| `tokenfire snippet [--theme <THEME>] [--dynamic]` | 輸出 README 程式碼片段。主題:`scene-card`、`compact`、`kiln-gauge`、`achievement-card`。`--dynamic` 會輸出跟著時段變化的徽章 |
| `tokenfire mascot <tochi\|burnie>` | 變更下次同步使用的吉祥物 |
| `tokenfire import-stats --force` | 重新匯入 Claude Code 統計快照(見常見問題) |
| `tokenfire schedule on` / `off` | 開啟或關閉排程同步(06:00、12:00、18:00、22:00) |

### 徽章 gist 中的檔案

| 檔案 | 內容 |
|------|------|
| `scene-card-light.svg`, `scene-card-dark.svg` | scene card |
| `compact-light.svg`, `compact-dark.svg` | compact 徽章 |
| `kiln-gauge-light.svg`, `kiln-gauge-dark.svg` | kiln gauge |
| `achievement-card-light.svg`, `achievement-card-dark.svg` | achievement card |
| `card-light.svg`, `card-dark.svg` | 與 scene card 相同(相容舊的程式碼片段) |
| `badge-light.svg`, `badge-dark.svg` | 與 compact 相同(相容舊的程式碼片段) |
| `scene-card-dynamic.svg`, `compact-dynamic.svg`, `kiln-gauge-dynamic.svg`, `achievement-card-dynamic.svg` | 動態徽章。天空會跟著上次同步的時間變化 |
| `profile.json` | `level`、`mascot`、`stage_name`、`total_tokens`、`updated_at`、`sky` |

## 隱私

```mermaid
flowchart TD
    logs["Claude Code / Codex 紀錄檔<br/>~/.claude · ~/.codex"] -->|只擷取 token 數| local["你的電腦<br/>~/.tokenfire"]
    local --> pub["公開 gist<br/>徽章 · profile.json<br/><i>任何人都看得到</i>"]
    local --> sec["secret gist<br/>依日期與模型統計的 token 數 · 裝置 ID · UTC 時差<br/><i>知道 URL 的人</i>"]
    logs -.-x|不會上傳| nx["提示詞 · 回應 · 程式碼<br/>檔名 · 專案路徑"]
```

- GitHub token 在上傳時透過 `gh auth token` 取得,從不寫入磁碟。
- secret gist 不會顯示在清單中,但知道 URL 的人都能讀取。
- 第一次執行 `tokenfire sync` 時,會在建立任何東西之前先詢問你。
- 本機資料存放在 `~/.tokenfire`(可用 `TOKENFIRE_HOME` 變更)。

## 常見問題與疑難排解

<details>
<summary><strong>個人頁面上的徽章沒有變化。</strong></summary>
<br>

> GitHub 會快取個人頁面上的圖片,新徽章可能要過幾個小時才會出現。直接開啟 gist 的 raw URL 可以看到最新的檔案。如果那裡也是舊的,請檢查 `~/.tokenfire/logs/sync.log` 並執行 `tokenfire status`。

</details>

<details>
<summary><strong>累計量看起來比帳單大。</strong></summary>
<br>

> Claude Code 會在一段時間後刪除舊的工作階段紀錄。為了保留更早的歷史,tokenfire 會一次性匯入 `~/.claude/stats-cache.json`。這個檔案統計的數量可能比實際計費的回應多。另外快取 token 也會計入,而它通常佔最大比例。

</details>

<details>
<summary><strong>動態徽章什麼時候會變?</strong></summary>
<br>

> 每次排程同步時:06:00(清晨)、12:00(白天)、18:00(黃昏)與 22:00(夜晚),以你電腦的時區為準。天空顯示的是上次同步的時間,所以只有在同步執行時才會改變。沒有執行 `tokenfire schedule on` 的話,會維持上次手動同步時的天空。GitHub 的圖片快取也可能帶來額外的延遲。

</details>

<details>
<summary><strong>不小心刪掉了 gist。</strong></summary>
<br>

> 在終端機執行 `tokenfire sync`。排程執行不會建立 gist,所以需要你親自回答同意提示。gist ID 會改變,請用 `tokenfire snippet` 更新 README 中的 URL。

</details>

<details>
<summary><strong>找不到 <code>gh</code>,或驗證失敗。</strong></summary>
<br>

> 安裝 GitHub CLI 並執行 `gh auth login --scopes gist`。tokenfire 會在 `PATH` 中尋找 `gh`,找不到時會尋找常見的安裝資料夾(Homebrew、`/usr/bin`、`C:\Program Files\GitHub CLI`、Scoop)。

</details>

<details>
<summary><strong>紀錄檔在其他資料夾。</strong></summary>
<br>

> 設定各工具本身使用的環境變數 `CLAUDE_CONFIG_DIR` 或 `CODEX_HOME`。

</details>

<details>
<summary><strong>更新後累計總量變多了。</strong></summary>
<br>

> 從 1.2.0 起，tokenfire 也會讀取舊格式的 Codex 紀錄和壓縮為 `.jsonl.zst` 的日誌，並且同一個工作階段只計算一次。因此更新後第一次同步時，累計總量和等級可能會上升，這是正常現象。

</details>

<details>
<summary><strong>可以只用 compact 徽章嗎?</strong></summary>
<br>

> 可以。每次都會上傳所有主題,要顯示哪一個由你的 README 決定。

</details>

<details>
<summary><strong>可以變更 CLI 訊息的語言嗎?</strong></summary>
<br>

> tokenfire 會依系統語言(Linux 上是 `LANG` 等相關變數)輸出韓文或英文,其他語言一律使用英文。在 Windows 上,除非你自己指定,否則輸出英文。想自己指定的話,請設定 `TOKENFIRE_LANG=en` 或 `TOKENFIRE_LANG=ko`。排程執行會沿用上次手動執行時的語言。徽章一律是英文。

</details>

## 解除安裝

```sh
tokenfire schedule off
brew uninstall tokenfire     # Homebrew
scoop uninstall tokenfire    # Scoop
rm ~/.local/bin/tokenfire    # 安裝指令碼
cargo uninstall tokenfire    # Cargo 或從原始碼建置
rm -rf ~/.tokenfire
```

只執行你所用方式對應的那一行。

接著到 [gist.github.com](https://gist.github.com/) 刪除那兩個 gist,並從 README 移除程式碼片段。

## 參與貢獻

歡迎回報 bug 與提交 pull request。請參閱 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 授權

你可以任選以下兩種授權之一:

- Apache License, Version 2.0([LICENSE-APACHE](LICENSE-APACHE))
- MIT license([LICENSE-MIT](LICENSE-MIT))

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <img alt="tokenfire 吉祥物 TOCHI 和 BURNIE" src="assets/readme/hero-light.svg" width="320">
  </picture>
</p>

<p align="center">
  <img alt="TOKENFIRE" src="assets/readme/logo-light.svg#gh-light-mode-only" width="420">
  <img alt="TOKENFIRE" src="assets/readme/logo-dark.svg#gh-dark-mode-only" width="420">
</p>

<h1 align="center">tokenfire</h1>

<p align="center">
  <strong>把你的 AI 编程 token 用量,变成 GitHub 个人主页上会动的像素徽章。</strong>
  <br>
  从本机的 Claude Code 和 Codex 日志中统计 token。<strong>无需服务器,零成本。</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/No%20Server-No%20Cost-e8590c?labelColor=333333" alt="No Server, No Cost">
  <a href="https://github.com/keemtj/tokenfire/releases/latest"><img src="https://img.shields.io/github/v/release/keemtj/tokenfire?label=version&color=e8590c&labelColor=333333" alt="Latest version"></a>
  <a href="#许可证"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-666666?labelColor=333333" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-666666?labelColor=333333" alt="Platform: macOS, Linux, Windows">
  <a href="https://github.com/keemtj/tokenfire/stargazers"><img src="https://img.shields.io/github/stars/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub stars"></a>
  <a href="https://github.com/keemtj/tokenfire/forks"><img src="https://img.shields.io/github/forks/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub forks"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ko.md">한국어</a> · <a href="README.ja.md">日本語</a> · <strong>简体中文</strong> · <a href="README.zh-TW.md">繁體中文</a>
  <br>
  <a href="#快速开始">快速开始</a> ·
  <a href="#效果展示">效果展示</a> ·
  <a href="#添加到个人主页-readme">添加到 README</a> ·
  <a href="#常见问题与故障排除">常见问题</a>
</p>

<p align="center">
  <img alt="作者真实的 tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-light.svg#gh-light-mode-only">
  <img alt="作者真实的 tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-dark.svg#gh-dark-mode-only">
</p>

- 从本机留存的 **Claude Code** 和 **Codex** 日志中统计 token。
- 累计 token 增加时,吉祥物会经历 **11 个等级**的成长。
- **无需服务器,零成本。** 徽章存放在你自己的 GitHub gist 中,每天更新四次。
- **动态徽章**会随时段变化:黎明、白天、黄昏和夜晚。
- 提示词、代码和文件路径绝不会离开你的电脑。具体上传了什么,请看[隐私](#隐私)。

*最上方的卡片是作者的真实徽章,每天更新四次。下方的效果展示使用示例数据。*

> 本译文基于英文版。如有出入,以[英文版](README.md)为准。

## 目录

- [效果展示](#效果展示)
- [快速开始](#快速开始)
- [安装](#安装)
- [生成徽章](#生成徽章)
- [添加到个人主页 README](#添加到个人主页-readme)
- [自动同步](#自动同步)
- [等级](#等级)
- [命令](#命令)
- [隐私](#隐私)
- [常见问题与故障排除](#常见问题与故障排除)
- [卸载](#卸载)
- [参与贡献](#参与贡献)
- [许可证](#许可证)

## 效果展示

共有四种主题,每种都有浅色和深色两个版本。每次同步都会上传全部四种,所以只需修改一个 URL 就能随时切换主题。

下面的图片按彼此真实的尺寸比例显示。

**`scene-card`**(846×225):吉祥物、一年的每日使用记录和连续使用天数

<img alt="scene-card" src="assets/readme/scene-card-burnie-light.svg" width="761">

**`compact`**(336×64):小巧的单行徽章

<img alt="compact" src="assets/readme/compact-tochi-light.svg" width="302">

**`kiln-gauge`**(448×146):距离下一等级的进度

<img alt="kiln-gauge" src="assets/readme/kiln-gauge-burnie-light.svg" width="403">

**`achievement-card`**(504×174):等级、累计量和连续使用印章

<img alt="achievement-card" src="assets/readme/achievement-card-burnie-light.svg" width="454">

### 动态徽章

每种主题还有一个**动态**版本的文件(`<theme>-dynamic.svg`)。它的天空会按照上次同步的时间变化,时间以你电脑的时区为准。

| 黎明(06–12) | 白天(12–18) |
|:---:|:---:|
| <img alt="scene-card at dawn" src="assets/readme/dynamic-dawn.svg" width="400"> | <img alt="scene-card in the day" src="assets/readme/dynamic-day.svg" width="400"> |
| **黄昏(18–22)** | **夜晚(22–06)** |
| <img alt="scene-card at dusk" src="assets/readme/dynamic-dusk.svg" width="400"> | <img alt="scene-card at night" src="assets/readme/dynamic-night.svg" width="400"> |

普通的浅色和深色文件分别使用白天和夜晚的天空,因此它们跟随 GitHub 的浅色和深色模式,而不是时段。

### 吉祥物

二选一。**TOCHI**(默认)是橙色火焰男孩,**BURNIE** 是戴着蝴蝶结的粉彩色火焰女孩。

<img alt="从 Lv.0 到 Lv.10 的 TOCHI 和 BURNIE" src="assets/readme/mascots.svg">

## 快速开始

```sh
# 1. 在 macOS 或 Linux 上使用 Homebrew 安装(会同时安装 GitHub CLI)
#    使用 Windows,或者没有 Homebrew?请看下面的“安装”。
brew install keemtj/tap/tokenfire

# 2. 以 gist 权限登录 GitHub
gh auth login --scopes gist

# 3. 本地预览,不会上传任何内容
tokenfire sync --dry-run

# 4. 创建 gist 并获取 README 代码片段
tokenfire sync

# 5. 每天自动更新四次
tokenfire schedule on
```

把第 4 步得到的代码片段粘贴到个人主页 README 中即可。

## 安装

### 环境要求

| 项目 | 用途 |
|------|------|
| **macOS、Linux&nbsp;或&nbsp;Windows** | macOS 11 或更高版本,x86_64 或 arm64 的 Linux(包括 WSL),x86_64 的 Windows 10/11。 |
| **GitHub&nbsp;CLI**&nbsp;(<code>gh</code>) | 每次上传时向 `gh` 获取 token,并且从不保存 token。使用 Homebrew 和 Scoop 时会自动安装。使用其他方式时需要自行安装([cli.github.com](https://cli.github.com/))。 |
| **Claude&nbsp;Code**&nbsp;/&nbsp;**Codex** | 用量日志的来源。请把 tokenfire 安装在它们运行的地方。如果你在 WSL 中使用它们,也要把 tokenfire 安装在 WSL 中。 |

### 选择安装方式

| 方式 | 需要 | 自动安装 `gh` | 适合 |
|------|------|:-------------:|------|
| [Homebrew](#homebrew推荐)(推荐) | macOS 或 Linux 上的 [Homebrew](https://brew.sh/) | 是 | macOS 和 Linux 上的大多数人。无需 Rust。 |
| [Scoop](#scoopwindows) | Windows 上的 [Scoop](https://scoop.sh/) | 是 | Windows(PowerShell、命令提示符或 Git Bash) |
| [安装脚本](#安装脚本linux-和-macos) | `curl` | 否 | 没有 Homebrew 的 Linux |
| [Cargo](#cargo) | Rust([rustup.rs](https://rustup.rs/)) | 否 | 已经在用 Rust 的人 |
| [从源码构建](#从源码构建) | Rust 和 Git | 否 | 贡献者 |

只使用一种方式。下面按方式列出了安装、更新和卸载的命令。更新之后运行一次 `tokenfire sync`。它会上传新设计的徽章,如果定时有变化也会一并更新。README 代码片段无需改动,可以继续使用。

#### Homebrew(推荐)

适用于 macOS 和 Linux(包括 WSL)。在 Linux 上需要 [Homebrew on Linux](https://docs.brew.sh/Homebrew-on-Linux)。

```sh
brew install keemtj/tap/tokenfire   # 安装(同时安装 gh)
brew upgrade tokenfire              # 更新
brew uninstall tokenfire            # 卸载
```

#### Scoop(Windows)

在 PowerShell 中运行。之后在 PowerShell、命令提示符和 Git Bash 中都可以使用 `tokenfire`。

```powershell
scoop bucket add keemtj https://github.com/keemtj/homebrew-tap
scoop install keemtj/tokenfire      # 安装(同时安装 gh)
scoop update tokenfire              # 更新
scoop uninstall tokenfire           # 卸载
```

#### 安装脚本(Linux 和 macOS)

下载最新版本,校验校验和,并把 `tokenfire` 放到 `~/.local/bin`。要更新时,再运行一次同一行命令。

```sh
curl -fsSL https://raw.githubusercontent.com/keemtj/tokenfire/main/install.sh | sh   # 安装或更新
rm ~/.local/bin/tokenfire                                                              # 卸载
```

设置 `TOKENFIRE_INSTALL_DIR` 可以安装到其他位置,设置 `TOKENFIRE_VERSION=1.3.0` 可以指定版本。`gh` 需要自行安装([cli.github.com](https://cli.github.com/))。

#### Cargo

```sh
cargo install tokenfire             # 安装(然后从 cli.github.com 安装 gh)
cargo install tokenfire --force     # 更新
cargo uninstall tokenfire           # 卸载
```

#### 从源码构建

```sh
git clone https://github.com/keemtj/tokenfire.git
cd tokenfire
cargo install --path crates/tokenfire            # 安装
git pull && cargo install --path crates/tokenfire --force   # 更新
cargo uninstall tokenfire                        # 卸载
```

#### 切换安装方式

先卸载旧的,再用新方式安装,并运行一次 `tokenfire schedule on`,让定时同步指向新安装的版本。例如从 Cargo 切换到 Homebrew:

```sh
cargo uninstall tokenfire
brew install keemtj/tap/tokenfire
tokenfire schedule on
```

用 `which tokenfire`(Windows 上用 `where tokenfire`)和 `tokenfire --version` 可以确认当前运行的是哪一个。

### 登录 GitHub

```sh
gh auth login --scopes gist
```

如果已经登录,用 `gh auth refresh --scopes gist` 补充 gist 权限即可。

## 生成徽章

### 1. 选择吉祥物(可选)

```sh
tokenfire mascot burnie   # 或 tokenfire mascot tochi(默认)
```

### 2. 本地预览

```sh
tokenfire sync --dry-run --out ./tokenfire-preview
```

读取日志,并把所有徽章和 `profile.json` 写入 `./tokenfire-preview`。用浏览器打开 SVG 文件查看即可。不会创建或修改任何 gist。

### 3. 创建 gist

第一次运行会询问你是否同意,所以请在终端中直接运行:

```sh
tokenfire sync
```

tokenfire 会在你的账号下创建两个 gist:

| gist | 可见性 | 内容 |
|------|--------|------|
| 徽章&nbsp;gist | **公开** | 8 个主题 SVG、4 个动态 SVG、4 个旧文件名别名、`profile.json` |
| 账本&nbsp;gist | secret(不在列表中显示) | 账本:按日期和模型统计的 token 数、随机生成的设备 ID、UTC 时差。用于备份历史记录。 |

最后会输出可粘贴到 README 的代码片段。

> 已经同意过一次、想用脚本运行?`tokenfire sync --yes` 可以不经询问直接允许创建公开 gist。

## 添加到个人主页 README

个人主页 README 是与你的用户名同名的仓库(`<you>/<you>`)中的 `README.md`。如果还没有,请按照 [GitHub 文档](https://docs.github.com/zh/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme)创建。

输出你想要的主题的代码片段:

```sh
tokenfire snippet                          # scene card
tokenfire snippet --theme compact
tokenfire snippet --theme kiln-gauge
tokenfire snippet --theme achievement-card
tokenfire snippet --dynamic                # 一个动态徽章(见下文)
```

输出如下。GitHub 在浅色模式下显示第一行,在深色模式下显示第二行,访客点击徽章会跳转到 tokenfire 仓库。

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-light.svg#gh-light-mode-only)](https://github.com/keemtj/tokenfire)
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dark.svg#gh-dark-mode-only)](https://github.com/keemtj/tokenfire)
```

更喜欢随时段变化的徽章?`tokenfire snippet --dynamic` 只会输出一行:

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dynamic.svg)](https://github.com/keemtj/tokenfire)
```

以后想换主题,只要把 URL 中的 `scene-card` 换成其他主题名即可,无需重新同步。

小提示:

- URL 中不要带提交哈希,保持 `/raw/<文件名>` 的形式,这样徽章始终指向最新版本。
- 保留 `#gh-light-mode-only` 和 `#gh-dark-mode-only` 结尾。去掉的话,访客会同时看到两张图片。
- 想显示得小一些,可以改用 HTML 标签,例如 `<img src="…/scene-card-light.svg#gh-light-mode-only" width="420">`。
- alt 文字固定为粘贴时的值。需要新值时,重新运行 `tokenfire snippet` 即可。
- 1.0 版本的代码片段(使用 `<picture>`)仍然可以正常使用。

## 自动同步

```sh
tokenfire schedule on
```

这会每天在 06:00、12:00、18:00 和 22:00 运行四次 `tokenfire sync --non-interactive`。这些正是动态徽章的天空切换的时间。如果其中某个时间电脑处于睡眠或关机状态,会在恢复后运行。如果网络还没准备好,会在 30 秒、2 分钟和 5 分钟后重试。定时任务不会询问任何问题,也不会新建 gist,只会更新已有的 gist。

| 系统 | 注册方式 | 检查方法 |
|------|----------|----------|
| macOS | launchd(`~/Library/LaunchAgents/local.tokenfire.sync.plist`) | `launchctl list \| grep tokenfire` |
| Linux | systemd 用户定时器(`~/.config/systemd/user/tokenfire-sync.timer`)。没有 systemd 时,在 crontab 中加一行。 | `systemctl --user list-timers tokenfire-sync.timer` 或 `crontab -l` |
| Windows | 任务计划程序(任务名 `tokenfire-sync`) | `schtasks /Query /TN tokenfire-sync` |

在所有系统上,日志都在 `~/.tokenfire/logs/sync.log`,下一次运行时间可以用 `tokenfire status` 查看。

- **WSL:** 有些环境关闭了 systemd。这时如果装有 cron,tokenfire 会使用 cron。两者都没有时,`tokenfire schedule on` 会说明如何开启 systemd(在 `/etc/wsl.conf` 的 `[boot]` 下写 `systemd=true`,然后运行 `wsl --shutdown`)。WSL 只在打开时才会运行,所以关闭期间错过的运行会在下次启动时补上。
- **Windows:** 定时同步开始时,控制台窗口可能会闪一下。

从 1.0 升级?在终端中运行一次 `tokenfire sync`(或再次运行 `tokenfire schedule on`),旧的 04:00 定时就会改为新的时间。

关闭时运行 `tokenfire schedule off`。

**有多台电脑?** 目前一个徽章只包含一台电脑的用量。把多台电脑的用量合并到一个徽章的功能正在计划中。

## 等级

等级由累计 token 总量决定:输入、输出和缓存 token 全部相加,并合计 Claude Code 与 Codex 的用量。

| 等级 | 阶段 | 累计 token |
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

阈值可能会在今后的版本中调整。

> 徽章上的数字是根据本地日志计算的估算值,可能与实际计费量不同。详情见[常见问题](#常见问题与故障排除)。

**连续使用天数**是截至今天(如果今天还没用过,则截至昨天)不间断使用的天数。achievement card 上的印章显示已达到的最高里程碑:1、3、7、14、21、30、60、90、180 或 365 天。

## 命令

| 命令 | 作用 |
|------|------|
| <code>tokenfire&nbsp;sync</code> | 收集日志、绘制徽章并更新 gist |
| <code>tokenfire&nbsp;sync&nbsp;--dry-run</code> | 只在本地计算和绘制,不碰 gist |
| `tokenfire sync --out <DIR>` | 把徽章和 `profile.json` 保存到该文件夹(正式同步的默认位置:`~/.tokenfire/out`) |
| <code>tokenfire&nbsp;sync&nbsp;--yes</code> | 不经询问直接允许创建公开 gist |
| `tokenfire sync --non-interactive` | 用于定时运行。不询问任何问题,也不创建 gist |
| <code>tokenfire&nbsp;status</code> | 显示吉祥物、等级、累计量、上次同步时间以及是否已关联 gist |
| `tokenfire snippet [--theme <THEME>] [--dynamic]` | 输出 README 代码片段。主题:`scene-card`、`compact`、`kiln-gauge`、`achievement-card`。`--dynamic` 输出随时段变化的徽章 |
| `tokenfire mascot <tochi\|burnie>` | 更改下次同步使用的吉祥物 |
| `tokenfire import-stats --force` | 重新导入 Claude Code 统计快照(见常见问题) |
| `tokenfire schedule on` / `off` | 开启或关闭定时同步(06:00、12:00、18:00、22:00) |

### 徽章 gist 中的文件

| 文件 | 内容 |
|------|------|
| `scene-card-light.svg`, `scene-card-dark.svg` | scene card |
| `compact-light.svg`, `compact-dark.svg` | compact 徽章 |
| `kiln-gauge-light.svg`, `kiln-gauge-dark.svg` | kiln gauge |
| `achievement-card-light.svg`, `achievement-card-dark.svg` | achievement card |
| `card-light.svg`, `card-dark.svg` | 与 scene card 相同(兼容旧代码片段) |
| `badge-light.svg`, `badge-dark.svg` | 与 compact 相同(兼容旧代码片段) |
| `scene-card-dynamic.svg`, `compact-dynamic.svg`, `kiln-gauge-dynamic.svg`, `achievement-card-dynamic.svg` | 动态徽章。天空跟随上次同步的时间 |
| `profile.json` | `level`、`mascot`、`stage_name`、`total_tokens`、`updated_at`、`sky` |

## 隐私

```mermaid
flowchart TD
    logs["Claude Code / Codex 日志<br/>~/.claude · ~/.codex"] -->|只提取 token 数| local["你的电脑<br/>~/.tokenfire"]
    local --> pub["公开 gist<br/>徽章 · profile.json<br/><i>任何人可见</i>"]
    local --> sec["secret gist<br/>按日期和模型统计的 token 数 · 设备 ID · UTC 时差<br/><i>知道 URL 的人</i>"]
    logs -.-x|不会上传| nx["提示词 · 回复 · 代码<br/>文件名 · 项目路径"]
```

- GitHub token 在上传时通过 `gh auth token` 获取,从不写入磁盘。
- secret gist 不会出现在列表中,但知道 URL 的任何人都能读取。
- 第一次运行 `tokenfire sync` 时,会在创建任何内容之前先征求你的同意。
- 本地数据保存在 `~/.tokenfire`(可用 `TOKENFIRE_HOME` 修改)。

## 常见问题与故障排除

<details>
<summary><strong>个人主页上的徽章没有变化。</strong></summary>
<br>

> GitHub 会缓存个人主页上的图片,新徽章可能要过几个小时才会显示。直接打开 gist 的 raw URL 可以看到最新文件。如果那里也是旧的,请检查 `~/.tokenfire/logs/sync.log` 并运行 `tokenfire status`。

</details>

<details>
<summary><strong>累计量看起来比账单大。</strong></summary>
<br>

> Claude Code 会在一段时间后删除旧的会话日志。为了保留更早的历史,tokenfire 会一次性导入 `~/.claude/stats-cache.json`。这个文件统计的数量可能多于实际计费的响应。另外缓存 token 也会计入,而它通常占最大比例。

</details>

<details>
<summary><strong>动态徽章什么时候变化?</strong></summary>
<br>

> 在每次定时同步时变化:06:00(黎明)、12:00(白天)、18:00(黄昏)和 22:00(夜晚),时间以你电脑的时区为准。天空显示的是上次同步的时间,所以只有运行同步时才会变化。如果没有运行 `tokenfire schedule on`,会一直保持上次手动同步时的天空。GitHub 的图片缓存也可能带来额外的延迟。

</details>

<details>
<summary><strong>不小心删除了 gist。</strong></summary>
<br>

> 在终端中运行 `tokenfire sync`。定时任务不会创建 gist,所以需要你亲自回答同意提示。gist ID 会改变,请用 `tokenfire snippet` 更新 README 中的 URL。

</details>

<details>
<summary><strong>找不到 <code>gh</code>,或认证失败。</strong></summary>
<br>

> 安装 GitHub CLI 并运行 `gh auth login --scopes gist`。tokenfire 会在 `PATH` 中查找 `gh`,找不到时会查找常见的安装目录(Homebrew、`/usr/bin`、`C:\Program Files\GitHub CLI`、Scoop)。

</details>

<details>
<summary><strong>日志在其他文件夹。</strong></summary>
<br>

> 设置各工具自己使用的环境变量 `CLAUDE_CONFIG_DIR` 或 `CODEX_HOME`。

</details>

<details>
<summary><strong>更新后累计总量变多了。</strong></summary>
<br>

> 从 1.2.0 起，tokenfire 也会读取旧格式的 Codex 记录和压缩为 `.jsonl.zst` 的日志，并且同一会话只计算一次。因此更新后首次同步时，累计总量和等级可能会上升，这是正常现象。

</details>

<details>
<summary><strong>可以只用 compact 徽章吗?</strong></summary>
<br>

> 可以。每次都会上传所有主题,显示哪一个由你的 README 决定。

</details>

<details>
<summary><strong>可以更改 CLI 消息的语言吗?</strong></summary>
<br>

> tokenfire 会根据系统语言(Linux 上是 `LANG` 等相关变量)输出韩语或英语,其他语言则输出英语。在 Windows 上,除非你自己指定,否则输出英语。想自己指定时,请设置 `TOKENFIRE_LANG=en` 或 `TOKENFIRE_LANG=ko`。定时任务使用上次手动运行时的语言。徽章始终是英文。

</details>

## 卸载

```sh
tokenfire schedule off
brew uninstall tokenfire     # Homebrew
scoop uninstall tokenfire    # Scoop
rm ~/.local/bin/tokenfire    # 安装脚本
cargo uninstall tokenfire    # Cargo 或从源码构建
rm -rf ~/.tokenfire
```

只运行你所用方式对应的那一行。

然后在 [gist.github.com](https://gist.github.com/) 删除那两个 gist,并从 README 中移除代码片段。

## 参与贡献

欢迎提交 bug 报告和 pull request。请参阅 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

你可以任选以下两种许可证之一:

- Apache License, Version 2.0([LICENSE-APACHE](LICENSE-APACHE))
- MIT license([LICENSE-MIT](LICENSE-MIT))

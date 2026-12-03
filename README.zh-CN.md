<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <img alt="tokenfire 吉祥物 TOCHI 和 BURNIE" src="assets/readme/hero-light.svg" width="320">
  </picture>
</p>

<h1 align="center">tokenfire</h1>

<p align="center">
  <strong>把你的 AI 编程 token 用量,变成 GitHub 个人主页上会动的像素徽章。</strong>
  <br>
  从本机的 Claude Code 和 Codex 日志中统计 token。<strong>无需服务器,零成本。</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/No%20Server-No%20Cost-e8590c?labelColor=333333" alt="No Server, No Cost">
  <a href="https://github.com/keemtj/tokenfire/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/keemtj/tokenfire/ci.yml?branch=main&label=CI&labelColor=333333" alt="CI status"></a>
  <a href="#许可证"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-666666?labelColor=333333" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS-666666?labelColor=333333" alt="Platform: macOS">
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
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-dark.svg">
    <img alt="作者真实的 tokenfire scene card(每天更新)" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-light.svg">
  </picture>
</p>

- 从本机留存的 **Claude Code** 和 **Codex** 日志中统计 token。
- 累计 token 增加时,吉祥物会经历 **11 个等级**的成长。
- **无需服务器,零成本。** 徽章存放在你自己的 GitHub gist 中,每天更新一次。
- 提示词、代码和文件路径绝不会离开你的电脑。具体上传了什么,请看[隐私](#隐私)。

*最上方的卡片是作者的真实徽章,每天更新。下方的效果展示使用示例数据。*

> 本译文基于英文版。如有出入,以[英文版](README.md)为准。

## 目录

- [效果展示](#效果展示)
- [快速开始](#快速开始)
- [安装](#安装)
- [生成徽章](#生成徽章)
- [添加到个人主页 README](#添加到个人主页-readme)
- [每日自动同步](#每日自动同步)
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

### 吉祥物

二选一。**TOCHI**(默认)是橙色火焰男孩,**BURNIE** 是戴着蝴蝶结的粉彩色火焰女孩。

<img alt="从 Lv.0 到 Lv.10 的 TOCHI 和 BURNIE" src="assets/readme/mascots.svg">

## 快速开始

```sh
# 1. 安装(需要 Rust 和 GitHub CLI)
cargo install --git https://github.com/keemtj/tokenfire tokenfire

# 2. 以 gist 权限登录 GitHub
gh auth login --scopes gist

# 3. 本地预览,不会上传任何内容
tokenfire sync --dry-run

# 4. 创建 gist 并获取 README 代码片段
tokenfire sync

# 5. 每天 04:00 自动更新(macOS)
tokenfire schedule on
```

把第 4 步得到的代码片段粘贴到个人主页 README 中即可。

## 安装

### 环境要求

| 项目 | 用途 |
|------|------|
| **macOS** | 每日自动同步使用 launchd。手动运行 `tokenfire sync` 在能编译 CLI 的系统上都可以,但目前只在 macOS 上测试过。 |
| **Rust**&nbsp;(<code>cargo</code>) | 用于编译 tokenfire。从 [rustup.rs](https://rustup.rs/) 安装。 |
| **GitHub&nbsp;CLI**&nbsp;(<code>gh</code>) | 每次上传时向 `gh` 获取 token,并且从不保存 token。从 [cli.github.com](https://cli.github.com/) 安装。 |
| **Claude&nbsp;Code**&nbsp;/&nbsp;**Codex** | 用量日志的来源。 |

### 安装 CLI

```sh
cargo install --git https://github.com/keemtj/tokenfire tokenfire
tokenfire --version
```

也可以克隆仓库后自行编译:

```sh
git clone https://github.com/keemtj/tokenfire.git
cd tokenfire
cargo install --path crates/tokenfire
```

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
| 徽章&nbsp;gist | **公开** | 8 个主题 SVG、4 个旧文件名别名、`profile.json` |
| 账本&nbsp;gist | secret(不在列表中显示) | 账本:按日期和模型统计的 token 数、随机生成的设备 ID、UTC 时差。用于备份历史记录。 |

最后会输出可粘贴到 README 的 `<picture>` 代码片段。

> 已经同意过一次、想用脚本运行?`tokenfire sync --yes` 可以不经询问直接允许创建公开 gist。

## 添加到个人主页 README

个人主页 README 是与你的用户名同名的仓库(`<you>/<you>`)中的 `README.md`。如果还没有,请按照 [GitHub 文档](https://docs.github.com/zh/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme)创建。

输出你想要的主题的代码片段:

```sh
tokenfire snippet                          # scene card 和 compact(旧文件名)
tokenfire snippet --theme scene-card
tokenfire snippet --theme compact
tokenfire snippet --theme kiln-gauge
tokenfire snippet --theme achievement-card
```

输出如下。借助 `<picture>` 标签,使用 GitHub 深色模式的访客会看到深色徽章。

```html
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dark.svg">
  <img alt="tokenfire: Lv.6 Beaconfire, 85,947,277,800 tokens burned" src="https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-light.svg">
</picture>
```

以后想换主题,只要把两个 URL 中的 `scene-card` 换成其他主题名即可,无需重新同步。

小提示:

- URL 中不要带提交哈希,保持 `/raw/<文件名>` 的形式,这样徽章始终指向最新版本。
- 想显示得小一些,可以给 `<img>` 标签加上 `width="420"`。
- `alt` 文字固定为粘贴时的值。需要新值时,重新运行 `tokenfire snippet` 即可。

## 每日自动同步

```sh
tokenfire schedule on
```

这会在 launchd 中注册一个任务,每天 04:00 运行 `tokenfire sync --non-interactive`。如果那时 Mac 处于睡眠状态,会在唤醒后运行。定时任务不会询问任何问题,也不会新建 gist,只会更新已有的 gist。

检查方法:

```sh
launchctl list | grep tokenfire
tail ~/.tokenfire/logs/sync.log
tokenfire status
```

关闭时运行 `tokenfire schedule off`。

**有多台电脑?** 目前一个徽章只包含一台电脑的用量。把多台电脑的用量合并到一个徽章的功能正在计划中。

**Linux 或 Windows?** 目前还没有内置的自动同步。你可以用 cron 或任务计划程序运行 `tokenfire sync --non-interactive`,但这些平台尚未经过测试。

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

在 1.0 之前,阈值可能会调整。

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
| `tokenfire snippet [--theme <THEME>]` | 输出 README 代码片段。主题:`scene-card`、`compact`、`kiln-gauge`、`achievement-card` |
| `tokenfire mascot <tochi\|burnie>` | 更改下次同步使用的吉祥物 |
| `tokenfire import-stats --force` | 重新导入 Claude Code 统计快照(见常见问题) |
| `tokenfire schedule on` / `off` | 开启或关闭每天 04:00 的自动同步(macOS) |

### 徽章 gist 中的文件

| 文件 | 内容 |
|------|------|
| `scene-card-light.svg`, `scene-card-dark.svg` | scene card |
| `compact-light.svg`, `compact-dark.svg` | compact 徽章 |
| `kiln-gauge-light.svg`, `kiln-gauge-dark.svg` | kiln gauge |
| `achievement-card-light.svg`, `achievement-card-dark.svg` | achievement card |
| `card-light.svg`, `card-dark.svg` | 与 scene card 相同(兼容旧代码片段) |
| `badge-light.svg`, `badge-dark.svg` | 与 compact 相同(兼容旧代码片段) |
| `profile.json` | `level`、`mascot`、`stage_name`、`total_tokens`、`updated_at` |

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
<summary><strong>不小心删除了 gist。</strong></summary>
<br>

> 在终端中运行 `tokenfire sync`。定时任务不会创建 gist,所以需要你亲自回答同意提示。gist ID 会改变,请用 `tokenfire snippet` 更新 README 中的 URL。

</details>

<details>
<summary><strong>找不到 <code>gh</code>,或认证失败。</strong></summary>
<br>

> 安装 GitHub CLI 并运行 `gh auth login --scopes gist`。tokenfire 会在 `PATH` 中查找 `gh`,找不到时使用 `/opt/homebrew/bin/gh`。

</details>

<details>
<summary><strong>日志在其他文件夹。</strong></summary>
<br>

> 设置各工具自己使用的环境变量 `CLAUDE_CONFIG_DIR` 或 `CODEX_HOME`。

</details>

<details>
<summary><strong>可以只用 compact 徽章吗?</strong></summary>
<br>

> 可以。每次都会上传所有主题,显示哪一个由你的 README 决定。

</details>

<details>
<summary><strong>为什么 CLI 输出是韩语?</strong></summary>
<br>

> 第一个版本是作者为自己使用而做的。计划支持英文消息。

</details>

## 卸载

```sh
tokenfire schedule off
cargo uninstall tokenfire
rm -rf ~/.tokenfire
```

然后在 [gist.github.com](https://gist.github.com/) 删除那两个 gist,并从 README 中移除代码片段。

## 参与贡献

欢迎提交 bug 报告和 pull request。请参阅 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

你可以任选以下两种许可证之一:

- Apache License, Version 2.0([LICENSE-APACHE](LICENSE-APACHE))
- MIT license([LICENSE-MIT](LICENSE-MIT))

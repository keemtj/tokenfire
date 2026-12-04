<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <img alt="tokenfire のマスコット TOCHI と BURNIE" src="assets/readme/hero-light.svg" width="320">
  </picture>
</p>

<p align="center">
  <img alt="TOKENFIRE" src="assets/readme/logo-light.svg#gh-light-mode-only" width="420">
  <img alt="TOKENFIRE" src="assets/readme/logo-dark.svg#gh-dark-mode-only" width="420">
</p>

<h1 align="center">tokenfire</h1>

<p align="center">
  <strong>AI コーディングのトークン使用量を、GitHub プロフィール用の動くドット絵バッジに。</strong>
  <br>
  手元の Claude Code と Codex のログからトークンを数えます。<strong>サーバー不要、費用ゼロ。</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/No%20Server-No%20Cost-e8590c?labelColor=333333" alt="No Server, No Cost">
  <a href="https://github.com/keemtj/tokenfire/releases/latest"><img src="https://img.shields.io/github/v/release/keemtj/tokenfire?label=version&color=e8590c&labelColor=333333" alt="Latest version"></a>
  <a href="#ライセンス"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-666666?labelColor=333333" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-666666?labelColor=333333" alt="Platform: macOS, Linux, Windows">
  <a href="https://github.com/keemtj/tokenfire/stargazers"><img src="https://img.shields.io/github/stars/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub stars"></a>
  <a href="https://github.com/keemtj/tokenfire/forks"><img src="https://img.shields.io/github/forks/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub forks"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ko.md">한국어</a> · <strong>日本語</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a>
  <br>
  <a href="#クイックスタート">クイックスタート</a> ·
  <a href="#ギャラリー">ギャラリー</a> ·
  <a href="#プロフィール-readme-に貼る">README に貼る</a> ·
  <a href="#faq-とトラブルシューティング">FAQ</a>
</p>

<p align="center">
  <img alt="作者の実際の tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-light.svg#gh-light-mode-only">
  <img alt="作者の実際の tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-dark.svg#gh-dark-mode-only">
</p>

- 手元に残っている **Claude Code** と **Codex** のログからトークンを数えます。
- 累計トークンが増えると、マスコットが **11 段階**で成長します。
- **サーバー不要、費用ゼロ。** バッジは自分の GitHub gist に置かれ、1 日 4 回更新されます。
- **ダイナミックバッジ**は時間帯に合わせて、夜明け・昼・夕暮れ・夜と変わります。
- プロンプト、コード、ファイルパスがマシンの外に出ることはありません。アップロードされる内容は[プライバシー](#プライバシー)にまとめています。

*いちばん上のカードは作者の実際のバッジで、1 日 4 回更新されます。下のギャラリーはサンプルデータです。*

> 翻訳は英語版をもとにしています。内容が異なる場合は[英語版](README.md)が正です。

## 目次

- [ギャラリー](#ギャラリー)
- [クイックスタート](#クイックスタート)
- [インストール](#インストール)
- [バッジを作る](#バッジを作る)
- [プロフィール README に貼る](#プロフィール-readme-に貼る)
- [自動同期](#自動同期)
- [レベル](#レベル)
- [コマンド](#コマンド)
- [プライバシー](#プライバシー)
- [FAQ とトラブルシューティング](#faq-とトラブルシューティング)
- [アンインストール](#アンインストール)
- [コントリビュート](#コントリビュート)
- [ライセンス](#ライセンス)

## ギャラリー

テーマは 4 種類で、それぞれライトとダークがあります。同期のたびに 4 種類すべてをアップロードするので、URL を 1 つ変えるだけでいつでもテーマを切り替えられます。

下の画像は、互いの実際のサイズ比のまま表示しています。

**`scene-card`**(846×225):マスコット、1 年分の使用記録、連続使用日数

<img alt="scene-card" src="assets/readme/scene-card-burnie-light.svg" width="761">

**`compact`**(336×64):小さな 1 行バッジ

<img alt="compact" src="assets/readme/compact-tochi-light.svg" width="302">

**`kiln-gauge`**(448×146):次のレベルまでの進み具合

<img alt="kiln-gauge" src="assets/readme/kiln-gauge-burnie-light.svg" width="403">

**`achievement-card`**(504×174):レベル、累計、連続使用の印章

<img alt="achievement-card" src="assets/readme/achievement-card-burnie-light.svg" width="454">

### ダイナミックバッジ

どのテーマにも**ダイナミック**版のファイル(`<theme>-dynamic.svg`)があります。空の様子は、コンピューターのタイムゾーンでの最終同期の時刻に合わせて変わります。

| 夜明け(06–12) | 昼(12–18) |
|:---:|:---:|
| <img alt="scene-card at dawn" src="assets/readme/dynamic-dawn.svg" width="400"> | <img alt="scene-card in the day" src="assets/readme/dynamic-day.svg" width="400"> |
| **夕暮れ(18–22)** | **夜(22–06)** |
| <img alt="scene-card at dusk" src="assets/readme/dynamic-dusk.svg" width="400"> | <img alt="scene-card at night" src="assets/readme/dynamic-night.svg" width="400"> |

通常のライトとダークのファイルはそれぞれ昼の空と夜の空を使うので、時間帯ではなく GitHub のライトモード・ダークモードに合わせて切り替わります。

### マスコット

どちらか 1 つを選びます。**TOCHI**(トチ、デフォルト)はオレンジの炎の男の子、**BURNIE**(バーニー)はリボンをつけたパステルピンクの炎の女の子です。

<img alt="Lv.0 から Lv.10 までの TOCHI と BURNIE" src="assets/readme/mascots.svg">

## クイックスタート

```sh
# 1. macOS または Linux では Homebrew でインストール(GitHub CLI も一緒にインストールされます)
#    Windows の場合や Homebrew がない場合は、下の「インストール」を参照してください。
brew install keemtj/tap/tokenfire

# 2. gist 権限つきで GitHub にログイン
gh auth login --scopes gist

# 3. ローカルでプレビュー。何もアップロードしません。
tokenfire sync --dry-run

# 4. gist を作成して README 用スニペットを受け取る
tokenfire sync

# 5. 1 日 4 回自動更新
tokenfire schedule on
```

手順 4 のスニペットをプロフィール README に貼れば完了です。

## インストール

### 必要なもの

| 項目 | 理由 |
|------|------|
| **macOS、Linux&nbsp;または&nbsp;Windows** | macOS 11 以降、x86_64 または arm64 の Linux(WSL を含む)、x86_64 の Windows 10/11。 |
| **GitHub&nbsp;CLI**&nbsp;(<code>gh</code>) | アップロードのたびに `gh` からトークンを受け取り、トークンは保存しません。Homebrew と Scoop なら一緒にインストールされます。それ以外の方法では自分でインストールします([cli.github.com](https://cli.github.com/))。 |
| **Claude&nbsp;Code**&nbsp;/&nbsp;**Codex** | 使用量ログの読み取り元です。これらが動いている場所に tokenfire をインストールします。WSL の中で使う場合は、tokenfire も WSL の中にインストールします。 |

### インストール方法を選ぶ

| 方法 | 必要なもの | `gh` も入る | 向いている人 |
|------|-----------|:-----------:|--------------|
| [Homebrew](#homebrew推奨)(推奨) | macOS または Linux の [Homebrew](https://brew.sh/) | はい | macOS と Linux のほとんどの人。Rust は不要です。 |
| [Scoop](#scoopwindows) | Windows の [Scoop](https://scoop.sh/) | はい | Windows(PowerShell、コマンド プロンプト、Git Bash) |
| [インストールスクリプト](#インストールスクリプトlinux-と-macos) | `curl` | いいえ | Homebrew を使わない Linux |
| [Cargo](#cargo) | Rust([rustup.rs](https://rustup.rs/)) | いいえ | すでに Rust を使っている人 |
| [ソースからビルド](#ソースからビルド) | Rust と Git | いいえ | コントリビューター |

方法は 1 つだけ使ってください。以下に、方法ごとのインストール、アップデート、削除のコマンドをまとめています。アップデートしたあとは `tokenfire sync` を一度実行します。新しいデザインのバッジをアップロードし、予約が変わっていれば更新します。README 用スニペットはそのまま使えます。

#### Homebrew(推奨)

macOS と Linux(WSL を含む)で使えます。Linux では [Homebrew on Linux](https://docs.brew.sh/Homebrew-on-Linux) が必要です。

```sh
brew install keemtj/tap/tokenfire   # インストール(gh も一緒に入ります)
brew upgrade tokenfire              # アップデート
brew uninstall tokenfire            # 削除
```

#### Scoop(Windows)

PowerShell で実行します。そのあとは PowerShell、コマンド プロンプト、Git Bash のどれでも `tokenfire` が動きます。

```powershell
scoop bucket add keemtj https://github.com/keemtj/homebrew-tap
scoop install keemtj/tokenfire      # インストール(gh も一緒に入ります)
scoop update tokenfire              # アップデート
scoop uninstall tokenfire           # 削除
```

#### インストールスクリプト(Linux と macOS)

最新のリリースをダウンロードしてチェックサムを確認し、`tokenfire` を `~/.local/bin` に置きます。アップデートするときは同じ行をもう一度実行します。

```sh
curl -fsSL https://raw.githubusercontent.com/keemtj/tokenfire/main/install.sh | sh   # インストールまたはアップデート
rm ~/.local/bin/tokenfire                                                              # 削除
```

別の場所にインストールするには `TOKENFIRE_INSTALL_DIR` を、バージョンを選ぶには `TOKENFIRE_VERSION=1.3.0` を指定します。`gh` は自分でインストールします([cli.github.com](https://cli.github.com/))。

#### Cargo

```sh
cargo install tokenfire             # インストール(そのあと cli.github.com から gh を入手)
cargo install tokenfire --force     # アップデート
cargo uninstall tokenfire           # 削除
```

#### ソースからビルド

```sh
git clone https://github.com/keemtj/tokenfire.git
cd tokenfire
cargo install --path crates/tokenfire            # インストール
git pull && cargo install --path crates/tokenfire --force   # アップデート
cargo uninstall tokenfire                        # 削除
```

#### 方法を変える

古いほうを先に削除してから新しい方法でインストールし、`tokenfire schedule on` を一度実行して、予約が新しいほうを指すようにします。たとえば Cargo から Homebrew に移る場合は次のとおりです。

```sh
cargo uninstall tokenfire
brew install keemtj/tap/tokenfire
tokenfire schedule on
```

どちらが動いているかは `which tokenfire`(Windows では `where tokenfire`)と `tokenfire --version` で確認できます。

### GitHub へのログイン

```sh
gh auth login --scopes gist
```

すでにログイン済みなら、`gh auth refresh --scopes gist` で gist 権限だけを追加します。

## バッジを作る

### 1. マスコットを選ぶ(任意)

```sh
tokenfire mascot burnie   # または tokenfire mascot tochi(デフォルト)
```

### 2. ローカルでプレビュー

```sh
tokenfire sync --dry-run --out ./tokenfire-preview
```

ログを読み込み、すべてのバッジと `profile.json` を `./tokenfire-preview` に書き出します。SVG ファイルをブラウザで開いて確認してください。gist の作成や変更は一切しません。

### 3. gist を作成する

最初は同意を求める質問が出るので、ターミナルで直接実行します。

```sh
tokenfire sync
```

自分のアカウントに gist が 2 つ作られます。

| gist | 公開範囲 | 内容 |
|------|----------|------|
| バッジ&nbsp;gist | **公開** | テーマ SVG 8 枚、ダイナミック SVG 4 枚、旧ファイル名の別名 4 枚、`profile.json` |
| 台帳&nbsp;gist | secret(一覧に表示されない) | 台帳:日付別・モデル別のトークン数、ランダムなデバイス ID、UTC オフセット。履歴のバックアップです。 |

最後に README 用のスニペットを表示します。

> 一度同意したあとでスクリプトから実行したい場合は、`tokenfire sync --yes` で確認なしに公開 gist の作成を許可できます。

## プロフィール README に貼る

プロフィール README は、ユーザー名と同じ名前のリポジトリ(`<you>/<you>`)にある `README.md` です。まだない場合は [GitHub のドキュメント](https://docs.github.com/ja/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme)に従って作成します。

使いたいテーマのスニペットを表示します。

```sh
tokenfire snippet                          # scene card
tokenfire snippet --theme compact
tokenfire snippet --theme kiln-gauge
tokenfire snippet --theme achievement-card
tokenfire snippet --dynamic                # ダイナミックバッジ 1 つ(下記参照)
```

出力は次のようになります。GitHub はライトモードでは 1 行目を、ダークモードでは 2 行目を表示します。バッジをクリックすると tokenfire のリポジトリに移動します。

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-light.svg#gh-light-mode-only)](https://github.com/keemtj/tokenfire)
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dark.svg#gh-dark-mode-only)](https://github.com/keemtj/tokenfire)
```

時間帯に合わせて変わるバッジがよければ、`tokenfire snippet --dynamic` で 1 行だけのスニペットを表示できます。

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<you>/<gist-id>/raw/scene-card-dynamic.svg)](https://github.com/keemtj/tokenfire)
```

あとでテーマを変えるときは、URL の `scene-card` を別のテーマ名に置き換えるだけです。同期し直す必要はありません。

ヒント:

- URL にはコミットハッシュを入れず、`/raw/<ファイル名>` の形のままにします。そうすれば常に最新のバッジを指します。
- 末尾の `#gh-light-mode-only` と `#gh-dark-mode-only` は消さないでください。消すと両方の画像が表示されます。
- 小さく表示したいときは、HTML タグを使います。例:`<img src="…/scene-card-light.svg#gh-light-mode-only" width="420">`
- 代替テキストは貼り付けた時点の値で固定されます。新しい値がほしいときは `tokenfire snippet` を再実行します。
- バージョン 1.0 のスニペット(`<picture>` を使うもの)もそのまま使えます。

## 自動同期

```sh
tokenfire schedule on
```

これは 1 日 4 回、06:00、12:00、18:00、22:00 に `tokenfire sync --non-interactive` を実行します。これはダイナミックバッジの空が変わる時刻です。その時刻にコンピューターがスリープしていたり電源が切れていたりした場合は、復帰したときに実行されます。ネットワークの準備ができていなければ、30 秒後、2 分後、5 分後に再試行します。予約実行は何も質問せず、gist を新しく作ることもありません。既存の gist を更新するだけです。

| OS | 登録先 | 確認方法 |
|----|--------|----------|
| macOS | launchd(`~/Library/LaunchAgents/local.tokenfire.sync.plist`) | `launchctl list \| grep tokenfire` |
| Linux | systemd のユーザータイマー(`~/.config/systemd/user/tokenfire-sync.timer`)。systemd がない場合は crontab に 1 行追加します。 | `systemctl --user list-timers tokenfire-sync.timer` または `crontab -l` |
| Windows | タスク スケジューラ(タスク名 `tokenfire-sync`) | `schtasks /Query /TN tokenfire-sync` |

どの OS でも、ログは `~/.tokenfire/logs/sync.log` にあり、次の実行時刻は `tokenfire status` で確認できます。

- **WSL:** systemd が無効になっている環境もあります。その場合、tokenfire は cron がインストールされていれば cron を使います。どちらもなければ、`tokenfire schedule on` が systemd を有効にする方法(`/etc/wsl.conf` の `[boot]` に `systemd=true` を書き、そのあと `wsl --shutdown`)を案内します。WSL は開いている間しか動かないので、閉じていて実行できなかった分は、次に起動したときに実行されます。
- **Windows:** 予約同期が始まるときに、コンソール ウィンドウが一瞬表示されることがあります。

1.0 から更新しましたか? ターミナルで `tokenfire sync` を一度実行する(または `tokenfire schedule on` をもう一度実行する)と、以前の 04:00 の予約が新しい時刻に移ります。

止めるときは `tokenfire schedule off` を実行します。

**複数のコンピューターを使っている場合は?** 今のところ、1 つのバッジには 1 台分の使用量しか入りません。複数台の使用量を 1 つのバッジにまとめる機能は予定しています。

## レベル

レベルは累計トークンで決まります。入力・出力・キャッシュのトークンをすべて足し、Claude Code と Codex の使用量を合算します。

| レベル | 段階 | 累計トークン |
|------:|------|-------------:|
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

しきい値は今後のバージョンで調整されることがあります。

> バッジの数値はローカルログから計算した推定値で、実際の請求量とは異なる場合があります。詳しくは [FAQ](#faq-とトラブルシューティング) をご覧ください。

**連続使用日数**は、今日(今日まだ使っていなければ昨日)まで 1 日も欠かさず使った日数です。achievement card の印章には、到達した最も高い節目(1、3、7、14、21、30、60、90、180、365 日)が表示されます。

## コマンド

| コマンド | 内容 |
|----------|------|
| <code>tokenfire&nbsp;sync</code> | ログを集めてバッジを描き、gist を更新します |
| <code>tokenfire&nbsp;sync&nbsp;--dry-run</code> | ローカルで計算と描画だけを行い、gist には触れません |
| `tokenfire sync --out <DIR>` | バッジと `profile.json` をこのフォルダに保存します(通常の同期でのデフォルト:`~/.tokenfire/out`) |
| <code>tokenfire&nbsp;sync&nbsp;--yes</code> | 確認なしに公開 gist の作成を許可します |
| `tokenfire sync --non-interactive` | 予約実行用です。何も質問せず、gist を作りません |
| <code>tokenfire&nbsp;status</code> | マスコット、レベル、累計、最終同期、gist の連携状態を表示します |
| `tokenfire snippet [--theme <THEME>] [--dynamic]` | README 用スニペットを表示します。テーマ:`scene-card`、`compact`、`kiln-gauge`、`achievement-card`。`--dynamic` を付けると時間帯で変わるバッジを表示します |
| `tokenfire mascot <tochi\|burnie>` | 次回の同期から使うマスコットを変えます |
| `tokenfire import-stats --force` | Claude Code の統計スナップショットを取り込み直します(FAQ 参照) |
| `tokenfire schedule on` / `off` | 自動同期(06:00、12:00、18:00、22:00)をオン・オフします |

### バッジ gist に置かれるファイル

| ファイル | 内容 |
|----------|------|
| `scene-card-light.svg`, `scene-card-dark.svg` | scene card |
| `compact-light.svg`, `compact-dark.svg` | compact バッジ |
| `kiln-gauge-light.svg`, `kiln-gauge-dark.svg` | kiln gauge |
| `achievement-card-light.svg`, `achievement-card-dark.svg` | achievement card |
| `card-light.svg`, `card-dark.svg` | scene card と同じ(古いスニペット用) |
| `badge-light.svg`, `badge-dark.svg` | compact と同じ(古いスニペット用) |
| `scene-card-dynamic.svg`, `compact-dynamic.svg`, `kiln-gauge-dynamic.svg`, `achievement-card-dynamic.svg` | ダイナミックバッジ。空の様子が最終同期の時刻に合わせて変わります |
| `profile.json` | `level`、`mascot`、`stage_name`、`total_tokens`、`updated_at`、`sky` |

## プライバシー

```mermaid
flowchart TD
    logs["Claude Code / Codex のログ<br/>~/.claude · ~/.codex"] -->|トークン数だけを抽出| local["自分のコンピューター<br/>~/.tokenfire"]
    local --> pub["公開 gist<br/>バッジ · profile.json<br/><i>誰でも見られる</i>"]
    local --> sec["secret gist<br/>日付別・モデル別のトークン数 · デバイス ID · UTC オフセット<br/><i>URL を知っている人</i>"]
    logs -.-x|アップロードしない| nx["プロンプト · 応答 · コード<br/>ファイル名 · プロジェクトのパス"]
```

- GitHub のトークンはアップロード時に `gh auth token` から受け取り、ディスクには書き込みません。
- secret gist は一覧に表示されませんが、URL を知っている人は誰でも読めます。
- 初めて `tokenfire sync` を実行すると、何かを作る前に必ず確認します。
- ローカルデータは `~/.tokenfire` に保存します(`TOKENFIRE_HOME` で変更できます)。

## FAQ とトラブルシューティング

<details>
<summary><strong>プロフィールのバッジが変わりません。</strong></summary>
<br>

> GitHub はプロフィールページの画像をキャッシュするため、新しいバッジが表示されるまで数時間かかることがあります。gist の raw URL を直接開くと最新のファイルを確認できます。そちらも古い場合は、`~/.tokenfire/logs/sync.log` を確認し、`tokenfire status` を実行してください。

</details>

<details>
<summary><strong>累計が請求額より大きく見えます。</strong></summary>
<br>

> Claude Code は古いセッションログを一定期間で削除します。tokenfire はそれ以前の履歴を残すために `~/.claude/stats-cache.json` を一度だけ取り込みます。このファイルは実際に請求された応答より多く数えることがあります。また、キャッシュトークンも数えており、ふつうはこれがいちばん大きな割合を占めます。

</details>

<details>
<summary><strong>ダイナミックバッジはいつ変わりますか?</strong></summary>
<br>

> 予約同期のたびに変わります。コンピューターのタイムゾーンで 06:00(夜明け)、12:00(昼)、18:00(夕暮れ)、22:00(夜)です。空は最終同期の時刻を表すので、同期が実行されたときにだけ変わります。`tokenfire schedule on` を使っていない場合は、最後に手動で同期したときの空のままです。GitHub の画像キャッシュによって、さらに遅れることもあります。

</details>

<details>
<summary><strong>誤って gist を削除しました。</strong></summary>
<br>

> ターミナルで `tokenfire sync` を実行します。予約実行は gist を作らないので、同意の質問には自分で答える必要があります。gist ID が変わるので、`tokenfire snippet` で README の URL も更新してください。

</details>

<details>
<summary><strong><code>gh</code> が見つからない、または認証に失敗します。</strong></summary>
<br>

> GitHub CLI をインストールし、`gh auth login --scopes gist` を実行します。tokenfire は `PATH` から `gh` を探し、見つからなければ一般的なインストール先(Homebrew、`/usr/bin`、`C:\Program Files\GitHub CLI`、Scoop)を探します。

</details>

<details>
<summary><strong>ログが別のフォルダにあります。</strong></summary>
<br>

> それぞれのツールが使う環境変数 `CLAUDE_CONFIG_DIR` または `CODEX_HOME` を設定します。

</details>

<details>
<summary><strong>アップデートしたら累計が増えました。</strong></summary>
<br>

> 1.2.0 からは、古い形式で残っている Codex の記録と `.jsonl.zst` に圧縮されたログも読み込み、同じセッションは一度だけ数えます。そのため、アップデート後の最初の同期で累計とレベルが上がることがありますが、正常な動作です。

</details>

<details>
<summary><strong>compact バッジだけを使えますか?</strong></summary>
<br>

> はい。毎回すべてのテーマがアップロードされ、どれを見せるかは README で決まります。

</details>

<details>
<summary><strong>CLI のメッセージの言語は変えられますか?</strong></summary>
<br>

> tokenfire はシステムの言語(Linux では `LANG` などの環境変数)に合わせて韓国語か英語で表示し、それ以外の言語では英語で表示します。Windows では、自分で選ばない限り英語で表示します。自分で選ぶときは `TOKENFIRE_LANG=en` または `TOKENFIRE_LANG=ko` を設定します。予約実行では、最後に手動で実行したときの言語を使います。バッジは常に英語です。

</details>

## アンインストール

```sh
tokenfire schedule off
brew uninstall tokenfire     # Homebrew
scoop uninstall tokenfire    # Scoop
rm ~/.local/bin/tokenfire    # インストールスクリプト
cargo uninstall tokenfire    # Cargo またはソースからビルド
rm -rf ~/.tokenfire
```

使った方法に当たる行だけを実行してください。

そのあと [gist.github.com](https://gist.github.com/) で 2 つの gist を削除し、README からスニペットを外します。

## コントリビュート

バグ報告やプルリクエストを歓迎します。[CONTRIBUTING.md](CONTRIBUTING.md) をご覧ください。

## ライセンス

次のどちらかのライセンスを選んで利用できます。

- Apache License, Version 2.0([LICENSE-APACHE](LICENSE-APACHE))
- MIT license([LICENSE-MIT](LICENSE-MIT))

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/hero-dark.svg">
    <img alt="tokenfire 마스코트 토치와 버니" src="assets/readme/hero-light.svg" width="320">
  </picture>
</p>

<p align="center">
  <img alt="TOKENFIRE" src="assets/readme/logo-light.svg#gh-light-mode-only" width="420">
  <img alt="TOKENFIRE" src="assets/readme/logo-dark.svg#gh-dark-mode-only" width="420">
</p>

<h1 align="center">tokenfire</h1>

<p align="center">
  <strong>AI 코딩 토큰 사용량을 GitHub 프로필에 움직이는 도트 배지로 보여 줍니다.</strong>
  <br>
  내 컴퓨터의 Claude Code와 Codex 로그에서 토큰을 셉니다. <strong>서버도 비용도 없습니다.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/No%20Server-No%20Cost-e8590c?labelColor=333333" alt="No Server, No Cost">
  <a href="https://github.com/keemtj/tokenfire/releases/latest"><img src="https://img.shields.io/github/v/release/keemtj/tokenfire?label=version&color=e8590c&labelColor=333333" alt="Latest version"></a>
  <a href="#라이선스"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-666666?labelColor=333333" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-666666?labelColor=333333" alt="Platform: macOS, Linux, Windows">
  <a href="https://github.com/keemtj/tokenfire/stargazers"><img src="https://img.shields.io/github/stars/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub stars"></a>
  <a href="https://github.com/keemtj/tokenfire/forks"><img src="https://img.shields.io/github/forks/keemtj/tokenfire?style=flat&labelColor=333333" alt="GitHub forks"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>한국어</strong> · <a href="README.ja.md">日本語</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a>
  <br>
  <a href="#빠른-시작">빠른 시작</a> ·
  <a href="#갤러리">갤러리</a> ·
  <a href="#프로필-readme에-붙이기">README에 붙이기</a> ·
  <a href="#자주-묻는-질문과-문제-해결">FAQ</a>
</p>

<p align="center">
  <img alt="제작자의 실제 tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-light.svg#gh-light-mode-only">
  <img alt="제작자의 실제 tokenfire scene card" src="https://gist.githubusercontent.com/keemtj/0ae281fbfd2de00bb06229c9a371e3ea/raw/scene-card-dark.svg#gh-dark-mode-only">
</p>

- 내 컴퓨터에 남은 **Claude Code**와 **Codex** 로그에서 토큰을 셉니다.
- 누적 토큰이 늘면 마스코트가 **11단계**로 자랍니다.
- **서버도 비용도 없습니다.** 배지는 내 GitHub gist에 올라가고 하루에 네 번 갱신됩니다.
- **다이나믹 배지**는 시간대를 따라 새벽, 낮, 저녁, 밤으로 바뀝니다.
- 프롬프트, 코드, 파일 경로는 컴퓨터 밖으로 나가지 않습니다. 무엇이 올라가는지는 [개인정보](#개인정보)에 정리했습니다.

*맨 위 카드는 제작자의 실제 배지이고 하루에 네 번 갱신됩니다. 아래 갤러리는 예시 데이터로 만들었습니다.*

## 목차

- [갤러리](#갤러리)
- [빠른 시작](#빠른-시작)
- [설치](#설치)
- [배지 만들기](#배지-만들기)
- [프로필 README에 붙이기](#프로필-readme에-붙이기)
- [자동 동기화](#자동-동기화)
- [레벨](#레벨)
- [명령어](#명령어)
- [개인정보](#개인정보)
- [자주 묻는 질문과 문제 해결](#자주-묻는-질문과-문제-해결)
- [삭제](#삭제)
- [기여하기](#기여하기)
- [라이선스](#라이선스)

## 갤러리

테마는 네 가지이고, 각각 라이트와 다크가 있습니다. 동기화할 때마다 네 가지를 모두 올리므로, URL 하나만 바꾸면 언제든 테마를 바꿀 수 있습니다.

아래 이미지는 서로의 실제 크기 비율 그대로 보여 줍니다.

**`scene-card`** (846×225): 마스코트, 1년 치 사용 기록, 연속 사용일

<img alt="scene-card" src="assets/readme/scene-card-burnie-light.svg" width="761">

**`compact`** (336×64): 작은 한 줄 배지

<img alt="compact" src="assets/readme/compact-tochi-light.svg" width="302">

**`kiln-gauge`** (448×146): 다음 레벨까지 남은 양

<img alt="kiln-gauge" src="assets/readme/kiln-gauge-burnie-light.svg" width="403">

**`achievement-card`** (504×174): 레벨, 누적 토큰, 연속 사용 인장

<img alt="achievement-card" src="assets/readme/achievement-card-burnie-light.svg" width="454">

### 다이나믹 배지

모든 테마는 **다이나믹** 파일(`<theme>-dynamic.svg`)로도 나옵니다. 하늘은 마지막 동기화 시각에 맞춰 바뀌고, 시각은 내 컴퓨터의 시간대를 따릅니다.

| 새벽 (06–12) | 낮 (12–18) |
|:---:|:---:|
| <img alt="scene-card at dawn" src="assets/readme/dynamic-dawn.svg" width="400"> | <img alt="scene-card in the day" src="assets/readme/dynamic-day.svg" width="400"> |
| **저녁 (18–22)** | **밤 (22–06)** |
| <img alt="scene-card at dusk" src="assets/readme/dynamic-dusk.svg" width="400"> | <img alt="scene-card at night" src="assets/readme/dynamic-night.svg" width="400"> |

일반 라이트·다크 파일은 낮 하늘과 밤 하늘을 쓰므로, 시간대 대신 GitHub의 라이트·다크 모드를 따릅니다.

### 마스코트

둘 중 하나를 고릅니다. **TOCHI**(토치, 기본값)는 주황 불꽃 소년이고, **BURNIE**(버니)는 리본을 단 파스텔 핑크 불꽃 소녀입니다.

<img alt="Lv.0부터 Lv.10까지의 토치와 버니" src="assets/readme/mascots.svg">

## 빠른 시작

```sh
# 1. macOS나 Linux에서는 Homebrew로 설치 (GitHub CLI도 함께 설치됩니다)
#    Windows이거나 Homebrew가 없나요? 아래 "설치"를 참고하세요.
brew install keemtj/tap/tokenfire

# 2. gist 권한으로 GitHub에 로그인
gh auth login --scopes gist

# 3. 로컬에서 미리보기. 아무것도 올리지 않습니다.
tokenfire sync --dry-run

# 4. gist를 만들고 README 스니펫 받기
tokenfire sync

# 5. 하루에 네 번 자동 갱신
tokenfire schedule on
```

4단계에서 받은 스니펫을 프로필 README에 붙이면 끝입니다.

## 설치

### 준비물

| 항목 | 필요한 이유 |
|------|-----------|
| **macOS,&nbsp;Linux&nbsp;또는&nbsp;Windows** | macOS 11 이상, x86_64 또는 arm64의 Linux(WSL 포함), x86_64의 Windows 10/11. |
| **GitHub&nbsp;CLI**&nbsp;(<code>gh</code>) | 업로드할 때마다 `gh`에서 토큰을 받아 쓰고, 토큰을 저장하지 않습니다. Homebrew와 Scoop으로 설치하면 함께 설치됩니다. 다른 방법으로 설치했다면 직접 설치합니다([cli.github.com](https://cli.github.com/)). |
| **Claude&nbsp;Code**&nbsp;/&nbsp;**Codex** | 사용량 로그를 읽어 올 대상입니다. 이들이 실행되는 곳에 tokenfire를 설치합니다. WSL 안에서 쓴다면 tokenfire도 WSL 안에 설치합니다. |

### 설치 방법 고르기

| 방법 | 필요한 것 | `gh` 설치 | 이런 분께 |
|------|----------|:---------:|----------|
| [Homebrew](#homebrew-추천) (권장) | macOS나 Linux의 [Homebrew](https://brew.sh/) | 예 | macOS와 Linux의 대부분의 사용자. Rust가 필요 없습니다. |
| [Scoop](#scoop-windows) | Windows의 [Scoop](https://scoop.sh/) | 예 | Windows (PowerShell, 명령 프롬프트, Git Bash) |
| [설치 스크립트](#설치-스크립트-linux와-macos) | `curl` | 아니요 | Homebrew가 없는 Linux |
| [Cargo](#cargo) | Rust ([rustup.rs](https://rustup.rs/)) | 아니요 | 이미 Rust를 쓰는 분 |
| [소스에서 빌드](#소스에서-빌드) | Rust와 Git | 아니요 | 기여하려는 분 |

방법은 하나만 씁니다. 아래에 방법별로 설치, 업데이트, 삭제 명령을 모아 두었습니다. 업데이트한 뒤에는 `tokenfire sync`를 한 번 실행합니다. 새 디자인의 배지를 올리고, 예약이 바뀌었다면 함께 갱신합니다. README 스니펫은 그대로 동작합니다.

#### Homebrew (추천)

macOS와 Linux(WSL 포함)에서 쓸 수 있습니다. Linux에서는 [Homebrew on Linux](https://docs.brew.sh/Homebrew-on-Linux)가 필요합니다.

```sh
brew install keemtj/tap/tokenfire   # 설치 (gh도 함께 설치)
brew upgrade tokenfire              # 업데이트
brew uninstall tokenfire            # 삭제
```

#### Scoop (Windows)

PowerShell에서 실행합니다. 설치한 뒤에는 PowerShell, 명령 프롬프트, Git Bash 어디서든 `tokenfire`가 동작합니다.

```powershell
scoop bucket add keemtj https://github.com/keemtj/homebrew-tap
scoop install keemtj/tokenfire      # 설치 (gh도 함께 설치)
scoop update tokenfire              # 업데이트
scoop uninstall tokenfire           # 삭제
```

#### 설치 스크립트 (Linux와 macOS)

최신 릴리스를 내려받아 체크섬을 확인하고 `tokenfire`를 `~/.local/bin`에 넣습니다. 업데이트하려면 같은 줄을 다시 실행합니다.

```sh
curl -fsSL https://raw.githubusercontent.com/keemtj/tokenfire/main/install.sh | sh   # 설치 또는 업데이트
rm ~/.local/bin/tokenfire                                                              # 삭제
```

다른 곳에 설치하려면 `TOKENFIRE_INSTALL_DIR`을, 버전을 고르려면 `TOKENFIRE_VERSION=1.3.0`을 지정합니다. `gh`는 직접 설치합니다([cli.github.com](https://cli.github.com/)).

#### Cargo

```sh
cargo install tokenfire             # 설치 (그다음 cli.github.com에서 gh 설치)
cargo install tokenfire --force     # 업데이트
cargo uninstall tokenfire           # 삭제
```

#### 소스에서 빌드

```sh
git clone https://github.com/keemtj/tokenfire.git
cd tokenfire
cargo install --path crates/tokenfire            # 설치
git pull && cargo install --path crates/tokenfire --force   # 업데이트
cargo uninstall tokenfire                        # 삭제
```

#### 방법 바꾸기

이전에 설치한 것을 먼저 지운 다음 새 방법으로 설치하고, `tokenfire schedule on`을 한 번 실행해 예약이 새로 설치한 tokenfire를 가리키게 합니다. 예를 들어 Cargo에서 Homebrew로 옮기려면 이렇게 합니다.

```sh
cargo uninstall tokenfire
brew install keemtj/tap/tokenfire
tokenfire schedule on
```

어느 쪽이 실행되는지는 `which tokenfire`(Windows에서는 `where tokenfire`)와 `tokenfire --version`으로 확인합니다.

### GitHub 로그인

```sh
gh auth login --scopes gist
```

이미 로그인했다면 `gh auth refresh --scopes gist`로 gist 권한만 추가합니다.

## 배지 만들기

### 1. 마스코트 고르기 (선택)

```sh
tokenfire mascot burnie   # 또는 tokenfire mascot tochi (기본값)
```

### 2. 로컬에서 미리보기

```sh
tokenfire sync --dry-run --out ./tokenfire-preview
```

로그를 읽어서 모든 배지와 `profile.json`을 `./tokenfire-preview`에 저장합니다. SVG 파일을 브라우저로 열어 확인합니다. gist는 만들지도 바꾸지도 않습니다.

### 3. gist 만들기

처음에는 동의를 묻는 질문이 나오므로 터미널에서 직접 실행합니다.

```sh
tokenfire sync
```

내 계정에 gist 두 개가 생깁니다.

| gist | 공개 범위 | 내용 |
|------|----------|------|
| 배지&nbsp;gist | **공개** | 테마 SVG 8장, 다이나믹 SVG 4장, 예전 이름 별칭 4장, `profile.json` |
| 원장&nbsp;gist | secret&nbsp;(목록에&nbsp;안&nbsp;보임) | 원장: 날짜별·모델별 토큰 수, 임의로 만든 기기 ID, UTC 오프셋. 기록 백업용입니다. |

마지막에 README에 붙일 스니펫을 출력합니다.

> 한 번 동의한 뒤 스크립트로 돌리고 싶다면 `tokenfire sync --yes`로 묻지 않고 공개 gist 생성을 허락할 수 있습니다.

## 프로필 README에 붙이기

프로필 README는 내 사용자 이름과 같은 이름의 저장소(`<내 아이디>/<내 아이디>`)에 있는 `README.md`입니다. 아직 없다면 [GitHub 안내](https://docs.github.com/ko/account-and-profile/setting-up-and-managing-your-github-profile/customizing-your-profile/managing-your-profile-readme)를 따라 만듭니다.

원하는 테마의 스니펫을 출력합니다.

```sh
tokenfire snippet                          # scene card
tokenfire snippet --theme compact
tokenfire snippet --theme kiln-gauge
tokenfire snippet --theme achievement-card
tokenfire snippet --dynamic                # 다이나믹 배지 한 장 (아래 참고)
```

출력은 아래와 같습니다. GitHub는 라이트 모드에서 첫 줄을, 다크 모드에서 둘째 줄을 보여 주고, 보는 사람이 배지를 누르면 tokenfire 저장소로 이동합니다.

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<내 아이디>/<gist-id>/raw/scene-card-light.svg#gh-light-mode-only)](https://github.com/keemtj/tokenfire)
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<내 아이디>/<gist-id>/raw/scene-card-dark.svg#gh-dark-mode-only)](https://github.com/keemtj/tokenfire)
```

시간대를 따라 바뀌는 배지가 좋다면 `tokenfire snippet --dynamic`을 실행합니다. 한 줄만 출력합니다.

```md
[![tokenfire: Lv.5 High Bonfire, 34,567,890,123 tokens burned](https://gist.githubusercontent.com/<내 아이디>/<gist-id>/raw/scene-card-dynamic.svg)](https://github.com/keemtj/tokenfire)
```

나중에 테마를 바꾸려면 URL의 `scene-card`를 다른 테마 이름으로 바꾸면 됩니다. 다시 동기화할 필요는 없습니다.

참고:

- URL에 커밋 해시를 넣지 말고 `/raw/<파일 이름>` 형태를 유지합니다. 그래야 항상 최신 배지를 가리킵니다.
- 끝의 `#gh-light-mode-only`와 `#gh-dark-mode-only`를 지우지 않습니다. 없으면 두 이미지가 모두 보입니다.
- 더 작게 보이게 하려면 HTML 태그로 바꿉니다. 예: `<img src="…/scene-card-light.svg#gh-light-mode-only" width="420">`
- 대체 텍스트는 붙여 넣은 시점의 값으로 고정됩니다. 새 값이 필요하면 `tokenfire snippet`을 다시 실행합니다.
- 1.0 버전의 스니펫(`<picture>` 사용)도 그대로 동작합니다.

## 자동 동기화

```sh
tokenfire schedule on
```

이 명령은 하루에 네 번, 06:00, 12:00, 18:00, 22:00에 `tokenfire sync --non-interactive`를 실행합니다. 다이나믹 배지의 하늘이 바뀌는 시각입니다. 그 시각에 컴퓨터가 잠자기 상태이거나 꺼져 있었다면 다시 켜질 때 실행됩니다. 네트워크가 아직 준비되지 않았다면 30초, 2분, 5분 뒤에 다시 시도합니다. 예약 실행은 아무것도 묻지 않고 gist를 새로 만들지도 않으며, 이미 있는 gist만 갱신합니다.

| OS | 등록 방식 | 확인 방법 |
|----|----------|----------|
| macOS | launchd (`~/Library/LaunchAgents/local.tokenfire.sync.plist`) | `launchctl list \| grep tokenfire` |
| Linux | systemd 사용자 타이머 (`~/.config/systemd/user/tokenfire-sync.timer`). systemd가 없으면 crontab에 한 줄을 넣습니다. | `systemctl --user list-timers tokenfire-sync.timer` 또는 `crontab -l` |
| Windows | 작업 스케줄러 (작업 이름 `tokenfire-sync`) | `schtasks /Query /TN tokenfire-sync` |

어느 OS에서나 로그는 `~/.tokenfire/logs/sync.log`에 남고, 다음 실행 시각은 `tokenfire status`로 볼 수 있습니다.

- **WSL:** systemd가 꺼져 있는 환경도 있습니다. 그러면 tokenfire는 cron이 설치되어 있을 때 cron을 씁니다. 둘 다 없으면 `tokenfire schedule on`이 systemd를 켜는 방법(`/etc/wsl.conf`의 `[boot]` 아래 `systemd=true`, 그다음 `wsl --shutdown`)을 안내합니다. WSL은 열려 있는 동안에만 돌기 때문에, 닫혀 있어서 놓친 실행은 다음에 시작될 때 실행됩니다.
- **Windows:** 예약 동기화가 시작될 때 콘솔 창이 잠깐 깜빡일 수 있습니다.

1.0에서 업데이트했다면 터미널에서 `tokenfire sync`를 한 번 실행합니다(또는 `tokenfire schedule on`을 다시 실행합니다). 예전 04:00 예약이 새 시각으로 옮겨집니다.

끄려면 `tokenfire schedule off`를 실행합니다.

**컴퓨터가 여러 대라면?** 지금은 배지 하나가 컴퓨터 한 대의 사용량만 보여 줍니다. 여러 컴퓨터의 사용량을 배지 하나로 합치는 기능은 계획 중입니다.

## 레벨

레벨은 누적 전체 토큰으로 정합니다. 입력, 출력, 캐시 토큰을 모두 더하고, Claude Code와 Codex 사용량을 합칩니다.

| 레벨 | 단계 | 누적 토큰 |
|-----:|------|---------:|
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

경계값은 이후 버전에서 조정될 수 있습니다.

> 배지의 숫자는 로컬 로그로 계산한 추정치이며, 실제 청구량과 다를 수 있습니다. 자세한 내용은 [자주 묻는 질문](#자주-묻는-질문과-문제-해결)을 참고하세요.

**연속 사용일**은 오늘(오늘 아직 쓰지 않았다면 어제)까지 하루도 빠짐없이 사용한 날 수입니다. achievement card의 연속 사용 인장은 도달한 가장 높은 단계(1, 3, 7, 14, 21, 30, 60, 90, 180, 365일)를 보여 줍니다.

## 명령어

| 명령 | 하는 일 |
|------|--------|
| <code>tokenfire&nbsp;sync</code> | 로그를 모아 배지를 그리고 gist를 갱신합니다 |
| <code>tokenfire&nbsp;sync&nbsp;--dry-run</code> | 로컬에서 계산과 그리기만 하고 gist는 건드리지 않습니다 |
| `tokenfire sync --out <폴더>` | 배지와 `profile.json`을 이 폴더에 저장합니다 (실제 동기화의 기본값: `~/.tokenfire/out`) |
| <code>tokenfire&nbsp;sync&nbsp;--yes</code> | 묻지 않고 공개 gist 생성을 허락합니다 |
| `tokenfire sync --non-interactive` | 예약 실행용입니다. 아무것도 묻지 않고 gist를 만들지 않습니다 |
| <code>tokenfire&nbsp;status</code> | 마스코트, 레벨, 누적 토큰, 마지막 동기화, gist 연결 여부를 보여 줍니다 |
| `tokenfire snippet [--theme <테마>] [--dynamic]` | README 스니펫을 출력합니다. 테마: `scene-card`, `compact`, `kiln-gauge`, `achievement-card`. `--dynamic`은 시간대 배지를 출력합니다 |
| `tokenfire mascot <tochi\|burnie>` | 다음 동기화부터 쓸 마스코트를 바꿉니다 |
| `tokenfire import-stats --force` | Claude Code 통계 스냅샷을 다시 가져옵니다 (자주 묻는 질문 참고) |
| `tokenfire schedule on` / `off` | 예약 동기화(06:00, 12:00, 18:00, 22:00)를 켜거나 끕니다 |

### 배지 gist에 올라가는 파일

| 파일 | 내용 |
|------|------|
| `scene-card-light.svg`, `scene-card-dark.svg` | scene card |
| `compact-light.svg`, `compact-dark.svg` | compact 배지 |
| `kiln-gauge-light.svg`, `kiln-gauge-dark.svg` | kiln gauge |
| `achievement-card-light.svg`, `achievement-card-dark.svg` | achievement card |
| `card-light.svg`, `card-dark.svg` | scene card와 같음 (예전 스니펫 호환용) |
| `badge-light.svg`, `badge-dark.svg` | compact와 같음 (예전 스니펫 호환용) |
| `scene-card-dynamic.svg`, `compact-dynamic.svg`, `kiln-gauge-dynamic.svg`, `achievement-card-dynamic.svg` | 다이나믹 배지. 하늘은 마지막 동기화 시각을 따릅니다. |
| `profile.json` | `level`, `mascot`, `stage_name`, `total_tokens`, `updated_at`, `sky` |

## 개인정보

```mermaid
flowchart TD
    logs["Claude Code / Codex 로그<br/>~/.claude · ~/.codex"] -->|토큰 수만 추출| local["내 컴퓨터<br/>~/.tokenfire"]
    local --> pub["공개 gist<br/>배지 · profile.json<br/><i>누구나 볼 수 있음</i>"]
    local --> sec["secret gist<br/>날짜별·모델별 토큰 수 · 기기 ID · UTC 오프셋<br/><i>주소를 아는 사람</i>"]
    logs -.-x|올리지 않음| nx["프롬프트 · 응답 · 코드<br/>파일 이름 · 프로젝트 경로"]
```

- GitHub 토큰은 업로드할 때 `gh auth token`으로 받아 쓰고, 디스크에 저장하지 않습니다.
- secret gist는 목록에 보이지 않지만, 주소를 아는 사람은 누구나 읽을 수 있습니다.
- 처음 `tokenfire sync`를 실행하면 무엇이든 만들기 전에 먼저 묻습니다.
- 로컬 데이터는 `~/.tokenfire`에 저장합니다(`TOKENFIRE_HOME`으로 바꿀 수 있습니다).

## 자주 묻는 질문과 문제 해결

<details>
<summary><strong>프로필의 배지가 바뀌지 않습니다.</strong></summary>
<br>

> GitHub는 프로필 페이지의 이미지를 캐시하므로, 새 배지가 보이기까지 몇 시간이 걸릴 수 있습니다. gist의 raw URL을 직접 열어 최신 파일을 확인합니다. 그것도 예전 값이라면 `~/.tokenfire/logs/sync.log`를 확인하고 `tokenfire status`를 실행합니다.

</details>

<details>
<summary><strong>누적 토큰이 청구 금액보다 커 보입니다.</strong></summary>
<br>

> Claude Code는 오래된 세션 로그를 일정 기간이 지나면 지웁니다. tokenfire는 그 이전 기록을 남기기 위해 `~/.claude/stats-cache.json`을 한 번 가져옵니다. 이 파일은 실제로 청구된 응답보다 많이 셀 수 있습니다. 또한 캐시 토큰도 함께 세는데, 보통 캐시 토큰이 가장 큰 비중을 차지합니다.

</details>

<details>
<summary><strong>다이나믹 배지는 언제 바뀌나요?</strong></summary>
<br>

> 예약 동기화 때마다 바뀝니다. 내 컴퓨터의 시간대로 06:00(새벽), 12:00(낮), 18:00(저녁), 22:00(밤)입니다. 하늘은 마지막 동기화 시각을 보여 주므로, 동기화가 돌 때만 바뀝니다. `tokenfire schedule on`을 켜지 않았다면 마지막으로 직접 동기화한 때의 하늘이 유지됩니다. GitHub의 이미지 캐시 때문에 따로 늦어질 수도 있습니다.

</details>

<details>
<summary><strong>실수로 gist를 지웠습니다.</strong></summary>
<br>

> 터미널에서 `tokenfire sync`를 실행합니다. 예약 실행은 gist를 만들지 않으므로 동의 질문에 직접 답해야 합니다. gist ID가 바뀌므로 `tokenfire snippet`으로 README의 URL도 갱신합니다.

</details>

<details>
<summary><strong><code>gh</code>를 찾지 못하거나 인증에 실패합니다.</strong></summary>
<br>

> GitHub CLI를 설치하고 `gh auth login --scopes gist`를 실행합니다. tokenfire는 `PATH`에서 `gh`를 찾고, 없으면 흔히 설치되는 폴더(Homebrew, `/usr/bin`, `C:\Program Files\GitHub CLI`, Scoop)를 확인합니다.

</details>

<details>
<summary><strong>로그가 다른 폴더에 있습니다.</strong></summary>
<br>

> 각 도구가 쓰는 환경 변수인 `CLAUDE_CONFIG_DIR`나 `CODEX_HOME`을 지정합니다.

</details>

<details>
<summary><strong>업데이트하고 나니 누적 합계가 늘었어요.</strong></summary>
<br>

> 1.2.0부터는 예전 형식으로 남은 Codex 기록과 `.jsonl.zst`로 압축된 로그도 읽고, 같은 세션은 한 번만 셉니다. 그래서 업데이트 후 첫 동기화에서 누적 합계와 레벨이 오를 수 있으며, 정상적인 동작입니다.

</details>

<details>
<summary><strong>compact 배지만 쓸 수 있나요?</strong></summary>
<br>

> 네. 모든 테마가 매번 올라가고, 어떤 배지를 보여 줄지는 README에서 정합니다.

</details>

<details>
<summary><strong>CLI 메시지 언어를 바꿀 수 있나요?</strong></summary>
<br>

> tokenfire는 시스템 언어(Linux에서는 `LANG`과 관련 환경 변수)에 따라 한국어나 영어로 출력하고, 그 밖의 언어에서는 영어로 출력합니다. Windows에서는 직접 고르지 않으면 영어로 출력합니다. 직접 고르려면 `TOKENFIRE_LANG=en`이나 `TOKENFIRE_LANG=ko`를 지정합니다. 예약 실행은 마지막으로 직접 실행했을 때의 언어를 씁니다. 배지는 항상 영어입니다.

</details>

## 삭제

```sh
tokenfire schedule off
brew uninstall tokenfire     # Homebrew
scoop uninstall tokenfire    # Scoop
rm ~/.local/bin/tokenfire    # 설치 스크립트
cargo uninstall tokenfire    # Cargo 또는 소스 빌드
rm -rf ~/.tokenfire
```

설치한 방법에 해당하는 줄만 실행합니다.

그다음 [gist.github.com](https://gist.github.com/)에서 gist 두 개를 지우고, README에서 스니펫을 뺍니다.

## 기여하기

버그 제보와 풀 리퀘스트를 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)를 참고해 주세요.

## 라이선스

다음 두 라이선스 중 하나를 골라 사용할 수 있습니다.

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

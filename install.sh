#!/bin/sh
# tokenfire 설치·업데이트 스크립트 (Linux, macOS)
#
#   curl -fsSL https://raw.githubusercontent.com/keemtj/tokenfire/main/install.sh | sh
#
# 다시 실행하면 최신 버전으로 업데이트한다.
# TOKENFIRE_INSTALL_DIR: 설치 폴더 (기본값 ~/.local/bin)
# TOKENFIRE_VERSION:     설치할 버전 (예: 1.3.0, 기본값 최신)

set -eu

REPO="keemtj/tokenfire"

say() { printf '%s\n' "$*"; }
fail() { printf 'tokenfire install: %s\n' "$*" >&2; exit 1; }

need() {
    command -v "$1" >/dev/null 2>&1 || fail "'$1' is required."
}

need curl
need tar
need uname

os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
    Linux) os_part="unknown-linux-musl" ;;
    Darwin) os_part="apple-darwin" ;;
    MINGW* | MSYS* | CYGWIN*)
        fail "On Windows, install with Scoop: scoop bucket add keemtj https://github.com/keemtj/homebrew-tap; scoop install keemtj/tokenfire"
        ;;
    *) fail "unsupported operating system: $os" ;;
esac
case "$arch" in
    x86_64 | amd64) arch_part="x86_64" ;;
    aarch64 | arm64) arch_part="aarch64" ;;
    *) fail "unsupported CPU architecture: $arch" ;;
esac
target="$arch_part-$os_part"

if [ -n "${TOKENFIRE_VERSION:-}" ]; then
    version="${TOKENFIRE_VERSION#v}"
else
    latest="$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest")" \
        || fail "could not find the latest release."
    version="${latest##*/v}"
fi
case "$version" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) fail "could not determine the version to install." ;;
esac

install_dir="${TOKENFIRE_INSTALL_DIR:-$HOME/.local/bin}"
archive="tokenfire-$version-$target.tar.gz"
url="https://github.com/$REPO/releases/download/v$version/$archive"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT INT TERM

say "Downloading tokenfire $version ($target)..."
curl -fsSL --retry 3 -o "$tmp/$archive" "$url" || fail "download failed: $url"
curl -fsSL --retry 3 -o "$tmp/$archive.sha256" "$url.sha256" || fail "download failed: $url.sha256"

expected="$(cut -d' ' -f1 < "$tmp/$archive.sha256")"
if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$tmp/$archive" | cut -d' ' -f1)"
elif command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "$tmp/$archive" | cut -d' ' -f1)"
else
    fail "'sha256sum' or 'shasum' is required to verify the download."
fi
[ "$expected" = "$actual" ] || fail "checksum mismatch for $archive."

tar -xzf "$tmp/$archive" -C "$tmp" tokenfire
mkdir -p "$install_dir"
# 실행 중인 파일을 덮어쓰지 않도록 임시 이름으로 복사한 뒤 바꿔 넣는다.
cp "$tmp/tokenfire" "$install_dir/.tokenfire.new"
chmod 0755 "$install_dir/.tokenfire.new"
mv -f "$install_dir/.tokenfire.new" "$install_dir/tokenfire"

say "Installed tokenfire $version to $install_dir/tokenfire"

case ":$PATH:" in
    *":$install_dir:"*) ;;
    *)
        say ""
        say "$install_dir is not on your PATH. Add this line to your shell profile:"
        say "  export PATH=\"$install_dir:\$PATH\""
        ;;
esac

if ! command -v gh >/dev/null 2>&1; then
    say ""
    say "tokenfire uses the GitHub CLI (gh). Install it first: https://cli.github.com"
fi

say ""
say "Next steps:"
say "  gh auth login --scopes gist"
say "  tokenfire sync"
say "  tokenfire schedule on"

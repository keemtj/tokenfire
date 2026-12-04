#!/usr/bin/env python3
"""릴리스 버전과 Windows zip 체크섬으로 Scoop manifest를 만든다."""

import argparse
import json
import re
import sys


def version(value):
    if not re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", value):
        raise argparse.ArgumentTypeError("버전은 v 없이 X.Y.Z 형식으로 지정하세요.")
    return value


def sha256(value):
    if not re.fullmatch(r"[0-9a-fA-F]{64}", value):
        raise argparse.ArgumentTypeError("SHA-256은 64자리 16진수로 지정하세요.")
    return value.lower()


def repository(value):
    if not re.fullmatch(r"[A-Za-z0-9-]+/[A-Za-z0-9_.-]+", value) or value.endswith(("/.", "/..")):
        raise argparse.ArgumentTypeError("저장소는 owner/repo 형식으로 지정하세요.")
    return value


def manifest(version, sha, repo):
    target = "x86_64-pc-windows-msvc"
    download = f"https://github.com/{repo}/releases/download"
    return {
        "version": version,
        "description": "AI coding token usage badge generator",
        "homepage": f"https://github.com/{repo}",
        "license": "MIT|Apache-2.0",
        "depends": "gh",
        "architecture": {
            "64bit": {
                "url": f"{download}/v{version}/tokenfire-{version}-{target}.zip",
                "hash": sha,
            }
        },
        "bin": "tokenfire.exe",
        "notes": [
            "Run these commands to create your badges and enable scheduled sync.",
            "  gh auth login --scopes gist",
            "  tokenfire sync",
            "  tokenfire schedule on",
        ],
        "checkver": "github",
        "autoupdate": {
            "architecture": {
                "64bit": {
                    "url": f"{download}/v$version/tokenfire-$version-{target}.zip",
                    "hash": {"url": "$url.sha256"},
                }
            }
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, type=version)
    parser.add_argument("--sha", required=True, type=sha256)
    parser.add_argument("--repo", default="keemtj/tokenfire", type=repository)
    args = parser.parse_args()
    json.dump(manifest(args.version, args.sha, args.repo), sys.stdout, indent=4, ensure_ascii=False)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()

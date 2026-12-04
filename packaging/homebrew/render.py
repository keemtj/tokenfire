#!/usr/bin/env python3
"""릴리스 버전과 체크섬으로 Homebrew Formula를 만든다.

--arm-sha, --intel-sha(macOS)와 --linux-arm-sha, --linux-intel-sha(Linux)는 bottle 파일의 체크섬이고, --source-sha는 태그 소스 압축 파일의 체크섬이다.
"""

import argparse
from pathlib import Path
import re
from string import Template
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True, type=version)
    parser.add_argument("--source-sha", required=True, type=sha256)
    parser.add_argument("--arm-sha", required=True, type=sha256)
    parser.add_argument("--intel-sha", required=True, type=sha256)
    parser.add_argument("--linux-arm-sha", required=True, type=sha256)
    parser.add_argument("--linux-intel-sha", required=True, type=sha256)
    parser.add_argument("--repo", default="keemtj/tokenfire", type=repository)
    args = parser.parse_args()

    source = Path(__file__).with_name("tokenfire.rb.in")
    template = Template(source.read_text(encoding="utf-8"))
    sys.stdout.write(template.substitute(vars(args)))


if __name__ == "__main__":
    main()

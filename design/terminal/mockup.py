#!/usr/bin/env python3
"""Render the tokenfire terminal design with fixed sample data."""

import argparse
from dataclasses import dataclass
from functools import lru_cache
from itertools import groupby, zip_longest
import json
import os
from pathlib import Path
import sys
from unicodedata import category, east_asian_width


DESIGN = Path(__file__).resolve().parent
SPRITES = DESIGN.parent / "sprites"
LEVEL_THRESHOLDS = (
    0, 1, 100_000_000, 1_000_000_000, 5_000_000_000, 20_000_000_000,
    50_000_000_000, 150_000_000_000, 400_000_000_000, 1_000_000_000_000,
    3_000_000_000_000,
)
MAX_LEVEL = len(LEVEL_THRESHOLDS) - 1
LOGIN = "keemtj"
GIST_ID = "0123456789abcdef0123456789abcdef"
SAVED_AT = "~/.tokenfire/out"
NEXT_RUN = "18:00"

ACCENT = "#FFAD54"
SUCCESS = "#61D9A3"
WARNING = "#F7C568"
ERROR = "#FF737B"
RAIL = "#8290A6"
SNIPPET_INK = "#86D8F0"
COPY_HINT = "복사: tokenfire snippet | pbcopy"

CUBE = (0, 95, 135, 175, 215, 255)
XTERM_COLORS = (
    tuple((r, g, b) for r in CUBE for g in CUBE for b in CUBE)
    + tuple((gray,) * 3 for gray in range(8, 239, 10))
)
RESET = "\x1b[0m"
UNSYNCED = "아직 동기화하지 않았습니다."


def read_sprite(name):
    return json.loads((SPRITES / f"{name}.json").read_text(encoding="utf-8"))


def char_width(char):
    if category(char) in {"Mn", "Me", "Cf"}:
        return 0
    return 2 if east_asian_width(char) in {"F", "W"} else 1


def columns(value):
    return sum(map(char_width, value))


def take_columns(value, width):
    end = 0
    for char in value:
        width -= char_width(char)
        if width < 0:
            break
        end += 1
    return value[:end]


def clip(value, width):
    if columns(value) <= width:
        return value
    return take_columns(value, width - 1) + "…" if width else ""


def wrap(value, width):
    line = ""
    for word in value.split():
        candidate = f"{line} {word}" if line else word
        if columns(candidate) <= width:
            line = candidate
            continue
        if line:
            yield line
        while columns(word) > width:
            piece = take_columns(word, width)
            yield piece or "…"
            word = word[len(piece) or 1:]
        line = word
    if line:
        yield line


def rgb(color):
    return tuple(int(color[index:index + 2], 16) for index in (1, 3, 5))


@lru_cache(maxsize=None)
def xterm_index(color):
    red, green, blue = rgb(color)
    return min(
        enumerate(XTERM_COLORS, start=16),
        key=lambda entry: (
            (red - entry[1][0]) ** 2
            + (green - entry[1][1]) ** 2
            + (blue - entry[1][2]) ** 2
        ),
    )[0]


@dataclass(frozen=True)
class Sample:
    mascot: str
    level: int
    stage: dict
    palette: dict

    @classmethod
    def load(cls, mascot, level):
        sprite = read_sprite(mascot)
        stage = next(stage for stage in sprite["levels"] if stage["id"] == level)
        return cls(mascot, level, stage, sprite["palettes"]["dark"])

    @property
    def total(self):
        low = LEVEL_THRESHOLDS[self.level]
        if self.level == 5:
            return 34_567_890_123
        if self.level == MAX_LEVEL:
            return low
        return (low + LEVEL_THRESHOLDS[self.level + 1]) // 2

    @property
    def identity(self):
        return f"Lv.{self.level} {self.stage['name']}"

    @property
    def tokens(self):
        return f"{self.total:,} tokens"

    @property
    def summary(self):
        return f"{self.identity} · {self.tokens} · @{LOGIN}"


@dataclass(frozen=True)
class Display:
    width: int
    color: str

    @property
    def inset(self):
        return "  " if self.color and self.width >= 12 else ""

    @property
    def box_width(self):
        return min(76, self.width - len(self.inset))

    def paint(self, value, foreground=None, background=None, *, bold=False):
        if not self.color or not value:
            return value
        parameters = ["1"] if bold else []
        for code, color in ((38, foreground), (48, background)):
            if color is None:
                continue
            if self.color == "truecolor":
                r, g, b = rgb(color)
                parameters.append(f"{code};2;{r};{g};{b}")
            else:
                parameters.append(f"{code};5;{xterm_index(color)}")
        if not parameters:
            return value
        return f"\x1b[{';'.join(parameters)}m{value}{RESET}"

    def text(self, value):
        return [self.inset + line for line in wrap(value, self.width - len(self.inset))]

    def marked(self, symbol, color, value):
        if not self.color or self.width < 8:
            return self.text(value)
        prefix_width = len(self.inset) + columns(symbol) + 1
        first, *rest = wrap(value, self.width - prefix_width)
        return [
            self.inset + self.paint(symbol, color) + " " + first,
            *(" " * prefix_width + line for line in rest),
        ]

    def cap(self, title):
        label = clip(title, self.box_width - 5)
        tail = "─" * (self.box_width - columns(label) - 5)
        return (
            self.inset + self.paint("┌─ ", RAIL) + self.paint(label, bold=True)
            + self.paint(f" {tail}┐", RAIL)
        )

    def base(self):
        return self.inset + self.paint("└" + "─" * (self.box_width - 2) + "┘", RAIL)

    def consent(self):
        title = "gist 생성 안내"
        paragraphs = (
            f"@{LOGIN} 계정에 gist 두 개를 만듭니다.",
            "공개 gist · 배지 SVG 16장과 profile.json(마스코트, 레벨, 단계 이름, "
            "누적 전체 토큰, 하늘, 갱신 시각)이 올라갑니다. 누구나 볼 수 있습니다.",
            "secret gist · 날짜별·모델별 토큰 수, 기기 ID, UTC 오프셋이 담긴 원장이 "
            "올라갑니다. 목록에는 보이지 않지만 주소를 아는 사람은 누구나 읽을 수 있습니다.",
            "프롬프트, 응답, 파일 경로, 프로젝트 이름은 올라가지 않습니다.",
        )
        if not self.color or self.box_width < 14:
            return [*self.text(title), *(line for p in paragraphs for line in self.text(p))]
        inner_width = self.box_width - 4
        content = [line for p in paragraphs for line in [*wrap(p, inner_width), ""]]
        rail = self.paint("│", RAIL)
        return [
            self.cap(title),
            *(
                f"{self.inset}{rail} {line}{' ' * (inner_width - columns(line))} {rail}"
                for line in content[:-1]
            ),
            self.base(),
        ]


def crop_and_scale(rows, max_width, max_height):
    points = [(x, y) for y, row in enumerate(rows) for x, pixel in enumerate(row) if pixel != "."]
    left = min(x for x, _ in points)
    top = min(y for _, y in points)
    width = max(x for x, _ in points) - left + 1
    height = max(y for _, y in points) - top + 1
    scale = min(1, max_width / width, max_height / height)
    scaled_width = max(1, int(width * scale + 0.5))
    scaled_height = max(1, int(height * scale + 0.5))
    xs = [left + (2 * x + 1) * width // (2 * scaled_width) for x in range(scaled_width)]
    ys = [top + (2 * y + 1) * height // (2 * scaled_height) for y in range(scaled_height)]
    return [
        "".join(rows[y][x] for x in xs)
        for y in ys
    ]


def half_blocks(display, pixels):
    def cell(top, bottom):
        if top and bottom:
            return ("█", top, None) if top == bottom else ("▀", top, bottom)
        if top:
            return "▀", top, None
        if bottom:
            return "▄", bottom, None
        return " ", None, None

    result = []
    for index in range(0, len(pixels), 2):
        lower = pixels[index + 1] if index + 1 < len(pixels) else []
        cells = (cell(top, bottom) for top, bottom in zip_longest(pixels[index], lower))
        result.append("".join(
            display.paint("".join(glyph for glyph, _, _ in run), fg, bg)
            for (fg, bg), run in groupby(cells, key=lambda item: item[1:])
        ))
    return result


def mascot_art(display, sample, max_width, max_height):
    rows = crop_and_scale(sample.stage["frames"][0], max_width, max_height)
    pixels = [[sample.palette.get(pixel) for pixel in row] for row in rows]
    return len(rows[0]), half_blocks(display, pixels)


@lru_cache(maxsize=1)
def logo_data():
    return json.loads((DESIGN / "logo.json").read_text(encoding="utf-8"))


def logo(display, variant):
    data = logo_data()
    palette = data["palettes"]["dark"]
    rows = data["variants"][variant]
    return half_blocks(display, [
        [palette.get(pixel) for pixel in row]
        for row in rows
    ])


def compact_summary(sample, width, login=True):
    focused = f"{sample.identity} · {sample.tokens}"
    candidates = [
        sample.summary if login else focused,
        focused,
        f"{sample.identity} · {sample.total:,}",
        f"Lv.{sample.level} · {sample.tokens}",
        f"Lv.{sample.level} · {sample.total:,}",
    ]
    return next(
        (line for line in candidates if columns(line) <= width),
        clip(f"Lv.{sample.level} · {sample.total:,}", width),
    )


def progress(display, sample, width):
    if sample.level == MAX_LEVEL:
        return display.paint("MAX", ACCENT, bold=True)
    low, high = LEVEL_THRESHOLDS[sample.level:sample.level + 2]
    used, span = sample.total - low, high - low
    percent = min(99, (200 * used + span) // (2 * span))
    label = f"{percent}% → Lv.{sample.level + 1}"
    slots = min(14, width - columns(label) - 1)
    filled = slots * used // span
    return (
        display.paint("━" * filled, ACCENT)
        + display.paint("░" * (slots - filled), RAIL)
        + " " + label
    )


def summary_rows(sample, width):
    lines = []
    line = ""
    for field in (sample.identity, sample.tokens, f"@{LOGIN}"):
        joined = f"{line} · {field}" if line else field
        if columns(joined) <= width:
            line = joined
            continue
        if line:
            lines.append(line)
        *wrapped, line = wrap(field, width)
        lines.extend(wrapped)
    return [*lines, line]


def header(display, sample, *, synced=True):
    if not display.color or display.width < 40:
        room = display.width - len(display.inset)
        summary = compact_summary(sample, room) if synced else clip(UNSYNCED, room)
        return [display.inset + summary]

    art_width, art_height = 12, 14
    right = []
    if display.width >= 60:
        if display.width >= 102:
            variant, max_art_width = "wide", 20
        elif display.width >= 78:
            variant, max_art_width = "standard", 20
        else:
            variant, max_art_width = "compact", 18
        art_height = 22
        logo_width = len(logo_data()["variants"][variant][0])
        art_width = min(max_art_width, display.width - len(display.inset) - 3 - logo_width)
        right = [*logo(display, variant), ""]

    width, art = mascot_art(display, sample, art_width, art_height)
    right_column = len(display.inset) + art_width + 3
    room = display.width - right_column
    if synced:
        right.extend(summary_rows(sample, room))
        right.append(progress(display, sample, room))
    else:
        right.extend(wrap(UNSYNCED, room))
    height = max(len(art), len(right))
    left_start = (height - len(art)) // 2
    right_start = (height - len(right)) // 2
    rows = []
    for row in range(height):
        left_index, right_index = row - left_start, row - right_start
        if 0 <= left_index < len(art):
            left_pad = (art_width - width) // 2
            left = display.inset + " " * left_pad + art[left_index]
            left_end = len(display.inset) + left_pad + width
        else:
            left = ""
            left_end = 0
        if 0 <= right_index < len(right) and right[right_index]:
            left += " " * (right_column - left_end) + right[right_index]
        rows.append(left)
    return rows


def bare(display, sample, *, synced=True):
    return [
        *header(display, sample, synced=synced), "",
        *display.marked("›", ACCENT, "tokenfire sync  ·  사용량 동기화"),
        *display.marked("›", ACCENT, "tokenfire snippet  ·  README 스니펫 복사"),
        *display.marked("›", ACCENT, "tokenfire --help  ·  명령 목록"),
    ]


def markdown_alt(value):
    for char in "\\[]":
        value = value.replace(char, "\\" + char)
    return value


def snippet(display, sample, *, dynamic=False):
    alt = markdown_alt(f"tokenfire: {sample.identity}, {sample.tokens} burned")
    raw = f"https://gist.githubusercontent.com/{LOGIN}/{GIST_ID}/raw"
    if dynamic:
        lines = [f"![{alt}]({raw}/scene-card-dynamic.svg)"]
    else:
        lines = [
            f"![{alt}]({raw}/scene-card-{mode}.svg#gh-{mode}-mode-only)"
            for mode in ("light", "dark")
        ]
    if not display.color:
        return lines

    rule = display.paint("─" * display.width, RAIL)
    heading = rule
    if display.width >= 7:
        title = clip("README 스니펫", display.width - 6)
        right_rule = "─" * (display.width - columns(title) - 4)
        heading = (
            display.paint("── ", RAIL) + display.paint(title, bold=True)
            + display.paint(" " + right_rule, RAIL)
        )
    return [
        heading,
        *(display.paint(line, SNIPPET_INK) for line in lines),
        rule,
        display.paint(COPY_HINT, RAIL),
    ]


def sync(display, sample, *, first=False):
    steps = [
        *display.marked("✓", SUCCESS, "로그를 읽었습니다. · 파일 128개 · 건너뛴 줄 0개"),
        *display.marked("✓", SUCCESS, "카드를 그렸습니다."),
    ]
    if first:
        steps += [
            "", *display.consent(),
            *display.marked("›", WARNING, "gist를 만들까요? [y/N] y"), "",
        ]
    result = "gist를 만들었습니다." if first else "gist를 갱신했습니다."
    return [
        *header(display, sample), "", *steps, *display.marked("✓", SUCCESS, result), "",
        *snippet(display, sample),
        *display.marked("›", ACCENT, "다른 형태는 tokenfire snippet --help"), "",
        *display.marked("◷", RAIL, f"자동 동기화 켜짐 · 다음 실행: {NEXT_RUN}"),
    ]


def sync_non_interactive(display, sample):
    return [
        "[2026-12-03 12:00:00 +09:00] 동기화를 시작합니다 (예약 실행).",
        f"Lv.{sample.level} ({sample.stage['name']}), 누적 전체 토큰 {sample.total:,}",
        "읽은 로그 파일 128개, 건너뛴 줄 0줄",
        f"카드와 프로필을 {SAVED_AT}에 저장했습니다.",
        "gist를 갱신했습니다.",
        "[2026-12-03 12:00:02 +09:00] 동기화를 완료했습니다.",
    ]


def dry_run(display, sample):
    prefix = "🔥 미리 보기: " if display.color else "미리 보기: "
    width = display.width - columns(prefix)
    if width <= 0:
        preview = clip(prefix.strip(), display.width)
    else:
        heading = display.paint("🔥", ACCENT) + prefix[1:] if display.color else prefix
        preview = heading + compact_summary(sample, width, login=False)
    return [preview, *display.text(f"저장 위치: {SAVED_AT}")]


def status(display, sample):
    details = (
        ("마지막 동기화", "2026-12-03 12:00"),
        ("다음 자동 동기화", NEXT_RUN),
        ("공개 gist", f"https://gist.github.com/{LOGIN}/{GIST_ID}"),
        ("마스코트", sample.mascot),
        ("기기", "macbook"),
        ("통계 스냅샷", "2026-12-03 기준으로 가져옴"),
    )
    lines = [*header(display, sample), ""]
    label_width = max(columns(label) for label, _ in details)
    value_column = len(display.inset) + label_width + 2
    if not display.color or display.width - value_column < 12:
        for label, value in details:
            lines.extend(display.text(f"{label}: {value}"))
        return lines
    for label, value in details:
        first, *rest = wrap(value, display.width - value_column)
        padding = " " * (label_width + 2 - columns(label))
        lines.append(display.inset + display.paint(label, bold=True) + padding + first)
        lines.extend(" " * value_column + line for line in rest)
    return lines


def mascot(display, sample):
    lines = []
    if display.color and display.width >= 14:
        _, art = mascot_art(display, sample, 12, 12)
        lines.extend(display.inset + row for row in art)
        lines.append("")
    return [*lines, *display.marked("✓", SUCCESS, f"마스코트를 {sample.mascot}로 바꿨습니다.")]


def schedule(display, action):
    symbol, color, message = {
        "on": ("✓", SUCCESS, "하루 4번(06·12·18·22시) 자동 동기화를 켰습니다."),
        "already": ("●", ACCENT, "자동 동기화가 이미 켜져 있습니다."),
        "updated": ("✓", SUCCESS, "자동 동기화 시각을 06·12·18·22시로 바꿨습니다."),
        "off": ("✓", SUCCESS, "자동 동기화를 껐습니다."),
    }[action]
    next_time = "없음" if action == "off" else NEXT_RUN
    return [
        *display.marked(symbol, color, message),
        *display.marked("◷", RAIL, f"다음 실행: {next_time}"),
    ]


def import_stats(display, sample):
    return [
        *display.marked("✓", SUCCESS, "통계 파일을 읽었습니다."),
        *display.marked("✓", SUCCESS, "카드와 프로필을 다시 그렸습니다."), "",
        *display.marked("✓", SUCCESS, "통계 스냅샷을 다시 가져왔습니다."),
        *display.text(f"{sample.identity} · {sample.tokens}"),
        *display.text("읽은 로그 파일 128개, 건너뛴 줄 0줄"),
    ]


def error(display, sample):
    cause = "연결된 공개 gist가 없습니다."
    return [
        *display.marked("✗", ERROR, cause if display.color and display.width >= 8 else f"오류: {cause}"),
        *display.marked("›", ACCENT, "tokenfire sync를 실행해 gist를 만들어 주세요."),
    ]


SCREENS = {
    "bare": bare,
    "bare-empty": lambda display, sample: bare(display, Sample.load(sample.mascot, 0), synced=False),
    "sync": sync,
    "sync-first": lambda display, sample: sync(display, sample, first=True),
    "dry-run": dry_run,
    "sync-non-interactive": sync_non_interactive,
    "status": status,
    "snippet": snippet,
    "snippet-dynamic": lambda display, sample: snippet(display, sample, dynamic=True),
    "mascot": mascot,
    "schedule-on": lambda display, _: schedule(display, "on"),
    "schedule-already": lambda display, _: schedule(display, "already"),
    "schedule-updated": lambda display, _: schedule(display, "updated"),
    "schedule-off": lambda display, _: schedule(display, "off"),
    "import-stats": import_stats,
    "error": error,
}


def color_mode(option, stream):
    if option != "auto":
        return "" if option == "never" else option
    if not stream.isatty() or os.environ.get("NO_COLOR") or os.environ.get("TERM") == "dumb":
        return ""
    return "truecolor" if os.environ.get("COLORTERM") in ("truecolor", "24bit") else "256"


def terminal_width(stream):
    try:
        return os.get_terminal_size(stream.fileno()).columns or 80
    except OSError:
        return 80


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name", choices=(*SCREENS, "all"))
    parser.add_argument("--mascot", choices=("tochi", "burnie"), default="tochi")
    parser.add_argument("--level", type=int, choices=range(MAX_LEVEL + 1), default=5)
    parser.add_argument("--width", type=int, help="override terminal width in columns")
    parser.add_argument("--color", choices=("auto", "truecolor", "256", "never"), default="auto")
    args = parser.parse_args()
    if args.width is not None and args.width <= 0:
        parser.error("--width must be positive")

    stream = sys.stderr if args.name == "error" else sys.stdout
    display = Display(args.width or terminal_width(stream), color_mode(args.color, stream))
    sample = Sample.load(args.mascot, args.level)
    if args.name == "all":
        rule = "─" if display.color else "-"
        for index, (name, render) in enumerate(SCREENS.items()):
            title = clip(f"{rule * 2} {name} ", display.width)
            divider = title + rule * min(12, display.width - columns(title))
            if index:
                print(file=stream)
            print(display.paint(divider, RAIL), *render(display, sample), sep="\n", file=stream)
    else:
        print(*SCREENS[args.name](display, sample), sep="\n", file=stream)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Build the tokenfire SVG theme set and its offline proof sheet."""
import argparse
from bisect import bisect_right
from collections import defaultdict
from dataclasses import dataclass
from datetime import date, timedelta
from itertools import groupby
import json
from pathlib import Path
import xml.etree.ElementTree as ET


TOCHI = "TOCHI"
BURNIE = "BURNIE"
CHARACTER_NAME = TOCHI
HERE = Path(__file__).resolve().parent
SPRITES = HERE.parent / "sprites"
MASCOT_FILES = {TOCHI: "tochi.json", BURNIE: "burnie.json"}
# Inclusive cumulative token thresholds, indexed by level.
LEVEL_THRESHOLDS = (
    0, 1, 100_000_000, 1_000_000_000, 5_000_000_000, 20_000_000_000,
    50_000_000_000, 150_000_000_000, 400_000_000_000,
    1_000_000_000_000, 3_000_000_000_000,
)
MAX_LEVEL = len(LEVEL_THRESHOLDS) - 1
MONTHS = "JAN FEB MAR APR MAY JUN JUL AUG SEP OCT NOV DEC".split()
SIZES = {"scene-card": (846, 225),
         "compact": (336, 64), "kiln-gauge": (448, 146), "achievement-card": (504, 174)}
NS = "http://www.w3.org/2000/svg"

# paper, ink, secondary ink, rule, accent, tray, tray ink, tray secondary, coal ramp
THEMES = {
    "dark": dict(paper="#182330", ink="#fff0d9", sub="#b5c4d1", rule="#425464",
                 accent="#ffae78", tray="#182330", chalk="#fff0d9", key="#b5c4d1",
                 coal=("#344253", "#874854", "#c65e52", "#f39460", "#ffd58a")),
    "light": dict(paper="#f9edda", ink="#382b3b", sub="#695468", rule="#cab49e",
                  accent="#a33f39", tray="#30253b", chalk="#fff1d9", key="#d5bfd3",
                  coal=("#4c3b52", "#925066", "#cb665d", "#fa9969", "#ffdb94")),
}
PAPER_COAL = ("#deceba", "#98504e", "#c26842", "#e68e40", "#f7bc50")
KILNS = {
    "dark": ("#1d3637", "#a8bbaa", "#627f76", "#111f25", "#ffe3ad", "#f8a86a"),
    "light": ("#e7d9ad", "#495b51", "#9b9879", "#3c4643", "#353a36", "#8e4133"),
}
SKY_MODES = {"dawn": "light", "day": "light", "dusk": "dark", "night": "dark"}
PARTICLES = ((10, 15, "spark", "-1.1s"), (17, 9, "ember", "0s"),
             (22, 16, "spark", "-2.1s"), (7, 18, "ember", "-0.5s"),
             (19, 7, "spark", "-1.8s"), (25, 19, "ember", "-1.3s"),
             (4, 16, "spark", "-0.8s"), (28, 13, "spark", "-2.4s"))


def read_asset(name):
    return json.loads((SPRITES / (name + ".json")).read_text(encoding="utf-8"))


FONT, SCENE = (read_asset(name) for name in ("font", "scene"))


@dataclass
class Mascot:
    name: str
    forms: tuple
    palettes: dict
    particles: dict

    def stage(self, level):
        if not 0 <= level <= MAX_LEVEL:
            raise ValueError(f"level must be between 0 and {MAX_LEVEL}")
        return self.forms[level]


def load_mascot(name=CHARACTER_NAME, sprite_file=None):
    name = name.upper()
    if sprite_file is None:
        sprite_file = SPRITES / MASCOT_FILES[name]
    asset = json.loads(Path(sprite_file).read_text(encoding="utf-8"))
    if asset["grid"] != 32:
        raise ValueError(f"{sprite_file}: expected a 32×32 mascot")
    stages = {s["id"]: s for s in asset["levels"]}
    forms = tuple(stages[i] for i in range(MAX_LEVEL + 1))
    return Mascot(name, forms, asset["palettes"], asset["particles"])


PREVIEW_TOTALS = (34_567_890_123, 1_234_567_890_123, 999_999_999_999_999)


def sample_data(total=PREVIEW_TOTALS[0]):
    weights = []
    seed = 0xC0A1
    for i in range(365):
        seed = (1664525 * seed + 1013904223) % (1 << 32)
        week, weekday = divmod(i + 6, 7)  # the sample starts on Sunday
        quiet = i < 170 or i == 343 or (170 < i < 343 and (seed >> 24) < 45)
        weight = (2 + week % 6) * (6 + (seed >> 19) % 30) * (2 if weekday < 5 else 1)
        weights.append(0 if quiet else weight)
    allocated = cumulative = 0
    divisor = sum(weights)
    daily = []
    for weight in weights:
        cumulative += weight
        new_total = total * cumulative // divisor
        daily.append(new_total - allocated)
        allocated = new_total
    streak = len(daily) - 1 - max(i for i, value in enumerate(daily) if not value)
    return dict(total=total, streak=streak, start="2025-11-30", daily=daily)


SAMPLE = sample_data()
SAMPLE_LOGIN = "tokenfire"


def node(parent, tag, **attrs):
    return ET.SubElement(parent, tag, {k: str(v) for k, v in attrs.items()})


def group(parent, x=0, y=0, scale=1):
    return node(parent, "g", transform=f"translate({x} {y}) scale({scale})")


def rect(parent, x, y, w, h, fill, rx=0):
    attrs = {"rx": rx} if rx else {}
    return node(parent, "rect", x=x, y=y, width=w, height=h, fill=fill, **attrs)


def box_path(x, y, w, h):
    return f"M{x} {y}h{w}v{h}h-{w}z"


def path(parent, commands, color):
    return node(parent, "path", d="".join(commands), fill=color)


def raster(parent, rows, palette):
    """Merge horizontal runs, then join identical spans on successive rows."""
    paths = defaultdict(list)
    active = {}
    for y, row in enumerate([*rows, ""]):
        current = {}
        x = 0
        for ink, cells in groupby(row):
            width = sum(1 for _ in cells)
            if ink in palette:
                key = (ink, x, width)
                current[key] = active.pop(key, y)
            x += width
        for (ink, left, width), top in active.items():
            paths[ink].append(box_path(left, top, width, y - top))
        active = current
    for ink, commands in paths.items():
        path(parent, commands, palette[ink])


def lettering(parent, x, y, string, color, scale=1):
    draw_lettering(parent, x, y, string.upper(), color, scale)


def draw_lettering(parent, x, y, string, color, scale):
    chars = [FONT["glyphs"][ch] for ch in string]
    if "," in string:
        # A one-cell descender keeps the font's comma distinct at README scale.
        blank = "0" * FONT["cell"][0]
        chars = [[blank, *glyph] if ch == "," else [*glyph, blank]
                 for ch, glyph in zip(string, chars)]
    spacer = "0" * FONT["spacing"]
    rows = [spacer.join(row) for row in zip(*chars)]
    raster(group(parent, x, y, scale), rows, {"1": color})


def text_width(string, scale=1):
    return ((FONT["cell"][0] + FONT["spacing"]) * len(string) - FONT["spacing"]) * scale


def login_signature(parent, login, anchor, scale, limit, color):
    if login is None:
        return
    label = "@" + "".join(ch for ch in login if ch.isascii() and (ch.isalnum() or ch == "-"))
    if len(label) > limit:
        label = label[:limit - 1] + "…"
    right, baseline = anchor
    signature = node(parent, "g", id="signature")
    draw_lettering(signature, right - text_width(label, scale), baseline - FONT["cell"][1] * scale,
                   label, color, scale)


def level_for(total):
    if total < 0:
        raise ValueError("total must be nonnegative")
    return bisect_right(LEVEL_THRESHOLDS, total) - 1


def level_label(level):
    return f"LV.{level}/{MAX_LEVEL}"


def total_label(parent, x, y, total, ink, max_width, scale):
    amount = f"{total:,}"
    if text_width(amount, scale) > max_width:
        amount = short_tokens(total)
    lettering(parent, x, y, amount, ink, scale)


def animate(parent, attribute, values, times, duration, begin="0s", transform=False):
    attrs = dict(attributeName=attribute, values=values, keyTimes=times, dur=duration,
                 begin=begin, repeatCount="indefinite", calcMode="discrete")
    if transform:
        return node(parent, "animateTransform", type="translate", **attrs)
    return node(parent, "animate", **attrs)


def reveal(defs, parent, name, x, y, width, height, pitch):
    clip = node(defs, "clipPath", id=name, clipPathUnits="userSpaceOnUse")
    mask = rect(clip, x, y, width, height, "#fff")
    steps = list(range(0, width, pitch)) + [width]
    node(mask, "animate", attributeName="width", values=";".join(map(str, steps)),
         calcMode="discrete", begin="0s", dur="960ms", fill="freeze")
    return node(parent, "g", **{"clip-path": f"url(#{name})"})


# (inset from the side, minimum y) of the stepped kiln opening.
SHOULDERS = ((0, 16), (3, 11), (7, 7), (11, 4), (16, 2), (22, 0))


def fit_mascot(stage, x, y, scale, viewport, kind, amplitude, shape):
    w, h = viewport
    frames = [*stage["frames"], stage["blink"]]
    # One bounding span per occupied column, across all four poses.
    spans = []
    for col in range(32):
        ys = [row for frame in frames for row, pixels in enumerate(frame) if pixels[col] != "."]
        if ys:
            spans.append((col, min(ys), max(ys) + 1))
    left, right = spans[0][0], spans[-1][0] + 1
    top = min(lo for _, lo, _ in spans)
    bottom = max(hi for _, _, hi in spans)
    drift = amplitude if kind in ("sway", "wiggle") else 0
    rise = 0 if drift else amplitude
    for size in range(scale, 0, -1):
        xmin, xmax = 1 + drift - left*size, w - 1 - drift - right*size
        if xmin > xmax:
            continue
        px = max(xmin, min(x + (scale - size)*16, xmax))
        ymin, ymax = 1 + rise - top*size, h - 1 - bottom*size
        for col, lo, hi in spans:
            side = px + col*size - drift
            if shape == "arch":
                side = min(side, w - px - (col + 1)*size - drift)
                roof = next(dy for inset, dy in reversed(SHOULDERS) if side >= inset)
                ymin = max(ymin, roof + 1 + rise - lo*size)
            elif shape == "compact" and side < 10:
                # The left edge shares the card's 10 px rounded frame.
                ymin = max(ymin, 10 + rise - lo*size)
                ymax = min(ymax, h - 10 - hi*size)
        if ymin <= ymax:
            py = max(ymin, min(y + (scale - size)*bottom, ymax))
            return px, py, size, top
    raise ValueError("mascot does not fit the portrait window at integer scale")


def draw_mascot(parent, mascot, mode, level, x, y, scale, viewport, shape):
    stage = mascot.stage(level)
    palette = mascot.palettes[mode]
    motion = stage.get("motion", {})
    kind = motion.get("type", "bob")
    amplitude = motion.get("amplitude_px", scale)
    period = motion.get("period_s", 1.6)
    x, y, scale, top = fit_mascot(stage, x, y, scale, viewport, kind, amplitude, shape)
    local = group(parent, x, y, scale)
    aura = stage.get("aura")
    glow_strength = aura["glow"] if aura is not None else level
    if glow_strength:
        opacity = 5 + (5 if aura is not None else 2) * glow_strength
        glow = node(local, "g", opacity=f"{opacity / 100:.2f}")
        r = 8 + (2 if aura is not None else 1) * glow_strength
        disk = ["".join("g" if (col - r)**2 + (row - r)**2 <= r*r else "."
                        for col in range(2*r + 1)) for row in range(2*r + 1)]
        raster(group(glow, 16 - r, 21 - r), disk, {"g": palette["h" if level < 6 else "g"]})
    moving = node(parent, "g")
    a = amplitude
    poses = {"bob": (f"0 0;0 {-a};0 0", "0;0.4;0.8"),
             "hop": (f"0 0;0 {-a};0 0", "0;0.55;0.75"),
             "sway": (f"0 0;{-a} 0;0 0;{a} 0", "0;0.25;0.5;0.75"),
             "wiggle": (f"0 0;{-a} 0;{a} 0;0 0", "0;0.45;0.55;0.65")}
    values, times = poses[kind]
    animate(moving, "transform", values, times, f"{period}s", transform=True)
    bob = group(moving, x, y, scale)
    awake = node(bob, "g")
    animate(awake, "display", "inline;none;inline", "0;0.9375;0.975", "4.8s")
    for i, (rows, states) in enumerate(zip(stage["frames"], (
        "visible;hidden;visible;hidden", "hidden;visible;hidden;hidden",
        "hidden;hidden;hidden;visible",
    ))):
        frame = node(awake, "g", visibility="visible" if i == 0 else "hidden")
        animate(frame, "visibility", states, "0;0.25;0.5;0.75", "960ms")
        raster(frame, rows, palette)
    blink = node(bob, "g", visibility="hidden")
    animate(blink, "visibility", "hidden;visible;hidden", "0;0.9375;0.975", "4.8s")
    raster(blink, stage["blink"], palette)

    embers = aura["embers"] if aura is not None else 1 + level // 2
    particles = group(parent, x, y, scale)
    for dx, dy, sprite, phase in PARTICLES[:embers]:
        origin = group(particles, dx, dy)
        fleck = node(origin, "g", opacity="0")
        animate(fleck, "transform", "0 0;0 -2;1 -4;1 -6;2 -8;2 -10",
                "0;0.17;0.34;0.51;0.68;0.85", "2.8s", phase, True)
        animate(fleck, "opacity", "0;1;0.6;0", "0;0.17;0.68;0.85", "2.8s", phase)
        raster(fleck, mascot.particles[sprite], palette)
    return x + 16 * scale, y + top * scale


def sun(parent, x, y, palette):
    raster(group(parent, x, y), [
        "....SSS....", "..SSCCCSS..", ".SCCCCCCCS.", ".SCCCCCCCS.",
        "SCCCCCCCCCS", "SCCCCCCCCCS", "SCCCCCCCCCS",
        ".SCCCCCCCS.", ".SCCCCCCCS.", "..SSCCCSS..", "....SSS....",
    ], {"S": palette["S"], "C": palette["C"]})


def clouds(parent, palette):
    for x, y in ((5, 18), (72, 28), (42, 7)):
        drift = node(group(parent, x, y), "g")
        animate(drift, "transform", "0 0;1 0;2 0;3 0;2 0;1 0",
                "0;0.18;0.36;0.54;0.72;0.9", "16s", transform=True)
        raster(drift, ["....aaa......", "..aaaaaaa....", "aaaaaaaaaaaaa", "..bbbbbbbbb.."],
               {"a": palette["B"], "b": palette["A"]})


def gain_popup(parent, value, x, y, scale, bright_sky):
    if value <= 0:
        return
    label = "+" + short_tokens(value)
    popup = node(group(parent, x, y, scale), "g", opacity="0")
    animate(popup, "opacity", "0;0.55;1;0.55;0", "0;0.42;0.45;0.60;0.64", "8s")
    animate(popup, "transform", "0 0;0 -1;0 -2;0 -3", "0;0.45;0.55;0.60", "8s", transform=True)
    rect(popup, -3, -2, text_width(label) + 6, 11, "#fff0cd" if bright_sky else "#292339", 2)
    lettering(popup, 0, 0, label, "#5c413c" if bright_sky else "#ffd794")


def landscape(defs, parent, mode, sky, data, mascot, x, y, w, h, scale, crop=(0, 0),
              actor=None, full=False, shape="rectangle"):
    """A viewport onto the native sprite grid. Actor coordinates are source cells."""
    viewport = group(parent, x, y)
    clip = node(defs, "clipPath", id="landscape")
    rect(clip, 0, 0, w, h, "white")
    window = node(viewport, "g", **{"clip-path": "url(#landscape)"})
    world = group(window, -crop[0] * scale, -crop[1] * scale, scale)
    palette = SCENE["palettes"][sky]
    layers = SCENE["layers"]
    # All rows of this particular sky share a four-cell horizontal period.
    period = 4 if all(r[4:] == r[:-4] for r in layers["sky"]) else SCENE["width"]
    pattern = node(defs, "pattern", id="sky", width=period, height=SCENE["height"],
                   patternUnits="userSpaceOnUse")
    raster(pattern, [r[:period] for r in layers["sky"]], palette)
    rect(world, 0, 0, SCENE["width"], SCENE["height"], "url(#sky)")
    right = crop[0] + w // scale
    if sky == "day":
        sun(world, right - 23, crop[1] + (4 if full else 8), palette)
        clouds(world, palette)
    elif sky == "dawn":
        sun(world, 58 if full else right - 13, crop[1] + 34, palette)
    if sky in ("dawn", "dusk"):
        for px, py in ((6, 47), (76, 54), (179, 57)):
            haze = node(group(world, px, py), "g", opacity="0.42")
            raster(haze, [".........SSSSSSSS........", "....SSSSSSSSSSSSSSSSS....",
                          "SSSSSSSSSSSSSSSSSSSSSSSSS"], {"S": palette["S"]})
    if sky == "night":
        raster(world, layers["decor"], {"M": palette["M"]})
    for ink, phase in zip("ABC", ("0s", "-1.6s", "-3.2s")):
        if sky != "night" and not (sky == "dusk" and ink in "BC"):
            continue
        stars = node(world, "g")
        animate(stars, "opacity", "1;0.42;0.72;1", "0;0.25;0.55;0.8", "4.8s", phase)
        raster(stars, layers["decor"], {ink: palette[ink]})
    if sky == "night":
        meteor = node(world, "g", opacity="0")
        animate(meteor, "opacity", "0;0.5;1;0.5;0", "0;0.86;0.87;0.88;0.90", "12s")
        animate(meteor, "transform", "0 0;0 0;-2 1;-5 2;-8 4",
                "0;0.86;0.87;0.88;0.90", "12s", transform=True)
        raster(meteor, layers["decor"], {"S": palette["C"]})
    raster(world, layers["fg"], palette)
    anchor = SCENE["anchors"]["flame"]
    fx, fy, fs = actor or (anchor["x"], anchor["y"], 1)
    center, top = draw_mascot(window, mascot, mode, data["level"], (fx - crop[0]) * scale,
                              (fy - crop[1]) * scale, fs * scale, (w, h), shape)
    if data["daily"]:
        gain_scale = 2 if full else 1
        gain_width = text_width("+" + short_tokens(data["daily"][-1]), gain_scale)
        gain_x = max(4, min(center - gain_width // 2, w - gain_width - 4))
        gain_popup(window, data["daily"][-1], gain_x, max(9, top - 12), gain_scale,
                   sky in ("dawn", "day"))


def daily_bins(values):
    positive = sorted(v for v in values if v > 0)
    if not positive:
        return [0] * len(values)
    cuts = [positive[(len(positive) * q - 1) // 4] for q in (1, 2, 3)]
    return [1 + sum(v > cut for cut in cuts) if v else 0 for v in values]


def last_days(data, count):
    return ([0] * count + daily_bins(data["daily"]))[-count:]


def record_end(data):
    return date.fromisoformat(data["start"]) + timedelta(days=max(0, len(data["daily"]) - 1))


def coals(defs, parent, name, bins, x, y, rows, step, size, ramp):
    columns = (len(bins) + rows - 1) // rows
    width = (columns - 1) * step + size
    empty = []
    lit = defaultdict(list)
    glints = []
    for i, intensity in enumerate(bins):
        col, row = divmod(i, rows)
        px, py = x + col * step, y + row * step
        cell = box_path(px, py, size, size)
        empty.append(cell)
        if intensity:
            lit[intensity].append(cell)
        if intensity >= 3 and size >= 5:
            glints.append(box_path(px + 1, py + 1, size // 2, 1))
    path(parent, empty, ramp[0])
    hot = reveal(defs, parent, name, x, y, width, rows * step, step)
    for intensity, commands in lit.items():
        path(hot, commands, ramp[intensity])
    if glints:
        path(hot, glints, "#ffe6b1")


# From cold ash to a two-tongued flame. Digits index the theme's ember ramp.
# All marks share the same baseline within an 8×8 tile.
EMBER_MARKS = (
    ("..000...", "...0...."),
    ("...11...", ".11111..", "1111111.", "..111..."),
    ("...22...", "..22221.", ".2232211", "1122211.", "..111..."),
    ("....3...", "...32...", "..3232..", ".233322.", "22343221", ".222211.", "..111..."),
    ("....4...", "...34...", ".3.43...", ".33433..", "..34432.", ".2344322", "12233221", "..2221.."),
)


def ember(parent, x, y, grade, palette):
    rows = EMBER_MARKS[grade]
    raster(group(parent, x, y + 8 - len(rows)), rows, palette)


def lit_week(parent, x, y, week, weeks):
    column = group(parent, x, y)
    node(column, "animate", attributeName="opacity", values="0.82;1", begin="0s",
         dur=f"{240 + 720 * (week + 1) // weeks}ms", fill="freeze")
    return column


def calendar(parent, data, x, y, step, size, ramp, label, accent):
    # The snapshot ends on Sunday. Columns are whole Monday–Sunday weeks.
    start = date.fromisoformat(data["start"])
    end = record_end(data)
    padding = 6 - end.weekday()
    monday = end + timedelta(days=padding - 363)
    offset = (monday - start).days
    days = data["daily"]
    values = [days[i] if 0 <= i < len(days) else 0 for i in range(offset, offset + 364)]
    for col in range(52):
        day = monday + timedelta(days=col * 7)
        if col == 0 or (day.day <= 7 and 3 <= col < 51):
            lettering(parent, x + col * step, y - 14, MONTHS[day.month - 1], label)
    for i, name in enumerate(("MON", "WED", "FRI")):
        lettering(parent, x - 25, y + i * 2 * step + (size - 7) // 2, name, label)
    palette = {str(i): color for i, color in enumerate(ramp)}
    bins = daily_bins(values)
    for week in range(52):
        column = lit_week(parent, x + week * step, y, week, 52)
        for weekday, grade in enumerate(bins[week * 7:(week + 1) * 7]):
            ember(column, 0, weekday * step, grade, palette)
    bottom = y + 6 * step + size + 8
    lettering(parent, x, bottom, "DAILY BURN", label)
    right = x + 51 * step + size
    lettering(parent, right - 111, bottom, "LESS", label)
    for j in range(len(ramp)):
        ember(parent, right - 80 + 10 * j, bottom - 1, j, palette)
    lettering(parent, right - 23, bottom, "MORE", accent)


def level_mark(parent, x, y, level, bg, fg):
    rect(parent, x, y, 59, 16, bg, 2)
    label = level_label(level)
    lettering(parent, x + (59 - text_width(label)) // 2, y + 4, label, fg)


def scene_card(defs, card, mode, sky, data, mascot):
    p = THEMES[mode]
    ink, label, accent = ((p["ink"], p["sub"], p["accent"]) if mode == "light"
                          else (p["chalk"], p["key"], p["coal"][4]))
    level = data["level"]
    landscape(defs, card, mode, sky, data, mascot, 0, 0, 846, 225, SCENE["scale"], full=True)
    lettering(card, 22, 20, mascot.name, accent)
    lettering(card, 21, 34, mascot.stage(level)["name"], ink, 2)
    # A ten-notch enamel plate sits below the logs.
    rect(card, 18, 204, 128, 16, p["tray"], 3)
    level_mark(card, 18, 204, level, p["coal"][4], "#382a38")
    for j in range(MAX_LEVEL):
        rect(card, 82 + 6 * j, 210, 4, 4, p["coal"][4 if j < level else 0])
    lettering(card, 245, 23, "TOKENS BURNED", label, 2)
    total_label(card, 243, 45, data["total"], ink, 456, 4)
    rect(card, 711, 25, 2, 48, p["coal"][0])
    lettering(card, 720, 25, "STREAK", label)
    lettering(card, 719, 52, f'{data["streak"]:,} DAYS', accent, 2)
    tray = SCENE["light_calendar_tray"] if mode == "light" else dict(
        background=p["tray"], border=p["coal"][0], label=p["key"],
        more=p["chalk"], embers=p["coal"],
    )
    rect(card, 218, 91, 604, 122, tray["border"], 6)
    rect(card, 219, 92, 602, 120, tray["background"], 5)
    calendar(card, data, 270, 120, 10, 8, tray["embers"], tray["label"], tray["more"])
    login_signature(card, data.get("login"), (822, 221), 1, 40, p["key"])


def compact(defs, card, mode, sky, data, mascot):
    p = THEMES[mode]
    level = data["level"]
    rect(card, 0, 0, 336, 64, p["paper"])
    landscape(defs, card, mode, sky, data, mascot, 0, 0, 66, 64, 1, (0, 8),
              actor=(2, 8, 2), shape="compact")
    rect(card, 66, 0, 2, 64, p["rule"])
    identity = f"{mascot.name} · {level_label(level)}"
    lettering(card, 78, 11, identity, p["accent"])
    stage = mascot.stage(level)["name"]
    lettering(card, 325 - text_width(stage), 11, stage, p["sub"])
    total_label(card, 77, 27, data["total"], p["ink"], 248, 2)
    lettering(card, 78, 48, "TOKENS BURNED", p["sub"])
    coals(defs, card, "week", last_days(data, 7), 285, 49, 1, 6, 4,
          PAPER_COAL if mode == "light" else p["coal"])
    login_signature(card, data.get("login"), (325, 61), 1, 16, p["sub"])


# A stepped cast-iron arch. Every pair of opposing shoulders shares one height.
def arch(x, y, w, h):
    left = [(0, h), SHOULDERS[0]]
    for (_, top), (next_offset, next_top) in zip(SHOULDERS, SHOULDERS[1:]):
        left.extend(((next_offset, top), (next_offset, next_top)))
    points = left + [(w - a, b) for a, b in reversed(left)]
    return "M" + " ".join(f"{x+a} {y+b}" for a, b in points) + "z"


def short_tokens(n):
    for unit, suffix in ((10**12, "T"), (10**9, "B"), (10**6, "M"), (10**3, "K")):
        if n >= unit:
            return f"{n // unit:,}{suffix}"
    return str(n)


def tick_label(value):
    for divisor, unit in ((10**12, "T"), (10**9, "B"), (10**6, "M"), (10**3, "K")):
        if value >= divisor and value % divisor == 0:
            return f"{value // divisor:,}{unit}"
    return f"{value:,}"


def kiln_gauge(defs, card, mode, sky, data, mascot):
    p = THEMES[mode]
    body, metal, edge, shadow, ink, copper = KILNS[mode]
    level, total = data["level"], data["total"]
    rect(card, 0, 0, 448, 146, body)
    for x in (7, 437):
        for y in (7, 135):
            rect(card, x, y, 4, 4, edge)
            rect(card, x + 1, y + 1, 2, 1, shadow)
    path(card, arch(16, 12, 108, 98), shadow)
    path(card, arch(18, 12, 104, 94), edge)
    path(card, arch(21, 15, 98, 87), metal)
    opening = arch(24, 19, 92, 75)
    clip = node(defs, "clipPath", id="port")
    path(clip, opening, "white")
    port = node(card, "g", **{"clip-path": "url(#port)"})
    landscape(defs, port, mode, sky, data, mascot, 24, 19, 92, 75, 1, actor=(13, 8, 2), shape="arch")
    # Fourteen air inlets double as a fortnight's burn record.
    rect(card, 21, 96, 98, 14, shadow, 2)
    coals(defs, card, "intake", last_days(data, 14), 24, 100, 1, 7, 5,
          p["coal"])
    lettering(card, 70 - text_width(mascot.name) // 2, 117, mascot.name, ink)
    name = mascot.stage(level)["name"]
    lettering(card, 70 - text_width(name) // 2, 129, name, metal)
    rect(card, 135, 14, 1, 117, edge)
    lettering(card, 150, 16, "KILN GAUGE", metal)
    maximum = level == MAX_LEVEL
    low = LEVEL_THRESHOLDS[level]
    high = low if maximum else LEVEL_THRESHOLDS[level + 1]
    span = 1 if maximum else high - low
    used = span if maximum else total - low
    percent = 100 * used // span
    lettering(card, 149, 32, "MAX" if maximum else f"{percent}%", ink, 4)
    level_text = level_label(level)
    lettering(card, 427 - text_width(level_text), 16, level_text, metal)
    status = "FINAL LEVEL" if maximum else f"TO LEVEL {level + 1}"
    lettering(card, 427 - text_width(status, 2), 42, status, copper, 2)
    rect(card, 148, 69, 280, 26, edge, 4)
    rect(card, 150, 71, 276, 22, shadow, 3)
    count = 24 * used // span
    for j in range(24):
        x = 155 + j * 11
        color = p["coal"][1 + j * 4 // count] if j < count else "#566063"
        rect(card, x, 75, 8, 14, color)
        if j < count:
            rect(card, x + 1, 76, 6, 2, "#ffd39a")
    for i in range(13):
        rect(card, 155 + i * 22, 96, 1, 4 if i % 3 == 0 else 2, metal)
    ticks = [(151, low)]
    if not maximum:
        if span % 2 == 0:
            ticks.append((282, (low + high) // 2))
        ticks.append((420, high))
    for x, value in ticks:
        label = tick_label(value)
        if x == 282:
            x -= text_width(label) // 2
        if x == 420:
            x -= text_width(label)
        lettering(card, x, 104, label, metal)
    lettering(card, 150, 122, f'{total:,} BURNED', ink)
    login_signature(card, data.get("login"), (427, 140), 1, 40, metal)


def achievement_card(defs, card, mode, sky, data, mascot):
    if mode == "light":
        paper, bar, ink, muted, foil = "#f8e6d1", "#603f48", "#4a303e", "#76505a", "#ad604b"
    else:
        paper, bar, ink, muted, foil = "#251f32", "#3d3247", "#ffedda", "#c9afc7", "#ffb07c"
    p = THEMES[mode]
    rect(card, 0, 0, 504, 174, paper)
    rect(card, 0, 0, 504, 26, bar)
    for i, color in enumerate(("#d48b79", "#e7bd8f", "#acb9a5")):
        rect(card, 15 + 10 * i, 10, 5, 5, color, 2)
    lettering(card, 56, 9, "EMBER JOURNAL", "#fff0da")
    end = record_end(data)
    stamp = end.isoformat()
    lettering(card, 489 - text_width(stamp), 9, stamp, "#ebd7c7")

    # Perforated foil keeps the portrait and the ten-level signature together.
    rect(card, 17, 37, 113, 100, foil)
    for px in range(21, 126, 8):
        rect(card, px, 37, 3, 3, paper)
        rect(card, px, 134, 3, 3, paper)
    for py in range(43, 131, 8):
        rect(card, 17, py, 3, 3, paper)
        rect(card, 127, py, 3, 3, paper)
    landscape(defs, card, mode, sky, data, mascot, 23, 44, 101, 71, 1, (0, 4), actor=(15, 8, 2))
    signature = f'{mascot.name} {level_label(data["level"])}'
    lettering(card, 73 - text_width(signature) // 2, 121, signature, "#302433")

    earned = max(n for n in (0, 1, 3, 7, 14, 21, 30, 60, 90, 180, 365) if n <= data["streak"])
    lettering(card, 152, 42, "STREAK SEAL" if earned else "FIRST SEAL PENDING", muted)
    lettering(card, 150, 59, f"{earned} DAYS", ink, 4)
    since = "NO ACTIVE STREAK"
    if earned:
        skip_today = bool(data["daily"]) and data["daily"][-1] == 0
        first = end - timedelta(days=data["streak"] - 1 + skip_today)
        since = f"SINCE {MONTHS[first.month - 1]} {first.day:02d}"
    lettering(card, 152, 102, since, muted)
    lettering(card, 152, 119, f'{data["total"]:,} TOKENS', muted)
    rect(card, 409, 40, 1, 90, foil)
    lettering(card, 425, 43, "LAST 21D", muted)
    recent = data["daily"][-21:]
    bins = daily_bins([0] * (21 - len(recent)) + recent)
    ramp = PAPER_COAL if mode == "light" else p["coal"]
    for week in range(3):
        column = lit_week(card, 435 + 10 * week, 59, week, 3)
        for day, grade in enumerate(bins[week * 7:(week + 1) * 7]):
            rect(column, 0, 10 * day, 7, 7, ramp[grade])
            if grade >= 3:
                rect(column, 1, 10 * day + 1, 3, 1, "#ffe6b1")
    rect(card, 14, 146, 476, 1, foil)
    path(card, "M18 153h3v2h2v2h2v2h-2v2h-2v2h-3v-3h2v-4h-2z", foil)
    words = "'A LITTLE LIGHT, KEPT DAILY.'" if earned else "'ONE SPARK WILL DO.'"
    lettering(card, 34, 155, words, ink)
    login_signature(card, data.get("login"), (489, 162), 1, 40, muted)


DRAW = {"scene-card": scene_card,
        "compact": compact, "kiln-gauge": kiln_gauge, "achievement-card": achievement_card}


def badge(theme, mode, data, mascot=None, sky=None):
    data = dict(data, level=level_for(data["total"]))
    if mascot is None:
        mascot = load_mascot()
    if sky is None:
        sky = "day" if mode == "light" else "night"
    w, h = SIZES[theme]
    root = ET.Element("svg", {"xmlns": NS, "width": str(w), "height": str(h),
                      "viewBox": f"0 0 {w} {h}", "shape-rendering": "crispEdges",
                      "role": "img", "aria-labelledby": "title desc"})
    stage = mascot.stage(data["level"])["name"]
    node(root, "title", id="title").text = (
        f'{mascot.name} · {level_label(data["level"])} {stage} · {data["total"]:,} tokens burned')
    node(root, "desc", id="desc").text = (
        f'{theme}, {mode}. Level {data["level"]}, {data["streak"]} day streak. ' +
        {"scene-card": "52 weeks of daily token usage by the campfire.",
         "compact": "Seven coals show the last seven days.",
         "kiln-gauge": "The tube measures progress within the level. The 14 vents show daily burn.",
         "achievement-card": "Streak milestone and the most recent 21 days of token usage."}[theme])
    defs = node(root, "defs")
    clip = node(defs, "clipPath", id="frame")
    rect(clip, 0, 0, w, h, "white", 10)
    card = node(root, "g", **{"clip-path": "url(#frame)"})
    DRAW[theme](defs, card, mode, sky, data, mascot)
    border = KILNS[mode][2] if theme == "kiln-gauge" else THEMES[mode]["rule"]
    rim = rect(card, 0, 0, w, h, "none", 10)
    rim.set("stroke", border)
    rim.set("stroke-width", "2")
    return ET.tostring(root, encoding="utf-8", xml_declaration=True)


def badge_filename(theme, mascot_name, mode):
    return f"{theme}-{mascot_name.lower()}-{mode}.svg"


def generate(data, mascot_name=CHARACTER_NAME, sprite_file=None, output_dir=HERE / "out"):
    selected = mascot_name.upper()
    if selected not in MASCOT_FILES:
        raise ValueError(f"unknown mascot: {mascot_name}")
    # Prepare both sets before replacing files so a bad sprite leaves the previous set intact.
    outputs = {}
    for name in MASCOT_FILES:
        mascot = load_mascot(name, sprite_file if name == selected else None)
        for theme in DRAW:
            for mode in THEMES:
                filename = badge_filename(theme, name, mode)
                raw = badge(theme, mode, data, mascot)
                if len(raw) >= 200_000:
                    raise ValueError(f"{filename} exceeds 200 KB")
                outputs[filename] = raw
    output_dir.mkdir(parents=True, exist_ok=True)
    for filename, raw in outputs.items():
        (output_dir / filename).write_bytes(raw)


def gallery_label(label, scale):
    w = text_width(label, scale)
    h = (FONT["cell"][1] + int("," in label)) * scale
    svg = ET.Element("svg", {"xmlns": NS, "viewBox": f"0 0 {w} {h}", "width": str(w),
                     "height": str(h), "shape-rendering": "crispEdges", "role": "img",
                     "aria-label": label})
    lettering(svg, 0, 0, label, "currentColor", scale)
    return ET.tostring(svg, encoding="unicode")


def gallery(mascot_name=CHARACTER_NAME):
    page = ['''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>tokenfire · Badge themes</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f2eee7;color:#322b36}
main{max-width:1900px;margin:auto;padding:40px clamp(14px,4vw,60px) 48px}
header{display:flex;align-items:end;justify-content:space-between;gap:24px;flex-wrap:wrap;border-bottom:2px solid #493c43;padding-bottom:24px}
h1,h2,p,figure{margin:0;line-height:1}header p{color:#9b4538;margin-bottom:14px}
.controls{display:flex;gap:18px;flex-wrap:wrap}fieldset{border:0;margin:0;padding:0;display:flex;gap:4px;flex-wrap:wrap}
legend{margin:0 0 8px;color:#6b5c63;padding:0}label{cursor:pointer;display:flex;align-items:center;gap:5px;border:1px solid #c6b9ae;padding:8px;border-radius:4px;background:#fffaf1}
input{accent-color:#924633;margin:0}section{margin-top:32px}h2{margin-bottom:12px}
.proofs{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}
figure{border:1px solid #cfbfaf;background:#fff;color:#685a5f;border-radius:8px;padding:14px}
figure.night{background:#0d1117;color:#bac1cb;border-color:#283441}
main[data-surface="white"] figure{background:#fff;color:#685a5f;border-color:#cfbfaf}
main[data-surface="night"] figure{background:#0d1117;color:#bac1cb;border-color:#283441}
figcaption{display:flex;justify-content:space-between;align-items:center;gap:10px}
.proof{min-height:112px;display:grid;place-items:center;padding:18px 0 8px}
img{display:block;max-width:100%;height:auto;image-rendering:pixelated}
svg{display:block;max-width:100%;height:auto}@media(max-width:1020px){.proofs{grid-template-columns:minmax(0,1fr)}}
</style></head><body><main><header><div>''']
    switches = [f'main[data-mascot="{name.lower()}"] .proofs:not([data-mascot="{name.lower()}"])'
                for name in MASCOT_FILES]
    page[0] = page[0].replace("</style>", ",\n".join(switches) + "{display:none}\n</style>")
    page.extend(("<p>", gallery_label("TOKENFIRE", 2), "</p><h1>",
                 gallery_label("Badge themes", 4), '</h1></div><div class="controls">'))
    for key, title, options, selected in (
        ("mascot", "Mascot", MASCOT_FILES, mascot_name.upper()),
        ("sample", "Total tokens", [f"{n:,}" for n in PREVIEW_TOTALS], f"{PREVIEW_TOTALS[0]:,}"),
        ("surface", "Preview surface", ("Match", "White", "Night"), "Match"),
    ):
        page.extend(("<fieldset><legend>", gallery_label(title, 1), "</legend>"))
        for option in options:
            checked = " checked" if option == selected else ""
            value = option.lower().replace(",", "")
            page.append(f'<label><input id="{key}-{value}" type="radio" name="{key}" '
                        f'value="{value}" aria-label="{option}"{checked}>'
                        f'{gallery_label(option, 1)}</label>')
        page.append("</fieldset>")
    page.append("</div></header>")
    for theme, (w, h) in SIZES.items():
        page.extend(("<section><h2>", gallery_label(theme.replace("-", " "), 2), "</h2>"))
        for name in MASCOT_FILES:
            page.append(f'<div class="proofs" data-mascot="{name.lower()}">')
            for mode in ("light", "dark"):
                surface = "night" if mode == "dark" else "day"
                filename = badge_filename(theme, name, mode)
                page.extend((f'<figure class="{surface}"><figcaption>',
                             gallery_label(mode, 1), gallery_label(f"{w} X {h}", 1),
                             f'</figcaption><div class="proof"><img src="out/{filename}" data-file="{filename}" '
                             f'width="{w}" height="{h}" alt="{name} · tokenfire {theme}, {mode} palette">'
                             '</div></figure>'))
            page.append("</div>")
        page.append("</section>")
    page.append("""</main><script>
const gallery = document.querySelector("main");
function syncGallery() {
  for (const input of gallery.querySelectorAll("input:checked")) {
    gallery.dataset[input.name] = input.value;
  }
  const primary = gallery.querySelector('input[name="sample"]').value;
  const base = gallery.dataset.sample === primary ? "out" : "out/samples/" + gallery.dataset.sample;
  for (const img of gallery.querySelectorAll("img[data-file]")) {
    const path = base + "/" + img.dataset.file;
    if (img.getAttribute("src") !== path) img.setAttribute("src", path);
  }
}
gallery.addEventListener("change", syncGallery);
window.addEventListener("pageshow", syncGallery);
syncGallery();
</script></body></html>\n""")
    (HERE / "index.html").write_text("".join(page), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mascot", type=str.upper, choices=MASCOT_FILES, default=CHARACTER_NAME,
                        help="mascot initially selected in the gallery (both sets are built)")
    parser.add_argument("--sprite-file", type=Path, help="override the selected mascot's JSON file")
    args = parser.parse_args()
    try:
        generate(dict(SAMPLE, login=SAMPLE_LOGIN), args.mascot, args.sprite_file)
        for total in PREVIEW_TOTALS[1:]:
            generate(dict(sample_data(total), login=SAMPLE_LOGIN), args.mascot, args.sprite_file,
                     HERE / "out" / "samples" / str(total))
    except FileNotFoundError as exc:
        parser.exit(2, f"Missing sprite asset: {exc.filename}\n")
    gallery(args.mascot)

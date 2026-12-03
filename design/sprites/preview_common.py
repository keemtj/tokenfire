#!/usr/bin/env python3
"""Render the light and dark sprite strips with Python's standard library."""

import json
from itertools import groupby
from pathlib import Path
from xml.etree import ElementTree as ET


DISPLAY_NAME = "TOCHI"
HERE = Path(__file__).resolve().parent
COLUMN = 90
RAIL = 90
ROW = 118
THEMES = {
    "light": ("#faf6f0", "#392b39", "#745563", "#dfd2ce"),
    "dark": ("#201c29", "#fff2df", "#c3a4b4", "#483d4b"),
}


def tag(parent, tag_name, **attrs):
    return ET.SubElement(parent, tag_name, {k: str(v) for k, v in attrs.items()})


def path_data(pixels):
    """Join adjacent unit squares into horizontal runs."""
    parts = []
    for y, row in groupby(sorted((y, x) for x, y in pixels), key=lambda p: p[0]):
        xs = [x for _, x in row]
        for _, run in groupby(enumerate(xs), key=lambda p: p[1] - p[0]):
            span = [x for _, x in run]
            parts.append(f"M{span[0]} {y}h{len(span)}v1h-{len(span)}z")
    return "".join(parts)


def paint(parent, cells, palette):
    by_color = {}
    for xy, color in cells.items():
        if color != ".":
            by_color.setdefault(color, []).append(xy)
    for color, pixels in by_color.items():
        tag(parent, "path", fill=palette[color], d=path_data(pixels))


def bitmap(rows):
    return {(x, y): c for y, row in enumerate(rows) for x, c in enumerate(row)}


def lettering(parent, font, label, cx, y, color, scale=1):
    width = font["cell"][0]
    advance = width + font["spacing"]
    length = len(label) * advance - font["spacing"]
    x = cx - length * scale // 2
    pixels = [(i * advance + col, row) for i, ch in enumerate(label.upper())
              for (col, row), bit in bitmap(font["glyphs"][ch]).items() if bit == "1"]
    tag(parent, "path", d=path_data(pixels), fill=color,
        transform=f"translate({x} {y}) scale({scale})")


def steps(parent, attr, values, times, period):
    tag(parent, "animate", attributeName=attr, values=values, keyTimes=times,
        dur=f"{period:g}s", calcMode="discrete", repeatCount="indefinite")


def motion(parent, spec):
    a = spec["amplitude_px"]
    sequences = {
        "bob": ([(0, 0), (0, -a), (0, 0)], "0;.44;1"),
        "hop": ([(0, 0), (0, -1), (0, -a), (0, -1), (0, 0), (0, 0)],
                "0;.20;.28;.44;.52;1"),
        "sway": ([(0, 0), (-a, 0), (0, 0), (a, 0), (0, 0)], "0;.2;.45;.68;1"),
        "wiggle": ([(0, 0), (-a, 0), (a, 0), (-a, 0), (0, 0), (0, 0)],
                   "0;.18;.26;.34;.42;1"),
    }
    offsets, times = sequences[spec["type"]]
    tag(parent, "animateTransform", attributeName="transform", type="translate",
        values=";".join(f"{x} {y}" for x, y in offsets), keyTimes=times,
        dur=f'{spec["period_s"]}s', calcMode="discrete", repeatCount="indefinite")


def glow(parent, body, strength, palette):
    if strength == 0:
        return
    # Build stepped bands from the outline so the halo follows each flame tip.
    halo = tag(parent, "g", opacity=".7")
    steps(halo, "opacity", ".7;.86;1;.86;.7", "0;.22;.46;.72;1", 2.6)
    edge = body
    for distance in range(1, strength + 1):
        expanded = edge | {(x + dx, y + dy) for x, y in edge
                           for dx, dy in ((0, 1), (0, -1), (1, 0), (-1, 0))}
        tag(halo, "path", d=path_data(expanded - edge), fill=palette["h"],
            opacity=round(.09 + .07 * (strength - distance + 1), 2))
        edge = expanded


def ember_defs(defs, particles, theme, palette):
    for name, rows in particles.items():
        group = tag(defs, "g", id=f"{theme}-{name}")
        paint(group, bitmap(rows), palette)


def embers(parent, count, body, theme):
    left = min(x for x, _ in body)
    right = max(x for x, _ in body)
    top = min(y for _, y in body)
    # Two staggered streams frame the face, even on the compact early stages.
    origins = [(left-2, 23), (right+1, 15), (left+2, top+6), (right-4, top+3),
               (right+1, 28), (left-2, 12), (11, top+1), (22, top+9)]
    for i, (x, y) in enumerate(origins[:count]):
        group = tag(parent, "g", transform=f"translate({x} {y})")
        dust = tag(group, "g")
        period = 1.8 + (i % 3) * .35
        phase = -round(period * ((i * .37 + .12) % 1), 2)
        common = dict(dur=f"{period}s", begin=f"{phase}s", calcMode="discrete",
                      repeatCount="indefinite")
        dx = -1 if i % 2 == 0 else 1
        tag(dust, "animateTransform", type="translate", attributeName="transform",
            values=f"0 0;0 -1;{dx} -3;{dx} -5;{2*dx} -7", **common)
        tag(dust, "animate", attributeName="opacity", values=".45;.95;1;.6;0", **common)
        particle = "ember" if i in (3, 5, 7) else "spark"
        tag(dust, "use", href=f"#{theme}-{particle}")


def sprite(parent, level, theme, palette):
    frames = [bitmap(r) for r in [*level["frames"], level["blink"]]]
    static = {p: c for p, c in frames[0].items() if all(f[p] == c for f in frames[1:])}
    body = {p for p, c in frames[0].items() if c != "."}
    moving = tag(parent, "g")
    motion(moving, level["motion"])
    glow(moving, body, level["aura"]["glow"], palette)
    paint(moving, static, palette)
    # The common pixels persist while exclusive, transparent patches alternate.
    awake = tag(moving, "g")
    blink_time = 3.7 + level["id"] * .13
    steps(awake, "visibility", "visible;hidden;visible;visible", "0;.88;.92;1", blink_time)
    cycle = (0, 1, 0, 2, 0)
    for index, frame in enumerate(frames):
        if index == 3:
            layer = tag(moving, "g", visibility="hidden")
            steps(layer, "visibility", "hidden;visible;hidden;hidden", "0;.88;.92;1", blink_time)
        else:
            # Switch poses with display so they inherit the blinking group's visibility.
            layer = tag(awake, "g", display="inline" if index == 0 else "none")
            steps(layer, "display", ";".join("inline" if i == index else "none" for i in cycle),
                  "0;.32;.52;.74;1", 1.25 + level["id"] * .045)
        paint(layer, {p: c for p, c in frame.items() if p not in static}, palette)
    embers(parent, level["aura"]["embers"], body, theme)


def render():
    data = json.loads((HERE / "tochi.json").read_text(encoding="utf-8"))
    font = json.loads((HERE / "font.json").read_text(encoding="utf-8"))
    width = RAIL + COLUMN * len(data["levels"])
    height = ROW * len(THEMES)
    svg = ET.Element("svg", xmlns="http://www.w3.org/2000/svg", width=str(width),
                     height=str(height), viewBox=f"0 0 {width} {height}", role="img",
                     attrib={"aria-labelledby": "title desc", "shape-rendering": "crispEdges"})
    tag(svg, "title", id="title").text = f"{DISPLAY_NAME} · Levels 0–10"
    tag(svg, "desc", id="desc").text = "The sleeping cube grows into a flame family. Light theme above, dark theme below."
    defs = tag(svg, "defs")
    for row, (theme, (paper, ink, secondary, rule)) in enumerate(THEMES.items()):
        palette = data["palettes"][theme]
        ember_defs(defs, data["particles"], theme, palette)
        strip = tag(svg, "g", transform=f"translate(0 {ROW * row})")
        tag(strip, "rect", width=width, height=ROW, fill=paper)
        tag(strip, "rect", x=RAIL-1, y=14, width=1, height=ROW-28, fill=rule)
        lettering(strip, font, DISPLAY_NAME, RAIL//2, 43, ink, 2)
        lettering(strip, font, theme, RAIL//2, 66, secondary)
        for i, level in enumerate(data["levels"]):
            cx = RAIL + COLUMN*i + COLUMN//2
            cell = tag(strip, "g")
            tag(cell, "title").text = f'{level["id"]} · {level["name"]} · {level["expression"]}'
            art = tag(cell, "g", transform=f"translate({cx-32} 13) scale(2)")
            sprite(art, level, theme, palette)
            lettering(cell, font, str(level["id"]), cx, 85, secondary)
            lettering(cell, font, level["name"], cx, 99, ink)
    ET.ElementTree(svg).write(HERE / "tochi_preview.svg", encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    render()

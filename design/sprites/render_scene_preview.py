#!/usr/bin/env python3
"""Render the four tokenfire skies side by side."""

from collections import defaultdict
from itertools import groupby
import json
from pathlib import Path
import xml.etree.ElementTree as ET


SKIES = (
    ("dawn", "light", "06–12"),
    ("day", "light", "12–18"),
    ("dusk", "dark", "18–22"),
    ("night", "dark", "22–06"),
)
SUN = (
    "....SSS....",
    "..SSCCCSS..",
    ".SCCCCCCCS.",
    ".SCCCCCCCS.",
    "SCCCCCCCCCS",
    "SCCCCCCCCCS",
    "SCCCCCCCCCS",
    ".SCCCCCCCS.",
    ".SCCCCCCCS.",
    "..SSCCCSS..",
    "....SSS....",
)
CLOUD = (
    "....BBBB.....",
    "..BBBBBBBB...",
    "BBBBBBBBBBBBB",
    "..AAAAAAAAA..",
)
HAZE = (
    ".........SSSSSSSS........",
    "....SSSSSSSSSSSSSSSSS....",
    "SSSSSSSSSSSSSSSSSSSSSSSSS",
)


def draw_pixels(parent, rows, palette, left=0, top=0):
    # Gather horizontal runs by color to keep the proof sheet compact.
    paths = defaultdict(list)
    for y, row in enumerate(rows, start=top):
        x = left
        for cell, run in groupby(row):
            width = sum(1 for _ in run)
            if cell in palette:
                paths[palette[cell]].append(f"M{x} {y}h{width}v1h{-width}z")
            x += width
    for color, runs in paths.items():
        ET.SubElement(parent, "path", d="".join(runs), fill=color)


def draw_card(card, scene, sky, flame_rows, flame_palette):
    layers = scene["layers"]
    palette = scene["palettes"][sky]
    draw_pixels(card, layers["sky"], palette)

    if sky in ("dawn", "day"):
        sun = ET.SubElement(card, "g", id=f"{sky}-sun")
        draw_pixels(sun, SUN, palette, 58 if sky == "dawn" else 65, 34 if sky == "dawn" else 7)
    if sky == "day":
        clouds = ET.SubElement(card, "g", id="day-clouds")
        for x, y in ((12, 24), (45, 12), (107, 26)):
            draw_pixels(clouds, CLOUD, palette, x, y)
    if sky in ("dusk", "night"):
        decor = ET.SubElement(card, "g", id=f"{sky}-stars")
        inks = "BC" if sky == "dusk" else "ABCSM"
        draw_pixels(decor, layers["decor"], {ink: palette[ink] for ink in inks})
    if sky in ("dawn", "dusk"):
        haze = ET.SubElement(card, "g", id=f"{sky}-haze", opacity="0.42")
        for x, y in ((6, 47), (76, 54), (179, 57)):
            draw_pixels(haze, HAZE, palette, x, y)

    draw_pixels(card, layers["fg"], palette)
    anchor = scene["anchors"]["flame"]
    draw_pixels(card, flame_rows, flame_palette, anchor["x"], anchor["y"])


def main():
    directory = Path(__file__).resolve().parent
    scene = json.loads((directory / "scene.json").read_text(encoding="utf-8"))
    tochi = json.loads((directory / "tochi.json").read_text(encoding="utf-8"))
    level = next(stage for stage in tochi["levels"] if stage["id"] == 5)
    flame_rows = level["frames"][0]

    scale = scene["scale"]
    card_width = scene["width"] * scale
    card_height = scene["height"] * scale
    gutter, label_height = 16, 32
    width = len(SKIES) * (card_width + gutter) + gutter
    height = label_height + card_height + gutter
    svg = ET.Element(
        "svg", xmlns="http://www.w3.org/2000/svg",
        width=str(width), height=str(height), viewBox=f"0 0 {width} {height}",
        role="img",
    )
    ET.SubElement(svg, "title").text = "TOCHI Lv.6 at dawn, day, dusk, and night"
    ET.SubElement(svg, "rect", width=str(width), height=str(height), fill="#f4f1eb")
    labels = ET.SubElement(
        svg, "g", fill="#30283a", attrib={"font-family": "sans-serif", "font-size": "20"},
    )
    for index, (sky, flame_theme, hours) in enumerate(SKIES):
        left = gutter + index * (card_width + gutter)
        ET.SubElement(labels, "text", x=str(left), y="24").text = f"{sky.upper()}  ·  {hours}"
        card = ET.SubElement(
            svg, "g", id=sky, transform=f"translate({left} {label_height}) scale({scale})",
            attrib={"shape-rendering": "crispEdges"},
        )
        draw_card(card, scene, sky, flame_rows, tochi["palettes"][flame_theme])

    ET.indent(svg, space="  ")
    ET.ElementTree(svg).write(directory / "scene_preview.svg", encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    main()

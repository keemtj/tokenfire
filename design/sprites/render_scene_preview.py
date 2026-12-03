#!/usr/bin/env python3
"""Render the tokenfire campfire scene in its night and dusk palettes."""

from itertools import groupby
import json
from pathlib import Path
import xml.etree.ElementTree as ET


def composite(scene, palette, flame_rows, flame_palette):
    layers = scene["layers"]
    colors = [
        [palette[cell] for cell in row]
        for row in layers["sky"]
    ]
    for layer in ("decor", "fg"):
        for y, row in enumerate(layers[layer]):
            for x, cell in enumerate(row):
                if cell != ".":
                    colors[y][x] = palette[cell]

    anchor = scene["anchors"]["flame"]
    for y, row in enumerate(flame_rows, start=anchor["y"]):
        for x, cell in enumerate(row, start=anchor["x"]):
            if cell != ".":
                colors[y][x] = flame_palette[cell]
    return colors


def draw_card(svg, colors, scale, top, theme):
    card = ET.SubElement(svg, "g", id=theme)
    for y, row in enumerate(colors):
        x = 0
        for color, run in groupby(row):
            width = sum(1 for _ in run) * scale
            ET.SubElement(
                card, "rect", x=str(x), y=str(top + y * scale),
                width=str(width), height=str(scale), fill=color,
            )
            x += width


def main():
    directory = Path(__file__).resolve().parent
    scene = json.loads((directory / "scene.json").read_text(encoding="utf-8"))
    tochi = json.loads((directory / "tochi.json").read_text(encoding="utf-8"))
    level = next(stage for stage in tochi["levels"] if stage["id"] == 6)
    flame_rows = level["frames"][0]

    scale = scene["scale"]
    width = scene["width"] * scale
    card_height = scene["height"] * scale
    height = 2 * card_height
    svg = ET.Element(
        "svg", xmlns="http://www.w3.org/2000/svg",
        width=str(width), height=str(height), viewBox=f"0 0 {width} {height}",
        role="img", attrib={"shape-rendering": "crispEdges"},
    )
    ET.SubElement(svg, "title").text = "TOCHI Lv.6 at night and dusk"

    for index, (theme, flame_theme) in enumerate((("night", "dark"), ("dusk", "light"))):
        colors = composite(scene, scene["palettes"][theme], flame_rows, tochi["palettes"][flame_theme])
        draw_card(svg, colors, scale, index * card_height, theme)

    ET.indent(svg, space="  ")
    ET.ElementTree(svg).write(directory / "scene_preview.svg", encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    main()

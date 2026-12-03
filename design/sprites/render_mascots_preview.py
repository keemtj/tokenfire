#!/usr/bin/env python3
"""Render the matched TOCHI and BURNIE sprites with the tokenfire pixel font."""

import json
from xml.etree import ElementTree as ET

from preview_common import (
    COLUMN, HERE, RAIL, ROW, THEMES, ember_defs, lettering, sprite, tag,
)


def render():
    font = json.loads((HERE / "font.json").read_text(encoding="utf-8"))
    mascots = {name: json.loads((HERE / f"{name}.json").read_text(encoding="utf-8"))
               for name in ("tochi", "burnie")}
    width = RAIL + COLUMN * len(mascots["tochi"]["levels"])
    height = ROW * len(THEMES) * len(mascots)
    svg = ET.Element("svg", xmlns="http://www.w3.org/2000/svg", width=str(width),
                     height=str(height), viewBox=f"0 0 {width} {height}", role="img",
                     attrib={"aria-labelledby": "title desc", "shape-rendering": "crispEdges"})
    tag(svg, "title", id="title").text = "TOCHI & BURNIE · Levels 0–10"
    tag(svg, "desc", id="desc").text = (
        "The orange and pastel pink mascots grow from sleeping cubes into sunflower flames. "
        "Each mascot is shown on light and dark backgrounds.")
    defs = tag(svg, "defs")
    top = 0
    for mascot, data in mascots.items():
        for mode, (paper, ink, muted, rule) in THEMES.items():
            row_id = f"{mascot}-{mode}"
            palette = data["palettes"][mode]
            ember_defs(defs, data["particles"], row_id, palette)
            row = tag(svg, "g", id=row_id, transform=f"translate(0 {top})")
            tag(row, "rect", width=width, height=ROW, fill=paper)
            tag(row, "rect", x=RAIL-1, y=14, width=1, height=ROW-28, fill=rule)
            lettering(row, font, mascot, RAIL//2, 43, ink, 2)
            lettering(row, font, mode, RAIL//2, 66, muted)
            for level in data["levels"]:
                cx = RAIL + COLUMN * level["id"] + COLUMN//2
                cell = tag(row, "g")
                tag(cell, "title").text = f'{mascot.upper()} · {level["id"]} · {level["name"]}'
                art = tag(cell, "g", transform=f"translate({cx-32} 13) scale(2)")
                sprite(art, level, row_id, palette)
                lettering(cell, font, str(level["id"]), cx, 85, muted)
                lettering(cell, font, level["name"], cx, 99, ink)
            top += ROW
    ET.ElementTree(svg).write(HERE / "mascots_preview.svg", encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    render()

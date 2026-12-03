#!/usr/bin/env python3
"""Render the README hero: TOCHI and BURNIE side by side, animated, on a transparent background."""

import json
import sys
from pathlib import Path
from xml.etree import ElementTree as ET

from preview_common import HERE, THEMES, ember_defs, lettering, sprite, tag

LEVEL = 5
SCALE = 4
WIDTH, HEIGHT = 320, 160


def render(out_dir: Path):
    font = json.loads((HERE / "font.json").read_text(encoding="utf-8"))
    mascots = {name: json.loads((HERE / f"{name}.json").read_text(encoding="utf-8"))
               for name in ("tochi", "burnie")}
    for mode, (_paper, ink, _muted, _rule) in THEMES.items():
        svg = ET.Element("svg", xmlns="http://www.w3.org/2000/svg", width=str(WIDTH),
                         height=str(HEIGHT), viewBox=f"0 0 {WIDTH} {HEIGHT}", role="img",
                         attrib={"aria-labelledby": "title", "shape-rendering": "crispEdges"})
        tag(svg, "title", id="title").text = "TOCHI and BURNIE, the tokenfire mascots"
        defs = tag(svg, "defs")
        for i, (name, data) in enumerate(mascots.items()):
            row_id = f"{name}-{mode}"
            palette = data["palettes"][mode]
            ember_defs(defs, data["particles"], row_id, palette)
            cx = WIDTH // 4 + i * WIDTH // 2
            art = tag(svg, "g", transform=f"translate({cx - 16 * SCALE} 8) scale({SCALE})")
            sprite(art, data["levels"][LEVEL], row_id, palette)
            lettering(svg, font, name.upper(), cx, 140, ink, 2)
        ET.ElementTree(svg).write(out_dir / f"hero-{mode}.svg", encoding="utf-8",
                                  xml_declaration=True)


if __name__ == "__main__":
    render(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE)

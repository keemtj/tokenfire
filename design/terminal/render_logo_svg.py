#!/usr/bin/env python3
"""Export the full-width tokenfire pixel logo for light and dark backgrounds."""

import json
from pathlib import Path


DESIGN = Path(__file__).resolve().parent
SCALE = 6


def render(rows, palette):
    width, height = len(rows[0]), len(rows)
    rects = [
        f'  <rect x="{x}" y="{y}" width="1" height="1" fill="{palette[pixel]}"/>'
        for y, row in enumerate(rows)
        for x, pixel in enumerate(row)
        if pixel != "."
    ]
    return "\n".join([
        '<svg xmlns="http://www.w3.org/2000/svg" '
        f'width="{width * SCALE}" height="{height * SCALE}" viewBox="0 0 {width} {height}" '
        'shape-rendering="crispEdges" role="img" aria-labelledby="logo-title">',
        '  <title id="logo-title">TOKENFIRE</title>',
        *rects,
        "</svg>",
        "",
    ])


def main():
    data = json.loads((DESIGN / "logo.json").read_text(encoding="utf-8"))
    rows = data["variants"]["wide"]
    svgs = {theme: render(rows, data["palettes"][theme]) for theme in ("light", "dark")}
    for theme, svg in svgs.items():
        (DESIGN / f"logo-{theme}.svg").write_text(svg, encoding="utf-8")


if __name__ == "__main__":
    main()

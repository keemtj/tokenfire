#!/usr/bin/env python3
"""Render the tokenfire pixel alphabet and badge samples on both themes."""

import json
from pathlib import Path
import xml.etree.ElementTree as ET


SCALE = 3
PADDING = 18
LINE_GAP = 9
SECTION_GAP = 9
THEMES = (
    ("light", "#ffffff", "#482d45"),
    ("dark", "#0d1117", "#c9a8c1"),
)
SAMPLES = (
    "LV.3 CAMPFIRE",
    "12.4M TOKENS BURNED",
    "LAST SYNC 2026-12-01",
    "CLAUDE 72% · GPT 28%",
)


def main():
    directory = Path(__file__).resolve().parent
    font = json.loads((directory / "font.json").read_text(encoding="utf-8"))
    glyphs = font["glyphs"]
    ordering = "".join(glyphs)
    alphabet = (ordering[:13], ordering[13:26], ordering[26:])
    cell_width, cell_height = font["cell"]
    advance = (cell_width + font["spacing"]) * SCALE
    line_height = cell_height * SCALE + LINE_GAP
    lines = alphabet + SAMPLES
    width = 2 * PADDING + max(map(len, lines)) * advance - font["spacing"] * SCALE
    band_height = 2 * PADDING + len(lines) * line_height - LINE_GAP + SECTION_GAP
    height = band_height * len(THEMES)
    svg = ET.Element(
        "svg",
        xmlns="http://www.w3.org/2000/svg",
        width=str(width),
        height=str(height),
        viewBox=f"0 0 {width} {height}",
        role="img",
    )
    ET.SubElement(svg, "title").text = "tokenfire pixel font in light and dark mode"

    for band, (mode, background, ink) in enumerate(THEMES):
        band_y = band * band_height
        theme = ET.SubElement(svg, "g", id=mode)
        ET.SubElement(
            theme, "rect", x="0", y=str(band_y), width=str(width),
            height=str(band_height), fill=background, attrib={"shape-rendering": "crispEdges"},
        )
        top = band_y + PADDING
        for index, line in enumerate(lines):
            if index == len(alphabet):
                top += SECTION_GAP
            row = ET.SubElement(theme, "g", fill=ink, role="img", attrib={"aria-label": line})
            for column, character in enumerate(line):
                left = PADDING + column * advance
                for y, bits in enumerate(glyphs[character]):
                    for x, bit in enumerate(bits):
                        if bit == "1":
                            ET.SubElement(
                                row, "rect", x=str(left + x * SCALE), y=str(top + y * SCALE),
                                width=str(SCALE), height=str(SCALE),
                                attrib={"shape-rendering": "crispEdges"},
                            )
            top += line_height

    ET.indent(svg, space="  ")
    ET.ElementTree(svg).write(directory / "font_preview.svg", encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    main()

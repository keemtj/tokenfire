#!/usr/bin/env python3
"""Render the tokenfire pixel alphabet and signature placement proofs."""

import json
from pathlib import Path
from string import ascii_lowercase, ascii_uppercase
import sys
import xml.etree.ElementTree as ET

from preview_common import path_data, tag


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "badges"))
import generate as badges


NS = "http://www.w3.org/2000/svg"
SCALE = 3
PADDING = 18
LINE_GAP = 9
SECTION_GAP = 9
THEMES = (
    ("light", "#ffffff", "#482d45"),
    ("dark", "#0d1117", "#c9a8c1"),
)
LONG_LOGIN = "a2345678901234567890123456789012345678x"
SIGNATURE_SAMPLES = ("@keemtj", "@KeemTJ", "@a", f"@{LONG_LOGIN}")
# Right edge, baseline, scale, character limit including @.
SIGNATURE_LAYOUT = {
    "scene-card": (822, 221, 1, 40),
    "compact": (325, 61, 1, 16),
    "kiln-gauge": (427, 140, 1, 40),
    "achievement-card": (489, 162, 1, 40),
}


def signature_label(login, limit):
    label = f"@{login}"
    return label if len(label) <= limit else f"{label[:limit - 1]}…"


def text_width(font, line, scale):
    return ((font["cell"][0] + font["spacing"]) * len(line) - font["spacing"]) * scale


def draw_text(parent, font, line, x, y, ink, scale=1):
    advance = font["cell"][0] + font["spacing"]
    pixels = [(i * advance + col, row) for i, ch in enumerate(line)
              for row, bits in enumerate(font["glyphs"][ch])
              for col, bit in enumerate(bits) if bit == "1"]
    tag(parent, "path", d=path_data(pixels), fill=ink,
        transform=f"translate({x} {y}) scale({scale})",
        role="img", **{"aria-label": line})


def new_svg(width, height, title):
    svg = ET.Element("svg", xmlns=NS, width=str(width), height=str(height),
                     viewBox=f"0 0 {width} {height}", role="img",
                     attrib={"shape-rendering": "crispEdges"})
    tag(svg, "title").text = title
    return svg


def render_font(font, data, mascot):
    glyphs = font["glyphs"]
    letters = ascii_uppercase + ascii_lowercase
    alphabet = (*(letters[i:i + 13] for i in range(0, len(letters), 13)),
                "g q y 9 s  @gqy9s",
                "".join(ch for ch in glyphs if ch not in letters))
    level = badges.level_for(data["total"])
    samples = (f"LV.{level} {mascot.stage(level)['name'].upper()}",
               f"{data['total']:,} TOKENS BURNED",
               f"LAST SYNC {badges.record_end(data).isoformat()}",
               "INPUT 72% · OUTPUT 28%")
    sections = (alphabet, samples, (*SIGNATURE_SAMPLES,
                                   signature_label(LONG_LOGIN, SIGNATURE_LAYOUT["compact"][3])))
    line_height = font["cell"][1] * SCALE + LINE_GAP
    longest = max((line for section in sections for line in section), key=len)
    width = 2 * PADDING + text_width(font, longest, SCALE)
    band_height = (2 * PADDING + sum(map(len, sections)) * line_height - LINE_GAP
                   + (len(sections) - 1) * SECTION_GAP)
    height = band_height * len(THEMES)
    svg = new_svg(width, height, "tokenfire pixel font in light and dark mode")

    for band, (mode, background, ink) in enumerate(THEMES):
        band_y = band * band_height
        theme = tag(svg, "g", id=mode)
        tag(theme, "rect", x=0, y=band_y, width=width, height=band_height, fill=background)
        top = band_y + PADDING
        for section in sections:
            for line in section:
                draw_text(theme, font, line, PADDING, top, ink, SCALE)
                top += line_height
            top += SECTION_GAP

    ET.indent(svg, space="  ")
    ET.ElementTree(svg).write(HERE / "font_preview.svg", encoding="utf-8", xml_declaration=True)


def embed_badge(raw, theme, mode, x, y):
    badge = ET.fromstring(raw)
    prefix = f"{theme}-{mode}-"
    # Each badge has local clip paths, patterns and accessible labels.
    for element in badge.iter():
        element.tag = element.tag.removeprefix(f"{{{NS}}}")
        for name, value in element.attrib.items():
            if name == "id":
                element.set(name, prefix + value)
            elif value.startswith("url(#"):
                element.set(name, f"url(#{prefix}{value[5:-1]})")
            elif name == "aria-labelledby":
                element.set(name, " ".join(prefix + part for part in value.split()))
    badge.set("x", str(x))
    badge.set("y", str(y))
    return badge


def render_signatures(font, data, mascot):
    # Light shows the short signature. Dark shows the longest permitted login.
    columns = (("light", "#f5eee5", "#5d4c5a", "keemtj"),
               ("dark", "#0d1117", "#b5c4d1", LONG_LOGIN))
    palettes = {
        "scene-card": {mode: colors["key"] for mode, colors in badges.THEMES.items()},
        "compact": {mode: colors["sub"] for mode, colors in badges.THEMES.items()},
        "kiln-gauge": {mode: colors[1] for mode, colors in badges.KILNS.items()},
        "achievement-card": {"light": "#76505a", "dark": "#c9afc7"},
    }
    column_width = max(w for w, _ in badges.SIZES.values()) + 2 * PADDING
    heading = 20
    height = PADDING + sum(heading + h + PADDING for _, h in badges.SIZES.values())
    svg = new_svg(2 * column_width, height, "tokenfire signature placement in light and dark mode")

    for index, (mode, background, ink, login) in enumerate(columns):
        left, top = index * column_width, PADDING
        tag(svg, "rect", x=left, y=0, width=column_width, height=height, fill=background)
        for theme, (_, badge_height) in badges.SIZES.items():
            right, baseline, scale, limit = SIGNATURE_LAYOUT[theme]
            x, y = left + PADDING, top + heading
            draw_text(svg, font, f"{theme.upper()} / {mode.upper()}", x, top, ink)
            sample = embed_badge(badges.badge(theme, mode, data, mascot), theme, mode, x, y)
            label = signature_label(login, limit)
            draw_text(sample, font, label, right - text_width(font, label, scale),
                      baseline - font["cell"][1] * scale, palettes[theme][mode], scale)
            svg.append(sample)
            top = y + badge_height + PADDING

    # Keep the full badge artwork compact, with one element per line in the proof sheet.
    svg.text = "\n"
    for element in svg:
        element.tail = "\n"
    ET.ElementTree(svg).write(HERE / "signature_preview.svg", encoding="utf-8", xml_declaration=True)


def main():
    font = json.loads((HERE / "font.json").read_text(encoding="utf-8"))
    data = badges.SAMPLE
    mascot = badges.load_mascot()
    render_font(font, data, mascot)
    render_signatures(font, data, mascot)


if __name__ == "__main__":
    main()

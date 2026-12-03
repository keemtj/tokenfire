#!/usr/bin/env python3
"""Export the fixed inputs and expected SVGs for the badge tests."""

import json
from pathlib import Path

from generate import BURNIE, SAMPLE_LOGIN, SIZES, SKY_MODES, TOCHI, badge, load_mascot, sample_data


def main():
    output = Path(__file__).resolve().parents[2] / "crates/tokenfire-core/tests/golden"
    output.mkdir(parents=True, exist_ok=True)
    short = [
        0, 0, 50_000_000, 100_000_000, 0, 50_000_000, 0,
        75_000_000, 125_000_000, 210_000_000,
    ]
    short_idle = [0, 0, 10_000_000_000, 11_000_000_000, 13_567_890_123, 0]
    cases = {
        ("scene-card", "sample"): dict(sample_data(85_677_191_711), login=SAMPLE_LOGIN),
        ("scene-card", "maximum"): dict(sample_data(999_999_999_999_999), login="a2345678901234567890123456789012345678x"),
        ("scene-card", "empty"): dict(total=0, streak=0, start="2025-11-30", daily=[0] * 365, login=None),
        ("scene-card", "short"): dict(total=sum(short), streak=3, start="2025-11-30", daily=short, login="KeemTJ"),
        ("achievement-card", "short-idle"): dict(
            total=sum(short_idle), streak=3, start="2025-12-05", daily=short_idle, login=SAMPLE_LOGIN,
        ),
    }
    mascots = [load_mascot(name) for name in (TOCHI, BURNIE)]
    looks = [(mode, mode, None) for mode in ("light", "dark")]
    looks += [(f"dynamic-{sky}", mode, sky) for sky, mode in SKY_MODES.items()]
    for (fixture_theme, case), data in cases.items():
        (output / f"{fixture_theme}-{case}.json").write_text(
            json.dumps(data, indent=2) + "\n", encoding="utf-8"
        )
        themes = SIZES if fixture_theme == "scene-card" else (fixture_theme,)
        for mascot in mascots:
            for suffix, mode, sky in looks:
                for theme in themes:
                    filename = f"{theme}-{case}-{mascot.name.lower()}-{suffix}.svg"
                    (output / filename).write_bytes(badge(theme, mode, data, mascot, sky=sky))


if __name__ == "__main__":
    main()

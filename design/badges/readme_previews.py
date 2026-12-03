"""README 미리보기 이미지를 assets/readme 에 다시 만든다.

예시 데이터(레벨 5, @tokenfire 서명)로 갤러리 8장과 다이나믹 배지 하늘 4장을 그린다.
실행: python3 design/badges/readme_previews.py
"""
from pathlib import Path

from generate import SAMPLE, SAMPLE_LOGIN, SKY_MODES, badge, load_mascot

OUT = Path(__file__).resolve().parents[2] / "assets" / "readme"

# README 갤러리에 쓰는 테마와 마스코트 조합
GALLERY = {
    "scene-card": "BURNIE",
    "compact": "TOCHI",
    "kiln-gauge": "BURNIE",
    "achievement-card": "BURNIE",
}


def main():
    data = dict(SAMPLE, login=SAMPLE_LOGIN)
    mascots = {name: load_mascot(name) for name in set(GALLERY.values())}
    for theme, name in GALLERY.items():
        for mode in ("light", "dark"):
            path = OUT / f"{theme}-{name.lower()}-{mode}.svg"
            path.write_bytes(badge(theme, mode, data, mascots[name]))
    for sky, mode in SKY_MODES.items():
        path = OUT / f"dynamic-{sky}.svg"
        path.write_bytes(badge("scene-card", mode, data, mascots["BURNIE"], sky))


if __name__ == "__main__":
    main()

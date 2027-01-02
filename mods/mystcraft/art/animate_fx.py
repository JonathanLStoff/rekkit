import json
import math
import shutil
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ART = Path(__file__).resolve().parent
TEX = ROOT / "content" / "assets" / "mystcraft" / "textures"
BASE = ART / "fx_base"
FRAMES = 16
SIZE = 16
LIGHT = (120, 150, 230)
TINT = 0.35

TARGETS = [
    (TEX / "item" / "liquid.png", BASE / "liquid_still.png"),
    (TEX / "block" / "linkportal.png", BASE / "linkportal_still.png"),
]


def ensure_base(target: Path, base: Path) -> None:
    if not base.exists():
        base.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(target, base)


def ink_frame(still: Image.Image, t: int) -> Image.Image:
    out = Image.new("RGBA", (SIZE, SIZE))
    src = still.load()
    dst = out.load()
    phase = 2 * math.pi * t / FRAMES
    for y in range(SIZE):
        for x in range(SIZE):
            r, g, b, a = src[x, y]
            if a == 0:
                continue
            theta = 2 * math.pi * ((x + 2 * y) % SIZE) / SIZE
            w = 0.5 + 0.5 * math.sin(phase + theta)
            k = TINT * w
            dst[x, y] = (
                round(r * (1 - k) + LIGHT[0] * k),
                round(g * (1 - k) + LIGHT[1] * k),
                round(b * (1 - k) + LIGHT[2] * k),
                a,
            )
    return out


def scroll_frame(still: Image.Image, t: int) -> Image.Image:
    out = Image.new("RGBA", (SIZE, SIZE))
    src = still.load()
    dst = out.load()
    for y in range(SIZE):
        for x in range(SIZE):
            dst[x, y] = src[(x + t) % SIZE, y]
    return out


def write_sheet(path: Path, frames: list) -> None:
    sheet = Image.new("RGBA", (SIZE, SIZE * FRAMES))
    for i, frame in enumerate(frames):
        sheet.paste(frame, (0, i * SIZE))
    sheet.save(path)
    path.with_name(path.name + ".mcmeta").write_text(
        json.dumps({"animation": {"frametime": 1}}, indent=2) + "\n"
    )


def main() -> None:
    for target, base in TARGETS:
        ensure_base(target, base)
    still_ink = Image.open(BASE / "liquid_still.png").convert("RGBA")
    still_portal = Image.open(BASE / "linkportal_still.png").convert("RGBA")
    write_sheet(TARGETS[0][0], [ink_frame(still_ink, t) for t in range(FRAMES)])
    write_sheet(TARGETS[1][0], [scroll_frame(still_portal, t) for t in range(FRAMES)])


if __name__ == "__main__":
    main()

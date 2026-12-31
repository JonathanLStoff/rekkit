"""Shared look for this mod's own textures: metal ramps, the machine plate, pixel grids and the asset-map ledger.

Every art/gen/*.py draws its textures from code (never from the original's pixels) and ends with finish(__file__).
"""
import json
import os
import random
import time
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parents[2]
TEX = MOD / "content/assets/thermal_rustpansion/textures"
_saved = []

# outline, shade, dark, mid, light, highlight
METALS = {k: v.split() for k, v in {
    "copper": "4a2400 7a4000 b05c08 dd7f14 f9a13a ffd394",
    "tin": "2c3a48 4a5c6e 6c8498 8fabc2 b6d0e2 e2f2fb",
    "silver": "3b494f 64787e 8ea6ac b3cad0 d6e8ec fbffff",
    "lead": "20243a 383f5c 525b80 6f7ba8 919fce c0ccf0",
    "nickel": "4e4932 787153 a39a70 cbc08e e6deb4 fdfbe0",
    "platinum": "26468c 3a76c4 50a6e2 82ccf2 b8e8fb f4ffff",
    "bronze": "55300f 8a511c b8742c dc9646 f3ba78 ffe2bc",
    "electrum": "4c4010 7d6a1c ab9530 d3bd4a eede74 fffbc0",
    "invar": "3a403c 59625c 7c8780 9eaaa2 c0cac3 ebf1ec",
    "enderium": "042626 0a3f40 10595a 1a7776 2f9f9a 74d8ce",
    "lumium": "9c4c10 cf7f26 e6b844 f0dc78 f8f2ae fffff0",
    "signalum": "420a00 741400 aa2600 da4508 f87a2c ffc684",
    "mithril": "16283a 28465e 3a6886 4f90b6 74bfe4 c4eeff",
    "iron": "3c3c3e 626266 8c8c90 b2b2b6 d6d6da fafafc",
    "gold": "5e4a08 947412 c49e20 ecca36 fbe968 fffcc8",
}.items()}


def rgba(h, a=255):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (int(h[6:8], 16) if len(h) == 8 else a,)


def mix(a, b, t):
    """Blend two hex colours, t=0 gives a."""
    x, y = rgba(a), rgba(b)
    return "%02x%02x%02x" % tuple(round(x[i] + (y[i] - x[i]) * t) for i in range(3))


def grid(text, colours):
    """An image from rows of characters; `.` and space are clear, digits 0-5 or letters come from colours."""
    rows = text.split() if isinstance(text, str) else text
    w = max(map(len, rows))
    img = Image.new("RGBA", (w, len(rows)))
    for y, row in enumerate(rows):
        assert len(row) == w, f"row {y} is {len(row)} wide, not {w}: {row}"
        for x, c in enumerate(row):
            if c not in ". ":
                img.putpixel((x, y), rgba(colours[c]))
    return img


def ramp(colours, letters="012345"):
    return dict(zip(letters, colours))


def rect(img, x, y, w, h, colour):
    img.paste(rgba(colour), (x, y, x + w, y + h))


def frames(images):
    """Animation strip: equal frames stacked downwards."""
    w, h = images[0].size
    out = Image.new("RGBA", (w, h * len(images)))
    for i, im in enumerate(images):
        out.paste(im, (0, i * h))
    return out


def plate(tone="light", size=16, seed=7):
    """The machine casing: dark one-pixel frame, brushed grey metal lit from the top left."""
    ramp_ = {"light": "bcbcb8 a8a8a4 9a9a96 8b8b87", "dark": "8f8f88 7f7f79 73736d 66665f"}[tone].split()
    rng = random.Random(seed)
    img = Image.new("RGBA", (size, size), rgba("393b3b"))
    for y in range(1, size - 1):
        streak = rng.choice((0, 0, 1))
        for x in range(1, size - 1):
            v = (x + y) / (2 * size - 2) * 2.2 + streak * 0.4 + rng.random() * 0.45
            img.putpixel((x, y), rgba(ramp_[min(3, int(v))]))
    return img


def save(rel, img):
    """Write textures/<rel>.png; a file it replaces keeps its size."""
    path = TEX / f"{rel}.png"
    if path.is_file():
        with Image.open(path) as old:
            assert old.size == img.size, f"{rel}: {img.size}, must stay {old.size}"
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path)
    _saved.append(path.relative_to(MOD).as_posix())


def finish(script):
    """Record what this script drew in asset-map.json as our own art."""
    source = Path(script).resolve().relative_to(MOD).as_posix()
    path, lock = MOD / "asset-map.json", MOD / "art/gen/.lock"
    for _ in range(100):
        try:
            os.close(os.open(lock, os.O_CREAT | os.O_EXCL))
            break
        except FileExistsError:
            time.sleep(0.1)
    else:
        raise SystemExit(f"{lock} is held; delete it if no generator runs")
    try:
        amap = json.loads(path.read_text(encoding="utf-8"))
        done = set(_saved)
        amap["generated"] = [e for e in amap["generated"] if e["out"] not in done]
        amap["generated"] += [{"source": source, "out": o, "origin": "generated"} for o in _saved]
        path.write_text(json.dumps(amap, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    finally:
        lock.unlink()
    print(f"{source}: {len(_saved)} textures")

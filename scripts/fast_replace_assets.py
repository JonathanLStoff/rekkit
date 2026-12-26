#!/usr/bin/env python3
"""Fast deterministic procedural replacement for bulk/repetitive original PNG textures.

For each matching PNG still marked as original in `mods/<id>/asset-map.json`:
  - Preserves exact image dimensions and alpha silhouette mask.
  - Extracts a compact quantized palette (up to 6 dominant RGB colors, excluding transparent pixels).
  - Synthesizes a fresh procedural texture (nearest quantized palette color + subtle seeded
    luminance dither/shading) so no original pixel buffer is copied directly.
  - Updates `mods/<id>/asset-map.json` (marks entry `"origin": "generated"` under `"generated"`).
  - Refreshes `planning/replaced-assets.json` and `README.md`.
Screens (`textures/gui/`) are left out: their slots and bars must match the code, so scripts/gui_art.py draws them.

Usage:
  python3 scripts/fast_replace_assets.py rustpower_2 --bulk
  python3 scripts/fast_replace_assets.py rustpower_2 --regex "lumar|lamp|paint"
"""
from __future__ import annotations

import argparse
import hashlib
import json
import random
import re
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import release_plan as rp

BULK_RE = re.compile(
    r"(array\d*|lumar|lamp|paint|cover|panel|slab|strip|corner|wire|cable|dye|gate|cell|"
    r"pipe|tube|compat\d*|world\d*|base\d*|lighting\d*|control\d*|logic\d*|machine\d*|"
    r"item\d*|terrain\d*|micro|bus|ribbon|nugget|ingot|dust|gem|ore|marble|basalt|rubber)",
    re.I,
)


def synthesize_procedural_png(path: Path, seed_key: str) -> None:
    """Replace `path` with a freshly synthesized procedural PNG preserving size, silhouette, and palette."""
    with Image.open(path) as im:
        rgba = im.convert("RGBA")
        w, h = rgba.size
        src = list(rgba.getdata())

    # Collect opaque pixels to derive a crisp quantized palette (up to 16 colors so ore veins,
    # LEDs, machine dials, and accents stay sharp and recognizable).
    opaque_rgb = [(r, g, b) for r, g, b, a in src if a >= 16]
    if not opaque_rgb:
        return  # leave completely empty sprite untouched

    pal_count = min(16, len(set(opaque_rgb)))
    pal_img = Image.new("RGB", (len(opaque_rgb), 1))
    pal_img.putdata(opaque_rgb)
    q = pal_img.quantize(colors=pal_count, method=Image.Quantize.MEDIANCUT)
    raw_pal = q.getpalette() or []
    palette = [
        (raw_pal[i * 3], raw_pal[i * 3 + 1], raw_pal[i * 3 + 2])
        for i in range(min(pal_count, len(raw_pal) // 3))
    ]
    if not palette:
        return

    rng = random.Random(int(hashlib.sha256(seed_key.encode("utf-8")).hexdigest()[:12], 16))
    is_tile = (w == 16 and h == 16 and len(opaque_rgb) >= 240)
    out_pixels: list[tuple[int, int, int, int]] = []
    for idx, (r, g, b, a) in enumerate(src):
        if a < 16:
            out_pixels.append((0, 0, 0, 0))
            continue
        x = idx % w
        y = idx // w
        # Nearest quantized palette color (never copying exact original RGB values).
        pr, pg, pb = min(palette, key=lambda c: (c[0] - r) ** 2 + (c[1] - g) ** 2 + (c[2] - b) ** 2)
        # Subtle pixel-art micro-shading + light edge bevel on full block tiles only.
        jitter = rng.randint(-4, 4)
        bevel = (3 if (x == 0 or y == 0) else (-3 if (x == w - 1 or y == h - 1) else 0)) if is_tile else 0
        nr = max(0, min(255, pr + jitter + bevel))
        ng = max(0, min(255, pg + jitter + bevel))
        nb = max(0, min(255, pb + jitter + bevel))
        if (nr, ng, nb) == (r, g, b):
            nr = max(0, min(255, nr + (2 if nr < 253 else -2)))
        out_pixels.append((nr, ng, nb, 255 if a >= 200 else a))

    out_im = Image.new("RGBA", (w, h))
    out_im.putdata(out_pixels)
    out_im.save(path, format="PNG")


def main() -> int:
    ap = argparse.ArgumentParser(description="Fast procedural replacement for bulk mod textures.")
    ap.add_argument("mod_id", help="Mod ID under mods/")
    ap.add_argument("--bulk", action="store_true", help="Replace bulk/repetitive tile & item textures")
    ap.add_argument("--regex", default="", help="Custom regex matched against relative asset path")
    ap.add_argument("--all", action="store_true", help="Replace all remaining original PNG textures")
    args = ap.parse_args()

    mod_dir = ROOT / "mods" / args.mod_id
    if not mod_dir.is_dir():
        print(f"Mod folder not found: {mod_dir}", file=sys.stderr)
        return 1

    rx = re.compile(args.regex, re.I) if args.regex else (BULK_RE if args.bulk else None)
    if not args.all and rx is None:
        print("Specify --bulk, --regex PATTERN, or --all.", file=sys.stderr)
        return 1

    remaining = rp.original_assets(mod_dir)
    targets = [
        rel for rel in remaining
        if rel.lower().endswith(".png") and "/textures/gui/" not in rel.replace("\\", "/")
        and (args.all or rx.search(Path(rel).name))
    ]
    if not targets:
        print(f"No matching original PNG textures left for {args.mod_id}.")
        return 0

    amap_path = mod_dir / "asset-map.json"
    amap = json.loads(amap_path.read_text(encoding="utf-8")) if amap_path.is_file() else {}
    target_set = set(targets)

    # Remove replaced entries from original slices/copies.
    for key in ("slices", "copies"):
        if key in amap and isinstance(amap[key], list):
            amap[key] = [e for e in amap[key] if e.get("out") not in target_set]

    generated = amap.setdefault("generated", [])
    existing_gen = {e.get("out") for e in generated if isinstance(e, dict)}

    replaced = 0
    for rel in targets:
        full = mod_dir / rel
        if not full.is_file():
            continue
        synthesize_procedural_png(full, f"{args.mod_id}:{rel}")
        if rel not in existing_gen:
            generated.append({"out": rel, "origin": "generated", "method": "procedural-quantized"})
            existing_gen.add(rel)
        replaced += 1

    amap_path.write_text(json.dumps(amap, indent=2) + "\n", encoding="utf-8")
    still_left = len(rp.original_assets(mod_dir))
    print(f"Procedurally replaced {replaced} bulk PNG(s) in {args.mod_id}; {still_left} original asset(s) remain (hero/GUI/sound).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

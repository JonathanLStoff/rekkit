#!/usr/bin/env python3
"""local_original_pack.py: a resource pack with the original mods' textures, cut from your own copies of the original jars,
to compare with ours in a test game. It is for this computer only: the pack holds other authors' artwork, so it goes under
target/ (which git ignores), and no release, package or upload step reads it. Switch it on under Options > Resource Packs."""
import io
import json
import re
import subprocess
import sys
import zipfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target/play/completed/resourcepacks/local-originals.zip"
# our mod: (commit whose asset-map.json still names the original sheets, the folder it had then)
MAPS = {
    "inrustrialcraft_2": ("bf976c73f", "industrialcraft_2"),
    "buildrust": ("bf976c73f", "buildcraft"),
    "equivalent_rust_2": ("bf976c73f", "equivalent_exchange_2"),
    "rustpower_2": ("215a4bad8", "redpower_2"),
    "advanced_rustchines": ("ae44ed173", "advanced_machines"),
    "ferris_weaponry": ("af3e206c4", "balkons_weaponmod"),
}


def cut(entry: dict, archives: list[zipfile.ZipFile]) -> Image.Image | None:
    name = entry.get("sheet") or entry.get("from")
    held = next(((a, n) for a in archives for n in a.namelist() if n == name or n.endswith("/" + name)), None)
    if held is None:
        return None
    image = Image.open(io.BytesIO(held[0].read(held[1]))).convert("RGBA")
    if "sheet" not in entry:
        return image
    cell = image.width // 16
    x, y = entry["index"] % 16 * cell, entry["index"] // 16 * cell
    return image.crop((x, y, x + cell, y + cell))


def main() -> int:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as pack:
        meta = {"pack": {"description": "Original textures, local tests only", "min_format": 1, "max_format": 9999}}
        pack.writestr("pack.mcmeta", json.dumps(meta))
        for mod, (commit, old) in MAPS.items():
            shown = subprocess.run(["git", "show", f"{commit}:mods/{old}/asset-map.json"], cwd=ROOT, capture_output=True)
            if shown.returncode:
                print(f"{mod}: commit {commit} is not in this checkout, skipped", file=sys.stderr)
                continue
            plan = json.loads(shown.stdout)
            jars = [ROOT / a for a in plan["source_archives"]]
            if missing := [str(j) for j in jars if not j.is_file()]:
                print(f"{mod}: put your own copy at {', '.join(missing)}, skipped", file=sys.stderr)
                continue
            archives = [zipfile.ZipFile(j) for j in jars]
            base = f"content/assets/{mod}/textures/"
            ours = {p.relative_to(ROOT / "mods" / mod).as_posix(): p for p in (ROOT / "mods" / mod / base).rglob("*.png")}
            done = 0
            entries = [e for e in plan.get("slices", []) + plan.get("copies", []) if e.get("origin") == "original"]
            for entry in entries:
                out = re.sub(rf"^content/assets/{old}/", f"content/assets/{mod}/", entry["out"])
                if out not in ours or (image := cut(entry, archives)) is None:
                    continue
                # Same shape as ours, or an animation or a screen would be cut wrong.
                with Image.open(ours[out]) as mine:
                    if image.width * mine.height != image.height * mine.width:
                        continue
                data = io.BytesIO()
                image.save(data, "PNG")
                pack.writestr(out.removeprefix("content/"), data.getvalue())
                done += 1
            print(f"{mod}: {done} of our {len(ours)} textures have an original ({len(entries)} mapped)")
    print(OUT.relative_to(ROOT).as_posix())
    return 0


if __name__ == "__main__":
    sys.exit(main())

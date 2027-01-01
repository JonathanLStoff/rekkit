#!/usr/bin/env python3
"""Edit the original sounds of a mod whose original is not MIT and that Horizon has not accepted with atome: saturation at 30% mix, +3 dB low shelf at 159 Hz, iZotope Ozone Imager 2 with Stereoize at 50% width.

python scripts/qa/sounds.py --setup    download atome and build the tool (make workit does this)
python scripts/qa/sounds.py <mod>      edit every sound the asset map still calls original

The result is the original mod's sound, edited: the asset map calls it "derived", never "generated".
It needs Ozone Imager 2 (free from iZotope) and the original archives (REKKIT_JARS, see item_assets.py).
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts" / "qa")]
import item_assets  # noqa: E402
import mod_license  # noqa: E402

CRATE = ROOT / "scripts" / "qa" / "sounds"
TARGET = ROOT / "target" / "sounds"
METHOD = "atome: saturation 30% mix, +3 dB low shelf at 159 Hz, Ozone Imager 2 Stereoize at 50% width"


def maps(mod):
    for path in (ROOT / "planning" / "mod-meta" / mod / "asset-map.json", ROOT / "mods" / mod / "asset-map.json"):
        if path.is_file():
            yield path, json.loads(path.read_text(encoding="utf-8"))


def entries(mod, origin):
    """Shipped path -> path in the original archive, for the mod's .ogg files with this origin."""
    return {e["out"]: e["from"] for _, amap in maps(mod) for e in amap.get("copies", [])
            if e.get("out", "").endswith(".ogg") and e.get("from") and e.get("origin", "original") == origin}


def waiting(mod):
    return {} if mod_license.keeps_art(mod) else entries(mod, "original")


def originals(mod, wanted):
    """Shipped path -> the original sound's bytes."""
    found = {}
    for archive in item_assets.archives(mod)[0]:
        with zipfile.ZipFile(archive) as jar:
            names = set(jar.namelist())
            for out, source in wanted.items():
                if out not in found and source in names:
                    found[out] = jar.read(source)
    return found


def build():
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=CRATE, env={**os.environ, "CARGO_TARGET_DIR": str(TARGET)}, check=True)
    return TARGET / "release" / ("rekkit-sounds.exe" if os.name == "nt" else "rekkit-sounds")


def edit(mod):
    wanted = waiting(mod)
    if not wanted:
        return
    found = originals(mod, wanted)
    if missing := sorted(set(wanted) - set(found)):
        raise OSError(f"not in the original archives: {', '.join(missing)}")
    tool = build()
    with tempfile.TemporaryDirectory() as folder:
        pairs = {}
        for number, (out, data) in enumerate(found.items()):
            before, after = Path(folder) / f"{number}.ogg", Path(folder) / f"{number}-edited.ogg"
            before.write_bytes(data)
            subprocess.run([str(tool), str(before), str(after)], check=True)
            pairs[out] = after
        for out, after in pairs.items():
            shutil.copyfile(after, ROOT / "mods" / mod / out)
    for path, amap in maps(mod):
        for entry in amap.get("copies", []):
            if entry.get("out") in pairs:
                entry.update(origin="derived", method=METHOD)
        path.write_text(json.dumps(amap, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    print(f"[sounds] {mod}: {len(pairs)} sounds edited", flush=True)


if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] in ("-h", "--help"):
        sys.exit(__doc__)
    if sys.argv[1] == "--setup":
        build()
    else:
        edit(sys.argv[1])
        subprocess.run([sys.executable, str(ROOT / "scripts" / "update_asset_ledger.py"), "--mod", sys.argv[1]])

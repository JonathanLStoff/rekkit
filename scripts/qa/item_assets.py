#!/usr/bin/env python3
"""Redraw a finished permission mod's item textures with Solstice, in the background of `make workit`.

A mod waiting for it has "asset_status": "pending" in rekkit-release.json, so any machine that can run the model
picks it up after a pull. Cache: REKKIT_ASSET_HOME (environment or .env), else beside CARGO_TARGET_DIR, else ~/.cache.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts" / "texture_bench")]
import mod_license  # noqa: E402

STOP = ROOT / "tmp" / "qa" / "item-assets.stop"
MIN_VRAM_MB = 3000
MIN_FREE_GB = 12
STRENGTHS = (0.5, 0.65, 0.75)
ASSET_VERSION = 2  # raise it when this process changes, and describe the new one in VERSIONS
VERSIONS = ROOT / "planning" / "asset-versions.json"
PACKAGES = ["torch", "transformers==5.27.1", "safetensors", "huggingface_hub", "numpy", "pillow", "sentencepiece"]


def setting(name):
    env = ROOT / ".env"
    lines = env.read_text(encoding="utf-8").splitlines() if env.is_file() else []
    found = [line.split("=", 1)[1].strip().strip("\"'") for line in lines if line.strip().startswith(name + "=")]
    return os.environ.get(name) or (found[-1] if found else "")


def home():
    if setting("REKKIT_ASSET_HOME"):
        return Path(setting("REKKIT_ASSET_HOME"))
    target = setting("CARGO_TARGET_DIR")
    return Path(target).parent / "rekkit-assets" if target else Path.home() / ".cache" / "rekkit-assets"


def env_python():
    return home() / "env" / ("Scripts/python.exe" if os.name == "nt" else "bin/python")


def incapable():
    smi = shutil.which("nvidia-smi")
    if not smi:
        return "no NVIDIA GPU"
    out = subprocess.run([smi, "--query-gpu=memory.total", "--format=csv,noheader,nounits"], capture_output=True, text=True)
    memory = max((int(v) for v in out.stdout.split() if v.isdigit()), default=0)
    if memory < MIN_VRAM_MB:
        return f"{memory} MB of video memory, {MIN_VRAM_MB} needed"
    if not env_python().is_file():
        existing = next(p for p in [home(), *home().parents] if p.exists())
        if shutil.disk_usage(existing).free < MIN_FREE_GB * 2**30:
            return f"less than {MIN_FREE_GB} GB free at {existing} (set REKKIT_ASSET_HOME to a bigger drive)"
    return ""


def install():
    ready = home() / "env" / ".rekkit-ready"
    if ready.is_file():
        return
    if not env_python().is_file():
        subprocess.run([sys.executable, "-m", "venv", str(home() / "env")], check=True)
    python = str(env_python())
    if subprocess.run([python, "-c", "import torch, transformers, sys; sys.exit(not torch.cuda.is_available())"]).returncode:
        print("[item-assets] installing the model libraries (several GB, first run only)", flush=True)
        env = dict(os.environ, UV_CACHE_DIR=str(home() / "uvcache"))
        uv = shutil.which("uv")
        if not uv:
            subprocess.run([python, "-m", "pip", "install", "uv"], check=True)
        command = [uv] if uv else [python, "-m", "uv"]
        subprocess.run(command + ["pip", "install", "--python", python, "--torch-backend=auto", *PACKAGES], check=True, env=env)
    ready.write_text("ok\n")


def release(mod):
    path = ROOT / "mods" / mod / "rekkit-release.json"
    try:
        return path, json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return path, None


def set_status(mod, status):
    path, data = release(mod)
    if data is None and path.is_file():
        return
    data = data or {}
    data["asset_status"] = status
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def pending():
    return [p.parent.name for p in sorted((ROOT / "mods").glob("*/rekkit-release.json"))
            if (release(p.parent.name)[1] or {}).get("asset_status") == "pending"]


def mark_generated(mod, outs):
    for path in (ROOT / "mods" / mod / "asset-map.json", ROOT / "planning" / "mod-meta" / mod / "asset-map.json"):
        if not path.is_file():
            continue
        amap = json.loads(path.read_text(encoding="utf-8"))
        kept = [e for e in amap.get("generated", []) if e.get("out") not in outs]
        amap["generated"] = kept + [{"out": o, "origin": "generated", "method": "solstice-img2img"} for o in sorted(outs)]
        path.write_text(json.dumps(amap, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def record_version(mod):
    data = json.loads(VERSIONS.read_text(encoding="utf-8"))
    data["mods"].setdefault(mod, {"released": None})["working"] = ASSET_VERSION
    data["mods"] = dict(sorted(data["mods"].items()))
    VERSIONS.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def original_id(mod):
    return (release(mod)[1] or {}).get("original_id") or mod


def archives(mod):
    """(archives that are this mod's, every archive)."""
    every = sorted(p for p in (ROOT / "assets").rglob("*") if p.suffix.lower() in (".zip", ".jar"))
    named = []
    for path in (ROOT / "mods" / mod / "asset-map.json", ROOT / "planning" / "mod-meta" / mod / "asset-map.json"):
        if path.is_file():
            for entry in json.loads(path.read_text(encoding="utf-8")).get("source_archives", []):
                named += [p for p in sorted(ROOT.glob(str(entry))) if p.is_file()]
    stem = original_id(mod).split("_")[0].lower()
    return named + [p for p in every if stem in p.name.lower()], every


def sprites(mod):
    """Texture name -> (item, sprite), for the mod's own item textures whose contract names an original picture."""
    assets = ROOT / "mods" / mod / "content" / "assets" / mod
    found = {}
    for folder in sorted((ROOT / "planning" / "mods").glob(mod + ".contract*")):
        for path in sorted(folder.glob("*.json")):
            data = json.loads(path.read_text(encoding="utf-8"))
            sprite = data.get("sprite") if isinstance(data, dict) else None
            sprite = sprite[0] if isinstance(sprite, list) and sprite else sprite
            if not isinstance(sprite, str) or ".png" not in sprite:
                continue
            texture = path.stem
            model = assets / "models" / "item" / f"{path.stem}.json"
            if model.is_file():
                layer = json.loads(model.read_text(encoding="utf-8")).get("textures", {}).get("layer0", "")
                if not layer.startswith(f"{mod}:item/"):
                    continue
                texture = layer.split("/", 1)[1]
            if (assets / "textures" / "item" / f"{texture}.png").is_file():
                found.setdefault(texture, (path.stem, sprite))
    return found


def originals(mod):
    """Texture name -> (item, its picture cut out of the original mod's archive)."""
    import io
    import zipfile

    from PIL import Image

    wanted, sheets, listed, found = sprites(mod), {}, {}, {}
    mine, every = archives(mod) if wanted else ([], [])
    old = original_id(mod)

    def names(archive):
        if archive not in listed:
            try:
                with zipfile.ZipFile(archive) as z:
                    listed[archive] = z.namelist()
            except zipfile.BadZipFile:
                listed[archive] = []
        return listed[archive]

    def sheet_for(member):
        renamed = member.replace(mod, old).replace(mod.split("_")[0], old.split("_")[0])
        wants = [v for m in (member, renamed) for v in (m, m.replace("item/", "textures/items/", 1))]
        for archive in mine + (every if member.count("/") >= 2 else []):
            for want in wants:
                entry = next((n for n in names(archive) if n == want or n.endswith("/" + want)), None)
                if entry:
                    with zipfile.ZipFile(archive) as z:
                        return Image.open(io.BytesIO(z.read(entry))).convert("RGBA")
        return None

    for texture, (item, sprite) in wanted.items():
        member, _, index = sprite.partition("#")
        if member not in sheets:
            sheets[member] = sheet_for(member)
        sheet, number = sheets[member], int(index) if index.isdigit() else 0
        if sheet is None:
            continue
        if sheet.width >= 256 and sheet.width % 256 == 0:
            side = sheet.width // 16
            x, y = number % 16 * side, number // 16 * side
            if y + side <= sheet.height:
                found[texture] = (item, sheet.crop((x, y, x + side, y + side)))
        elif number == 0 and sheet.width == sheet.height:
            found[texture] = (item, sheet)
    return found


def redraw_items(mod):
    """Runs inside the model environment. Returns the textures (relative to the mod) that passed the checks."""
    import random
    import re

    import bench
    import runners

    mod_dir = ROOT / "mods" / mod
    lang_file = mod_dir / "content" / "assets" / mod / "lang" / "en_us.json"
    lang = json.loads(lang_file.read_text(encoding="utf-8")) if lang_file.is_file() else {}
    jobs = []
    for name, (item, original) in originals(mod).items():
        if original.width not in (16, 32) or not 0 < sum(original.getchannel("A").point(lambda v: v > 127 and 1).getdata()) < original.width**2:
            continue
        rel = f"content/assets/{mod}/textures/item/{name}.png"
        label = lang.get(f"item.{mod}.{item}") or item.replace("_", " ")
        category = ("diagonal" if re.search(bench.DIAGONAL, item) else
                    "radial" if re.search(bench.RADIAL, item) else "container")
        big = bench.nearest(original, 32)
        jobs.append({"rel": rel, "path": mod_dir / rel, "label": label, "category": category, "size": 32,
                     "original": big, "palette": bench.palette_of(original),
                     "description": f"{label.lower()}, {'diagonal view' if category == 'diagonal' else 'front view'}"})
    if not jobs:
        return []
    args = SimpleNamespace(onnx=False, solstice_steps=20, palette_lock=True)
    runner = runners.Solstice(args, [j["description"] for j in jobs])
    judge = runners.Judge(sorted({j["label"] for j in jobs}))
    done = []
    for job in jobs:
        for attempt, strength in enumerate(STRENGTHS):
            rng = random.Random(1000 + sum(map(ord, job["path"].stem)))
            job["input"], flipped = bench.warp(job["original"], job["category"], attempt, rng)
            job.update(seed=1000 + attempt, strength=strength)
            candidate = bench.drop_orphans(runner.generate([job])[0][0])
            reason = (bench.silhouette_gate(job["original"], candidate, job["category"], flipped)[0]
                      or bench.structure_gate("A", job["original"], candidate))
            if not reason:
                rank, _, original_rank = judge.score(job["original"], candidate, job["label"])
                reason = "unrecognizable" if rank > max(2, original_rank + 1) else None
            if not reason:
                backup = home() / "backup" / mod / job["path"].name
                if not backup.is_file():
                    backup.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(job["path"], backup)
                candidate.save(job["path"])
                done.append(job["rel"])
                break
        else:
            print(f"[item-assets] {mod}: {job['path'].stem} kept as it was ({reason})", flush=True)
    print(f"[item-assets] {mod}: {len(done)} of {len(jobs)} item textures redrawn", flush=True)
    return done


def process(mod):
    env = dict(os.environ, HF_HOME=str(home() / "hf"), PYTHONWARNINGS="ignore")
    subprocess.run([str(env_python()), __file__, "--redraw", mod], check=True, env=env)
    state = ROOT / "tmp" / "qa" / f"item-assets-{mod}.json"
    mark_generated(mod, set(json.loads(state.read_text(encoding="utf-8"))))
    record_version(mod)
    set_status(mod, "ready")
    subprocess.run([sys.executable, str(ROOT / "scripts" / "update_asset_ledger.py"), "--mod", mod])
    subprocess.run([sys.executable, str(ROOT / "scripts" / "qa" / "stage_mod.py"), mod])
    print(f"[item-assets] {mod} is done", flush=True)


def drain(failed):
    waiting = [m for m in pending() if m not in failed]
    if not waiting:
        return
    why = incapable()
    if why:
        print(f"[item-assets] this machine cannot texture ({why}); still pending: {', '.join(waiting)}", flush=True)
        failed.update(waiting)
        return
    for mod in waiting:
        try:
            install()
            process(mod)
        except (subprocess.CalledProcessError, OSError, ValueError) as error:
            print(f"[item-assets] {mod} failed, stays pending: {error}", flush=True)
            failed.add(mod)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--mark", metavar="MOD", help="queue a finished mod (permission mods only)")
    group.add_argument("--drain", action="store_true", help="texture everything pending, then exit")
    group.add_argument("--watch", action="store_true", help="drain until the stop file appears")
    group.add_argument("--redraw", metavar="MOD", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.mark:
        if not mod_license.is_open_source(args.mark) and sprites(args.mark):
            set_status(args.mark, "pending")
            print(f"[item-assets] {args.mark} queued for item textures")
    elif args.redraw:
        state = ROOT / "tmp" / "qa" / f"item-assets-{args.redraw}.json"
        state.parent.mkdir(parents=True, exist_ok=True)
        state.write_text(json.dumps(redraw_items(args.redraw)), encoding="utf-8")
    else:
        failed = set()
        while True:
            stop = STOP.exists()
            drain(failed)
            if args.drain or stop:
                return
            time.sleep(60)


if __name__ == "__main__":
    main()

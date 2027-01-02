#!/usr/bin/env python3
"""Mark which side of a block takes in and which side gives out, from the block's contract.

A contract file (planning/mods/<id>.contract/<block>.json) says it:

    "ports": {"north": "out", "south": "in", "side": "in", "up": "in", "down": "in"}
    "ports": {"none": "takes power on every side"}     why the block needs no marks
    "active_ports": {...}                              the same for the <block>_active model

Faces are the model's (north is the front); "side" is south, west and east; "all" is every face. The
marks are the same in every mod, so a player learns them once: a teal ring around a dark hole takes in,
an orange diamond with a bright middle gives out.

Usage: python scripts/port_marks.py --mod <id> [--check]

It draws each mark over the face's texture. A texture that faces with another mark (or none) also use
gets a copy of its own, textures/block/ports/<block>_<face>.png, and the model is pointed at it. Running
it again changes nothing. make contract-check fails on a face without its mark.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIRS = ("down", "up", "north", "south", "west", "east")
GROUPS = {"side": ("south", "west", "east"), "all": DIRS}
KINDS = ("in", "out")
COLOURS = {"K": (16, 18, 22), "T": (28, 154, 184), "t": (122, 230, 244), "O": (200, 112, 44),
           "Y": (255, 196, 80), "W": (255, 255, 255)}
MARKS = {
    "in": ("KKKKKKKK", "KttttttK", "KtTTTTTK", "KtTKKTTK", "KtTKKTTK", "KtTTTTTK", "KtTTTTTK", "KKKKKKKK"),
    "out": ("KKKOOKKK", "KKOYYOKK", "KOYYYYOK", "OYYWWYYO", "OYYWWYYO", "KOYYYYOK", "KKOYYOKK", "KKKOOKKK"),
}


def faces_of(ports: dict) -> dict[str, str]:
    """Each direction's mark; the exact name wins over side, and side over all."""
    out: dict[str, str] = {}
    for key in ("all", "side"):
        for d in GROUPS[key]:
            if ports.get(key) in KINDS:
                out[d] = ports[key]
    out.update({d: ports[d] for d in DIRS if ports.get(d) in KINDS})
    return out


def draw_mark(img, kind: str):
    """Draws the mark in the middle half of `img`, at the picture's own scale."""
    scale = max(1, img.width // 16)
    left = (img.width - 8 * scale) // 2
    for y, row in enumerate(MARKS[kind]):
        for x, ch in enumerate(row):
            img.paste((*COLOURS[ch], 255), (left + x * scale, left + y * scale, left + (x + 1) * scale, left + (y + 1) * scale))
    return img


def has_mark(img, kind: str) -> bool:
    want = draw_mark(img.copy(), kind)
    return want.tobytes() == img.tobytes()


def contracts(mod_id: str) -> dict[str, dict]:
    """Each block's contract that declares ports."""
    out = {}
    for path in sorted((ROOT / "planning" / "mods" / f"{mod_id}.contract").glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(data.get("ports"), dict):
            out[path.stem] = data
    return out


def wanted(mod_id: str) -> list[tuple[str, Path, dict[str, str]]]:
    """(block, model file, each face's mark)"""
    models = ROOT / "mods" / mod_id / "content" / "assets" / mod_id / "models" / "block"
    out = []
    for block, data in contracts(mod_id).items():
        for key, suffix in (("ports", ""), ("active_ports", "_active")):
            ports = data.get(key) or (data["ports"] if suffix else {})
            faces, model = faces_of(ports), models / f"{block}{suffix}.json"
            if faces and (model.is_file() or not suffix):
                out.append((block + suffix, model, faces))
    return out


def sources(mod_id: str) -> dict[str, str]:
    """Each marked copy's own texture, unmarked: the picture it is drawn from, and the one the original's sprite is."""
    path = ROOT / "mods" / mod_id / "art" / "ports.json"
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def problems(mod_id: str) -> list[tuple[str, str]]:
    """(block, why) for every declared port whose face does not show its mark."""
    from PIL import Image

    textures = ROOT / "mods" / mod_id / "content" / "assets" / mod_id / "textures"
    found = []
    for block, model, faces in wanted(mod_id):
        if not model.is_file():
            found.append((block, f"declares ports, but has no model {model.name} to mark"))
            continue
        refs = json.loads(model.read_text(encoding="utf-8")).get("textures") or {}
        for face, kind in faces.items():
            ref = resolve(refs, face)
            path = textures / f"{(ref or '').split(':')[-1]}.png"
            if not ref or not path.is_file():
                found.append((block, f"face {face}: no texture of the mod's own to mark"))
                continue
            with Image.open(path) as img:
                if not has_mark(img.convert("RGBA"), kind):
                    found.append((block, f"face {face} ({ref}) does not show its {kind}put mark: python scripts/port_marks.py --mod {mod_id}"))
    return found


def resolve(refs: dict, face: str) -> str | None:
    ref = refs.get(face) or refs.get("all") or refs.get("side" if face not in ("up", "down") else "end")
    while isinstance(ref, str) and ref.startswith("#"):
        ref = refs.get(ref[1:])
    return ref if isinstance(ref, str) else None


def apply(mod_id: str) -> int:
    from PIL import Image

    assets = ROOT / "mods" / mod_id / "content" / "assets" / mod_id
    marks: dict[str, set] = {}
    jobs, copies = wanted(mod_id), sources(mod_id)
    by_model = {model: faces for _, model, faces in jobs}
    for model in sorted((assets / "models").rglob("*.json")):
        refs = json.loads(model.read_text(encoding="utf-8")).get("textures") or {}
        for face, ref in refs.items():
            if face != "particle" and isinstance(ref, str) and not ref.startswith("#"):
                marks.setdefault(ref, set()).add(by_model.get(model, {}).get(face))
    drawn = 0
    for block, model, faces in jobs:
        data = json.loads(model.read_text(encoding="utf-8"))
        refs, before = data["textures"], dict(data["textures"])
        for face, kind in faces.items():
            ref = resolve(before, face)
            if not ref or not ref.startswith(f"{mod_id}:"):
                raise SystemExit(f"{model}: face {face} has no texture of the mod's own")
            shared = ref in copies or marks.get(ref, set()) != {kind}
            origin = copies.get(ref, ref)
            source = assets / "textures" / f"{origin.split(':')[1]}.png"
            name = f"block/ports/{block}_{face}" if shared else ref.split(":")[1]
            target = assets / "textures" / f"{name}.png"
            with Image.open(source) as img:
                picture = draw_mark(img.convert("RGBA"), kind)
            target.parent.mkdir(parents=True, exist_ok=True)
            picture.save(target)
            refs[face] = f"{mod_id}:{name}"
            if shared:
                copies[refs[face]] = origin
            drawn += 1
        if refs != before:
            model.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8", newline="\n")
    if copies:
        path = ROOT / "mods" / mod_id / "art" / "ports.json"
        path.write_text(json.dumps(dict(sorted(copies.items())), indent=2) + "\n", encoding="utf-8", newline="\n")
    return drawn


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mod", required=True)
    ap.add_argument("--check", action="store_true", help="Only say which faces lack their mark")
    args = ap.parse_args()
    if not args.check:
        print(f"{args.mod}: {apply(args.mod)} faces marked")
    found = problems(args.mod)
    for block, why in found:
        print(f"{args.mod}:{block}: {why}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())

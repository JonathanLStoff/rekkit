#!/usr/bin/env python3
"""Standard prompts for a mod's new textures, and the agy images made from them.

planning/art-prompts/style.json   the general pixel art instructions, for every mod: the style, one text per kind of
                                  texture (item, plant, block, face, icon), the request and the agy model
planning/art-prompts/<mod>.json   optional: the mod's colours, and notes on single textures (who draws it, its kind,
                                  its subject, its needs, when it was approved)
A texture without a note needs only --subject "..." --kind item with --only item/<name>.

A texture "by": "agy" is made by agy's image tool, then rebuilt as a true sprite: the picture's own pixel grid is
found, each cell gives one colour, the magenta goes clear and the colours are reduced. A picture whose grid is not
the texture's size is asked for again; the best try is kept and reported. "by": "claude" is drawn as .pixels by an
agent from the same subject (--print shows it).

One prompt gives another picture each time: --variants 3 makes key~1 to key~3 to choose from, and a texture with an
"approved" date is not made again (--again does). For a family that must match, approve one and derive the others
from its .pixels (recoloured crystals, one shaft with other tips) instead of asking for each. No picture of the original is ever sent or read, except by --sheet.

Results: target/art/<mod>/{raw,png}/ and made.json (prompt, models, date, grid). Needs Pillow and numpy.

Usage:
  make art-image MOD=thaumrust_3 [ONLY=<regex>] [ARGS="--print"]      or, the same:
  py -3 scripts/art_image.py --mod thaumrust_3 --print [--only wand]
  py -3 scripts/art_image.py --mod thaumrust_3 --only 'item/.*shard' [--tries 3] [--jobs 3]
  py -3 scripts/art_image.py --mod thaumrust_3 --sheet           target/art/<mod>/sheet.png, beside the present textures
  py -3 scripts/art_image.py --mod thaumrust_3 --accept --only wand_of_fire [--variant 2]     writes mods/<mod>/art/textures/*.pixels
"""
import argparse
import datetime
import hashlib
import json
import re
import shutil
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
PROMPTS = ROOT / "planning" / "art-prompts"
AGY_IMAGES = Path.home() / ".gemini" / "antigravity-cli" / "brain"
CHARS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
LOCK = threading.Lock()


def load(mod):
    style = json.loads((PROMPTS / "style.json").read_text(encoding="utf-8"))
    notes = PROMPTS / f"{mod}.json"
    book = json.loads(notes.read_text(encoding="utf-8")) if notes.is_file() else {"mod": mod, "textures": {}}
    for key, t in book["textures"].items():
        if t.get("kind") not in style["kinds"] or t.get("by") not in ("agy", "claude") or not t.get("subject"):
            sys.exit(f"{mod}.json: {key} needs a subject, by (agy or claude) and a kind ({', '.join(style['kinds'])})")
    return style, book


def prompt_for(style, book, key):
    t = book["textures"][key]
    kind = style["kinds"][t["kind"]]
    return style["request"].format(
        name=key.rsplit("/", 1)[1], subject=t["subject"], kind=kind["text"], colours=book.get("colours", ""),
        style=style["style"].format(size=kind["size"], max_colours=style["max_colours"])).replace("  ", " ").replace(" </prompt>", "</prompt>")


def find_grid(im, axis):
    """(period, phase) in pixels of the picture's own grid along one axis: where its colour edges gather."""
    edges = np.abs(np.diff(im, axis=axis)).sum(2).sum(1 - axis)
    length = len(edges) + 1
    edges = np.minimum(edges, np.percentile(edges, 99.5))
    total, best = edges.sum() or 1, (-9, length / 16, 0)
    for cells in np.arange(12, 80.01, .25):
        period = length / cells
        for phase in np.arange(0, period, max(1, period / 24)):
            hit = np.zeros(length - 1, bool)
            lines = np.round(np.arange(phase, length - 1, period)).astype(int)
            for off in (-2, -1, 0, 1):
                q = lines + off
                hit[q[(q >= 0) & (q < length - 1)]] = True
            score = edges[hit].sum() / total - hit.mean()
            if score > best[0] + .004:
                best = (score, period, phase)
    return best[1:]


def spans(length, period, phase):
    start, out = phase - period if phase > period * .5 else phase, []
    while start < length - period * .4:
        out.append((max(0, start), min(length, start + period)))
        start += period
    return out


def clean(src, size, tile, colours):
    """The enlarged picture as a size x size sprite, and (width, height) of its subject in the picture's own cells."""
    im = np.asarray(Image.open(src).convert("RGB")).astype(float)
    rows, cols = spans(im.shape[0], *find_grid(im, 0)), spans(im.shape[1], *find_grid(im, 1))

    def middle(span):
        inset = (span[1] - span[0]) * .25
        return slice(int(span[0] + inset), max(int(span[0] + inset) + 1, int(span[1] - inset)))

    g = np.array([[np.median(im[middle(y), middle(x)].reshape(-1, 3), axis=0) for x in cols] for y in rows])
    solid = ~((g[..., 0] - g[..., 1] > 90) & (g[..., 2] - g[..., 1] > 90) & (np.abs(g[..., 0] - g[..., 2]) < 70))
    if not solid.any():
        raise ValueError("nothing but background")
    ys, xs = np.where(solid)
    box = slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1)
    g, solid = g[box], solid[box]
    h, w = solid.shape
    if max(h, w) > size or (tile and (h, w) != (size, size)):
        hh, ww = (size, size) if tile else (max(1, round(h * size / max(h, w))), max(1, round(w * size / max(h, w))))
        iy, ix = ((np.arange(hh) + .5) * h / hh).astype(int), ((np.arange(ww) + .5) * w / ww).astype(int)
        g, solid = g[iy][:, ix], solid[iy][:, ix]
    hh, ww = solid.shape
    line = Image.fromarray(g[solid].reshape(1, -1, 3).round().astype(np.uint8))
    line = line.quantize(colours, method=Image.Quantize.MEDIANCUT, kmeans=3).convert("RGB")
    sprite = np.zeros((size, size, 4), np.uint8)
    part = np.zeros((hh, ww, 4), np.uint8)
    part[solid] = np.c_[np.asarray(line).reshape(-1, 3), np.full(int(solid.sum()), 255)]
    top, left = (size - hh) // 2, (size - ww) // 2
    sprite[top:top + hh, left:left + ww] = part
    return Image.fromarray(sprite), (w, h)


def ask_agy(prompt, model, name, timeout):
    exe = shutil.which("agy")
    if not exe:
        sys.exit("agy is not installed")
    work = ROOT / "target" / "art" / "agy"
    work.mkdir(parents=True, exist_ok=True)
    began = time.time()
    try:
        run = subprocess.run([exe, "-p", prompt, "--model", model, "--mode", "accept-edits", "--print-timeout",
                              f"{timeout}s"], cwd=work, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                             encoding="utf-8", errors="replace", timeout=timeout + 20)
        said = run.stdout + run.stderr
    except subprocess.TimeoutExpired:
        said = "timed out"
    for word in re.findall(r"[^\s`'\"]+\.(?:jpg|jpeg|png|webp)", said):
        p = Path(word)
        if p.is_file() and AGY_IMAGES in p.resolve().parents and p.stat().st_mtime >= began - 2:
            return p, said
    return None, said


def make(style, book, key, tag, out, tries, timeout):
    t, kind = book["textures"][key], style["kinds"][book["textures"][key]["kind"]]
    prompt, name, size = prompt_for(style, book, key), key.rsplit("/", 1)[1], kind["size"]
    best, said = None, ""
    for n in range(1, tries + 1):
        picture, said = ask_agy(prompt, style["agy_model"], name, timeout)
        if not picture:
            if n < tries and re.search(r"\b(503|429)\b|capacity", said):
                time.sleep(30 * n)
            continue
        raw = out / "raw" / f"{key.replace('/', '__')}{tag}.{n}{picture.suffix}"
        shutil.copyfile(picture, raw)
        try:
            sprite, (w, h) = clean(raw, size, kind["tile"], style["max_colours"])
        except ValueError as e:
            said = str(e)
            continue
        fits = (w, h) == (size, size) if kind["tile"] else size * .7 <= max(w, h) <= size
        off = 0 if fits else abs(max(w, h) - size)
        if best is None or off < best[0]:
            best = (off, sprite, raw, (w, h), n)
        if fits:
            break
    if not best:
        return f"FAILED  {key}{tag}: {said.strip()[-160:] or 'no picture'}"
    off, sprite, raw, cells, n = best
    png = out / "png" / f"{key}{tag}.png"
    png.parent.mkdir(parents=True, exist_ok=True)
    sprite.save(png)
    with LOCK:
        log = out / "made.json"
        made = json.loads(log.read_text(encoding="utf-8")) if log.is_file() else {}
        made[key + tag] = {"by": "agy", "agy_model": style["agy_model"], "image_model": style["image_model"],
                     "style_version": style["version"], "prompt": prompt,
                     "prompt_sha": hashlib.sha256(prompt.encode()).hexdigest()[:12],
                     "date": datetime.date.today().isoformat(), "raw": raw.name, "tries": n,
                     "cells": list(cells), "exact": off == 0}
        log.write_text(json.dumps(made, indent=2) + "\n", encoding="utf-8")
    return f"{'ok     ' if off == 0 else 'RESIZED'} {key}{tag}: {cells[0]}x{cells[1]} cells, try {n}"


def accept(mod, key, tag, out):
    im = Image.open(out / "png" / f"{key}{tag}.png").convert("RGBA")
    px = list(im.getdata())
    colours = sorted({p for p in px if p[3]}, key=sum)
    char = {c: CHARS[i] for i, c in enumerate(colours)}
    rows = ["".join(char.get(px[y * im.width + x], ".") for x in range(im.width)) for y in range(im.height)]
    dst = ROOT / "mods" / mod / "art" / "textures" / f"{key}.pixels"
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text("palette:\n" + "".join(f"  {char[c]} #{c[0]:02x}{c[1]:02x}{c[2]:02x}{'' if c[3] == 255 else format(c[3], '02x')}\n" for c in colours)
                   + "grid:\n" + "".join(f"  {r}\n" for r in rows), encoding="utf-8", newline="\n")
    return dst.relative_to(ROOT).as_posix()


def sheet(mod, keys, out):
    now = ROOT / "mods" / mod / "content" / "assets" / mod / "textures"
    rows = [[now / f"{k}.png", out / "png" / f"{k}.png", *sorted((out / "png" / k).parent.glob(f"{k.rsplit('/', 1)[1]}~*.png"))]
            for k in keys]
    im = Image.new("RGB", (136 * max(map(len, rows)), 150 * len(rows)), (139, 139, 139))
    d = ImageDraw.Draw(im)
    for y, (key, files) in enumerate(zip(keys, rows)):
        for x, p in enumerate(files):
            d.text((x * 136 + 4, y * 150 + 3), key.rsplit("/", 1)[1][:21] if x == 0 else "new" if x == 1 else p.stem[-2:], fill="white")
            if p.is_file():
                t = Image.open(p).convert("RGBA").resize((128, 128), 0)
                im.paste(t, (x * 136 + 4, y * 150 + 18), t)
    im.save(out / "sheet.png")
    return out / "sheet.png"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mod", required=True)
    ap.add_argument("--only", default="", help="a regex on the texture's key")
    ap.add_argument("--subject", default="", help="what to draw, for a texture without a note")
    ap.add_argument("--kind", default="item", help="with --subject: which kind's instructions")
    ap.add_argument("--print", action="store_true", dest="show", help="print the prompts, start nothing")
    ap.add_argument("--sheet", action="store_true")
    ap.add_argument("--accept", action="store_true")
    ap.add_argument("--variants", type=int, default=0, help="pictures of each to choose from")
    ap.add_argument("--variant", type=int, default=0, help="with --accept: which of them")
    ap.add_argument("--again", action="store_true", help="also those already approved")
    ap.add_argument("--tries", type=int, default=3)
    ap.add_argument("--jobs", type=int, default=3)
    ap.add_argument("--timeout", type=int, default=170)
    a = ap.parse_args()
    style, book = load(a.mod)
    if a.subject:
        if not re.fullmatch(r"[a-z0-9_]+(/[a-z0-9_]+)+", a.only) or a.kind not in style["kinds"]:
            sys.exit(f"--subject needs --only <folder>/<name> and --kind ({', '.join(style['kinds'])})")
        book["textures"] = {a.only: {"by": "agy", "kind": a.kind, "subject": a.subject}}
    keys = [k for k in book["textures"] if re.search(a.only, k)]
    out = ROOT / "target" / "art" / a.mod
    if a.show:
        for k in keys:
            t = book["textures"][k]
            words = prompt_for(style, book, k)
            if t["by"] == "claude":
                words = words[words.rindex("<prompt>") + 8:words.rindex("</prompt>")]
            print(f"== {k} (by {t['by']})\n{words}" + (f"\nneeds: {t['needs']}" if t.get("needs") else ""))
        return 0
    if a.sheet:
        print(sheet(a.mod, keys, out))
        return 0
    if a.accept:
        if not a.only:
            sys.exit("--accept needs --only: accept what a person has approved")
        for k in keys:
            print(accept(a.mod, k, f"~{a.variant}" if a.variant else "", out))
        return 0
    (out / "raw").mkdir(parents=True, exist_ok=True)
    keys = [k for k in keys if book["textures"][k]["by"] == "agy" and (a.again or not book["textures"][k].get("approved"))]
    if not keys:
        print("Nothing to make: every match is approved already (--again) or drawn by Claude (--print).")
        return 0
    todo = [(k, f"~{n}" if a.variants else "") for k in keys for n in range(1, max(1, a.variants) + 1)]
    with ThreadPoolExecutor(a.jobs) as pool:
        lines = []
        for line in pool.map(lambda job: make(style, book, *job, out, a.tries, a.timeout), todo):
            print(line, flush=True)
            lines.append(line)
    return 1 if any(line.startswith("FAILED") for line in lines) else 0


if __name__ == "__main__":
    raise SystemExit(main())

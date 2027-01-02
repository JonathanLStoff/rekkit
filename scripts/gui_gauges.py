#!/usr/bin/env python3
"""Do a mod's screens draw their gauges where the original does, and does each full gauge fill its well?

Usage: python scripts/gui_gauges.py --mod ID [--dir assets/decompiled/<archive>] [--list]

The original's own files are the answer key. From each decompiled Gui class it takes every
drawTexturedModalRect call and the sheet it draws from, then checks the port's sheet and Rust:

  fit    a full gauge on our sheet leaves more of its well showing than the original's does on its
         sheet: the art of the well and of the fill have different shapes (an arrow in a square box)
  draw   the port's Rust has no `part([x, y], ...)` at the spot the original draws at. Only literal
         numbers can be read; a call that hides them behind a name is a `look`, never a pass
  look   what this check could not decide; a person or the live gauge scenario has to

Exits 1 on any fit or draw problem, 2 when it found no original gauges to compare (never a pass).
"""
import argparse
import re
import sys
from collections import Counter
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ARCHIVES = {
    "inrustrialcraft_2": "IC2",
    "buildrust": "buildcraft",
    "equivalent_rust_2": "EE2ClientV1.4.6.5",
    "rustpower_2": "redpowermechanical",
    "rustyrails": "rustyrails",
    "computercraft": "computercraft",
    "applied_energistics": "appeng-rv9-i",
    "thermal_rustpansion": "ThermalExpansion-[1.7.10]4.1.5-248",
}
CALL = re.compile(r"\b(?:b|drawTexturedModalRect|func_73729_b)\((.*)\);")
SHEET = re.compile(r'"([^"]+\.png)"')
GREY = (198, 198, 198, 255)
SLACK = 0.12  # how much worse than the original a fill may cover its well


def split(args: str) -> list[str]:
    out, depth, start = [], 0, 0
    for i, ch in enumerate(args):
        depth += (ch in "([") - (ch in ")]")
        if ch == "," and depth == 0:
            out.append(args[start:i])
            start = i + 1
    return [a.strip() for a in [*out, args[start:]]]


def full_values(text: str) -> dict[str, int]:
    """Every local gauge length at its fullest: `int l = x.gaugeScaled(14)` or `(int)(24.0F * level)`."""
    full = {}
    for name, value in re.findall(r"\bint (\w+) = ([^;]+);", text):
        if m := re.search(r"\w+\((\d+)\)|\b(\d+)(?:\.0F?)? \*", value):
            full[name] = int(m[1] or m[2])
        elif value.strip().isdigit():
            full[name] = int(value)
    return full


def number(expr: str, names: dict[str, int], origin: bool) -> int | None:
    """The value of a Java int expression; `origin` drops the leading screen corner (`j + `)."""
    if origin:
        expr, n = re.subn(r"^(?:this\.)?\w*[A-Za-z]\w*\s*\+\s*(?=[\d(])", "", expr)
        if not n:
            return None
    expr = re.sub(r"\(int\)", "", expr)
    expr = re.sub(r"[A-Za-z_]\w*", lambda m: str(names.get(m[0], m[0])), expr)
    if not re.fullmatch(r"[\d\s+\-*()]+", expr):
        return None
    try:
        return int(eval(expr))  # digits, + - * and brackets only, by the test above
    except (SyntaxError, ValueError):
        return None


def original_gauges(folder: Path) -> tuple[list[dict], list[str]]:
    found, unread = [], []
    for path in sorted(folder.rglob("*.java")):
        text = path.read_text(encoding="utf-8", errors="replace")
        sheets = SHEET.findall(text)
        if not sheets or not CALL.search(text):
            continue
        names = full_values(text)
        for no, line in enumerate(text.splitlines(), 1):
            m = CALL.search(line)
            args = split(m[1]) if m else []
            if len(args) != 6 or re.fullmatch(r"0, 0", ", ".join(args[2:4])):
                continue
            values = [number(a, names, i < 2) for i, a in enumerate(args)]
            where = f"{path.stem}:{no}"
            if None in values or len(set(sheets)) != 1 or min(values[4:]) <= 0:
                unread.append(f"{where}: {line.strip()}")
            else:
                found.append({"where": where, "sheet": sheets[0], "rect": values})
    return found, unread


def key(path: str) -> str:
    return re.sub(r"[^a-z0-9]", "", Path(path).stem.lower())


def covered(sheet: Image.Image, rect: list[int]) -> float | None:
    """How much of the well (what is not panel) under a full gauge its fill covers; None without a well."""
    x, y, u, v, w, h = rect
    # The panel's colour is the commonest one around the gauge.
    frame = sheet.crop((max(x - 6, 0), max(y - 6, 0), x + w + 6, y + h + 6))
    colours = Counter(frame.get_flattened_data())
    panel = GREY if GREY in colours else colours.most_common(1)[0][0]
    well = filled = 0
    for dy in range(h):
        for dx in range(w):
            if max(x + dx, u + dx) >= sheet.width or max(y + dy, v + dy) >= sheet.height:
                continue
            if sheet.getpixel((x + dx, y + dy)) != panel:
                well += 1
                filled += sheet.getpixel((u + dx, v + dy))[3] > 0
    return filled / well if well else None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mod", required=True)
    ap.add_argument("--dir", type=Path)
    ap.add_argument("--list", action="store_true", help="print every original gauge read")
    args = ap.parse_args()
    folder = args.dir or ROOT / "assets/decompiled" / ARCHIVES.get(args.mod, args.mod)
    gauges, unread = original_gauges(folder)
    guis = ROOT / "mods" / args.mod / "content/assets" / args.mod / "textures/gui"
    ours = {key(p.name): p for p in guis.rglob("*.png")}
    theirs = {}
    for p in folder.rglob("*.png"):
        theirs.setdefault(key(p.name), p)
    rust = "\n".join(p.read_text(encoding="utf-8") for p in (ROOT / "mods" / args.mod).glob("hooks/src/**/*.rs"))
    spots = {(int(float(a)), int(float(b))) for a, b in
             re.findall(r"\[\s*(\d+(?:\.\d+)?)\s*,\s*(\d+(?:\.\d+)?)(?:\s*-\s*\w+)?\s*\]", rust)}
    problems, looks = [], [f"cannot read {line}" for line in unread]
    for g in gauges:
        x, y, u, v, w, h = g["rect"]
        name = key(g["sheet"])
        label = f"{g['where']} {Path(g['sheet']).stem} at {x},{y} from {u},{v} size {w}x{h}"
        if args.list:
            print(f"  read {label}")
        if not ({(x, y), (x, y + h), (x, y + h - 2)} & spots):
            looks.append(f"draw  {label}: no literal at that spot in the port's Rust")
        if name not in ours or name not in theirs:
            looks.append(f"fit   {label}: no such sheet in {'the port' if name not in ours else 'the archive'}")
            continue
        want, got = (covered(Image.open(p).convert("RGBA"), g["rect"]) for p in (theirs[name], ours[name]))
        if want is None:
            looks.append(f"fit   {label}: the original has no well there")
        elif got is None or got < want - SLACK:
            problems.append(f"fit   {label}: full, it covers {0 if got is None else got:.0%} of its well; the original's covers {want:.0%}")
    print(f"{args.mod}: {len(gauges)} original gauges read, {len(problems)} problems, {len(looks)} to look at")
    for line in problems:
        print("  PROBLEM", line)
    for line in looks:
        print("  look   ", line)
    if not gauges:
        return 2
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())

"""Draw Blood Magic's art. Usage: python mods/blood_magic/art/paint/build.py [name-prefix ...] [--sheet out.png] [--map]

Opaque-or-clear 16x16 pictures become art/textures/**.pixels, which `make art MOD=blood_magic` renders; the others (UV sheets,
32x32, partial alpha) are written as PNGs here, since art.py only makes the mod's one resolution. --map records those in asset-map.json."""
import importlib
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD = HERE.parents[1]
OUT = MOD / "content/assets/blood_magic/textures"
sys.path.insert(0, str(HERE))
CHARS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!$%&()*+-/:;<=>?@[]^_{|}~"


def pixels(im) -> str:
    keys, rows = {}, []
    for y in range(im.height):
        row = ""
        for x in range(im.width):
            p = im.getpixel((x, y))
            row += "." if not p[3] else keys.setdefault(p[:3], CHARS[len(keys)])
        rows.append("  " + row)
    return "palette:\n" + "".join("  %s #%02x%02x%02x\n" % (k, *c) for c, k in keys.items()) + "grid:\n" + "\n".join(rows) + "\n"


def main():
    import lib
    from PIL import Image
    args = sys.argv[1:]
    sheet = args.pop(args.index("--sheet") + 1) if "--sheet" in args else None  # review picture
    prefixes = tuple(a for a in args if not a.startswith("--"))
    owner = {}
    for f in sorted(HERE.glob("*.py")):
        if f.stem in ("lib", "build"):
            continue
        try:
            importlib.import_module(f.stem)
        except Exception as e:  # another module being edited must not stop this one
            print(f"SKIPPED {f.name}: {type(e).__name__}: {e}", file=sys.stderr)
        for n in lib.TEXTURES:
            owner.setdefault(n, f.name)
    done, big = [], []
    for name, (w, h, fn) in sorted(lib.TEXTURES.items()):
        if prefixes and not name.startswith(prefixes):
            continue
        c = lib.Canvas(w, h)
        fn(c)
        im = c.image()
        png = OUT / f"{name}.png"
        if not png.is_file() or Image.open(png).size != (w, h):
            raise SystemExit(f"{name}: no such texture, or not {w}x{h}")
        if (w, h) == (16, 16) and all(p[3] == 255 for p in c.p.values()):
            src = MOD / "art/textures" / f"{name}.pixels"
            src.parent.mkdir(parents=True, exist_ok=True)
            src.write_text(pixels(im), encoding="utf-8", newline="\n")
        else:
            big.append(name)
        im.save(png)
        done.append((name, im))
    if "--map" in args:
        path = MOD / "asset-map.json"
        amap = json.loads(path.read_text(encoding="utf-8"))
        entries = {g["out"]: g for g in amap["generated"]}
        for n in big:
            out = f"content/assets/blood_magic/textures/{n}.png"
            entries[out] = {"source": f"art/paint/{owner[n]}", "out": out, "origin": "generated", "method": "drawn by art/paint/build.py"}
        amap["generated"] = sorted(entries.values(), key=lambda g: g["out"])
        path.write_text(json.dumps(amap, indent=2) + "\n", encoding="utf-8")
    if sheet and done:
        cell = max(max(i.size) for _, i in done)
        z = max(1, 128 // cell)
        cols = min(len(done), max(1, 1200 // (cell * z + 8)))
        im = Image.new("RGB", (cols * (cell * z + 8), -(-len(done) // cols) * (cell * z + 8)), (120, 130, 140))
        for i, (_, t) in enumerate(done):
            t = t.resize((t.width * z, t.height * z), Image.NEAREST)
            im.paste(t, (i % cols * (cell * z + 8) + 4, i // cols * (cell * z + 8) + 4), t)
        im.save(sheet)
        print("sheet (left to right, top to bottom):", " ".join(n for n, _ in done))
    print(f"{len(done)} drawn.")


main()

"""Draw Forustry's art families: families/*.py -> PNGs, a preview sheet, and (--map) asset-map.json.

  python mods/forustry/art/render.py <family>...          write the PNGs and <family>.png preview sheets
  python mods/forustry/art/render.py --map <family>...    also record them in asset-map.json (one at a time)
"""
import importlib
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ART = Path(__file__).resolve().parent
MOD, ROOT = ART.parent, ART.parents[2]
TEX = "content/assets/forustry/textures/"
SHEETS = ROOT / "target/fleet/scratch/forustry-art-1"
sys.path.insert(0, str(ART))


def image(c):
    im = Image.new("RGBA", (c.w, c.h))
    im.putdata([p for row in c.p for p in row])
    return im


def tinted(im, colour):
    t = [int(colour.lstrip("#")[i:i + 2], 16) for i in (0, 2, 4)]
    out = im.copy()
    out.putdata([(r * t[0] // 255, g * t[1] // 255, b * t[2] // 255, a) for r, g, b, a in im.get_flattened_data()])
    return out


def sheet(name, cells):
    """Pictures enlarged on a grey check, with names; at most 10 wide."""
    scale = 6
    cw, ch = max(max(i.width, 16) for _, i in cells) * scale + 8, max(min(i.height, 64) for _, i in cells) * scale + 18
    cols = max(1, min(len(cells), 1100 // cw))
    out = Image.new("RGBA", (cols * cw, -(-len(cells) // cols) * ch), (118, 118, 122, 255))
    d = ImageDraw.Draw(out)
    for n, (label, im) in enumerate(cells):
        x, y = n % cols * cw + 4, n // cols * ch + 2
        im = im.crop((0, 0, im.width, min(im.height, 64)))
        big = im.resize((im.width * scale, im.height * scale), Image.NEAREST)
        out.paste(big, (x, y), big)
        d.text((x, y + big.height + 1), label[-(cw // 6):], fill="white")
    SHEETS.mkdir(parents=True, exist_ok=True)
    out.convert("RGB").save(SHEETS / f"{name}.png")


def main():
    names = [a for a in sys.argv[1:] if a != "--map"] or sorted(p.stem for p in (ART / "families").glob("*.py"))
    done = {}
    for name in names:
        mod = importlib.import_module(f"families.{name}")
        cells, images = [], {}
        for rel, canvas in mod.pics().items():
            out, im = MOD / TEX / f"{rel}.png", image(canvas)
            with Image.open(out) as old:
                assert old.size == im.size, f"{rel}: drawn {im.size}, must be {old.size}"
            im.save(out)
            images[rel] = im
            cells.append((rel.split("/")[-1], im))
            done[f"{TEX}{rel}.png"] = f"art/families/{name}.py"
        for label, layers in (mod.previews() if hasattr(mod, "previews") else {}).items():
            size = images[layers[0][0]].size
            both = Image.new("RGBA", size)
            for rel, colour in layers:
                both.alpha_composite(tinted(images[rel], colour).crop((0, 0) + size))
            cells.append((label, both))
        sheet(name, cells)
        print(f"{name}: {len(images)} pictures, preview {SHEETS / (name + '.png')}")
    if "--map" in sys.argv:
        path = MOD / "asset-map.json"
        amap = json.loads(path.read_text(encoding="utf-8"))
        kept = [g for g in amap["generated"] if g["out"] not in done]
        amap["generated"] = sorted(kept + [{"source": s, "out": o, "origin": "generated", "method": "forestry_art"}
                                           for o, s in done.items()], key=lambda g: g["out"])
        path.write_text(json.dumps(amap, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

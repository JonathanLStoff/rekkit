#!/usr/bin/env python3
"""Make an internal test copy of a packaged .hmod that wears the original mod's textures and sounds.

python scripts/original_art.py <mod> <in.hmod> <out.hmod>
python scripts/original_art.py <mod> --check     list our textures that still look like an original one; exit 1 if there are any

The archives come from REKKIT_JARS, see qa/item_assets.py. The test copy holds other authors' artwork: it is for comparing our mod with the original, never for a registry or a mod's own repo.
"""
import io
import json
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts" / "qa")]
import item_assets  # noqa: E402
import mod_license  # noqa: E402
import sounds  # noqa: E402

LIMIT = .9
FACES = {"all": "north", "side": "west", "end": "up", "top": "up", "bottom": "down", "front": "north", "cross": "north"}


def block_sprites(mod):
    """Block texture -> (block, sprite) for each face whose contract names an original picture."""
    models, found = ROOT / "mods" / mod / "content" / "assets" / mod / "models" / "block", {}
    for folder in sorted((ROOT / "planning" / "mods").glob(mod + ".contract*")):
        for path in sorted(folder.glob("*.json")):
            data = json.loads(path.read_text(encoding="utf-8"))
            for key, end in (("faces", ""), ("active_faces", "_active")):
                model = models / f"{path.stem}{end}.json"
                faces = data.get(key) if isinstance(data, dict) else None
                if not isinstance(faces, dict) or not model.is_file():
                    continue
                for slot, texture in json.loads(model.read_text(encoding="utf-8")).get("textures", {}).items():
                    sprite = faces.get(FACES.get(slot, slot)) or faces.get("all")
                    if isinstance(sprite, str) and ".png" in sprite and str(texture).startswith(f"{mod}:block/"):
                        found.setdefault(texture.split("/", 1)[1], (path.stem, sprite))
    return found


def original_textures(mod):
    """Path inside the .hmod -> original picture."""
    base = f"assets/{mod}/textures/"
    # A sheet drawn with a model of our own shape: the original picture would not fit its boxes.
    meta = ROOT / "planning" / "mod-meta" / mod / "asset-map.json"
    own = set(re.findall(r'"out": "content/([^"]+)",\s*"origin": "generated",\s*"method": "drawn by art/shapes\.py',
                         meta.read_text(encoding="utf-8"))) if meta.is_file() else set()
    found = {f"{base}{kind}/{name}.png": art for kind, wanted in (("item", None), ("block", block_sprites(mod)))
             for name, (_, art) in item_assets.originals(mod, wanted).items()}
    return {path: art for path, art in found.items() if path not in own}


def near_copies(mod):
    """Our textures whose light and dark pattern matches a picture (or a tile of a sheet) in the original's archives."""
    import numpy as np
    from PIL import Image

    def same_inside(a, b):
        """Whether two pictures also match where both are solid: a shared cut-out shape alone is the model's, not the art's."""
        a, b = (np.asarray(i, float) for i in (a, b))
        both = (a[..., 3] > 127) & (b[..., 3] > 127)
        if both.sum() < 9:
            return False
        if both.all():
            return True
        a, b = a[both][:, :3], b[both][:, :3]
        x, y = a.mean(1), b.mean(1)
        alike = np.corrcoef(x, y)[0, 1] if x.std() > 1 and y.std() > 1 else 0
        return alike > .6 or (np.abs(a - b).max(1) < 12).mean() > .25

    def pattern(image):
        flat = Image.new("RGBA", image.size, "#808080")
        flat.alpha_composite(image)
        grey = np.asarray(flat.convert("L"), float).ravel()
        return None if grey.std() < 1 else (grey - grey.mean()) / (grey.std() * grey.size**.5)

    by_size, sheets = {}, []
    for archive in dict.fromkeys(item_assets.archives(mod)[0]):
        with zipfile.ZipFile(archive) as z:
            for name in z.namelist():
                if name.lower().endswith(".png"):
                    image = Image.open(io.BytesIO(z.read(name))).convert("RGBA")
                    sheets.append(image)
                    if max(image.size) <= 256 and (seen := pattern(image)) is not None:
                        by_size.setdefault(image.size, []).append((seen, image))
    if not sheets:
        sys.exit(f"{mod}: no original archive found under {item_assets.JARS / 'assets'}, so its textures cannot be checked")
    for sheet in sheets:
        if sheet.width % 256 == 0 and sheet.height % 256 == 0:
            side = sheet.width // 16
            for y in range(0, sheet.height, side):
                for x in range(0, sheet.width, side):
                    cell = sheet.crop((x, y, x + side, y + side))
                    if (seen := pattern(cell)) is not None:
                        by_size.setdefault(cell.size, []).append((seen, cell))
    by_size = {size: (np.array([r[0] for r in rows]), [r[1] for r in rows]) for size, rows in by_size.items()}
    textures, near = ROOT / "mods" / mod / "content" / "assets" / mod / "textures", []
    for path in sorted(textures.rglob("*.png")):
        image = Image.open(path).convert("RGBA")
        ours = pattern(image)
        if ours is None:
            continue
        rows, pictures = by_size.get(image.size, (np.zeros((0, ours.size)), []))
        alike = [pictures[i] for i in np.flatnonzero(rows @ ours > LIMIT)]
        if any(same_inside(image, other) for other in alike):
            near.append(path.relative_to(textures).as_posix())
    return near


def main():
    if sys.argv[2:] == ["--check"]:
        if mod_license.keeps_art(sys.argv[1]):
            return print(f"{sys.argv[1]}: the original is MIT or Horizon accepted the mod, so its textures stay")
        near = near_copies(sys.argv[1])
        print("\n".join(near) or "none")
        sys.exit(bool(near))
    mod, source, target = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    swaps, done, ours = original_textures(mod), 0, 0
    heard = {out.removeprefix("content/"): data for out, data in sounds.originals(mod, sounds.entries(mod, "derived")).items()}
    with zipfile.ZipFile(source) as old, zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as new:
        names = set(old.namelist())
        for info in old.infolist():
            data = old.read(info)
            ours += info.filename.startswith(f"assets/{mod}/textures/") and info.filename.endswith(".png")
            if info.filename in swaps and info.filename + ".mcmeta" not in names:
                out = io.BytesIO()
                swaps[info.filename].save(out, "PNG")
                data, done = out.getvalue(), done + 1
            new.writestr(info, heard.get(info.filename, data))
    print(f"{target.name}: {done} of {ours} textures and {len(heard)} sounds are the original ones")
    if not done and not heard:
        target.unlink()
        sys.exit(f"{mod}: no original picture or sound found under {item_assets.JARS / 'assets'}")


if __name__ == "__main__":
    main()

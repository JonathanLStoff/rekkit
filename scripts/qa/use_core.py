#!/usr/bin/env python3
"""use_core.py MOD [--keep-old]: give a mod's own ores, ingots and the like up for those of mods/rekkit_materials (Rekkit Core).

Every item `crack_checks.unshared` names is replaced by the core's in the mod's recipes, drops, code and contracts; its tags, tab
entries, ore veins and the recipes the core has too go, and the manifest then needs the core.
  (plain)     the item itself is deleted: for a mod no player has yet.
  --keep-old  the item stays, hidden, with a recipe that turns it into the core's: for a mod that was released. Horizon has no way
              to rename an item in a world, so deleting it would take it from players.
Prints what is left to do by hand: code that puts the name together, and pictures of the deleted blocks that other models use."""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import crack_checks as cracks  # noqa: E402

CORE = cracks.CORE


def write(path: Path, text: str) -> None:
    """Keeps the line ends the file had."""
    crlf = path.is_file() and b"\r\n" in path.read_bytes()
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\r\n" if crlf else "\n")


def load(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def save(path: Path, data) -> None:
    """Written with the indent the file had, so the change shows only what moved."""
    had = re.search(r"\n( +)\S", path.read_text(encoding="utf-8")) if path.is_file() else None
    write(path, json.dumps(data, indent=len(had[1]) if had else 2, ensure_ascii=False) + "\n")


def without(data, gone: set):
    """The JSON without the list entries that name one of `gone`."""
    def named(v) -> bool:
        return (v if isinstance(v, str) else v.get("id") if isinstance(v, dict) else None) in gone
    if isinstance(data, list):
        return [without(v, gone) for v in data if not named(v)]
    return {k: without(v, gone) for k, v in data.items()} if isinstance(data, dict) else data


def makes(recipe: dict) -> tuple:
    """What goes in and what comes out, however it is laid out."""
    key = recipe.get("key") or {}
    put = [json.dumps(key[c]) for row in recipe.get("pattern") or [] for c in row if c in key]
    put += [json.dumps(v) for v in recipe.get("ingredients") or []] + ([json.dumps(recipe["ingredient"])] if "ingredient" in recipe else [])
    names = {i: t.removeprefix("c:") for t, items in cracks._tags(CORE).items() if t.removeprefix("c:") not in cracks.GROUPS for i in items}
    put = [names.get(p.strip('"'), p.strip('"').removeprefix("#c:")) for p in put]
    return recipe.get("type", "").split(":")[-1].replace("crafting_shapeless", "crafting").replace("crafting_shaped", "crafting"), tuple(sorted(put)), json.dumps(recipe.get("result"))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("mod")
    ap.add_argument("--keep-old", action="store_true")
    a = ap.parse_args()
    mod, base = a.mod, ROOT / "mods" / a.mod
    data, assets, plan = base / "content/data", base / "content/assets" / mod, ROOT / "planning/mods"
    moved = {name: why.split()[1] for name, _, _, why in cracks.unshared(mod) if why.startswith("use ")}
    if not moved:
        print(f"{mod}: nothing of its own that the core has")
        return 0
    blocks = {n for n in moved if (data / mod / f"horizon/block/{n}.json").is_file()}
    old = {f"{mod}:{n}" for n in moved}
    swap = re.compile(rf'(?<![a-z0-9_]){mod}:({"|".join(sorted(moved, key=len, reverse=True))})(?![a-z0-9_/])')

    def swapped(text: str) -> str:
        return swap.sub(lambda m: moved[m[1]], text)

    # ore veins of the moved ores, and what starts them
    veins = set()
    for p in [*(data / mod / "worldgen/feature").glob("*.json"), *(data / mod / "worldgen/placed_feature").glob("*.json")]:
        text = p.read_text(encoding="utf-8")
        feature = load(p).get("feature")
        if (load(p).get("type") == "minecraft:ore" and swap.search(text)) or feature in veins:
            veins.add(f"{mod}:{p.stem}")
            p.unlink()
    for p in (data / mod / "neoforge/biome_modifier").glob("*.json"):
        d = load(p)
        names = d.get("features", [])
        names = [names] if isinstance(names, str) else names
        if veins & set(names):
            left = [n for n in names if n not in veins]
            save(p, {**d, "features": left}) if left else p.unlink()

    for p in [*data.glob("*/tags/**/*.json"), *(data / mod / "horizon/creative_tab").glob("*.json")]:
        if swap.search(p.read_text(encoding="utf-8")):
            in_tab, mined = "creative_tab" in p.parts, a.keep_old and "block" in p.parts and "c" not in p.parts
            if mined:
                continue
            lines = p.read_text(encoding="utf-8").splitlines(keepends=True)
            kept = "".join(x for x in lines if x.strip().rstrip(",").strip('"') not in old)
            d = without(load(p), old)
            try:
                same = json.loads(kept) == d
            except ValueError:
                same = False
            if not (in_tab or d.get("values")):
                p.unlink()
            elif same:
                write(p, kept)
            else:
                save(p, d)

    theirs = {makes(load(p)) for p in (ROOT / "mods" / CORE / "content/data" / CORE / "recipe").glob("*.json")}
    twins = 0
    for p in [*(data / mod).glob("recipe/**/*.json"), *(data / mod).glob("loot_table/**/*.json"), *(data / mod).glob("advancement/**/*.json")]:
        if a.keep_old and "loot_table" in p.parts and p.stem in moved:
            continue  # the old block still drops itself
        text = p.read_text(encoding="utf-8")
        new = swapped(text)
        if "recipe" in p.parts and (makes(json.loads(new)) in theirs or any(json.dumps(json.loads(new).get("ingredient")) == f'"{moved[n]}"' == json.dumps((json.loads(new).get("result") or {}).get("id")) for n in moved if moved[n] in new)):
            p.unlink()
            twins += 1
        elif new != text:
            write(p, new)

    touched = []
    for p in [*(base / "src").rglob("*"), *(base / "hooks/src").rglob("*"), *(plan / f"{mod}.contract").glob("*.json")]:
        if p.suffix in (".rs", ".json") and not (a.keep_old and p.parent.suffix == ".contract" and p.stem in moved):
            text = p.read_text(encoding="utf-8")
            if (new := swapped(text)) != text:
                write(p, new)
                touched.append(p.relative_to(ROOT).as_posix())

    outline = plan / f"{mod}.features.json"
    spec = load(outline) if outline.is_file() else {"mod": mod, "blocks": [], "items": []}
    if a.keep_old:
        spec.setdefault("moved_to_core", {}).update(moved)
        for n, core in moved.items():
            save(data / mod / f"recipe/{n}_to_core.json", {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [f"{mod}:{n}"], "result": {"id": core, "count": 1}})
    else:
        for k in ("blocks", "items"):
            spec[k] = [e for e in spec.get(k, []) if (e.get("id") if isinstance(e, dict) else e) not in moved]
        for n in moved:
            for p in (data / mod / f"horizon/item/{n}.json", data / mod / f"horizon/block/{n}.json", data / mod / f"loot_table/blocks/{n}.json", assets / f"items/{n}.json",
                      assets / f"blockstates/{n}.json", plan / f"{mod}.contract/{n}.json", plan / f"{mod}.contract_b/{n}.json"):
                p.unlink(missing_ok=True)
        lang = assets / "lang/en_us.json"
        save(lang, {k: v for k, v in load(lang).items() if k not in {f"{t}.{mod}.{n}" for n in moved for t in ("item", "block")}})
        for p in (assets / "models").rglob("*.json"):  # the models and pictures nothing shows any more
            if p.stem in moved and not any(f'"{mod}:{p.parent.name}/{p.stem}"' in q.read_text(encoding="utf-8") for q in assets.rglob("*.json") if q.stem not in moved):
                p.unlink()
        rest = "".join(q.read_text(encoding="utf-8") for q in [*assets.rglob("*.json"), *base.glob("hooks/src/**/*.rs")])
        for p in [p for p in (assets / "textures").rglob("*.png") if p.stem in moved]:
            if f"{p.parent.name}/{p.stem}" not in rest:
                p.unlink()
                if (amap := base / "asset-map.json").is_file():
                    save(amap, {k: [e for e in v if not (isinstance(e, dict) and e.get("out") == p.relative_to(base).as_posix())] if isinstance(v, list) else v for k, v in load(amap).items()})
            else:
                print(f"kept, other models show it: {p.relative_to(base).as_posix()}")
    save(outline, spec)

    manifest = base / "content/horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if not re.search(rf"(?m)^{CORE}\s*=", text):
        line = f'{CORE} = {{ version = ">=0.1.0", reason = "The ores, ingots and dusts the Rekkit mods share" }}\n'
        text = text.replace("[dependencies]\n", f"[dependencies]\n{line}", 1) if "[dependencies]" in text else f"{text.rstrip()}\n\n[dependencies]\n{line}"
        write(manifest, text)

    print(f"{mod}: {len(moved)} now the core's ({len(blocks)} blocks), {'old ones kept and hidden' if a.keep_old else 'old ones deleted'}; {len(veins)} vein files and {twins} recipes the core has too are gone; "
          f"{len(touched)} code and contract files changed")
    bare = re.compile(rf'"({"|".join(moved)})"')
    for p in [*(base / "src").rglob("*.rs"), *(base / "hooks/src").rglob("*.rs")]:
        for i, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
            if bare.search(line):
                print(f"by hand: {p.relative_to(ROOT).as_posix()}:{i}: {line.strip()[:120]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

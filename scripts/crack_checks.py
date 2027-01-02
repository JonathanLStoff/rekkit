#!/usr/bin/env python3
"""crack_checks.py [MOD ...]   the ways a fault passes every other check (planning/test-plan.md, "How faults slip through").

Each one reached a player, or was found in a mod that had passed: a look proven only by the data behind it, a text key
with no words, a sound the game does not have, an id that names nothing, a block that forgets its contents when the
world is saved, an item no survival player can get. contract_check.py calls `problems`; run alone it counts them."""
from __future__ import annotations

import fnmatch
import json
import re
import sys
from collections import Counter
from functools import lru_cache
from pathlib import Path

import needed_mods

ROOT = Path(__file__).resolve().parents[1]
LOOKS = re.compile(r"\b(needles?|glows?|glowing|animat\w+|spins?|turns? (?:red|green)|colou?r of|shows? (?:the|its|a)|bar (?:shows|fills)|"
                   r"overlay|particles?|beam|looks? like|renders?|hud)\b", re.I)
SEEING = ("expect_photo", "expect_tooltip")
GAME = {"minecraft", "neoforge", "forge", "c", "horizon"}
GAME_TAGS = {line for line in (ROOT / "scripts/qa/game_tags.txt").read_text(encoding="utf-8").split("\n") if line.startswith("c:")}


def _json(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def _states(look: dict) -> set[str]:
    """The states a blockstate file picks its model by."""
    names = {part.split("=")[0] for key in look.get("variants", {}) for part in key.split(",") if "=" in part}
    todo = [part["when"] for part in look.get("multipart", []) if "when" in part]
    while todo:
        for key, value in todo.pop().items():
            if key in ("OR", "AND"):
                todo += value
            else:
                names.add(key)
    return names


@lru_cache(maxsize=1)
def _vanilla() -> dict:
    import contract_check
    reg = contract_check.vanilla_registry()
    assets = Path(reg["root"]) / "assets" / "minecraft" if reg else ROOT / "none"
    looks = {p.stem: _states(_json(p)) for p in (assets / "blockstates").glob("*.json")}
    blocks = _json(Path(reg["root"]) / "command-registries.json").get("blocks", {}) if reg else {}
    for name in looks:  # a look does not use every state its block has (a door's "powered")
        looks[name] |= {state for state, _ in blocks.get(f"minecraft:{name}", [])}
    return {"states": looks, "sounds": set(_json(assets / "sounds.json")), "lang": set(_json(assets / "lang" / "en_us.json"))}


def _ids(base: Path, kinds: tuple) -> set[str]:
    return {f"{p.parents[2].name}:{p.stem}" for k in kinds for p in base.glob(f"data/*/horizon/{k}/*.json")}


def _fluid_ids(base: Path) -> set[str]:
    """What a fluid file registers by itself: the liquid, its flowing form, its block and its bucket."""
    out = set()
    for p in base.glob("data/*/horizon/fluid/*.json"):
        ns, bucket = p.parents[2].name, _json(p).get("bucket_item")
        out |= {f"{ns}:{n}" for n in (p.stem, f"flowing_{p.stem}", f"{p.stem}_bucket", f"bucket_{p.stem}", f"bucket_of_{p.stem}")} | {bucket or ""}
    return out


def _sources(mod_id: str) -> list[tuple[Path, str]]:
    base = ROOT / "mods" / mod_id
    return [(p, p.read_text(encoding="utf-8")) for part in ("hooks/src", "src") for p in sorted((base / part).rglob("*.rs"))]


def looks(mod_id: str, scenarios: list[dict]) -> list[tuple]:
    """A claim about what the player sees that every scenario of it proves by data alone (the tracker's needle was in the
    item's data and never on the screen)."""
    claims: dict[str, tuple[str, bool]] = {}
    for sc in scenarios:
        seen = any(k in st for st in sc.get("steps", []) for k in SEEING)
        for text in sc.get("covers") or []:
            if isinstance(text, str) and LOOKS.search(text):
                name, was = claims.get(text, (str((sc.get("for") or [mod_id])[0]), False))
                claims[text] = (name, was or seen)
    return [(name, "unseen look", "test-smith", f'"{text[:110]}" is something the player sees, and no scenario looks at the '
             "screen for it (expect_photo or expect_tooltip)") for text, (name, seen) in sorted(claims.items()) if not seen]


def words(mod_id: str, sources: list) -> list[tuple]:
    """Text keys the code shows that no language file has: the player reads `gui.mod.thing`."""
    assets = ROOT / "mods" / mod_id / "content" / "assets"
    have = {k for p in assets.glob("*/lang/en_us.json") for k in _json(p)}
    vanilla = _vanilla()["lang"]
    found = {}
    for path, text in sources:
        for m in re.finditer(r'\bText::translate\(\s*"([^"{}]+)"', text):
            key = m[1]
            if vanilla and key not in have and key not in vanilla:
                found.setdefault(key, f"{path.relative_to(ROOT).as_posix()}:{text.count(chr(10), 0, m.start()) + 1}")
    return [(mod_id, "no words", "content-author", f'{at}: shows "{key}", which en_us.json lacks: the player reads the key')
            for key, at in sorted(found.items())]


def sounds(mod_id: str, sources: list) -> list[tuple]:
    """Sounds that never play: an event nobody has, or a file that is missing. The harness runs without audio."""
    found, have = [], set()
    for path in (ROOT / "mods" / mod_id / "content" / "assets").glob("*/sounds.json"):
        for name, event in _json(path).items():
            have.add(f"{path.parent.name}:{name}")
            for entry in event.get("sounds", []) if isinstance(event, dict) else []:
                kind = entry.get("type") if isinstance(entry, dict) else None
                ns, _, rel = (entry if isinstance(entry, str) else entry.get("name", "")).rpartition(":")
                if kind != "event" and (ns or "minecraft") != "minecraft" \
                        and not (path.parents[1] / ns / "sounds" / f"{rel}.ogg").is_file():
                    found.append((mod_id, "silent sound", "asset-smith", f"{path.parent.name}:{name} names {ns}:{rel}, and there is no such .ogg"))
    vanilla = _vanilla()["sounds"]
    for path, text in sources:
        for m in re.finditer(r'\bplay_\w*sound\w*\(|\bplay_sound\(|\bSoundEvent\w*\(|\.play\(', text):
            for ref in re.findall(r'"([a-z0-9_]+):([a-z0-9_./]+)"', text[m.end():m.end() + 160].split(";")[0]):
                event = ":".join(ref)
                if (ref[0] == "minecraft" and vanilla and ref[1] not in vanilla) or (ref[0] == mod_id and event not in have):
                    found.append((mod_id, "silent sound", "asset-smith", f"{path.relative_to(ROOT).as_posix()}:"
                                  f"{text.count(chr(10), 0, m.start()) + 1}: plays {event}, which does not exist"))
    return sorted(set(found))


def nothing(mod_id: str, sources: list) -> list[tuple]:
    """Recipes, drops and tabs that name an item the mod does not have: the game skips the whole recipe."""
    base = ROOT / "mods" / mod_id / "content"
    spaces = {p.name for p in (base / "data").glob("*") if (p / "horizon").is_dir()}
    have = _ids(base, ("block", "item")) | _fluid_ids(base)
    found = []

    def walk(value: object, key: str = ""):
        if isinstance(value, dict):
            for k, v in value.items():
                yield from walk(v, k)
        elif isinstance(value, list):
            for v in value:
                yield from walk(v, key)
        elif isinstance(value, str) and key in ("item", "id", "items", "ingredient", "ingredients", "result", "key", "name"):
            yield value
    for part in ("recipe", "loot_table", "horizon/creative_tab"):
        for path in sorted(base.glob(f"data/*/{part}/**/*.json")):
            for ident in sorted(set(walk(_json(path)))):
                if re.fullmatch(r"[a-z0-9_]+:[a-z0-9_/]+", ident) and ident.split(":")[0] in spaces and ident not in have:
                    found.append((path.stem, "names nothing", "content-author", f"{part}/{path.name} names {ident}, which is no item of the mod"))
    return found


def closed(mod_id: str, sources: list) -> list[tuple]:
    """Screens that never open: the code names a menu, and no horizon/menu file declares it (a right-click does nothing)."""
    have = _ids(ROOT / "mods" / mod_id / "content", ("menu",))
    found = {}
    for path, text in sources:
        const = dict(re.findall(r'const (\w+): &str =\s*"([a-z0-9_]+:[a-z0-9_/]+)"', text))
        for literal, name in re.findall(r'(?:\bmenu: Some\(|\bmenu_part\(\s*)(?:"([^"]+)"|(\w+)\b)', text):
            menu = literal or const.get(name)
            if menu and menu.split(":")[0] == mod_id and menu not in have:
                found.setdefault(menu, path.relative_to(ROOT).as_posix())
    return [(menu.split(":")[1], "never opens", "content-author", f"{at} gives it the screen {menu}, and no horizon/menu/{menu.split(':')[1]}.json "
             "declares it: a right-click opens nothing") for menu, at in sorted(found.items())]


def blank(mod_id: str, sources: list) -> list[tuple]:
    """Screens drawn from a picture nobody made: the code names <mod>:gui/<name> and no such texture exists (the screen stays plain grey)."""
    base = ROOT / "mods" / mod_id / "content/assets" / mod_id / "textures"
    found = {}
    for path, text in sources:
        for name in re.findall(rf'"{mod_id}:(gui/[a-z0-9_/]+)"', text):
            if not (base / f"{name}.png").is_file():
                found.setdefault(name, path.relative_to(ROOT).as_posix())
    return [(name.split("/")[-1], "no picture", "asset-smith", f"{at} draws {mod_id}:{name}, and no textures/{name}.png exists")
            for name, at in sorted(found.items())]


def hollow(mod_id: str, scenarios: list[dict]) -> list[tuple]:
    """Scenarios that pass before the mod does anything: all they check is words their own setblock wrote (reloading is a real check of those)."""
    found = {}
    for s in scenarios:
        steps = s.get("steps", [])
        if s.get("rows") or s.get("then") or re.search(r"nothing|keeps|kept|refuse|stays|not ", s["name"]) \
                or any("reload" in key for st in steps for key in st):
            continue
        placed, empty, real = {}, None, False
        for st in steps:
            ctl, data = st.get("ctl") or [], st.get("expect_data")
            if len(ctl) > 1 and str(ctl[1]).startswith("setblock ") and "{z}" in str(ctl[1]):
                placed[tuple(st.get("at") or ())] = str(ctl[1]).split("{z}", 1)[1]
            elif isinstance(data, list) and len(data) > 3 and re.search(str(data[3]), placed.get(tuple(data[:3]), "")):
                empty = data[3]
            elif any(key.startswith("expect") for key in st):
                real = True
        if empty and not real:
            found[s["name"]] = (s["name"].removeprefix(f"{mod_id}:").split(":")[0], "already true", "test-smith",
                                f"'{s['name'][:90]}' only looks for {empty!r}, which its own setblock wrote: it passes with the machine broken")
    return list(found.values())


def unpressed(mod_id: str, sources: list, scenarios: list[dict]) -> list[tuple]:
    """Buttons nobody pressed: the mod handles clicks on its screens itself, and no scenario clicks one (`click_at`)."""
    at = next((p.relative_to(ROOT).as_posix() for p, text in sources
               if re.search(r"fn (screen_click|screen_mouse_button_pressed_pre)\b", text)), None)
    if at is None or any("click_at" in st for s in scenarios for part in (s, s.get("rows") or {}) for st in part.get("steps", [])):
        return []
    return [("*", "never pressed", "test-smith", f"{at} answers clicks on the mod's own buttons, and no scenario presses one with click_at")]


def stateless(mod_id: str) -> list[tuple]:
    """Looks a block can never have: its blockstate file picks by a state neither the block nor its template has."""
    vanilla = _vanilla().get("states")
    if not vanilla:
        return []
    out = []
    for p in sorted((ROOT / "mods" / mod_id / "content").glob("data/*/horizon/block/*.json")):
        block, look = _json(p), p.parents[4] / "assets" / p.parents[2].name / "blockstates" / p.name
        template = str(block.get("template", "")).split(":")[-1]
        if template not in vanilla or not look.is_file():
            continue
        extra = {"level"} if template in ("water", "lava") else set()
        missing = _states(_json(look)) - vanilla[template] - set(block.get("state_properties") or {}) - extra
        if missing:
            out.append((p.stem, "no such state", "content-author", f"its look is picked by {', '.join(sorted(missing))}, which the block does not have, so it "
                        "never turns, opens or lights: declare it in state_properties and set it when the block is placed"))
    return out


def dropless(mod_id: str) -> list[tuple]:
    """Drop files the game skips whole: a number range without its "type"."""
    def bare(node) -> bool:
        if isinstance(node, list):
            return any(map(bare, node))
        return isinstance(node, dict) and (any(isinstance(node.get(k), dict) and "min" in node[k] and "type" not in node[k] for k in ("rolls", "count"))
                                           or any(map(bare, node.values())))
    return [(p.stem, "no drops", "content-author", f'{p.relative_to(ROOT).as_posix()} gives a range without "type": "minecraft:uniform"; the game skips the '
             "whole file, so it drops nothing")
            for p in sorted((ROOT / "mods" / mod_id / "content").glob("data/*/loot_table/**/*.json")) if bare(_json(p))]


def growless(mod_id: str) -> list[tuple]:
    """Ore veins and plants that never generate: a placed feature of the mod, or a biome modifier, naming one of its own that is not there."""
    data = ROOT / "mods" / mod_id / "content/data" / mod_id
    found = []
    for folder, key, where in (("worldgen/placed_feature", "feature", "worldgen/feature"), ("neoforge/biome_modifier", "features", "worldgen/placed_feature")):
        for p in sorted((data / folder).glob("**/*.json")):
            named = _json(p).get(key)
            for n in named if isinstance(named, list) else [named]:
                if isinstance(n, str) and n.startswith(f"{mod_id}:") and not any((data / w / f"{n.split(':')[1]}.json").is_file() for w in (where, where.replace("worldgen/", "worldgen/configured_"))):
                    found.append((p.stem, "never generates", "content-author", f"{p.relative_to(ROOT).as_posix()} names {n}, and {where} has no such file: the game skips it"))
    return found


def bare_ore(mod_id: str) -> list[tuple]:
    """Ores a player looks through: a full cube whose picture is only the specks, with no stone under it."""
    from PIL import Image
    assets = ROOT / "mods" / mod_id / "content/assets" / mod_id
    ores = {i.split(":")[1] for tag, items in _tags(mod_id).items() if tag.startswith("c:ores") for i in items if isinstance(i, str) and i.startswith(f"{mod_id}:")}
    found = []
    for name in sorted(ores):
        model = _json(assets / f"models/block/{name}.json")
        pictures = {v for v in model.get("textures", {}).values() if isinstance(v, str)}
        if not pictures or any(not v.startswith(f"{mod_id}:") for v in pictures):
            continue  # stone or the like is under it
        files = [assets / f"textures/{v.split(':')[1]}.png" for v in pictures]
        if all(f.is_file() and Image.open(f).convert("RGBA").getchannel("A").getextrema()[0] < 255 for f in files):
            found.append((name, "see-through", "asset-smith", f'the picture of {name} has clear parts and its model puts nothing under them: give the model a cube of minecraft:block/stone first '
                          "(mods/rekkit_materials sulfur_ore.json)"))
    return found


def forgets(mod_id: str, blocks: dict, scenarios: list[dict]) -> list[tuple]:
    """Blocks that hold something (a screen, energy, a tank) and no scenario saves, drops and loads again with it inside."""
    kept = {str(b).split(":")[-1] for sc in scenarios if any("reload_chunk" in st for st in sc.get("steps", [])) for b in sc.get("for") or []}
    return [(name, "never reloaded", "test-smith", "it holds items, energy or a liquid, and no scenario reloads the chunk with it inside "
             "(reload_chunk, level 5): what it loses when the world is saved is not known")
            for name, entry in sorted(blocks.items()) if (entry.get("gui") or entry.get("energy")) and name not in kept]


def ungettable(mod_id: str, sources: list, contract_items: dict) -> list[tuple]:
    """Items only the creative tab gives. One the original hides or gives in creative only says so: "creative_only": why."""
    base = ROOT / "mods" / mod_id / "content"
    ids = _ids(base, ("block", "item"))
    text = "".join(t for _, t in sources)
    text += "".join(p.read_text(encoding="utf-8") for p in
                    [*(ROOT / "mods" / mod_id / "src").rglob("*.json"), *(ROOT / "mods" / mod_id / "hooks" / "src").rglob("*.json"),
                     *(ROOT / "crates").glob("*/src/**/*.json")])
    for p in base.glob("data/**/*.json"):
        rel = p.relative_to(base).as_posix()
        if "/horizon/" in rel or "/tags/" in rel or ("/loot_table/" in rel and f"{mod_id}:{p.stem}" in ids):
            body = p.read_text(encoding="utf-8") if "/loot_table/" in rel else ""
            text += re.sub(rf'"{mod_id}:{re.escape(p.stem)}"', "", body)
        elif "/recipe/" in rel:
            recipe = _json(p)
            text += json.dumps([recipe.get(k) for k in ("result", "results", "output", "outputs", "byproduct", "secondary")])
        else:
            text += p.read_text(encoding="utf-8")
    named = set(re.findall(r'"(?:[a-z0-9_]+:)?([a-z0-9_]+)', text))
    # Names the code puts together (`format!("{wood}_log")`) count when the fixed part says something.
    shapes = [re.compile(re.sub(r"\{[^}]*\}", "[a-z0-9_]+", t)) for t in set(re.findall(r'"(?:[a-z0-9_]+:|\{[^}]*\}:)?([a-z0-9_]*\{[^}]*\}[a-z0-9_{}]*)"', text))
              if len(re.sub(r"\{[^}]*\}", "", t)) > 3]
    return [(name, "no way to get it", "content-author", "no recipe, drop, world generation or code gives it in survival; when the original "
             'does not either, its contract says "creative_only": why')
            for name in sorted(i.split(":")[1] for i in ids) if name not in named and not name.endswith("_spawn_egg")
            and not any(s.fullmatch(name) for s in shapes) and not contract_items.get(name, {}).get("creative_only")]


@lru_cache(maxsize=None)
def _tags(mod_id: str) -> dict[str, list]:
    """The item tags a mod of ours adds to: the tag's id and its entries."""
    out: dict[str, list] = {}
    for p in (ROOT / "mods" / mod_id / "content/data").glob("*/tags/item/**/*.json"):
        rel = p.relative_to(ROOT / "mods" / mod_id / "content/data").with_suffix("").as_posix().split("/")
        out.setdefault(f"{rel[0]}:{'/'.join(rel[3:])}", []).extend(_json(p).get("values", []))
    return out


def filled(tag: str, mods: tuple, seen: frozenset = frozenset()) -> bool:
    """Whether an item tag holds anything in a game with these mods only. One of somebody else's mods counts as filling
    every c: tag: its files are not here."""
    if tag in seen:
        return False
    if tag.startswith("minecraft:") or tag in GAME_TAGS or any(not (ROOT / "mods" / m / "content").is_dir() for m in mods):
        return True
    for entry in (e for m in mods for e in _tags(m).get(tag, [])):
        ident = entry if isinstance(entry, str) else entry.get("id", "")
        if filled(ident[1:], mods, seen | {tag}) if ident.startswith("#") else ident.split(":")[0] in ("minecraft", *mods):
            return True
    return False


def obtainable(part: object, mods: tuple, every: bool = True) -> bool:
    """Whether a recipe's ingredients exist: all of a grid's or a list's, any one of an ingredient's alternatives."""
    if isinstance(part, dict):
        tag = part.get("tag")
        return (not isinstance(tag, str) or filled(tag, mods)) and all(
            obtainable(v, mods, k in ("ingredients", "inputs")) for k, v in part.items() if k != "tag")
    if isinstance(part, list):
        return not part or (all if every else any)(obtainable(v, mods, False) for v in part)
    return not (isinstance(part, str) and part.startswith("#")) or filled(part[1:], mods)


def usable_alone(recipe: dict, mod: str, beside: tuple = ()) -> bool:
    """Whether a recipe loads, and can be made, with no mod but this one (and the ones in `beside`)."""
    mods = (mod, *beside)

    def holds(c: dict) -> bool:
        kind = str(c.get("type", "")).split(":")[-1]
        if kind == "mod_loaded":
            return c.get("modid") in (*mods, "minecraft")
        if kind == "tag_empty":
            return not filled(str(c.get("tag", "")), mods)
        if kind == "not":
            return not holds(c.get("value") or {})
        if kind in ("and", "or"):
            return (all if kind == "and" else any)(holds(v) for v in c.get("values") or c.get("children") or [])
        return True
    if not all(holds(c) for c in recipe.get("neoforge:conditions") or []):
        return False
    parts = {k: v for k, v in recipe.items() if k not in ("type", "result", "results", "neoforge:conditions", "pattern", "group", "category")}
    return obtainable(parts, mods) and all(
        space in ("minecraft", "c", "neoforge", *mods) for space in re.findall(r'"#?([a-z0-9_.-]+):[a-z0-9_./-]+"', json.dumps(parts)))


def textures(model: str, mod: str) -> set[str]:
    """Every texture a model of the mod shows, its parents' too; the particle is not seen on the block."""
    found: dict[str, str] = {}
    while model.startswith(f"{mod}:"):
        path = ROOT / "mods" / mod / "content/assets" / mod / "models" / f"{model.split(':')[1]}.json"
        if not path.is_file():
            break
        data = json.loads(path.read_text(encoding="utf-8"))
        for key, value in (data.get("textures") or {}).items():
            found.setdefault(key, value if isinstance(value, str) else value.get("sprite", ""))
        model = data.get("parent", "")
    return {v for k, v in found.items() if k != "particle" and not v.startswith("#")}


# Words in a mob's name that do not mean the vanilla mob: it is newer than the mods, or not a mob.
OTHER_MEANING = {"minecraft:item", "minecraft:giant", "minecraft:guardian", "minecraft:warden"}


def meant(mod_id: str, name: str, key: str) -> str | None:
    """Why the block's, item's or mob's contract file says this is no fault."""
    return _json(ROOT / "planning" / "mods" / f"{mod_id}.contract" / f"{name}.json").get(key)


def unopened(scenarios: list[dict]) -> list[tuple]:
    """Scenarios named for a screen that opens, which only read what is inside the block: that is there with the screen shut."""
    out = []
    for s in scenarios:
        checks = {key for st in s.get("steps", []) for key in st if key.startswith("expect")} | {"ctl" for st in s.get("steps", []) if "ctl" in st}
        if (any("interact" in st for st in s.get("steps", [])) and checks and checks <= {"expect_container", "expect_data"}
                and re.search(r"opens (?:on|when|like|its|a|the)\b", s["name"]) and not re.search(r"\b(?:no|not|nothing|portal|lid|door)\b", s["name"])):
            out.append((str((s.get("for") or ["*"])[0]), "never seen open", "test-smith", f"'{s['name'][:90]}' never looks whether a screen is open: "
                        'add {"ctl": ["state"], "expect": "\\"screen\\": \\"container\\""} after the click'))
    return out


def needs_mods(mod_id: str) -> tuple:
    """The mods an add-on is nothing without, as its outline ("needs_mods": [...]) or its manifest ([dependencies]) says."""
    return (*(_json(ROOT / "planning" / "mods" / f"{mod_id}.features.json").get("needs_mods") or ()), *needed_mods.needed(mod_id))


def not_alone(mod_id: str, sources: list) -> list[tuple]:
    """What breaks when a player installs only this mod: code that asks for another mod's item without looking whether that
    mod is there (the game does not start), and items nothing makes without another mod."""
    beside = needs_mods(mod_id)
    others = {p.name for p in (ROOT / "mods").iterdir() if p.is_dir()} - {mod_id, *beside}
    hooks = [(p, t.split("#[cfg(test)]")[0]) for p, t in sources if "hooks/src" in p.as_posix() and not p.stem.endswith("tests")]
    found = []
    if not any(".mods()" in t for _, t in hooks):
        for path, text in hooks:
            for body in re.split(r"(?m)^\s*(?:pub(?:\([a-z]+\))? )?fn ", text)[1:]:
                named = sorted({m for m in re.findall(r'"([a-z0-9_]+):', body) if m in others})
                if named and re.search(r"\br\.(?:item|block)_key\((?!\s*(?:&format!\(\s*)?\")", body):
                    found.append(("*", "needs another mod", "hook-engineer", f"{path.relative_to(ROOT).as_posix()}: fn {body.split('(')[0]} registers ids of "
                                  f"{', '.join(named)} and never asks ctx.mods() whether it is there: alone, the game does not start"))
    made: dict[str, bool] = {}
    for p in (ROOT / "mods" / mod_id / "content/data").glob("*/recipe/**/*.json"):
        recipe = _json(p)
        result = recipe.get("result")
        item = (result.get("id") or result.get("item")) if isinstance(result, dict) else result
        if isinstance(item, str) and item.startswith(f"{mod_id}:"):
            made[item] = made.get(item, False) or usable_alone(recipe, mod_id, beside)
    return found + [(i.split(":")[1], "needs another mod", "content-author", "every recipe of it needs another mod's items, or a c: tag nothing fills: give it one that works alone, "
                     'or say "needs_mod": why in its contract ("needs_mods": [ids] in the outline for an add-on)') for i, ok in sorted(made.items()) if not ok and not meant(mod_id, i.split(":")[1], "needs_mod")]


CORE = "rekkit_materials"
SHARED = ("ores", "ingots", "nuggets", "dusts", "gears", "plates", "gems", "raw_materials", "storage_blocks", "rubber", "silicon", "fuels/coke")
GROUPS = SHARED[:9]  # a tag of every ingot there is names none


def _spelling(name: str) -> frozenset:
    """ore_tin and tin_ore are one material."""
    return frozenset(name.split("_"))


def unshared(mod_id: str) -> list[tuple]:
    """Ores, ingots and the like that the mod has of its own, where another mod could want them: they belong to rekkit_materials, which
    every mod uses, so a pack has one tin ingot. A material no other mod would ever use stays: "only_here": {"<c: tag or item>": why} in
    the outline (`*` allowed). An old item kept only so that worlds do not lose it: "moved_to_core": {"<item>": "<core item>"}."""
    if mod_id == CORE:
        return []
    outline = _json(ROOT / "planning" / "mods" / f"{mod_id}.features.json")
    alone, moved = outline.get("only_here") or {}, outline.get("moved_to_core") or {}
    core = {_spelling(i.split(":")[1]): i for i in _ids(ROOT / "mods" / CORE / "content", ("block", "item"))}
    where = {f"{mod_id}:{i}": "" for i in (n.split(":")[1] for n in _ids(ROOT / "mods" / mod_id / "content", ("block", "item"))) if _spelling(i) in core}
    for tag, items in sorted(_tags(mod_id).items()):  # `c:ingots` comes before `c:ingots/tin`, which says more
        if tag.removeprefix("c:").split("/")[0] in SHARED or tag.removeprefix("c:") in SHARED:
            where |= {i: tag for i in items if isinstance(i, str) and i.startswith(f"{mod_id}:")}
    found = []
    for item, tag in sorted(where.items()):
        name = item.split(":")[1]
        if any(fnmatch.fnmatch(x, pattern) for pattern in alone for x in (name, tag.removeprefix("c:"))) or (name in moved and not tag):
            continue
        there = core.get(_spelling(name)) or next((i for i in _tags(CORE).get(tag, []) if tag.removeprefix("c:") not in GROUPS), None)
        found.append((name, "belongs in the core", "content-author", f"use {there} instead (`python scripts/qa/use_core.py {mod_id}`)" if there else
                      f"another mod could want it ({tag}): move it to mods/{CORE}, or say why not in the outline (\"only_here\")"))
    return found


def plain(mod_id: str) -> list[tuple]:
    """Blocks, armour and mobs that look like a vanilla one. One that should says so in its contract: "vanilla_look": why."""
    content = ROOT / "mods" / mod_id / "content"
    out = []
    for p in sorted((content / "data").glob("*/horizon/block/*.json")):
        look = _json(content / "assets" / mod_id / "blockstates" / p.name)
        models = set(re.findall(r'"model": "([^"]+)"', json.dumps(look)))
        seen = set().union(*(textures(m, mod_id) for m in models)) if models else set()
        if any(m.startswith("minecraft:") for m in models) or (seen and all(t.startswith("minecraft:") or ":" not in t for t in seen)):
            out.append((p.stem, "looks vanilla", "asset-smith", "every texture it shows is vanilla's"))
    for p in sorted((content / "data").glob("*/horizon/item/*.json")):
        item = _json(p)
        if re.search(r"_(helmet|chestplate|leggings|boots)$", str(item.get("template"))) and "asset_id" not in json.dumps(item.get("components") or {}):
            out.append((p.stem, "looks vanilla", "asset-smith", f"worn, it is drawn as {item['template']}: its minecraft:equippable names no asset_id"))
    import contract_check
    mobs = contract_check.vanilla_registry().get("entity_types", set()) - OTHER_MEANING
    for p in sorted((content / "data").glob("*/horizon/entity_type/*.json")):
        words, template = p.stem.split("_"), _json(p).get("template")
        named = next((n for i in range(len(words)) if (n := "minecraft:" + "_".join(words[i:])) in mobs), None)
        if named and named != template and not (content / "assets" / mod_id / "textures/entity" / f"{p.stem}.png").is_file():
            out.append((p.stem, "looks vanilla", "content-author", f"it is built from {template}, and its name says {named}"))
    return [f for f in out if not meant(mod_id, f[0], "vanilla_look")]


def _pixels(texture: str) -> list[tuple]:
    """A block texture's visible pixels, ours or the game's; [] when it has no file."""
    from PIL import Image

    import contract_check
    space, _, name = texture.rpartition(":")
    reg = contract_check.vanilla_registry() if (space or "minecraft") == "minecraft" else None
    base = Path(reg["root"]) / "assets/minecraft" if reg else ROOT / "mods" / space / "content/assets" / space
    path = base / "textures" / f"{name}.png"
    if not path.is_file():
        return []
    with Image.open(path) as img:
        return [p[:3] for p in img.convert("RGBA").getdata() if p[3] > 16]


def _tinted(model: str, mod_id: str) -> set[str]:
    """The textures a block model draws on faces that wait for a colour (tintindex), its parents' faces included."""
    import contract_check
    reg = contract_check.vanilla_registry()
    names: dict[str, str] = {}
    elements = None
    for _ in range(12):
        space, _, rel = model.rpartition(":")
        space = space or "minecraft"
        base = ROOT / "mods" / space / "content/assets" / space if space != "minecraft" else Path(reg["root"]) / "assets/minecraft" if reg else None
        data = _json(base / "models" / f"{rel}.json") if base else {}
        for key, value in (data.get("textures") or {}).items():
            names.setdefault(key, value if isinstance(value, str) else value.get("sprite", ""))
        elements = elements if elements is not None else data.get("elements")
        model = data.get("parent", "")
        if not model:
            break
    out = set()
    for face in (f for e in elements or [] for f in e.get("faces", {}).values() if f.get("tintindex", -1) >= 0):
        value = str(face.get("texture", ""))
        for _ in range(8):
            value = names.get(value[1:], "") if value.startswith("#") else value
        out |= {value} - {""}
    return out


def grey(mod_id: str, sources: list) -> list[tuple]:
    """Blocks that stay grey: a grey picture that waits for a colour (leaves, grass), and no code of the mod colours it."""
    colouring = "\n".join(t for _, t in sources if re.search(r"tint", t, re.I))
    out = []
    for p in sorted((ROOT / "mods" / mod_id / "content/data").glob("*/horizon/block/*.json")):
        # Names the code puts together (`format!("{wood}_leaves")`) count by their first word.
        if re.search(rf"\b{re.escape(p.stem.split('_')[0])}", colouring):
            continue
        look = _json(ROOT / "mods" / mod_id / "content/assets" / p.parents[2].name / "blockstates" / p.name)
        for texture in sorted(set().union(*(_tinted(m, mod_id) for m in re.findall(r'"model": "([^"]+)"', json.dumps(look))), set())):
            dots = _pixels(texture)
            if dots and sum(max(d) - min(d) for d in dots) / len(dots) < 12:
                out.append((p.stem, "drawn grey", "hook-engineer", f"{texture} is grey and waits for a colour, and no code of the mod gives {p.stem} one: "
                            "register its tint (RegisterBlockTintSourcesEvent, and the item's \"tints\"), or draw it in colour"))
                break
    return out


def crossed(mod_id: str, blocks: dict) -> list[tuple]:
    """Slots with something drawn over their edge: an arrow, a bar or a frame that the screen's picture puts across a slot."""
    from PIL import Image

    out = []
    for name, entry in sorted(blocks.items()):
        gui = entry.get("gui")
        sheet = ROOT / "mods" / mod_id / "content/assets" / mod_id / "textures/gui" / f"{gui.get('sheet', name)}.png" if isinstance(gui, dict) else None
        if sheet is None or not sheet.is_file():
            continue
        with Image.open(sheet) as img:
            img = img.convert("RGBA")
        k = max(1, img.width // 256)
        for x, y in (s[:2] for s in gui.get("slots") or [] if isinstance(s, list)):
            def at(i: int, j: int) -> tuple:
                i, j = (x + i) * k, (y + j) * k
                return img.getpixel((i, j)) if 0 <= i < img.width and 0 <= j < img.height else (0, 0, 0, 0)
            inside = Counter(at(i, j) for i in range(16) for j in range(16)).most_common(1)[0][0]
            ring = Counter(at(*q) for i in range(16) for q in ((i, -1), (i, 16), (-1, i), (16, i)))
            frame = {c for c, n in ring.items() if n >= 16} | {inside}  # the slot's own border is a side long at least
            lines = [((i, 1), (i, 0), (i, -1), (i, -2)) for i in range(16)] + [((i, 14), (i, 15), (i, 16), (i, 17)) for i in range(16)] \
                + [((1, i), (0, i), (-1, i), (-2, i)) for i in range(16)] + [((14, i), (15, i), (16, i), (17, i)) for i in range(16)]
            if sum(len(c := {at(*q) for q in line}) == 1 and not c & frame for line in lines) >= 2:
                out.append((name, "art over a slot", "asset-smith", f"{sheet.name}: something is drawn across the edge of the slot at {x}, {y}"))
    return out


def misread(mod_id: str, blocks: dict, sources: list) -> list[tuple]:
    """Screens the contract denies and the mod has: one of the two read the original wrong."""
    named = set(re.findall(rf'"{mod_id}:([a-z0-9_/]+)"', " ".join(re.findall(r'(?:\bmenu: Some\(|\bmenu_part\(\s*)"[^"]+"|const \w*MENU\w*: &str =\s*"[^"]+"',
                                                                              "\n".join(t for _, t in sources)))))
    named |= {i.split(":")[1] for i in _ids(ROOT / "mods" / mod_id / "content", ("menu",))}
    return [(name, "screen denied", "test-smith", 'its contract says "gui": null and the mod gives it a screen: read the original\'s right-click again, '
             "and correct the one that is wrong (a screen that is not the block's: \"no_screen\": why)") for name, entry in sorted(blocks.items()) if "gui" in entry and entry["gui"] is None
            and name in named and not entry.get("no_screen")]


def unsure(blocks: dict, items: dict) -> list[tuple]:
    """Facts the writer could not read ("unsure": {"faces": "the class was not in the brief"}): a guess is no fact."""
    return [(name, "not read", "test-smith", f"{fact} is a guess ({why}): read it in the original, correct it, and take it out of \"unsure\"")
            for name, entry in sorted({**blocks, **items}.items()) for fact, why in sorted((entry.get("unsure") or {}).items())]


def unsourced(mod_id: str) -> list[tuple]:
    """"vanilla_look" without the line of the original that says so (grey rubber leaves were waved through by one)."""
    return [(p.stem, "no source", "test-smith", '"vanilla_look" must name where the original draws it so, as "why (Class.java:12)", a "Class meta 3" or its picture')
            for p in sorted((ROOT / "planning/mods" / f"{mod_id}.contract").glob("*.json"))
            if (why := _json(p).get("vanilla_look")) and not re.search(r"\w+\.java:\d+|\w+ meta \d+|\w\.png", str(why))]


# What a player would notice at once: a mod with one of these is not released (release_plan.py).
SERIOUS = {"belongs in the core", "never generates", "see-through", "needs another mod", "looks vanilla", "never opens", "names nothing", "no picture", "no words", "silent sound", "no such state", "no drops",
           "drawn grey", "art over a slot", "screen denied", "not read", "no source"}


def serious(mod_id: str) -> list[str]:
    import contract_check
    c = contract_check.load_contract(mod_id)
    if c is None:
        return ["it has no contract (planning/mods/<id>.features.json), so nothing was checked"]
    blocks, items = ({e["id"]: e for e in c.get(k, [])} for k in ("blocks", "items"))
    return [f"{name}: [{kind}] {why}" for name, kind, _, why in problems(mod_id, blocks, items, c.get("scenarios", [])) if kind in SERIOUS]


def problems(mod_id: str, blocks: dict, items: dict, scenarios: list[dict]) -> list[tuple[str, str, str, str]]:
    sources = _sources(mod_id)
    library = bool(_json(ROOT / "planning" / "mods" / f"{mod_id}.features.json").get("library"))
    return (looks(mod_id, scenarios) + hollow(mod_id, scenarios) + unpressed(mod_id, sources, scenarios) + stateless(mod_id) + dropless(mod_id) + growless(mod_id) + bare_ore(mod_id) + words(mod_id, sources) + sounds(mod_id, sources) + nothing(mod_id, sources) + closed(mod_id, sources) + blank(mod_id, sources)
            + forgets(mod_id, blocks, scenarios) + unshared(mod_id)
            + ([] if library else ungettable(mod_id, sources, {**blocks, **items}) + not_alone(mod_id, sources)) + plain(mod_id) + unopened(scenarios) + grey(mod_id, sources) + crossed(mod_id, blocks)
            + misread(mod_id, blocks, sources) + unsure(blocks, items) + unsourced(mod_id))


def main() -> int:
    import contract_check
    mods = sys.argv[1:] or sorted(p.name.removesuffix(".contract") for p in (ROOT / "planning" / "mods").glob("*.contract")
                                  if (ROOT / "mods" / p.name.removesuffix(".contract")).is_dir())
    total: Counter = Counter()
    for mod in mods:
        c = contract_check.load_contract(mod) or {}
        by = {k: {e["id"]: e for e in c.get(k, [])} if isinstance(c.get(k), list) else c.get(k) or {} for k in ("blocks", "items")}
        found = problems(mod, by["blocks"], by["items"], c.get("scenarios", []))
        counts = Counter(f[1] for f in found)
        total += counts
        print(f"{mod}: {len(found)}  {dict(counts)}")
        if len(mods) == 1:
            for name, kind, owner, why in found:
                print(f"  {mod}:{name}: [{kind} -> {owner}] {why}")
    print("all:", dict(total))
    return 1 if total else 0


if __name__ == "__main__":
    sys.path.insert(0, str(ROOT / "scripts"))
    raise SystemExit(main())

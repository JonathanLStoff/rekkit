"""What a block's contract says about how it looks and answers, checked for contract_check.py.

Each check is a fault that reached a player once: a tank drawn as item slots, a screen's sheet painted
over by one picture, a block that does not show which side gives out, a held item acting while a
machine's screen opens, lit explosives that look like TNT, a structure no scenario builds, blocks the
local model painted as rusty panels, a folder named after the original's creator, a tooltip line drawn
see-through.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

from PIL import Image

import mod_license
import pack_mod
import port_marks
import power_map
import reach

ROOT = Path(__file__).resolve().parents[1]
sys.path.append(str(ROOT / "scripts" / "qa"))
import rd_flow_retexture  # noqa: E402

USE_FIRST = ROOT / "scripts" / "qa" / "use_first.json"
HOLDS_FLUID = re.compile(r"\btanks?\b|\bmB\b|\bfluid|\bbuckets?\b", re.I)
SIDED = re.compile(r"\b(output|input|emit|accept|eject|push|insert|send|take)\w*\b[^.;|]{0,40}\b(its |the |every other |other )?"
                   r"(facing|front|back|output|input|other) (side|face)s?\b", re.I)
# Creators' handles as their packages and texture folders spell them.
CREATORS = {"eloraam", "dan200", "spacetoad", "cpw", "alblaka", "azanor", "calclavia", "thunderdark", "immibis", "shedar",
            "sengir", "covertjaguar", "kinglemming", "chickenbones", "wayoftime", "algorithmx2", "flowerchild", "balkon",
            "eloraam_redpower", "nickardson", "benimatic", "xcompwiz", "reika", "powercrystals", "slowpoke101", "zeldokavira"}
STRUCTURE = re.compile(r"multi-?blocks?\b|\bstructures?\b|\britual|\baltar tiers?\b|\bforms\b", re.I)


def words(entry: dict) -> str:
    return " | ".join(a if isinstance(a, str) else json.dumps(a) for a in entry.get("attributes", []))


def tank_problem(sheet: Path, tank: list) -> str | None:
    """A tank is an empty well: one colour inside (its level marks aside) and a frame of another around it."""
    from PIL import Image

    with Image.open(sheet) as img:
        img = img.convert("RGBA")
    k = max(1, img.width // 256)
    x, y, w, h = (v * k for v in tank)
    if x < k or y < k or x + w + k > img.width or y + h + k > img.height:
        return "lies outside its sheet"
    inside = img.crop((x, y, x + w, y + h)).getcolors(w * h)
    share, colour = max(inside)
    ring = [img.getpixel((i, j)) for i in range(x, x + w) for j in (y - 1, y + h)]
    ring += [img.getpixel((i, j)) for j in range(y, y + h) for i in (x - 1, x + w)]
    if share < w * h * 0.5 or sum(c == colour for c in ring) > len(ring) * 0.1:
        return "is not drawn as a tank there (item slots, another sprite, or nothing)"
    return None


def photographed(name: str, scenario: str, scenarios: list[dict]) -> bool:
    """A screen put together by code has no sheet to look at, so a photo of the running game stands in for it."""
    return any(s.get("name") == scenario and name in (s.get("for") or []) and '"expect_photo"' in json.dumps(s) for s in scenarios)


def screens(mod_id: str, blocks: dict, scenarios: list[dict]) -> list[tuple]:
    from PIL import Image

    found = []
    art = ROOT / "mods" / mod_id / "art" / "gui.json"
    for spec in json.loads(art.read_text(encoding="utf-8"))["screens"] if art.is_file() else []:
        path, size = ROOT / "mods" / mod_id / spec["out"], spec.get("sheet", 256)
        size = (size, size) if isinstance(size, int) else tuple(size)
        with Image.open(path) as img:
            if img.width < size[0] or img.height < size[1]:
                found.append((mod_id, "screen", "asset-smith", f"{path.name} is {img.width}x{img.height}, its layout {size[0]}x{size[1]}: "
                              f"something painted one picture over the sheet; make art MOD={mod_id}"))
    sheets = ROOT / "mods" / mod_id / "content" / "assets" / mod_id / "textures" / "gui"
    for name, entry in blocks.items():
        gui = entry.get("gui")
        if not isinstance(gui, dict):
            continue
        tanks, sheet = gui.get("tanks"), sheets / f"{gui.get('sheet', name)}.png"
        if tanks is None and HOLDS_FLUID.search(words(entry)):
            found.append((name, "screen", "content-author", 'holds a fluid and has a screen, but its contract\'s "gui" has no '
                          '"tanks": [[x, y, w, h]] (where the screen draws each fluid; [] with "no_tanks": "why")'))
        if tanks == [] and not gui.get("no_tanks"):
            found.append((name, "screen", "content-author", 'an empty "tanks" needs "no_tanks": "why"'))
        if tanks and gui.get("drawn"):
            if not photographed(name, gui["drawn"], scenarios):
                found.append((name, "screen", "test-smith", f'"drawn" names "{gui["drawn"]}", which is no scenario of this block with an '
                              'expect_photo: name the one that shows the tank filling'))
            continue
        if tanks and not sheet.is_file():
            found.append((name, "screen", "content-author", f'no sheet textures/gui/{sheet.name}: name it in "gui": {{"sheet": ...}}'))
            continue
        for tank in tanks or []:
            why = tank_problem(sheet, tank)
            if why:
                found.append((name, "screen", "asset-smith", f"the tank at {tank} {why}: {sheet.name}"))
    return found


def sides(mod_id: str, blocks: dict) -> list[tuple]:
    found = [(name, "ports", "asset-smith", why) for name, why in port_marks.problems(mod_id)]
    for name, entry in blocks.items():
        if "ports" not in entry and entry.get("facing") in ("horizontal", "all") and SIDED.search(words(entry)):
            found.append((name, "ports", "content-author", 'its sides differ, but its contract has no "ports": which faces '
                          'take in and which give out (scripts/port_marks.py --help), or {"none": "why it needs no marks"}'))
    return found


def answers(mod_id: str) -> list[tuple]:
    hooks = ROOT / "mods" / mod_id / "hooks" / "src"
    if not hooks.is_dir():
        return []
    texts = {p.relative_to(ROOT).as_posix(): p.read_text(encoding="utf-8", errors="replace") for p in hooks.rglob("*.rs")}
    every, found = "\n".join(texts.values()), []
    if "fn use_item(" in every and not ("clicks::menu_opened" in every and "clicks::block_goes_first" in every):
        found.append((mod_id, "clicks", "hook-engineer", "a held item acts even when the clicked block opened its screen: call "
                      "rekkit_hooks::clicks::menu_opened in player_container_open and clicks::block_goes_first in right_click_item"))
    allowed = json.loads(USE_FIRST.read_text(encoding="utf-8"))
    for path, text in texts.items():
        if "fn on_item_use_first" in text and path not in allowed:
            found.append((mod_id, "clicks", "hook-engineer", f"{path} acts before the clicked block (on_item_use_first): use use_on, "
                          "or say why it must be first in scripts/qa/use_first.json"))
    lit = any('"block_state"' in text and '"minecraft:tnt"' in text for text in texts.values())
    if lit and "lit::draw" not in every:
        found.append((mod_id, "look", "hook-engineer", "its lit explosives look like vanilla TNT (the engine ignores block_state): "
                      "use rekkit_hooks::lit (register, tell, draw, forget)"))
    return found


def structures(blocks: dict, scenarios: list[dict]) -> list[tuple]:
    built = set()
    for sc in scenarios:
        steps = json.dumps(sc.get("steps", []))
        if sc.get("multiblock") or steps.count('"setblock"') >= 4 or '"build"' in steps or '"fill' in steps or "command\": \"fill " in steps:
            built |= {name for name in blocks if name in sc.get("for", []) or re.search(rf":{name}\\b(?!_)", steps)}
    return [(name, "multiblock", "test-smith", 'is part of a structure, but no scenario builds one with it: a "multiblocks" entry '
             '(planning/harness.md), or "not_multiblock": "why"')
            for name, entry in blocks.items()
            if name not in built and not entry.get("not_multiblock") and STRUCTURE.search(words(entry))]


def art(mod_id: str) -> list[tuple]:
    """Pictures the local model painted where a mod's own script must draw, and folders named after a creator."""
    mod_dir = ROOT / "mods" / mod_id
    found = []
    named = sorted({p.relative_to(mod_dir).as_posix() for top in ("content", "art") for p in (mod_dir / top).rglob("*")
                    if p.is_dir() and p.name.lower() in CREATORS})
    if named:
        found.append((mod_id, "creator name", "asset-smith", f"{named[0]} is named after the original's creator: "
                      "name the folder for what it holds, or delete it if nothing loads it"))
    if mod_license.is_open_source(mod_id):
        return found
    read = lambda p: json.loads(p.read_text(encoding="utf-8")) if p.is_file() else {}
    subjects, uses = rd_flow_retexture.load_subjects(mod_dir), rd_flow_retexture.block_uses(mod_dir, mod_id)
    described = lambda out: rd_flow_retexture.subject_for(out.split("/textures/")[1], subjects, uses)
    entries = [e for p in (mod_dir, ROOT / "planning" / "mod-meta" / mod_id) for e in read(p / "asset-map.json").get("generated", [])]
    by_script = {e["out"] for e in entries if str(e.get("source", "")).endswith(".py")}
    painted = {e["out"] for e in entries if str(e.get("method", "")).startswith("rd-flow")}
    bad = []
    for path in sorted((mod_dir / "content" / "assets" / mod_id / "textures").rglob("*.png")):
        out = path.relative_to(mod_dir).as_posix()
        kind = out.split("/textures/")[1].split("/")[0]
        if kind not in ("block", "item") and out not in painted or kind == "item" and described(out) or out in by_script:
            continue
        with Image.open(path) as img:
            if out in painted or img.width == 64 and img.height % 64 == 0:
                bad.append(out)
    if bad:
        found.append((mod_id, "art", "asset-smith", f"{len(bad)} textures are 64x64 pictures no script of the mod draws "
                      f"(e.g. {bad[0]}): draw them 16x16 in mods/{mod_id}/art/gen_textures.py"))
    return found


SOLID_TEMPLATES = re.compile(r"minecraft:(\w*stone|\w*_block|\w*planks|\w*terracotta|\w*wool|\w*concrete|\w*log|dirt|obsidian|bricks)$")
WHOLE_PARENTS = re.compile(r"block/(cube|orientable|template_glazed|stone$|block$)")


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def fills_block(mod_id: str, model: str, depth: int = 0) -> bool:
    """True when the model covers all six faces of its block."""
    namespace, _, name = model.rpartition(":")
    if (namespace or "minecraft") == "minecraft":
        return bool(WHOLE_PARENTS.search(name))
    data = read_json(ROOT / "mods" / mod_id / "content" / "assets" / namespace / "models" / f"{name}.json")
    if "elements" in data:
        return any(e.get("from") == [0, 0, 0] and e.get("to") == [16, 16, 16] and len(e.get("faces", {})) == 6 for e in data["elements"])
    return "parent" in data and depth < 8 and fills_block(mod_id, data["parent"], depth + 1)


def holes(mod_id: str, blocks: dict) -> list[tuple]:
    """Blocks smaller than a cube on a solid template: without `occludes: false` the ground beside them is not drawn.
    A block meant to hide it says why in its contract: "hides_ground": "why"."""
    found = []
    for path in sorted((ROOT / "mods" / mod_id / "content" / "data").glob("*/horizon/block/*.json")):
        block, namespace = read_json(path), path.parents[2].name
        if not SOLID_TEMPLATES.search(block["template"]) or block["properties"].get("occludes") is False:
            continue
        if str(blocks.get(path.stem, {}).get("hides_ground") or "").strip():
            continue
        state = json.dumps(read_json(ROOT / "mods" / mod_id / "content" / "assets" / namespace / "blockstates" / path.name))
        models = set(re.findall(r'"model": "([^"]+)"', state))
        if '"multipart"' in state or not models or not all(fills_block(mod_id, m) for m in models):
            found.append((path.stem, "see-through ground", "content-author",
                          "is not a full cube but hides the faces beside it, so players see through the ground: "
                          'set "occludes": false in its properties, or say why it must hide them in its contract\'s "hides_ground"'))
    return found


def buckets(mod_id: str) -> list[tuple]:
    """Liquids a player cannot carry: no bucket, or one without a name, a model or a place in the creative tab. Steam is a gas."""
    found = []
    base = ROOT / "mods" / mod_id / "content"
    tabs = "".join(p.read_text(encoding="utf-8") for p in base.glob("data/*/horizon/creative_tab/*.json"))
    for path in sorted(base.glob("data/*/horizon/fluid/*.json")):
        fluid, namespace = read_json(path), path.parents[2].name
        if path.stem == "steam":
            continue
        made = "world" in fluid and fluid["world"].get("bucket", True)
        bucket = fluid.get("bucket_item") or (f"{namespace}:{path.stem}_bucket" if made else "")
        space, _, name = bucket.partition(":")
        if space == "minecraft":
            continue
        assets = base / "assets" / namespace
        lacks = [what for what, there in (
            ("a bucket (bucket_item)", bool(bucket)), ("a bucket model", (assets / "items" / f"{name}.json").is_file()),
            ("a bucket name", f"item.{namespace}.{name}" in read_json(assets / "lang" / "en_us.json")),
            ("its bucket in the creative tab", f'"{bucket}"' in tabs)) if not there]
        if lacks:
            found.append((path.stem, "no bucket", "content-author", f"the liquid lacks {', '.join(lacks)}"))
    return found


def names(mod_id: str) -> list[tuple]:
    """Names a player reads that are still ids: `tracker`, `tile.block_x.name`."""
    found = []
    for path in sorted((ROOT / "mods" / mod_id / "content" / "assets").glob("*/lang/en_us.json")):
        for key, name in read_json(path).items():
            if key.startswith(("item.", "block.")) and key.count(".") == 2 and re.fullmatch(r"[a-z0-9_.]*[a-z_.][a-z0-9_.]*", name):
                found.append((key.rsplit(".", 1)[1], "raw name", "content-author", f'is called "{name}" in the game: give it a proper name'))
    return found


def tooltips(mod_id: str, scenarios: list[dict]) -> list[tuple]:
    """Tooltip lines nobody can see (pack_mod.invisible_lines), and a mod that adds lines with no scenario that reads one on
    the screen: every EMC value was drawn see-through, and all the checks of the data passed."""
    src = ROOT / "mods" / mod_id / "hooks" / "src"
    found = [(mod_id, "invisible tooltip", "hook-engineer", f"{path.relative_to(ROOT).as_posix()}:{line}: a tooltip line in {colour} "
              "has no opacity (0xFF.. on top)") for path, line, colour in pack_mod.invisible_lines(src)]
    adds = any(re.search(r"\b(?:Item)?TooltipEvent<", p.read_text(encoding="utf-8")) for p in src.rglob("*.rs"))
    if adds and not any(st.get("expect_tooltip", {}).get("text") for sc in scenarios for st in sc.get("steps", [])):
        found.append((mod_id, "unseen tooltip", "test-smith", 'its items add tooltip lines, but no scenario reads one on the screen: '
                      '{"expect_tooltip": {"slot": 0, "lines": 2, "text": ["EMC: 864"]}} with the item in that slot, "lines" counting its name'))
    return found


def problems(mod_id: str, blocks: dict, scenarios: list[dict]) -> list[tuple[str, str, str, str]]:
    """(block or mod, kind, owner, why)"""
    return (screens(mod_id, blocks, scenarios) + sides(mod_id, blocks) + answers(mod_id) + structures(blocks, scenarios) + art(mod_id) + holes(mod_id, blocks)
            + tooltips(mod_id, scenarios) + buckets(mod_id) + names(mod_id) + power_map.problems(mod_id) + reach.problems(mod_id))

<<<<<<< HEAD
#!/usr/bin/env python3
"""Check a mod against its contract: what the original is, block by block and item by item.

The spec-writer's outline (planning/mods/<id>.features.json) lists every block and item with the
attributes a player must find (a solar panel generates in daylight and stores energy). The agent that
ports a block or item writes its contract file, planning/mods/<id>.contract/<name>.json, from the
original's Java: its shape, whether it turns to face the player, the original sprite on each face and
its GUI's slots, or an item's sprite, stack size and durability, and a scenario testing each outlined
attribute (the mod-spec skill has the format). This script compares what the port draws with the
original's own pixels, and holds every untested attribute as a blocker.

Static checks (make contract-check, and make check-mods COMPLETE=1):
  - every block and item of the mod has a complete contract entry, and every entry is in the mod;
  - every attribute the outline gives a block or item is covered by a scenario ("covers");
  - each face's texture, after the blockstate's rotation and the model's parents, is the original's
    sprite pixel for pixel (a vanilla texture, the top on every side, or a swapped sprite fails, and
    the message names the sprite the texture really is);
  - the model's shape is the original's (a full cube for a 2-pixel gate fails), and a block that turns
    to face the player has a blockstate that turns its model;
  - each item's icon is its sprite, its stack size and durability are the original's;
  - its fluids are drawn as tanks, its sides show in and out, its screens open before the held item acts, its
    lit explosives are its own blocks, its tooltips are read off the screen, and its structures are built by a
    scenario (scripts/look_checks.py).
The GUI slots and scenarios are checked live by scripts/e2e_harness.py.

Usage:
  make contract-check MOD=<id>            the problems, one a line (at most 40; VERBOSE=1 all)
  make contract-check MOD=<id> OWNER=<role>   only that role's
  make contract-check SCHEMA=1            the contract file's format
  python3 scripts/contract_check.py --mod <id> [--json]
"""

from __future__ import annotations

import argparse
import io
import json
import re
import sys
import zipfile
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import atlas_sprites  # noqa: E402
import checkout  # noqa: E402
import crack_checks
import look_checks
import port_marks  # noqa: E402
from art import read_png  # noqa: E402

DIRS = ("north", "east", "south", "west", "up", "down")
HORIZONTAL = ("north", "east", "south", "west")
# Contract face names -> model directions, for the block as placed facing north (vanilla's front is north).
FACE_DIRS = {"top": ("up",), "bottom": ("down",), "front": ("north",), "back": ("south",),
             "left": ("west",), "right": ("east",), "end": ("up", "down")}
# Vanilla parents a mod model may use: their faces' texture variables, and their shape.
CUBE = (0, 0, 0, 16, 16, 16)
VANILLA_PARENTS = {
    "block/cube_all": ({d: "#all" for d in DIRS}, CUBE),
    "block/leaves": ({d: "#all" for d in DIRS}, CUBE),
    "block/cube_mirrored_all": ({d: "#all" for d in DIRS}, CUBE),
    "block/cube": ({d: f"#{d}" for d in DIRS}, CUBE),
    "block/cube_column": ({**{d: "#side" for d in HORIZONTAL}, "up": "#end", "down": "#end"}, CUBE),
    "block/cube_column_horizontal": ({**{d: "#side" for d in HORIZONTAL}, "up": "#end", "down": "#end"}, CUBE),
    "block/cube_bottom_top": ({**{d: "#side" for d in HORIZONTAL}, "up": "#top", "down": "#bottom"}, CUBE),
    "block/cube_top": ({**{d: "#side" for d in HORIZONTAL}, "up": "#top", "down": "#side"}, CUBE),
    "block/orientable": ({"north": "#front", "east": "#side", "south": "#side", "west": "#side",
                          "up": "#top", "down": "#top"}, CUBE),
    "block/orientable_with_bottom": ({"north": "#front", "east": "#side", "south": "#side", "west": "#side",
                                      "up": "#top", "down": "#bottom"}, CUBE),
    **{f"block/door_{half}_{hinge}{opened}": ({d: "#top" if half == "top" else "#bottom" for d in DIRS}, "door")
       for half in ("bottom", "top") for hinge in ("left", "right") for opened in ("", "_open")},
    "block/cross": ({}, "cross"),
    "block/tinted_cross": ({}, "cross"),
    "block/crop": ({}, "cross"),
}


class Sheets:
    """The original's sprite sheets, read from its archives (asset-map.json's source_archives)."""

    def __init__(self, mod_dir: Path, amap: dict):
        self.archives = [checkout.shared(a) for a in amap.get("source_archives", [])]
        self.size = int(amap.get("resolution", 16))

    @lru_cache(maxsize=None)
    def sheet(self, sheet: str, archive: str | None) -> tuple[int, int, list] | None:
        for path in self.archives:
            if archive and path.stem != archive or not path.is_file():
                continue
            with zipfile.ZipFile(path) as z:
                names = [n for n in z.namelist() if n == sheet.lstrip("/") or n.endswith("/" + sheet.lstrip("/"))]
                if names:
                    return png_bytes(z.read(names[0]))
        return None

    def sprite(self, ref: dict) -> list | None:
        got = self.sheet(ref["sheet"], ref.get("archive"))
        if got is None:
            return None
        width, _, px = got
        size = width // 16  # legacy sheets are 16 sprites a row
        col, row = ref["index"] % 16, ref["index"] // 16
        return [px[(row * size + y) * width + col * size + x] for y in range(size) for x in range(size)]

    def which(self, ref: dict, pixels: list) -> int | None:
        """The index of the sprite on ref's sheet that these pixels are, if any."""
        for index in range(256):
            if same(self.sprite({**ref, "index": index}) or [], pixels):
                return index
        return None


def png_bytes(data: bytes) -> tuple[int, int, list]:
    class Blob:
        def read_bytes(self):
            return data

        def __str__(self):
            return "<archive png>"
    return read_png(Blob())  # type: ignore[arg-type]


def same(a: list, b: list) -> bool:
    """Equal sprites, at any resolution (nearest-neighbour), with fully transparent pixels equal."""
    if not a or not b:
        return False
    sa, sb = int(len(a) ** 0.5), int(len(b) ** 0.5)
    if sa * sa != len(a) or sb * sb != len(b):
        return False
    n = min(sa, sb)
    for y in range(n):
        for x in range(n):
            p = a[(y * sa // n) * sa + x * sa // n]
            q = b[(y * sb // n) * sb + x * sb // n]
            if p[3] == 0 and q[3] == 0:
                continue
            if p != q:
                return False
    return True


def parse_ref(ref: object) -> dict | str | None:
    """A sprite reference: "sheet.png#index" or {"sheet", "index", "archive"?}; "minecraft:..." is a
    vanilla texture the original reused (the port must use the same one)."""
    if isinstance(ref, dict) and "sheet" in ref and "index" in ref:
        return {"sheet": ref["sheet"], "index": int(ref["index"]), "archive": ref.get("archive")}
    if isinstance(ref, str):
        if ref.startswith("minecraft:"):
            return ref
        m = re.fullmatch(r"(?:(\w+):)?(.+\.png)#(\d+)", ref)
        if m:
            return {"sheet": m.group(2), "index": int(m.group(3)), "archive": m.group(1)}
        if re.fullmatch(r"[^#]+\.png", ref):  # a model's own texture, compared whole
            return {"sheet": ref, "index": None, "archive": None}
    return None


def rotate_box(box: tuple, x_rot: int, y_rot: int) -> tuple:
    x1, y1, z1, x2, y2, z2 = box
    for _ in range((x_rot // 90) % 4):  # about the x axis
        y1, z1, y2, z2 = 16 - z2, y1, 16 - z1, y2
    for _ in range((y_rot // 90) % 4):  # about the y axis, clockwise seen from above
        x1, z1, x2, z2 = 16 - z2, x1, 16 - z1, x2
    return (min(x1, x2), min(y1, y2), min(z1, z2), max(x1, x2), max(y1, y2), max(z1, z2))


def same_shape(model: tuple, contract: tuple) -> bool:
    """The same box in some orientation (a plate on the floor or on a wall is one shape)."""
    if isinstance(contract, str) or isinstance(model, str):  # "cross" is no box
        return contract == model
    return any(rotate_box(contract, x, y) == model for x in (0, 90, 180, 270) for y in (0, 90, 180, 270))


class Mod:
    def __init__(self, mod_id: str):
        self.id = mod_id
        self.dir = ROOT / "mods" / mod_id
        self.assets = self.dir / "content" / "assets" / mod_id
        self.data = self.dir / "content" / "data" / mod_id / "horizon"
        amap_path = self.dir / "asset-map.json"
        self.amap = json.loads(amap_path.read_text(encoding="utf-8")) if amap_path.is_file() else {}
        self.sheets = Sheets(self.dir, self.amap)
        self.made, _ = atlas_sprites.read(self.dir)  # what is wrong there, check-mods says

    def json(self, path: Path) -> dict:
        try:
            return json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return {}

    def model(self, ref: str, depth: int = 0) -> tuple[dict, dict, object] | None:
        """(face direction -> texture ref, texture variables, shape) of a model with its parents;
        shape is a box in pixels, "cross", or None when unknown. None for a vanilla model."""
        ns, _, rel = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
        if ns == "minecraft":
            if rel in VANILLA_PARENTS:
                faces, shape = VANILLA_PARENTS[rel]
                return dict(faces), {}, shape
            return None
        data = self.json(self.assets / "models" / f"{rel}.json")
        if not data or depth > 8:
            return None
        faces, textures, shape = {}, {}, None
        if isinstance(data.get("parent"), str):
            parent = self.model(data["parent"], depth + 1)
            if parent is None:
                return None
            faces, textures, shape = parent
        textures = {**textures, **data.get("textures", {})}
        if data.get("elements"):
            faces, boxes = {}, []
            for el in data["elements"]:
                f, t = el.get("from", [0, 0, 0]), el.get("to", [16, 16, 16])
                boxes.append((*f, *t))
                for d, face in el.get("faces", {}).items():
                    faces.setdefault(d, [])
                    faces[d] = faces[d] + [face.get("texture", "")]
            shape = tuple(round(v, 2) for v in (min(b[0] for b in boxes), min(b[1] for b in boxes), min(b[2] for b in boxes),
                                             max(b[3] for b in boxes), max(b[4] for b in boxes), max(b[5] for b in boxes)))
        return faces, textures, shape

    def resolve(self, value: str, textures: dict) -> str:
        for _ in range(10):
            if not value.startswith("#"):
                return value
            value = textures.get(value[1:], value)
        return value

    def whole_texture(self, ref: str) -> tuple[int, int, list] | None:
        ns, _, rel = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
        path = self.assets / "textures" / f"{rel}.png"
        return read_png(path) if ns == self.id and path.is_file() else None

    def texture_pixels(self, ref: str) -> list | None:
        got = self.whole_texture(ref)
        return got and got[2][: got[0] * got[0]]  # an animated strip's first frame


def vanilla_texture(ref: str) -> tuple[int, int, list] | None:
    """A texture of Minecraft's own (`minecraft:block/obsidian`), from the harness's prepared resources, else None."""
    ns, _, rel = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
    for root in (ROOT, checkout.MAIN):  # a worktree may have a target/e2e of its own without resources
        for path in sorted(root.glob(f"target/e2e/source/*/.local/horizon-client/*/assets/{ns}/textures/{rel}.png")):
            return read_png(path)
    return None


def derived_problem(mod: "Mod", tex: str, ref: str, alpha: int) -> str | None:
    """Why `tex` is not vanilla's `ref` drawn at `alpha` (0-255), which the original's renderer blends; None when it is.
    Every pixel vanilla draws must have its exact colour and that alpha. Without prepared resources there is no
    vanilla texture to compare with: then asset-map.json must say it was made from it."""
    if entry := mod.made.get(tex):  # made while the game loads, from the player's own textures
        if (entry["texture"], entry["alpha"]) != (ref, alpha):
            return f"{tex} is made from {entry['texture']} at alpha {entry['alpha']}; the original draws {ref} at {alpha} of 255"
        return None
    ours = mod.whole_texture(tex)
    if ours is None:
        return f"{tex} is no texture of this mod; the original draws vanilla's {ref} at alpha {alpha} of 255"
    theirs = vanilla_texture(ref)
    if theirs is None:
        if any(p[3] not in (0, alpha) for p in ours[2]) or not any(p[3] for p in ours[2]):
            return f"{tex} is not at alpha {alpha} of 255, as the original draws vanilla's {ref}"
        rel = f"textures/{tex.partition(':')[2]}.png"
        made = [c for c in mod.amap.get("copies", []) if str(c.get("out", "")).endswith(rel)]
        if not any(str(c.get("derived_from", "")).split(" ")[0] == ref for c in made):
            return f"asset-map.json does not say {tex} is derived_from {ref}"
        return None
    if ours[:2] != theirs[:2]:
        return f"{tex} is {ours[0]}x{ours[1]}; vanilla's {ref} is {theirs[0]}x{theirs[1]}"
    want = [(*q[:3], round(q[3] * alpha / 255)) for q in theirs[2]]
    if any(tuple(p) != q and (p[3] or q[3]) for p, q in zip(ours[2], want)):
        return f"{tex} is not vanilla's {ref} at alpha {alpha} of 255"
    return None


# What eloraam's sheets hold where no sprite is.
UNUSED_TILE = (214, 127, 255)


def unused_tiles(mod: "Mod") -> list[tuple[str, str]]:
    """Models that draw a sprite number the original's sheet leaves empty, with that texture."""
    found, blank = [], {}
    for kind in ("block", "item"):
        for path in sorted((mod.assets / "models" / kind).glob("*.json")):
            if not path.is_file():
                continue
            for ref in {r for r in mod.json(path).get("textures", {}).values() if isinstance(r, str)}:
                if ref not in blank:
                    pixels = mod.texture_pixels(ref)
                    blank[ref] = bool(pixels) and all(tuple(p[:3]) == UNUSED_TILE for p in pixels)
                if blank[ref]:
                    found.append((path.stem, ref))
    return found


def stock_screens(mod: "Mod") -> list[list[str]]:
    """Groups of screen textures that are one and the same picture: a stock panel fits none of their slots.
    Pictures no code draws are left out: `unused` in the mod's art/gui.json."""
    unused = mod.json(ROOT / "mods" / mod.id / "art" / "gui.json").get("unused", [])
    same = {}
    for path in sorted((mod.assets / "textures" / "gui").rglob("*.png")):
        if path.stem in unused:
            continue
        width, height, pixels = read_png(path)
        same.setdefault((width, height, tuple(map(tuple, pixels))), []).append(path.stem)
    return [names for names in same.values() if len(names) > 1]


def declared_shape(block: dict) -> tuple | None:
    """The outline the block's own data gives its default state: the game uses that, not the model."""
    shapes = block.get("shapes") or {}
    state = {"facing": "up", **(block.get("default_state") or {})}  # put on the floor, unless it says otherwise
    key = ",".join(str(state.get(p)) for p in shapes.get("properties") or [shapes.get("property")])
    boxes = shapes.get("values", {}).get(key) or shapes.get("default")
    if not boxes:
        return None
    return tuple(round(pick(b[i] for b in boxes) * 16, 4) for i, pick in enumerate((min,) * 3 + (max,) * 3))


def default_variant(blockstate: dict, facing: str = "north") -> dict | None:
    """The variant a block placed facing `facing` (or with no state) shows."""
    variants = blockstate.get("variants")
    if isinstance(variants, dict) and variants:
        def pick(v):
            return v[0] if isinstance(v, list) else v
        for key, v in variants.items():
            if f"facing={facing}" in key.split(","):
                return pick(v)
        for key, v in variants.items():
            if facing in [part.partition("=")[2] for part in key.split(",")]:  # a state of another name (rack=wall_south)
                return pick(v)
        return pick(next(iter(variants.values())))
    parts = blockstate.get("multipart")
    if isinstance(parts, list) and parts:
        return parts[0].get("apply") if isinstance(parts[0].get("apply"), dict) else parts[0].get("apply", [None])[0]
    return None


def turns(blockstate: dict) -> bool:
    """Whether the blockstate turns the model with the block's facing."""
    variants = blockstate.get("variants") or {}
    shown = {}  # what each facing shows: a turned model, or a model of its own (a torch on each wall)
    for k, v in variants.items():
        for part in k.split(","):
            if part.startswith("facing="):
                v = v[0] if isinstance(v, list) else v
                shown.setdefault(part, (v.get("y", 0), v.get("model")))
    if len({y for y, _ in shown.values()}) > 1 or 1 < len(shown) == len(set(shown.values())):
        return True
    return any("facing" in json.dumps(p.get("when", {})) for p in blockstate.get("multipart", []))


ACTING = ("interact", "use", "command", "wait", "ctl", "reload_chunk", "give", "equip", "hold", "use_item",
          "key", "tp", "look", "summon", "attack", "interact_entity", "damage", "fall", "jump_height",
          "walk_speed", "insert", "click_slot", "click_at", "place", "craft", "smelt", "state", "attribute", "blocks",
          "build", "break", "remove", "data", "photo", "relog", "settings", "block_tag", "resource_pack")
OBSERVING = ("expect_message", "expect_data", "expect", "expect_value", "expect_item", "expect_entity",
             "expect_container", "expect_slot", "expect_blocks", "expect_effect", "expect_photo", "expect_tooltip",
             "expect_dimension")


def vanilla_registry() -> dict:
    """Minecraft 26.4.1's own ids ({"items": set, "blocks": set, "item_tags": {tag: [ids]}, ...}), read from the
    prepared game resources on this machine (command-registries.json and data/minecraft/tags), never
    committed: they are Mojang's. Empty when none are prepared here (./setup.sh makes them)."""
    return _vanilla_registry()


@lru_cache(maxsize=1)
def _vanilla_registry() -> dict:
    roots = [
        checkout.shared("horizon") / ".local" / "horizon-client" / "26.4.1",
    ]
    roots += sorted(checkout.shared("target/e2e/source").glob("*/.local/horizon-client/26.*"),
                    key=lambda p: p.stat().st_mtime, reverse=True)
    for root in roots:
        reg = root / "command-registries.json"
        if not reg.is_file():
            continue
        try:
            data = json.loads(reg.read_text(encoding="utf-8"))
        except ValueError:
            continue
        tags: dict[str, list] = {}
        for kind in ("item", "block"):
            for f in (root / "data" / "minecraft" / "tags" / kind).rglob("*.json"):
                try:
                    values = json.loads(f.read_text(encoding="utf-8")).get("values", [])
                except ValueError:
                    continue
                rel = f.relative_to(root / "data" / "minecraft" / "tags" / kind).with_suffix("").as_posix()
                tags.setdefault(f"{kind}:minecraft:{rel}", [v if isinstance(v, str) else v.get("id", "") for v in values])
        return {"root": str(root), "items": set(data.get("items", [])), "blocks": set(data.get("blocks", {})),
                "entity_types": set(data.get("entity_types", [])), "attributes": set(data.get("attributes", [])),
                "tags": tags}
    return {}


# Words a port spells differently from vanilla for the same thing (IC2's "ingotCopper", "oreTin").
_SPELLINGS = {"ingots": "ingot", "dusts": "dust", "ores": "ore", "nuggets": "nugget", "blocks": "block",
              "gems": "gem", "planks": "planks", "logs": "log", "wood": "log"}


def vanilla_twin(name: str, vanilla: dict) -> str | None:
    """The vanilla item or block a port's `name` duplicates (copper_ingot, ingot_copper, copperIngot,
    block_of_copper -> minecraft:copper_ingot / minecraft:copper_block), or None."""
    if not vanilla:
        return None
    snake = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower().strip("_")
    words = [_SPELLINGS.get(w, w) for w in snake.split("_") if w and w not in ("of", "the")]
    known = vanilla.get("items", set()) | vanilla.get("blocks", set())
    candidates = {"_".join(words), "_".join(reversed(words))}
    if len(words) == 2:
        candidates |= {f"{words[1]}_{words[0]}"}
    for c in sorted(candidates):
        if f"minecraft:{c}" in known:
            return f"minecraft:{c}"
    return None


def misplayed_steps(sc: dict) -> list[str]:
    """Steps the harness may play differently from how they read: the place to look first when a scenario fails
    though the mod seems right. Notes, not problems: many play as meant."""
    import e2e_probes
    width, depth, _ = e2e_probes.scenario_area(sc)
    x_end, z_end = width - 3, max(3, depth - 3)
    out = []
    for i, st in enumerate(sc.get("steps", [])):
        spots = {"setblock": st.get("setblock"), "tp": st.get("tp"), "summon": st.get("at") if "summon" in st else None}
        for kind, at in spots.items():
            if not isinstance(at, list) or len(at) < 3 or not all(isinstance(v, (int, float)) for v in at[:3]):
                continue
            x, _, z = at[:3]
            if kind != "setblock" and (x % 1 == 0.5 or z % 1 == 0.5):
                out.append(f"step {i}: {kind} at {at[:3]} is a block's edge: the harness adds 0.5 to x and z itself")
            if kind != "tp" and not (-2 <= x <= x_end and -2 <= z <= z_end):
                out.append(f"step {i}: {kind} at {at[:3]} is off the plot's floor (x -2..{x_end}, z -2..{z_end}): give a larger \"area\"")
        text = json.dumps(st)
        if "if items entity @e" in text and "Test failed" in text and "No entity" not in text:
            out.append(f"step {i}: with no such entity the command answers \"No entity was found\", not \"Test failed\"")
    return out


def vacuous_scenario(sc: dict) -> str:
    """Why a scenario above level 1 proves nothing, or "". Level 1 is placement and may only place.

    A scenario that places the block and expects the block there passes for a block that does nothing
    (the alloy furnace that never smelts, the machine that ignores the meter). A function, interaction,
    persistence or sides test must act on the block (interact, use, command, wait, ctl, reload_chunk) and
    then read something the action changes: a chat line, block data, a ctl reply, or a block state."""
    if int(sc.get("level") or 0) < 2:
        return ""
    steps = sc.get("steps", [])
    kinds = {k for st in steps for k in st}
    if not kinds & set(ACTING):
        return "no step acts on the block (only setblock and expect_block)"
    state_check = any(isinstance(st.get("expect_block"), list) and len(st["expect_block"]) > 4
                      or (isinstance(st.get("expect_block"), list) and len(st["expect_block"]) == 4
                          and "[" in str(st["expect_block"][3])) for st in steps)
    if sc.get("multiblock"):  # its blocks turn into others when it forms, and stay as built when one is missing
        built = json.dumps([st["build"] for st in steps if "build" in st])
        ids = [re.split(r"[\[{.]", str(st["expect_block"][3]))[0] for st in steps if isinstance(st.get("expect_block"), list)]
        state_check = state_check or any(f'"{i}' not in built for i in ids) or (bool(ids) and "one block missing" in sc.get("name", ""))
    if not (kinds & set(OBSERVING)) and not state_check:
        return "nothing it reads (expect_message, expect_data, ctl expect or a block-state expect_block) can change when the block works"
    for st in steps:
        for k in ("expect_message", "expect_data"):
            if st.get(k) in ("", ".*", ".+"):
                return f"{k} matches anything"
    # Acting on air: a use or interact on a spot no step put a block on (the floor, dy -1, is stone).
    placed: set[tuple] = set()
    anything = False
    for st in steps:
        if isinstance(st.get("setblock"), list):
            placed.add(tuple(st["setblock"][:3]))
        if "build" in st or "place" in st or re.search(r"\b(?:fill|setblock|place|clone)\b", f"{st.get('command', '')} {st.get('ctl', '')}"):
            anything = True
        target = st.get("on") if "use" in st else st.get("interact")
        if (isinstance(target, list) and len(target) >= 3 and not anything and tuple(target[:3]) not in placed
                and target[1] >= 0):
            return (f"it right-clicks {target}, where no step placed a block: it acts on air, which tests nothing "
                    f"(setblock what the item works on there first, or aim at the floor, dy -1)")
    # Its only checks are that the player still holds the item it used: true of an item that does nothing.
    used = {str(st.get(k)).split("[")[0] for st in steps for k in ("use", "give", "hold", "equip") if st.get(k)}
    checks = [st for st in steps if set(st) & set(OBSERVING) or (isinstance(st.get("expect_block"), list))]

    def trivial(st: dict) -> bool:
        if "ctl" in st and [str(w) for w in st["ctl"]][:1] == ["inventory"]:
            return any(u and u in str(st.get("expect", "")) for u in used) or not st.get("expect")
        if "expect_item" in st:
            item, want = (st["expect_item"] + [">=1"])[:2]
            return str(item).split("[")[0] in used and str(want).replace(" ", "") in (">=1", ">0", "1")
        return False
    if checks and all(trivial(st) for st in checks):
        return (f"its only check is that the player still holds {', '.join(sorted(used))}, which is true when the item "
                "does nothing: check what using it changes (the block it works on, its durability, a reading, a drop)")
    return ""


def tab_item(entry: object) -> str:
    """The item id of a creative tab's entry: a plain id, or a stack `{"id": ..., "components": {...}}`."""
    return str(entry.get("id", "")) if isinstance(entry, dict) else str(entry)


def load_contract(mod_id: str, path: Path | None = None) -> dict | None:
    """The spec-writer's outline (planning/mods/<id>.features.json: every block and item, with the
    attributes a player must find) merged with each block's and item's own contract file,
    planning/mods/<id>.contract/<name>.json, which the agent porting it writes from the Java (its shape,
    facing, faces, GUI, sprite, stack size, and scenarios). One file each, so parallel agents never
    edit the same file. None when there is no outline."""
    path = path or ROOT / "planning" / "mods" / f"{mod_id}.features.json"
    if not path.is_file():
        return None
    import e2e_probes  # noqa: E402  (it imports this module)
    contract = json.loads(path.read_text(encoding="utf-8"))
    contract.setdefault("scenarios", [])
    multiblocks = [(mb, []) for mb in contract.pop("multiblocks", [])]
    entries = {e["id"]: e for kind in ("entities", "blocks", "items") for e in contract.get(kind, []) if isinstance(e, dict)}
    for f in sorted((path.parent / f"{mod_id}.contract").glob("*.json")):
        try:
            data = json.loads(f.read_text(encoding="utf-8"))
        except ValueError as exc:
            contract.setdefault("broken", []).append(f"{f.name}: {exc}")
            continue
        for scenario in data.pop("scenarios", []):
            scenario.setdefault("for", [f.stem])
            try:
                contract["scenarios"].append(e2e_probes.expand_rows(scenario))
            except (KeyError, ValueError, TypeError) as exc:
                contract.setdefault("broken", []).append(f"{f.name}: scenario {scenario.get('name', '?')!r}: {exc}")
        multiblocks += [(mb, [f.stem]) for mb in data.pop("multiblocks", [])]
        if f.stem in entries:
            entries[f.stem].update({k: v for k, v in data.items() if k not in ("id", "name", "java")})
    # A multiblock (ritual, altar, built machine, powered network) is the scenarios that test it.
    for mb, default_for in multiblocks:
        try:
            contract["scenarios"] += e2e_probes.expand_multiblock(mb, default_for)
        except (KeyError, ValueError, TypeError) as exc:
            contract.setdefault("broken", []).append(f"multiblock {mb.get('name', '?')!r}: {exc}")
    return contract


# The harness's test levels (planning/harness.md). Level 1, placement and hitbox, the harness runs for
# every block itself; 7 is the all-mods phase.
LEVELS = {1: "placement & hitbox", 2: "item use", 3: "block function (energy, fuel, storage, GUI slots)",
          4: "interaction with other blocks", 5: "persistence (chunk reloaded from disk)",
          6: "automation & sides (hoppers, tubes, sided access)"}


def attribute(raw: object) -> tuple[str, int | None]:
    """An outline attribute: {"text": ..., "level": n} or "L<n>: text"."""
    if isinstance(raw, dict):
        return str(raw.get("text", "")), (int(raw["level"]) if str(raw.get("level", "")).isdigit() else None)
    m = re.match(r"\s*L(\d)\s*:\s*(.+)", str(raw))
    return (m.group(2).strip(), int(m.group(1))) if m else (str(raw), None)


def check(mod_id: str, path: Path | None = None) -> list[dict]:
    mod = Mod(mod_id)
    contract = load_contract(mod_id, path)
    if contract is None:
        return [{"for": mod_id, "kind": "contract", "owner": "spec-writer",
                 "why": f"planning/mods/{mod_id}.features.json (the outline) is missing"}]
    problems: list[dict] = []

    def problem(owner_id: str, kind: str, owner: str, why: str) -> None:
        problems.append({"for": f"{mod_id}:{owner_id}" if ":" not in owner_id else owner_id,
                         "kind": kind, "owner": owner, "why": why})

    blocks = {b["id"]: b for b in contract.get("blocks", [])}
    items = {i["id"]: i for i in contract.get("items", [])}
    for broken in contract.get("broken", []):
        problem(mod_id, "contract", "content-author", f"planning/mods/{mod_id}.contract/{broken}")
    # Every attribute the outline gives a block or item is a blocker until a scenario of its level tests it.
    scenarios = contract["scenarios"]
    for sc in scenarios:
        label = f"scenario {sc.get('name', '?')!r}"
        if int(sc.get("level") or 0) not in LEVELS:
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "content-author",
                    f"{label} has no test level (\"level\": 1-6: {', '.join(f'{k} {v}' for k, v in LEVELS.items())})")
        if not any(k.startswith("expect") or "expect" in st for st in sc.get("steps", []) for k in st):
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "content-author", f"{label} checks nothing (no expect step)")
        if any("minecraft:air" in json.dumps(st["expect_blocks"]) for st in sc.get("steps", []) if "expect_blocks" in st):
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "test-smith",
                    f"{label} counts air with expect_blocks, which never counts it: use expect_block")
        vacuous = vacuous_scenario(sc)
        if vacuous:
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "test-smith", f"{label} (level {sc.get('level')}) is "
                    f"a placeholder: {vacuous}. It passes for a block that does nothing, so it proves nothing about "
                    f"{'; '.join(sc.get('covers', [])) or 'the attribute'}")

    port_blocks = {p.stem for p in (mod.data / "block").glob("*.json")}
    port_items = {p.stem for p in (mod.data / "item").glob("*.json")}
    from_fluids = set()
    for path in (mod.data / "fluid").glob("*.json"):
        fluid = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(fluid.get("world"), dict):  # the engine makes its block and its bucket
            from_fluids.add(path.stem)
            if fluid["world"].get("bucket", True):
                from_fluids.add(fluid.get("bucket_item", f"{path.stem}_bucket").split(":")[-1])
    port_blocks |= from_fluids & set(blocks)
    port_items |= from_fluids & set(items)
    for name in sorted(port_blocks - set(blocks)):
        problem(name, "contract", "spec-writer", "a block of the port with no contract entry (or no original)")
    for name in sorted(port_items - set(items)):
        problem(name, "contract", "spec-writer", "an item of the port with no contract entry (or no original)")
    shared = {n for n, e in {**items, **blocks}.items() if e.get("shared_with")}  # another mod's id is used
    for name in sorted(set(blocks) - port_blocks - shared):
        problem(name, "missing", "content-author", "in the contract, not in the port")
    for name in sorted(set(items) - port_items - shared):
        problem(name, "missing", "content-author", "in the contract, not in the port")

    # A second copy of what Minecraft 26.4.1 already has (copper ingot, copper block, raw copper, amethyst...)
    # or what another mod already ports (tin ingot in IC2 and Thermal): the port uses the existing one
    # (recipes name it or a c: tag), unless the entry says why it is a different thing ("not_vanilla": why).
    vanilla = vanilla_registry()
    others = {}
    for f in sorted((ROOT / "planning" / "mods").glob("*.features.json")):
        other = f.name[: -len(".features.json")]
        if other == mod_id:
            continue
        try:
            odata = json.loads(f.read_text(encoding="utf-8"))
        except ValueError:
            continue
        for kind in ("blocks", "items"):
            for e in odata.get(kind, []):
                if isinstance(e, dict) and "id" in e and not e.get("shared_with"):
                    others.setdefault(e["id"], other)
    for name, entry in sorted({**items, **blocks}.items()):
        twin = vanilla_twin(name, vanilla)
        if twin and not entry.get("not_vanilla"):
            problem(name, "duplicate", "spec-writer",
                    f"Minecraft already has {twin}: drop {name} from the outline and the port, and make every recipe, "
                    f"loot table and tag use {twin} (or c:ingots/... style tags); if it really is a different thing, "
                    f'say why in the outline entry ("not_vanilla": "why")')
        if name in others and not entry.get("shared_with") and not entry.get("not_shared"):
            problem(name, "duplicate", "spec-writer",
                    f"{others[name]} already ports {name}: one mod owns it (move it to crates/rekkit_core or keep "
                    f'it in {others[name]} and mark this entry "shared_with": "{others[name]}", using its id or a c: tag), '
                    f'or say why it differs ("not_shared": "why")')
    if not vanilla:
        print("[WARN] no prepared Minecraft 26.4.1 resources on this machine (./setup.sh): the port's items and "
              "blocks were not checked against vanilla's own", file=sys.stderr)

    def levels_for(name: str) -> set[int]:
        return {int(sc.get("level") or 0) for sc in scenarios if name in sc.get("for", [])}

    for name, entry in sorted({**items, **blocks}.items()):
        if "attributes" not in entry:
            problem(name, "outline", "spec-writer", 'no "attributes" in the outline: what a player must find it doing, '
                    'each with its test level ([] for a plain block)')
        for raw in entry.get("attributes", []):
            text, level = attribute(raw)
            if level not in LEVELS:
                problem(name, "outline", "spec-writer", f"attribute {text!r} has no test level (1-6)")
                continue
            if not any(name in sc.get("for", []) and text in sc.get("covers", []) and int(sc.get("level") or 0) == level
                       for sc in scenarios):
                problem(name, "attribute", "content-author",
                        f"level {level} ({LEVELS[level]}): attribute {text!r} has no scenario testing it (a level-{level} "
                        f'scenario with "covers": [{text!r}] in planning/mods/{mod_id}.contract/{name}.json)')
        have = levels_for(name)
        needs = []
        if name in items and (entry.get("use") or entry.get("durability")):
            needs.append(2)
        if name in blocks and (isinstance(entry.get("gui"), dict) or entry.get("energy")):
            needs += [3, 5]
        for level in needs:
            if level not in have:
                problem(name, "level", "content-author", f"needs a level-{level} scenario ({LEVELS[level]})")

    def replaced_assets(mod_id: str) -> set[str]:
        ledger_path = ROOT / "planning" / "replaced-assets.json"
        if not ledger_path.is_file():
            return set()
        try:
            data = json.loads(ledger_path.read_text(encoding="utf-8"))
            return set(data.get("mods", {}).get(mod_id, {}).get("replaced_files", []))
        except (OSError, ValueError):
            return set()

    replaced = replaced_assets(mod_id)

    def is_replaced_tex(tex: str) -> bool:
        if ":" in tex:
            ns, path = tex.split(":", 1)
        else:
            ns, path = mod_id, tex
        rel = f"content/assets/{ns}/textures/{path}.png"
        return rel in replaced

    port_copies = port_marks.sources(mod_id)  # a face with its in/out mark, and the texture under it

    def check_face(name: str, label: str, tex: str | None, want: object, alpha: int | None = None) -> None:
        if want == "drawn by the original's code":
            return  # no picture of it to compare with (a TextureFX)
        ref, tex = parse_ref(want), port_copies.get(tex, tex)
        if ref is None:
            problem(name, "contract", "content-author", f"{label}: {want!r} is not a sprite reference (sheet.png#index)")
            return
        if tex is None:
            problem(name, "model", "content-author", f"{label}: the model draws nothing there")
            return
        if isinstance(ref, str):
            if alpha is not None:
                if why := derived_problem(mod, tex, ref, alpha):
                    problem(name, "texture", "asset-smith", f"{label}: {why}")
            elif tex != ref:
                problem(name, "texture", "content-author", f"{label} is {tex}; the original uses vanilla's {ref}")
            return
        if not tex.startswith("minecraft:") and is_replaced_tex(tex):
            return  # deliberately replaced with our own asset (planning/replaced-assets.json)
        if ref["index"] is None:
            whole, ours = mod.sheets.sheet(ref["sheet"], None), mod.whole_texture(tex)
            if whole is None:
                problem(name, "contract", "asset-smith", f"{label}: no {ref['sheet']} in the archives of asset-map.json")
            elif ours is None or ours[:2] != whole[:2] or any(p != q and (p[3] or q[3]) for p, q in zip(ours[2], whole[2])):
                problem(name, "texture", "asset-smith", f"{label}: {tex} is not {ref['sheet']}")
            return
        original = mod.sheets.sprite(ref)
        where = f"sprite {ref['index']} of {ref['sheet']}"
        if original is None:
            problem(name, "contract", "asset-smith", f"{label}: no {ref['sheet']} in the archives of asset-map.json")
            return
        if tex.startswith("minecraft:"):
            problem(name, "texture", "content-author", f"{label} is vanilla's {tex}; the original is {where}")
            return
        pixels = mod.texture_pixels(tex)
        if pixels is None:
            problem(name, "texture", "asset-smith", f"{label}: {tex} has no texture file; the original is {where}")
        elif not same(pixels, original):
            got = mod.sheets.which(ref, pixels)
            really = f"; that file is sprite {got} of the sheet (swapped?)" if got is not None else ""
            problem(name, "texture", "asset-smith", f"{label}: {tex} is not {where}{really}")

    def check_any(name: str, label: str, texs: list, refs: list, alpha: int | None = None) -> None:
        """Fine when one of the textures drawn there is one of the sprites; else the first problem."""
        first = None
        for tex in texs:
            for ref in refs:
                mark = len(problems)
                check_face(name, label, tex, ref, alpha)
                if len(problems) == mark:
                    return
                first = first or problems[mark]
                del problems[mark:]
        if first:
            problems.append(first)

    for name, ref in unused_tiles(mod):
        problem(name, "texture", "asset-smith",
                f"{ref} is an empty tile of the original's sheet: the sprite number is wrong; read it from the renderer's Java")

    for names in stock_screens(mod):
        problem(names[0], "screen", "asset-smith",
                f"{len(names)} screens are the same picture ({', '.join(names)}): draw each from its own slots and "
                f"bars in mods/{mod_id}/art/gui.json (make art MOD={mod_id})")

    # Guard against fake diagonal-dot / generic-GUI bulk asset scripts.
    bad_art_methods = {"procedural palette-matched", "procedural buildrust ui", "procedural minecraft gui", "procedural fuel strip", "procedural-quantized"}
    amap_path = ROOT / "mods" / mod_id / "asset-map.json"
    if amap_path.is_file():
        try:
            amap_data = json.loads(amap_path.read_text(encoding="utf-8"))
            bad_entries = [
                e.get("out", "?") for e in amap_data.get("generated", [])
                if isinstance(e, dict) and (e.get("method") or e.get("palette")) in bad_art_methods
            ]
            if bad_entries:
                problem(mod_id, "asset", "asset-smith",
                        f"{len(bad_entries)} texture(s) use banned traced/generic procedural output "
                        f"(e.g. {bad_entries[0]}): redraw from scratch via scripts/gui_art.py or scripts/art.py")
        except Exception:
            pass

    # Guard against broken torch/marker block models (fat collision-box cubes or missing explicit UVs).
    models_root = mod.assets / "models" / "block"
    if models_root.is_dir():
        for mp in sorted(models_root.rglob("*.json")):
            rel_m = mp.relative_to(models_root).as_posix().lower()
            if not ("torch" in rel_m or "marker" in rel_m) or "gate" in rel_m:
                continue
            try:
                mdata = json.loads(mp.read_text(encoding="utf-8"))
            except Exception:
                continue
            elems = mdata.get("elements") or []
            if len(elems) == 1:
                f, t = elems[0].get("from") or [0, 0, 0], elems[0].get("to") or [0, 0, 0]
                dims = sorted([abs(t[0] - f[0]), abs(t[1] - f[1]), abs(t[2] - f[2])])
                if dims[0] > 2.5 and dims[1] > 2.5:
                    problem(mp.stem, "model", "content-author",
                            f"{rel_m}: torch/marker uses a fat {dims[0]:.1f}x{dims[1]:.1f} bounding box; "
                            "use 2px vanilla torch geometry with 1:1 UVs")
            for el in elems:
                f, t = el.get("from") or [0, 0, 0], el.get("to") or [0, 0, 0]
                if min(abs(t[0] - f[0]), abs(t[1] - f[1]), abs(t[2] - f[2])) <= 4.0:
                    faces_d = el.get("faces") or {}
                    if faces_d and any("uv" not in fv for fv in faces_d.values() if isinstance(fv, dict)):
                        problem(mp.stem, "model", "content-author",
                                f"{rel_m}: thin torch/marker element is missing explicit 'uv' coordinates")
                        break

    required_block = ("shape", "facing", "gui")
    for name, entry in sorted(blocks.items()):
        if name not in port_blocks:
            continue
        lacking = [k for k in required_block if k not in entry and not (k == "shape" and "shape_by_facing" in entry)] + ([] if "faces" in entry else ["faces"])
        if lacking:
            problem(name, "contract", "content-author",
                    f"planning/mods/{mod_id}.contract/{name}.json lacks " + ", ".join(lacking) + " (read them from the Java)")
        if name in from_fluids:
            continue
        blockstate = mod.json(mod.assets / "blockstates" / f"{name}.json")
        # As /setblock places it: a torch stands on the floor, not on the north side of a wall.
        placed = (mod.json(mod.data / "block" / f"{name}.json").get("default_state") or {}).get("facing", "north")
        variant = default_variant(blockstate, placed)
        if not variant or "model" not in variant:
            problem(name, "model", "content-author", "no blockstate model")
            continue
        resolved = mod.model(variant["model"])
        if resolved is None:
            problem(name, "model", "content-author",
                    f"{variant['model']}: a vanilla or unknown model; give the block its own model (the original's shape and sprites)")
            continue
        faces, textures, shape = resolved
        declared = declared_shape(mod.json(mod.data / "block" / f"{name}.json"))
        y_rot = int(variant.get("y", 0))

        def world_textures(direction: str) -> list[str]:
            model_dir = direction
            if direction in HORIZONTAL:
                model_dir = HORIZONTAL[(HORIZONTAL.index(direction) - y_rot // 90) % 4]
            got = faces.get(model_dir)
            refs = got if isinstance(got, list) else ([got] if got else [])
            return [mod.resolve(r, textures) for r in refs] or other_parts(direction)

        def other_parts(direction: str) -> list[str]:
            """A multipart block's face that its first part lacks, from the other parts its default state shows."""
            state = mod.json(mod.data / "block" / f"{name}.json").get("default_state") or {}
            found = []
            for part in (blockstate.get("multipart") or [])[1:]:
                when, apply = part.get("when") or {}, part.get("apply")
                if not isinstance(apply, dict) or not all(
                        isinstance(v, str) and str(state.get(k)) in v.split("|") for k, v in when.items()):
                    continue
                shown = mod.model(apply.get("model", ""))
                if shown is None:
                    continue
                turned = direction
                if direction in HORIZONTAL:
                    turned = HORIZONTAL[(HORIZONTAL.index(direction) - int(apply.get("y", 0)) // 90) % 4]
                got = shown[0].get(turned)
                found += [mod.resolve(r, shown[1]) for r in (got if isinstance(got, list) else [got] if got else [])]
            return found

        want_faces = entry.get("faces")
        if isinstance(want_faces, dict):
            given: dict[str, object] = {}
            for key, ref in want_faces.items():
                for d in FACE_DIRS.get(key, ()):
                    given[d] = ref
            for key in ("side", "all"):
                if key in want_faces:
                    for d in (HORIZONTAL if key == "side" else DIRS):
                        given.setdefault(d, want_faces[key])
            for d, ref in given.items():
                check_any(name, f"face {d}", world_textures(d) or [None], [ref], entry.get("face_alpha"))
        by_facing = entry.get("shape_by_facing") or {}
        for facing, box in by_facing.items():
            variant_f = default_variant(blockstate, facing)
            got = mod.model(variant_f["model"]) if variant_f and "model" in variant_f else None
            if got and got[2] is not None and not same_shape(got[2], tuple(box)):
                problem(name, "shape", "content-author", f"the original's {facing} shape is {box}; the model is {got[2]}")
        want_shape = None if by_facing else entry.get("shape")
        if want_shape is not None and shape is not None:
            if want_shape == "full":
                want_shape = CUBE
            if isinstance(want_shape, list):
                want_shape = tuple(want_shape)
            if isinstance(want_shape, tuple) and declared and same_shape(declared, want_shape):
                pass
            elif want_shape != shape if isinstance(want_shape, str) or isinstance(shape, str) \
                    else not same_shape(shape, want_shape):
                drawn = "a full cube" if shape == CUBE else shape
                problem(name, "shape", "content-author", f"the original's shape is {list(want_shape) if isinstance(want_shape, tuple) else want_shape}; the model is {drawn}")
        if entry.get("facing") in ("horizontal", "all") and not turns(blockstate):
            problem(name, "facing", "content-author",
                    "the original turns to face the player; the blockstate does not turn the model (facing=... variants with y/x)")

    for name, entry in sorted(items.items()):
        if name not in port_items:
            continue
        lacking = [k for k in ("sprite", "max_stack") if k not in entry]
        if lacking:
            problem(name, "contract", "content-author",
                    f"planning/mods/{mod_id}.contract/{name}.json lacks " + ", ".join(lacking) + " (read them from the Java)")
        item = mod.json(mod.data / "item" / f"{name}.json")
        if name in from_fluids and not item:  # an item file of ours is no bucket
            item = {"max_stack_size": 1}
        if "max_stack" in entry and item.get("max_stack_size", None) not in (entry["max_stack"],) \
                and not (entry["max_stack"] == 64 and "max_stack_size" not in item):
            problem(name, "item", "content-author",
                    f"stacks to {entry['max_stack']} in the original; max_stack_size is {item.get('max_stack_size', 'the template default')}")
        want_damage = entry.get("durability")
        got_damage = (item.get("components") or {}).get("minecraft:max_damage")
        if want_damage and got_damage != want_damage:
            problem(name, "item", "content-author", f"durability {want_damage} in the original; minecraft:max_damage is {got_damage}")
        if "sprite" in entry:
            definition = mod.json(mod.assets / "items" / f"{name}.json")
            model_ref = json.dumps(definition)
            refs = re.findall(r'"model":\s*"([^"]+)"', model_ref)
            texture = sheet = None
            for ref in refs:
                ns, _, rel = ref.partition(":")
                model = mod.json(mod.assets / "models" / f"{rel}.json") if ns == mod_id else {}
                layer = (model.get("textures") or {}).get("layer0")
                if layer:
                    texture = layer
                    break
                if model.get("parent", "").startswith(f"{mod_id}:block/"):
                    texture = "block model"
                    break
                # An item drawn as a 3D model: its sprite is the whole sheet that all its boxes are drawn from. Not
                # when another of its models is a flat icon: then the 3D one is only how it looks in the hand.
                drawn = {(model.get("textures") or {}).get(f["texture"].lstrip("#"))
                         for e in model.get("elements") or [] for f in e["faces"].values()}
                if len(drawn) == 1:
                    sheet = sheet or drawn.pop()
            if sheet and texture in (None, "block model"):
                texture = sheet
            if texture == "block model":
                continue  # a block item drawn as its block: the block's faces are checked above
            sprites = entry["sprite"] if isinstance(entry["sprite"], list) else [entry["sprite"]]
            check_any(name, "icon", [texture], sprites)
    for owner_id, kind, owner, why in look_checks.problems(mod_id, {n: b for n, b in blocks.items() if n in port_blocks}, scenarios):
        problem(owner_id, kind, owner, why)
    for owner_id, kind, owner, why in crack_checks.problems(mod_id, blocks, items, scenarios):
        problem(owner_id, kind, owner, why)
    hook_problems: list[dict] = []
    mixin_dir = ROOT / "mods" / mod_id / "native" / "mixins" / mod_id
    ticks_reg = mixin_dir / "block_entity_ticks.rs"
    ticks_impl = mixin_dir / "tick.rs"
    if ticks_reg.is_file() and ticks_impl.is_file():
        reg_text = ticks_reg.read_text(encoding="utf-8", errors="replace")
        impl_text = ticks_impl.read_text(encoding="utf-8", errors="replace")
        prefix = f'"{mod_id}:'
        for name in sorted(set(re.findall(rf'"{re.escape(mod_id)}:([a-z0-9_]+)"', reg_text))):
            if f"{prefix}{name}\"" not in impl_text:
                hook_problems.append({
                    "for": f"{mod_id}:{name}",
                    "kind": "hook",
                    "owner": "hook-engineer",
                    "why": (f"registered in native/mixins/{mod_id}/block_entity_ticks.rs but has no handler "
                            f"in tick.rs (falls through to _ => {{}}); wire it to mods/{mod_id}/src/"),
                })
    use_on = mixin_dir / "use_item_on.rs"
    if use_on.is_file():
        use_text = use_on.read_text(encoding="utf-8", errors="replace")
        for pat, body in re.findall(r'((?:"[^"]+"\s*\|\s*)*"[^"]+")\s*=>\s*\{([^}]*)\}', use_text):
            cleaned = re.sub(r'//[^\n]*', '', body).strip().rstrip(';').strip()
            if cleaned == "*claimed = true":
                for name in sorted(set(re.findall(rf'"{re.escape(mod_id)}:([a-z0-9_]+)"', pat))):
                    hook_problems.append({
                        "for": f"{mod_id}:{name}",
                        "kind": "hook",
                        "owner": "hook-engineer",
                        "why": (f"stub handler in native/mixins/{mod_id}/use_item_on.rs only sets "
                                f"*claimed = true without performing the item action; wire it to mods/{mod_id}/src/"),
                    })
    return hook_problems + problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--mod")
    parser.add_argument("--json", action="store_true", help="The problems as JSON (make fleet-contract files them)")
    parser.add_argument("--contract", type=Path, help="Another contract file (default planning/mods/<id>.features.json)")
    parser.add_argument("--owner", help="Only the problems this role fixes (content-author, asset-smith, ...)")
    parser.add_argument("--limit", type=int, default=40, help="Problems printed at most (0: all; default 40)")
    parser.add_argument("--schema", action="store_true", help="Print the contract file's format and stop")
    args = parser.parse_args()
    if args.schema:
        skill = ROOT / ".agents" / "skills" / "mod-spec" / "SKILL.md"
        text = skill.read_text(encoding="utf-8")
        start = text.find("## Outline file and contracts")
        end = text.find("## Tickets")
        print(text[start:end if end > start else None].strip())
        return 0
    if not args.mod:
        parser.error("--mod is required (or --schema)")
    found = check(args.mod, args.contract)
    if args.owner:
        found = [p for p in found if p.get("owner") == args.owner]
    if args.json:
        print(json.dumps(found, indent=1))
    else:
        shown = found if not args.limit else found[:args.limit]
        for p in shown:
            print(f"{p['for']}: [{p['kind']} -> {p['owner']}] {p['why']}")
        if len(shown) < len(found):
            print(f"... {len(found) - len(shown)} more (VERBOSE=1 shows all; OWNER=<role> shows one role's).")
        contract = load_contract(args.mod, args.contract or ROOT / "planning" / "mods" / f"{args.mod}.features.json") or {}
        notes = [(sc.get("name", "?"), why) for sc in contract.get("scenarios", []) for why in misplayed_steps(sc)]
        if notes and args.owner in (None, "test-smith"):
            print(f"NOTE: {len(notes)} step(s) in {len({n for n, _ in notes})} scenario(s) may not play as they read; look here first "
                  "when one fails though the mod seems right" + ("" if not args.limit else " (VERBOSE=1 shows all)") + ":")
            for name, why in notes if not args.limit else notes[:3]:
                print(f"  {name!r} {why}")
        who = f" for {args.owner}" if args.owner else ""
        print(f"{len(found)} contract problem(s){who} in {args.mod}." if found else f"{args.mod} matches its contract{who} (files only; the harness plays its scenarios).")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
=======
#!/usr/bin/env python3
"""Check a mod against its contract: what the original is, block by block and item by item.

The spec-writer's outline (planning/mods/<id>.features.json) lists every block and item with the
attributes a player must find (a solar panel generates in daylight and stores energy). The agent that
ports a block or item writes its contract file, planning/mods/<id>.contract/<name>.json, from the
original's Java: its shape, whether it turns to face the player, the original sprite on each face and
its GUI's slots, or an item's sprite, stack size and durability, and a scenario testing each outlined
attribute (the mod-spec skill has the format). This script compares what the port draws with the
original's own pixels, and holds every untested attribute as a blocker.

Static checks (make contract-check, and make check-mods COMPLETE=1):
  - every block and item of the mod has a complete contract entry, and every entry is in the mod;
  - every attribute the outline gives a block or item is covered by a scenario ("covers");
  - each face's texture, after the blockstate's rotation and the model's parents, is the original's
    sprite pixel for pixel (a vanilla texture, the top on every side, or a swapped sprite fails, and
    the message names the sprite the texture really is);
  - the model's shape is the original's (a full cube for a 2-pixel gate fails), and a block that turns
    to face the player has a blockstate that turns its model;
  - each item's icon is its sprite, its stack size and durability are the original's.
The GUI slots and scenarios are checked live by scripts/e2e_harness.py.

Usage:
  make contract-check MOD=<id>            the problems, one a line (at most 40; VERBOSE=1 all)
  make contract-check MOD=<id> OWNER=<role>   only that role's
  make contract-check SCHEMA=1            the contract file's format
  python3 scripts/contract_check.py --mod <id> [--json]
"""

from __future__ import annotations

import argparse
import io
import json
import re
import sys
import zipfile
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import atlas_sprites  # noqa: E402
import checkout  # noqa: E402
from art import read_png  # noqa: E402

DIRS = ("north", "east", "south", "west", "up", "down")
HORIZONTAL = ("north", "east", "south", "west")
# Contract face names -> model directions, for the block as placed facing north (vanilla's front is north).
FACE_DIRS = {"top": ("up",), "bottom": ("down",), "front": ("north",), "back": ("south",),
             "left": ("west",), "right": ("east",), "end": ("up", "down")}
# Vanilla parents a mod model may use: their faces' texture variables, and their shape.
CUBE = (0, 0, 0, 16, 16, 16)
VANILLA_PARENTS = {
    "block/cube_all": ({d: "#all" for d in DIRS}, CUBE),
    "block/leaves": ({d: "#all" for d in DIRS}, CUBE),
    "block/cube_mirrored_all": ({d: "#all" for d in DIRS}, CUBE),
    "block/cube": ({d: f"#{d}" for d in DIRS}, CUBE),
    "block/cube_column": ({**{d: "#side" for d in HORIZONTAL}, "up": "#end", "down": "#end"}, CUBE),
    "block/cube_column_horizontal": ({**{d: "#side" for d in HORIZONTAL}, "up": "#end", "down": "#end"}, CUBE),
    "block/cube_bottom_top": ({**{d: "#side" for d in HORIZONTAL}, "up": "#top", "down": "#bottom"}, CUBE),
    "block/cube_top": ({**{d: "#side" for d in HORIZONTAL}, "up": "#top", "down": "#side"}, CUBE),
    "block/orientable": ({"north": "#front", "east": "#side", "south": "#side", "west": "#side",
                          "up": "#top", "down": "#top"}, CUBE),
    "block/orientable_with_bottom": ({"north": "#front", "east": "#side", "south": "#side", "west": "#side",
                                      "up": "#top", "down": "#bottom"}, CUBE),
    **{f"block/door_{half}_{hinge}{opened}": ({d: "#top" if half == "top" else "#bottom" for d in DIRS}, "door")
       for half in ("bottom", "top") for hinge in ("left", "right") for opened in ("", "_open")},
    # Two crossed planes: the same picture from every side.
    "block/cross": ({d: "#cross" for d in DIRS}, "cross"),
    "block/tinted_cross": ({d: "#cross" for d in DIRS}, "cross"),
    "block/crop": ({d: "#crop" for d in DIRS}, "cross"),
    "block/block": ({}, None),  # only how it is held: the model's own elements give the faces
}


class Sheets:
    """The original's sprite sheets, read from its archives (asset-map.json's source_archives)."""

    def __init__(self, mod_dir: Path, amap: dict):
        self.archives = [checkout.shared(a) for a in amap.get("source_archives", [])]
        self.size = int(amap.get("resolution", 16))

    @lru_cache(maxsize=None)
    def sheet(self, sheet: str, archive: str | None) -> tuple[int, int, list] | None:
        for path in self.archives:
            if archive and path.stem != archive or not path.is_file():
                continue
            with zipfile.ZipFile(path) as z:
                names = [n for n in z.namelist() if n == sheet.lstrip("/") or n.endswith("/" + sheet.lstrip("/"))]
                if names:
                    return png_bytes(z.read(names[0]))
        return None

    def sprite(self, ref: dict) -> list | None:
        got = self.sheet(ref["sheet"], ref.get("archive"))
        if got is None:
            return None
        width, _, px = got
        size = width // 16  # legacy sheets are 16 sprites a row
        col, row = ref["index"] % 16, ref["index"] // 16
        return [px[(row * size + y) * width + col * size + x] for y in range(size) for x in range(size)]

    def which(self, ref: dict, pixels: list) -> int | None:
        """The index of the sprite on ref's sheet that these pixels are, if any."""
        for index in range(256):
            if same(self.sprite({**ref, "index": index}) or [], pixels):
                return index
        return None


def png_bytes(data: bytes) -> tuple[int, int, list]:
    class Blob:
        def read_bytes(self):
            return data

        def __str__(self):
            return "<archive png>"
    return read_png(Blob())  # type: ignore[arg-type]


def same(a: list, b: list) -> bool:
    """Equal sprites, at any resolution (nearest-neighbour), with fully transparent pixels equal."""
    if not a or not b:
        return False
    sa, sb = int(len(a) ** 0.5), int(len(b) ** 0.5)
    if sa * sa != len(a) or sb * sb != len(b):
        return False
    n = min(sa, sb)
    for y in range(n):
        for x in range(n):
            p = a[(y * sa // n) * sa + x * sa // n]
            q = b[(y * sb // n) * sb + x * sb // n]
            if p[3] == 0 and q[3] == 0:
                continue
            if p != q:
                return False
    return True


def parse_ref(ref: object) -> dict | str | None:
    """A sprite reference: "sheet.png#index" or {"sheet", "index", "archive"?}; "minecraft:..." is a
    vanilla texture the original reused (the port must use the same one)."""
    if isinstance(ref, dict) and "sheet" in ref and "index" in ref:
        return {"sheet": ref["sheet"], "index": int(ref["index"]), "archive": ref.get("archive")}
    if isinstance(ref, str):
        if ref.startswith("minecraft:"):
            return ref
        m = re.fullmatch(r"(?:(\w+):)?(.+\.png)#(\d+)", ref)
        if m:
            return {"sheet": m.group(2), "index": int(m.group(3)), "archive": m.group(1)}
        if re.fullmatch(r"[^#]+\.png", ref):  # a model's own texture, compared whole
            return {"sheet": ref, "index": None, "archive": None}
    return None


def rotate_box(box: tuple, x_rot: int, y_rot: int) -> tuple:
    x1, y1, z1, x2, y2, z2 = box
    for _ in range((x_rot // 90) % 4):  # about the x axis
        y1, z1, y2, z2 = 16 - z2, y1, 16 - z1, y2
    for _ in range((y_rot // 90) % 4):  # about the y axis, clockwise seen from above
        x1, z1, x2, z2 = 16 - z2, x1, 16 - z1, x2
    return (min(x1, x2), min(y1, y2), min(z1, z2), max(x1, x2), max(y1, y2), max(z1, z2))


def same_shape(model: tuple, contract: tuple) -> bool:
    """The same box in some orientation (a plate on the floor or on a wall is one shape)."""
    if isinstance(contract, str) or isinstance(model, str):  # "cross" is no box
        return contract == model
    return any(rotate_box(contract, x, y) == model for x in (0, 90, 180, 270) for y in (0, 90, 180, 270))


class Mod:
    def __init__(self, mod_id: str):
        self.id = mod_id
        self.dir = ROOT / "mods" / mod_id
        self.assets = self.dir / "content" / "assets" / mod_id
        self.data = self.dir / "content" / "data" / mod_id / "horizon"
        amap_path = self.dir / "asset-map.json"
        self.amap = json.loads(amap_path.read_text(encoding="utf-8")) if amap_path.is_file() else {}
        self.sheets = Sheets(self.dir, self.amap)
        self.made, _ = atlas_sprites.read(self.dir)  # what is wrong there, check-mods says

    def json(self, path: Path) -> dict:
        try:
            return json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return {}

    def model(self, ref: str, depth: int = 0) -> tuple[dict, dict, object] | None:
        """(face direction -> texture ref, texture variables, shape) of a model with its parents;
        shape is a box in pixels, "cross", or None when unknown. None for a vanilla model."""
        ns, _, rel = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
        if ns == "minecraft":
            if rel in VANILLA_PARENTS:
                faces, shape = VANILLA_PARENTS[rel]
                return dict(faces), {}, shape
            return None
        data = self.json(self.assets / "models" / f"{rel}.json")
        if not data or depth > 8:
            return None
        faces, textures, shape = {}, {}, None
        if isinstance(data.get("parent"), str):
            parent = self.model(data["parent"], depth + 1)
            if parent is None:
                return None
            faces, textures, shape = parent
        textures = {**textures, **data.get("textures", {})}
        if data.get("elements"):
            faces, boxes = {}, []
            for el in data["elements"]:
                f, t = el.get("from", [0, 0, 0]), el.get("to", [16, 16, 16])
                boxes.append((*f, *t))
                for d, face in el.get("faces", {}).items():
                    faces.setdefault(d, [])
                    faces[d] = faces[d] + [face.get("texture", "")]
            shape = tuple(round(v, 2) for v in (min(b[0] for b in boxes), min(b[1] for b in boxes), min(b[2] for b in boxes),
                                             max(b[3] for b in boxes), max(b[4] for b in boxes), max(b[5] for b in boxes)))
        return faces, textures, shape

    def resolve(self, value: str, textures: dict) -> str:
        for _ in range(10):
            if not value.startswith("#"):
                return value
            value = textures.get(value[1:], value)
        return value

    def whole_texture(self, ref: str) -> tuple[int, int, list] | None:
        ns, _, rel = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
        path = self.assets / "textures" / f"{rel}.png"
        return read_png(path) if ns == self.id and path.is_file() else None

    def texture_pixels(self, ref: str) -> list | None:
        got = self.whole_texture(ref)
        return got and got[2][: got[0] * got[0]]  # an animated strip's first frame


def vanilla_texture(ref: str) -> tuple[int, int, list] | None:
    """A texture of Minecraft's own (`minecraft:block/obsidian`), from the harness's prepared resources, else None."""
    ns, _, rel = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
    for root in (ROOT, checkout.MAIN):  # a worktree may have a target/e2e of its own without resources
        for path in sorted(root.glob(f"target/e2e/source/*/.local/horizon-client/*/assets/{ns}/textures/{rel}.png")):
            return read_png(path)
    return None


def derived_problem(mod: "Mod", tex: str, ref: str, alpha: int) -> str | None:
    """Why `tex` is not vanilla's `ref` drawn at `alpha` (0-255), which the original's renderer blends; None when it is.
    Every pixel vanilla draws must have its exact colour and that alpha. Without prepared resources there is no
    vanilla texture to compare with: then asset-map.json must say it was made from it."""
    if entry := mod.made.get(tex):  # made while the game loads, from the player's own textures
        if (entry["texture"], entry["alpha"]) != (ref, alpha):
            return f"{tex} is made from {entry['texture']} at alpha {entry['alpha']}; the original draws {ref} at {alpha} of 255"
        return None
    ours = mod.whole_texture(tex)
    if ours is None:
        return f"{tex} is no texture of this mod; the original draws vanilla's {ref} at alpha {alpha} of 255"
    theirs = vanilla_texture(ref)
    if theirs is None:
        if any(p[3] not in (0, alpha) for p in ours[2]) or not any(p[3] for p in ours[2]):
            return f"{tex} is not at alpha {alpha} of 255, as the original draws vanilla's {ref}"
        rel = f"textures/{tex.partition(':')[2]}.png"
        made = [c for c in mod.amap.get("copies", []) if str(c.get("out", "")).endswith(rel)]
        if not any(str(c.get("derived_from", "")).split(" ")[0] == ref for c in made):
            return f"asset-map.json does not say {tex} is derived_from {ref}"
        return None
    if ours[:2] != theirs[:2]:
        return f"{tex} is {ours[0]}x{ours[1]}; vanilla's {ref} is {theirs[0]}x{theirs[1]}"
    want = [(*q[:3], round(q[3] * alpha / 255)) for q in theirs[2]]
    if any(tuple(p) != q and (p[3] or q[3]) for p, q in zip(ours[2], want)):
        return f"{tex} is not vanilla's {ref} at alpha {alpha} of 255"
    return None


# What eloraam's sheets hold where no sprite is.
UNUSED_TILE = (214, 127, 255)


def unused_tiles(mod: "Mod") -> list[tuple[str, str]]:
    """Models that draw a sprite number the original's sheet leaves empty, with that texture."""
    found, blank = [], {}
    for kind in ("block", "item"):
        for path in sorted((mod.assets / "models" / kind).glob("*.json")):
            if not path.is_file():
                continue
            for ref in {r for r in mod.json(path).get("textures", {}).values() if isinstance(r, str)}:
                if ref not in blank:
                    pixels = mod.texture_pixels(ref)
                    blank[ref] = bool(pixels) and all(tuple(p[:3]) == UNUSED_TILE for p in pixels)
                if blank[ref]:
                    found.append((path.stem, ref))
    return found


def stock_screens(mod: "Mod") -> list[list[str]]:
    """Groups of screen textures that are one and the same picture: a stock panel fits none of their slots.
    Pictures no code draws are left out: `unused` in the mod's art/gui.json."""
    unused = mod.json(ROOT / "mods" / mod.id / "art" / "gui.json").get("unused", [])
    same = {}
    for path in sorted((mod.assets / "textures" / "gui").rglob("*.png")):
        if path.stem in unused:
            continue
        width, height, pixels = read_png(path)
        same.setdefault((width, height, tuple(map(tuple, pixels))), []).append(path.stem)
    return [names for names in same.values() if len(names) > 1]


def declared_shape(block: dict) -> tuple | None:
    """The outline the block's own data gives its default state: the game uses that, not the model."""
    shapes = block.get("shapes") or {}
    state = {"facing": "up", **(block.get("default_state") or {})}  # put on the floor, unless it says otherwise
    key = ",".join(str(state.get(p)) for p in shapes.get("properties") or [shapes.get("property")])
    boxes = shapes.get("values", {}).get(key) or shapes.get("default")
    if not boxes:
        return None
    return tuple(round(pick(b[i] for b in boxes) * 16, 4) for i, pick in enumerate((min,) * 3 + (max,) * 3))


def default_variant(blockstate: dict, facing: str = "north") -> dict | None:
    """The variant a block placed facing `facing` (or with no state) shows."""
    variants = blockstate.get("variants")
    if isinstance(variants, dict) and variants:
        def pick(v):
            return v[0] if isinstance(v, list) else v
        for key, v in variants.items():
            if f"facing={facing}" in key.split(","):
                return pick(v)
        return pick(next(iter(variants.values())))
    parts = blockstate.get("multipart")
    if isinstance(parts, list) and parts:
        return parts[0].get("apply") if isinstance(parts[0].get("apply"), dict) else parts[0].get("apply", [None])[0]
    return None


def turns(blockstate: dict) -> bool:
    """Whether the blockstate turns the model with the block's facing."""
    variants = blockstate.get("variants") or {}
    shown = {}  # what each facing shows: a turned model, or a model of its own (a torch on each wall)
    for k, v in variants.items():
        for part in k.split(","):
            if part.startswith("facing="):
                v = v[0] if isinstance(v, list) else v
                shown.setdefault(part, (v.get("y", 0), v.get("model")))
    if len({y for y, _ in shown.values()}) > 1 or 1 < len(shown) == len(set(shown.values())):
        return True
    return any("facing" in json.dumps(p.get("when", {})) for p in blockstate.get("multipart", []))


ACTING = ("interact", "use", "command", "wait", "ctl", "reload_chunk", "give", "equip", "hold", "use_item",
          "key", "tp", "look", "summon", "attack", "interact_entity", "damage", "fall", "jump_height",
          "walk_speed", "insert", "click_slot", "click_at", "place", "craft", "smelt", "state", "attribute", "blocks",
          "build", "break", "remove", "data", "photo", "relog", "settings", "block_tag", "resource_pack")
OBSERVING = ("expect_message", "expect_data", "expect", "expect_value", "expect_item", "expect_entity",
             "expect_container", "expect_slot", "expect_blocks", "expect_effect", "expect_photo")


def vanilla_registry() -> dict:
    """Minecraft 26.4.1's own ids ({"items": set, "blocks": set, "item_tags": {tag: [ids]}, ...}), read from the
    prepared game resources on this machine (command-registries.json and data/minecraft/tags), never
    committed: they are Mojang's. Empty when none are prepared here (./setup.sh makes them)."""
    return _vanilla_registry()


@lru_cache(maxsize=1)
def _vanilla_registry() -> dict:
    roots = [
        checkout.shared("horizon") / ".local" / "horizon-client" / "26.4.1",
    ]
    roots += sorted(checkout.shared("target/e2e/source").glob("*/.local/horizon-client/26.*"),
                    key=lambda p: p.stat().st_mtime, reverse=True)
    for root in roots:
        reg = root / "command-registries.json"
        if not reg.is_file():
            continue
        try:
            data = json.loads(reg.read_text(encoding="utf-8"))
        except ValueError:
            continue
        tags: dict[str, list] = {}
        for kind in ("item", "block"):
            for f in (root / "data" / "minecraft" / "tags" / kind).rglob("*.json"):
                try:
                    values = json.loads(f.read_text(encoding="utf-8")).get("values", [])
                except ValueError:
                    continue
                rel = f.relative_to(root / "data" / "minecraft" / "tags" / kind).with_suffix("").as_posix()
                tags.setdefault(f"{kind}:minecraft:{rel}", [v if isinstance(v, str) else v.get("id", "") for v in values])
        return {"root": str(root), "items": set(data.get("items", [])), "blocks": set(data.get("blocks", {})),
                "entity_types": set(data.get("entity_types", [])), "attributes": set(data.get("attributes", [])),
                "tags": tags}
    return {}


# Words a port spells differently from vanilla for the same thing (IC2's "ingotCopper", "oreTin").
_SPELLINGS = {"ingots": "ingot", "dusts": "dust", "ores": "ore", "nuggets": "nugget", "blocks": "block",
              "gems": "gem", "planks": "planks", "logs": "log", "wood": "log"}


def vanilla_twin(name: str, vanilla: dict) -> str | None:
    """The vanilla item or block a port's `name` duplicates (copper_ingot, ingot_copper, copperIngot,
    block_of_copper -> minecraft:copper_ingot / minecraft:copper_block), or None."""
    if not vanilla:
        return None
    snake = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower().strip("_")
    words = [_SPELLINGS.get(w, w) for w in snake.split("_") if w and w not in ("of", "the")]
    known = vanilla.get("items", set()) | vanilla.get("blocks", set())
    candidates = {"_".join(words), "_".join(reversed(words))}
    if len(words) == 2:
        candidates |= {f"{words[1]}_{words[0]}"}
    for c in sorted(candidates):
        if f"minecraft:{c}" in known:
            return f"minecraft:{c}"
    return None


def _block_id(block) -> str:
    """`minecraft:oak_log[axis=x]` -> `oak_log`."""
    return re.split(r"[\[{]", str(block))[0].removeprefix("minecraft:")


def misplayed_steps(sc: dict) -> list[str]:
    """Steps the harness may play differently from how they read: the place to look first when a scenario fails
    though the mod seems right. Notes, not problems: many play as meant."""
    import e2e_probes
    width, depth, _ = e2e_probes.scenario_area(sc)
    x_end, z_end = width - 3, max(3, depth - 3)
    out = []
    for i, st in enumerate(sc.get("steps", [])):
        spots = {"setblock": st.get("setblock"), "tp": st.get("tp"), "summon": st.get("at") if "summon" in st else None}
        for kind, at in spots.items():
            if not isinstance(at, list) or len(at) < 3 or not all(isinstance(v, (int, float)) for v in at[:3]):
                continue
            x, _, z = at[:3]
            if kind != "setblock" and (x % 1 == 0.5 or z % 1 == 0.5):
                out.append(f"step {i}: {kind} at {at[:3]} is a block's edge: the harness adds 0.5 to x and z itself")
            if kind != "tp" and not (-2 <= x <= x_end and -2 <= z <= z_end):
                out.append(f"step {i}: {kind} at {at[:3]} is off the plot's floor (x -2..{x_end}, z -2..{z_end}): give a larger \"area\"")
        text = json.dumps(st)
        if "if items entity @e" in text and "Test failed" in text and "No entity" not in text:
            out.append(f"step {i}: with no such entity the command answers \"No entity was found\", not \"Test failed\"")
    return out


def vacuous_scenario(sc: dict) -> str:
    """Why a scenario above level 1 proves nothing, or "". Level 1 is placement and may only place.

    A scenario that places the block and expects the block there passes for a block that does nothing
    (the alloy furnace that never smelts, the machine that ignores the meter). A function, interaction,
    persistence or sides test must act on the block (interact, use, command, wait, ctl, reload_chunk) and
    then read something the action changes: a chat line, block data, a ctl reply, or a block state."""
    if int(sc.get("level") or 0) < 2:
        return ""
    steps = sc.get("steps", [])
    kinds = {k for st in steps for k in st}
    if not kinds & set(ACTING):
        return "no step acts on the block (only setblock and expect_block)"
    state_check = any(isinstance(st.get("expect_block"), list) and len(st["expect_block"]) > 4
                      or (isinstance(st.get("expect_block"), list) and len(st["expect_block"]) == 4
                          and "[" in str(st["expect_block"][3])) for st in steps)
    # A block found other than the steps set there: it moved (a piston), broke, grew or was turned into another.
    stood: dict[tuple, str] = {}
    for st in steps:
        if isinstance(st.get("setblock"), list) and len(st["setblock"]) > 3:
            stood[tuple(st["setblock"][:3])] = _block_id(st["setblock"][3])
        want = st.get("expect_block")
        if isinstance(want, list) and len(want) > 3 and _block_id(want[3]) != stood.get(tuple(want[:3]), "air"):
            state_check = True
    if not (kinds & set(OBSERVING)) and not state_check:
        return "nothing it reads (expect_message, expect_data, ctl expect or a block-state expect_block) can change when the block works"
    for st in steps:
        for k in ("expect_message", "expect_data"):
            if st.get(k) in ("", ".*", ".+"):
                return f"{k} matches anything"
    # Acting on air: a use or interact on a spot no step put a block on (the floor, dy -1, is stone).
    placed: set[tuple] = set()
    anything = False
    for st in steps:
        if isinstance(st.get("setblock"), list):
            placed.add(tuple(st["setblock"][:3]))
        if "build" in st or "place" in st or re.search(r"\b(?:fill|setblock|place|clone)\b", f"{st.get('command', '')} {st.get('ctl', '')}"):
            anything = True
        target = st.get("on") if "use" in st else st.get("interact")
        if (isinstance(target, list) and len(target) >= 3 and not anything and tuple(target[:3]) not in placed
                and target[1] >= 0):
            return (f"it right-clicks {target}, where no step placed a block: it acts on air, which tests nothing "
                    f"(setblock what the item works on there first, or aim at the floor, dy -1)")
        if "use" in st and isinstance(target, list) and len(target) >= 3:  # a block item goes on one of its sides
            x, y, z = target[:3]
            placed |= {(x + 1, y, z), (x - 1, y, z), (x, y + 1, z), (x, y - 1, z), (x, y, z + 1), (x, y, z - 1),
                       (x, y + 2, z)}  # a door's upper half
    # Its only checks are that the player still holds the item it used: true of an item that does nothing.
    used = {str(st.get(k)).split("[")[0] for st in steps for k in ("use", "give", "hold", "equip") if st.get(k)}
    checks = [st for st in steps if set(st) & set(OBSERVING) or (isinstance(st.get("expect_block"), list))]

    def trivial(st: dict) -> bool:
        if "ctl" in st and [str(w) for w in st["ctl"]][:1] == ["inventory"]:
            return any(u and u in str(st.get("expect", "")) for u in used) or not st.get("expect")
        if "expect_item" in st:
            item, want = (st["expect_item"] + [">=1"])[:2]
            return str(item).split("[")[0] in used and str(want).replace(" ", "") in (">=1", ">0", "1")
        return False
    if checks and all(trivial(st) for st in checks):
        return (f"its only check is that the player still holds {', '.join(sorted(used))}, which is true when the item "
                "does nothing: check what using it changes (the block it works on, its durability, a reading, a drop)")
    return ""


def tab_item(entry: object) -> str:
    """The item id of a creative tab's entry: a plain id, or a stack `{"id": ..., "components": {...}}`."""
    return str(entry.get("id", "")) if isinstance(entry, dict) else str(entry)


def load_contract(mod_id: str, path: Path | None = None) -> dict | None:
    """The spec-writer's outline (planning/mods/<id>.features.json: every block and item, with the
    attributes a player must find) merged with each block's and item's own contract file,
    planning/mods/<id>.contract/<name>.json, which the agent porting it writes from the Java (its shape,
    facing, faces, GUI, sprite, stack size, and scenarios). One file each, so parallel agents never
    edit the same file. None when there is no outline."""
    path = path or ROOT / "planning" / "mods" / f"{mod_id}.features.json"
    if not path.is_file():
        return None
    contract = json.loads(path.read_text(encoding="utf-8"))
    contract.setdefault("scenarios", [])
    multiblocks = [(mb, []) for mb in contract.pop("multiblocks", [])]
    entries = {e["id"]: e for kind in ("entities", "blocks", "items") for e in contract.get(kind, []) if isinstance(e, dict)}
    for f in sorted((path.parent / f"{mod_id}.contract").glob("*.json")):
        try:
            data = json.loads(f.read_text(encoding="utf-8"))
        except ValueError as exc:
            contract.setdefault("broken", []).append(f"{f.name}: {exc}")
            continue
        for scenario in data.pop("scenarios", []):
            scenario.setdefault("for", [f.stem])
            contract["scenarios"].append(scenario)
        multiblocks += [(mb, [f.stem]) for mb in data.pop("multiblocks", [])]
        if f.stem in entries:
            entries[f.stem].update({k: v for k, v in data.items() if k not in ("id", "name", "java")})
    # A multiblock (ritual, altar, built machine, powered network) is the scenarios that test it.
    import e2e_probes  # noqa: E402  (it imports this module)
    for mb, default_for in multiblocks:
        try:
            contract["scenarios"] += e2e_probes.expand_multiblock(mb, default_for)
        except (KeyError, ValueError, TypeError) as exc:
            contract.setdefault("broken", []).append(f"multiblock {mb.get('name', '?')!r}: {exc}")
    return contract


# The harness's test levels (planning/harness.md). Level 1, placement and hitbox, the harness runs for
# every block itself; 7 is the all-mods phase.
LEVELS = {1: "placement & hitbox", 2: "item use", 3: "block function (energy, fuel, storage, GUI slots)",
          4: "interaction with other blocks", 5: "persistence (chunk reloaded from disk)",
          6: "automation & sides (hoppers, tubes, sided access)"}


def attribute(raw: object) -> tuple[str, int | None]:
    """An outline attribute: {"text": ..., "level": n} or "L<n>: text"."""
    if isinstance(raw, dict):
        return str(raw.get("text", "")), (int(raw["level"]) if str(raw.get("level", "")).isdigit() else None)
    m = re.match(r"\s*L(\d)\s*:\s*(.+)", str(raw))
    return (m.group(2).strip(), int(m.group(1))) if m else (str(raw), None)


def check(mod_id: str, path: Path | None = None) -> list[dict]:
    mod = Mod(mod_id)
    contract = load_contract(mod_id, path)
    if contract is None:
        return [{"for": mod_id, "kind": "contract", "owner": "spec-writer",
                 "why": f"planning/mods/{mod_id}.features.json (the outline) is missing"}]
    problems: list[dict] = []

    def problem(owner_id: str, kind: str, owner: str, why: str) -> None:
        problems.append({"for": f"{mod_id}:{owner_id}" if ":" not in owner_id else owner_id,
                         "kind": kind, "owner": owner, "why": why})

    blocks = {b["id"]: b for b in contract.get("blocks", [])}
    items = {i["id"]: i for i in contract.get("items", [])}
    for broken in contract.get("broken", []):
        problem(mod_id, "contract", "content-author", f"planning/mods/{mod_id}.contract/{broken}")
    # Every attribute the outline gives a block or item is a blocker until a scenario of its level tests it.
    scenarios = contract["scenarios"]
    for sc in scenarios:
        label = f"scenario {sc.get('name', '?')!r}"
        if int(sc.get("level") or 0) not in LEVELS:
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "content-author",
                    f"{label} has no test level (\"level\": 1-6: {', '.join(f'{k} {v}' for k, v in LEVELS.items())})")
        if not any(k.startswith("expect") or "expect" in st for st in sc.get("steps", []) for k in st):
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "content-author", f"{label} checks nothing (no expect step)")
        vacuous = vacuous_scenario(sc)
        if vacuous:
            problem(",".join(sc.get("for", [])) or mod_id, "scenario", "test-smith", f"{label} (level {sc.get('level')}) is "
                    f"a placeholder: {vacuous}. It passes for a block that does nothing, so it proves nothing about "
                    f"{'; '.join(sc.get('covers', [])) or 'the attribute'}")

    port_blocks = {p.stem for p in (mod.data / "block").glob("*.json")}
    port_items = {p.stem for p in (mod.data / "item").glob("*.json")}
    from_fluids = set()
    for path in (mod.data / "fluid").glob("*.json"):
        fluid = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(fluid.get("world"), dict):  # the engine makes its block and its bucket
            from_fluids.add(path.stem)
            if fluid["world"].get("bucket", True):
                from_fluids.add(fluid.get("bucket_item", f"{path.stem}_bucket").split(":")[-1])
    port_blocks |= from_fluids & set(blocks)
    port_items |= from_fluids & set(items)
    for name in sorted(port_blocks - set(blocks)):
        problem(name, "contract", "spec-writer", "a block of the port with no contract entry (or no original)")
    for name in sorted(port_items - set(items)):
        problem(name, "contract", "spec-writer", "an item of the port with no contract entry (or no original)")
    shared = {n for n, e in {**items, **blocks}.items() if e.get("shared_with")}  # another mod's id is used
    for name in sorted(set(blocks) - port_blocks - shared):
        problem(name, "missing", "content-author", "in the contract, not in the port")
    for name in sorted(set(items) - port_items - shared):
        problem(name, "missing", "content-author", "in the contract, not in the port")

    # A second copy of what Minecraft 26.4.1 already has (copper ingot, copper block, raw copper, amethyst...)
    # or what another mod already ports (tin ingot in IC2 and Thermal): the port uses the existing one
    # (recipes name it or a c: tag), unless the entry says why it is a different thing ("not_vanilla": why).
    vanilla = vanilla_registry()
    others = {}
    for f in sorted((ROOT / "planning" / "mods").glob("*.features.json")):
        other = f.name[: -len(".features.json")]
        if other == mod_id:
            continue
        try:
            odata = json.loads(f.read_text(encoding="utf-8"))
        except ValueError:
            continue
        for kind in ("blocks", "items"):
            for e in odata.get(kind, []):
                if isinstance(e, dict) and "id" in e and not e.get("shared_with") and not e.get("not_shared"):  # its reason holds for both
                    others.setdefault(e["id"], other)
    for name, entry in sorted({**items, **blocks}.items()):
        twin = vanilla_twin(name, vanilla)
        if twin and not entry.get("not_vanilla"):
            problem(name, "duplicate", "spec-writer",
                    f"Minecraft already has {twin}: drop {name} from the outline and the port, and make every recipe, "
                    f"loot table and tag use {twin} (or c:ingots/... style tags); if it really is a different thing, "
                    f'say why in the outline entry ("not_vanilla": "why")')
        if name in others and not entry.get("shared_with") and not entry.get("not_shared"):
            problem(name, "duplicate", "spec-writer",
                    f"{others[name]} already ports {name}: one mod owns it (move it to crates/rekkit_core or keep "
                    f'it in {others[name]} and mark this entry "shared_with": "{others[name]}", using its id or a c: tag), '
                    f'or say why it differs ("not_shared": "why")')
    if not vanilla:
        print("[WARN] no prepared Minecraft 26.4.1 resources on this machine (./setup.sh): the port's items and "
              "blocks were not checked against vanilla's own", file=sys.stderr)

    def levels_for(name: str) -> set[int]:
        return {int(sc.get("level") or 0) for sc in scenarios if name in sc.get("for", [])}

    for name, entry in sorted({**items, **blocks}.items()):
        if "attributes" not in entry:
            problem(name, "outline", "spec-writer", 'no "attributes" in the outline: what a player must find it doing, '
                    'each with its test level ([] for a plain block)')
        for raw in entry.get("attributes", []):
            text, level = attribute(raw)
            if level not in LEVELS:
                problem(name, "outline", "spec-writer", f"attribute {text!r} has no test level (1-6)")
                continue
            if not any(name in sc.get("for", []) and text in sc.get("covers", []) and int(sc.get("level") or 0) == level
                       for sc in scenarios):
                problem(name, "attribute", "content-author",
                        f"level {level} ({LEVELS[level]}): attribute {text!r} has no scenario testing it (a level-{level} "
                        f'scenario with "covers": [{text!r}] in planning/mods/{mod_id}.contract/{name}.json)')
        have = levels_for(name)
        needs = []
        if name in items and (entry.get("use") or entry.get("durability")):
            needs.append(2)
        if name in blocks and (isinstance(entry.get("gui"), dict) or entry.get("energy")):
            needs += [3, 5]
        for level in needs:
            if level not in have:
                problem(name, "level", "content-author", f"needs a level-{level} scenario ({LEVELS[level]})")

    def replaced_assets(mod_id: str) -> set[str]:
        ledger_path = ROOT / "planning" / "replaced-assets.json"
        if not ledger_path.is_file():
            return set()
        try:
            data = json.loads(ledger_path.read_text(encoding="utf-8"))
            return set(data.get("mods", {}).get(mod_id, {}).get("replaced_files", []))
        except (OSError, ValueError):
            return set()

    replaced = replaced_assets(mod_id)

    def is_replaced_tex(tex: str) -> bool:
        if ":" in tex:
            ns, path = tex.split(":", 1)
        else:
            ns, path = mod_id, tex
        rel = f"content/assets/{ns}/textures/{path}.png"
        return rel in replaced

    def check_face(name: str, label: str, tex: str | None, want: object, alpha: int | None = None) -> None:
        if want == "drawn by the original's code":
            return  # no picture of it to compare with (a TextureFX)
        ref = parse_ref(want)
        if ref is None:
            problem(name, "contract", "content-author", f"{label}: {want!r} is not a sprite reference (sheet.png#index)")
            return
        if tex is None:
            problem(name, "model", "content-author", f"{label}: the model draws nothing there")
            return
        if isinstance(ref, str):
            if alpha is not None:
                if why := derived_problem(mod, tex, ref, alpha):
                    problem(name, "texture", "asset-smith", f"{label}: {why}")
            elif tex != ref:
                problem(name, "texture", "content-author", f"{label} is {tex}; the original uses vanilla's {ref}")
            return
        if not tex.startswith("minecraft:") and is_replaced_tex(tex):
            return  # deliberately replaced with our own asset (planning/replaced-assets.json)
        if ref["index"] is None:
            whole, ours = mod.sheets.sheet(ref["sheet"], None), mod.whole_texture(tex)
            if whole is None:
                problem(name, "contract", "asset-smith", f"{label}: no {ref['sheet']} in the archives of asset-map.json")
            elif ours is None or ours[:2] != whole[:2] or any(p != q and (p[3] or q[3]) for p, q in zip(ours[2], whole[2])):
                problem(name, "texture", "asset-smith", f"{label}: {tex} is not {ref['sheet']}")
            return
        original = mod.sheets.sprite(ref)
        where = f"sprite {ref['index']} of {ref['sheet']}"
        if original is None:
            problem(name, "contract", "asset-smith", f"{label}: no {ref['sheet']} in the archives of asset-map.json")
            return
        if tex.startswith("minecraft:"):
            problem(name, "texture", "content-author", f"{label} is vanilla's {tex}; the original is {where}")
            return
        pixels = mod.texture_pixels(tex)
        if pixels is None:
            problem(name, "texture", "asset-smith", f"{label}: {tex} has no texture file; the original is {where}")
        elif not same(pixels, original) and not any(same(part, original) for part in tiles(tex, len(original))):
            got = mod.sheets.which(ref, pixels)
            really = f"; that file is sprite {got} of the sheet (swapped?)" if got is not None else ""
            problem(name, "texture", "asset-smith", f"{label}: {tex} is not {where}{really}")

    def tiles(tex: str, size: int) -> list[list]:
        """The sprite-sized pieces of a larger picture: one that several blocks of a structure share, each with its `uv`."""
        side, whole = int(size ** 0.5), mod.whole_texture(tex)
        if whole is None or side * side != size or whole[0] <= side or whole[0] % side or whole[1] % side:
            return []
        w, h, px = whole
        return [[px[(ty + y) * w + tx + x] for y in range(side) for x in range(side)]
                for ty in range(0, h, side) for tx in range(0, w, side)]

    def check_any(name: str, label: str, texs: list, refs: list, alpha: int | None = None) -> None:
        """Fine when one of the textures drawn there is one of the sprites; else the first problem."""
        first = None
        for tex in texs:
            for ref in refs:
                mark = len(problems)
                check_face(name, label, tex, ref, alpha)
                if len(problems) == mark:
                    return
                first = first or problems[mark]
                del problems[mark:]
        if first:
            problems.append(first)

    for name, ref in unused_tiles(mod):
        problem(name, "texture", "asset-smith",
                f"{ref} is an empty tile of the original's sheet: the sprite number is wrong; read it from the renderer's Java")

    for names in stock_screens(mod):
        problem(names[0], "screen", "asset-smith",
                f"{len(names)} screens are the same picture ({', '.join(names)}): draw each from its own slots and "
                f"bars in mods/{mod_id}/art/gui.json (make art MOD={mod_id})")

    # Guard against fake diagonal-dot / generic-GUI bulk asset scripts.
    bad_art_methods = {"procedural palette-matched", "procedural buildrust ui", "procedural minecraft gui", "procedural fuel strip", "procedural-quantized"}
    amap_path = ROOT / "mods" / mod_id / "asset-map.json"
    if amap_path.is_file():
        try:
            amap_data = json.loads(amap_path.read_text(encoding="utf-8"))
            bad_entries = [
                e.get("out", "?") for e in amap_data.get("generated", [])
                if isinstance(e, dict) and (e.get("method") or e.get("palette")) in bad_art_methods
            ]
            if bad_entries:
                problem(mod_id, "asset", "asset-smith",
                        f"{len(bad_entries)} texture(s) use banned traced/generic procedural output "
                        f"(e.g. {bad_entries[0]}): redraw from scratch via scripts/gui_art.py or scripts/art.py")
        except Exception:
            pass

    # Guard against broken torch/marker block models (fat collision-box cubes or missing explicit UVs).
    models_root = mod.assets / "models" / "block"
    if models_root.is_dir():
        for mp in sorted(models_root.rglob("*.json")):
            rel_m = mp.relative_to(models_root).as_posix().lower()
            if not ("torch" in rel_m or "marker" in rel_m) or "gate" in rel_m:
                continue
            try:
                mdata = json.loads(mp.read_text(encoding="utf-8"))
            except Exception:
                continue
            elems = mdata.get("elements") or []
            if len(elems) == 1:
                f, t = elems[0].get("from") or [0, 0, 0], elems[0].get("to") or [0, 0, 0]
                dims = sorted([abs(t[0] - f[0]), abs(t[1] - f[1]), abs(t[2] - f[2])])
                if dims[0] > 2.5 and dims[1] > 2.5:
                    problem(mp.stem, "model", "content-author",
                            f"{rel_m}: torch/marker uses a fat {dims[0]:.1f}x{dims[1]:.1f} bounding box; "
                            "use 2px vanilla torch geometry with 1:1 UVs")
            for el in elems:
                f, t = el.get("from") or [0, 0, 0], el.get("to") or [0, 0, 0]
                if min(abs(t[0] - f[0]), abs(t[1] - f[1]), abs(t[2] - f[2])) <= 4.0:
                    faces_d = el.get("faces") or {}
                    if faces_d and any("uv" not in fv for fv in faces_d.values() if isinstance(fv, dict)):
                        problem(mp.stem, "model", "content-author",
                                f"{rel_m}: thin torch/marker element is missing explicit 'uv' coordinates")
                        break

    required_block = ("shape", "facing", "gui")
    for name, entry in sorted(blocks.items()):
        if name not in port_blocks:
            continue
        lacking = [k for k in required_block if k not in entry] + ([] if "faces" in entry else ["faces"])
        if lacking:
            problem(name, "contract", "content-author",
                    f"planning/mods/{mod_id}.contract/{name}.json lacks " + ", ".join(lacking) + " (read them from the Java)")
        if name in from_fluids:
            continue
        blockstate = mod.json(mod.assets / "blockstates" / f"{name}.json")
        # As /setblock places it: a torch stands on the floor, not on the north side of a wall.
        placed = (mod.json(mod.data / "block" / f"{name}.json").get("default_state") or {}).get("facing", "north")
        variant = default_variant(blockstate, placed)
        if not variant or "model" not in variant:
            problem(name, "model", "content-author", "no blockstate model")
            continue
        resolved = mod.model(variant["model"])
        if resolved is None:
            problem(name, "model", "content-author",
                    f"{variant['model']}: a vanilla or unknown model; give the block its own model (the original's shape and sprites)")
            continue
        faces, textures, shape = resolved
        declared = declared_shape(mod.json(mod.data / "block" / f"{name}.json"))
        y_rot = int(variant.get("y", 0))

        def world_textures(direction: str) -> list[str]:
            model_dir = direction
            if direction in HORIZONTAL:
                model_dir = HORIZONTAL[(HORIZONTAL.index(direction) - y_rot // 90) % 4]
            got = faces.get(model_dir)
            refs = got if isinstance(got, list) else ([got] if got else [])
            return [mod.resolve(r, textures) for r in refs] or other_parts(direction)

        def other_parts(direction: str) -> list[str]:
            """A multipart block's face that its first part lacks, from the other parts its default state shows."""
            state = mod.json(mod.data / "block" / f"{name}.json").get("default_state") or {}
            found = []
            for part in (blockstate.get("multipart") or [])[1:]:
                when, apply = part.get("when") or {}, part.get("apply")
                if not isinstance(apply, dict) or not all(
                        isinstance(v, str) and str(state.get(k)) in v.split("|") for k, v in when.items()):
                    continue
                shown = mod.model(apply.get("model", ""))
                if shown is None:
                    continue
                turned = direction
                if direction in HORIZONTAL:
                    turned = HORIZONTAL[(HORIZONTAL.index(direction) - int(apply.get("y", 0)) // 90) % 4]
                got = shown[0].get(turned)
                found += [mod.resolve(r, shown[1]) for r in (got if isinstance(got, list) else [got] if got else [])]
            return found

        want_faces = entry.get("faces")
        if isinstance(want_faces, dict):
            given: dict[str, object] = {}
            for key, ref in want_faces.items():
                for d in FACE_DIRS.get(key, ()):
                    given[d] = ref
            for key in ("side", "all"):
                if key in want_faces:
                    for d in (HORIZONTAL if key == "side" else DIRS):
                        given.setdefault(d, want_faces[key])
            for d, ref in given.items():
                check_any(name, f"face {d}", world_textures(d) or [None], [ref], entry.get("face_alpha"))
        want_shape = entry.get("shape")
        if want_shape is not None and shape is not None:
            if want_shape == "full":
                want_shape = CUBE
            if isinstance(want_shape, list):
                want_shape = tuple(want_shape)
            if isinstance(want_shape, tuple) and declared and same_shape(declared, want_shape):
                pass
            elif want_shape != shape if isinstance(want_shape, str) or isinstance(shape, str) \
                    else not same_shape(shape, want_shape):
                drawn = "a full cube" if shape == CUBE else shape
                problem(name, "shape", "content-author", f"the original's shape is {list(want_shape) if isinstance(want_shape, tuple) else want_shape}; the model is {drawn}")
        if entry.get("facing") in ("horizontal", "all") and not turns(blockstate):
            problem(name, "facing", "content-author",
                    "the original turns to face the player; the blockstate does not turn the model (facing=... variants with y/x)")

    for name, entry in sorted(items.items()):
        if name not in port_items:
            continue
        lacking = [k for k in ("sprite", "max_stack") if k not in entry]
        if lacking:
            problem(name, "contract", "content-author",
                    f"planning/mods/{mod_id}.contract/{name}.json lacks " + ", ".join(lacking) + " (read them from the Java)")
        item = mod.json(mod.data / "item" / f"{name}.json")
        if name in from_fluids and not item:  # an item file of ours is no bucket
            item = {"max_stack_size": 1}
        if "max_stack" in entry and item.get("max_stack_size", None) not in (entry["max_stack"],) \
                and not (entry["max_stack"] == 64 and "max_stack_size" not in item):
            problem(name, "item", "content-author",
                    f"stacks to {entry['max_stack']} in the original; max_stack_size is {item.get('max_stack_size', 'the template default')}")
        want_damage = entry.get("durability")
        got_damage = (item.get("components") or {}).get("minecraft:max_damage")
        if want_damage and got_damage != want_damage:
            problem(name, "item", "content-author", f"durability {want_damage} in the original; minecraft:max_damage is {got_damage}")
        if "sprite" in entry:
            definition = mod.json(mod.assets / "items" / f"{name}.json")
            model_ref = json.dumps(definition)
            refs = re.findall(r'"model":\s*"([^"]+)"', model_ref)
            texture = sheet = None
            for ref in refs:
                ns, _, rel = ref.partition(":")
                model = mod.json(mod.assets / "models" / f"{rel}.json") if ns == mod_id else {}
                layer = (model.get("textures") or {}).get("layer0")
                if layer:
                    texture = layer
                    break
                if model.get("parent", "").startswith(f"{mod_id}:block/"):
                    texture = "block model"
                    break
                # An item drawn as a 3D model: its sprite is the whole sheet that all its boxes are drawn from. Not
                # when another of its models is a flat icon: then the 3D one is only how it looks in the hand.
                drawn = {(model.get("textures") or {}).get(f["texture"].lstrip("#"))
                         for e in model.get("elements") or [] for f in e["faces"].values()}
                if len(drawn) == 1:
                    sheet = sheet or drawn.pop()
            if sheet and texture in (None, "block model"):
                texture = sheet
            if texture == "block model":
                continue  # a block item drawn as its block: the block's faces are checked above
            sprites = entry["sprite"] if isinstance(entry["sprite"], list) else [entry["sprite"]]
            check_any(name, "icon", [texture], sprites)
    hook_problems: list[dict] = []
    mixin_dir = ROOT / "mods" / mod_id / "native" / "mixins" / mod_id
    ticks_reg = mixin_dir / "block_entity_ticks.rs"
    ticks_impl = mixin_dir / "tick.rs"
    if ticks_reg.is_file() and ticks_impl.is_file():
        reg_text = ticks_reg.read_text(encoding="utf-8", errors="replace")
        impl_text = ticks_impl.read_text(encoding="utf-8", errors="replace")
        prefix = f'"{mod_id}:'
        for name in sorted(set(re.findall(rf'"{re.escape(mod_id)}:([a-z0-9_]+)"', reg_text))):
            if f"{prefix}{name}\"" not in impl_text:
                hook_problems.append({
                    "for": f"{mod_id}:{name}",
                    "kind": "hook",
                    "owner": "hook-engineer",
                    "why": (f"registered in native/mixins/{mod_id}/block_entity_ticks.rs but has no handler "
                            f"in tick.rs (falls through to _ => {{}}); wire it to mods/{mod_id}/src/"),
                })
    use_on = mixin_dir / "use_item_on.rs"
    if use_on.is_file():
        use_text = use_on.read_text(encoding="utf-8", errors="replace")
        for pat, body in re.findall(r'((?:"[^"]+"\s*\|\s*)*"[^"]+")\s*=>\s*\{([^}]*)\}', use_text):
            cleaned = re.sub(r'//[^\n]*', '', body).strip().rstrip(';').strip()
            if cleaned == "*claimed = true":
                for name in sorted(set(re.findall(rf'"{re.escape(mod_id)}:([a-z0-9_]+)"', pat))):
                    hook_problems.append({
                        "for": f"{mod_id}:{name}",
                        "kind": "hook",
                        "owner": "hook-engineer",
                        "why": (f"stub handler in native/mixins/{mod_id}/use_item_on.rs only sets "
                                f"*claimed = true without performing the item action; wire it to mods/{mod_id}/src/"),
                    })
    return hook_problems + problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--mod")
    parser.add_argument("--json", action="store_true", help="The problems as JSON (make fleet-contract files them)")
    parser.add_argument("--contract", type=Path, help="Another contract file (default planning/mods/<id>.features.json)")
    parser.add_argument("--owner", help="Only the problems this role fixes (content-author, asset-smith, ...)")
    parser.add_argument("--limit", type=int, default=40, help="Problems printed at most (0: all; default 40)")
    parser.add_argument("--schema", action="store_true", help="Print the contract file's format and stop")
    args = parser.parse_args()
    if args.schema:
        skill = ROOT / ".agents" / "skills" / "mod-spec" / "SKILL.md"
        text = skill.read_text(encoding="utf-8")
        start = text.find("## Outline file and contracts")
        end = text.find("## Tickets")
        print(text[start:end if end > start else None].strip())
        return 0
    if not args.mod:
        parser.error("--mod is required (or --schema)")
    found = check(args.mod, args.contract)
    if args.owner:
        found = [p for p in found if p.get("owner") == args.owner]
    if args.json:
        print(json.dumps(found, indent=1))
    else:
        shown = found if not args.limit else found[:args.limit]
        for p in shown:
            print(f"{p['for']}: [{p['kind']} -> {p['owner']}] {p['why']}")
        if len(shown) < len(found):
            print(f"... {len(found) - len(shown)} more (VERBOSE=1 shows all; OWNER=<role> shows one role's).")
        contract = load_contract(args.mod, args.contract or ROOT / "planning" / "mods" / f"{args.mod}.features.json") or {}
        notes = [(sc.get("name", "?"), why) for sc in contract.get("scenarios", []) for why in misplayed_steps(sc)]
        if notes and args.owner in (None, "test-smith"):
            print(f"NOTE: {len(notes)} step(s) in {len({n for n, _ in notes})} scenario(s) may not play as they read; look here first "
                  "when one fails though the mod seems right" + ("" if not args.limit else " (VERBOSE=1 shows all)") + ":")
            for name, why in notes if not args.limit else notes[:3]:
                print(f"  {name!r} {why}")
        who = f" for {args.owner}" if args.owner else ""
        print(f"{len(found)} contract problem(s){who} in {args.mod}." if found else f"{args.mod} matches its contract{who} (files only; the harness plays its scenarios).")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

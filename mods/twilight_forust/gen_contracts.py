import importlib.util
import json
import re
from pathlib import Path

from gen_lib import ROOT
from contract_blocks import BLOCKS
from contract_blocks_more import BLOCKS_MORE
from contract_scenarios_blocks import BLOCK_SCENARIOS

for _bid, _row in BLOCKS_MORE.items():
    BLOCKS.setdefault(_bid, {}).update(_row)

ENTITY_ITEMS = {"nature_bolt": "Nature Bolt", "tome_bolt": "Tome Bolt", "hydra_mortar": "Hydra Mortar", "lich_bolt": "Lich Bolt", "lich_bomb": "Lich Bomb"}
ENTITY_SPRITE = {"tome_bolt": "minecraft:item/paper"}
ITEM_FORM_EXTRA = {"nagastone_body": {"sprite": "twilightforest/terrain.png#67", "max_stack": 64}}
LIGHT_STATE = {"reappearing_block": "[active=true]", "vanishing_block": "[active=true]", "tower_builder": "[state=active]", "fire_jet": "[state=flame]", "timewood_clock": "[active=true]",
               "heart_of_transformation": "[active=true]", "minewood_core": "[active=true]", "sortingwood_engine": "[active=true]"}

ITEMS_FILE = Path(__file__).resolve().parent / "contract_items.py"
PLANNING = ROOT / "planning" / "mods"
FEATURES = PLANNING / "twilight_forust.features.json"
CONTRACT = PLANNING / "twilight_forust.contract"

RENAME = {
    "rainbow_leaves": "rainbow_oak_leaves",
    "tree_of_time_leaves": "timewood_leaves",
    "tree_of_transformation_leaves": "transwood_leaves",
    "miners_leaves": "minewood_leaves",
    "sorting_leaves": "sortingwood_leaves",
    "tree_of_time_log": "timewood_log",
    "tree_of_time_log_inactive": "timewood_log",
    "tree_of_transformation_log": "transwood_log",
    "tree_of_transformation_log_inactive": "transwood_log",
    "miners_log": "minewood_log",
    "miners_log_inactive": "minewood_log",
    "sorting_log": "sortingwood_log",
    "sorting_log_inactive": "sortingwood_log",
    "dark_canopy_sapling": "darkwood_sapling",
    "hollow_sapling": "robust_twilight_oak_sapling",
    "tree_of_time_sapling": "timewood_sapling",
    "tree_of_transformation_sapling": "transwood_sapling",
    "miners_sapling": "minewood_sapling",
    "sorting_sapling": "sortingwood_sapling",
    "rainboak_sapling": "rainbow_oak_sapling",
    "root_strand": "root_strands",
    "plant_meta_9": "mushgloom",
    "thorn_hedge": "darkwood_leaves",
    "ore_roots": "liveroot_block",
    "fire_jet_smoker": "smoking_block",
    "fire_jet_idle": "fire_jet",
    "fire_jet_popping": "fire_jet",
    "fire_jet_flame": "fire_jet",
    "nagastone_single": "nagastone",
    "nagastone_lower_body": "nagastone",
    "nagastone_upper_body": "nagastone",
    "nagastone_joined": "nagastone",
    "mazestone_pillar": "chiseled_mazestone",
    "mazestone_brick_decorated": "decorative_mazestone_brick",
    "cracked_mazestone": "cracked_mazestone_brick",
    "mossy_mazestone": "mossy_mazestone_brick",
    "mosaic_mazestone": "mazestone_mosaic",
    "border_mazestone": "mazestone_border",
    "tower_wood": "towerwood_planks",
    "encased_tower_wood": "encased_towerwood",
    "cracked_tower_wood": "cracked_towerwood",
    "mossy_tower_wood": "mossy_towerwood",
    "infested_tower_wood": "infested_towerwood",
    "reappearing_block_active": "reappearing_block",
    "vanish_block": "vanishing_block",
    "vanish_block_active": "vanishing_block",
    "vanish_block_locked": "locked_vanishing_block",
    "vanish_block_unlocked": "locked_vanishing_block",
    "builder_block": "tower_builder",
    "builder_block_active": "tower_builder",
    "builder_block_timed_out": "tower_builder",
    "antibuilder_block": "anti_builder",
    "tower_translucent_idle": "built_tower_block",
    "tower_translucent_active": "built_tower_block",
    "tower_translucent_built": "built_tower_block",
    "tower_translucent_vanish": "anti_built_block",
}

DROP = {
    "wall_plant": "no name or generator in part M or O",
    "plant_grass_tinted": "no name or generator in part M or O",
    "antenna": "left out by part M (never registered under a name)",
    "plant_meta_0": "unnamed plant meta (part O)",
    "plant_meta_1": "unnamed plant meta (part O)",
    "plant_meta_2": "unnamed plant meta (part O)",
    "plant_meta_3": "unnamed plant meta (part O)",
    "plant_meta_4": "unnamed plant meta (part O)",
    "plant_meta_5": "unnamed plant meta (part O)",
    "plant_meta_6": "unnamed plant meta (part O)",
    "plant_meta_7": "unnamed plant meta (part O)",
    "plant_meta_10": "unnamed plant meta (part O)",
    "plant_meta_12": "unnamed plant meta (part O)",
}

NOT_VANILLA = {
    "mangrove_log": "the original's own mangrove tree (part M wood set), another wood with its own look, not Minecraft's mangrove log",
    "mangrove_leaves": "the original's own mangrove tree (part M wood set), another wood with its own look, not Minecraft's mangrove leaves",
}

MISSING_BLOCKS = [
    {"id": "tower_translucent_replaced", "name": "Tower Translucent Replaced", "kind": "block", "stage": 2, "attributes": ["L2: reverter replacement drops nothing"]},
    {"id": "fiddlehead", "name": "Fiddlehead", "kind": "block", "stage": 2,
     "attributes": ["L1: plant meta 8 (Fiddlehead); grass tint metas 8 and 11; light 0"]},
    {"id": "timewood_clock", "name": "Timewood Clock", "kind": "block", "stage": 3,
     "attributes": ["L3: right click switches active (true, false)"]},
    {"id": "heart_of_transformation", "name": "Heart of Transformation", "kind": "block", "stage": 3,
     "attributes": ["L3: right click switches active (true, false)"]},
    {"id": "minewood_core", "name": "Minewood Core", "kind": "block", "stage": 3,
     "attributes": ["L3: right click switches active (true, false)"]},
    {"id": "sortingwood_engine", "name": "Sortingwood Engine", "kind": "block", "stage": 3,
     "attributes": ["L3: right click switches active (true, false)"]},
    {"id": "nagastone_head", "name": "Nagastone Head", "kind": "block", "stage": 3,
     "attributes": ["L1: horizontal facing"]},
]

EGG_CREATURES = [
    "bighorn", "boar", "bunny", "deer", "fire_beetle", "hedge_spider", "hostile_wolf", "king_spider",
    "kobold", "maze_slime", "minotaur", "mist_wolf", "mosquito_swarm", "penguin", "pinch_beetle", "raven",
    "redcap_sapper", "redcap", "skeleton_druid", "slime_beetle", "squirrel", "swarm_spider", "tiny_bird",
    "wraith", "hydra", "lich", "lich_minion", "mini_ghast", "minoshroom", "naga", "quest_ram", "tower_boss",
    "boggard", "mobile_firefly", "tower_broodling", "tower_ghast", "tower_golem", "towerwood_borer", "death_tome",
]
LEVEL_RE = re.compile(r"^\s*L([1-6])\s*:\s*(.+)$")

BLOCK_L1 = re.compile(r"hardness|axe level|pickaxe level|sprite|shape|tint|burn|box|cube|placed by|full|pillar|"
                      r"top|side|face|light|stack|horizontal facing|plant meta")
BLOCK_L2 = re.compile(r"drop|mine|break|tool|sapling")
BLOCK_L3 = re.compile(r"state|active|vanish|reappear|built|switch|lock|builder|grow|sing|spawn|energy|gui|fuel")


def level_for(kind, text):
    t = text.lower()
    if kind == "item":
        if re.search(r"stack|ingredient|material|raw|focus|crafting", t) and not re.search(
                r"use|right|eat|food|durab|tool|spawn|drop|keep|save|death", t):
            return 1
        return 2
    if BLOCK_L2.search(t) and not BLOCK_L3.search(t):
        return 2
    if BLOCK_L3.search(t):
        return 3
    if BLOCK_L1.search(t):
        return 1
    return 3


def tag(kind, raw):
    m = LEVEL_RE.match(raw)
    if m:
        return raw if raw.startswith("L") and ":" in raw else f"L{m.group(1)}: {m.group(2).strip()}"
    return f"L{level_for(kind, raw)}: {raw}"


def final_id(old):
    return RENAME.get(old, old)


def text_of(raw):
    m = LEVEL_RE.match(raw)
    return m.group(2).strip() if m else raw


def split_facts(attrs):
    out = []
    for a in attrs:
        m = LEVEL_RE.match(a)
        lvl, body = (m.group(1), m.group(2)) if m else (None, a)
        for part in body.split(";"):
            part = part.strip()
            if part:
                out.append(f"L{lvl}: {part}" if lvl else part)
    return out


BLOCK_TOOL = {"anti_builder": "minecraft:stone_pickaxe", "infested_towerwood": "minecraft:iron_pickaxe", "naga_spawner": "minecraft:iron_pickaxe"}


def tool_for(texts):
    if any("pickaxe" in t for t in texts):
        return "minecraft:stone_pickaxe"
    if any("axe level" in t for t in texts):
        return "minecraft:stone_axe"
    return None


def block_scenarios(bid, attrs):
    out = []
    texts = [(a, text_of(a)) for a in attrs]
    tool = tool_for([t for _, t in texts]) or BLOCK_TOOL.get(bid)
    hold = [{"hold": tool}] if tool else []
    if bid == "hedge":
        hold = hold + [{"command": "effect give @s minecraft:resistance 60 4"}]
    leafy = re.search(r"leaves|sapling", bid)
    if attrs:
        out.append({
            "name": f"{bid} places as a block",
            "level": 1,
            "covers": [],
            "steps": [
                {"setblock": [0, 1, 0, f"twilight_forust:{bid}"]},
                {"wait": 2},
                {"expect_block": [0, 1, 0, f"twilight_forust:{bid}\\b"]},
            ],
        })
    drop_self = [a for a, t in texts if re.search(r"drops? itself|drop itself", t)]
    if drop_self and not leafy:
        out.append({
            "name": f"{bid} breaks with its tool and drops itself",
            "level": min(int(a[1]) for a in drop_self),
            "covers": [text_of(a) for a in drop_self],
            "steps": [
                {"command": "gamemode survival @a"},
                {"command": "clear @a"},
                *hold,
                {"setblock": [0, 1, 0, f"twilight_forust:{bid}"]},
                {"break": [0, 1, 0]},
                {"tp": [0, 1, 0]},
                {"wait": 20},
                {"expect_item": [f"twilight_forust:{bid}", ">=1"]},
            ],
        })
    nothing = [a for a, t in texts if re.search(r"drops? nothing|no drop", t)]
    if nothing and not leafy:
        out.append({
            "name": f"{bid} breaks and drops nothing",
            "level": min(int(a[1]) for a in nothing),
            "covers": [text_of(a) for a in nothing],
            "steps": [
                {"command": "gamemode survival @a"},
                {"command": "clear @a"},
                {"command": "kill @e[type=item]"},
                *hold,
                {"setblock": [0, 1, 0, f"twilight_forust:{bid}"]},
                {"break": [0, 1, 0]},
                {"wait": 5},
                {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
                {"expect_entity": ["minecraft:item", "==0"], "radius": 5},
            ],
        })
    for a, t in texts:
        m = re.fullmatch(r"light (\d+)", t.strip())
        if m:
            n = int(m.group(1))
            out.append({
                "name": f"{bid} emits light {n}",
                "level": int(a[1]),
                "covers": [t],
                "steps": [
                    *[{"setblock": [*p, "minecraft:stone"]} for p in ((0, 0, 0), (0, 2, 0), (1, 1, 0), (-1, 1, 0), (0, 1, 1), (0, 1, -1))],
                    *([{"setblock": [0, 2, 0, "minecraft:redstone_block"]}] if bid == "tower_builder" else []),
                    *([{"command": "tick freeze"}] if bid in ("vanishing_block", "reappearing_block") else []),
                    {"setblock": [0, 1, 0, f"twilight_forust:{bid}{LIGHT_STATE.get(bid, '')}"]},
                    {"wait": 1 if bid == "vanishing_block" else 5},
                    {"ctl": ["command", "execute positioned {x} {y} {z} if predicate "
                             "{type:\"minecraft:location_check\",predicate:{light:{light:{min:" + str(n)
                             + ",max:" + str(n) + "}}}}"], "at": [0, 1, 0], "expect": "Test passed"},
                    *([{"command": "tick unfreeze"}] if bid in ("vanishing_block", "reappearing_block") else []),
                ],
            })
    return out


def egg_scenarios(eid, attrs):
    out = []
    for a in attrs:
        m = re.search(r"use on a block spawns the (.+)$", text_of(a))
        if m:
            creature = m.group(1).strip().replace(" ", "_")
            big = creature in ("hydra", "naga", "lich", "minoshroom", "ur_ghast", "snow_queen", "alpha_yeti", "knight_phantom", "questing_ram")
            out.append({
                "name": f"{eid} spawns the {creature}",
                "level": int(a[1]),
                "covers": [text_of(a)],
                "steps": [
                    {"command": "difficulty easy"},
                    {"setblock": [0, 0, 0, "minecraft:stone"]},
                    {"command": "gamemode survival @a"},
                    {"command": "clear @a"},
                    {"command": "effect give @s minecraft:resistance 60 4"},
                    *([{"tp": [0, 1, 3]}] if big else []),
                    {"hold": f"twilight_forust:{eid}"},
                    {"use": f"twilight_forust:{eid}", "on": [0, 0, 0], "keep": True},
                    {"wait": 10},
                    {"expect_entity": [f"twilight_forust:{creature}", ">=1"], "radius": 16},
                ],
            })
    return out


def stack_scenarios(iid, attrs):
    out = []
    for a in attrs:
        t = text_of(a)
        m = re.fullmatch(r"stack (\d+)", t.strip())
        if m:
            n = int(m.group(1))
            out.append({
                "name": f"{iid} stacks to {n}",
                "level": int(a[1]),
                "covers": [t],
                "steps": [
                    {"command": "clear @s"},
                    {"give": f"twilight_forust:{iid}", "count": n + 1},
                    {"wait": 5},
                    {"expect_slot": [0, f"twilight_forust:{iid}", f"=={n}"]},
                    {"expect_slot": [1, f"twilight_forust:{iid}", "==1"]},
                ],
            })
    return out


def durability_scenarios(iid, attrs):
    out = []
    for a in attrs:
        t = text_of(a)
        m = re.fullmatch(r"durability (\d+)", t.strip())
        if m:
            n = int(m.group(1))
            out.append({
                "name": f"{iid} has durability {n}",
                "level": int(a[1]),
                "covers": [t],
                "steps": [
                    {"command": "clear @s"},
                    {"give": f"twilight_forust:{iid}", "count": 1},
                    {"hold": f"twilight_forust:{iid}"},
                    {"wait": 5},
                    {"ctl": ["select", f"twilight_forust:{iid}"], "save": {"name": "max", "path": "held.max_damage"}},
                    {"expect_value": f"$max == {n}"},
                ],
            })
    return out


def block_form(bid):
    return {"facing": "none", "gui": None, **BLOCKS.get(bid, {})}


def item_scenario_table():
    path = Path(__file__).resolve().parent / "contract_scenarios_items.py"
    if not path.exists():
        return {}
    spec = importlib.util.spec_from_file_location("contract_scenarios_items", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return dict(getattr(mod, "ITEM_SCENARIOS", {}))


def slice_scenarios():
    table = {}
    for path in sorted(Path(__file__).resolve().parent.glob("contract_scenarios_x_*.py")):
        spec = importlib.util.spec_from_file_location(path.stem, path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        for name, scenarios in mod.SCENARIOS.items():
            table.setdefault(name, []).extend(scenarios)
    return table


def item_form():
    if not ITEMS_FILE.exists():
        return {}
    spec = importlib.util.spec_from_file_location("contract_items", ITEMS_FILE)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return dict(mod.ITEMS)


def item_contract(iid, attrs):
    doc = {"type": "item", "id": iid}
    for a in attrs:
        t = text_of(a)
        m = re.search(r"stack (\d+)", t)
        if m:
            doc["max_stack"] = int(m.group(1))
        m = re.search(r"durability (\d+)", t)
        if m:
            doc["durability"] = int(m.group(1))
    return doc


EGG_SPRITE = "minecraft:item/egg"

PORTAL_POOL = [(0, 0), (1, 0), (0, 1), (1, 1)]
PORTAL_FLOWERS = ["minecraft:dandelion", "minecraft:poppy", "minecraft:blue_orchid"]
PORTAL_ENTER = [
    {"command": "gamemode survival @a"},
    {"command": "clear @a"},
    {"build": [[x, 0, z, "minecraft:water" if (x, z) in PORTAL_POOL else "minecraft:grass_block"]
               for x in range(-1, 3) for z in range(-1, 3)]
             + [[x, 1, z, PORTAL_FLOWERS[(x + z) % 3]] for x in range(-1, 3) for z in range(-1, 3)
                if (x, z) not in PORTAL_POOL]},
    {"tp": [0, 1.5, 0]},
    {"wait": 10},
    {"photo": "bare"},
    {"command": "summon minecraft:item ~ ~ ~ {Item:{id:\"minecraft:diamond\",Count:1b}}"},
    {"wait": 60},
    {"tp": [0, 0.5, 0]},
    {"wait": 160},
    {"command": "execute if dimension twilight_forust:twilight_forest run say IN_TWILIGHT"},
    {"expect_message": "IN_TWILIGHT"},
]


PORTAL_ID = "twilight_forust:twilight_portal"
SUMMON_DIAMOND = "summon minecraft:item ~ ~ ~ {PickupDelay:32767s,Item:{id:\"minecraft:diamond\",Count:1b}}"


def portal_lit(nature=True):
    steps = [{"build": [[x, -1, z, "minecraft:stone"] for x, z in PORTAL_POOL]}] + PORTAL_ENTER[:4] + [{"wait": 10}]
    if not nature:
        steps.append({"build": [[x, 1, z, "minecraft:air"] for x in range(-1, 3) for z in range(-1, 3)
                                if (x, z) not in PORTAL_POOL]})
    return steps + [{"command": SUMMON_DIAMOND}, {"wait": 60}]


def portal_scenarios():
    enter = [{"build": [[x, -1, z, "minecraft:stone"] for x, z in PORTAL_POOL]}] + PORTAL_ENTER
    return [
        {
            "name": "twilight_portal: L1: diamond opens the pool and the player goes through",
            "for": ["twilight_portal"],
            "level": 1,
            "steps": enter + [
                {"wait": 20},
                {"photo": "twilight"},
                {"expect_photo": {"name": "twilight", "diff_from": "bare", "no_magenta": True, "region": [0.0, 0.0, 1.0, 1.0]}},
            ],
        },
        {
            "name": "twilight_portal: L1: the player goes back through the arrival portal to the overworld",
            "for": ["twilight_portal"],
            "level": 1,
            "steps": enter + [
                {"wait": 20},
                {"command": "tag @s remove tf_home"},
                {"command": "tp @s ~ ~3 ~"},
            ] + [
                step for _ in range(14) for step in (
                    {"wait": 10},
                    {"command": "execute if dimension minecraft:overworld run tag @s add tf_home"},
                )
            ] + [
                {"ctl": ["command", "execute if entity @s[tag=tf_home]"], "expect": "Test passed"},
                {"command": "tag @s remove tf_home"},
            ],
        },
        {
            "name": "twilight_portal: L2: a diamond lights the 2x2 pool with flowers above and is used up",
            "for": ["twilight_portal"],
            "level": 2,
            "covers": ["2x2 pool with grass ring and nature above", "diamond used up"],
            "steps": portal_lit() + [
                {"expect_blocks": [0, 0, 0, 1, 0, 1, PORTAL_ID, "==4"]},
                {"expect_entity": ["minecraft:item", "==0"], "radius": 4},
            ],
        },
        {
            "name": "twilight_portal: L2: a pool with no nature above does not light and keeps the diamond",
            "for": ["twilight_portal"],
            "level": 2,
            "covers": ["2x2 pool with grass ring and nature above"],
            "steps": portal_lit(nature=False) + [
                {"expect_blocks": [0, 0, 0, 1, 0, 1, PORTAL_ID, "==0"]},
                {"expect_entity": ["minecraft:item", ">=1"], "radius": 4},
            ],
        },
        {
            "name": "twilight_portal: L2: removing a frame block turns the lit portal cell back to water",
            "for": ["twilight_portal"],
            "level": 2,
            "covers": ["frame break removes"],
            "steps": portal_lit() + [
                {"setblock": [0, -1, 0, "minecraft:air"]},
                {"wait": 10},
                {"expect_blocks": [0, 0, 0, 0, 0, 0, "minecraft:water", "==1"]},
            ],
        },
        {
            "name": "twilight_portal: L2: a survival player cannot break the lit portal",
            "for": ["twilight_portal"],
            "level": 2,
            "covers": ["hardness -1"],
            "steps": portal_lit() + [
                {"tp": [0, 1, -1]},
                {"look": [0, 65]},
                {"wait": 5},
                {"ctl": ["mouse", "left", "down"]},
                {"wait": 60},
                {"ctl": ["mouse", "left", "up"]},
                {"wait": 20},
                {"expect_blocks": [0, 0, 0, 1, 0, 1, PORTAL_ID, "==4"]},
            ],
        },
        {
            "name": "twilight_portal: L2: light 0.75 gives light level 11 at the lit portal at midnight",
            "for": ["twilight_portal"],
            "level": 2,
            "covers": ["light 0.75"],
            "steps": portal_lit()[:-1] + [
                {"tp": [1, 1, 4]},
                {"wait": 60},
                {"build": [[x, 1, z, "minecraft:stone"] for x in range(-1, 3) for z in range(-1, 3)]},
                {"command": "execute in minecraft:overworld run time set midnight"},
                {"wait": 5},
                {"ctl": ["command", 'execute in minecraft:overworld positioned {x} {y} {z} if predicate {type:"minecraft:location_check",predicate:{light:{light:{min:11,max:11}}}}'], "at": [0, 0, 0], "expect": "Test passed"},
            ],
        },
    ]


def entity_item_scenarios(iid):
    mob = f"twilight_forust:{iid}"
    return [{
        "name": f"twilight_forust:{iid}: L2: a thrown {ENTITY_ITEMS[iid].lower()} entity appears in the world",
        "for": [iid],
        "level": 2,
        "covers": [],
        "area": [24, 24],
        "steps": [
            {"command": "tick freeze"},
            {"tp": [0, 2, 2]},
            {"summon": mob, "at": [6, 1, 6], "nbt": "{NoAI:1b,NoGravity:1b}"},
            {"wait": 5},
            {"expect_entity": [mob, ">=1"], "radius": 20},
            {"command": "tick unfreeze"},
        ],
    }]


def main():
    data = json.loads(FEATURES.read_text(encoding="utf-8"))
    rows_before = sum(len(rows) for rows in data.values())
    attrs_before = sum(len(r.get("attributes", [])) for rows in data.values() for r in rows)

    merged, order = {}, []
    for row in data["blocks"]:
        old = row["id"]
        if old in DROP:
            continue
        new = final_id(old)
        if new not in merged:
            merged[new] = {**row, "id": new, "name": new.replace("_", " ").title(), "attributes": []}
            order.append(new)
        merged[new]["attributes"] += row.get("attributes", [])
        merged[new]["stage"] = min(merged[new].get("stage", row.get("stage", 1)), row.get("stage", 1))
    for row in MISSING_BLOCKS:
        if row["id"] not in merged:
            merged[row["id"]] = {**row, "test_levels": []}
            order.append(row["id"])
    for bid, why in NOT_VANILLA.items():
        merged[bid]["not_vanilla"] = why

    blocks = []
    for n in order:
        row = merged[n]
        row["attributes"] = [tag("block", a) for a in split_facts(row["attributes"])]
        row["test_levels"] = sorted({f"L{a[1]}" for a in row["attributes"]})
        blocks.append(row)

    egg_ids = {f"{c}_spawn_egg" for c in EGG_CREATURES}
    items = []
    for row in data["items"]:
        if row["id"] in egg_ids:
            continue
        row["attributes"] = [tag("item", a) for a in split_facts(row.get("attributes", []))]
        row["test_levels"] = sorted({f"L{a[1]}" for a in row["attributes"]})
        items.append(row)
    for c in EGG_CREATURES:
        items.append({"id": f"{c}_spawn_egg", "name": f"{c.replace('_', ' ').title()} Spawn Egg", "kind": "item",
                      "stage": 3, "test_levels": ["L2"],
                      "attributes": ["L2: stack 64", f"L2: use on a block spawns the {c.replace('_', ' ')}"]})

    have = {r["id"] for r in items}
    for iid, name in ENTITY_ITEMS.items():
        if iid not in have:
            items.append({"id": iid, "name": name, "kind": "item", "stage": 3, "test_levels": ["L2"], "max_stack": 16,
                          "attributes": [f"L2: drawn by the thrown {name.lower()}, not obtainable"]})

    data["blocks"], data["items"] = blocks, items
    FEATURES.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")

    CONTRACT.mkdir(parents=True, exist_ok=True)
    extra = slice_scenarios()
    for row in blocks:
        exists = (ROOT / "mods" / "twilight_forust" / "content" / "data" / "twilight_forust" / "horizon" / "block" / f"{row['id']}.json").exists()
        doc = {"type": "block", "id": row["id"], **block_form(row["id"]),
               "scenarios": (block_scenarios(row["id"], row["attributes"]) if exists else [])
               + BLOCK_SCENARIOS.get(row["id"], []) + extra.get(row["id"], [])}
        (CONTRACT / f"{row['id']}.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
                                                    encoding="utf-8", newline="\n")
    item_table = item_form()
    item_scen = item_scenario_table()
    for row in items:
        doc = item_contract(row["id"], row["attributes"])
        doc.update(item_table.get(row["id"], {}))
        doc.update(ITEM_FORM_EXTRA.get(row["id"], {}))
        if row["id"] in egg_ids:
            doc["sprite"] = EGG_SPRITE
        if row["id"] in ENTITY_ITEMS:
            doc.update({"sprite": ENTITY_SPRITE.get(row["id"], "minecraft:item/snowball"), "max_stack": 16})
        doc["scenarios"] = (egg_scenarios(row["id"], row["attributes"])
                            + stack_scenarios(row["id"], row["attributes"])
                            + durability_scenarios(row["id"], row["attributes"])
                            + item_scen.get(row["id"], [])
                            + extra.get(row["id"], [])
                            + (entity_item_scenarios(row["id"]) if row["id"] in ENTITY_ITEMS else []))
        (CONTRACT / f"{row['id']}.json").write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n",
                                                    encoding="utf-8", newline="\n")

    (CONTRACT / "twilight_portal.json").write_text(
        json.dumps({"type": "block", "id": "twilight_portal", **block_form("twilight_portal"), "scenarios": portal_scenarios() + extra.get("twilight_portal", [])}, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8", newline="\n")

    scen = sum(len(block_scenarios(r["id"], r["attributes"])) for r in blocks)
    attrs_after = sum(len(r["attributes"]) for r in blocks + items)
    print(f"rows {rows_before} -> {len(blocks)} blocks, {len(items)} items; attributes {attrs_before} -> {attrs_after}")
    print(f"block scenarios {scen}; contract files {len(blocks) + len(items)}")


if __name__ == "__main__":
    main()

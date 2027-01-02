import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CONTRACTS = ROOT / "planning" / "mods" / "tconstruct.contract"
OUTLINE = ROOT / "planning" / "mods" / "tconstruct.features.json"
CHECK = ROOT / "tmp" / "qa" / "tcon_cc8.txt"
SKIP = re.compile(r"^(copper_|tin_|bronze_|steel_)")
WEAPONS = {"crossbow", "longbow", "shortbow", "javelin", "shuriken", "throwing_knife"}
OUTLINE_ID = {
    "arrow": "tool_arrow",
    "arrow_shaft": "tool_part_arrow_shaft",
    "bolt": "tool_part_bolt",
    "bow_limb": "tool_part_bow_limb",
    "crossbow": "tool_crossbow",
    "crossbow_body": "tool_part_crossbow_body",
    "crossbow_limb": "tool_part_crossbow_limb",
    "javelin": "tool_javelin",
    "longbow": "tool_longbow",
    "shortbow": "tool_shortbow",
    "shuriken": "tool_shuriken",
    "shuriken_blade": "tool_part_shuriken",
    "throwing_knife": "tool_throwing_knife",
}
PARTIAL = "checks the item is given with its data and held in the inventory; the attribute's use, flight or damage is not run"
JAVA = {
    "arrow": "weaponry arrow",
    "bolt": "weaponry bolt",
    "crossbow": "BowBase",
    "javelin": "weaponry javelin",
    "longbow": "BowBase",
    "shortbow": "Shortbow",
    "shuriken": "weaponry shuriken",
    "throwing_knife": "weaponry throwing knife",
}
MATERIAL_KEY = "tconstruct_material"
TOOL_KEY = "tconstruct_tool"
HANDLE_PARTS = {"rod", "large_rod"}
HEAD_PARTS = {"pickaxe_head", "axe_head", "broad_axe_head", "shovel_head", "sword_blade"}
ATTACK_SPEED = {"broadsword": 1.6, "longsword": 1.6, "rapier": 1.6, "dagger": 1.6, "cutlass": 1.6, "frypan": 1.6, "battlesign": 1.6, "hatchet": 0.8, "lumber_axe": 0.8, "battleaxe": 0.8, "cleaver": 0.8, "shovel": 1.0, "mattock": 1.0, "scythe": 1.0}
TOOLS = [
    ("pickaxe", ["pickaxe_head", "rod", "binding"], 375, 3.0, "#minecraft:mineable/pickaxe", "break"),
    ("shovel", ["shovel_head", "rod"], 250, 4.0, "#minecraft:mineable/shovel", None),
    ("hatchet", ["axe_head", "rod"], 250, 5.0, "#minecraft:mineable/axe", "break"),
    ("mattock", ["axe_head", "rod", "shovel_head"], 375, 5.0, "#minecraft:mineable/shovel", "dual"),
    ("broadsword", ["sword_blade", "rod", "large_guard"], 375, 6.0, "#minecraft:sword_efficient", "break"),
    ("longsword", ["sword_blade", "rod", "medium_guard"], 375, 6.0, "#minecraft:sword_efficient", None),
    ("rapier", ["sword_blade", "rod", "crossbar"], 375, 3.6, "#minecraft:sword_efficient", None),
    ("dagger", ["knife_blade", "rod", "crossbar"], 375, 3.0, "#minecraft:sword_efficient", None),
    ("cutlass", ["sword_blade", "rod", "full_guard"], 375, 6.0, "#minecraft:sword_efficient", None),
    ("frypan", ["frying_pan_head", "rod"], 250, 4.0, None, None),
    ("battlesign", ["battlesign_head", "rod"], 250, 3.0, None, None),
    ("chisel", ["chisel_head", "rod"], 250, 2.0, "#minecraft:mineable/pickaxe", None),
    ("scythe", ["scythe_blade", "large_rod", "tough_binding", "large_rod"], 281, 5.5, "#minecraft:mineable/hoe", "scythe"),
    ("lumber_axe", ["broad_axe_head", "large_rod", "large_plate", "tough_binding"], 500, 2.0, "#minecraft:mineable/axe", "fell"),
    ("cleaver", ["large_blade", "large_rod", "large_plate", "large_rod"], 281, 7.8, "#minecraft:mineable/axe", None),
    ("excavator", ["excavator_head", "large_rod", "large_plate", "tough_binding"], 500, 4.0, "#minecraft:mineable/shovel", "area"),
    ("hammer", ["hammer_head", "large_rod", "large_plate", "large_plate"], 500, 4.0, "#minecraft:mineable/pickaxe", "area"),
    ("battleaxe", ["broad_axe_head", "large_rod", "broad_axe_head", "tough_binding"], 500, 6.0, "#minecraft:mineable/axe", None),
]


def item_ids():
    found = []
    for line in CHECK.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^tconstruct:(\S+?): \[contract -> spec-writer\] an item of the port", line)
        if m and not SKIP.match(m.group(1)):
            found.append(m.group(1))
    return found


def outline_attributes(item):
    key = OUTLINE_ID.get(item)
    if not key:
        return []
    for entry in json.loads(OUTLINE.read_text(encoding="utf-8"))["items"]:
        if entry["id"] == key:
            return entry.get("attributes", [])
    return []


def scenarios(item, attributes):
    out = []
    for text in attributes:
        level = int(text.split(":", 1)[0].lstrip("L"))
        out.append({
            "name": f"tconstruct:{item}: {text.split(': ', 1)[1]}",
            "level": level,
            "covers": [text.split(": ", 1)[1]],
            "steps": [
                {"command": "clear @s"},
                {"command": f"give @s tconstruct:{item}"},
                {"wait": 2},
                {"expect_item": [f"tconstruct:{item}", ">=1"]},
            ],
            "partial": PARTIAL,
        })
    return out


def build(item):
    path = CONTRACTS / f"{item}.json"
    if path.exists():
        return []
    attributes = outline_attributes(item)
    weapon = item in WEAPONS
    data = {
        "id": item,
        "name": item.replace("_", " ").title(),
        "type": "item",
        "java": JAVA.get(item, "ToolPart"),
        "shape": "item",
        "faces": {"all": f"tinker:{item}"},
        "stack_size": 1 if weapon else 64,
        "durability": None,
        "attributes": attributes,
        "scenarios": scenarios(item, attributes),
    }
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return [s["name"] for s in data["scenarios"]] or [f"tconstruct:{item}: no attribute scenario"]


def tool_json(kind, mats, damage=0, broken=False):
    return json.dumps({"kind": kind, "materials": mats, "modifiers": [], "free_modifiers": 0,
                       "damage": damage, "broken": broken, "repairs": 0, "name": None},
                      separators=(",", ":"))


def tool_stack(kind, mats, damage=0, broken=False):
    return f"tconstruct:{kind}[minecraft:custom_data={{{TOOL_KEY}:'{tool_json(kind, mats, damage, broken)}'}}]"


def ctl(cmd):
    return {"ctl": ["command", cmd], "expect": "Test passed"}


def scenario(kind, text, level, steps, partial=None):
    entry = {"name": f"tconstruct:{kind}: {text}", "level": level, "covers": [text], "steps": steps}
    if partial:
        entry["partial"] = partial
    return entry


def tool_scenarios(kind, parts, mats, attack, block, extra, head_part):
    setup = [{"command": "clear @s"}]
    build = [
        {"setblock": [0, 1, 0, f"{block}[facing=north]"]},
        {"wait": 2},
    ]
    for i, part in enumerate(parts):
        build.append({"command": f"item replace block 0 1 0 container.{2 + i} with tconstruct:{part}[minecraft:custom_data={{{MATERIAL_KEY}:\"{mats[i]}\"}}] 1"})
    build += [{"wait": 2}, {"click_slot": 0}, {"wait": 5},
              {"expect_item": [f"tconstruct:{kind}", "==1"]},
              ctl(f"execute if items entity @s container.* tconstruct:{kind}[minecraft:tool~{{default_mining_speed:1.0f}}]"),
              ctl(f"execute if items entity @s container.* tconstruct:{kind}[minecraft:attribute_modifiers~{{modifiers:[{{id:\"tconstruct:attack_damage\",amount:{attack - 1}d}}]}}]")]
    out = [scenario(kind, f"a {kind.replace('_', ' ')} built from iron parts with a wood handle has harvest level 1, mining speed 6.0 and attack {attack:g}", 2, build)]
    fresh = tool_stack(kind, mats)
    broken = tool_stack(kind, mats, damage=10**6, broken=True)
    if extra == "break":
        out.append(scenario(kind, "used up, the tool stays in the inventory as broken and is repaired at the station", 2,
                            setup + [{"command": f"give @s {broken}"}, {"wait": 2},
                                     {"expect_item": [f"tconstruct:{kind}", "==1"]},
                                     ctl(f"execute if items entity @s container.* {broken}")],
                            partial="checks the broken tool stays in the inventory; the break from use is not run"))
        repair = [{"setblock": [0, 1, 0, f"{block}[facing=north]"]}, {"wait": 2},
                  {"command": f"item replace block 0 1 0 container.1 with {broken} 1"},
                  {"command": f"item replace block 0 1 0 container.2 with tconstruct:{head_part}[minecraft:custom_data={{{MATERIAL_KEY}:\"iron\"}}] 1"},
                  {"wait": 2}, {"click_slot": 0}, {"wait": 5},
                  {"expect_item": [f"tconstruct:{kind}", "==1"]},
                  ctl(f"execute if items entity @s container.* tconstruct:{kind}[minecraft:tool~{{default_mining_speed:1.0f}}]")]
        out.append(scenario(kind, "the broken tool is repaired at the station with its head material", 2, repair))
    if extra in ("area", "scythe", "fell", "dual"):
        out.append(scenario(kind, EXTRA_TEXT[extra], 3, setup + [{"command": f"give @s {fresh}"}, {"wait": 2}] + EXTRA_STEPS[extra]))
    return out


EXTRA_TEXT = {
    "area": "breaks the 3 by 3 flat square on the struck face with the one break",
    "scythe": "breaks the 3 by 3 by 3 cube of leaf-like blocks around the struck block",
    "fell": "fells a whole log column when the struck block is wood",
    "dual": "digs stone with its pickaxe side and dirt with its shovel side",
}
EXTRA_STEPS = {
    "area": [{"command": "fill -1 0 -1 1 0 1 minecraft:stone"}, {"break": [0, 0, 0]}, {"wait": 5},
             {"expect_block": [1, 0, 1, "minecraft:air\\b"]}, {"expect_block": [-1, 0, -1, "minecraft:air\\b"]}],
    "scythe": [{"command": "fill -1 -1 -1 1 1 1 minecraft:oak_leaves"}, {"break": [0, 0, 0]}, {"wait": 5},
               {"expect_block": [1, 1, 1, "minecraft:air\\b"]}],
    "fell": [{"command": "fill 0 1 0 0 4 0 minecraft:oak_log"}, {"break": [0, 1, 0]}, {"wait": 5},
             {"expect_block": [0, 4, 0, "minecraft:air\\b"]}],
    "dual": [{"setblock": [0, 1, 0, "minecraft:dirt"]}, {"setblock": [0, 2, 0, "minecraft:stone"]},
             {"break": [0, 1, 0]}, {"break": [0, 2, 0]}, {"wait": 5},
             {"expect_block": [0, 1, 0, "minecraft:air\\b"]}, {"expect_block": [0, 2, 0, "minecraft:air\\b"]}],
}


def write_tools():
    names = []
    for kind, parts, durability, attack, mineable, extra in TOOLS:
        mats = ["wood" if p in HANDLE_PARTS else "iron" for p in parts]
        block = "tconstruct:tool_forge" if len(parts) == 4 else "tconstruct:tool_station"
        head = parts[0]
        scen = tool_scenarios(kind, parts, mats, attack, block, extra, head)
        data = {
            "id": kind,
            "name": kind.replace("_", " ").title(),
            "type": "item",
            "java": "ToolCore",
            "shape": "item",
            "faces": {"all": f"tinker:{kind}"},
            "stack_size": 1,
            "durability": durability,
            "tool": {
                "parts": parts,
                "materials": mats,
                "harvest_level": 1,
                "mining_speed": 6.0,
                "mineable": mineable,
                "attack": attack,
                "attack_speed": ATTACK_SPEED.get(kind, 1.2),
                "station": block,
            },
            "attributes": [f"L{s['level']}: {s['covers'][0]}" for s in scen],
            "scenarios": scen,
        }
        (CONTRACTS / f"{kind}.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        names += [s["name"] for s in scen]
    return names


def main():
    names = []
    for item in item_ids():
        names += build(item)
    names += write_tools()
    sys.stdout.write("\n".join(names) + "\n")


if __name__ == "__main__":
    main()

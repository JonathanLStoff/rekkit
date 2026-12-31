import copy
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MOD = "mrfs"
CONTRACT = ROOT / "planning" / "mods" / f"{MOD}.contract"
ITEM_DATA = ROOT / "mods" / MOD / "content" / "data" / MOD / "horizon" / "item"
FEATURES = ROOT / "planning" / "mods" / f"{MOD}.features.json"

NOT_SHARED = {
    "debugger": "MFFS's own FE-powered tool: it reports an MFFS machine's state in chat only, never an IC2 or BuildCraft debugger",
    "wrench": "MFFS's own FE-powered wrench for MFFS blocks (rotate, pick up, repair a projector for FE), not buildcraft's or buildrust's wrench",
    "extractor": "MFFS's own FE machine (buffer, forcicium fuel and cell), not IC2's EU extractor or BuildCraft's item extractor",
}

from contract_scenarios import ITEM_SCENARIOS, slotted_setup
from contract_scenarios_tools import TOOL_SCENARIOS
from contract_scenarios_rest import REST_SCENARIOS
from contract_scenarios_cards import CARD_SCENARIOS
from contract_scenarios_drops import DROP_SCENARIOS
from contract_scenarios_tooltips import TOOLTIP_SCENARIOS

for tool, extra in TOOL_SCENARIOS.items():
    ITEM_SCENARIOS[tool] = ITEM_SCENARIOS.get(tool, []) + extra
for name, extra in REST_SCENARIOS.items():
    ITEM_SCENARIOS[name] = ITEM_SCENARIOS.get(name, []) + extra
for name, extra in CARD_SCENARIOS.items():
    ITEM_SCENARIOS[name] = ITEM_SCENARIOS.get(name, []) + extra
for name, extra in DROP_SCENARIOS.items():
    ITEM_SCENARIOS[name] = ITEM_SCENARIOS.get(name, []) + extra
for name, extra in TOOLTIP_SCENARIOS.items():
    ITEM_SCENARIOS[name] = ITEM_SCENARIOS.get(name, []) + extra

SHEET = "chb/mods/mrfs/sprites/items.png"

SPRITE_INDEX = {
    "blank_card": 16,
    "power_link_card": 17,
    "personal_id_card": 18,
    "security_link_card": 19,
    "access_card": 20,
    "power_card": 21,
    "data_link_card": 22,
    "module_wall": 49,
    "module_deflector": 50,
    "module_tube": 51,
    "module_sphere": 52,
    "module_cube": 53,
    "module_containment": 54,
    "module_advanced_cube": 55,
    "module_diagonal_wall": 56,
    "option_dome": 34,
    "option_subwater": 35,
    "option_zapper": 36,
    "option_cutter": 38,
    "option_defence_station": 39,
    "option_moob_ex": 40,
    "option_field_jammer": 41,
    "option_camouflage": 42,
    "option_field_fusion": 43,
    "capacitor_capacity_upgrade": 32,
    "capacitor_range_upgrade": 33,
    "extractor_booster_upgrade": 37,
    "distance_modulator": 64,
    "strength_modulator": 65,
    "focus_matrix": 66,
    "infinite_power_card": 21,
    "wrench": 0,
    "switch": 1,
    "multitool": 0,
    "personal_id_writer": 2,
    "debugger": 3,
    "field_transporter": 4,
    "manual": 5,
    "force_power_crystal": 96,
    "forcicium": 97,
    "forcicium_cell": 98,
}

JAVA_STACK = {
    "access_card": 1, "data_link_card": 1, "personal_id_card": 1, "security_link_card": 1,
    "power_link_card": 1, "power_card": 1, "force_power_crystal": 1, "forcicium_cell": 1,
    "blank_card": 16, "capacitor_capacity_upgrade": 9, "capacitor_range_upgrade": 9,
    "extractor_booster_upgrade": 19, "distance_modulator": 64, "strength_modulator": 64,
    "focus_matrix": 64, "forcicium": 64,
}
for _name in SPRITE_INDEX:
    if _name.startswith("module_") or _name.startswith("option_"):
        JAVA_STACK[_name] = 8

FIELD = "field"
AIR = "air"


def projector_setup(module, extra=None):
    steps = [
        {"command": "clear @s"},
        {"setblock": [0, 0, 0, "mrfs:projector[facing=north]"]},
        {"setblock": [0, -1, 0, "minecraft:redstone_block"]},
        {"give": "mrfs:infinite_power_card", "count": 1},
        {"insert": [0, 0, 0, "mrfs:infinite_power_card", 1]},
        {"give": f"mrfs:{module}", "count": 1},
        {"insert": [0, 0, 0, f"mrfs:{module}", 1]},
    ]
    for slot, item in (extra or {}).items():
        steps.append({"give": f"mrfs:{item}", "count": 1})
        steps.append({"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with mrfs:{item} 1"], "at": [0, 0, 0], "expect": "(?i)replaced"})
    steps.append({"wait": 60})
    return steps


def block_checks(points):
    checks = []
    for x, y, z, kind in points:
        regex = "mrfs:force_field(\\[.*\\])?" if kind == FIELD else "minecraft:air(\\[.*\\])?"
        checks.append({"expect_block": [x, y, z, regex]})
    return checks


def shape_scenario(name, module, points, covers, area=(16, 16), extra=None):
    return {
        "name": name,
        "level": 2,
        "for": [module],
        "covers": covers,
        "steps": [*(setup := projector_setup(module, extra))[:-1], {"tp": [8, 1, 5]}, setup[-1], *block_checks(points)],
        "area": list(area),
    }


ADV_COVER = "draws a hollow box of S+3 layers along the facing from one block behind the projector, lateral extent from focus, no distance input"
ADV_FOCUS = {7: ("mrfs:focus_matrix", 3), 8: ("mrfs:focus_matrix", 3), 9: ("mrfs:focus_matrix", 3), 10: ("mrfs:focus_matrix", 3)}
ADV_POINTS = [
    (3, 0, 0, FIELD), (-3, 0, 0, FIELD), (0, 3, 0, FIELD), (0, 0, 1, FIELD), (0, 0, -1, FIELD),
    (4, 0, 0, AIR), (0, 4, 0, AIR), (1, 0, 0, AIR), (0, 0, 2, AIR), (0, 0, -2, AIR),
]

SHAPE_SCENARIOS = {
    "module_cube": [
        shape_scenario(
            "module_cube: draws the hollow shell of a box of half-size 4 around the projector",
            "module_cube",
            [(4, 0, 0, FIELD), (0, 4, 0, FIELD), (0, 0, 4, FIELD), (2, 0, 0, AIR)],
            ["draws the hollow shell of a box of half-size D+4 around the projector"],
        ),
    ],
    "module_sphere": [
        shape_scenario(
            "module_sphere: draws a shell of radius 4 around the projector, air inside",
            "module_sphere",
            [(4, 0, 0, FIELD), (0, 4, 0, FIELD), (2, 0, 0, AIR)],
            ["draws a shell of thickness S+1 at radius D+4, Euclidean distance rounded"],
        ),
    ],
    "module_wall": [
        shape_scenario(
            "module_wall: with no focus, one block stands at distance 1 on the facing side",
            "module_wall",
            [(0, 0, -1, FIELD), (1, 0, -1, AIR), (0, 0, -2, AIR)],
            ["each focus count (1 to 4) bounds one arm; a zero focus drops that arm"],
        ),
    ],
    "module_deflector": [
        shape_scenario(
            "module_deflector: with no focus, one plate block stands at distance 1 on the facing side",
            "module_deflector",
            [(0, 0, -1, FIELD), (1, 0, -1, AIR), (0, 0, -2, AIR)],
            ["draws one filled plate at distance D+1 along the facing"],
        ),
    ],
    "module_containment": [
        {
            "name": "module_containment: a hollow box one block out from the projector, square ends at 1 and 3",
            "level": 2,
            "for": ["module_containment"],
            "covers": ["draws a hollow box at distance D+1 with y layers 0 to S+1 and lateral extent from focus"],
            "steps": [{"tp": [8, 1, 5]}] + slotted_setup("module_containment", {6: ("mrfs:strength_modulator", 1), 7: ("mrfs:focus_matrix", 1), 8: ("mrfs:focus_matrix", 1), 9: ("mrfs:focus_matrix", 1), 10: ("mrfs:focus_matrix", 1)}) + block_checks([(0, 0, -1, FIELD), (1, 0, -2, FIELD), (2, 0, -2, AIR), (0, 0, -2, AIR), (0, 0, -3, FIELD)]),
            "area": [16, 16],
        },
    ],
    "module_advanced_cube": [
        shape_scenario(
            "module_advanced_cube: with strength 0 and no focus, three layers from one behind to one ahead of the projector",
            "module_advanced_cube",
            [(0, 0, 1, FIELD), (0, 0, -1, FIELD), (0, 0, 2, AIR), (0, 0, -2, AIR)],
            [],
        ),
        shape_scenario(
            "module_advanced_cube: with strength 1 and no focus, four layers from one behind to two ahead of the projector",
            "module_advanced_cube",
            [(0, 0, 1, FIELD), (0, 0, -2, FIELD), (0, 0, 2, AIR), (0, 0, -3, AIR)],
            [],
            extra={6: "strength_modulator"},
        ),
        {
            "name": "module_advanced_cube: with focus 3 on each side, the hollow box reaches 3 across and one block past the edge is air",
            "level": 2,
            "for": ["module_advanced_cube"],
            "covers": [ADV_COVER],
            "steps": slotted_setup("module_advanced_cube", ADV_FOCUS) + block_checks(ADV_POINTS),
            "area": [16, 16],
        },
        {
            "name": "module_advanced_cube: a distance modulator in the cube changes nothing, the box stays where it is",
            "level": 2,
            "for": ["module_advanced_cube"],
            "covers": [ADV_COVER],
            "steps": slotted_setup("module_advanced_cube", {**ADV_FOCUS, 5: ("mrfs:distance_modulator", 1)}) + block_checks(ADV_POINTS),
            "area": [16, 16],
        },
    ],
}


def scenarios_for(name):
    return SHAPE_SCENARIOS.get(name, []) + ITEM_SCENARIOS.get(name, [])


PLOT_POINT_KEYS = {"setblock": 3, "expect_block": 3, "expect_container": 3, "expect_data": 3, "data": 3, "insert": 3,
                   "tp": 3, "on": 3, "interact": 3, "at": 3, "break": 3, "remove": 3, "expect_blocks": 6, "blocks": 6}


def _plot_points(step):
    out = [(step[key], n) for key, n in PLOT_POINT_KEYS.items()
           if isinstance(step.get(key), list) and len(step[key]) >= n and all(isinstance(c, (int, float)) for c in step[key][:n])]
    build = step.get("build")
    if isinstance(build, dict) and isinstance(build.get("at"), list) and len(build["at"]) == 3:
        out.append((build["at"], 3))
    return out


def _axes(n):
    return ((0, 3), (2, 5)) if n == 6 else ((0,), (2,))


def fit_plot(sc):
    sc = copy.deepcopy(sc)
    steps = sc.get("steps", [])
    if any(st.get("place") == "structure" for st in steps):
        return sc
    points = [(vals, n) for st in steps for vals, n in _plot_points(st)]
    if not points:
        return sc
    xs = [vals[i] for vals, n in points for i in _axes(n)[0]]
    zs = [vals[i] for vals, n in points for i in _axes(n)[1]]
    dx = max(0, -2 - min(xs))
    dz = max(0, -2 - min(zs))
    below = any(vals[1] <= -2 for vals, n in points if n == 3 or n == 6)
    if dx or dz:
        for vals, n in points:
            for i in _axes(n)[0]:
                vals[i] += dx
            for i in _axes(n)[1]:
                vals[i] += dz
    xs = [vals[i] for vals, n in points for i in _axes(n)[0]]
    zs = [vals[i] for vals, n in points for i in _axes(n)[1]]
    area = list(sc.get("area") or [6, 6])
    width, depth = max(area[0], max(xs) + 4), max(area[1], max(zs) + 4)
    sc["area"] = [int(width), int(depth), *area[2:]]
    if (below or dx or dz) and not any("~-2 ~-4 ~-2" in json.dumps(st) for st in steps):
        clear = f"execute positioned {{x}} {{y}} {{z}} run fill ~-2 ~-4 ~-2 ~{width - 3} ~-2 ~{depth - 3} minecraft:air"
        steps.insert(0, {"ctl": ["command", clear], "at": [0, 0, 0], "expect": "(?i)filled"})
    blob = json.dumps(steps)
    if "force_field" in blob and not any("tp" in st for st in steps):
        steps.insert(0, {"tp": [int(max(xs)) + 2, 1, int(max(zs)) + 2]})
    return sc


def enrich(name, entry):
    if name in SPRITE_INDEX:
        entry["sprite"] = f"{SHEET}#{SPRITE_INDEX[name]}"
    if name in JAVA_STACK:
        entry["max_stack"] = JAVA_STACK[name]
    source = {}
    for scenario in scenarios_for(name):
        source.setdefault(scenario["name"], scenario)
    merged = {}
    for scenario in entry.get("scenarios", []):
        merged.setdefault(scenario["name"], source.get(scenario["name"], scenario))
    for key, scenario in source.items():
        merged.setdefault(key, scenario)
    if merged:
        entry["scenarios"] = [fit_plot(scenario) for scenario in merged.values()]
    return entry


def main() -> None:
    features = json.loads(FEATURES.read_text(encoding="utf-8"))
    written = []
    for item in features["items"]:
        name = item["id"]
        if name.startswith("reactor") or (CONTRACT / f"{name}.json").exists():
            continue
        data = json.loads((ITEM_DATA / f"{name}.json").read_text(encoding="utf-8"))
        entry = {"max_stack": int(data.get("max_stack_size", 64))}
        damage = (data.get("components") or {}).get("minecraft:max_damage")
        if damage:
            entry["durability"] = int(damage)
        if name in NOT_SHARED:
            entry["not_shared"] = NOT_SHARED[name]
        (CONTRACT / f"{name}.json").write_text(json.dumps(entry, indent=2) + "\n", encoding="utf-8")
        written.append(name)
    for name in ("debugger", "wrench"):
        path = CONTRACT / f"{name}.json"
        if path.exists():
            entry = json.loads(path.read_text(encoding="utf-8"))
            entry["not_shared"] = NOT_SHARED[name]
            path.write_text(json.dumps(entry, indent=2) + "\n", encoding="utf-8")
    enriched = []
    for path in sorted(CONTRACT.glob("*.json")):
        name = path.stem
        if name.startswith("reactor"):
            continue
        if name not in set(SPRITE_INDEX) | set(SHAPE_SCENARIOS) | set(ITEM_SCENARIOS):
            entry = json.loads(path.read_text(encoding="utf-8"))
            fitted = [fit_plot(s) for s in entry.get("scenarios", [])]
            if fitted != entry.get("scenarios", []):
                entry["scenarios"] = fitted
                path.write_text(json.dumps(entry, indent=2) + "\n", encoding="utf-8")
                enriched.append(name)
            continue
        entry = json.loads(path.read_text(encoding="utf-8"))
        before = json.dumps(entry, sort_keys=True)
        entry = enrich(name, entry)
        if json.dumps(entry, sort_keys=True) != before:
            path.write_text(json.dumps(entry, indent=2) + "\n", encoding="utf-8")
            enriched.append(name)
    print(f"wrote {len(written)} item contracts: {' '.join(written)}")
    print(f"enriched {len(enriched)} contracts: {' '.join(enriched)}")


if __name__ == "__main__":
    main()

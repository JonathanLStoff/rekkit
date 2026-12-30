"""Writes planning/mods/rustbm.contract/<id>.json for the radar, EMP, missile coordinator and the radar/laser/tracker items (writer a)."""
import json
import pathlib
import re

from gen_craft import craft

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "rustbm.contract"
JAVA_EXPLOSION = "assets/decompiled/RustBM_Explosion_v1.0.6.168"
JAVA_CONTRACTION = "assets/decompiled/RustBM_Contraption_v1.0.6.168"
BOX = [0, 0, 0, 16, 16, 16]
ITEM_SHEET = "rustbm/textures/items.png"
HERE = (1, 1, 1)
FLOOR = {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~6 ~ ~6 minecraft:stone"], "at": [0, 0, 0]}

# Attribute texts, word for word from planning/mods/rustbm.parts/radar_emp.features.json (the "Lx: " prefix dropped).
RADAR_PLACE = "placed as base plus 9 fake cells above, cleared together on break"
RADAR_SCAN = "scans every tick while powered (15 W per tick), spins 0.05 per tick, lists missiles, players, machines within 500 blocks"
RADAR_ALARM = "missile alarm when a missile is within alarm range (100) of the radar and its target within safety range (50)"
RADAR_WRENCH = "right-click opens GUI 3; wrench right-click toggles emit on all sides"
RADAR_SCREEN = "radar screen shows dots and coordinates, edits safety and alarm ranges (0..500, 3 digits)"
RADAR_SAVED = "saves safetyBanJing, alarmBanJing, emitAll"
RADAR_FACE = "redstone output on the face away from the nearest threat, or all sides in emit-all mode"
EMP_PLACE = "placed as a single block"
EMP_NO_USE = "no item use"
EMP_CHARGE = "charges joules; discharges on a redstone rising edge only when joules >= max, then joules = 0"
EMP_MODES = "mode 0 both, 1 disrupts missiles (signal blast), 2 depletes electricity (wave blast), radius 10..150 blocks"
EMP_GUI = "right-click opens GUI 6; buttons Missiles, Electricity, Both; radius field"
EMP_SAVED = "saves banJing and muoShi"
EMP_BLAST = "fires the EMP blasts that the blasts slice runs against missiles and electrics"
MISSILE_TAG = "minecraft:item_display,tag=icbm_missile"
COORD_PLACE = "placed as a single block"
COORD_SAVED = "saves fangXiang (byte)"
COORD_ROTATE = "a wrench right-click does not turn it; facing is set only when placed (4 directions from the placer's yaw)"
COORD_BLOCK = "block function: a block with a facing and a model; nothing reads the facing; no own tick and no GUI"
GUN_SCAN = "right-click in air scans the block under the cursor within 1000 blocks and sends its coordinate to the server"
GUN_PANEL = "right-click on a control panel or cruise launcher sends the saved coordinate as the target"
GUN_XYZ = "saves the coordinate as NBT x, y, z"
GUN_FEEDS = "feeds launcher targets through the frequency and launcher slices"
LASER_FREQ = "right-click a launcher sets the designator frequency to the launcher's frequency"
LASER_STRIKE = "right-click in air within 400 blocks calls an air strike on the hit block with all launchers of the same frequency in a 200-block box"
LASER_TIMER = "strike timer: 5 s countdown (20 ticks each message), then one launch every 40 ticks"
LASER_SAVED = "saves frequency and strike state in NBT"
DET_LOCK = "sneak right-click on an explosive (yaSuo or tuPuo) locks it, costs 1500 J"
DET_FIRE = "right-click in air fires the locked explosive, or the one hit within 100 blocks, costs 1500 J"
DET_XYZ = "saves the locked coordinate as NBT x, y, z"
DEF_EXPLODE = "left-click on an explosive entity drops its item and removes it, costs 2000 J"
DEF_NO_CHARGE = "refuses with 'Defuser out of electricity!' under 2000 J"
TRK_TRACK = "left-click on an entity starts tracking it (requires 0.05 J), message 'Now tracking'"
TRK_DRAIN = "drains 0.05 J per tick while held in the hand and tracking; clears tracking under 0.05 J"
TRK_CLICK = "left click an entity to track it (ItGenZongQi#onLeftClickEntity)"
TRK_SAVE = "saves the tracked entity's session id"
TRK_NEEDLE = "the needle (minecraft:lodestone_tracker component) targets the tracked entity's block"


def write(name, data):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def start_near(scenarios):
    """Every scenario starts with the player at the test origin (an earlier scenario may have left it far off)."""
    for s in scenarios:
        if s["steps"][0] != {"tp": [1, 1, 3]}:
            s["steps"].insert(0, {"tp": [1, 1, 3]})
    return scenarios


def block(id_, name, java, facing, texture, gui, energy, scenarios):
    scenarios = start_near(scenarios)
    return {"id": id_, "name": name, "java": java, "shape": BOX, "facing": facing,
            "faces": {"all": texture}, "gui": gui, "energy": energy, "scenarios": scenarios}


def item(id_, name, java, sprite, use, scenarios):
    scenarios = start_near(scenarios)
    return {"id": id_, "name": name, "java": java, "sprite": sprite,
            "max_stack": 1, "durability": 100, "use": use, "scenarios": scenarios}


def ctl(cmd, at=HERE):
    return {"ctl": ["command", cmd], "at": list(at)}


def merge(data, at=HERE):
    """Sets saved values on the block at `at` (double braces in data merge)."""
    return ctl("data merge block {x} {y} {z} {{" + data + "}}", at)


def read(path, save, at=HERE):
    return {"data": [*at, path], "save": save}


def read_held(path, save):
    return {"data": {"entity": "@s", "path": 'SelectedItem.components."minecraft:custom_data".' + path}, "save": save}


def held(item_with_data):
    """Gives the item (with its components) and holds it; the base id holds it."""
    return [{"give": item_with_data, "count": 1}, {"hold": item_with_data.split("[")[0]}]


def clear(*cells):
    return [{"setblock": [*c, "minecraft:air"]} for c in cells]


def give_check(item_id, covers):
    return {"name": f"{item_id}: the item exists and can be given", "level": 1, "covers": [covers] if covers else [],
            "steps": [{"give": f"rustbm:{item_id}", "count": 1}, {"expect_item": [f"rustbm:{item_id}", "==1"]}]}


def with_mods(scenario):
    """Names the other mods the recipe's items come from, so the scenario is skipped where they are absent."""
    mods = sorted(set(re.findall(r"\b([a-z_0-9]+):[a-z_]", json.dumps(scenario["steps"]))) - {"rustbm", "minecraft"})
    if mods:
        scenario["with"] = mods
    return scenario


def crafted(item_id, covers, own):
    """The item made by a vanilla crafter from its real recipe (gen_craft.craft), filed under the owner."""
    s = craft(item_id, covers)
    s["for"] = [own]
    return with_mods(s)


def crafted_all(item_ids, covers, own):
    """Several recipes in a row in one crafter (the owner is an input of each)."""
    steps = []
    for i, item_id in enumerate(item_ids):
        if i:
            steps += clear((0, 0, 0), (0, 1, 0))
        steps += craft(item_id, covers)["steps"]
    return with_mods({"name": f"{own}: crafted through {', '.join(item_ids)} from their recipes", "level": 4,
                      "for": [own], "covers": [covers], "steps": steps})


def saved_set(block_id, name, sets, reads, covers):
    """Sets non-default saved values (a value never set is not in the data), reloads, reads the same values back."""
    checks = [{"expect_data": [1, 1, 1, pattern]} for pattern in reads]
    return {"name": f"{name}: saved values survive a chunk reload", "level": 5, "covers": covers,
            "steps": [FLOOR, {"setblock": [1, 1, 1, f"rustbm:{block_id}"]}, {"wait": 10},
                      merge(sets), {"wait": 5}, *checks,
                      {"reload_chunk": True}, {"wait": 10},
                      {"expect_block": [1, 1, 1, f"rustbm:{block_id}"]}, *checks]}


# ---- radar station -------------------------------------------------------------------------------

LAMP_NORTH, LAMP_SOUTH = (1, 1, 0), (1, 1, 2)


def radar_setup(data=None, lamps=(LAMP_NORTH,)):
    steps = [FLOOR, {"setblock": [1, 1, 1, "rustbm:radar_station"]}, {"wait": 10}]
    if data:
        steps.append(merge(data))
    steps += [{"setblock": [*lamp, "minecraft:redstone_lamp"]} for lamp in lamps]
    return [*steps, {"wait": 5}]


# A missile from 100 blocks south, aimed north at the radar: 98 blocks from it at launch, target on it.
FIRE = [
    {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~6 ~ ~6 minecraft:stone"], "at": [0, 0, 100]},
    {"tp": [1, 1, 101]}, {"look": [180, 0]}, {"command": "gamemode survival"},
    *held("rustbm:rocket_launcher[custom_data={joules:100000}]"),
    {"give": "rustbm:condensed_missile", "count": 1},
    {"use_item": True}, {"wait": 10},
]


def radar_scenarios():
    place = {"name": "radar_station: placed as base with 9 fake cells above, cleared on break", "level": 1,
             "covers": ["placed from BJiQi (radar_station)", RADAR_PLACE],
             "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:radar_station"]}, {"wait": 10},
                       {"expect_block": [1, 1, 1, "rustbm:radar_station"]},
                       {"expect_blocks": [0, 2, 0, 2, 2, 2, "rustbm:multiblock_filler", "==9"]},
                       {"break": [1, 1, 1]}, {"wait": 10},
                       {"expect_block": [1, 1, 1, "minecraft:air"]},
                       {"expect_blocks": [0, 2, 0, 2, 2, 2, "rustbm:multiblock_filler", "==0"]}]}
    drain = {"name": "radar_station: powered, it scans and drains its joules", "level": 3, "covers": [RADAR_SCAN],
             "steps": [*radar_setup("joules:5000"), read("joules", "j0"), {"wait": 40}, read("joules", "j1"),
                       {"expect_value": "$j0 - $j1 >= 100"}]}
    alarm = {"name": "radar_station: a missile 98 blocks off, aimed at the radar, lights the alarm lamp", "level": 3,
             "covers": [RADAR_ALARM],
             "steps": [*radar_setup("joules:5000,emitAll:1b"), *FIRE, {"expect_block": [1, 1, 0, "lit[^a-z]+true"]}]}
    unpowered = {"name": "radar_station: with no joules the same missile lights nothing", "level": 3,
                 "covers": [RADAR_SCAN],
                 "steps": [*radar_setup(None, lamps=(LAMP_NORTH,)), *FIRE, {"expect_block": [1, 1, 0, "lit[^a-z]+false"]}]}
    emit_all = {"name": "radar_station: emit-all lights the lamps on the north and south faces", "level": 6,
                "covers": [RADAR_FACE],
                "steps": [*radar_setup("joules:5000,emitAll:1b", lamps=(LAMP_NORTH, LAMP_SOUTH)), *FIRE,
                          {"expect_block": [1, 1, 0, "lit[^a-z]+true"]}, {"expect_block": [1, 1, 2, "lit[^a-z]+true"]}]}
    away = {"name": "radar_station: without emit-all only the face away from the missile is lit", "level": 6,
            "covers": [RADAR_FACE],
            "steps": [*radar_setup("joules:5000,emitAll:0b", lamps=(LAMP_NORTH, LAMP_SOUTH)), *FIRE,
                      {"expect_block": [1, 1, 0, "lit[^a-z]+true"]}, {"expect_block": [1, 1, 2, "lit[^a-z]+false"]}]}
    wrench = {"name": "radar_station: a wrench right-click toggles emit-all", "level": 4, "with": ["inrustrialcraft_2"],
              "covers": [RADAR_WRENCH],
              "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:radar_station"]}, {"wait": 10},
                        {"use": "inrustrialcraft_2:wrench", "on": [1, 1, 1]}, {"wait": 5},
                        {"expect_data": [1, 1, 1, "emitAll[^a-z]+1"]}]}
    screen = {"name": "radar_station: the screen opens and a typed safety range is kept", "level": 4,
              "covers": [RADAR_SCREEN],
              "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:radar_station"]}, {"wait": 10}, merge("safetyBanJing:0"),
                        {"interact": [1, 1, 1]}, {"wait": 10}, {"click_at": [170, 89], "size": [256, 166]},
                        {"ctl": ["type", "250"], "at": [0, 0, 0]}, {"wait": 5}, {"key": "escape"}, {"wait": 5},
                        read("safetyBanJing", "s"), {"expect_value": "$s == 250"}]}
    saved = saved_set("radar_station", "radar_station", "safetyBanJing:75,alarmBanJing:150,emitAll:1b",
                      ["safetyBanJing[^a-z]+75", "alarmBanJing[^a-z]+150", "emitAll[^a-z]+1"], [RADAR_SAVED])
    recipe = crafted("radar_station", "crafted as rcp-radar-station", "radar_station")
    # The radar's redstone runs through a wire into a charged EMP tower (radius 150 covers the 98-block flight) and to a
    # cruise launcher on its north face (emit-all); the EMP's joules and the launcher's slot each change only if the pulse fired.
    circuit = {"name": "radar_station: a missile alarm drives a wire that fires a charged EMP tower beside it", "level": 6,
               "covers": ["radar redstone drives a missile alarm circuit with the EMP and launchers"],
               "steps": [FLOOR, *clear((2, 1, 1), (3, 1, 1), (1, 1, 2)), {"setblock": [1, 1, 1, "rustbm:radar_station"]}, {"wait": 10},
                         merge("joules:5000,emitAll:1b"), {"setblock": [3, 1, 1, "rustbm:emp_tower"]}, {"wait": 10},
                         merge("joules:2000000,radius:150,mode:0", (3, 1, 1)), {"setblock": [2, 1, 1, "minecraft:redstone_wire"]},
                         {"setblock": [1, 1, 2, "rustbm:cruise_launcher"]}, {"wait": 20},
                         merge('joules:800000,Items:[{{Slot:0b,id:"rustbm:condensed_missile",count:1}}]', (1, 1, 2)),
                         {"ctl": ["command", "execute positioned {x} {y} {z} run data merge block ~-23 ~0 ~0 {{target:[I;{x},{y},{z}]}}"],
                          "at": [24, 1, 2]},
                         {"wait": 10}, read("joules", "e0", (3, 1, 1)), {"expect_value": "$e0 == 2000000"},
                         {"expect_container": [1, 1, 2, "rustbm:condensed_missile", "==1"]},
                         *FIRE, {"wait": 20},
                         read("joules", "e", (3, 1, 1)), {"expect_value": "$e == 0"},
                         {"expect_container": [1, 1, 2, "rustbm:condensed_missile", "==0"]}]}
    return [place, drain, alarm, unpowered, emit_all, away, wrench, screen, saved, recipe, circuit]


# ---- EMP tower -----------------------------------------------------------------------------------

PULSE = [{"setblock": [2, 1, 1, "minecraft:redstone_block"]}, {"wait": 20}]
RAILS = ((4, 1, 1), (14, 1, 1))


def emp_setup(data=None, machines=()):
    steps = [FLOOR, *clear((2, 1, 1), (4, 1, 1), (14, 1, 1)), {"setblock": [1, 1, 1, "rustbm:emp_tower"]}, {"wait": 10}]
    if data:
        steps.append(merge(data))
    for pos, sets in machines:
        steps += [{"setblock": [*pos, "rustbm:turret_platform"]}, {"wait": 5}, merge(sets, pos), {"wait": 5}]
    return [*steps, {"wait": 5}]


RAIL_TWO = (((4, 1, 1), "joules:400000"), ((14, 1, 1), "joules:400000"))


def emp_scenarios():
    place = {"name": "emp_tower: placed as a single block", "level": 1,
             "covers": ["placed from BJiQi (emp_tower)", EMP_PLACE],
             "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:emp_tower"]}, {"wait": 10},
                       {"expect_block": [1, 1, 1, "rustbm:emp_tower"]},
                       {"expect_blocks": [0, 1, 0, 2, 2, 2, "rustbm:emp_tower", "==1"]},
                       {"expect_blocks": [0, 1, 0, 2, 2, 2, "rustbm:multiblock_filler", "==0"]}]}
    discharge = {"name": "emp_tower: full joules and a redstone pulse empty it", "level": 3, "covers": [EMP_CHARGE],
                 "steps": [*emp_setup("joules:1000000,radius:10"), *PULSE, read("joules", "j"), {"expect_value": "$j == 0"}]}
    keep = {"name": "emp_tower: under its max joules a pulse does nothing", "level": 3, "covers": [EMP_CHARGE],
            "steps": [*emp_setup("joules:999999,radius:10"), *PULSE, read("joules", "j"), {"expect_value": "$j == 999999"}]}
    both = {"name": "emp_tower: mode both empties a machine within the radius, not one beyond it", "level": 3,
            "covers": [EMP_MODES],
            "steps": [*emp_setup("joules:1000000,radius:10", RAIL_TWO), *PULSE,
                      read("joules", "a", (4, 1, 1)), read("joules", "b", (14, 1, 1)),
                      {"expect_value": "$a == 0"}, {"expect_value": "$b == 400000"}]}
    missiles = {"name": "emp_tower: mode missiles only does not drain a machine", "level": 3, "covers": [EMP_MODES],
                "steps": [*emp_setup("joules:1000000,radius:10,mode:1", RAIL_TWO), *PULSE,
                          read("joules", "a", (4, 1, 1)), {"expect_value": "$a == 400000"}]}
    electricity = {"name": "emp_tower: mode electricity drains a machine within the radius", "level": 3,
                   "covers": [EMP_MODES],
                   "steps": [*emp_setup("joules:1000000,radius:10,mode:2", RAIL_TWO), *PULSE,
                             read("joules", "a", (4, 1, 1)), {"expect_value": "$a == 0"}]}
    clamp_hi = {"name": "emp_tower: a radius of 999 is clamped to 150 (max 2000000 J, so 2000000 J discharges)",
                "level": 3, "covers": [EMP_MODES],
                "steps": [*emp_setup("joules:2000000,radius:999"), *PULSE, read("joules", "j"), {"expect_value": "$j == 0"}]}
    clamp_lo = {"name": "emp_tower: a radius of 1 is clamped to 10 (a machine 3 blocks off is drained)", "level": 3,
                "covers": [EMP_MODES],
                "steps": [*emp_setup("joules:1000000,radius:1", (((4, 1, 1), "joules:400000"),)), *PULSE,
                          read("joules", "a", (4, 1, 1)), {"expect_value": "$a == 0"}]}
    buttons = {"name": "emp_tower: right-click opens the screen; the three buttons set mode 1, 2 and 0", "level": 4,
               "covers": [EMP_GUI],
               "steps": [*emp_setup(None), {"interact": [1, 1, 1]}, {"wait": 10},
                         {"click_at": [36, 83], "size": [176, 166]}, {"wait": 5}, read("mode", "m1"),
                         {"expect_value": "$m1 == 1"},
                         {"click_at": [95, 83], "size": [176, 166]}, {"wait": 5}, read("mode", "m2"),
                         {"expect_value": "$m2 == 2"},
                         {"click_at": [148, 83], "size": [176, 166]}, {"wait": 5}, read("mode", "m3"),
                         {"expect_value": "$m3 == 0"}]}
    radius_field = {"name": "emp_tower: a typed radius is kept", "level": 4, "covers": [EMP_GUI],
                    "steps": [*emp_setup("radius:10"), {"interact": [1, 1, 1]}, {"wait": 10},
                              {"click_at": [87, 34], "size": [176, 166]},
                              {"key": "backspace"}, {"key": "backspace"}, {"ctl": ["type", "120"], "at": [0, 0, 0]}, {"wait": 5}, {"key": "escape"}, {"wait": 5},
                              read("radius", "r"), {"expect_value": "$r == 120"}]}
    # A hand-fired missile flies straight up 6 blocks off the tower, clear of the hills (radius 150: a smaller pulse is outrun), so the pulse meets it in flight.
    blast = {"name": "emp_tower: a pulse in mode both removes a missile in flight and drains a machine in radius", "level": 4, "area": [18, 10],
             "covers": [EMP_BLAST],
             "steps": [*emp_setup("joules:2000000,radius:150,mode:0", RAIL_TWO), {"tp": [6, 1, 4]}, {"look": [180, -90]},
                       {"command": "gamemode survival"}, *held("rustbm:rocket_launcher[custom_data={joules:100000}]"),
                       {"give": "rustbm:condensed_missile", "count": 1}, {"use_item": True}, {"wait": 2},
                       {"expect_entity": [MISSILE_TAG, "==1"], "radius": 400}, *PULSE,
                       {"expect_entity": [MISSILE_TAG, "==0"], "radius": 400},
                       # The wave takes ~145 ticks to reach the machine at radius 150 (50,000 cells per tick), so wait for it.
                       {"wait": 200},
                       read("joules", "a", (4, 1, 1)), {"expect_value": "$a == 0"}]}
    saved = saved_set("emp_tower", "emp_tower", "radius:50,mode:2", ["radius[^a-z]+50", "mode[^a-z]+2"], [EMP_SAVED])
    no_use = {"name": "emp_tower: a stick used on it does nothing and its joules stay", "level": 2,
              "covers": ["no item use"],
              "steps": [*emp_setup("joules:500000,radius:10"), *held("minecraft:stick"),
                        {"use": "minecraft:stick", "on": [1, 1, 1]}, {"wait": 5},
                        {"expect_block": [1, 1, 1, "rustbm:emp_tower"]}, read("joules", "j"),
                        {"expect_value": "$j == 500000"}]}
    # The three neighbours in turn: each feed raises the joules, the one before is removed first.
    sides = {"name": "emp_tower: takes EU from the west, north and top neighbours", "level": 6,
             "with": ["inrustrialcraft_2"],
             "covers": ["receives EU from any side unless the consuming side list narrows it (base, not read)"],
             "steps": [*emp_setup(None),
                       {"setblock": [0, 1, 1, "inrustrialcraft_2:batbox[facing=east]"]}, merge("energy:40000", (0, 1, 1)),
                       {"wait": 40}, read("joules", "w"), {"expect_value": "$w > 0"},
                       {"setblock": [0, 1, 1, "minecraft:air"]},
                       {"setblock": [1, 1, 0, "inrustrialcraft_2:batbox[facing=south]"]}, merge("energy:40000", (1, 1, 0)),
                       {"wait": 40}, read("joules", "n"), {"expect_value": "$n > $w"},
                       {"setblock": [1, 1, 0, "minecraft:air"]},
                       {"setblock": [1, 2, 1, "inrustrialcraft_2:batbox[facing=down]"]}, merge("energy:40000", (1, 2, 1)),
                       {"wait": 40}, read("joules", "t"), {"expect_value": "$t > $n"}]}
    recipe = crafted("emp_tower", "crafted as rcp-emp-tower, behind config toggle 'EMP Tower'", "emp_tower")
    return [place, discharge, keep, both, missiles, electricity, clamp_hi, clamp_lo, buttons, radius_field,
            saved, no_use, sides, blast, recipe]


# ---- missile coordinator -------------------------------------------------------------------------

def coordinator_scenarios():
    place = {"name": "missile_coordinator: placed as a single block", "level": 1,
             "covers": ["placed from BJiQi (missile_coordinator)", COORD_PLACE],
             "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:missile_coordinator"]}, {"wait": 10},
                       {"expect_block": [1, 1, 1, "rustbm:missile_coordinator"]}]}
    # No block entity: the saved value is the block's facing state, read back with a block-state test.
    saved = {"name": "missile_coordinator: its facing state survives a chunk reload", "level": 5, "covers": [COORD_SAVED],
             "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:missile_coordinator[facing=east]"]}, {"wait": 10},
                       {"reload_chunk": True}, {"wait": 10},
                       {"ctl": ["command", "execute if block {x} {y} {z} rustbm:missile_coordinator[facing=east] run say SAVED"],
                        "at": [1, 1, 1], "expect": "SAVED"}]}
    # The original's wrench does not turn it (BJiQi#onUseWrench only acts on IBlockActivate tiles): it stays north.
    rotate = {"name": "missile_coordinator: a wrench right-click leaves it facing north", "level": 6,
              "with": ["inrustrialcraft_2"], "covers": [COORD_ROTATE],
              "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:missile_coordinator[facing=north]"]}, {"wait": 10},
                        {"expect_block": [1, 1, 1, "facing[^a-z]+north"]},
                        {"use": "inrustrialcraft_2:wrench", "on": [1, 1, 1]}, {"wait": 5},
                        {"expect_block": [1, 1, 1, "facing[^a-z]+north"]}]}
    # Placement sets the facing from the placer's yaw: a player at z 3 looks north (yaw 180) and the block faces north;
    # from x 3 the player looks west (yaw 90) and it faces west. The block is cleared between the two placements.
    placed = {"name": "missile_coordinator: placed from two yaws, it faces north, then west", "level": 1, "covers": [COORD_PLACE],
              "steps": [FLOOR, {"hold": "rustbm:missile_coordinator"}, {"use": "rustbm:missile_coordinator", "on": [1, 0, 1]}, {"wait": 10},
                        {"expect_block": [1, 1, 1, "facing[^a-z]+north"]},
                        {"setblock": [1, 1, 1, "minecraft:air"]}, {"tp": [3, 1, 1]},
                        {"hold": "rustbm:missile_coordinator"}, {"use": "rustbm:missile_coordinator", "on": [1, 0, 1]}, {"wait": 10},
                        {"expect_block": [1, 1, 1, "facing[^a-z]+west"]}]}
    # Level 3 with no claimed attribute: it checks only that the block keeps its state with no redstone (no tick of its own).
    idle = {"name": "missile_coordinator: with no redstone it keeps its facing for 60 ticks", "level": 3, "covers": [],
            "steps": [FLOOR, {"setblock": [1, 1, 1, "rustbm:missile_coordinator[facing=east]"]}, {"wait": 60},
                      {"ctl": ["command", "execute if block {x} {y} {z} rustbm:missile_coordinator[facing=east] run say KEPT"],
                       "at": [1, 1, 1], "expect": "KEPT"}]}
    # Placed facing the player, a plain right-click opens no screen and keeps the facing for 100 ticks (no tick of its own).
    faces = {"name": "missile_coordinator: placed facing the player, a right click opens no screen and keeps its facing for 100 ticks",
             "level": 3, "covers": [COORD_BLOCK],
             "steps": [FLOOR, {"tp": [1, 1, 3]}, {"look": [180, 0]}, {"setblock": [1, 1, 1, "rustbm:missile_coordinator[facing=south]"]},
                       {"wait": 10}, {"ctl": ["look-at", "{x}.5", "{y}.5", "{z}.5"], "at": [1, 1, 1]}, {"wait": 5},
                       {"interact": [1, 1, 1], "keep": True}, {"wait": 10},
                       {"ctl": ["state"], "at": [1, 1, 1], "expect": '"screen": "playing"'},
                       {"wait": 90}, {"expect_block": [1, 1, 1, "facing[^a-z]+south"]}]}
    return [place, saved, rotate, placed, idle, faces]


# ---- held devices -------------------------------------------------------------------------------

def gun_scenarios():
    scan = {"name": "radar_gun: right-click in air scans and spends joules", "level": 2, "covers": [GUN_SCAN],
            "steps": [*held("rustbm:radar_gun[custom_data={joules:80000}]"), read_held("joules", "j0"),
                      {"look": [0, 60]}, {"use_item": True}, {"wait": 10}, read_held("joules", "j1"),
                      {"expect_value": "$j0 - $j1 == 1000"}]}
    panel_steps = [FLOOR, {"setblock": [2, 1, 2, "rustbm:launcher_control_panel_t2"]}, {"wait": 10},
                   *held("rustbm:radar_gun[custom_data={joules:80000}]"),
                   {"look": [0, 60]}, {"use_item": True}, {"wait": 10},
                   {"use": "rustbm:radar_gun", "on": [2, 1, 2]}, {"wait": 5},
                   {"expect_data": [2, 1, 2, "target[^a-z]+\\["]}]
    panel = {"name": "radar_gun: right-click on a control panel sends the saved coordinate as its target", "level": 2,
             "covers": [GUN_PANEL], "steps": panel_steps}
    xyz = {"name": "radar_gun: the scanned coordinate is saved as x and z", "level": 5, "covers": [GUN_XYZ],
           "steps": [*held("rustbm:radar_gun[custom_data={joules:80000}]"), {"look": [0, 60]}, {"use_item": True}, {"wait": 10},
                     read_held("x", "gx"), read_held("z", "gz"),
                     {"expect_value": "$gx > -30000000"}, {"expect_value": "$gz > -30000000"}]}
    store = {"name": "radar_gun: a right click in the air stores the coordinate it scanned", "level": 2,
             "covers": ["right click stores a target coord (getSavedCoord)"],
             "steps": [*held("rustbm:radar_gun[custom_data={joules:80000}]"), {"look": [0, 60]}, {"use_item": True},
                       {"wait": 10}, read_held("x", "gx"), {"expect_value": "$gx > -30000000"}]}
    feeds = crafted_all(["rocket_launcher", "laser_designator", "radar_station"],
                        "input of rcp-rocket-launcher, rcp-laser-designator, rcp-radar-station", "radar_gun")
    # A wall 30 blocks south is the block the gun aims at; the panel's target must then be that same block.
    aim = {"name": "radar_gun: a block 30 blocks off is saved by the gun and sent to the panel as its target", "level": 4,
           "covers": ["feeds launcher targets through the frequency and launcher slices"],
           "steps": [FLOOR, ctl("execute positioned {x} {y} {z} run fill ~ ~ ~3 ~ ~2 ~29 minecraft:air"),
                     ctl("execute positioned {x} {y} {z} run fill ~-1 ~ ~30 ~1 ~3 ~30 minecraft:stone"),
                     {"setblock": [2, 1, 2, "rustbm:launcher_control_panel_t2"]}, {"wait": 10},
                     *held("rustbm:radar_gun[custom_data={joules:80000}]"), {"look": [0, 0]}, {"use_item": True}, {"wait": 10},
                     read_held("x", "gx"), read_held("z", "gz"),
                     {"use": "rustbm:radar_gun", "on": [2, 1, 2]}, {"wait": 5},
                     read("target[0]", "tx", (2, 1, 2)), read("target[2]", "tz", (2, 1, 2)),
                     {"expect_value": "$tx == $gx"}, {"expect_value": "$tz == $gz"}]}
    return [scan, panel, xyz, store, feeds, aim,
            give_check("radar_gun", None)]


def laser_scenarios():
    freq = {"name": "laser_designator: right-click a launcher takes its frequency", "level": 2, "covers": [LASER_FREQ, "sets the missile target (IItemFrequency)"],
            "steps": [FLOOR, {"setblock": [2, 1, 2, "rustbm:launcher_control_panel_t2"]}, {"wait": 10},
                      merge("frequency:1234", (2, 1, 2)), {"wait": 5}, *held("rustbm:laser_designator"),
                      {"use": "rustbm:laser_designator", "on": [2, 1, 2]}, {"wait": 5},
                      read_held("frequency", "f"), {"expect_value": "$f == 1234"}]}
    # A cruise launcher of the same frequency, ready to fire, and a wall 28 blocks south for the player to look at.
    setup = [FLOOR,
             ctl("execute positioned {x} {y} {z} run fill ~ ~ ~3 ~ ~2 ~29 minecraft:air"),
             ctl("execute positioned {x} {y} {z} run fill ~-1 ~ ~30 ~1 ~3 ~30 minecraft:stone"),
             {"setblock": [2, 1, 2, "rustbm:cruise_launcher"]}, {"wait": 20},
             merge('frequency:1234,joules:800000,Items:[{{Slot:0b,id:"rustbm:condensed_missile",count:1}}]', (2, 1, 2)),
             {"wait": 10}]
    strike_steps = [*setup, *held("rustbm:laser_designator[custom_data={joules:60000,frequency:1234}]"), read_held("joules", "j0"),
                    {"look": [0, 0]}, {"use_item": True}, {"wait": 10}, read_held("joules", "j1")]
    strike = {"name": "laser_designator: right-click in air calls a strike and spends joules", "level": 2,
              "covers": [LASER_STRIKE], "steps": [*strike_steps, {"expect_value": "$j0 - $j1 == 5000"}]}
    timer = {"name": "laser_designator: after the countdown a missile is launched", "level": 3, "covers": [LASER_TIMER],
             "steps": [*strike_steps, {"expect_container": [2, 1, 2, "rustbm:condensed_missile", "==1"]}, {"wait": 140},
                       # The launch takes the missile from the slot and spends the launcher's charge.
                       {"expect_container": [2, 1, 2, "rustbm:condensed_missile", "==0"]},
                       read("joules", "jl", (2, 1, 2)), {"expect_value": "$jl < 800000"}]}
    saved = {"name": "laser_designator: the frequency and strike state are in its data", "level": 5,
             "covers": [LASER_SAVED],
             "steps": [*strike_steps, read_held("frequency", "f"), read_held("launcherCountDown", "s"),
                       {"expect_value": "$f == 1234"}, {"expect_value": "$s > 0"}]}
    recipe = crafted("laser_designator", "crafted as rcp-laser-designator", "laser_designator")
    # The player stands 3 blocks east of the station: its dot is 0.4 px off the centre, the station's own dot sits on
    # the centre (machine reach 2 px), so the click at x 78 labels only the player's dot.
    area = [0.58, 0.08, 0.98, 0.34]
    # Charged before every look: 300 W drinks the 5000 J in some 330 ticks.
    open_map = [merge("joules:5000", (1, 1, 1)), {"interact": [1, 1, 1]}, {"wait": 10}, {"ctl": ["state"], "at": [0, 0, 0], "expect": '"screen": "container"'}, {"click_at": [78, 87], "size": [256, 166]},
                {"wait": 5}]
    hide = {"name": "laser_designator: a player holding it is left off the radar screen", "level": 4,
            "covers": ["hides the holder from radar scans (implements IItemFrequency)"],
            "steps": [*radar_setup("joules:5000"), {"command": "kill @e[type=!player]"}, {"tp": [4, 1, 1]}, {"wait": 10},
                      *open_map, {"expect_photo": {"name": "radar_seen", "region": area}}, {"key": "escape"}, {"wait": 5},
                      # The control: the same empty hand and point give the same panel.
                      *open_map, {"expect_photo": {"name": "radar_again", "diff_from": "radar_seen", "max_changed": 0, "region": area}},
                      {"key": "escape"}, {"wait": 5},
                      *held("rustbm:laser_designator"), {"wait": 40},
                      # An interact step empties the hands first: aim and click by hand to keep the designator.
                      open_map[0], {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [1, 1, 1]},
                      {"ctl": ["mouse", "right", "click"]}, *open_map[2:], {"expect_photo": {"name": "radar_hidden", "diff_from": "radar_seen", "min_changed": 20, "region": area}},
                      {"key": "escape"}, {"wait": 5}]}
    return [freq, strike, timer, saved, recipe, hide,
            give_check("laser_designator", None)]


DETONATOR_LOCK = [FLOOR, {"setblock": [2, 1, 2, "rustbm:condensed_explosives"]}, {"wait": 5},
                  *held("rustbm:remote_detonator[custom_data={joules:50000}]"), read_held("joules", "j0"),
                  {"key": "shift", "action": "down"}, {"use": "rustbm:remote_detonator", "on": [2, 1, 2]},
                  {"key": "shift", "action": "up"}, {"wait": 5}, read_held("joules", "j1")]


def detonator_scenarios():
    lock = {"name": "remote_detonator: sneak right-click locks an explosive for 1500 J", "level": 2, "covers": [DET_LOCK],
            "steps": [*DETONATOR_LOCK, {"expect_value": "$j0 - $j1 == 1500"}]}
    fire = {"name": "remote_detonator: right-click in air fires the locked explosive", "level": 2,
            "covers": [DET_FIRE, "stores coords (setSavedCoords, getSavedCoord) to detonate remotely"],
            "steps": [*DETONATOR_LOCK, {"use_item": True}, {"wait": 10}, read_held("joules", "j2"),
                      {"expect_entity": ["minecraft:tnt", ">=1"], "radius": 8},
                      {"expect_value": "$j1 - $j2 == 1500"}]}
    saved = {"name": "remote_detonator: the locked coordinate is saved as x", "level": 5, "covers": [DET_XYZ],
             "steps": [*DETONATOR_LOCK, read_held("x", "dx"), {"expect_value": "$dx > -30000000"}]}
    trigger = {"name": "remote_detonator: a fired lock lights the explosive block it holds", "level": 4,
               "covers": ["triggers the explosive block of the carriers slice"],
               "steps": [*DETONATOR_LOCK, {"use_item": True}, {"wait": 10},
                         {"expect_entity": ["minecraft:tnt", ">=1"], "radius": 8}]}
    feeds = crafted("laser_designator", "input of rcp-laser-designator", "remote_detonator")
    return [lock, fire, saved, trigger, feeds,
            give_check("remote_detonator", None)]


def click_missile(button):
    """Clicks the missile that waits at the wall: look down at it from where it was fired."""
    return [{"command": "tp @s ~ ~ ~ 0 25"}, {"ctl": ["mouse", button, "click"]}, {"wait": 1}]


def held_missile(click):
    """A shot at a wall 3 blocks ahead, then `click` on the missile with a charged defuser; ends with the missile seen
    after the click. A missile that meets a wall waits there until its 10 protection ticks are over: the only time it
    stays in reach. At one tick a second, with raw ctl steps (a use_item step waits 5 ticks of its own)."""
    return [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~4 ~3 ~3 ~5 minecraft:stone"], "at": [0, 0, 0]},
            {"command": "gamemode survival"}, {"tp": [1, 1, 1]},
            {"give": "rustbm:rocket_launcher[custom_data={joules:100000}]", "count": 1},
            {"give": "rustbm:shrapnel_missile", "count": 1}, {"give": "rustbm:defuser[custom_data={joules:80000}]", "count": 1},
            {"ctl": ["select", "rustbm:defuser"]}, {"wait": 5}, read_held("joules", "j0"),
            {"ctl": ["select", "rustbm:rocket_launcher"]}, {"command": "tp @s ~ ~ ~ 0 0"}, {"wait": 5},
            {"command": "tick rate 1"}, {"ctl": ["use-item"]}, {"ctl": ["select", "rustbm:defuser"]}, {"wait": 2},
            *click, {"expect_entity": [MISSILE_TAG, "==1"], "radius": 16}]


# Gone before its protection ends: its blast would kill the player.
MISSILE_END = [{"command": "kill @e[type=minecraft:item_display,tag=icbm_missile]"}, {"command": "tick rate 60"}, {"wait": 5},
               read_held("joules", "j1"), {"expect_value": "$j0 - $j1 == 2000"}]


def defuser_missile_scenario():
    """Right-click a flying missile with a charged defuser: 2000 J spent, the missile is still there (no EDaoDan branch)."""
    return {"name": "defuser: a right-click on a flying missile spends 2000 J and the missile stays", "level": 2,
            "covers": ["a missile clicked with it is charged but not defused (no branch for EDaoDan)"],
            "steps": held_missile(click_missile("right")) + MISSILE_END}


def defuser_scenarios():
    no_charge = {"name": "defuser: with no charge a left-click refuses", "level": 4, "covers": [DEF_NO_CHARGE],
                 "steps": [FLOOR, {"summon": "minecraft:pig", "at": [2, 1, 2]},
                           {"give": "rustbm:defuser", "count": 1}, {"hold": "rustbm:defuser"},
                           {"attack": "minecraft:pig", "radius": 4},
                           {"expect_message": "Defuser out of electricity!"}]}
    no_power = {**no_charge, "level": 3, "covers": ['out of power prints "Defuser out of electricity!"']}
    explode = {"name": "defuser: a left-click on a lit explosive drops its item, removes it and spends 2000 J",
               "level": 2, "covers": [DEF_EXPLODE, "left-click on an entity costs 2000.0 J when above 2000.0 J"],
               "steps": [FLOOR, {"setblock": [2, 1, 2, "rustbm:shrapnel_explosives"]}, {"wait": 5},
                         {"tp": [1, 1, 0]}, {"wait": 5}, {"look": [-27, 27]},
                         *held("minecraft:flint_and_steel"), {"use": "minecraft:flint_and_steel", "on": [2, 1, 2]},
                         {"wait": 5}, {"expect_entity": ["minecraft:tnt", "==1"], "radius": 6},
                         *held("rustbm:defuser[custom_data={joules:80000}]"),
                         read_held("joules", "j0"), {"look": [-27, 27]},
                         {"ctl": ["mouse", "left", "click"]}, {"wait": 5},
                         read_held("joules", "j1"), {"expect_value": "$j0 - $j1 == 2000"},
                         {"expect_entity": ["minecraft:tnt", "==0"], "radius": 6},
                         {"expect_entity": ["minecraft:item,nbt={Item:{id:\"rustbm:shrapnel_explosives\"}}", "==1"],
                          "radius": 6}]}
    charge = {"name": "defuser: its joules are kept in the item", "level": 5,
              "covers": ["energy in the item NBT (IC2 electric item)"],
              "steps": [*held("rustbm:defuser[custom_data={joules:80000}]"), read_held("joules", "j"),
                        {"expect_value": "$j == 80000"}]}
    recipe = crafted("defuser", "crafted as rcp-defuser", "defuser")
    # covers stays empty: the attribute also names the lit-block case, which these do not check.
    tnt = {"name": "defuser: a left-click on a primed TNT drops TNT, removes it and spends 2000 J", "level": 2, "covers": [],
           "steps": [FLOOR, *held("rustbm:defuser[custom_data={joules:80000}]"), read_held("joules", "j0"),
                     {"summon": "minecraft:tnt", "at": [1, 1, 2], "nbt": "{fuse:200}"}, {"wait": 5},
                     {"tp": [1, 1, 0]}, {"wait": 5}, {"look": [0, 29]},
                     {"ctl": ["mouse", "left", "click"]}, {"wait": 5},
                     {"expect_entity": ["minecraft:tnt", "==0"], "radius": 6},
                     {"expect_entity": ["minecraft:item", ">=1"], "radius": 6}, read_held("joules", "j1"),
                     {"expect_value": "$j0 - $j1 == 2000"}]}
    cart = {"name": "defuser: a left-click on a primed rustbm minecart cuts its fuse and it does not explode", "level": 2,
            "covers": ["left-click on a cart primes off and cuts its fuse"],
            "steps": [FLOOR, {"setblock": [1, 1, 2, "minecraft:rail"]},
                      *held("rustbm:condensed_minecart"), {"use": "rustbm:condensed_minecart", "on": [1, 1, 2]}, {"wait": 5},
                      {"tp": [1, 1, 0]}, {"wait": 5}, *held("rustbm:defuser[custom_data={joules:80000}]"),
                      read_held("joules", "j0"), {"look": [0, 39]},
                      # primed last, and slowed down: the fuse is shorter than the time it takes to get the defuser in hand
                      {"command": "tick rate 5"},
                      {"setblock": [2, 1, 2, "minecraft:redstone_block"]}, {"setblock": [2, 1, 2, "minecraft:air"]},
                      {"ctl": ["mouse", "left", "click"]}, {"wait": 5}, {"command": "tick rate 60"}, read_held("joules", "j1"),
                      {"expect_value": "$j0 - $j1 == 2000"}, {"wait": 80},
                      # A defused cart stays (the fuse is cut, nothing drops); a cart whose fuse ran out is gone and leaves a crater.
                      {"expect_entity": ["minecraft:minecart", "==1"], "radius": 6},
                      {"expect_block": [1, 0, 2, "minecraft:stone"]}]}
    # The three defuse cases in one run: each part holds a fresh defuser and checks its own 2000 J.
    cases = {"name": "defuser: lit, primed TNT and cart are each defused in one run", "level": 2,
             "covers": ["lit explosive: drops its explosive item and is removed; primed TNT: drops TNT and is removed; "
                        "minecart: setPrimed(false) and setFuse(-1)"],
             "steps": [*explode["steps"], *tnt["steps"], *cart["steps"]]}
    # A hand-held launch of a missile that flies: the condensed one has fuse 1 and blows up on its pad, so nothing is left
    # to click (trace p13f7: used up, gone within 8 ticks). The launch goes up and along +z (as fire_steps), and the defuser
    # is clicked at once, with no wait, while the missile is still within reach of the player.
    missile = {"name": "defuser: a left-click on a flying missile spends 2000 J and the missile still flies", "level": 2,
               # covers stays empty: a missile on its launcher pad is a bare item_display with no interaction entity
               # (sync_missile spawns none), so a left click on it cannot reach the defuser: the "missile clicked is charged but
               # not defused" text stays open.
               "covers": [], "steps": held_missile(click_missile("left")) + MISSILE_END}
    # Part one: the defuser click leaves the flying missile (the scenario above). Part two: the same flight is stopped by a
    # region ban on missiles, the one protection that removes it (the anti_ballistic_missile banned-spot steps).
    ban = "rustbm ban -30000000 -64 -30000000 30000000 319 30000000 missile"
    region = {"name": "defuser: a flying missile survives the defuser click and is stopped only by a region ban on missiles",
              "level": 4, "covers": ["missiles are stopped only by region protection, never by the defuser"],
              # A banned missile drops as its item; one that blew up at the wall would leave none.
              "steps": [{"command": "kill @e[type=minecraft:item,distance=..40]"}, *held_missile(click_missile("left")),
                        {"command": ban}, {"wait": 2},
                        {"expect_entity": [MISSILE_TAG, "==0"], "radius": 400},
                        {"expect_entity": ['minecraft:item,nbt={Item:{id:"rustbm:shrapnel_missile"}}', "==1"], "radius": 16},
                        {"command": ban.replace("ban ", "unban ", 1)}, *MISSILE_END]}
    return [no_charge, no_power, explode, charge, recipe, give_check("defuser", None), tnt, cart, cases, missile, region]


def tracker_scenarios():
    track_steps = [FLOOR, {"summon": "minecraft:pig", "at": [2, 1, 2]}, {"wait": 10},
                   *held("rustbm:tracker[custom_data={joules:100000}]"), {"attack": "minecraft:pig", "radius": 4}]
    track = {"name": "tracker: left-click on a mob starts tracking it", "level": 2, "covers": [TRK_TRACK, TRK_CLICK],
             "steps": [*track_steps, {"expect_message": "Now tracking"}]}
    drain = {"name": "tracker: tracking drains 0.05 J a tick (about 5 J in 100 ticks)", "level": 3, "covers": [TRK_DRAIN],
             "steps": [*track_steps, read_held("joules", "j0"), {"wait": 100}, read_held("joules", "j1"),
                       {"expect_value": "$j0 - $j1 >= 4"}]}
    # Starts with 0.12 J: two ticks of drain take it under 0.05 J, and draining then stops (never below 0).
    low = {"name": "tracker: tracking drains 0.05 J a tick and stops below 0.05 J", "level": 3,
           "covers": ["while tracking, drains 0.05 J per tick and stops below 0.05 J"],
           "steps": [FLOOR, {"summon": "minecraft:pig", "at": [2, 1, 2]}, {"wait": 10},
                     *held("rustbm:tracker[custom_data={joules:0.12f}]"), {"attack": "minecraft:pig", "radius": 4},
                     {"wait": 60}, read_held("joules", "j"), {"expect_value": "$j >= 0"}, {"expect_value": "$j < 0.05"}]}
    save = {"name": "tracker: the tracked entity's session id is saved in the item", "level": 5, "covers": [TRK_SAVE],
            "steps": [*track_steps, read_held("trackingEntity", "t"), {"expect_value": "$t >= 0"}]}
    # the lodestone needle's block is within a block of the tracked pig (checked by the pig's Pos[0] and the needle's x)
    needle = {"name": "tracker: the needle targets the tracked pig's block", "level": 3, "covers": [TRK_NEEDLE],
              "steps": [*track_steps, {"wait": 20},
                        {"data": {"entity": "@e[type=pig,limit=1,distance=..6]", "path": "Pos[0]"}, "save": "px"},
                        {"command": "data get entity @s SelectedItem",
                         "save": {"name": "lx", "regex": "lodestone_tracker[\\s\\S]*?pos\\W+(?:I;\\W*)?(-?\\d+)"}},
                        {"expect_value": "$lx - $px >= -1"}, {"expect_value": "$lx - $px <= 1"}]}
    recipe = crafted_all(["tracker", "proximity_detector"],
                         "crafted as rcp-tracker; input of rcp-proximity-detector", "tracker")
    # A fresh tracker held with no click: with no other mob near, what it tracks can only be its holder (the player).
    holder = {"name": "tracker: a fresh tracker held with no click tracks its holder", "level": 2,
              "covers": ["created item tracks its holder"],
              "steps": [FLOOR, *held("rustbm:tracker[custom_data={joules:100000}]"), {"wait": 40},
                        read_held("trackingEntity", "t"), {"expect_value": "$t >= 0"},
                        {"data": {"entity": "@s", "path": "Pos[0]"}, "save": "px"},
                        {"command": "data get entity @s SelectedItem",
                         "save": {"name": "lx", "regex": "lodestone_tracker[\\s\\S]*?pos\\W+(?:I;\\W*)?(-?\\d+)"}},
                        {"expect_value": "$lx - $px >= -1"}, {"expect_value": "$lx - $px <= 1"}]}
    # The stored id is the pig's session id: a chunk reload gives the pig a new one, nothing clears the stored id, and the
    # tracker stops draining (the original's quirk, kept; flagged in the spec). Drains 1 J in 20 ticks before the reload.
    lost = {"name": "tracker: tracking stops draining after a chunk reload (the stored id no longer resolves)", "level": 5,
            "covers": ["lost after reload (quirk kept, flagged)"],
            "steps": [*track_steps, {"wait": 10}, read_held("joules", "a"), {"wait": 20}, read_held("joules", "b"),
                      {"expect_value": "$a - $b >= 0.5"},
                      {"reload_chunk": True}, {"wait": 10}, read_held("joules", "c"), {"wait": 40}, read_held("joules", "d"),
                      {"expect_value": "$c - $d < 0.01"}]}
    return [track, drain, low, save, needle, recipe, holder, lost, give_check("tracker", None)]


def blocks():
    yield block("radar_station", "Radar Station", f"{JAVA_EXPLOSION}: rustbm.zhapin.jiqi.TLeiDaTai (BJiQi.LeiDaTai)",
                "none", "Radar.png",
                {"size": [256, 166], "title": "Radar Station", "slots": [], "gauges": []},
                {"role": "consumer", "in": ["all"], "out": []}, radar_scenarios())
    yield block("emp_tower", "EMP Tower", f"{JAVA_EXPLOSION}: rustbm.zhapin.jiqi.TDianCiQi (BJiQi.DianCiQi)",
                "none", "EMPTower.png",
                {"size": [176, 166], "title": "EMP Tower", "slots": [], "gauges": []},
                {"role": "storage", "in": ["all"], "out": []}, emp_scenarios())
    yield block("missile_coordinator", "Missile Coordinator",
                f"{JAVA_EXPLOSION}: rustbm.zhapin.jiqi.TYinDaoQi (BJiQi.YinDaoQi)",
                "all", "missile_coordinator_off.png", None,
                {"role": "consumer", "in": ["all"], "out": []}, coordinator_scenarios())


def items():
    yield item("radar_gun", "radarGun", f"{JAVA_EXPLOSION}: rustbm.zhapin.dianqi.ItLeiDaQiang", f"{ITEM_SHEET}#3",
               "right-click in air scans the block under the cursor within 1000 blocks; right-click on a control panel "
               "or cruise launcher sends the saved coordinate as the target", gun_scenarios())
    yield item("laser_designator", "laserDesignator", f"{JAVA_EXPLOSION}: rustbm.zhapin.dianqi.ItLeiSheZhiBiao", f"{ITEM_SHEET}#6",
               "right-click a launcher to take its frequency; right-click in air to call an air strike", laser_scenarios())
    yield item("remote_detonator", "remoteDetonator", f"{JAVA_EXPLOSION}: rustbm.zhapin.dianqi.ItYaoKong", f"{ITEM_SHEET}#4",
               "sneak right-click an explosive to lock it; right-click in air to fire the locked explosive",
               detonator_scenarios())
    yield item("defuser", "defuser", f"{JAVA_EXPLOSION}: rustbm.zhapin.dianqi.ItJieJa", f"{ITEM_SHEET}#5",
               "left-click an explosive or a cart to defuse it (2000 J)", defuser_scenarios() + [defuser_missile_scenario()])
    yield item("tracker", "tracker", f"{JAVA_CONTRACTION}: rustbm.core.ItGenZongQi", "rustbm/textures/tracker.png#0",
               "left-click an entity to track it (0.05 J); its needle points at the tracked entity", tracker_scenarios())


if __name__ == "__main__":
    for b in blocks():
        write(b["id"], b)
    for i in items():
        write(i["id"], i)

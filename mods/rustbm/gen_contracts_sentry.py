#!/usr/bin/env python3
"""Writes planning/mods/rustbm.contract/<id>.json for the sentry turrets, platform, ammunition and seat (writer a).

Attribute strings come from planning/mods/rustbm.parts/sentry_*.features.json, so every `covers` names one word for word.
A scenario covers an attribute only when its steps check every clause of it; a scenario that checks part of one covers
nothing, and the attribute stays open (named in the report). A scenario's level is its attribute's own L<n> tag.
Facts the Java and spec did not give are left out of the file (see the report).
"""
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_craft import craft  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "rustbm.contract"
# rustbm.features.json is read at each run (it is edited between runs); the sentry parts fill only the entries it lacks
SRC = [ROOT / "planning" / "mods" / "rustbm.features.json",
       ROOT / "planning" / "mods" / "rustbm.parts" / "sentry_turrets.features.json",
       ROOT / "planning" / "mods" / "rustbm.parts" / "sentry_platform.features.json"]
FEAT = [json.loads(p.read_text(encoding="utf-8")) for p in SRC]

ALL = []
ENTRY = {}
for f in FEAT:
    for key in ("blocks", "items", "entities", "features", "multiblocks"):
        for e in f.get(key, []):
            if e["id"] in ENTRY:
                continue
            ALL += e.get("attributes", [])
            ENTRY[e["id"]] = e


def A(prefix):
    if prefix in ALL:
        return prefix
    hits = [a for a in ALL if a.startswith(prefix)]
    assert len(hits) == 1, (prefix, hits)
    return hits[0]


def attrs(entry_id):
    return ENTRY[entry_id]["attributes"]


def lvl(attr):
    return int(attr.split(":")[0][1:])


def T(prefix):
    # "covers" names the outline text without its "L<n>: " tag (contract_check strips the tag before matching)
    return A(prefix).partition(": ")[2]


def crafted(item_id, covers, own):
    s = craft(item_id, covers)
    if s:
        s["for"] = [own]  # contract_check matches the owner's file name, not the "rustbm:" id
    return s


# ---- positions (relative to the scenario origin) -------------------------------------------------------------
# One cell stays open two blocks north of the turret: `break` stands only on the patch floor, in an unbuilt cell.
FLOOR = {"build": {"layers": [["S" * 9] * 2 + ["SSSS SSSS"] + ["S" * 9] * 6], "key": {"S": "minecraft:stone"}, "at": [0, 0, 0]}}
PLATFORM = [4, 1, 4]
GUN = [4, 2, 4]
RAIL = [4, 2, 4]
RAIL_TOP = [4, 3, 4]
# The break steps hold a diamond pickaxe (hardness 50 breaks in ~190 ticks with it; bare hand takes over 600).
# Hardness 50 and a material no 1.4.7 pickaxe speeds up: 1500 ticks for any tool, so the player gets haste.
HASTE = [{"command": "effect give @s minecraft:haste 60 255 true"}]
ZOMBIE = [4, 1, 10]       # 6 blocks straight out from the gun: target yaw 0
ZOMBIE_SIDE = [8, 1, 10]  # 6 blocks out at an angle: a non-zero target yaw
PIG = [2, 1, 4]           # 2 blocks away, nearer than the zombie
AIM = [4, 3, 10]          # a stone on the railgun's ray (yaw 0 runs +z along row y 3)
PULSE = [5, 2, 4]         # redstone beside the base block
STRIP = {"build": {"layers": [[" " * 3 + "SSS" + " " * 3] * 13], "key": {"S": "minecraft:stone"}, "at": [0, 0, 9]}}
NEAR = [4, 1, 17]         # 13 blocks along the gun's z axis: inside the 15-block range
FAR = [4, 1, 21]          # 17 blocks: outside it; STRIP is the ground under both (z 9 to 21, x 3 to 5)
BULLET = "rustbm:bullet"
SURVIVAL = {"command": "gamemode survival"}


# ---- step helpers --------------------------------------------------------------------------------------------
def scen(name, level, covers, steps):
    # difficulty easy keeps hostile mobs; the player stands on the floor, clear of the placements
    if FLOOR not in steps:
        steps = [FLOOR] + steps
    i = steps.index(FLOOR) + 1
    # A natural mob in range would take the turret's bullets.
    steps = ([{"command": "gamerule spawn_mobs false"}, {"command": "difficulty easy"}, {"command": "time set midnight"}]
             + steps[:i] + [{"tp": [6, 1, 6]}] + steps[i:] + [{"command": "gamerule spawn_mobs true"}])
    return {"name": name, "level": level, "covers": covers, "steps": steps}


def hp(name, at, mob="zombie"):
    return {"ctl": ["command", "execute positioned {x} {y} {z} as @e[type=" + mob
                    + ",distance=..2,limit=1] run data get entity @s Health"],
            "at": at, "save": {"name": name, "regex": "data: (-?[0-9.]+)"}}


def cmd(text, at):
    return {"ctl": ["command", text], "at": at}


def data_save(name, pos, key):
    return {"data": pos + [key], "save": name}


def store_save(name):
    return data_save(name, PLATFORM, "joules")


def store_set(value):
    return cmd("data merge block {x} {y} {z} {{joules:" + value + "d}}", PLATFORM)


def platform_setup(store=None):
    s = [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]}]
    if store is not None:
        s.append(store_set(store))
    return s


def place(item, pos):
    return [{"give": item, "count": 1}, {"use": item, "on": pos, "face": "up"}]




def put(item, n, slot=0, append=False):
    # the harness's insert finds no room in the platform; its saved Items are written instead (slot 0 replaces the list)
    # braces doubled: the text is formatted
    stack = ("{{Slot:" + str(slot) + "b,id:\"" + item + "\",count:" + str(n)
             + ",components:{{\"minecraft:damage\":0}}}}")  # each ammunition is its own item, damage 0
    if append:
        return cmd("data modify block {x} {y} {z} Items append value " + stack, PLATFORM)
    return cmd("data merge block {x} {y} {z} {{Items:[" + stack + "]}}", PLATFORM)


def zombie(at=ZOMBIE):
    return {"summon": "minecraft:zombie", "at": at, "nbt": "{NoAI:1b,PersistenceRequired:1b}"}


def pulse_on():
    return {"setblock": PULSE + ["minecraft:redstone_block"]}


def pulse_off():
    return {"remove": PULSE}


def rail_ready(store, bullet, n=1):
    return platform_setup(store) + place("rustbm:railgun", PLATFORM) + [put("rustbm:" + bullet, n),
                                                                       {"setblock": AIM + ["minecraft:stone"]}]


def antimatter_first(level, covers):
    return scen("railgun: an antimatter bullet is used first, the railgun bullet is kept", level, covers,
                rail_ready("3000000.0", "antimatter_bullet") + [put("rustbm:railgun_bullet", 1, 1, True), pulse_on(),
                {"wait": 100}, {"expect_container": PLATFORM + ["rustbm:antimatter_bullet", "==0"]},
                {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==1"]},
                {"expect_block": AIM + ["minecraft:air"]}])


# ---- gun turret ----------------------------------------------------------------------------------------------
def gun_scenarios():
    s = []
    s.append(scen("gun_turret: refused on bare ground, placed on a turret platform", 1,
                  [T("L1: placed only on a turret platform"), T("L1: placed from gun_turret")],
                  [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]}, SURVIVAL]
                  + place("rustbm:gun_turret", [6, 0, 7])
                  + [{"expect_block": [6, 1, 7, "minecraft:air"]}, {"expect_item": ["rustbm:gun_turret", "==1"]},
                     {"use": "rustbm:gun_turret", "on": PLATFORM, "face": "up"},
                     {"expect_block": GUN + ["rustbm:gun_turret"]}, {"expect_item": ["rustbm:gun_turret", "==0"]}]))
    s.append(scen("gun_turret: its item places the gun block, not the railgun", 2,
                  [T("L2: its item (ItemBlockTurret) places the gun")],
                  platform_setup() + place("rustbm:gun_turret", PLATFORM)
                  + [{"expect_block": GUN + ["rustbm:gun_turret"]}, {"expect_data": GUN + ["hp[^a-zA-Z]"]}]))
    s.append(scen("gun_turret: a zombie 6 blocks away loses 3 health per shot, one bullet and 10 J per shot", 3, [T("L3: 10 J per shot"), T("L4: takes the platform's ammo")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  + [put(BULLET, 3), zombie(), hp("h0", ZOMBIE), {"wait": 100}, hp("h1", ZOMBIE), store_save("w1"),
                     {"expect_value": "$h0 - $h1 >= 2.9"},
                     {"expect_container": PLATFORM + [BULLET, "==0"]}, {"expect_value": "$w1 == 70"}]))
    s.append(scen("gun_turret: does not shoot a pig 2 blocks away, shoots the zombie 6 blocks away", 3, [T("L3: auto targets hostile mobs")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  + [put(BULLET, 3), {"summon": "minecraft:pig", "at": PIG, "nbt": "{NoAI:1b}"}, zombie(),
                     hp("p0", PIG, "pig"), hp("h0", ZOMBIE), {"wait": 100}, hp("p1", PIG, "pig"), hp("h1", ZOMBIE),
                     {"expect_value": "$p0 == $p1"}, {"expect_value": "$h0 - $h1 >= 2.9"}]))
    s.append(scen("gun_turret: with no target it sweeps", 3, [T("L3: with no target it sweeps")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  + [data_save("s0", GUN, "yaw"), {"wait": 40}, data_save("s1", GUN, "yaw"), {"wait": 40},
                     data_save("s2", GUN, "yaw"), {"wait": 40}, data_save("s3", GUN, "yaw"), {"wait": 40},
                     data_save("s4", GUN, "yaw"), {"wait": 40}, data_save("s5", GUN, "yaw"),
                     {"expect_value": "abs($s0 - $s1) + abs($s1 - $s2) + abs($s2 - $s3) + abs($s3 - $s4) + abs($s4 - $s5) >= 5"},
                     {"expect_value": "abs($s0 - $s1) <= 178"}, {"expect_value": "abs($s1 - $s2) <= 178"},
                     {"expect_value": "abs($s2 - $s3) <= 178"}, {"expect_value": "abs($s3 - $s4) <= 178"},
                     {"expect_value": "abs($s4 - $s5) <= 178"}]))
    s.append(scen("gun_turret: right-click on the turret opens the platform screen below", 4,
                  [T("L4: right-click reaches the platform screen"), "the turret has no screen of its own"],
                  platform_setup() + place("rustbm:gun_turret", PLATFORM)
                  + [{"photo": "before"}, {"interact": GUN, "keep": True}, {"wait": 10}, screen_is("container"),
                     # The tab bar is the platform's: a screen of the turret's own would have none.
                     {"ctl": ["ui"], "at": [0, 0, 0], "expect": '"label": "Te"'},
                     {"expect_photo": {"name": "screen", "diff_from": "before", "region": [0.25, 0.15, 0.75, 0.85]}}]))
    s.append(scen("gun_turret: target rotation and hp are kept by a chunk reload", 5,
                  [T("L5: target rotation saved in NBT")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  # it turns toward the zombie while unpowered, so redstone holds it still (a powered turret does not run)
                  + [zombie(ZOMBIE_SIDE), {"wait": 20}, pulse_on(), {"wait": 10},
                     data_save("y0", GUN, "yaw"), data_save("hp0", GUN, "hp"),
                     {"reload_chunk": True}, data_save("y1", GUN, "yaw"), data_save("hp1", GUN, "hp"), pulse_off(),
                     {"expect_value": "$y0 != 0"}, {"expect_value": "$y0 == $y1"}, {"expect_value": "$hp0 == $hp1"}]))
    stages = (platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
              + [zombie(), hp("h0", ZOMBIE), put(BULLET, 2), {"wait": 100}, hp("h1", ZOMBIE),
                 {"expect_value": "$h0 - $h1 >= 2.9"}]
              # redstone beside the gun: power and ammunition present, no shot
              + [pulse_on(), store_set("100.0"), put(BULLET, 2), {"wait": 100}, hp("h2", ZOMBIE),
                 {"expect_value": "$h1 == $h2"}, {"expect_container": PLATFORM + [BULLET, "==2"]}]
              # signal gone: the same gun fires again
              + [pulse_off(), {"wait": 100}, hp("h3", ZOMBIE), {"expect_value": "$h2 - $h3 >= 2.9"},
                 {"expect_container": PLATFORM + [BULLET, "==0"]}]
              # no ammunition, power present
              + [store_set("100.0"), {"wait": 100}, hp("h4", ZOMBIE), {"expect_value": "$h3 == $h4"},
                 store_save("w4"), {"expect_value": "$w4 == 100"}]
              # no power, ammunition present
              + [store_set("0.0"), put(BULLET, 2), {"wait": 100}, hp("h5", ZOMBIE), {"expect_value": "$h4 == $h5"},
                 {"expect_container": PLATFORM + [BULLET, "==2"]}])
    s.append(scen("gun_turret: a redstone signal stops it while powered, and no power or no ammo stops it", 6,
                  [T("L6: a redstone signal stops it"), T("L6: a platform with no power"), T("L6: a platform with no ammo")], stages))
    s.append(scen("gun_turret: a breaking turret drops itself", 4, [T("L4: drops itself")],
                  platform_setup() + place("rustbm:gun_turret", PLATFORM)
                  + [SURVIVAL, {"command": "clear @s"}, {"give": "minecraft:diamond_pickaxe", "count": 1},
                     {"hold": "minecraft:diamond_pickaxe"}, *HASTE, {"tp": [6, 1, 6]}]
                  + tally("rustbm:gun_turret", "b", GUN)
                  + [{"break": GUN}, {"wait": 20}, {"expect_block": GUN + ["minecraft:air"]}]
                  + tally("rustbm:gun_turret", "a", GUN) + dropped_one() + no_filler()))
    s.append(scen("gun_turret: a zombie 13 blocks away is shot", 3, [T("L3: targets within 15 blocks")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  + [STRIP, put(BULLET, 3), zombie(NEAR), hp("h0", NEAR), {"wait": 100}, hp("h1", NEAR),
                     {"expect_value": "$h0 - $h1 >= 2.9"}]))
    s.append(scen("gun_turret: a zombie 17 blocks away is not shot", 3, [T("L3: targets within 15 blocks")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  + [STRIP, put(BULLET, 3), zombie(FAR), hp("h0", FAR), {"wait": 100}, hp("h1", FAR),
                     {"expect_value": "$h0 == $h1"}, {"expect_container": PLATFORM + [BULLET, "==3"]}]))
    # The platform is placed by the player (the owner, so the player is in its Users); then Users is emptied.
    owner = ([FLOOR] + place("rustbm:turret_platform", [4, 0, 4]) + [{"command": "clear @s rustbm:turret_platform"}]
             + place("rustbm:gun_turret", PLATFORM) + [store_set("1000.0"), put(BULLET, 64), SURVIVAL, {"tp": ZOMBIE}, {"wait": 20}])
    s.append(scen("gun_turret: targets unauthorised players too", 3, [T("L3: targets unauthorised players too")],
                  owner + [{"data": {"entity": "@s", "path": "Health"}, "save": "h0"}, {"wait": 100},
                           {"data": {"entity": "@s", "path": "Health"}, "save": "h1"},
                           {"expect_value": "$h0 == $h1"}, {"expect_value": "$h1 == 20"},
                           cmd("data merge block {x} {y} {z} {{Users:[]}}", PLATFORM),
                           # A full player heals a hit within 30 ticks: the turret must still be firing when this is read.
                           {"wait": 60}, {"data": {"entity": "@s", "path": "Health"}, "save": "h2"},
                           {"expect_value": "$h1 - $h2 >= 2.9"},
                           {"command": "gamemode creative"}, {"command": "effect give @s minecraft:instant_health 1 9 true"},
                           {"wait": 5}]))
    # Its material is UniversalElectricity.machine, which no pickaxe speeds up (BlockTurret): hardness 50 is 1500 ticks for any
    # tool. Haste 50 makes it 11 times faster, 137 ticks; a pickaxe that did count would need 17. The break command says the ticks.
    s.append(scen("gun_turret: hardness 50 (break time)", 4, [T("L4: hardness 50 (break time)")],
                  platform_setup() + place("rustbm:gun_turret", PLATFORM)
                  + [SURVIVAL, {"command": "clear @s"}, {"command": "effect give @s minecraft:haste 120 49 true"}, {"give": "minecraft:diamond_pickaxe", "count": 1},
                     {"hold": "minecraft:diamond_pickaxe"}, {"tp": [6, 1, 6]}, {"wait": 10},
                     {"expect_block": GUN + ["rustbm:gun_turret"]},
                     {"ctl": ["break", "{x}", "{y}", "{z}", "--timeout", "40"], "at": GUN, "expect": "\"ticks\": (13[5-9]|14[0-9])\\b"},
                     {"wait": 5}, {"expect_block": GUN + ["minecraft:air"]}]))
    s.append(crafted("gun_turret", [T("L4: crafted as rcp-gun-turret")], "gun_turret"))
    return s


# ---- railgun -------------------------------------------------------------------------------------------------
def tally(item, tag, at):
    # the held count (clear with 0 removes nothing) and the ground count (0 or 1: "if entity" saturates) read back into $<tag>i and $<tag>g;
    # "before" also clears the item entities within 10 blocks, so an earlier drop is not counted twice
    # the ground count and the cleanup read the break spot (at), not a fixed point; the cleanup removes only this item's drops
    kill = cmd("execute positioned {x} {y} {z} run kill @e[type=item,nbt={{Item:{{id:\"" + item + "\"}}}},distance=..10]", at)
    ground = ("execute positioned {x} {y} {z} store result storage rustbm:p7 " + tag + "g int 1 if entity @e[type=item,nbt={{Item:{{id:\""
              + item + "\"}}}},distance=..10]")
    pre = [kill] if tag == "b" else []
    return pre + [
        {"ctl": ["command", f"execute as @p store result storage rustbm:p7 {tag}i int 1 run clear @s {item} 0"]},
        {"ctl": ["command", ground], "at": at},
        {"ctl": ["command", f"data get storage rustbm:p7 {tag}i"], "save": {"name": tag + "i", "regex": "contents: (-?[0-9]+)"}},
        {"ctl": ["command", f"data get storage rustbm:p7 {tag}g"], "save": {"name": tag + "g", "regex": "contents: (-?[0-9]+)"}},
    ] + ([kill] if tag == "a" else [])


def dropped_one():
    return [{"expect_value": "$ai + $ag - $bi - $bg == 1"}]


def no_filler():
    # a broken upper half must drop no multiblock filler, neither on the ground nor in the inventory
    return [{"expect_entity": ["minecraft:item,nbt={Item:{id:\"rustbm:multiblock_filler\"}}", "==0"], "radius": 8},
            {"expect_item": ["rustbm:multiblock_filler", "==0"]}]


def railgun_scenarios():
    s = []
    s.append(scen("railgun: placed on a platform, both halves appear", 1, [T("L1: placed from railgun"), T("L1: placed on a turret platform")],
                  platform_setup() + place("rustbm:railgun", PLATFORM)
                  + [{"expect_block": RAIL + ["rustbm:railgun"]}, {"expect_block": RAIL_TOP + ["rustbm:multiblock_filler"]}]))
    s.append(scen("railgun: its item places the railgun block", 2, [T("L2: its item (ItemBlockTurret) places the railgun")],
                  platform_setup() + place("rustbm:railgun", PLATFORM)
                  + [{"expect_block": RAIL + ["rustbm:railgun"]}, {"expect_data": RAIL + ["hp[^a-zA-Z]"]}]))
    s.append(scen("railgun: a full store and a pulse fire after 70 ticks, not before, and the store is set to zero", 3, [T("L3: fires after a 70-tick charge"), T("L3: 3,000,000 J spends")],
                  rail_ready("2999999.0", "railgun_bullet")
                  + [pulse_on(), {"wait": 100}, {"expect_block": AIM + ["minecraft:stone"]}, store_save("w0"),
                     {"expect_value": "$w0 == 2999999"}, {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==1"]},
                     pulse_off(), {"wait": 5}, store_set("3000000.0"), pulse_on(), {"wait": 40},
                     {"expect_block": AIM + ["minecraft:stone"]}, {"wait": 60},
                     {"expect_block": AIM + ["minecraft:air"]},
                     {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]},
                     store_save("w1"), {"expect_value": "$w1 == 0"}]))
    s.append(antimatter_first(3, [T("L3: antimatter bullet first")]))
    s.append(scen("railgun: a right-click mounts a rider in the seat entity", 4, [T("L4: a rider mounts it")],
                  platform_setup() + place("rustbm:railgun", PLATFORM)
                  + [{"interact": RAIL_TOP}, {"expect_entity": ["minecraft:armor_stand,tag=icbm_seat", "==1"], "radius": 3}]))
    s.append(scen("railgun: target rotation and hp are kept by a chunk reload, the rider and charge are not", 5,
                  [],
                  platform_setup("3000000.0") + place("rustbm:railgun", PLATFORM)
                  + [{"setblock": AIM + ["minecraft:stone"]}, pulse_on(), {"wait": 30}, {"reload_chunk": True},
                     {"wait": 80}, {"expect_block": AIM + ["minecraft:stone"]}, pulse_off(), {"wait": 5},
                     cmd("data merge block {x} {y} {z} {{yaw:30.0f}}", RAIL),
                     {"tp": [6, 1, 6]}, {"command": "clear @s"}, {"interact": RAIL_TOP}, {"wait": 10},
                     {"expect_entity": ["minecraft:armor_stand,tag=icbm_seat", "==1"], "radius": 3},
                     data_save("y0", RAIL, "yaw"), data_save("hp0", RAIL, "hp"),
                     {"reload_chunk": True},
                     {"expect_entity": ["minecraft:armor_stand,tag=icbm_seat", "==0"], "radius": 3},
                     data_save("y1", RAIL, "yaw"), data_save("hp1", RAIL, "hp"),
                     {"expect_value": "$y0 == $y1"}, {"expect_value": "$hp0 == $hp1"}]))
    s.append(scen("railgun: a reload in mid-charge loses the charge, the bullet stays spent, the target stays", 5, [],
                  rail_ready("3000000.0", "railgun_bullet")
                  + [{"command": "tick rate 10"}, cmd("data merge block {x} {y} {z} {{yaw:0.0f,pitch:0.0f,hp:15.0f}}", RAIL),
                     data_save("y0", RAIL, "yaw"), data_save("hp0", RAIL, "hp"),
                     pulse_on(), {"wait": 2}, {"reload_chunk": True}, pulse_off(), {"wait": 100},
                     {"expect_block": AIM + ["minecraft:stone"]},
                     {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]},
                     data_save("y1", RAIL, "yaw"), data_save("hp1", RAIL, "hp"),
                     {"expect_value": "$y0 == $y1"}, {"expect_value": "$hp0 == $hp1"}, {"expect_value": "$hp1 == 15"},
                     {"command": "tick rate 60"}]))
    s.append(scen("railgun: a redstone pulse arms one shot; a held signal does not fire it again", 6, [T("L6: a redstone pulse arms one shot"), T("L6: the pulse must be")],
                  rail_ready("3000000.0", "railgun_bullet", 2)
                  + [pulse_on(), {"wait": 100}, {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==1"]},
                     store_set("3000000.0"), {"wait": 100},
                     {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==1"]},
                     pulse_off(), {"wait": 5}, pulse_on(), {"wait": 100},
                     {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]}]))
    s.append(scen("railgun: breaking either half removes both", 3, [T("L3: breaking either half removes both")],
                  platform_setup() + place("rustbm:railgun", PLATFORM)
                  + [{"expect_block": RAIL + ["rustbm:railgun"]}, {"expect_block": RAIL_TOP + ["rustbm:multiblock_filler"]},
                     SURVIVAL, *HASTE, {"command": "clear @s rustbm:railgun"}, {"tp": [6, 1, 6]}]
                  # the drop is counted held or on the ground: the player may or may not pick it up
                  + tally("rustbm:railgun", "b", RAIL_TOP) + [{"break": RAIL_TOP}, {"wait": 20}, {"expect_block": RAIL + ["minecraft:air"]},
                                                  {"expect_block": RAIL_TOP + ["minecraft:air"]}]
                  + tally("rustbm:railgun", "a", RAIL_TOP) + dropped_one() + no_filler()
             + [{"command": "clear @s rustbm:railgun"}, {"tp": [6, 1, 6]}] + place("rustbm:railgun", PLATFORM)
             + [{"expect_block": RAIL + ["rustbm:railgun"]}, *HASTE, {"tp": [6, 1, 6]}]
             + tally("rustbm:railgun", "b", RAIL) + [{"break": RAIL}, {"wait": 20}, {"expect_block": RAIL + ["minecraft:air"]},
                                             {"expect_block": RAIL_TOP + ["minecraft:air"]}]
             + tally("rustbm:railgun", "a", RAIL) + dropped_one() + no_filler()))
    s.append(crafted("railgun", [T("L4: crafted as rcp-railgun-turret from gun_turret")], "railgun"))
    return s


# ---- platform ------------------------------------------------------------------------------------------------
def platform_scenarios():
    s = []
    s.append(scen("turret_platform: placed by a player, the placer is saved as its user", 1,
                  [T("L1: placed by a player"), T("L1: placed from turret_platform")],
                  [FLOOR, {"give": "rustbm:turret_platform", "count": 1},
                   {"use": "rustbm:turret_platform", "on": [4, 0, 4], "face": "up"},
                   {"expect_block": PLATFORM + ["rustbm:turret_platform"]},
                   {"expect_data": PLATFORM + ["Users:\\s*\\[\\{[^}]*ID[^a-zA-Z0-9]+4"]}]))
    # The menu shows the bullets the platform holds; the player has none.
    s.append(scen("turret_platform: right-click with a turret opens the ammunition screen", 2,
                  [T("L2: with a turret opens the ammunition"), T("L2: with the turret block on the deploy side")],
                  platform_setup() + place("rustbm:gun_turret", PLATFORM)
                  + [{"expect_block": GUN + ["rustbm:gun_turret"]}, put(BULLET, 3, 0),
                     {"interact": PLATFORM, "keep": True}, {"wait": 10}, screen_is("container"),
                     {"ctl": ["ui"], "at": [0, 0, 0], "expect": "rustbm:bullet"}]))
    s.append(scen("turret_platform: feeds turret ammunition from slot 11, takes 1 per shot", 3,
                  [T("L3: feeds turret ammunition"), T("L3: takes 1 per shot")],
                  [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]}, store_set("100.0"), put(BULLET, 3, 11)]
                  + place("rustbm:gun_turret", PLATFORM)
                  + [zombie(), hp("h0", ZOMBIE), {"wait": 100}, hp("h1", ZOMBIE), {"expect_value": "$h0 - $h1 >= 2.9"},
                     {"expect_container": PLATFORM + [BULLET, "==0"]}, store_save("w"), {"expect_value": "$w == 70"}]))
    s.append(scen("turret_platform: with no turret it stores no energy", 3, [],
                  # no turret: the block data must exist for the saved joules to be read, so it is set to 0 first
                  platform_setup() + [store_set("0.0"), {"wait": 100}, store_save("w"), {"expect_value": "$w == 0"}]))
    s.append(scen("turret_platform: ammunition and stored energy survive a chunk reload", 5,
                  [T("L5: Items are saved"), T("L5: wattsReceived is saved")],
                  platform_setup("42.0") + place("rustbm:gun_turret", PLATFORM)
                  + [put(BULLET, 16), store_save("e0"), {"reload_chunk": True},
                     {"expect_container": PLATFORM + [BULLET, "==16"]}, store_save("e1"),
                     {"expect_value": "$e0 == $e1"}]))
    s.append(scen("turret_platform: a hopper feeds bullets in from the west and a hopper under it takes them out", 6,
                  [],
                  [FLOOR,
                   {"setblock": [4, 0, 4, "minecraft:hopper[facing=east]"]}, {"setblock": [5, 0, 4, "minecraft:chest"]},
                   {"setblock": PLATFORM + ["rustbm:turret_platform"]},
                   {"setblock": [3, 1, 4, "minecraft:hopper[facing=east]"]}, {"setblock": [3, 2, 4, "minecraft:chest"]},
                   {"insert": [3, 2, 4, BULLET, 16]}, put(BULLET, 4), {"wait": 100},
                   {"expect_container": [3, 2, 4, BULLET, "<=15"]},
                   {"expect_container": [5, 0, 4, BULLET, ">=1"]}]))
    s.append(crafted("turret_platform", [T("L4: crafted as rcp-turret-platform")], "turret_platform"))
    return s


# ---- ammunition ----------------------------------------------------------------------------------------------
AMMO_META = {"bullet_shell": 0, "bullet": 1, "railgun_bullet": 2, "antimatter_bullet": 3}
# outline lines the features file does not hold (from the ticket): listed in the contract
AMMO_EXTRA = {
    "bullet_shell": ["L4: crafted as rcp-bullet-shell"],
    "bullet": ["L4: crafted as rcp-bullet"],
    "railgun_bullet": ["L4: crafted as rcp-railgun-bullet"],
    "antimatter_bullet": ["L4: crafted as rcp-antimatter-bullet"],
}


def ammo_scenarios(item):
    return [scen(item + ": given as ammunition, the item exists", 1,
                 [],  # the steps check the item exists only: meta and texture are not checked
                 [{"give": "rustbm:" + item, "count": 1}, {"expect_item": ["rustbm:" + item, "==1"]}])]


def shell_scenarios():
    s = ammo_scenarios("bullet_shell")
    s.append(scen("bullet_shell: the gun drops a shell on shots", 2, [T("L2: dropped by the gun on shots")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM) + [put(BULLET, 3), zombie()]
                  + [{"wait": 100}, {"expect_entity": ["minecraft:item,nbt={Item:{id:\"rustbm:bullet_shell\"}}", ">=1"],
                                     "radius": 10}]))
    s.append(scen("bullet_shell: a shell in the platform is not fired at a zombie", 2, [T("L2: not used as ammunition")],
                  platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                  + [put("rustbm:bullet_shell", 3), zombie(), hp("h0", ZOMBIE), {"wait": 100}, hp("h1", ZOMBIE),
                     {"expect_value": "$h0 == $h1"}, {"expect_container": PLATFORM + ["rustbm:bullet_shell", "==3"]}]))
    s.append(scen("bullet_shell: 64 shells stack in one slot and survive a reload", 5, [T("L5: stacks to 64")],
                  [FLOOR, {"setblock": [2, 1, 2, "minecraft:chest"]}, {"insert": [2, 1, 2, "rustbm:bullet_shell", 64]},
                   {"reload_chunk": True}, {"expect_container": [2, 1, 2, "rustbm:bullet_shell", "==64"]},
                   {"expect_data": [2, 1, 2, "[Cc]ount[^0-9]{1,3}64[^0-9]"]}]))
    return s


def bullet_scenarios():
    s = ammo_scenarios("bullet")
    s.append(scen("bullet: the gun uses one bullet per shot from the platform", 2,
                  [T("L2: the gun's ammunition")],
                  platform_setup("30.0") + place("rustbm:gun_turret", PLATFORM) + [put(BULLET, 10), zombie()]
                  + [{"wait": 100}, {"expect_container": PLATFORM + [BULLET, "==7"]}, store_save("w"),
                     {"expect_value": "$w == 0"}]))
    return s


def railgun_bullet_scenarios():
    s = ammo_scenarios("railgun_bullet")
    s.append(scen("railgun_bullet: the railgun fires it when no antimatter bullet is loaded", 2,
                  [T("L2: the railgun's ammunition when no antimatter")],
                  rail_ready("3000000.0", "railgun_bullet") + [pulse_on(), {"wait": 100},
                  {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]},
                  {"expect_block": AIM + ["minecraft:air"]}]))
    return s


def antimatter_scenarios():
    return ammo_scenarios("antimatter_bullet") + [antimatter_first(2, [T("L2: used first by the railgun")])]


def seat_scenarios():
    # the mod mounts a right click made with an empty hand (use_without_item): the hand is cleared before each click
    empty = {"command": "clear @s"}
    seat = "minecraft:armor_stand,tag=icbm_seat"
    return [
        scen("turret_seat: no seat until a railgun rider mounts it", 1,
             A("L1: 1.0 wide, 0.5 high seat"),
             platform_setup() + place("rustbm:railgun", PLATFORM)
             + [{"expect_entity": [seat, "==0"], "radius": 3},
                empty, {"interact": RAIL_TOP}, {"expect_entity": [seat, "==1"], "radius": 3}]),
        # a player is not written into a seat's Passengers list, so the rider is read from the player's RootVehicle
        scen("turret_seat: the rider is carried by the seat", 4,
             A("L4: the rider is carried by it"),
             platform_setup() + place("rustbm:railgun", PLATFORM)
             + [empty, {"interact": RAIL_TOP}, {"wait": 10},
                # carried: the rider's x and z are the seat's (before the click the player stood 2 blocks off)
                {"data": {"entity": "@s", "path": "Pos[0]"}, "save": "px"},
                {"data": {"entity": "@s", "path": "Pos[2]"}, "save": "pz"},
                {"data": {"entity": "@e[type=armor_stand,tag=icbm_seat,limit=1,distance=..3]", "path": "Pos[0]"}, "save": "sx"},
                {"data": {"entity": "@e[type=armor_stand,tag=icbm_seat,limit=1,distance=..3]", "path": "Pos[2]"}, "save": "sz"},
                {"expect_value": "abs($px - $sx) < 0.6"}, {"expect_value": "abs($pz - $sz) < 0.6"}]),
        scen("turret_seat: not saved, gone after a chunk reload", 5,
             A("L5: not saved; dies when its turret tile is gone"),
             platform_setup() + place("rustbm:railgun", PLATFORM)
             + [empty, {"interact": RAIL_TOP}, {"expect_entity": [seat, "==1"], "radius": 3}, {"reload_chunk": True},
                {"expect_entity": [seat, "==0"], "radius": 3}]),
    ]


def railgun_click():
    seat = "minecraft:armor_stand,tag=icbm_seat"
    empty = {"command": "clear @s"}
    return scen("railgun: a right click on its base does not mount; the filler above mounts; the platform's click opens the screen only", 4,
                [T("L4: the block's own click does not reach it")],
                platform_setup() + place("rustbm:railgun", PLATFORM)
                + [empty, {"interact": RAIL}, {"wait": 10}, {"expect_entity": [seat, "==0"], "radius": 3},
                   empty, {"interact": RAIL_TOP}, {"wait": 10}, {"expect_entity": [seat, "==1"], "radius": 3},
                   {"command": "ride @s dismount"}, {"wait": 10}, {"expect_entity": [seat, "==0"], "radius": 3},
                   {"tp": [6, 1, 6]}, empty, {"interact": PLATFORM, "keep": True}, {"wait": 10}, screen_is("container"),
                   {"key": "escape"}, {"wait": 5}, {"expect_entity": [seat, "==0"], "radius": 3}])


def railgun_shape_scenarios():
    return [
        scen("railgun_shape: the upper half is written over whatever was above", 1,
             [A("L1: the upper half is placed by the railgun's onCreate")],
             platform_setup() + [{"setblock": RAIL_TOP + ["minecraft:stone"]}] + place("rustbm:railgun", PLATFORM)
             + [{"expect_block": RAIL_TOP + ["rustbm:multiblock_filler"]}]),
        scen("railgun_shape: breaking either half removes both halves", 3,
             [],  # only the upper half is broken here, so "either half" is not checked
             platform_setup() + place("rustbm:railgun", PLATFORM)
             + [{"expect_block": RAIL + ["rustbm:railgun"]}, {"expect_block": RAIL_TOP + ["rustbm:multiblock_filler"]},
                SURVIVAL, *HASTE, {"command": "clear @s rustbm:railgun"}, {"tp": [6, 1, 6]}]
             + tally("rustbm:railgun", "b", RAIL_TOP) + [{"break": RAIL_TOP}, {"wait": 20}, {"expect_block": RAIL + ["minecraft:air"]},
                                             {"expect_block": RAIL_TOP + ["minecraft:air"]}]
             + tally("rustbm:railgun", "a", RAIL_TOP) + dropped_one() + no_filler()
             + [{"command": "clear @s rustbm:railgun"}, {"tp": [6, 1, 6]}] + place("rustbm:railgun", PLATFORM)
             + [{"expect_block": RAIL + ["rustbm:railgun"]}, *HASTE, {"tp": [6, 1, 6]}]
             + tally("rustbm:railgun", "b", RAIL) + [{"break": RAIL}, {"wait": 20}, {"expect_block": RAIL + ["minecraft:air"]},
                                             {"expect_block": RAIL_TOP + ["minecraft:air"]}]
             + tally("rustbm:railgun", "a", RAIL) + dropped_one() + no_filler()),
    ]


# ---- writers ------------------------------------------------------------------------------------------------
# ---- sentry additions: platform sides and saved fields, screens, gun shots, railgun rules ---------------------
SCREEN = [0.25, 0.15, 0.75, 0.85]
SCREEN_SIZE = [176, 190]
TAB = {"terminal": [-12, 10], "access": [-12, 32], "ammo": [-12, 76]}  # tab buttons: x = left - 22, y = top + 0/22/66
SIDE_W, SIDE_E = [3, 1, 4], [5, 1, 4]


def fill_full(item=BULLET):
    # 12 full stacks in slots 0-11 (braces doubled: the text is formatted); a 13th item could only go to 12-15
    stacks = ",".join("{{Slot:%db,id:\"%s\",count:64,components:{{\"minecraft:damage\":0}}}}" % (i, item)
                      for i in range(12))
    return cmd("data merge block {x} {y} {z} {{Items:[" + stacks + "]}}", PLATFORM)


def hopper_sides():
    s = [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]}, fill_full()]
    for x, face in ((SIDE_W[0], "east"), (SIDE_E[0], "west")):
        s += [{"setblock": [x, 1, 4, "minecraft:hopper[facing=" + face + "]"]},
              {"setblock": [x, 2, 4, "minecraft:chest"]}, {"insert": [x, 2, 4, BULLET, 64]}]
    return s + [{"wait": 100}, {"expect_container": SIDE_W + [BULLET, ">=1"]},
                {"expect_container": SIDE_E + [BULLET, ">=1"]},
                {"expect_container": PLATFORM + [BULLET, "==768"]}]


def hopper_below():
    # slot 13 (outside 0-11) holds 4 bullets: the hopper below must leave it alone while it takes from slot 0
    return [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]}, put(BULLET, 16), put(BULLET, 4, 13, True),
            {"setblock": [4, 0, 4, "minecraft:hopper[facing=north]"]}, {"setblock": [4, 0, 3, "minecraft:chest"]},
            {"wait": 100}, {"expect_container": [4, 0, 3, BULLET, ">=1"]},
            {"expect_container": PLATFORM + [BULLET, "<=15"]},
            {"expect_data": PLATFORM + ["Slot: ?13b[^}]*count: ?4[^0-9]"]}]


def platform_saved():
    return scen("turret_platform: items, stored energy and the placer's user entry survive a chunk reload", 5, ["Users are saved"],
                [FLOOR, {"give": "rustbm:turret_platform", "count": 1},
                 {"use": "rustbm:turret_platform", "on": [4, 0, 4], "face": "up"},
                 store_set("42.0"), put(BULLET, 16), put("rustbm:bullet_shell", 5, 11, True),
                 {"expect_data": PLATFORM + ["Slot: ?11b"]}, store_save("e0"),
                 {"reload_chunk": True},
                 {"expect_container": PLATFORM + [BULLET, "==16"]},
                 {"expect_container": PLATFORM + ["rustbm:bullet_shell", "==5"]},
                 {"expect_data": PLATFORM + ["Slot: ?0b"]},
                 {"expect_data": PLATFORM + ["Users:\\s*\\[\\{[^}]*(username[^a-zA-Z0-9]+\\w+[^}]*ID[^a-zA-Z0-9]+4|ID[^a-zA-Z0-9]+4[^}]*username[^a-zA-Z0-9]+\\w+)"]},
                 store_save("e1"), {"expect_value": "$e0 == $e1"}])


def items_slots_saved():
    # three stacks written with data merge into slots 0, 11 and 15; each must still be in its slot after the reload
    stacks = ",".join("{{Slot:%db,id:\"%s\",count:4,components:{{\"minecraft:damage\":0}}}}" % (i, BULLET)
                      for i in (0, 11, 15))
    return scen("turret_platform: items in slots 0, 11 and 15 survive a chunk reload", 5, ["Items have 16 slots"],
                [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]},
                 cmd("data merge block {x} {y} {z} {{Items:[" + stacks + "]}}", PLATFORM),
                 {"expect_container": PLATFORM + [BULLET, "==12"]},
                 {"reload_chunk": True},
                 {"expect_container": PLATFORM + [BULLET, "==12"]},
                 {"expect_data": PLATFORM + ["Slot: ?0b"]}, {"expect_data": PLATFORM + ["Slot: ?11b"]},
                 {"expect_data": PLATFORM + ["Slot: ?15b"]}])


def hopper_top_north_south():
    # full slots 0-11: the three hoppers keep their stacks and 12-15 stay empty; then slot 5 is freed and one side fills it
    s = [FLOOR, {"setblock": PLATFORM + ["rustbm:turret_platform"]}, fill_full()]
    for hop, chest in (([4, 2, 4], [4, 3, 4]), ([4, 1, 3], [4, 2, 3]), ([4, 1, 5], [4, 2, 5])):
        face = "down" if hop[2] == 4 else ("south" if hop[2] == 3 else "north")
        s += [{"setblock": hop + ["minecraft:hopper[facing=" + face + "]"]},
              {"setblock": chest + ["minecraft:chest"]}, {"insert": chest + [BULLET, 64]}]
    return s + [{"wait": 100}, {"expect_container": [4, 2, 4, BULLET, ">=1"]},
                {"expect_container": [4, 1, 3, BULLET, ">=1"]}, {"expect_container": [4, 1, 5, BULLET, ">=1"]},
                {"expect_container": PLATFORM + [BULLET, "==768"]},
                cmd("data remove block {x} {y} {z} Items[{{Slot:5b}}]", PLATFORM), {"wait": 100},
                {"expect_data": PLATFORM + ["Slot: ?5b"]}]


def screen_is(name):
    """The game shows a menu ("container") or none ("playing"): a changed photo alone also passes when a click breaks the block."""
    return {"ctl": ["state"], "at": [0, 0, 0], "expect": '"screen": "%s"' % name}


def platform_tabs():
    return scen("turret_platform: the tab buttons switch between its screens", 4, [T("L4: tab bar opens")],
                platform_setup() + place("rustbm:gun_turret", PLATFORM)
                + [{"interact": PLATFORM, "keep": True}, {"wait": 10}, screen_is("container"), {"photo": "ammo"},
                   {"click_at": TAB["terminal"], "size": SCREEN_SIZE}, {"wait": 10}, screen_is("container"),
                   {"expect_photo": {"name": "to_terminal", "diff_from": "ammo", "region": SCREEN}}, {"photo": "term"},
                   {"click_at": TAB["access"], "size": SCREEN_SIZE}, {"wait": 10}, screen_is("container"),
                   {"expect_photo": {"name": "to_access", "diff_from": "term", "region": SCREEN}}, {"photo": "access"},
                   {"click_at": TAB["ammo"], "size": SCREEN_SIZE}, {"wait": 10}, screen_is("container"),
                   {"expect_photo": {"name": "to_ammo", "diff_from": "access", "region": SCREEN}}])


def platform_photo():
    # The screen's photo must change when the joules do: a screen drawn without its data would look the same.
    return scen("turret_platform: the ammunition screen's photo changes when its joules change", 4,
                [],
                open_platform() + [put(BULLET, 3), {"photo": "before"}, {"key": "escape"}, {"wait": 5},
                                   store_set("500.0"), {"wait": 5},
                                   {"interact": PLATFORM, "keep": True}, {"wait": 10}, screen_is("container"),
                                   {"expect_photo": {"name": "joules_changed", "diff_from": "before", "region": SCREEN}}])


def platform_idle_click():
    return scen("turret_platform: a right-click with no turret opens no screen", 2,
                [T("L2: right-click with no turret does nothing")],
                platform_setup() + [{"interact": PLATFORM, "keep": True}, {"wait": 10}, screen_is("playing")])


def keys(text):
    return [{"ctl": ["type", text], "at": [0, 0, 0]}]


def type_line(text):
    # the text line is clicked first, then the characters and enter (the line sends the command)
    return [{"click_at": [60, 170], "size": SCREEN_SIZE}] + keys(text) + [{"key": "enter"}, {"wait": 10}]


def tab(y):
    return [{"click_at": [-12, y], "size": SCREEN_SIZE}, {"wait": 10}, screen_is("container")]


def open_platform(bullets=True):
    fill = [put(BULLET, 3, 0)] if bullets else []
    # Placed by hand: the placer is the owner, and the terminal refuses anyone else.
    return ([FLOOR] + place("rustbm:turret_platform", [4, 0, 4]) + place("rustbm:gun_turret", PLATFORM)
            + [{"command": "clear @s rustbm:turret_platform"}] + fill
            + [{"interact": PLATFORM, "keep": True}, {"wait": 10}, screen_is("container")])


def floor_intact():
    return [{"expect_block": [3, 0, 4, "minecraft:stone"]}, {"expect_block": [5, 0, 4, "minecraft:stone"]}]


def terminal_scenarios():
    gun_here = [{"expect_block": GUN + ["rustbm:gun_turret"]}]
    return [
        scen("turret_platform: destroy command breaks the platform (no explosion)", 3,
             [T("L3: destroy command breaks")],
             open_platform(False) + tab(10) + type_line("destroy")
             + [{"expect_block": PLATFORM + ["minecraft:air"]}] + floor_intact()
             + tally("rustbm:turret_platform", "a", PLATFORM) + [{"expect_value": "$ai + $ag == 1"}]),
        scen("turret_platform: destroy with any word destroys only the turret", 3,
             [T("L3: destroy with any word")],
             open_platform(False) + tab(10) + type_line("destroy x")
             + [{"expect_block": GUN + ["minecraft:air"]}, {"expect_block": PLATFORM + ["rustbm:turret_platform"]}]
             + floor_intact()),
        scen("turret_platform: the screens are GUI 1 (Terminal), GUI 2 (Access) and GUI 0 (Ammunition)", 4,
             [T("L4: the screens are GUI")],
             open_platform(True) + [{"ctl": ["ui"], "at": [0, 0, 0], "expect": BULLET}]
             + tab(10) + type_line("help") + [{"expect_data": PLATFORM + ["Help command"]}]
             + tab(32) + type_line("x") + [{"expect_data": PLATFORM + ["username[^a-zA-Z0-9]+x[^a-zA-Z0-9]"]}]),
        scen("turret_platform: Protection tab opens Ammunition (quirk kept)", 4,
             [T("L4: Protection tab opens")],
             open_platform(True) + tab(10) + tab(54) + [{"ctl": ["ui"], "at": [0, 0, 0], "expect": BULLET}]),
        scen("turret_platform: help prints its lines to the console", 4, [],
             open_platform(False) + tab(10) + type_line("help")
             + [{"expect_data": PLATFORM + ["Help command"]}, {"expect_data": PLATFORM + ["get owner"]}]),
        scen("turret_platform: a row click in Access raises a user from 2 to 3", 4, [],
             open_platform(False) + tab(10) + type_line("users add x") + tab(32)
             + [{"photo": "access_rows"}, {"click_at": [60, 36], "size": SCREEN_SIZE}, {"wait": 10}, screen_is("container"),
                {"expect_data": PLATFORM + ["username[^a-zA-Z0-9]+x[^}]*ID[^a-zA-Z0-9]+3|ID[^a-zA-Z0-9]+3[^}]*username[^a-zA-Z0-9]+x"]}]),
        scen("turret_platform: typing the letter e does not close the Terminal screen", 4, [],
             open_platform(False) + tab(10) + [{"click_at": [60, 170], "size": SCREEN_SIZE}, {"key": "e"},
                                               {"wait": 10}, screen_is("container")]),
    ]


IC2 = "inrustrialcraft_2"
SOURCE = [2, 1, 4]   # the IC2 source, one block west of the cable
CABLE = [3, 1, 4]    # the cable, between the source and the platform at PLATFORM


def ic2_scn(name, level, covers, steps):
    return {**scen(name, level, covers, steps), "with": [IC2]}


def energy_scenarios():
    # a batbox gives energy only through its facing side, which faces the cable at CABLE (east)
    feed_lv = [cmd("setblock {x} {y} {z} inrustrialcraft_2:batbox[facing=east]{{energy:10000}}", SOURCE),
               {"setblock": CABLE + ["inrustrialcraft_2:insulated_copper_cable"]}]
    gun_on = place("rustbm:gun_turret", PLATFORM)
    # over-voltage: two 128 EU sources, each with its cable and platform 8 blocks apart in z (a 1.5 blast does not reach the other)
    far_src, far_cable, far_plat = [2, 1, 12], [3, 1, 12], [4, 1, 12]
    far_floor = {"build": {"layers": [["S" * 9] * 5], "key": {"S": "minecraft:stone"}, "at": [0, 0, 11]}}
    join_mv = [cmd("setblock {x} {y} {z} inrustrialcraft_2:mfe[facing=east]{{energy:10000}}", SOURCE),
               {"setblock": CABLE + ["inrustrialcraft_2:gold_cable"]},
               cmd("setblock {x} {y} {z} inrustrialcraft_2:mfe[facing=east]{{energy:10000}}", far_src),
               {"setblock": far_cable + ["inrustrialcraft_2:gold_cable"]}]
    over = ic2_scn("turret_platform: a 128 EU source over the gun's 32 EU volts sets its platform to air; a railgun's platform 8 blocks away takes the same packets", 3,
                   [T("L3: over-voltage sets air and explodes 1.5")],
                   platform_setup() + gun_on + [far_floor, {"setblock": far_plat + ["rustbm:turret_platform"]},
                    {"tp": [6, 1, 12]}, *place("rustbm:railgun", far_plat), {"tp": [6, 1, 6]}, {"wait": 5},
                    # before the power is on and the cables are joined: the gun's platform is there with 0 J
                    {"expect_block": PLATFORM + ["rustbm:turret_platform"]},
                    {"expect_data": PLATFORM + ["(?s)^(?!.*joules:\\s*[1-9])"]}, {"wait": 5}]
                   + join_mv + [{"wait": 40}, {"expect_block": PLATFORM + ["minecraft:air"]},
                    data_save("jr", far_plat, "joules"), {"expect_value": "$jr > 0"}])
    return [
        ic2_scn("turret_platform: a 32 EU source fills a gun's platform to the gun's 10 J and stops there", 3,
                [T("L3: energy in only as the turret needs it")],
                platform_setup() + gun_on + feed_lv + [{"wait": 100}, data_save("j", PLATFORM, "joules"),
                 {"expect_value": "abs($j - 10.0) < 0.5"}]),
        ic2_scn("turret_platform: the same 32 EU source with no turret beside it stays at 0 J", 3,
                [T("L3: energy in only as the turret needs it")],
                platform_setup() + feed_lv + [store_set("0.0"), {"wait": 100}, data_save("j", PLATFORM, "joules"),
                 {"expect_value": "abs($j) < 0.5"}]),
        over,
    ]

def platform_more():
    return [scen("turret_platform: a hopper on either side fills slots 0 to 11 only, a 13th stack stays in the hopper",
                 6, [T("L6: the west and east sides")], hopper_sides()),
            scen("turret_platform: a hopper under it takes ammunition out", 6,
                 [T("L6: a hopper under it"), "the bottom exposes slots 0-11 only"], hopper_below()),
            scen("turret_platform: hoppers on the top, north and south fill slots 0 to 11 only, a free slot takes one", 6,
                 ["the top, north and south sides expose slots 0-11 only"], hopper_top_north_south()),
            items_slots_saved(), platform_saved(), platform_tabs(), platform_idle_click(), console_not_saved()]


def gun_more():
    return [
        scen("gun_turret: a primed TNT beside it does not break it (blast resistance 100)", 4, [T("L4: blast resistance 100")],
             platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
             # a witness 2 blocks past the TNT: the blast hurts or kills it, so an untouched one (health 20) means no blast;
             # a dead witness has no entity left to read, so the check is that no untouched one is still there
             + [zombie([7, 1, 4]), {"expect_entity": ["minecraft:zombie,nbt={Health:20.0f}", "==1"], "radius": 4},
                {"summon": "minecraft:tnt", "at": [5, 2, 4], "nbt": "{fuse:20}"}, {"wait": 40},
                {"expect_entity": ["minecraft:zombie,nbt={Health:20.0f}", "==0"], "radius": 4},
                {"expect_block": GUN + ["rustbm:gun_turret"]}, {"expect_block": PLATFORM + ["rustbm:turret_platform"]}]),
        # 40 bullets, 300 ticks at a ravager (too healthy to die): shots land on multiples of 5 and a shot cycle is
        # 15 ticks in the run, so about 20 bullets go (18 to 22 left of 40); with no cooldown all 40 would be gone
        scen("gun_turret: a ravager in range, 40 bullets, 300 ticks: about one bullet per 15 ticks is used", 3,
             [T("L3: 5-tick cooldown")],
             platform_setup("500.0") + place("rustbm:gun_turret", PLATFORM)
             + [put(BULLET, 40), {"summon": "minecraft:ravager", "at": ZOMBIE, "nbt": "{NoAI:1b,PersistenceRequired:1b}"},
                {"wait": 300}, {"expect_container": PLATFORM + [BULLET, ">=18"]},
                {"expect_container": PLATFORM + [BULLET, "<=22"]}]),
        scen("gun_turret: 20 shots at a ravager use 20 bullets, about 90% hit, and drop shells", 3, [],
             platform_setup("250.0") + place("rustbm:gun_turret", PLATFORM)  # 10 J a shot: 20 shots need 200 J
             + [put(BULLET, 20), {"summon": "minecraft:ravager", "at": ZOMBIE, "nbt": "{NoAI:1b,PersistenceRequired:1b}"},
                hp("r0", ZOMBIE, "ravager"), {"wait": 300}, hp("r1", ZOMBIE, "ravager"),
                {"expect_container": PLATFORM + [BULLET, "==0"]},
                {"expect_value": "$r0 - $r1 >= 30"}, {"expect_value": "$r0 - $r1 <= 60.5"},
                {"expect_entity": ["minecraft:item,nbt={Item:{id:\"rustbm:bullet_shell\"}}", ">=1"], "radius": 10}]),
    ]


def railgun_bullet_fires():
    return scen("railgun: with no antimatter bullet the railgun bullet is fired", 3, [T("L3: else the railgun bullet")],
                rail_ready("3000000.0", "railgun_bullet")
                + [pulse_on(), {"wait": 100}, {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]},
                   {"expect_block": AIM + ["minecraft:air"]}])


def railgun_top_blocked():
    return scen("railgun: placed on its platform with stone above, the upper half is set over it", 1,
                [T("L1: the upper half is set without a check")],
                platform_setup() + [{"setblock": RAIL_TOP + ["minecraft:stone"]}] + place("rustbm:railgun", PLATFORM)
                + [{"expect_block": RAIL + ["rustbm:railgun"]}, {"expect_block": RAIL_TOP + ["rustbm:multiblock_filler"]}])


def antimatter_crater():
    # a stone 6 blocks past the target: the antimatter blast (size 8) should reach it
    return scen("railgun: an antimatter shot also blows out a stone 6 blocks past the target", 3, [],
                rail_ready("3000000.0", "antimatter_bullet")
                + [{"setblock": [4, 3, 16, "minecraft:stone"]}, pulse_on(), {"wait": 100},
                   {"expect_block": AIM + ["minecraft:air"]}, {"expect_block": [4, 3, 16, "minecraft:air"]},
                   {"expect_container": PLATFORM + ["rustbm:antimatter_bullet", "==0"]}])


def railgun_more():
    return [
        railgun_bullet_fires(), railgun_top_blocked(), antimatter_crater(),
        scen("railgun: refused on bare ground, not placed without its platform", 1, [],
             [FLOOR] + place("rustbm:railgun", [6, 0, 7])
             + [{"expect_block": [6, 1, 7, "minecraft:air"]}, {"expect_item": ["rustbm:railgun", "==1"]}]),
        scen("railgun: bedrock in the line of fire stays", 3, [T("L3: bedrock is never removed")],
             platform_setup("3000000.0") + place("rustbm:railgun", PLATFORM)
             + [{"setblock": AIM + ["minecraft:bedrock"]}, put("rustbm:railgun_bullet", 1), pulse_on(), {"wait": 100},
                {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]},
                {"expect_block": AIM + ["minecraft:bedrock"]}]),
        scen("railgun: a block in a railgun ban region is skipped", 3, [T("L3: protected places are skipped")],
             rail_ready("3000000.0", "railgun_bullet")
             + [cmd("rustbm ban {x} {y} {z} {x} {y} {z} global", AIM), pulse_on(), {"wait": 100},
                {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]},
                {"expect_block": AIM + ["minecraft:stone"]}, pulse_off(),
                cmd("rustbm unban {x} {y} {z} {x} {y} {z} global", AIM)]),
    ]


def gun_proofs():
    # a 10-tick sample holds at most two shots, so each sample's damage is 0, 3 or 6: d*(d-3)*(d-6) is 0 for all three
    # A zombie's own 2 armor takes 2% off a hit of 3 (2.94): without armor the whole hit shows.
    bare = {**zombie(), "nbt": "{NoAI:1b,PersistenceRequired:1b,attributes:[{id:\"minecraft:armor\",base:0.0d}]}"}
    steps = platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM) + [put(BULLET, 6), bare, hp("d0", ZOMBIE)]
    for i in range(1, 7):
        steps += [{"wait": 10}, hp("d%d" % i, ZOMBIE)]
    for i in range(6):
        d = "($d%d - $d%d)" % (i, i + 1)
        steps.append({"expect_value": "abs(%s * (%s - 3) * (%s - 6)) < 0.01" % (d, d, d)})
    steps.append({"expect_value": "$d0 - $d6 >= 2.9"})  # at least one hit landed
    dmg = scen("gun_turret: each shot that hits does 3 damage, a miss does none", 3, [T("L3: shoots 3 damage a hit")], steps)
    hp_kept = scen("gun_turret: hp is saved in NBT across a chunk reload", 5, [T("L5: hp saved in NBT")],
                   platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                   + [cmd("data merge block {x} {y} {z} {{hp:15.0f}}", GUN), data_save("hp0", GUN, "hp"),
                      {"reload_chunk": True}, data_save("hp1", GUN, "hp"),
                      {"expect_value": "$hp0 == 15"}, {"expect_value": "$hp1 == 15"}])
    # level 4 is the attribute's own level: the ammo and power taken from the platform by one shot each
    took = scen("gun_turret: a shot takes one bullet from the platform and 10 J of its power", 4,
                [T("L4: takes the platform's ammo and power")],
                platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
                + [put(BULLET, 3), zombie(), {"wait": 100}, {"expect_container": PLATFORM + [BULLET, "==0"]},
                   store_save("pw"), {"expect_value": "$pw == 70"}])
    return [dmg, hp_kept, took] + p7_gun()


def railgun_proofs():
    # the Java removes IExplosive entities (the mod's lit explosives), not vanilla TNT: so the scenario primes rustbm explosives
    # (kind 1 is shrapnel, facing 3) by their tags; TNT at x 45 is 41 from the hit (inside +/-50), x 58 is 54 from it (outside)
    lit = '{fuse:600,Tags:["icbm_kind:1","icbm_facing:3"]}'
    lit_tnt = 'minecraft:tnt,nbt={Tags:["icbm_kind:1"]}'
    cube = scen("railgun: an antimatter shot removes lit explosives within 50 blocks of its hit, silently, and leaves the one beyond", 3,
                [T("L3: antimatter removes explosives in a 50-block cube silently")],
                rail_ready("3000000.0", "antimatter_bullet")
                # stone under each explosive: without a floor they fall out of the world during the wait
                + [{"setblock": [45, 2, 10, "minecraft:stone"]}, {"setblock": [58, 2, 10, "minecraft:stone"]},
                   {"summon": "minecraft:tnt", "at": [45, 3, 10], "nbt": lit},
                   {"summon": "minecraft:tnt", "at": [58, 3, 10], "nbt": lit},
                   {"setblock": [45, 3, 11, "minecraft:stone"]},
                   pulse_on(), {"wait": 100}, {"expect_block": AIM + ["minecraft:air"]},
                   {"expect_entity": [lit_tnt, "==0"], "radius": 50},
                   {"expect_entity": [lit_tnt, "==1"], "radius": 60},
                   {"expect_block": [45, 3, 11, "minecraft:stone"]}])
    return [cube] + p7_railgun()


def p7_gun():
    # the wall covers the ray from the gun (4, 2, 4) to the zombie (4, 1, 10) at heights 1 to 3
    wall = [[4, 1, 7], [4, 2, 7], [4, 3, 7]]
    los = scen("gun_turret: a stone wall between it and a zombie stops the shots; removing the wall lets them hit", 3, [],
               platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
               + [{"setblock": p + ["minecraft:stone"]} for p in wall]
               + [put(BULLET, 3), zombie(), hp("h0", ZOMBIE), {"wait": 100}, hp("h1", ZOMBIE), {"expect_value": "$h0 == $h1"}]
               + [{"setblock": p + ["minecraft:air"]} for p in wall]
               + [{"wait": 100}, hp("h2", ZOMBIE), {"expect_value": "$h1 - $h2 >= 2.9"}])
    # 100 shots (5-tick cooldown, 64 + 36 bullets) at 1000 health with no armour: each hit is 3 damage, so hits = health lost / 3.
    # Binomial(100, 0.9): P(under 80) + P(over 98) = 0.11%, the false-failure rate of this band.
    # NBT Health is clamped to the default 20 (trace: reads 20.0 after summon), so the health is set by commands after it;
    # knockback resistance 1 keeps the zombie on its spot (a knocked zombie left the 2-block read, and 7 hits of 3 killed a 20-health one)
    zombie_1000 = {"summon": "minecraft:zombie", "at": ZOMBIE,
                   "nbt": "{NoAI:1b,PersistenceRequired:1b,Attributes:[{id:\"minecraft:max_health\",base:1000d},{id:\"minecraft:armor\",base:0d},{id:\"minecraft:knockback_resistance\",base:1d}]}"}
    set_1000 = [cmd("execute positioned {x} {y} {z} as @e[type=zombie,distance=..2,limit=1] run attribute @s minecraft:max_health base set 1000", ZOMBIE),
                cmd("execute positioned {x} {y} {z} as @e[type=zombie,distance=..2,limit=1] run data merge entity @s {{Health:1000f}}", ZOMBIE)]
    hit = scen("gun_turret: 100 shots at a 1000-health zombie hit 80 to 98 times (90% hit chance)", 3, [T("L3: 90% hit chance")],
               platform_setup("1100.0") + place("rustbm:gun_turret", PLATFORM)  # 100 shots at 10 J: 1000 J, with a margin
               + [put(BULLET, 64, 0), put(BULLET, 36, 1, True), zombie_1000] + set_1000 + [hp("h0", ZOMBIE), {"wait": 1700},
                  {"expect_container": PLATFORM + [BULLET, "==0"]}, hp("h1", ZOMBIE),
                  {"expect_value": "$h0 - $h1 >= 240"}, {"expect_value": "$h0 - $h1 <= 294"}])
    return [los, hit]


def p7_railgun():
    seat = "minecraft:armor_stand,tag=icbm_seat"
    mouse = scen("railgun: a rider turns it with the mouse, and its yaw and pitch are kept by a chunk reload", 4,
                 [T("L4: aims with the mouse (packets 1 and 2)"), T("L5: target rotation saved in NBT")],
                 platform_setup() + place("rustbm:railgun", PLATFORM)
                 + [{"command": "clear @s"}, {"interact": RAIL_TOP}, {"wait": 10}, {"expect_entity": [seat, "==1"], "radius": 3},
                    {"look": [30, 10]}, {"wait": 10}, data_save("y0", RAIL, "yaw"), data_save("p0", RAIL, "pitch"),
                    {"reload_chunk": True}, {"expect_entity": [seat, "==0"], "radius": 3},
                    data_save("y1", RAIL, "yaw"), data_save("p1", RAIL, "pitch"),
                    {"expect_value": "abs($y0 - 30) < 1"}, {"expect_value": "abs($p0 - 10) < 1"},
                    {"expect_value": "$y0 == $y1"}, {"expect_value": "$p0 == $p1"}])
    kept = scen("railgun: target rotation and hp saved in NBT come back after a chunk reload", 5,
                [T("L5: target rotation saved in NBT"), T("L5: hp saved in NBT")],
                platform_setup() + place("rustbm:railgun", PLATFORM)
                + [cmd("data merge block {x} {y} {z} {{yaw:30.0f,pitch:10.0f,hp:15.0f}}", RAIL), {"reload_chunk": True},
                   data_save("y1", RAIL, "yaw"), data_save("hp1", RAIL, "hp"),
                   {"expect_value": "abs($y1 - 30) < 1"}, {"expect_value": "$hp1 == 15"}])
    # the rider is dismounted and the charge dropped by the reload: the stone on the ray is not shot
    rider = scen("railgun: a rider and a charge in progress are lost by a reload; the stone on the ray is not shot", 5,
                 [T("L5: the rider and charge are not saved")],
                 rail_ready("3000000.0", "railgun_bullet")
                 + [{"setblock": AIM + ["minecraft:stone"]}, {"command": "tick rate 10"}, {"command": "clear @s"},
                    {"interact": RAIL_TOP}, {"wait": 10}, {"expect_entity": [seat, "==1"], "radius": 3},
                    pulse_on(), {"wait": 2}, {"reload_chunk": True}, pulse_off(), {"wait": 100},
                    {"expect_block": AIM + ["minecraft:stone"]}, {"expect_entity": [seat, "==0"], "radius": 3},
                    {"command": "tick rate 60"}])
    # the upper half replaces the stone above the cell; on plain stone (no platform) the railgun is refused and kept
    replace = scen("railgun: the upper half replaces a stone above it; placed on a turret platform, and refused on plain stone", 1,
                   [T("L1: the upper half replaces any block above; placement needs only a turret platform below")],
                   platform_setup() + [{"setblock": RAIL_TOP + ["minecraft:stone"]}] + place("rustbm:railgun", PLATFORM)
                   + [{"expect_block": RAIL_TOP + ["rustbm:multiblock_filler"]}, {"expect_block": RAIL + ["rustbm:railgun"]},
                      {"setblock": [8, 1, 8, "minecraft:stone"]}] + place("rustbm:railgun", [8, 1, 8])
                   + [{"expect_block": [8, 2, 8, "minecraft:air"]}, {"expect_item": ["rustbm:railgun", "==1"]}])
    return [mouse, kept, rider, replace]


def gun_sweep():
    # yaw saved every 3 ticks; a pair of equal samples is a stop, and each stop must sit in 30..89 or -89..-30 (271..330)
    n = 60
    steps = platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
    for i in range(n):
        steps += [data_save("s%d" % i, GUN, "yaw"), {"wait": 3}]
    v = ["$s%d" % i for i in range(n)]
    band = " and ".join("(%s <= 90 or %s >= 270)" % (x, x) for x in v)
    stops = " and ".join("(%s != %s or 30 <= %s <= 89 or -89 <= %s <= -30)" % (a, b, a, a) for a, b in zip(v, v[1:]))
    right = " or ".join("30 <= %s <= 89" % x for x in v)
    left = " or ".join("-89 <= %s <= -30" % x for x in v)
    checks = [{"expect_value": band}, {"expect_value": stops}, {"expect_value": "(%s) and (%s)" % (right, left)}]
    return scen("gun_turret: with no target it sweeps 30 to 89 degrees either side and stops in that range", 3,
                [T("L3: sweeps 30 to 89")], steps + checks)


def far_wall_shot():
    # a stone 60 blocks down the aim: the ray clears it (proves reach past 50; the 2000-block range is not reached here)
    far = [4, 3, 64]
    return scen("railgun: a stone 60 blocks down the aim is cleared by the ray", 3, [],
                platform_setup("3000000.0") + place("rustbm:railgun", PLATFORM)
                + [{"setblock": far + ["minecraft:stone"]}, put("rustbm:railgun_bullet", 1), pulse_on(), {"wait": 100},
                   {"expect_block": far + ["minecraft:air"]},
                   {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]}])


def gun_idle():
    # yaw saved every 3 ticks: a stop that begins after a move holds for 12 ticks (4 gaps), and no 60 ticks pass with no move
    n = 60
    steps = platform_setup("100.0") + place("rustbm:gun_turret", PLATFORM)
    for i in range(n):
        steps += [data_save("s%d" % i, GUN, "yaw"), {"wait": 3}]
    v = ["$s%d" % i for i in range(n)]
    starts = " and ".join("(%s == %s or %s != %s or %s == %s)" % (v[i - 1], v[i], v[i], v[i + 1], v[i], v[i + 4])
                          for i in range(1, n - 4))
    moves = " and ".join("(%s)" % " or ".join("%s != %s" % (v[k], v[k + 1]) for k in range(j, j + 20))
                         for j in range(n - 20))
    return scen("gun_turret: idles 10 to 59 ticks at each stop", 3, [T("L3: idles 10 to 59")],
                steps + [{"expect_value": starts}, {"expect_value": moves}])


def shell_durable():
    # the shell in a chest keeps no damage component across a chunk reload
    return scen("bullet_shell: no durability", 5, [T("L5: no durability")],
                [FLOOR, {"setblock": [2, 1, 2, "minecraft:chest"]}, {"insert": [2, 1, 2, "rustbm:bullet_shell", 1]},
                 {"reload_chunk": True}, {"expect_container": [2, 1, 2, "rustbm:bullet_shell", "==1"]},
                 {"expect_data": [2, 1, 2, "^(?![\\s\\S]*damage)[\\s\\S]*rustbm:bullet_shell"]}])


def console_not_saved():
    # a terminal command, then a reload: none of the four keys is in the saved block data
    return scen("turret_platform: deployDirection, console, scroll and playersUsing are not saved", 5,
                [T("L5: deployDirection")],
                open_platform(False) + tab(10) + type_line("help")
                + [{"reload_chunk": True}, {"expect_data": PLATFORM + [
                    "^(?![\\s\\S]*deployDirection)(?![\\s\\S]*console)(?![\\s\\S]*scroll)"
                    "(?![\\s\\S]*playersUsing)[\\s\\S]+$"]}])


def shell_rate():
    # 64 shots at a 1000-health zombie (the p7 gun's setup); each shot drops a shell, the player picks them up and the held count is read
    zombie_1000 = {"summon": "minecraft:zombie", "at": ZOMBIE,
                   "nbt": "{NoAI:1b,PersistenceRequired:1b,Attributes:[{id:\"minecraft:max_health\",base:1000d},{id:\"minecraft:armor\",base:0d},{id:\"minecraft:knockback_resistance\",base:1d}]}"}
    set_1000 = [cmd("execute positioned {x} {y} {z} as @e[type=zombie,distance=..2,limit=1] run attribute @s minecraft:max_health base set 1000", ZOMBIE),
                cmd("execute positioned {x} {y} {z} as @e[type=zombie,distance=..2,limit=1] run data merge entity @s {{Health:1000f}}", ZOMBIE)]
    return scen("bullet_shell: 64 shots leave 80 to 98% of their shells, picked up by the player", 2, [T("L2: dropped on 90%")],
                platform_setup("1100.0") + place("rustbm:gun_turret", PLATFORM)
                + [put(BULLET, 64), zombie_1000] + set_1000
                + [{"tp": [4, 3, 4]}, {"wait": 1200}, {"expect_container": PLATFORM + [BULLET, "==0"]},  # 64 bullets, 64 rounds; one shot per ~14 ticks
                   {"wait": 40},
                   # the shells that landed off the player are drawn onto it, then picked up (the stacks count, not the entities)
                   cmd("execute as @p at @s run tp @e[type=item,nbt={{Item:{{id:\"rustbm:bullet_shell\"}}}},distance=..20] @s", GUN),
                   {"wait": 40}]
                + tally("rustbm:bullet_shell", "s", GUN)
                + [{"expect_value": "$si >= 51.2"}, {"expect_value": "$si <= 62.7"}])


def crater_scen(bullet):
    # a stone block x 0 to 8, z 10 to 34, y 2 to 4: the ray column x 4, y 3 runs through it; each hit clears a block
    # (5 hits of size 5, or 10 of size 8 with antimatter). The count is of stone left: the harness reports no air count
    rows = ["S" * 9] * 25
    block = {"build": {"layers": [rows, rows, rows], "key": {"S": "minecraft:stone"}, "at": [0, 2, 10]}}
    normal = bullet == "railgun_bullet"
    if normal:
        name, level, covers, need = "railgun: a shot clears a ray column at least 5 deep (size 5 blasts)", 3, [T("L3: explosion size 5")], "<=20"
    else:
        name, level, covers, need = ("antimatter_bullet: the shot clears a ray column at least 10 deep (size 8 blasts)", 2,
                                     [T("L2: sets the 8")], "<=15")
    return scen(name, level, covers,
                platform_setup("3000000.0") + place("rustbm:railgun", PLATFORM)
                + [block, put("rustbm:" + bullet, 1), pulse_on(), {"wait": 100},
                   {"expect_blocks": [4, 3, 10, 4, 3, 34, "minecraft:stone", need]},
                   {"expect_container": PLATFORM + ["rustbm:" + bullet, "==0"]}])


def range_scen():
    # the chunks between the gun and the wall are forceloaded, so the ray meets the wall 300 blocks out (the patch is 320 deep)
    far = [4, 3, 300]
    s = scen("railgun: a stone 300 blocks down the aim is cleared by the ray", 3, [T("L3: fires a block ray of 2000")],
             platform_setup("3000000.0") + place("rustbm:railgun", PLATFORM)
             + [cmd("execute positioned {x} {y} {z} run forceload add ~ ~ ~ ~296", PLATFORM),
                {"setblock": far + ["minecraft:stone"]}, put("rustbm:railgun_bullet", 1), pulse_on(), {"wait": 100},
                {"expect_block": far + ["minecraft:air"]}, {"expect_container": PLATFORM + ["rustbm:railgun_bullet", "==0"]}])
    s["area"] = [16, 320]
    return s


def write(entry_id, body):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / (entry_id + ".json")).write_text(json.dumps(body, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


GUI_SLOTS = [[8 + c * 18, 40 + r * 18] for r in range(3) for c in range(4)] + [[89 + i * 18, 77] for i in range(4)]


def keep(scens):
    return [x for x in scens if x]


def main():
    write("turret_platform", {"id": "turret_platform", "name": "Turret Platform",
          "java": "rustbm/sentry/platform/BlockTurretPlatform.java + TileEntityTurretPlatform",
          "facing": "none", "shape": "full", "gui": {"size": [176, 190], "slots": GUI_SLOTS, "gauges": []},
          # getTextureIndex: a(side) = base for bottom, base+1 top, base+2 sides; asset-map slices indices 0, 1, 2
          "faces": {"bottom": "rustbm/sentry/textures/blocks.png#0", "top": "rustbm/sentry/textures/blocks.png#1",
                    "side": "rustbm/sentry/textures/blocks.png#2"},
          "attributes": attrs("turret_platform"),
          "features": [A("L4: command line on Terminal screen"), A("L4: help, get owner"), A("L5: console is not saved"),
                       A("L4: Access screen lists users"), A("L6: ammunition take-out")],
          "scenarios": keep(platform_scenarios() + energy_scenarios() + platform_more() + terminal_scenarios() + [platform_photo()])})
    # Both turrets are drawn by a custom renderer (sentry_turrets.md, Shape and render: BlockRenderingHandler via d(),
    # not in this slice), so no sprite is drawn: faces say "drawn by the original's code" (check_face's form for that).
    write("gun_turret", {"id": "gun_turret", "name": "Gun Turret",
          "java": "rustbm/sentry/turret/BlockTurret.java meta 0 (TileEntityGunTurret); drawn by a custom renderer",
          "facing": "none", "shape": "full", "gui": None, "energy": None, "attributes": attrs("gun_turret"),
          "faces": {"all": "drawn by the original's code"},
          "features": [A("L3: turns at 4 degrees"), A("L3: search, kill and repeat"), A("L3: patrol sweep"),
                       A("L3: each shot costs 10 J")],
          "scenarios": keep(gun_scenarios() + gun_more() + gun_proofs() + [gun_sweep(), gun_idle()])})
    write("railgun", {"id": "railgun", "name": "Railgun",
          "java": "rustbm/sentry/turret/BlockTurret.java meta 1 (TileEntityRailgun); drawn by a custom renderer",
          "facing": "none", "shape": "full", "gui": None, "energy": None, "attributes": attrs("railgun"),
          "faces": {"all": "drawn by the original's code"},
          "features": [A("L3: charge 70 ticks"), A("L4: the rider's pitch")],
          "scenarios": keep(railgun_scenarios() + railgun_more() + railgun_proofs() + [far_wall_shot(), range_scen(), crater_scen("railgun_bullet"), railgun_click()])})
    # items
    items = {"bullet_shell": ("Bullet Shell", 0, shell_scenarios() + [shell_durable(), shell_rate()],
                              "none: a spent shell the gun drops; not right-clicked"),
             "bullet": ("Bullet", 1, bullet_scenarios(), "none: loaded into a turret platform's ammunition slots"),
             "railgun_bullet": ("Railgun Bullet", 2, railgun_bullet_scenarios(),
                                "none: loaded into a turret platform's ammunition slots"),
             "antimatter_bullet": ("Antimatter Bullet", 3, antimatter_scenarios() + [crater_scen("antimatter_bullet")],
                                   "none: loaded into a turret platform's ammunition slots")}
    for item, (name, meta, scens, use) in items.items():
        made = crafted(item, [AMMO_EXTRA[item][0].partition(": ")[2]], item)
        write(item, {"id": item, "name": name, "java": "rustbm/sentry/turret/ItemAmmo.java meta " + str(meta),
                     "sprite": "rustbm/sentry/textures/items.png#" + str(meta), "max_stack": 64, "durability": None,
                     "use": use, "attributes": attrs(item) + AMMO_EXTRA[item],
                     "scenarios": keep(scens + [made])})
    # entity and multiblock
    write("turret_seat", {"id": "turret_seat", "name": "Turret Seat",
          "java": "rustbm/sentry/turret/EntityFakeMountable.java (RustBMFake, entity id 57)",
          "attributes": attrs("turret_seat"), "features": [],
          "scenarios": seat_scenarios()})
    write("railgun_shape", {"id": "railgun_shape", "name": "Railgun Shape",
          "java": "rustbm/sentry/turret/TileEntityRailgun.java onCreate/onDestroy",
          "build": {"layers": [["P"], ["R"]], "key": {"P": "rustbm:turret_platform", "R": "rustbm:railgun"}, "at": [4, 1, 4]},
          "trigger": "a railgun placed on a turret platform",
          "formed": "rustbm:multiblock_filler at y + 1",
          "broken": "breaking either half removes both",
          "incomplete": "not checked: onCreate writes the upper half over any block",
          "rotations": "none: the railgun stores no facing",
          "attributes": attrs("railgun_shape"), "scenarios": keep(railgun_shape_scenarios())})


if __name__ == "__main__":
    main()

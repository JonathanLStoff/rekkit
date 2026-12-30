"""Writes planning/mods/rustbm.contract/ for the launcher blocks, the cruise launcher and the rocket launcher item (writer a).

Facts come from planning/mods/rustbm.parts/launchers.features.json (blocks and attributes) and missiles.md (rocket
launcher). A scenario names the attributes it covers by a substring (every match is covered, each must be at the
scenario's level); "@L5" covers all attributes of that level. Facts the spec does not give are left out and listed
at the end. Coordinates are relative to the scenario origin.
"""
import json
import pathlib
import re

from gen_craft import craft

ROOT = pathlib.Path(__file__).resolve().parents[2]
FEAT = json.loads((ROOT / "planning/mods/rustbm.features.json").read_text(encoding="utf-8"))  # the whole mod's attributes, as the linter reads them
OUT = ROOT / "planning/mods/rustbm.contract"
BLOCKS = {b["id"]: b for b in FEAT["blocks"]}
FILLER = "rustbm:multiblock_filler"
MISSILE = "rustbm:condensed_missile"  # shortcut: the cruise-capable kind is assumed to be condensed (missiles.md does not say)
STORE = {0: 400000, 1: 60000, 2: 800000}  # panel store per tier (launchers.md); tier 1 is smaller, kept as the Java has it
TARGET = [24, 1, 2]  # 20 blocks from the panel: inside every tier's far limit, outside the 10-block near limit
ITEM_ATTRS = next(i["attributes"] for i in FEAT["items"] if i["id"] == "rocket_launcher")  # the item's current attributes


def text(a):
    return re.sub(r"^L\d+:\s*", "", a)


def level(a):
    return int(re.match(r"L(\d+):", a).group(1))


def scen(bid, name, lvl, steps, cov, attrs):
    covers = []
    for sub in cov:
        hits = [a for a in attrs if level(a) == int(sub[2:])] if sub.startswith("@L") else [a for a in attrs if sub in a]
        if not hits:  # the spec of this tier does not state the behaviour: listed by the run, not invented
            print("NO ATTRIBUTE", bid, "|", sub)
            continue
        assert all(level(a) == lvl for a in hits), (bid, name, hits)
        covers += [text(a) for a in hits if text(a) not in covers]
    return {"name": f"{bid}: {name}", "for": [bid], "level": lvl, "covers": covers, "steps": steps}


def pos_at(name, axis=1):
    """The tagged missile's x, y or z (`axis`), read by a command: the harness ignores radius on data steps and turns sort=nearest into its own 32-block box."""
    return {"command": "execute at @s run data get entity @e[type=item_display,tag=icbm_missile,limit=1,distance=..400] Pos[%d]" % axis,
            "save": {"name": name, "regex": r"(-?\d+\.?\d*)[bdfsL]?\s*$"}}


def made_of(bid, attrs):
    """The scenario that crafts the item from its recipe, for the attribute that names the recipe."""
    found = [text(a) for a in attrs if text(a).startswith("crafted as")]
    scenario = craft(bid, found) if found else None
    return [scenario] if scenario else []


def wait(n):
    return {"wait": n}


def place(bid, x, y, z):
    return {"setblock": [x, y, z, f"rustbm:{bid}"]}


def stone(x, y, z):
    return {"setblock": [x, y, z, "minecraft:stone"]}


def air(x, y, z):
    return {"setblock": [x, y, z, "minecraft:air"]}


def expect(x, y, z, block_id):
    return {"expect_block": [x, y, z, block_id]}


def merge(at, body):
    # ctl commands are formatted: {x} {y} {z} are the absolute place of "at"; doubled braces are literal braces
    return {"ctl": ["command", "data merge block {x} {y} {z} " + body], "at": list(at)}


def aim(target, block, ground=False):
    # A platform reads the target's y as the height above the ground to burst at: ground=True (0) is an impact.
    # {x} {y} {z} are the absolute place of the target; the machine is reached from there, so no player stands on it
    off = " ".join(f"~{b - t}" for b, t in zip(block, target))
    return {"ctl": ["command", "execute positioned {x} {y} {z} run data merge block " + off
                    + (" {{target:[I;{x},0,{z}]}}" if ground else " {{target:[I;{x},{y},{z}]}}")], "at": list(target)}


def load(at):
    return merge(at, '{{Items:[{{Slot:0b,id:"%s",count:1}}]}}' % MISSILE)


def gui_open(at):
    return [{"photo": "closed"}, {"interact": list(at)}, {"wait": 10},
            {"expect_photo": {"name": "open", "diff_from": "closed", "region": [0.3, 0.2, 0.7, 0.8]}}]


def platform_rig(tier, joules, target, ground=False):
    pid, bid = f"launcher_control_panel_t{tier + 1}", f"launcher_platform_t{tier + 1}"
    # The panel links only a platform right beside it: the platform's own cells stand east and west of its base.
    return [place(bid, 2, 0, 2), place(pid, 2, 0, 3), wait(20),
            aim(target, [2, 0, 3], ground), merge([2, 0, 3], "{{joules:%d}}" % joules), load([2, 0, 2]), wait(20)]


FIRE_PANEL = [{"setblock": [2, 1, 3, "minecraft:redstone_block"]}, wait(30)]
# The arc is at least 160 blocks high: a second after the launch the missile is far above.
LAUNCHED = [{"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 400},
            {"expect_container": [2, 0, 2, MISSILE, "==0"]},
            {"data": [2, 0, 3, "joules"], "save": "j"}, {"expect_value": "$j == 0"}]
# It still stands on its pad, a few blocks from the player; a launched one is 100 blocks up by now.
REFUSED = [{"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 15},
           {"expect_container": [2, 0, 2, MISSILE, "==1"]}]


BOUNDS_AT = [24, 0, 2]  # the burst's target; its platform stands 22 blocks west of it


def bounds(tier, n):
    """The frame of this tier aims the burst at most n blocks off; a stone floor shows where it lands.
    Stone 7 blocks past n (outside a 5-block blast) stays; the stone within n + 5 is blown (n = 0: the target itself)."""
    t = BOUNDS_AT
    box, far = n + 5, n + 7
    full = (2 * box + 1) ** 2
    steps = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-20 ~ ~-24 ~24 ~ ~24 minecraft:stone"], "at": t},
             place(f"launcher_support_frame_t{tier + 1}", 2, 0, 1), wait(5)] + platform_rig(tier, STORE[tier], t, ground=True) + FIRE_PANEL
    steps += [{"expect_container": [2, 0, 2, MISSILE, "==0"]}, wait(400),
              expect(t[0] + far, 0, t[2], "minecraft:stone"), expect(t[0], 0, t[2] + far, "minecraft:stone"),
              expect(t[0], 0, t[2] - far, "minecraft:stone"),
              {"expect_blocks": [t[0] - box, 0, t[2] - box, t[0] + box, 0, t[2] + box, "minecraft:stone", "<%d" % full]}]
    return steps + ([expect(*t, "minecraft:air")] if n == 0 else [])


def far_limit(tier):
    """The panel refuses a target past its far limit (range max/5 for tier 2, range max for tier 3), then fires one inside it."""
    limit = 10000 // 5 if tier == 1 else 10000  # Max Missile Distance 10000 (registry)
    out, inside = [2 + limit + 10, 0, 2], [2 + limit - 10, 0, 2]
    return (platform_rig(tier, STORE[tier], out) + FIRE_PANEL + REFUSED
            + [{"setblock": [2, 1, 3, "minecraft:air"]}, wait(5), aim(inside, [2, 0, 3])] + FIRE_PANEL + LAUNCHED)


def platform(tier):
    bid, pid = f"launcher_platform_t{tier + 1}", f"launcher_control_panel_t{tier + 1}"
    at = BLOCKS[bid]["attributes"]

    def S(name, lvl, steps, cov):
        return scen(bid, name, lvl, steps, cov, at)

    scenarios = [
        S("placed on air makes the 3x3 multiblock", 1,
          [place(bid, 2, 0, 2), wait(20), expect(2, 0, 2, f"rustbm:{bid}"), expect(1, 1, 2, FILLER), expect(3, 1, 2, FILLER)],
          ["placed from", "3x3"]),
        S("a held missile goes into slot 0 on right click", 4,
          [place(bid, 2, 0, 2), wait(20), {"command": "gamemode survival"}, {"give": MISSILE, "count": 1},
           {"use": MISSILE, "on": [2, 0, 2]}, wait(5), {"expect_container": [2, 0, 2, MISSILE, "==1"]},
           {"expect_item": [MISSILE, "==0"]}],
          (["right click inserts a held missile"] if tier == 0 else [])),
        S("an empty hand opens the platform screen", 4,
          [place(bid, 2, 0, 2), wait(20)] + gui_open([2, 0, 2]),
          (["right click inserts a held missile"] if tier == 0 else [])),
        S("the held-up missile flies at the panel's target and the slot empties", 3,
          platform_rig(tier, STORE[tier], TARGET) + FIRE_PANEL + LAUNCHED,
          ((["holds one missile in slot 0"] if tier == 0 else []) + [f"launcher platform, tier {tier + 1}"])),
        S("a target 5 blocks away (inside 10) is refused", 3,
          platform_rig(tier, STORE[tier], [9, 1, 2]) + FIRE_PANEL + REFUSED, (["holds one missile in slot 0"] if tier == 0 else [])),
        S("the missile in slot 0 and the tier survive a reload", 5,
          [place(bid, 2, 0, 2), wait(20), load([2, 0, 2]), wait(5),
           {"expect_data": [2, 0, 2, "condensed_missile"]}, {"reload_chunk": True}, wait(10),
           expect(2, 0, 2, f"rustbm:{bid}"), {"expect_data": [2, 0, 2, "condensed_missile"]}],
          ["@L5"]),
    ]
    if tier in (1, 2):
        scenarios.append(S("a target past the far limit is refused, then one inside it is fired", 3, far_limit(tier),
                           ["range max/5 for the far limit" if tier == 1 else "range max (full DAO_DAN_ZUI_YUAN) for the far limit"]))
    if tier == 1:
        scenarios.append(S("a platform beside its tier 2 frame lands within 7 blocks of its target", 3, bounds(1, 7),
                           ["inaccuracy from the linked frame"]))
    scenarios += made_of(bid, at)
    return {
        "id": bid, "name": f"Launcher Platform T{tier + 1}",
        "java": f"BJiQi meta 0 tier {tier} (RFaSheDi, MFaSheDi{tier})",
        "shape": {0: [0, 0, 0, 16, 13, 16], 1: [0, 0, 0, 16, 13, 16], 2: [2, 0, 2, 13, 6, 15]}[tier],
        "facing": "horizontal", "faces": {"all": f"rustbm/textures/Launcher{tier}.png"},
        "gui": {"title": "Launcher Platform", "slots": [[84, 47]], "gauges": []},
        "energy": None, "scenarios": scenarios,
    }


def panel(tier):
    bid = f"launcher_control_panel_t{tier + 1}"
    at = BLOCKS[bid]["attributes"]
    store = STORE[tier]

    def S(name, lvl, steps, cov):
        return scen(bid, name, lvl, steps, cov, at)

    own = [expect(4, 1, 2, f"rustbm:{bid}")]
    scenarios = [
        S("placed on a solid block", 1, [stone(4, 0, 2), place(bid, 4, 1, 2), wait(20)] + own,
          ["placed from", "placed on a solid block" if tier == 0 else "ground-only placement"]),
        S("refuses to fire with one joule less than the store", 3,
          platform_rig(tier, store - 1, TARGET) + FIRE_PANEL + REFUSED,
          ["launch rules" if tier else "launches the linked platform", f"control panel, tier {tier + 1}"]),
        S("a redstone pulse fires the linked platform once the store is full", 3,
          platform_rig(tier, store, TARGET) + FIRE_PANEL + LAUNCHED, ["launch rules" if tier else "launches the linked platform"]),
        S("a second pulse does not fire again while the redstone stays on", 6,
          platform_rig(tier, store, TARGET) + FIRE_PANEL + [
              merge([2, 0, 3], "{{joules:%d}}" % store), load([2, 0, 2]), wait(40),
              {"expect_container": [2, 0, 2, MISSILE, "==1"]},
              {"data": [2, 0, 3, "joules"], "save": "j"}, {"expect_value": "$j == %d" % store}],
          ["redstone pulse launches once"]),
        S("right click with an empty hand opens the control panel screen", 4,
          # The panel is thin: it is seen and clicked from its front (north).
          [stone(4, 0, 2), stone(4, 0, 0), {"tp": [4, 1, 0]}, place(bid, 4, 1, 2), wait(20)] + gui_open([4, 1, 2]),
          (["right click opens the control panel GUI"] if tier == 0 else [])),
        S("target, frequency, detonation height and energy survive a reload", 5,
          [stone(4, 0, 2), place(bid, 4, 1, 2), wait(20), aim(TARGET, [4, 1, 2]),
           merge([4, 1, 2], "{{joules:12345,lock:20,frequency:7}}"), wait(5),
           {"expect_data": [4, 1, 2, r"target: \[I; ?-?\d"]}, {"expect_data": [4, 1, 2, "joules[^a-z]+12345"]},
           {"expect_data": [4, 1, 2, "lock[^a-z]+20"]}, {"expect_data": [4, 1, 2, "frequency[^a-z]+7"]},
           {"reload_chunk": True}, wait(10), expect(4, 1, 2, f"rustbm:{bid}"),
           {"expect_data": [4, 1, 2, r"target: \[I; ?-?\d"]}, {"expect_data": [4, 1, 2, "joules[^a-z]+12345"]},
           {"expect_data": [4, 1, 2, "lock[^a-z]+20"]}, {"expect_data": [4, 1, 2, "frequency[^a-z]+7"]}],
          ["@L5"]),
    ]
    scenarios += made_of(bid, at)
    return {
        "id": bid, "name": f"Launcher Control Panel T{tier + 1}",
        "java": f"BJiQi meta 3 tier {tier} (RFaSheShiMuo, MFaSheShiMuo{tier})",
        "shape": [3, 0, 6, 13, 8, 11], "facing": "horizontal",
        "faces": {"all": f"rustbm/textures/Launcher{tier}.png"},
        "gui": {"title": "Launcher Control Panel", "slots": [], "gauges": []},
        "energy": {"role": "storage", "store_joules": store,
                   "ic2_eu": {0: 10000, 1: 1500, 2: 20000}[tier], "volts": {0: 120, 1: 240, 2: 480}[tier]},
        "scenarios": scenarios,
    }


def support_frame(tier):
    bid = f"launcher_support_frame_t{tier + 1}"
    at = BLOCKS[bid]["attributes"]

    def S(name, lvl, steps, cov):
        return scen(bid, name, lvl, steps, cov, at)

    scenarios = [
        S("placed on ground adds 2 cells above", 1,
          [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), expect(2, 2, 2, FILLER), expect(2, 3, 2, FILLER)],
          ["placed from", "placed on solid ground" if tier == 0 else "placed like t1"]),
        S("breaking it clears its cells", 1,
          [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), expect(2, 3, 2, FILLER), {"break": [2, 1, 2]}, wait(10),
           expect(2, 2, 2, "minecraft:air"), expect(2, 3, 2, "minecraft:air")], ["placed on solid ground" if tier == 0 else "placed like t1"]),
        S("tier survives a reload; its 2 cells come back; breaking clears its 3 cells", 5,
          [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), expect(2, 2, 2, FILLER), expect(2, 3, 2, FILLER),
           {"reload_chunk": True}, wait(10), expect(2, 1, 2, f"rustbm:{bid}"),
           expect(2, 1, 2, "facing[^a-z]+(north|south|east|west)"),
           expect(2, 2, 2, FILLER), expect(2, 3, 2, FILLER),
           {"break": [2, 1, 2]}, wait(10), expect(2, 2, 2, "minecraft:air"), expect(2, 3, 2, "minecraft:air")],
          ["@L5"]),
    ]
    n = {0: 15, 1: 7, 2: 0}[tier]
    scenarios.append(S("a platform beside it hits its target exactly" if n == 0 else f"a platform beside it lands within {n} blocks of its target",
                       3, bounds(tier, n), [{0: "sets platform inaccuracy to 15 blocks", 1: "inaccuracy 7 blocks", 2: "inaccuracy 0 blocks"}[tier]]))
    scenarios += made_of(bid, at)
    return {
        "id": bid, "name": f"Launcher Support Frame T{tier + 1}",
        "java": f"BJiQi meta {tier + 6} tier {tier} (RFaSheJia, MFaSheJia)",
        "shape": [0, 0, 4, 16, 16, 12], "facing": "horizontal",
        "faces": {"all": "rustbm/textures/Launcher0.png"}, "gui": None, "energy": None,
        "scenarios": scenarios,
    }


def cruise():
    bid = "cruise_launcher"
    at = BLOCKS[bid]["attributes"]

    def S(name, lvl, steps, cov):
        return scen(bid, name, lvl, steps, cov, at)

    rig = [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), aim(TARGET, [2, 1, 2]),
           merge([2, 1, 2], "{{joules:800000}}"), load([2, 1, 2]), wait(20)]
    fire = [{"setblock": [2, 1, 3, "minecraft:redstone_block"]}, wait(30)]
    launched = [{"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 60},
                {"expect_container": [2, 1, 2, MISSILE, "==0"]},
                {"data": [2, 1, 2, "joules"], "save": "j"}, {"expect_value": "$j == 0"}]
    scenarios = [
        S("placed on solid ground", 1, [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), expect(2, 1, 2, f"rustbm:{bid}")],
          ["placed from", "placed on solid ground"]),
        S("a held cruise missile goes into slot 0 on right click", 2,
          [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), {"command": "gamemode survival"}, {"give": MISSILE, "count": 1},
           {"use": MISSILE, "on": [2, 1, 2]}, wait(5), {"expect_container": [2, 1, 2, MISSILE, "==1"]},
           {"expect_item": [MISSILE, "==0"]}],
          ["right click with a cruise missile"]),
        S("an empty hand opens the cruise screen", 4,
          [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20)] + gui_open([2, 1, 2]),
          ["right click opens the cruise GUI"]),
        S("a full charge and a redstone pulse launch the missile at the target", 3,
          rig + fire + launched, ["aims at the target"]),
        # 22 blocks at 0.73 a tick: it is there within 40 ticks, so only the pad is looked at.
        S("the missile goes off in the wall at its target", 3,
          # The way to the wall lies past the plot the harness clears: a hill there stops the missile.
          [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~3 ~ ~-2 ~26 ~40 ~6 minecraft:air"], "at": [0, 0, 0]}]
          + [{"setblock": [24, y, z, "minecraft:stone"]} for y in (0, 1, 2) for z in (1, 2, 3)] + rig + fire
          + [wait(60), {"expect_block": [24, 1, 2, "air"]}, {"expect_container": [2, 1, 2, MISSILE, "==0"]}],
          ["aims at the target"]) | {"area": [30, 10]},
        S("missile, store and target survive a reload", 5,
          [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), aim(TARGET, [2, 1, 2]),
           merge([2, 1, 2], "{{joules:5000}}"), load([2, 1, 2]), wait(5),
           {"expect_data": [2, 1, 2, "condensed_missile"]}, {"expect_data": [2, 1, 2, "joules[^a-z]+5000"]},
           {"expect_data": [2, 1, 2, r"target: \[I; ?-?\d"]}, {"reload_chunk": True}, wait(10),
           expect(2, 1, 2, f"rustbm:{bid}"), {"expect_data": [2, 1, 2, "condensed_missile"]},
           {"expect_data": [2, 1, 2, "joules[^a-z]+5000"]}, {"expect_data": [2, 1, 2, r"target: \[I; ?-?\d"]}],
          ["@L5"]),
    ]
    scenarios.append(S("a hopper puts one missile in and a second stays out; a held pulse launches once", 6,
                       [stone(2, 0, 2), place(bid, 2, 1, 2), wait(20), aim(TARGET, [2, 1, 2]),
                        {"setblock": [2, 2, 2, "minecraft:hopper[facing=down]"]},
                        merge([2, 2, 2], '{{Items:[{{Slot:0b,id:"%s",count:1}},{{Slot:1b,id:"%s",count:1}}]}}' % (MISSILE, MISSILE)),
                        wait(40), {"expect_container": [2, 1, 2, MISSILE, "==1"]}, {"expect_container": [2, 2, 2, MISSILE, "==1"]},
                        merge([2, 1, 2], "{{joules:800000}}"), {"setblock": [2, 1, 3, "minecraft:redstone_block"]}, wait(40),
                        {"expect_container": [2, 2, 2, MISSILE, "==0"]}, merge([2, 1, 2], "{{joules:800000}}"), wait(40),
                        {"expect_container": [2, 1, 2, MISSILE, "==1"]}],
                       ["redstone pulse launches once"]))
    scenarios += made_of(bid, at)
    return {
        "id": bid, "name": "Cruise Launcher", "java": "BJiQi meta 5 item 11 (RXiaoFaSheQi, MXiaoFaSheQi)",
        "shape": [5, 0, 5, 11, 6, 11], "facing": "none",
        "faces": {"all": "rustbm/textures/CruiseLauncher.png"},
        "gui": {"title": "Cruise Launcher", "slots": [[151, 23], [151, 47]], "gauges": []},
        "energy": {"role": "storage", "store_joules": 800000, "ic2_eu": 20000},
        "scenarios": scenarios,
    }


NS_ITEM = "rustbm:"


def rocket():
    bid, at = "rocket_launcher", ITEM_ATTRS

    def S(name, lvl, steps, cov):
        return scen(bid, name, lvl, steps, cov, at)

    scenarios = [
        S("given as an item", 1, [{"give": "rustbm:rocket_launcher", "count": 1}, {"expect_item": ["rustbm:rocket_launcher", "==1"]}],
          []),
        S("a charge of 5000 J fires the first missile (survival: the missile is used)", 2,
          [{"command": "gamemode survival"},
           {"give": "rustbm:rocket_launcher[custom_data={joules:100000}]", "count": 1},
           {"give": "rustbm:condensed_missile", "count": 1}, {"hold": "rustbm:rocket_launcher"}, {"command": "tp @s ~ ~ ~ 0 -60"},
           # The harness clears only the plot: a hill just behind it stops an upward shot.
           {"command": "execute at @s run fill ~-1 ~ ~ ~1 ~64 ~64 minecraft:air"},
           {"command": "execute at @s run fill ~-1 ~60 ~30 ~1 ~100 ~100 minecraft:air"},
           {"use_item": True}, {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 400},
           {"data": {"entity": "@e[type=item_display,tag=icbm_missile,limit=1,distance=..300]", "path": "Pos[1]"}, "save": "y0"},
           {"wait": 3},
           {"data": {"entity": "@e[type=item_display,tag=icbm_missile,limit=1,distance=..300]", "path": "Pos[1]"}, "save": "y1"},
           {"expect_value": "$y1 > $y0 + 0.5"},
           {"data": {"entity": "@s", "path": "SelectedItem.components.\"minecraft:custom_data\".joules"}, "save": "j"},
           {"expect_value": "$j == 95000"}, {"expect_item": ["rustbm:condensed_missile", "==0"]}],
          ["right-click fires the first stack"]),
        S("in creative the first missile flies and is kept", 2,
          [{"command": "gamemode creative"},
           {"give": "rustbm:rocket_launcher[custom_data={joules:100000}]", "count": 1},
           {"give": "rustbm:condensed_missile", "count": 1}, {"hold": "rustbm:rocket_launcher"}, {"use_item": True}, {"wait": 3},
           {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 120},
           {"expect_item": ["rustbm:condensed_missile", "==1"]}],
          ["launch point is 2 blocks"]),
        S("a charge of 4999 J does not fire", 2,
          [{"give": "rustbm:rocket_launcher[custom_data={joules:4999}]", "count": 1},
           {"give": "rustbm:condensed_missile", "count": 1}, {"hold": "rustbm:rocket_launcher"}, {"use_item": True},
           {"wait": 40}, {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==0"], "radius": 120},
           {"expect_item": ["rustbm:condensed_missile", "==1"]}],
          ["right-click fires the first stack"]),
        S("the energy stored in the item is read back from its data", 5,
          [{"give": "rustbm:rocket_launcher[custom_data={joules:80000}]", "count": 1}, {"hold": "rustbm:rocket_launcher"},
           {"data": {"entity": "@s", "path": "SelectedItem.components.\"minecraft:custom_data\".joules"}, "save": "j"},
           {"expect_value": "$j == 80000"}],
          ["energy in the item NBT"]),
    ]
    scenarios.append(S("a protected spot is skipped and the next missile fires", 2,
                       # A hill in the missile's path would end it before it is looked for.
                       [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~1 ~1 ~2 ~4 ~40 minecraft:air"], "at": [0, 0, 0]},
                        {"command": "gamemode survival"}, {"command": "clear @s"}, {"tp": [1, 1, 1]},
                        {"give": NS_ITEM + "rocket_launcher[custom_data={joules:100000}]", "count": 1},
                        {"give": NS_ITEM + "condensed_missile", "count": 1}, {"give": NS_ITEM + "shrapnel_missile", "count": 1},
                        {"command": "rustbm ban -30000000 -64 -30000000 30000000 319 30000000 condensed_explosives"},
                        {"hold": NS_ITEM + "rocket_launcher"}, {"use_item": True},
                        {"expect_message": "Region being is protected."},
                        {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 120},
                        {"expect_item": [NS_ITEM + "condensed_missile", "==1"]}, {"expect_item": [NS_ITEM + "shrapnel_missile", "==0"]},
                        {"command": "rustbm unban -30000000 -64 -30000000 30000000 319 30000000 condensed_explosives"}],
                       ['protected spot prints "Region being is protected." and the scan continues']))
    # Hand-held speed: 100 blocks over a 200-block span is 100/60 blocks a tick along the look, protection 10 ticks (about 17 blocks).
    fly = [{"command": "gamemode survival"}, {"command": "clear @s"}, {"tp": [1, 1, 1]},
           {"give": NS_ITEM + "rocket_launcher[custom_data={joules:100000}]", "count": 1},
           {"give": NS_ITEM + "condensed_missile", "count": 1}, {"hold": NS_ITEM + "rocket_launcher"}, {"use_item": True}]
    scenarios.append(S("a launched missile flies straight along the look with no drop", 3,
                       [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~1 ~1 ~2 ~4 ~64 minecraft:air"], "at": [0, 0, 0]}]
                       + fly + [{"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 400},
                              pos_at("x0", 0), pos_at("y0", 1), pos_at("z0", 2), {"wait": 3},
                              pos_at("x1", 0), pos_at("y1", 1), pos_at("z1", 2),
                              {"expect_value": "$z1 > $z0 + 0.5"}, {"expect_value": "abs($x1 - $x0) < 0.1"},
                              {"expect_value": "abs($y1 - $y0) < 0.1"}],
                       ["flies straight (HUO_JIAN)"]))
    # Protection is 10 ticks at 98/58.8 = 1.67 blocks a tick from the launch point 2 blocks out (ends near z 19.7).
    # Both walls are 2 blocks thick and 4 tall; the near one (z 4..5) is passed in protection, the far one (z 31..32) stops it.
    near = "execute positioned {x} {y} {z} run fill ~-2 ~ ~4 ~2 ~3 ~5 minecraft:%s"
    far = "execute positioned {x} {y} {z} run fill ~-2 ~ ~31 ~2 ~3 ~32 minecraft:stone"
    floor = "execute positioned {x} {y} {z} run fill ~-2 ~-1 ~-1 ~4 ~-1 ~8 minecraft:stone"  # the first blast digs it away
    pillar = "execute positioned {x} {y} {z} run fill ~1 ~-2 ~20 ~1 ~-2 ~20 minecraft:stone"  # under the path, not in it
    # The far wall (z 31..32) lies past the harness's forceload (chunks up to z 1039): force its chunks for the shot.
    forced_far = "execute positioned {x} {y} {z} run forceload add ~-2 ~31 ~4 ~33"
    unforced_far = "execute positioned {x} {y} {z} run forceload remove ~-2 ~31 ~4 ~33"
    lane = "execute positioned {x} {y} {z} run fill ~-2 ~ ~4 ~4 ~4 ~32 minecraft:air"
    walls = [{"ctl": ["command", lane], "at": [0, 0, 0]}, {"ctl": ["command", near % "stone"], "at": [0, 0, 0]}, {"ctl": ["command", far], "at": [0, 0, 0]},
             {"ctl": ["command", pillar], "at": [0, 0, 0]},
             {"ctl": ["command", forced_far], "at": [0, 0, 0]}]
    # Run one: the near wall stops the missile; it stays stone while the protection lasts, then the blast takes it.
    # Run two (same scenario): the near wall is gone and the far wall stops the missile; the pillar under the path stays.
    def slow(shot):
        """The shot, fired in creative at 5 ticks a second."""
        assert "use_item" in shot[-1], "the shot must come last"
        return shot[:-1] + [{"command": "gamemode creative"}, {"command": "tick rate 5"}, shot[-1]]

    scenarios.append(S("a launched missile flies straight and explodes at a wall only after its 10 protection ticks", 3,
                       # Each step costs some 5 ticks at rate 60: slowed down, both checks fall inside the 10 protection ticks.
                       # Creative, else the blast 3 blocks away kills the player.
                       walls + slow(fly)[:-1] + [{"ctl": ["use-item"]}, {"wait": 2}, {"expect_block": [1, 0, 4, "minecraft:stone"]},
                                      {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 400},
                                      {"command": "tick rate 60"},
                                      {"wait": 40}, {"expect_block": [1, 0, 4, "minecraft:air"]},
                                      {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==0"], "radius": 400},
                                      {"ctl": ["command", near % "air"], "at": [0, 0, 0]},
                                      {"ctl": ["command", floor], "at": [0, 0, 0]}] + slow(fly) + [{"command": "tick rate 60"}]
                       + [{"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==1"], "radius": 400},
                          {"wait": 60}, {"expect_block": [1, 0, 31, "minecraft:air"]},
                          {"expect_block": [1, -2, 20, "minecraft:stone"]},
                          {"expect_entity": ["minecraft:item_display,tag=icbm_missile", "==0"], "radius": 400},
                          {"ctl": ["command", unforced_far], "at": [0, 0, 0]}],
                       ["launched missile flies straight (HUO_JIAN) with protection 10 ticks"]))
    # Both halves are the same tracked body (tag and item id): the hand-held launcher's and a cruise launcher's.
    body = 'minecraft:item_display,tag=icbm_missile,nbt={item:{id:"rustbm:condensed_missile"}}'
    cruise = [{"command": "kill @e[type=minecraft:item_display,tag=icbm_missile]"}, {"wait": 5},
              {"setblock": [2, 0, 2, "minecraft:stone"]}, place("cruise_launcher", 2, 1, 2), wait(20),
              merge([2, 1, 2], "{{joules:800000}}"),
              merge([2, 1, 2], "{{Items:[{{Slot:0b,id:\"rustbm:condensed_missile\",count:1}}]}}"),
              {"ctl": ["command", "execute positioned {x} {y} {z} run data merge block ~-30 ~ ~ {{target:[I;{x},{y},{z}]}}"], "at": [32, 1, 2]},
              {"ctl": ["command", "execute positioned {x} {y} {z} run forceload add ~ ~"], "at": [32, 1, 2]},
              wait(20), {"setblock": [2, 1, 3, "minecraft:redstone_block"]},
              {"expect_entity": [body, "==1"], "radius": 400}, {"expect_container": [2, 1, 2, "rustbm:condensed_missile", "==0"]}]
    scenarios.append(S("a missile fired this way is the same EDaoDan as a launcher missile", 4,
                       fly + [{"expect_entity": [body, "==1"], "radius": 400}, {"expect_item": [NS_ITEM + "condensed_missile", "==0"]},
                              {"command": "kill @e[type=minecraft:item_display,tag=icbm_missile]"}, {"wait": 5}] + cruise,
                       ["a missile fired this way is the same EDaoDan as a launcher missile"]))
    scenarios += made_of(bid, at)
    return {
        "id": bid, "name": "Rocket launcher", "java": "rustbm/zhapin/dianqi/ItFaSheQi.java",
        "sprite": "rustbm/textures/RocketLauncher.png",  # drawn as a 3D model (RItFaSheQi)
        "max_stack": 1,  # ItemElectric ctor
        "use": "right-click fires the first kind 0..12 missile in the inventory for 5000.0 J",
        "energy": "IC2 electric item, max joules not read", "attributes": ITEM_ATTRS, "scenarios": scenarios,
    }


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    made = [platform(t) for t in range(3)] + [panel(t) for t in range(3)] + [support_frame(t) for t in range(3)]
    made += [cruise()]
    for c in made:
        (OUT / f"{c['id']}.json").write_text(json.dumps(c, indent=2) + "\n", encoding="utf-8")
    rk = rocket()
    (OUT / "rocket_launcher.json").write_text(json.dumps(rk, indent=2) + "\n", encoding="utf-8")
    covered = set()
    for c in made + [rk]:
        bid = c["id"]
        for s in c["scenarios"]:
            covered.update((bid, t) for t in s["covers"])
    for bid, attrs in [(c["id"], BLOCKS[c["id"]]["attributes"]) for c in made[:-1]] + [("cruise_launcher", BLOCKS["cruise_launcher"]["attributes"]), ("rocket_launcher", ITEM_ATTRS)]:
        for a in attrs:
            if (bid, text(a)) not in covered:
                print("UNTESTED", bid, "|", a)
    print("wrote", len(made) + 1, "files to", OUT)

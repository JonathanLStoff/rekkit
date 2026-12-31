"""Writes the contraption contract files (writer b) into this folder.

Attributes are read from planning/mods/icbm.parts/contraption.features.json;
the five ids the outline does not list (multiblock_filler, sulfur_ore, sulfur,
poison_powder, antidote) carry their attribute text here, from the brief.
Run: python planning/mods/icbm.contract_b/gen_contraption.py
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FEAT = os.path.join(HERE, "..", "rustbm.parts", "contraption.features.json")
feat = json.load(open(FEAT, encoding="utf-8"))
BLOCKS = {b["id"]: b for b in feat["blocks"]}
ITEMS = {i["id"]: i for i in feat["items"]}
FREQ_KEY = feat["features"][0]["attributes"]

HARD = {
    "multiblock_filler": [
        "L1: placed only by a multiblock's onCreate through makeFakeBlock; hitbox and collision are the full cube; no model is drawn (render -1, not opaque)",
        "L2: no item in hand; a middle-click pick returns the main block's item at the main position",
        "L3: hardness 0.8; breaking it drops nothing and calls the main block's onDestroy first",
        "L4: right click (or wrench) on any filler cell is the main block's onActivated; the result is returned as is; with no main, nothing happens",
        "L5: saves mainBlockPosition (Vector3) in the tile NBT; the Java crashes when saving a filler with no main (fixed: skip when unset)",
        "L6: no sides, no inventory, no power, no ticking (canUpdate false)",
        "L7: the radar (3x3 top layer) and launcher platforms place fillers; a filler from one machine never acts on another",
    ],
    "sulfur_ore": [
        "L1: placed from sulfur_ore, cube, hardness 3.0, pickaxe level 1 (BLiu ctor)",
        "L3: breaks into sulfur 3 to 5 (a(Random) = 3 + rand 3), fortune adds rand(level+1)",
        "L4: smelts to sulfur x4 (rcp-sulfur-smelt)",
        "L7: generates in stone only next to lava (sulfur ore generation)",
    ],
    "sulfur": [
        "L1: item sulfur (ItemID1 3901), texture 1, unlocalised sulfur",
        "L4: smelting output of sulfur_ore; oredict dustSulfur",
        "L4: input of rcp-gunpowder-coal, rcp-flammable-spikes",
    ],
    "poison_powder": [
        "L1: item poison_powder (ItemID2 3900), texture 0, unlocalised poisonPowder",
        "L4: shapeless input of rcp-poison-powder inputs; input of rcp-poison-spikes",
    ],
    "antidote": [
        "L1: item antidote (ItemID3 3902), texture 2, stack 32, drink action",
        "L2: right click consumes it and clears the player's potion effects (ItYao#b)",
        "L4: crafted as rcp-antidote-x6 or rcp-antidote",
    ],
}


def attrs(cid):
    if cid in BLOCKS:
        return BLOCKS[cid]["attributes"]
    if cid in ITEMS:
        return ITEMS[cid]["attributes"]
    return HARD[cid]


def A(cid, prefix):
    """The one attribute of cid that starts with prefix, word for word."""
    hits = [s for s in attrs(cid) if s.startswith(prefix)]
    assert len(hits) == 1, (cid, prefix, hits)
    return hits[0]


FREQ_L7 = [s for s in FREQ_KEY if s.startswith("L7:")][0]

# ---- steps -----------------------------------------------------------------
FLOOR = {"build": {"layers": [["SSSSSSS"] * 7], "key": {"S": "minecraft:stone"}, "at": [0, 0, 0]}}
TP = {"tp": [3, 1, 5]}
START = [FLOOR, TP]
T = [3, 1, 3]
UP = [3, 2, 3]


def setb(p, bid):
    return {"setblock": p + [bid]}


def expect_b(p, rx):
    return {"expect_block": p + [rx]}


def count_b(p, bid, cmp):
    return {"expect_blocks": p + p + [bid, cmp]}


def drop(item_id, cmp):
    return {"expect_entity": ['minecraft:item,nbt={Item:{id:"%s"}}' % item_id, cmp], "radius": 4}


def hp(save):
    return {"ctl": ["command", "data get entity @s Health"], "save": {"name": save, "regex": "([0-9.]+)f"}}


def fire(save):
    return {"ctl": ["command", "data get entity @s Fire"], "save": {"name": save, "regex": "(-?\\d+)s"}}


def merge(p, nbt):
    return {"ctl": ["command", "data merge block {x} {y} {z} " + nbt], "at": p}


def lamp_lit(p):
    return expect_b(p, "lit[^a-z]+true")


def sc(cid, name, level, covers, steps, for_=None):
    if isinstance(covers, str):
        covers = [covers]
    return {"for": for_ or [cid], "name": "%s: %s (%d)" % (cid, name, level),
            "level": level, "covers": covers, "steps": steps}


def spikes_scenarios(cid, poison):
    """spikes, poison_spikes, flammable_spikes: the same five attributes, each with its own effect."""
    out = []
    out.append(sc(cid, "placed on stone, walk-through", 1, A(cid, "L1:"),
                  START + [setb(T, "rustbm:" + cid), {"wait": 2}, expect_b(T, "rustbm:" + cid)]))
    out.append(sc(cid, "item places it when used on stone", 2, A(cid, "L2:"),
                  START + [{"give": "rustbm:" + cid, "count": 1},
                           {"use": "rustbm:" + cid, "on": [3, 0, 3], "face": "up"}, {"wait": 2},
                           expect_b(T, "rustbm:" + cid), {"expect_item": ["rustbm:" + cid, "==0"]}]))
    touch = START + [setb(T, "rustbm:" + cid), {"tp": T}, {"wait": 2}, hp("h0")]
    if cid.startswith("flammable"):
        touch += [{"wait": 30}, fire("f0"), {"expect_value": "$f0 > 0"}]
        l3 = A(cid, "L3:")
    else:
        touch += [{"wait": 30}, hp("h1"), {"expect_value": "$h0 - $h1 >= 1"}]
        l3 = A(cid, "L3:")
        if poison:
            touch += [{"expect_effect": "poison"}]
    out.append(sc(cid, "touch hurts the player who stands in it", 3, l3, touch))
    out.append(sc(cid, "breaks into its item when the support is removed", 4, A(cid, "L4:"),
                  START + [setb(T, "rustbm:" + cid), {"remove": [3, 0, 3]}, {"wait": 5},
                           count_b(T, "rustbm:" + cid, "==0"), drop("rustbm:" + cid, "==1")]))
    out.append(sc(cid, "keeps only its metadata across a reload", 5, A(cid, "L5:"),
                  START + [setb(T, "rustbm:" + cid), {"reload_chunk": True}, {"wait": 2},
                           expect_b(T, "rustbm:" + cid)]))
    return out


def block_file(cid, body, scenarios):
    d = {"id": cid, "attributes": attrs(cid)}
    d.update(body)
    d["scenarios"] = scenarios
    return d


def item_file(cid, body, scenarios):
    d = {"id": cid, "attributes": attrs(cid)}
    d.update(body)
    d["scenarios"] = scenarios
    return d


FILES = {}

# ---- spikes family ----------------------------------------------------------
for cid, meta, poison in [("spikes", 0, False), ("poison_spikes", 1, True), ("flammable_spikes", 2, False)]:
    FILES[cid] = block_file(cid, {
        "shape": [0, 0, 0, 16, 8, 16], "facing": "none", "gui": None, "energy": None,
        "faces": {"all": "rustbm/textures/blocks.png#%d" % (meta + 1)},
    }, spikes_scenarios(cid, poison))

# ---- glass pressure plate ---------------------------------------------------
gp = "glass_pressure_plate"
PRESS = [setb(T, "rustbm:" + gp), {"tp": UP}, {"wait": 5}]
FILES[gp] = block_file(gp, {
    "facing": "none", "gui": None, "energy": None, "faces": {"all": "rustbm/textures/blocks.png#0"},
}, [
    sc(gp, "lies on a floor and drops nothing", 1, A(gp, "L1:"),
       START + [setb(T, "rustbm:" + gp), {"wait": 2}, expect_b(T, "rustbm:" + gp),
                {"break": T}, {"wait": 5}, drop("rustbm:" + gp, "==0")]),
    sc(gp, "is pressed by a player and releases 10 ticks later", 3, A(gp, "L3:"),
       START + PRESS + [expect_b(T, "powered[^a-z]+true"), {"tp": [1, 1, 1]}, {"wait": 15},
                        expect_b(T, "powered[^a-z]+false")]),
    sc(gp, "is pressed by a mob and releases 10 ticks later", 3, A(gp, "L3:"),
       START + [setb(T, "rustbm:" + gp), {"summon": "minecraft:pig", "at": UP}, {"wait": 10},
                expect_b(T, "powered[^a-z]+true")]),
    sc(gp, "keeps no state across a reload", 5, A(gp, "L5:"),
       START + PRESS + [{"tp": [1, 1, 1]}, {"reload_chunk": True}, {"wait": 2},
                        expect_b(T, "rustbm:" + gp), expect_b(T, "powered[^a-z]+false")]),
])

# ---- glass button -----------------------------------------------------------
gb = "glass_button"
FILES[gb] = block_file(gb, {
    "shape": "full", "facing": "none", "gui": None, "energy": None, "faces": {"all": "rustbm/textures/blocks.png#0"},
}, [
    sc(gb, "transparent cube that drops nothing", 1, A(gb, "L1:"),
       START + [setb(T, "rustbm:" + gb), {"wait": 2}, expect_b(T, "rustbm:" + gb),
                {"break": T}, {"wait": 5}, drop("rustbm:" + gb, "==0")]),
    sc(gb, "pressed by a click", 3, A(gb, "L3:"),
       START + [setb(T, "rustbm:" + gb), {"interact": T}, {"wait": 1}, expect_b(T, "powered[^a-z]+true")]),
    sc(gb, "pressed by an arrow", 3, A(gb, "L3:"),
       START + [setb(T, "rustbm:" + gb), {"summon": "minecraft:arrow", "at": [3, 3, 3],
                                         "nbt": "{Motion:[0.0d,-1.0d,0.0d]}"},
                {"wait": 4}, expect_b(T, "powered[^a-z]+true")]),
])

# ---- camouflage -------------------------------------------------------------
cam = "camouflage"
COPY = [setb(T, "rustbm:" + cam), {"hold": "minecraft:stone", "count": 1}, {"interact": T}, {"wait": 2}]
FILES[cam] = block_file(cam, {
    "shape": "full", "facing": "none", "gui": None, "energy": None, "faces": {"all": "rustbm/textures/blocks.png#11"},
}, [
    sc(cam, "non-opaque cube placed", 1, A(cam, "L1:"),
       START + [setb(T, "rustbm:" + cam), {"wait": 2}, expect_b(T, "rustbm:" + cam)]),
    sc(cam, "copies the stone it is clicked with and keeps the stack", 2, A(cam, "L2:"),
       START + COPY + [expect_b(T, "rustbm:" + cam), {"expect_data": T + ["stone"]},
                       {"expect_item": ["minecraft:stone", "==1"]}]),
    sc(cam, "keeps its copy across a reload", 5, A(cam, "L5:"),
       START + COPY + [{"reload_chunk": True}, {"wait": 2}, {"expect_data": T + ["stone"]}]),
    sc(cam, "has no inventory", 6, A(cam, "L6:"),
       START + [setb(T, "rustbm:" + cam), {"insert": T + ["minecraft:stone", 1]},
                {"expect_container": T + ["minecraft:stone", "==0"]}]),
])

# ---- proximity detector -----------------------------------------------------
pd = "proximity_detector"
POWER = [merge(T, "{{joules:400000}}")]
FILES[pd] = block_file(pd, {
    "shape": "full", "facing": "none",
    "faces": {"top": "rustbm/textures/blocks.png#8", "bottom": "rustbm/textures/blocks.png#7",
              "side": "rustbm/textures/blocks.png#9"},
    "gui": {"title": "Proximity Detector", "slots": [], "gauges": []},
    "energy": {"role": "consumer", "out": []},
}, [
    sc(pd, "one placeable block from the creative item", 1, A(pd, "L1:"),
       START + [{"give": "rustbm:" + pd, "count": 1},
                {"use": "rustbm:" + pd, "on": [3, 0, 3], "face": "up"}, {"wait": 2},
                expect_b(T, "rustbm:" + pd)]),
    sc(pd, "powered, it outputs redstone when a mob is in its box", 3, A(pd, "L3:"),
       START + [setb(T, "rustbm:" + pd), merge(T, "{{joules:400000}}"),
                setb([4, 1, 3], "minecraft:redstone_lamp"),
                {"summon": "minecraft:pig", "at": [3, 4, 3]}, {"wait": 80},
                lamp_lit([4, 1, 3])]),
    sc(pd, "right-click opens the detector screen", 4, A(pd, "L4:"),
       START + [setb(T, "rustbm:" + pd), {"photo": "closed"}, {"interact": T}, {"wait": 5},
                {"expect_photo": {"name": "open", "diff_from": "closed", "region": [0.1, 0.1, 0.9, 0.9]}}]),
    sc(pd, "saves its frequency, mode and inverted flag", 5, A(pd, "L5:"),
       START + [setb(T, "rustbm:" + pd), merge(T, "{{frequency:1234,mode:1,inverted:1b}}"),
                {"reload_chunk": True}, {"wait": 2},
                expect_b(T, "rustbm:" + pd),
                {"expect_data": T + ["frequency[^a-z]+1234"]}, {"expect_data": T + ["mode[^a-z]+1"]}]),
    sc(pd, "a carrier of a matching disrupter is detected in include mode", 7,
       [A(pd, "L7:"), FREQ_L7],
       START + [setb(T, "rustbm:" + pd), merge(T, "{{joules:400000,frequency:1234}}"),
                setb([4, 1, 3], "minecraft:redstone_lamp"),
                {"give": "rustbm:signal_disrupter[custom_data={frequency:1234,joules:500}]", "count": 1},
                {"wait": 80}, lamp_lit([4, 1, 3])]),
])

# ---- signal disrupter (item) ------------------------------------------------
sd = "signal_disrupter"
FILES[sd] = item_file(sd, {
    "sprite": "rustbm/textures/items.png#7", "max_stack": 1,
    "energy": "IC2 electric item, 25 V, 80000 J max",
    "use": "right-click opens the frequency screen (GUI id 5)",
    "features": [{"id": "frequency_key", "attributes": FREQ_KEY}],
}, [
    sc(sd, "stack of two takes two slots", 1, A(sd, "L1:"),
       START + [{"give": "rustbm:" + sd, "count": 2}, {"expect_item": ["rustbm:" + sd, "==2"]}]),
    sc(sd, "right-click opens the frequency screen", 2, A(sd, "L2:"),
       START + [{"give": "rustbm:" + sd, "count": 1}, {"hold": "rustbm:" + sd, "count": 1},
                {"photo": "closed"}, {"use_item": True}, {"wait": 5},
                {"expect_photo": {"name": "open", "diff_from": "closed", "region": [0.1, 0.1, 0.9, 0.9]}}]),
    sc(sd, "holds 80000 J and drains 1 J per tick in the inventory", 3, A(sd, "L3:"),
       START + [{"hold": "rustbm:" + sd + "[custom_data={joules:80000}]", "count": 1},
                {"command": "data get entity @s SelectedItem", "save": {"name": "j0", "regex": "joules\\D+(\\d+)"}},
                {"expect_value": "$j0 == 80000"}, {"wait": 100},
                {"command": "data get entity @s SelectedItem", "save": {"name": "j1", "regex": "joules\\D+(\\d+)"}},
                {"expect_value": "$j0 - $j1 >= 90"}]),
    sc(sd, "keeps its frequency in the stack NBT", 5, A(sd, "L5:"),
       START + [{"hold": "rustbm:" + sd + "[custom_data={frequency:1234}]", "count": 1}, {"wait": 2},
                {"ctl": ["command", "data get entity @s SelectedItem"], "expect": "frequency\\D+1234"}]),
    sc(sd, "a detector of the same frequency sees a player who carries it", 7, [A(sd, "L7:"), FREQ_L7],
       START + [setb(T, "rustbm:" + pd), merge(T, "{{joules:400000,frequency:1234}}"),
                setb([4, 1, 3], "minecraft:redstone_lamp"),
                {"give": "rustbm:" + sd + "[custom_data={frequency:1234,joules:500}]", "count": 1},
                {"wait": 80}, lamp_lit([4, 1, 3])], for_=[pd, sd]),
])

# ---- plain items -------------------------------------------------------------
FILES["sulfur"] = item_file("sulfur", {"sprite": "rustbm/textures/items.png#1", "max_stack": 64,
                                       "use": "none"},
                            [sc("sulfur", "item sulfur", 1, A("sulfur", "L1:"),
                                [{"give": "rustbm:sulfur", "count": 1}, {"expect_item": ["rustbm:sulfur", "==1"]}])])
FILES["poison_powder"] = item_file("poison_powder", {"sprite": "rustbm/textures/items.png#0", "max_stack": 64,
                                                     "use": "none"},
                                   [sc("poison_powder", "item poison powder", 1, A("poison_powder", "L1:"),
                                       [{"give": "rustbm:poison_powder", "count": 1},
                                        {"expect_item": ["rustbm:poison_powder", "==1"]}])])
FILES["antidote"] = item_file("antidote", {"sprite": "rustbm/textures/items.png#2", "max_stack": 32,
                                           "use": "drink: clears the player's potion effects"}, [
    sc("antidote", "item antidote, stack of 32", 1, A("antidote", "L1:"),
       [{"give": "rustbm:antidote", "count": 32}, {"expect_item": ["rustbm:antidote", "==32"]}]),
    sc("antidote", "drinking an antidote clears the potion effects", 2, A("antidote", "L2:"),
       [{"command": "effect give @s minecraft:poison 30 1"}, {"wait": 2}, {"expect_effect": "poison"},
        {"hold": "rustbm:antidote", "count": 1}, {"use_item": True}, {"wait": 2},
        {"ctl": ["command", "effect query @s"], "expect": "(?s)^((?!poison).)*$"}]),
])

# ---- sulfur ore -------------------------------------------------------------
so = "sulfur_ore"
FILES[so] = block_file(so, {
    "shape": "full", "facing": "none", "gui": None, "energy": None, "faces": {"all": "rustbm/textures/blocks.png#10"},
}, [
    sc(so, "placed as a cube, needs a stone pickaxe", 1, A(so, "L1:"),
       START + [setb(T, "rustbm:" + so), expect_b(T, "rustbm:" + so), {"hold": "minecraft:wooden_pickaxe", "count": 1},
                {"break": T}, {"wait": 5}, {"expect_item": ["rustbm:sulfur", "==0"]}]),
    sc(so, "breaks into 3 to 5 sulfur with a pickaxe", 3, A(so, "L3:"),
       START + [setb(T, "rustbm:" + so), {"hold": "minecraft:iron_pickaxe", "count": 1},
                {"break": T}, {"wait": 10}, {"tp": T}, {"wait": 10},
                {"expect_item": ["rustbm:sulfur", ">=3"]}, {"expect_item": ["rustbm:sulfur", "<=5"]}]),
    sc(so, "smelts to 4 sulfur in a furnace", 4, [A(so, "L4:"), A("sulfur", "L4: smelting")],
       START + [setb(T, "minecraft:furnace"), {"insert": T + ["rustbm:sulfur_ore", 1]},
                {"insert": T + ["minecraft:coal", 1]}, {"wait": 220},
                {"expect_container": T + ["rustbm:sulfur", "==4"]}],
       for_=[so, "sulfur"]),
])

# ---- multiblock filler ------------------------------------------------------
mf = "multiblock_filler"
FILES[mf] = block_file(mf, {
    "shape": "full", "facing": "none", "gui": None, "energy": None, "faces": {},
}, [
    sc(mf, "placed as a block", 1, A(mf, "L1:"),
       START + [setb(T, "rustbm:" + mf), {"wait": 2}, expect_b(T, "rustbm:" + mf)]),
    sc(mf, "breaking drops nothing", 3, A(mf, "L3:"),
       START + [setb(T, "rustbm:" + mf), {"break": T}, {"wait": 5}, drop("rustbm:" + mf, "==0")]),
    sc(mf, "breaking it removes it", 3, A(mf, "L3:"),
       START + [setb(T, "rustbm:" + mf), {"break": T}, {"wait": 5}, count_b(T, "rustbm:" + mf, "==0")]),
    sc(mf, "right click on a filler with no main block does nothing", 4, A(mf, "L4:"),
       START + [setb(T, "rustbm:" + mf), {"interact": T}, {"wait": 10}, count_b(T, "rustbm:" + mf, "==1")]),
    sc(mf, "holds no inventory", 6, A(mf, "L6:"),
       START + [setb(T, "rustbm:" + mf), {"insert": T + ["minecraft:stone", 1]},
                {"expect_container": T + ["minecraft:stone", "==0"]}]),
])

for cid, doc in FILES.items():
    path = os.path.join(HERE, cid + ".json")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print("wrote", cid, len(doc["scenarios"]))

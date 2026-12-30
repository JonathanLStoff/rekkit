#!/usr/bin/env python3
"""Writes planning/mods/rustbm.contract/<id>.json for the carriers slice (writer a).

Facts come from planning/mods/rustbm.parts/carriers.md (kinds table, texture
formula, item icons) and carriers.features.json (the attributes each scenario
must cover). One function per family: explosive blocks, grenades, minecarts,
entities. Run: python mods/rustbm/gen_contracts_carriers.py
"""
import json
import os
import re

from gen_craft import craft

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "planning", "mods", "rustbm.contract")
FEAT = os.path.join(ROOT, "planning", "mods", "rustbm.parts", "carriers.features.json")
WHOLE = os.path.join(ROOT, "planning", "mods", "rustbm.features.json")

BLOCKS = "rustbm/textures/blocks.png"
ITEMS = "rustbm/textures/items.png"
ROW = {1: 16, 2: 48, 3: 80, 4: 112}     # rowPrefix for tier 1..4
BASE = {1: 0, 2: 7, 3: 13, 4: 20}       # columnPrefix base for tier 1..4
MINE_ID = 25

# kind id -> (spec id, tier, fuse, proceduralInterval, getRadius); from the kinds table
KINDS = [
    ("condensed", 1, 1, -1, 2), ("shrapnel", 1, 100, -1, 20), ("incendiary", 1, 100, -1, 14),
    ("chemical", 1, 100, -1, 14), ("anvil", 1, 100, -1, 20), ("repulsive", 1, 120, -1, 16),
    ("attractive", 1, 120, -1, 16), ("fragmentation", 2, 100, -1, 20), ("contagious", 2, 100, -1, 20),
    ("sonic", 2, 100, 4, 8), ("breaching", 2, 10, -1, 6), ("rejuvenation", 2, 100, -1, 16),
    ("thermobaric", 2, 120, 1, 20), ("nuclear", 3, 200, 1, 35), ("emp", 3, 100, -1, 50),
    ("exothermic", 3, 100, 5, 5), ("endothermic", 3, 100, 5, 40), ("anti_gravitational", 3, 100, 1, 15),
    ("ender", 3, 100, 1, 20), ("hypersonic", 3, 100, 4, 12), ("antimatter", 4, 300, 1, 40),
    ("red_matter", 4, 100, 1, 35),
]
MINE = ("s_mine", 2, 40, 1, 20)
C = [1, 1, 1]          # the block or cart under test, on the stone floor at y 0
FLOOR = {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~8 ~0 ~8 minecraft:stone"], "at": [0, 0, 0]}
MISSING = []
# a placed block faces the placer: a player on the +z side (yaw 180) gives south, on the +x side (yaw 90) gives east.
# The player is moved with tp, more than 2 blocks away, because use-on turns the player to the target.
SOUTH = "facing[^a-z]+south"
EAST = "facing[^a-z]+east"
STAND_SOUTH = {"tp": [1, 1, 5]}
STAND_EAST = {"tp": [5, 1, 1]}
# kinds that leave fire (incendiary) or some block other than the explosive at the spot (exothermic)
FIRE_KINDS = ("incendiary",)
NOT_BLOCK_KINDS = ("incendiary", "exothermic")


def strip(text):
    return re.sub(r"^L\d: ", "", text)


def level_of(text):
    return int(text[1])


def sc(owner, lvl, text, steps, area=(10, 10)):
    return {"name": f"{owner}: {strip(text)}", "for": [owner], "level": lvl,
            "covers": [strip(text)], "area": list(area), "steps": steps}


def ban_attr(owner, t):
    """A ban region or a disabled kind cannot be set yet: left uncovered, not faked."""
    if "all mods together" not in t or "placement in a region" in t:  # the explosive ban is tested (ban_place_steps)
        return False
    MISSING.append(f"{owner}: '{strip(t)}' has a config clause (a disabled kind) that no config controls: left uncovered")
    return True


def wait_fuse(fuse):
    return max(60, fuse) + 30


def flint_steps(block):
    return [{"give": "minecraft:flint_and_steel", "count": 1},
            {"use": "minecraft:flint_and_steel", "on": C}]


def no_item(item):
    """What the blast threw about is cobblestone, so only this kind's explosive item is checked."""
    return {"expect_entity": [f"minecraft:item,nbt={{Item:{{id:\"{item}\"}}}}", "==0"], "radius": 5}


def spot_steps(item, kind, after_blast):
    """The spot where the explosive stood: air, or what the blast left there (never the block itself)."""
    if kind in NOT_BLOCK_KINDS:
        steps = [{"expect_blocks": [1, 1, 1, 1, 1, 1, item, "==0"]}]
    else:
        steps = [{"expect_block": [1, 1, 1, "air"]}]
    if kind in FIRE_KINDS and after_blast:
        steps.append({"expect_blocks": [-2, 1, -2, 4, 3, 4, "minecraft:fire", ">=1"]})
    return steps


def short_steps(item, radius):
    """Short fuse (below 40): the TNT is gone before a check, so check what the blast did.
    A blast removes part of the floor, so the check is fewer stone than the floor had (a do-nothing block keeps all)."""
    box, cells = ([0, 0, 0, 2, 0, 2], 9) if radius <= 2 else ([0, 0, 0, 4, 0, 4], 25)
    steps = [{"expect_block": [1, 1, 1, "air"]}, {"expect_blocks": box + ["minecraft:stone", f"<{cells}"]}]
    if "breaching" in item:  # the block is placed facing south (base in block_steps): it digs that column
        steps.append({"expect_blocks": [1, 0, 2, 1, 0, 4, "minecraft:stone", "==0"]})
    return steps


# ---------- explosive blocks (22 kinds and the S-mine) ----------

def block_steps(bid, fuse, interval, radius, key):
    item = f"rustbm:{bid}"
    kind = bid.replace("_explosives", "")
    short = fuse < 40
    base = [FLOOR, {"remove": C}, {"setblock": [1, 1, 1, item + ("[facing=south]" if kind == "breaching" else "")]}]
    if key == "place":
        return base + [{"wait": 5}, {"expect_block": [1, 1, 1, item]}]
    if key == "itemuse":
        return [FLOOR, {"remove": C}, {"give": item, "count": 2}, STAND_SOUTH,
                {"use": item, "on": [1, 0, 1]}, {"wait": 5}, {"expect_block": [1, 1, 1, SOUTH]},
                {"remove": C}, STAND_EAST, {"use": item, "on": [1, 0, 1]},
                {"wait": 5}, {"expect_block": [1, 1, 1, EAST]}]
    if key in ("redstone_top", "redstone_side"):
        at = [1, 2, 1] if key == "redstone_top" else [2, 1, 1]
        if short:
            check = short_steps(item, radius)
        else:
            check = [{"expect_entity": ["minecraft:tnt", ">=1"], "radius": 5}] + spot_steps(item, kind, False)
        return base + [{"setblock": [*at, "minecraft:redstone_block"]}, {"wait": 5}] + check + [no_item(item)]
    if key == "flint":
        check = short_steps(item, radius) if short else [{"expect_entity": ["minecraft:tnt", ">=1"], "radius": 5}] + spot_steps(item, kind, False)
        return base + flint_steps(bid) + [{"wait": 5}] + check
    if key == "blast":
        wait = fuse + 30 if interval <= 0 else fuse + 230
        if short:
            check = short_steps(item, radius)
        else:
            check = spot_steps(item, kind, True) + [{"expect_entity": ["minecraft:tnt", "==0"], "radius": 60}]
        return base + flint_steps(bid) + [{"wait": wait}] + check + [no_item(item)]
    if key == "persist":
        # each kind is a block of its own: the block that comes back is the saved id and facing
        return [FLOOR, {"remove": C}, {"give": item, "count": 1}, STAND_EAST,
                {"use": item, "on": [1, 0, 1]}, {"wait": 5}, {"expect_block": [1, 1, 1, EAST]},
                {"expect_block": [1, 1, 1, item]},
                {"reload_chunk": True}, {"wait": 5}, {"expect_block": [1, 1, 1, EAST]},
                {"expect_block": [1, 1, 1, item]}]
    raise KeyError(key)


def ban_place_steps(bid, own=True):
    """A player places the block in a cell the explosive ban covers: air and the item on the ground. Then the kind's own flag
    (the word is the block id), and after the unban the block places. The item is found, then killed before the next try."""
    item = f"rustbm:{bid}"
    kill = {"command": "kill @e[type=minecraft:item,distance=..40]"}  # so any item found is the one dropped here

    def ban(what, on=True):
        verb = "ban" if on else "unban"
        return {"ctl": ["command", f"rustbm {verb} {{x}} {{y}} {{z}} {{x}} {{y}} {{z}} {what}"], "at": C}

    def try_place():
        return [{"give": item, "count": 1}, {"use": item, "on": [1, 0, 1]}, {"wait": 5},
                {"expect_block": [1, 1, 1, "air"]}, {"expect_entity": ["minecraft:item", ">=1"], "radius": 10}, kill]
    # control: a dropped item is seen by this selector (a summoned one); then cleared
    control = [{"summon": "minecraft:item", "at": [1, 2, 1], "nbt": "{Item:{id:\"minecraft:stone\",count:1}}"},
               {"expect_entity": ["minecraft:item", ">=1"], "radius": 10}, kill]
    tail = [ban("explosive", False)]
    if own:  # the kind's own flag (the S-mine has none: only the explosive ban applies to it)
        tail += [ban(bid)] + try_place() + [ban(bid, False)]
    return ([FLOOR, {"remove": C}, kill, STAND_EAST] + control + [ban("explosive")] + try_place() + tail
            + [{"give": item, "count": 1}, {"use": item, "on": [1, 0, 1]}, {"wait": 5}, {"expect_block": [1, 1, 1, item]}])


def payload_scenario(bid, t, lvl, carriers):
    """The kind's carriers are each made from the real recipe (the block is an ingredient); the line is covered only when all are made."""
    made = [craft(c, [strip(t)], lvl) for c in carriers]
    if not all(made):
        MISSING.append(f"{bid}: '{strip(t)}' has a carrier no recipe makes yet")
        return None
    steps = []
    for n, s in enumerate(made):
        if n:  # the crafter and chest are rebuilt for the next carrier
            # The power goes too: a crafter fires only when its power comes on.
            steps += [{"remove": [1, 0, 0]}, {"remove": [0, 0, 0]}, {"remove": [0, 1, 0]}, {"wait": 2}]
        steps += s["steps"]
    out = {"for": [bid], "name": f"{bid}: {strip(t)}", "level": lvl, "covers": [strip(t)], "steps": steps}
    if with_ := sorted({w for s in made for w in s.get("with", [])}):
        out["with"] = with_
    return out


def disabled_steps(bid):
    """A kind switched off by `rustbm disable` does not spawn when lit: no TNT appears, and the block is removed as it is lit (BZhaDan#yinZha sets air after spawnZhaDan). Enabled again at the start and the end."""
    item = f"rustbm:{bid}"
    enable = {"command": f"rustbm enable {bid}"}
    return [enable, FLOOR, {"remove": C}, {"command": f"rustbm disable {bid}"}, {"setblock": [1, 1, 1, item]}, {"wait": 5},
            {"give": "minecraft:flint_and_steel", "count": 1}, {"use": "minecraft:flint_and_steel", "on": C}, {"wait": 40},
            {"expect_block": [1, 1, 1, "air"]}, {"expect_entity": ["minecraft:tnt", "==0"], "radius": 6}, enable]


def block_dispatch(bid, fuse, interval, radius, attrs):
    out = []
    area = (max(10, min(48, 2 * radius + 6)),) * 2
    for lvl, text in attrs:
        t = text
        if ban_attr(bid, t):
            continue
        if "does not spawn when primed" in t:
            out.append(sc(bid, lvl, t, disabled_steps(bid), area))
            continue
        if "placement in a region" in t:
            out.append(sc(bid, lvl, t, ban_place_steps(bid, own=bid != "s_mine"), area))
            continue
        if "payload of" in t:
            carriers = re.findall(r"[a-z_]+_(?:missile|grenade|minecart)", strip(t))
            if made := payload_scenario(bid, t, lvl, carriers):
                out.append(made)
            continue
        if "placement and hitbox" in t or "plate hitbox" in t or "placed from" in t:
            key = "place"
        elif "item use" in t:
            key = "itemuse"
        elif "block function" in t:
            key = "redstone_top"
        elif "a lit explosive of kind" in t:
            key = "blast"
        elif "interaction" in t:
            key = "flint"
        elif "persistence" in t:
            key = "persist"
        elif "automation and sides" in t:
            out.append(sc(bid, lvl, t, block_steps(bid, fuse, interval, radius, "redstone_top"), area))
            key = "redstone_side"
        elif "payload of" in t:
            MISSING.append(f"{bid}: '{strip(t)}' needs the missile slice (not in carriers)")
            continue
        else:
            MISSING.append(f"{bid}: no builder for '{strip(t)}'")
            continue
        out.append(sc(bid, lvl, t, block_steps(bid, fuse, interval, radius, key), area))
    return out


def block_contract(bid, kid, tier, fuse, interval, radius, attrs, is_mine=False):
    idx = ROW[tier] + 3 * (kid - BASE[tier])
    return {
        "id": bid,
        "shape": [0, 0, 0, 16, 3.2, 16] if is_mine else "full",
        "facing": "all",
        "faces": {"bottom": f"{BLOCKS}#{idx}", "top": f"{BLOCKS}#{idx + 1}", "side": f"{BLOCKS}#{idx + 2}"},
        "gui": None,
        "energy": None,
        "scenarios": block_dispatch(bid, fuse, interval, radius, attrs),
    }


# ---------- grenade items ----------

THROW = {"ctl": ["mouse", "right", "click"]}  # one throw; use_item holds the button for a second
BIG_FLOOR = {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~40 ~0 ~40 minecraft:stone"], "at": [0, 0, 0]}
BAN_ALL = {"command": "rustbm ban -30000000 -64 -30000000 30000000 319 30000000 grenade"}
UNBAN_ALL = {"command": "rustbm unban -30000000 -64 -30000000 30000000 319 30000000 grenade"}


def kind_check(kind):
    """(before the throw, after the blast): the kind's own effect, not only that the grenade is gone.
    The grenade lands on the spot the player aims at (1.5, 1, 1.5); the pig stands 3 blocks off it."""
    # Speed 0 keeps the pig from walking; NoAI would also keep a blast from pushing it.
    still = '{attributes:[{id:"minecraft:movement_speed",base:0.0}]}'

    def pig(nbt, at=(4, 1, 4)):
        return [BIG_FLOOR, {"tp": [1, 1, 1]}, {"ctl": ["look-at", "{x}.5", "{y}.5", "{z}.5"], "at": [1, 0, 1]},
                {"summon": "minecraft:pig", "at": list(at), "nbt": nbt}, {"wait": 5}]
    sel = "@e[type=minecraft:pig,limit=1,distance=..40]"
    if kind == "incendiary":
        return [], [{"expect_blocks": [-30, 0, -30, 30, 4, 30, "minecraft:fire", ">=1"]}]
    if kind == "anvil":
        # anvil fragments are arrows: 5 damage to what they fall on (hurt or killed); no block is placed
        return pig("{NoAI:1b}", (3, 1, 1)), [{"expect_entity": ["minecraft:pig,nbt={Health:10.0f}", "==0"], "radius": 40}]
    if kind == "chemical":
        return pig("{NoAI:1b}"), [{"expect_entity": ['minecraft:pig,nbt={active_effects:[{id:"rustbm:toxin"}]}', ">=1"], "radius": 40}]
    if kind == "shrapnel":
        # critical arrows (base damage 11) kill a 10-health pig
        return pig("{NoAI:1b}"), [{"expect_entity": ["minecraft:pig", "==0"], "radius": 40}]
    if kind == "repulsive":
        return pig(still) + [{"data": {"entity": sel, "path": "Pos[2]"}, "save": "z0"}], \
            [{"data": {"entity": sel, "path": "Pos[2]"}, "save": "z1"}, {"expect_value": "$z1 > $z0 + 0.3"}]
    if kind == "attractive":
        return pig(still) + [{"data": {"entity": sel, "path": "Pos[2]"}, "save": "z0"}], \
            [{"data": {"entity": sel, "path": "Pos[2]"}, "save": "z1"}, {"expect_value": "$z1 < $z0 - 0.3"}]
    return [], []


def grenade_steps(kind, kid, fuse, key):
    item = f"rustbm:{kind}_grenade"
    if key == "stack":
        return [{"give": item, "count": 64}, {"expect_item": [item, ">=64"]}]
    if key == "throw":
        return [{"give": item, "count": 1}, THROW, {"wait": 5},
                {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", ">=1"], "radius": 40}]
    if key == "explode":
        pre, post = kind_check(kind)
        return [*pre, {"give": item, "count": 1}, THROW, {"wait": wait_fuse(fuse)},
                {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", "==0"], "radius": 30}, *post]
    if key == "dispenser":
        return [FLOOR, {"setblock": [1, 1, 1, "minecraft:dispenser[facing=south]"]},
                {"insert": [1, 1, 1, item, 1]}, {"setblock": [1, 2, 1, "minecraft:redstone_block"]},
                {"wait": 10}, {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", ">=1"], "radius": 10}]
    if key == "ban":
        # a world-wide ban (absolute box): the flying grenade becomes its item; a throw under it is refused
        # thrown away from the player, who would pick the item up after its 10 ticks
        aim = [{"tp": [1, 1, 5]}, {"ctl": ["look-at", "{x}.5", "{y}.5", "{z}.5"], "at": [1, 0, 1]}]
        found = f"minecraft:item,nbt={{Item:{{id:\"{item}\"}}}}"
        return [UNBAN_ALL, {"command": "kill @e[type=minecraft:item,distance=..40]"}, FLOOR, *aim,
                {"give": item, "count": 1}, THROW, BAN_ALL, {"wait": 5},
                {"expect_entity": [found, "==1"], "radius": 10},
                {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", "==0"], "radius": 10},
                {"command": "kill @e[type=minecraft:item,distance=..40]"}, UNBAN_ALL,
                *aim, {"give": item, "count": 1}, BAN_ALL, THROW, {"wait": 10},
                {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", "==0"], "radius": 10},
                {"expect_message": "Grenades are banned in this region."},
                {"expect_item": [item, ">=1"]},
                UNBAN_ALL, THROW, {"wait": 5},
                {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", ">=1"], "radius": 10},
                {"command": "kill @e[type=minecraft:item_display,tag=icbm_grenade]"},
                {"command": f"clear @s {item}"}, UNBAN_ALL]
    if key == "dropped":
        # stored: the kind, carried by the item id; found again after a reload
        return [FLOOR, {"summon": "minecraft:item", "at": [1, 2, 1],
                        "nbt": "{Item:{id:\"%s\",count:1}}" % item},
                {"wait": 5}, {"reload_chunk": True}, {"wait": 5},
                {"expect_entity": ["minecraft:item", ">=1"], "radius": 5},
                {"expect_entity": [f"minecraft:item,nbt={{Item:{{id:\"{item}\"}}}}", ">=1"], "radius": 5}]
    raise KeyError(key)


def grenade_item(kind, kid, fuse, attrs):
    out = []
    bid = f"{kind}_grenade"
    for lvl, t in attrs:
        if "grenade region becomes an item" in t:
            out.append(sc(bid, lvl, t, grenade_steps(kind, kid, fuse, "ban")))
            continue
        if ban_attr(bid, t):
            continue
        if strip(t).startswith("crafted as"):
            if made := craft(bid, strip(t), lvl):
                out.append(made)
            else:
                MISSING.append(f"{bid}: '{strip(t)}' has an ingredient no mod makes yet")
            continue
        if strip(t).startswith("placement: none") or re.match(r"item \w+,", strip(t)):
            key = "stack"
        elif "item use" in t or strip(t).startswith("throws"):
            key = "throw"
        elif "block function" in t:
            key = "explode"
        elif "interaction" in t or "automation and sides" in t:
            key = "dispenser"
        elif "persistence" in t:
            key = "dropped"
        else:
            MISSING.append(f"{bid}: no builder for '{strip(t)}'")
            continue
        out.append(sc(bid, lvl, t, grenade_steps(kind, kid, fuse, key)))
    return {"id": bid, "sprite": f"{ITEMS}#{64 + kid}", "max_stack": 64, "durability": None,
            "scenarios": out}


# ---------- minecart items ----------

def cart_steps(kind, fuse, key):
    item = f"rustbm:{kind}_minecart"
    # Measured at the rail's own block, not from the player: the player stands 2 blocks south of the rail.
    KILL = {"ctl": ["command", "execute positioned {x} {y} {z} run kill @e[type=minecraft:minecart,distance=..8]"],
            "at": [0, 0, 0]}
    STAND_CART = {"tp": [1, 1, 3]}
    shown = {"ctl": ["command", "execute positioned {x} {y} {z} run data get entity @e[type=minecraft:minecart,distance=..2,limit=1]"],
             "at": C, "expect": f"{kind}_explosives"}

    def cart_at(pos, present):
        cmd = "execute positioned {x} {y} {z} if entity @e[type=minecraft:minecart,distance=..2]"
        return {"ctl": ["command", cmd], "at": pos,
                "expect": "Count: [1-9]" if present else "(?s)^(?!.*Count: [1-9])"}

    # Scenarios start in creative, where a placed item is not used up.
    survival = {"command": "gamemode survival"}
    rail = [survival, KILL, FLOOR, {"setblock": [1, 1, 1, "minecraft:rail"]}, {"give": item, "count": 1},
            STAND_CART, {"use": item, "on": C}, {"wait": 5}]
    # The `interact_entity` step sees no minecarts: aim at the cart and click.
    aim = {"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": C}
    light = [{"give": "minecraft:flint_and_steel", "count": 1}, {"hold": "minecraft:flint_and_steel"}, aim,
             {"wait": 5}, {"ctl": ["mouse", "right", "click"]}, {"wait": wait_fuse(fuse)}, cart_at(C, False)]
    if key == "rail":
        return rail + [cart_at(C, True), shown, {"expect_item": [item, "==0"]}]
    if key == "powered":
        return [KILL, FLOOR, {"setblock": [1, 1, 1, "minecraft:rail"]},
                {"setblock": [0, 1, 1, "minecraft:redstone_block"]},
                {"give": item, "count": 1}, STAND_CART, {"use": item, "on": C}, cart_at(C, True),
                {"wait": wait_fuse(fuse)}, cart_at(C, False)]
    if key == "flint":
        hit = [{"ctl": ["mouse", "left", "click"]}, {"wait": 12}]  # fists never break a cart: 10 of its 40, healed 1 a tick; a sword's 60 does
        broken = [cart_at(C, True), aim, {"wait": 5}] + [{"give": "minecraft:iron_sword", "count": 1}, {"hold": "minecraft:iron_sword"}] + hit + [
            cart_at(C, False), {"tp": C}, {"wait": 40}, {"expect_item": [item, "==1"]}]
        return rail + broken + [STAND_CART, {"use": item, "on": C}, {"wait": 5}, cart_at(C, True)] + light
    if key == "persist":
        # The kind is the displayed block; that the cart still lights proves that its own state came back too.
        return rail + [{"reload_chunk": True}, {"wait": 5}, cart_at(C, True), shown] + light
    if key == "ban_ignored":
        # the cart is placed although the region bans minecarts (the kept quirk)
        ban = {"ctl": ["command", "rustbm ban {x} {y} {z} {x} {y} {z} minecart"], "at": C}
        unban = {"ctl": ["command", "rustbm unban {x} {y} {z} {x} {y} {z} minecart"], "at": C}
        return [survival, KILL, FLOOR, {"setblock": [1, 1, 1, "minecraft:rail"]}, unban, ban,
                {"give": item, "count": 1}, STAND_CART, {"use": item, "on": C}, {"wait": 5},
                cart_at(C, True), unban, KILL]
    if key == "dispenser":
        return [KILL, FLOOR, {"setblock": [1, 1, 2, "minecraft:rail"]},
                {"setblock": [1, 1, 1, "minecraft:dispenser[facing=south]"]},
                {"insert": [1, 1, 1, item, 1]}, {"setblock": [1, 2, 1, "minecraft:redstone_block"]},
                {"wait": 10}, cart_at([1, 1, 2], True)]
    raise KeyError(key)


def cart_item(kind, kid, fuse, attrs):
    out = []
    bid = f"{kind}_minecart"
    for lvl, t in attrs:
        if "the cart ignores the minecart ban" in t:
            out.append(sc(bid, lvl, t, cart_steps(kind, fuse, "ban_ignored")))
            continue
        if ban_attr(bid, t):
            continue
        if strip(t).startswith("crafted as"):
            if made := craft(bid, strip(t), lvl):
                out.append(made)
            else:
                MISSING.append(f"{bid}: '{strip(t)}' has an ingredient no mod makes yet")
            continue
        if re.match(r"item \w+,", strip(t)):
            out.append(sc(bid, lvl, t, [{"give": f"rustbm:{bid}", "count": 1}, {"expect_item": [f"rustbm:{bid}", "==1"]}]))
            continue
        if strip(t).startswith("placement:") or "item use" in t or "placed on rails" in t:
            key = "rail"
        elif "block function" in t:
            key = "powered"
        elif "interaction" in t:
            key = "flint"
        elif "persistence" in t:
            key = "persist"
        elif "automation and sides" in t:
            key = "dispenser"
        else:
            MISSING.append(f"{bid}: no builder for '{strip(t)}'")
            continue
        out.append(sc(bid, lvl, t, cart_steps(kind, fuse, key)))
    return {"id": bid, "sprite": f"{ITEMS}#135", "max_stack": 1, "durability": None,
            "scenarios": out}


# ---------- entities ----------

def entity_contract(eid, attrs, builders):
    out = []
    for lvl, t in attrs:
        if ban_attr(eid, t):
            continue
        hit = next(((k, fn) for k, fn in builders if k in t), None)
        if hit is None:
            MISSING.append(f"{eid}: no builder for '{strip(t)}'")
            continue
        # a blast's effect is 35 blocks wide: the floor and the sphere need the larger patch
        out.append(sc(eid, lvl, t, builders_steps(eid, hit[1]), (48, 48) if eid == "blast" else (10, 10)))
    return {"id": eid, "scenarios": out}


def builders_steps(eid, key):
    if eid == "explosive":
        if key == "hitbox":
            # ours, not a plain TNT: prime() in explosive.rs, nothing under it, lit by a redstone block above. Shrapnel: its
            # fuse of 100 outlasts both reads (condensed has 1). 28 up: the data step searches within 32 blocks.
            return [{"setblock": [1, 28, 1, "rustbm:shrapnel_explosives"]},
                    {"setblock": [1, 29, 1, "minecraft:redstone_block"]}, {"wait": 5},
                    {"data": {"entity": "@e[type=minecraft:tnt,limit=1]", "path": "Pos[1]"}, "save": "y1"},
                    {"wait": 20},
                    {"data": {"entity": "@e[type=minecraft:tnt,limit=1]", "path": "Pos[1]"}, "save": "y2"},
                    {"expect_value": "$y2 < $y1"}]
        if key == "fuse":
            return [{"summon": "minecraft:tnt", "at": [1, 2, 1], "nbt": "{Fuse:20b}"}, {"wait": 40},
                    {"expect_entity": ["minecraft:tnt", "==0"], "radius": 8}]
        if key == "persist":
            return [{"summon": "minecraft:tnt", "at": [1, 2, 1], "nbt": "{Fuse:100b}"},
                    {"data": {"entity": "@e[type=minecraft:tnt,limit=1]", "path": "Fuse"}, "save": "f1"},
                    {"reload_chunk": True}, {"wait": 5},
                    {"data": {"entity": "@e[type=minecraft:tnt,limit=1]", "path": "Fuse"}, "save": "f2"},
                    {"expect_value": "$f2 <= $f1"}]
    if eid == "blast":
        # A running blast is no entity: it is a list kept in a level attachment. Red matter (fuse 100) takes six
        # blocks a tick from the floor for as long as it runs, so the stone count falls while it goes on.
        light = [BIG_FLOOR, {"setblock": [1, 1, 1, "rustbm:red_matter_explosives"]}] + flint_steps("red_matter")
        stone = [0, 0, 0, 40, 0, 40, "minecraft:stone"]
        if key == "run":
            return light + [{"wait": 110}, {"blocks": stone, "save": "n1"}, {"wait": 60},
                            {"blocks": stone, "save": "n2"}, {"command": "rustbm lag 64"}, {"expect_value": "$n2 < $n1"}]
        if key == "persist":
            # the blast is still running at the reload: it must go on eating after it, not stop
            return light + [{"wait": 110}, {"blocks": stone, "save": "n1"}, {"reload_chunk": True}, {"wait": 20},
                            {"blocks": stone, "save": "n2"}, {"command": "rustbm lag 64"}, {"expect_value": "$n2 < $n1"}]
    if eid == "grenade":
        if key == "throw":
            return [{"give": "rustbm:condensed_grenade", "count": 1}, THROW, {"wait": 3},
                    {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", ">=1"], "radius": 40}]
        if key == "explode":
            return [{"give": "rustbm:condensed_grenade", "count": 1}, THROW, {"wait": 80},
                    {"expect_entity": ["minecraft:item_display,tag=icbm_grenade", "==0"], "radius": 30}]
        if key == "persist":
            # The kind lives in the level's saved movers; the display summoned again from them shows it as its item.
            # Shrapnel, not condensed: kind 0 is also what a lost kind would read as.
            mine = 'minecraft:item_display,tag=icbm_grenade,nbt={item:{id:"rustbm:shrapnel_grenade"}}'
            return [{"give": "rustbm:shrapnel_grenade", "count": 1}, THROW, {"wait": 3},
                    {"expect_entity": [mine, "==1"], "radius": 40}, {"reload_chunk": True}, {"wait": 3},
                    {"expect_entity": [mine, "==1"], "radius": 40}]
    if eid == "explosive_minecart":
        if key == "rail":
            return cart_steps("condensed", 1, "rail")
        if key == "prime":
            return cart_steps("condensed", 1, "powered")
        if key == "flint":
            return cart_steps("condensed", 1, "flint")
        if key == "persist":
            return cart_steps("condensed", 1, "persist")
    raise KeyError((eid, key))


ENTITY_BUILDERS = {
    "explosive": [("placement and hitbox", "hitbox"), ("block function", "fuse"),
                  ("persistence", "persist")],
    "blast": [("block function", "run"), ("persistence", "persist")],
    "grenade": [("placement and hitbox", "throw"), ("block function", "explode"),
                ("persistence", "persist")],
    "explosive_minecart": [("placement and hitbox", "rail"), ("block function", "prime"),
                           ("interaction", "flint"), ("persistence", "persist")],
}


# ---------- potion effects: applied directly with `effect give` (the blast's own path is the missile slice) ----------

PIG_CTL = "@e[type=pig,tag=tox,limit=1]"


def fx(owner, name, steps, covers=(), lvl=3):
    """A potion scenario. covers names only the outline lines it truly tests (a partial line stays uncovered)."""
    return {"name": f"{owner}: {name}", "for": [owner], "level": lvl, "covers": list(covers),
            "area": [10, 10], "steps": steps}


def fx_start():
    return [{"command": "difficulty easy"},
            {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-2 ~6 ~ ~6 minecraft:stone"], "at": [0, 0, 0]},
            {"tp": [40, 1, 40]}]


def toxin_scenarios(owner):
    TOXIN = "Toxin potion, 1 damage every 40 ticks of duration except mutant mobs"
    # 10 s = 200 ticks: the acts at durations 200..40 (or 0) give 4 to 5 damage; a control pig without the effect keeps its health
    pig_steps = fx_start() + [
        {"summon": "minecraft:pig", "at": [2, 1, 2], "nbt": "{NoAI:1b,Tags:[\"tox\"]}"},
        {"summon": "minecraft:pig", "at": [6, 1, 2], "nbt": "{NoAI:1b,Tags:[\"toxc\"]}"},
        {"wait": 10},
        {"data": {"entity": PIG_CTL, "path": "Health"}, "save": "h0"},
        {"data": {"entity": "@e[type=pig,tag=toxc,limit=1]", "path": "Health"}, "save": "c0"},
        {"ctl": ["command", "effect give @e[type=pig,tag=tox,limit=1] rustbm:toxin 10 0"], "at": [2, 1, 2]},
        {"wait": 200},
        {"data": {"entity": PIG_CTL, "path": "Health"}, "save": "h1"},
        {"data": {"entity": "@e[type=pig,tag=toxc,limit=1]", "path": "Health"}, "save": "c1"},
        {"expect_value": "$h1 <= $h0 - 3"}, {"expect_value": "$h1 >= $h0 - 6"},
        {"expect_value": "$c1 >= $c0"},
    ]
    # a zombie is a mutant: under a stone roof (no sun) it takes no toxin, while a pig given the same effect in the same run is hurt
    zombie_steps = fx_start() + [
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~2 ~-1 ~1 ~2 ~1 minecraft:stone"], "at": [4, 1, 4]},
        {"summon": "minecraft:zombie", "at": [4, 1, 4], "nbt": "{NoAI:1b,Tags:[\"toxz\"]}"},
        {"summon": "minecraft:pig", "at": [2, 1, 2], "nbt": "{NoAI:1b,Tags:[\"tox\"]}"},
        {"wait": 10},
        {"data": {"entity": "@e[type=zombie,tag=toxz,limit=1]", "path": "Health"}, "save": "z0"},
        {"data": {"entity": PIG_CTL, "path": "Health"}, "save": "h0"},
        {"ctl": ["command", "effect give @e[type=zombie,tag=toxz,limit=1] rustbm:toxin 10 0"], "at": [4, 1, 4]},
        {"ctl": ["command", "effect give @e[type=pig,tag=tox,limit=1] rustbm:toxin 10 0"], "at": [2, 1, 2]},
        {"wait": 200},
        {"data": {"entity": "@e[type=zombie,tag=toxz,limit=1]", "path": "Health"}, "save": "z1"},
        {"data": {"entity": PIG_CTL, "path": "Health"}, "save": "h1"},
        {"expect_value": "$z1 >= $z0"},
        {"expect_value": "$h1 <= $h0 - 3"},
    ]
    return [fx(owner, "Toxin hurts a pig by about 1 health per 40 ticks over 200 ticks, the control pig is unhurt",
               pig_steps, [TOXIN]),
            fx(owner, "Toxin takes no health from a zombie (a mutant), while a pig given it in the same run loses health",
               zombie_steps, [TOXIN])]


def virus_scenarios(owner):
    # the infected cow (NoAI) and the villager 4 blocks off (NoAI); the villager is the nearest mob, so it is the one that turns
    steps = fx_start() + [
        {"summon": "minecraft:cow", "at": [2, 1, 2], "nbt": "{NoAI:1b,Tags:[\"vir\"]}"},
        {"summon": "minecraft:villager", "at": [6, 1, 2], "nbt": "{NoAI:1b,Tags:[\"virv\"]}"},
        {"wait": 10},
        {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=zombie,distance=..3]"], "at": [6, 1, 2],
         "expect": "(?s)^(?!.*Count: [1-9])"},
        {"ctl": ["command", "effect give @e[type=cow,tag=vir,limit=1] rustbm:virus 30 0"], "at": [2, 1, 2]},
        {"wait": 60},
        {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=zombie,distance=..3]"], "at": [6, 1, 2],
         "expect": "Count: [1-9]"},
        {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=villager,distance=..3]"], "at": [6, 1, 2],
         "expect": "(?s)^(?!.*Count: [1-9])"},
    ]
    # the Virus line's flag check (the protected branch) is not tested here: covers stays empty
    return [fx(owner, "Virus spreads to the nearest villager within 13 blocks and it becomes a zombie", steps)]


def frost_scenarios(owner):
    FROST = "rustbm:frost_bite"
    # 5 s = 100 ticks: the acts at durations 100..20 (or 0) give 8 to 12 health on ice; the stone cow is the control
    ice_steps = fx_start() + [
        {"setblock": [3, 0, 3, "minecraft:ice"]},
        {"summon": "minecraft:cow", "at": [3, 1, 3], "nbt": "{NoAI:1b,Tags:[\"fri\"]}"},
        {"summon": "minecraft:cow", "at": [6, 1, 6], "nbt": "{NoAI:1b,Tags:[\"frs\"]}"},
        {"wait": 10},
        {"ctl": ["command", "attribute @e[type=cow,tag=fri,limit=1] minecraft:max_health base set 40"], "at": [0, 0, 0]},
        {"ctl": ["command", "attribute @e[type=cow,tag=frs,limit=1] minecraft:max_health base set 40"], "at": [0, 0, 0]},
        {"ctl": ["command", "data merge entity @e[type=cow,tag=fri,limit=1] {{Health:30.0f}}"], "at": [0, 0, 0]},
        {"ctl": ["command", "data merge entity @e[type=cow,tag=frs,limit=1] {{Health:30.0f}}"], "at": [0, 0, 0]},
        {"wait": 5},
        {"data": {"entity": "@e[type=cow,tag=fri,limit=1]", "path": "Health"}, "save": "h0"},
        {"data": {"entity": "@e[type=cow,tag=frs,limit=1]", "path": "Health"}, "save": "c0"},
        {"ctl": ["command", "effect give @e[type=cow,tag=fri,limit=1] rustbm:frost_bite 5 0"], "at": [3, 1, 3]},
        {"ctl": ["command", "effect give @e[type=cow,tag=frs,limit=1] rustbm:frost_bite 5 0"], "at": [6, 1, 6]},
        {"wait": 100},
        {"data": {"entity": "@e[type=cow,tag=fri,limit=1]", "path": "Health"}, "save": "h1"},
        {"data": {"entity": "@e[type=cow,tag=frs,limit=1]", "path": "Health"}, "save": "c1"},
        {"expect_value": "$h1 <= $h0 - 8"}, {"expect_value": "$h1 >= $h0 - 12"},
        {"expect_value": "$c1 >= $c0"},
    ]
    # a burning cow: Frost Bite puts the fire out and removes itself at its first act
    burn_steps = fx_start() + [
        {"summon": "minecraft:cow", "at": [2, 1, 2], "nbt": "{NoAI:1b,Tags:[\"frb\"]}"},
        {"wait": 5},
        {"ctl": ["command", "attribute @e[type=cow,tag=frb,limit=1] minecraft:max_health base set 40"], "at": [0, 0, 0]},
        {"ctl": ["command", "data merge entity @e[type=cow,tag=frb,limit=1] {{Health:30.0f,Fire:200s}}"], "at": [0, 0, 0]},
        {"wait": 5},
        {"data": {"entity": "@e[type=cow,tag=frb,limit=1]", "path": "Fire"}, "save": "f0"},
        {"expect_value": "$f0 > 0"},
        {"ctl": ["command", "effect give @e[type=cow,tag=frb,limit=1] rustbm:frost_bite 30 0"], "at": [2, 1, 2]},
        {"wait": 40},
        {"data": {"entity": "@e[type=cow,tag=frb,limit=1]", "path": "Fire"}, "save": "f1"},
        {"expect_value": "$f1 <= 0"},
        {"ctl": ["command", "data get entity @e[type=cow,tag=frb,limit=1] active_effects"], "at": [0, 0, 0],
         "expect": "(?s)^(?!.*rustbm:frost_bite)"},
    ]
    # a cow under 6 health is killed at the first act; a control cow with the same health and no effect lives
    kill_steps = fx_start() + [
        {"summon": "minecraft:cow", "at": [5, 1, 5], "nbt": "{NoAI:1b,Tags:[\"frk\"]}"},
        {"summon": "minecraft:cow", "at": [1, 1, 6], "nbt": "{NoAI:1b,Tags:[\"frc\"]}"},
        {"wait": 5},
        {"ctl": ["command", "data merge entity @e[type=cow,tag=frk,limit=1] {{Health:5.0f}}"], "at": [5, 1, 5]},
        {"ctl": ["command", "data merge entity @e[type=cow,tag=frc,limit=1] {{Health:5.0f}}"], "at": [1, 1, 6]},
        {"wait": 5},
        {"data": {"entity": "@e[type=cow,tag=frk,limit=1]", "path": "Health"}, "save": "k0"},
        {"expect_value": "$k0 < 6"},
        {"ctl": ["command", "effect give @e[type=cow,tag=frk,limit=1] rustbm:frost_bite 30 0"], "at": [5, 1, 5]},
        {"wait": 25},
        {"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=cow,distance=..2]"], "at": [5, 1, 5],
         "expect": "(?s)^(?!.*Count: [1-9])"},
        {"data": {"entity": "@e[type=cow,tag=frc,limit=1]", "path": "Health"}, "save": "kc"},
        {"expect_value": "$kc > 0"},
    ]
    return [fx(owner, "Frost Bite on ice: a cow loses 2 health per 20 ticks over 100 ticks, the cow on stone does not",
               ice_steps, []),
            fx(owner, "Frost Bite puts out a burning cow and the effect is gone at its first act", burn_steps, []),
            fx(owner, "Frost Bite kills a cow under 6 health, a control cow with the same health and no effect lives",
               kill_steps, [])]


def effect_scenarios():
    """Scenarios added to the three explosive blocks whose blasts apply each potion."""
    return {"chemical_explosives": toxin_scenarios("chemical_explosives"),
            "contagious_explosives": virus_scenarios("contagious_explosives"),
            "endothermic_explosives": frost_scenarios("endothermic_explosives")}


def main():
    feat = json.load(open(FEAT, encoding="utf-8"))
    attrs_of = {}
    for section in ("blocks", "items", "entities"):
        for e in feat.get(section, []):
            attrs_of[e["id"]] = [(level_of(a), a) for a in e.get("attributes", [])]
    # the mod's whole outline lists more lines for the same ids (item meta, throws, rails, crafting)
    whole = json.load(open(WHOLE, encoding="utf-8"))
    for section in ("blocks", "items", "entities"):
        for e in whole.get(section, []):
            have = {strip(t) for _, t in attrs_of.get(e["id"], [])}
            for a in e.get("attributes", []):
                if strip(a) not in have:
                    attrs_of.setdefault(e["id"], []).append((level_of(a), a))
    # per-kind lines the outline's block entries omit (from the ticket's outline text)
    for i, (kind, tier, fuse, interval, radius) in enumerate(KINDS):
        bid = f"{kind}_explosives"
        attrs_of[bid] += [(1, f"L1: placed from {bid} (BZhaDan ctor, base texture 16)"),
                          (3, f"L3: a lit explosive of kind {kind} runs the blast (explosion slice)")]
        if i < 7:
            attrs_of[bid].append((4, f"L4: payload of {kind}_missile, {kind}_grenade and {kind}_minecart"))
        else:
            attrs_of[bid].append((4, f"L4: payload of {kind}_missile (grenade and minecart only for the first kinds)"))
    os.makedirs(OUT, exist_ok=True)
    written = []

    def write(obj):
        path = os.path.join(OUT, obj["id"] + ".json")
        with open(path, "w", encoding="utf-8") as f:
            json.dump(obj, f, indent=2, ensure_ascii=False)
            f.write("\n")
        written.append(obj["id"])

    effects = effect_scenarios()
    for i, (kind, tier, fuse, interval, radius) in enumerate(KINDS):
        bid = f"{kind}_explosives"
        obj = block_contract(bid, i, tier, fuse, interval, radius, attrs_of[bid])
        obj["scenarios"] += effects.get(bid, [])
        write(obj)
    sk, st, sf, si, sr = MINE
    write(block_contract("s_mine", MINE_ID, st, sf, si, sr, attrs_of["s_mine"], is_mine=True))

    for i, (kind, tier, fuse, interval, radius) in enumerate(KINDS[:7]):
        write(grenade_item(kind, i, fuse, attrs_of[f"{kind}_grenade"]))
    for i, (kind, tier, fuse, interval, radius) in enumerate(KINDS[:13]):
        write(cart_item(kind, i, fuse, attrs_of[f"{kind}_minecart"]))

    for eid, builders in ENTITY_BUILDERS.items():
        write(entity_contract(eid, attrs_of[eid], builders))

    total_attrs = sum(len(v) for v in attrs_of.values())
    print(f"wrote {len(written)} files; attributes in outline {total_attrs}")
    for m in MISSING:
        print("MISSING:", m)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Keeps the armour ids of planning/mods/blood_magic.contract/<id>.json at what the Java says (writer a).

Usage: python mods/blood_magic/gen_contracts_armour.py

It edits in place, and a second run changes nothing. The conversion room, forge and anvil scenarios live in the JSON
files; this script sets the facts, adds the attributes and scenarios below (found again by name), and moves every
scenario onto its plot's floor. All numbers are the original's, never the port's.
"""
import copy
import json
import os
import re

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
OUT = os.path.join(ROOT, "planning", "mods", "blood_magic.contract")
NS = "blood_magic:"

BLOCKS = ("filled_socket soul_armour_forge empty_socket glyph_of_the_adept_enchanter glyph_of_arcane_potential "
          "stability_glyph").split()
# piece: slot, HUD points of the bound piece (BoundArmour#getArmorDisplay), the vanilla item of the same slot
PIECES = {"helmet": ("head", 3, "iron_helmet"), "plate": ("chest", 8, "iron_chestplate"),
          "leggings": ("legs", 6, "iron_leggings"), "boots": ("feet", 3, "iron_boots")}
ELEMENTS = ("water", "earth", "wind", "fire")

ANVIL = "L3: cannot be combined on an anvil (any BoundArmour input cancels the anvil)"
TIP = 'L2: tooltip reads "Devilish Protection"'
PLAIN = "L2: a new piece is not enchantable and has no repair item"
WORN = "L2: worn, it is drawn with the original's own armour model and texture, not a vanilla armour's"
REPAIR = "L3: worn, its wear is repaired at once for 75 LP a point from its owner's network"
FULL = "L3: takes nothing off a hit unless all four slots hold bound or omega pieces; the full set takes 0.9 off"
UPGRADE = ("L3: worn, it runs its upgrades every tick, as many as its blood shard's level (weak 1, demon 2), and pays "
           "their LP every 200 ticks")
PIERCE = "L3: the full set takes 0.9 off a blockable hit and 0.45 off one that goes past armour"
EFFECT = {
    "water": "L4: the set gives Water Breathing and Amphibian, and Regeneration to a hurt wearer in water",
    "earth": "L4: the set gives Regeneration to a hurt wearer below y 50 and Heavy Heart above y 100",
    "wind": "L4: the set takes no fall damage, and gives a hurt wearer Regeneration above y 128 (II above y 192)",
    "fire": "L4: the set gives a burning wearer Fire Resistance, Strength (II in lava) and, when hurt, Regeneration; "
            "in water Mining Fatigue III, Slowness III and Weakness II",
}
NUM = {"regex": "(?:is|data:) (-?[0-9.]+(?:E-?\\d+)?)"}


def bare(attr):
    return attr.split(": ", 1)[1]


def sc(name, attr, steps, **more):
    covers = [attr] if isinstance(attr, str) else attr
    level = max((int(a[1]) for a in covers), default=3)
    return {"name": name, "level": level, "covers": [bare(a) for a in covers], "steps": steps, **more}


def cmd(text, **more):
    return {"command": text, **more}


def lp(name):
    return cmd("bloodmagic network get @s", save={"name": name, "regex": "(\\d+)LP"})


def absorption(name):
    return cmd("data get entity @s AbsorptionAmount", save={"name": name, **NUM})


def effects(pattern):
    return {"ctl": ["command", "data get entity @s active_effects"], "expect": pattern}


def without(effect):
    return effects(f"^(?!.*{effect})")


def amplified(effect, n):
    return effects(f"\\{{(?=[^{{}}]*minecraft:{effect})(?=[^{{}}]*amplifier: ?{n})[^{{}}]*\\}}")


FRESH = [cmd("gamemode survival"), cmd("clear @s"), {"wait": 5}]
HEAL = [cmd("effect give @s minecraft:instant_health 1 4"), {"wait": 20}]


# --- every piece -----------------------------------------------------------------------------------------------------

def plain(iid, vanilla):
    held = "execute if items entity @s weapon.mainhand"
    steps = [cmd("clear @s"), cmd(f"item replace entity @s weapon.mainhand with minecraft:{vanilla}"), {"wait": 5}]
    for part in ("enchantable", "repairable"):  # the vanilla piece has both: the reading works
        steps.append({"ctl": ["command", f"{held} minecraft:{vanilla}[minecraft:{part}]"], "expect": "Test passed"})
    steps += [cmd(f"item replace entity @s weapon.mainhand with {NS}{iid}"), {"wait": 5},
              {"ctl": ["command", f"{held} {NS}{iid}"], "expect": "Test passed"}]
    for part in ("enchantable", "repairable"):
        steps.append({"ctl": ["command", f"{held} {NS}{iid}[minecraft:{part}]"], "expect": "Test failed"})
    return sc(f"{iid} L2 a new piece is not enchantable or repairable, {vanilla} is", PLAIN, steps)


def tip(iid, name, vanilla):
    hover = [{"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"ctl": ["scroll-at", "141", "187", "1"]},
             {"wait": 5}]
    return sc(f"{iid} L2 tooltip has its own line, {vanilla} of the same name has not", TIP, [
        *FRESH, cmd(f'item replace entity @s hotbar.0 with minecraft:{vanilla}[item_name="{name}",'
                    "attribute_modifiers=[]]"), *hover, {"photo": "name_only"}, {"ctl": ["close"]}, {"wait": 5},
        cmd(f"item replace entity @s hotbar.0 with {NS}{iid}[attribute_modifiers=[]]"), *hover,
        {"expect_photo": {"name": "tooltip", "diff_from": "name_only", "region": [0.36, 0.78, 0.62, 0.86],
                          "min_changed": 600}},
        {"ctl": ["close"]}, cmd("gamemode creative")],
        notes="The lines are the lang file's tooltip.boundarmor.devprotect, then tooltip.owner.currentowner with the "
              "owner once it is bound. No step reads the text.")


def worn(iid, slot, vanilla):
    put = "item replace entity @e[type=minecraft:armor_stand,limit=1,sort=nearest] armor." + slot + " with "
    region = {"region": [0.3, 0.05, 0.7, 0.95], "no_magenta": True, "min_changed": 150}
    return sc(f"{iid} L2 worn art differs from {vanilla} on a stand", WORN, [
        cmd("clear @s"), {"summon": "minecraft:armor_stand", "at": [0, 0, 1], "nbt": "{NoGravity:1b}"}, {"wait": 20},
        {"photo": "stand"}, cmd(put + f"minecraft:{vanilla}"), {"wait": 10},
        {"expect_photo": {"name": "vanilla_worn", "diff_from": "stand", **region}},
        cmd(put + NS + iid), {"wait": 10},
        {"expect_photo": {"name": "worn", "diff_from": "stand", **region}},
        {"expect_photo": {"name": "worn_again", "diff_from": "vanilla_worn", **region}}])


def sprite(iid, attr, model):
    s = json.loads(json.dumps(model).replace("bound_helmet", iid))
    s["covers"] = [bare(attr)]
    return s


# --- the bound pieces ------------------------------------------------------------------------------------------------

def repair(iid, slot):
    return sc(f"{iid} L3 worn wear costs 75 LP a point and is gone", REPAIR, [
        *FRESH, cmd("bloodmagic network set @s 10000"),
        cmd(f"item replace entity @s armor.{slot} with {NS}{iid}[damage=10]"), {"wait": 20}, lp("lp"),
        {"expect_value": "$lp == 9250"},
        {"ctl": ["command", f"execute if items entity @s armor.{slot} {NS}{iid}"], "expect": "Test passed"},
        {"ctl": ["command", f"execute if items entity @s armor.{slot} {NS}{iid}[minecraft:damage=10]"],
         "expect": "Test failed"}])


def full_only(piece, attrs):
    others = [{"equip": f"{NS}bound_{p}", "slot": PIECES[p][0]} for p in PIECES if p != piece]
    hit = {"damage": 6, "type": "minecraft:cactus"}
    return sc(f"bound_{piece} L3 the set without it takes a cactus hit whole, with it a tenth", attrs, [
        *FRESH, cmd("bloodmagic network set @s 1000000"), {**hit, "save": "bare"}, *HEAL, *others, {"wait": 5},
        {**hit, "save": "three"}, {"expect_value": "abs($three - $bare) < 0.1"}, *HEAL,
        {"equip": f"{NS}bound_{piece}", "slot": PIECES[piece][0]}, {"wait": 5}, {**hit, "save": "four"},
        {"expect_value": "abs($four - $bare * 0.1) < 0.1"}])


def forged(piece, model, *items):
    """The piece's own forge scenario, with `items` in the sockets in this order, the result worn."""
    steps, put = [], 0
    for st in model["steps"]:
        if "insert" in st:
            put += 1
            item = items[put - 1] if put <= len(items) else None
            if item:
                steps.append({"insert": st["insert"][:3] + [NS + item, 1]})
        elif "ctl" not in st and not st.get("command", "").startswith("execute if items"):
            steps.append(copy.deepcopy(st))
            if "armor." in st.get("command", ""):
                break
    return [cmd("gamemode survival"), cmd("bloodmagic network set @s 1000"), *steps, {"wait": 20}]


def upgrades(piece, model):
    iid = f"bound_{piece}"
    return [
        sc(f"{iid} L3 worn: a fast miner sigil beside a weak shard gives Haste for 50 LP each 200 ticks", UPGRADE,
           forged(piece, model, MINER, "weak_blood_shard") + [{"expect_effect": "(?i)haste"}, lp("a"), {"wait": 420}, lp("b"),
                                         {"expect_value": "$a - $b >= 100"}, {"expect_value": "$a - $b <= 150"}]),
        sc(f"{iid} L3 worn control: the same sigil with no blood shard does nothing", [],
           forged(piece, model, MINER) + [without("haste"), lp("a"), {"wait": 220}, lp("b"),
                                          {"expect_value": "$a == $b"}])]


def helmet_only(model):
    """What holds for every bound piece alike, played on the helmet."""
    def paid(shard, what, low, high):
        # Two of the same sigil: which one the shard reaches first does not matter, only how many it runs.
        return sc(f"bound_helmet L3 worn: two fast miner sigils, {what}", UPGRADE,
                  forged("helmet", model, MINER, MINER, shard) + [
                      amplified("haste", 1), lp("a"), {"wait": 420}, lp("b"),
                      {"expect_value": f"$a - $b >= {low}"}, {"expect_value": f"$a - $b <= {high}"}])

    others = [{"equip": f"{NS}bound_{p}", "slot": PIECES[p][0]} for p in PIECES]
    drown = {"damage": 6, "type": "minecraft:drown"}
    return [
        paid("weak_blood_shard", "a weak shard runs and charges one", 100, 150),
        paid("demon_blood_shard", "a demon shard runs and charges both", 200, 300),
        sc("bound_helmet L3 the full set takes nothing off drowning", FULL, [
            *FRESH, cmd("bloodmagic network set @s 1000000"), {**drown, "save": "bare"}, *HEAL, *others, {"wait": 5},
            {**drown, "save": "set"}, {"expect_value": "$bare > 0"}, {"expect_value": "abs($set - $bare) < 0.1"}]),
        sc("bound_helmet L3 creative: wear stays and no LP is charged", REPAIR, [
            cmd("gamemode creative"), cmd("clear @s"), {"wait": 5}, cmd("bloodmagic network set @s 10000"),
            cmd(f"item replace entity @s armor.head with {NS}bound_helmet[damage=10]"), {"wait": 20}, lp("lp"),
            {"expect_value": "$lp == 10000"},
            {"ctl": ["command", f"execute if items entity @s armor.head {NS}bound_helmet[minecraft:damage=10]"],
             "expect": "Test passed"}])]


# --- the omega sets --------------------------------------------------------------------------------------------------

def omega(element, model):
    """The element's scenarios of what the worn set does, after the conversion taken from its regeneration scenario."""
    iid = f"{element}_omega_plate"
    base = []
    for st in model["steps"]:
        base.append(st)
        if st.get("expect_value") == "$convboots == 1":
            break
    x, y, z = next(st["setblock"][:3] for st in base if "master_ritual_stone" in json.dumps(st.get("setblock", "")))
    feet = [x, y + 1, z]
    here = {"at": [x, y, z]}

    def tail(name, attr, steps, before=()):
        out = sc(f"{iid} omega-set {name}", attr, list(before) + copy.deepcopy(base) + steps, area=model["area"])
        out["for"] = [f"{element}_omega_{p}" for p in PIECES]
        return out

    def level(height):
        """The wearer on one block of glass at `height`, out of the room."""
        return [cmd(f"execute at @s run fill ~ {height} ~ ~ {height + 1} ~ minecraft:air"),
                cmd(f"execute at @s run setblock ~ {height - 1} ~ minecraft:glass"),
                cmd(f"execute at @s run tp @s ~ {height} ~"), cmd("effect clear @s"), {"wait": 130}]

    drained = {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-4 ~1 ~-4 ~4 ~4 ~4 minecraft:air "
                                  "replace minecraft:%s"], **here}

    def drain(fluid):
        return {**drained, "ctl": ["command", drained["ctl"][1] % fluid]}

    hurt = cmd("attribute @s minecraft:max_health base set 40")  # half its health is missing: hurt for the whole test
    done = cmd("attribute @s minecraft:max_health base set 20")
    regen = {"expect_effect": "(?i)regeneration"}
    if element == "water":
        act = [cmd("effect clear @s"), {"wait": 5}, {"expect_effect": "(?i)water.?breathing"},
               {"expect_effect": "(?i)amphibian"}, hurt, {"wait": 130}, without("regeneration"),
               {"setblock": feet + ["minecraft:water"]}, {"wait": 130}, regen, drain("water"), done]
    elif element == "fire":
        act = [cmd("effect clear @s"), {"wait": 130}, without("strength"), hurt,
               {"setblock": feet + ["minecraft:lava"]}, {"wait": 130}, {"expect_effect": "(?i)fire.?resistance"}, regen,
               amplified("strength", 1), drain("lava"), {"setblock": feet + ["minecraft:water"]}, {"wait": 130},
               amplified("mining_fatigue", 2), amplified("slowness", 2), amplified("weakness", 1), drain("water"), done]
    elif element == "earth":
        act = [hurt, *level(75), without("regeneration"), without("heavy_heart"), *level(30), regen, *level(150),
               {"expect_effect": "(?i)heavy.?heart"}, done]
    else:
        act = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-5 ~1 ~-5 ~5 ~6 ~5 minecraft:air"],
                **here}, {"wait": 5}, {"fall": 20, "save": "fell"}, {"expect_value": "$fell == 0"}, hurt,
               *level(120), without("regeneration"), *level(140), regen, *level(200), amplified("regeneration", 1),
               done]
    first = [cmd("gamemode survival"), {"fall": 12, "save": "bare_fall"}, {"expect_value": "$bare_fall > 5"},
             *HEAL] if element == "wind" else []

    def hit(n, kind, want):
        return [absorption(f"a{n}"), {"damage": 10, "type": f"minecraft:{kind}", "save": f"h{n}"}, absorption(f"b{n}"),
                {"expect_value": f"abs($h{n} + $a{n} - $b{n} - {want}) < 0.4"}]

    # Fresh pieces after the conversion: the ones it makes carry rolled enchantments (Protection) that change a hit.
    fresh = [{"equip": f"{NS}{element}_omega_{p}", "slot": PIECES[p][0]} for p in PIECES]
    return [tail("effects of its element", EFFECT[element], act, first),
            tail("takes 0.9 off a cactus hit and 0.45 off a generic one", PIERCE,
                 [*fresh, {"wait": 5}, *hit(1, "cactus", 1), {"wait": 20}, *hit(2, "generic", 5.5)])]


# --- the inhibitor ---------------------------------------------------------------------------------------------------

MINER = "sigil_of_the_fast_miner"
TOGGLE = "L3: right-click toggles it (not when sneaking); while active its holder has Inhibit"
STOPS = "L4: Inhibit stops the upgrades of worn bound armour and their LP"
SHOWN = "L2: active, it is drawn with ArmourInhibitor_activated"
INHIBITOR = NS + "armour_inhibitor"


def inhibitor(helmet):
    take = [{"give": INHIBITOR, "count": 1}, {"hold": INHIBITOR}, {"wait": 5}]
    on = [{"use_item": True}, {"wait": 10}]
    strip = {"region": [0.28, 0.88, 0.72, 1.0], "no_magenta": True}
    stow = [cmd("item replace entity @s inventory.5 from entity @s weapon.mainhand"),
            cmd("item replace entity @s weapon.mainhand with minecraft:stick"), {"wait": 20}]
    return [
        sc("armour_inhibitor L3 active in any inventory slot, and Inhibit ends once it is gone", TOGGLE, [
            *FRESH, *take, *on, *stow, {"expect_effect": "(?i)inhibit"},
            cmd(f"clear @s {INHIBITOR}"), {"wait": 10}, without("inhibit")]),
        sc("armour_inhibitor L3 a use gives Inhibit, the next use ends it, a sneaking use does nothing", TOGGLE, [
            *FRESH, *take, without("inhibit"), {"key": "shift", "action": "down"}, {"wait": 5}, *on,
            {"key": "shift", "action": "up"}, without("inhibit"), *on, {"expect_effect": "(?i)inhibit"}, *on,
            without("inhibit")]),
        sc("armour_inhibitor L4 active, it stops the Haste and the LP of a worn helmet's sigil", STOPS,
           forged("helmet", helmet, MINER, "weak_blood_shard") + [{"expect_effect": "(?i)haste"}, *take, *on, without("haste"), lp("a"),
                                             {"wait": 420}, lp("b"), {"expect_value": "$a == $b"}, *on,
                                             {"expect_effect": "(?i)haste"}]),
        sc("armour_inhibitor L2 active art differs from the inactive", SHOWN, [
            *FRESH, *take, {"photo": "off"}, *on,
            {"expect_photo": {"name": "on", "diff_from": "off", "min_changed": 20, **strip}}])]


# --- floors ----------------------------------------------------------------------------------------------------------

LISTS = ("setblock", "insert", "interact", "on", "tp", "at", "break", "remove", "data", "expect_block", "expect_data",
         "expect_container", "expect_blocks", "blocks")
FILL = re.compile(r"fill" + r" ~(-?\d*)" * 6)


def is_pos(value):
    return isinstance(value, list) and len(value) >= 3 and all(isinstance(v, (int, float)) for v in value[:3])


def cells(steps):
    for st in steps:
        if is_pos(st.get("setblock")):
            yield st["setblock"][:3]
        fill = FILL.search(st["ctl"][1]) if "ctl" in st and len(st["ctl"]) > 1 and is_pos(st.get("at")) else None
        if fill and "positioned" in st["ctl"][1]:
            n = [int(v or 0) for v in fill.groups()]
            for part in (n[:3], n[3:]):
                yield [a + b for a, b in zip(st["at"], part)]


def onto_floor(s):
    """A plot's floor is x and z from -2 to its area less 3: move the scenario there, and give it the area it needs."""
    found = list(cells(s["steps"]))
    if not found or any("layers" in json.dumps(st.get("build", "")) for st in s["steps"]):
        return
    low = [min(c[i] for c in found) for i in range(3)]
    high = [max(c[i] for c in found) for i in range(3)]
    dx, dz = max(0, -2 - low[0]), max(0, -2 - low[2])
    if high[0] + dx > 3 or high[2] + dz > 3:
        s["area"] = [max(6, high[0] + dx + 3), max(6, high[2] + dz + 3), max(8, high[1] + 3)]
    if not (dx or dz):
        return
    for st in s["steps"]:
        for key in LISTS:
            if is_pos(st.get(key)):
                corners = 2 if key in ("expect_blocks", "blocks") else 1
                for c in range(corners):
                    st[key][3 * c] += dx
                    st[key][3 * c + 2] += dz
    # The player started one and a half blocks north of the origin: beside the first block used, as before the move.
    i = next((i for i, st in enumerate(s["steps"]) if "use" in st or "interact" in st), None)
    if i is not None and not any("tp" in st for st in s["steps"][:i]):
        x, y, z = (s["steps"][i].get("on") or s["steps"][i]["interact"])[:3]
        taken = [c for st in s["steps"][:i] if is_pos(c := st.get("setblock"))]
        spot = next(p for p in ([x, y + 1, z - 2], [x, y + 1, z - 1], [x - 1, y + 1, z], [x, y + 1, z])
                    if not any(c[:3] == p for c in taken))
        s["steps"].insert(i, {"tp": spot})


# --- writing ---------------------------------------------------------------------------------------------------------

def load(iid):
    with open(os.path.join(OUT, iid + ".json"), encoding="utf-8") as fh:
        return json.load(fh)


def named(entry, part):
    return next(s for s in entry["scenarios"] if part in s["name"])


def put(entry, attrs, scenarios):
    entry["attributes"] += [a for a in attrs if a not in entry["attributes"]]
    names = {s["name"] for s in scenarios}
    entry["scenarios"] = [s for s in entry["scenarios"] if s["name"] not in names] + scenarios


def save(entry):
    scenarios = entry.pop("scenarios")
    for s in scenarios:
        onto_floor(s)
    entry["scenarios"] = scenarios
    with open(os.path.join(OUT, entry["id"] + ".json"), "w", encoding="utf-8", newline="\n") as fh:
        json.dump(entry, fh, indent=2, ensure_ascii=False)
        fh.write("\n")
    print(f"{entry['id']}: {len(entry['attributes'])} attributes, {len(scenarios)} scenarios")


def common(entry, piece):
    slot, _, vanilla = PIECES[piece]
    iid = entry["id"]
    entry.update(armor_slot=slot, enchantability=0, repair_item=None,
                 tooltip=["Devilish Protection", "Current Owner: <name> (once bound)",
                          "Item in slot <n>: <upgrade> (one line for each upgrade)"])
    put(entry, [PLAIN, TIP, WORN], [plain(iid, vanilla), tip(iid, entry["name"], vanilla), worn(iid, slot, vanilla)])


def main():
    helmet = load("bound_helmet")
    forge_model, sprite_model = named(helmet, "L3 forge: "), named(helmet, "L2 sprite")
    refusal = named(helmet, "L3 anvil refusal")

    for iid in BLOCKS:
        entry = load(iid)
        if iid == "stability_glyph":
            entry["notes"] = ("Meta 0 is drawn with GlyphStability1 on every side; it adds 2 stability a touching face "
                              "(BlockStabilityGlyph#getAdditionalStabilityForFaceCount).")
        save(entry)

    for piece, (slot, points, _) in PIECES.items():
        entry = load(f"bound_{piece}")
        entry.update(armor=points, toughness=0)
        common(entry, piece)
        attrs = [FULL, *([a for a in entry["attributes"] if "base armour reduction 0.9" in a])]
        put(entry, [REPAIR, FULL, UPGRADE], [repair(entry["id"], slot), full_only(piece, attrs),
                                             *upgrades(piece, named(entry, "L3 forge: ")),
                                             *(helmet_only(forge_model) if piece == "helmet" else [])])
        for s in entry["scenarios"]:
            if s["name"].startswith("full bound set takes"):  # generic goes past armour: 1 - 0.9 * 0.9 of it is left
                s["steps"][-1] = {"expect_value": "abs($set - $bare * 0.19) < 0.3"}
        entry["notes"] = (
            "The gold material gives no protection of its own: BoundArmour is an ISpecialArmor, so only getProperties "
            "counts (0.225 a piece, times 0.9 for a hit that goes past armour, 0 for drowning, and for the void without "
            "a void sigil), and only with four bound or omega pieces worn. `armor` is what the HUD shows "
            "(getArmorDisplay). Soul Harden and Soul Fray change the reduction. A short network hurts the wearer.")
        save(entry)

    for element in ELEMENTS:
        for piece in PIECES:
            iid = f"{element}_omega_{piece}"
            entry = load(iid)
            common(entry, piece)
            attrs, scenarios = [ANVIL], [json.loads(json.dumps(refusal).replace("bound_helmet", iid)
                                                    .replace(f"{NS}bound|", f"{NS}{element}_omega|"))]
            if not any("sprite Omega" in a for a in entry["attributes"]):
                drawn = "L2: sprite " + os.path.basename(entry["sprite"]).rsplit(".", 1)[0]
                attrs.append(drawn)
                scenarios.append(sprite(iid, drawn, sprite_model))
            elif element != "water":  # written by an earlier run
                drawn = next(a for a in entry["attributes"] if "sprite Omega" in a)
                scenarios.append(sprite(iid, drawn, sprite_model))
            attrs += [PIERCE, EFFECT[element]]
            if piece == "plate":
                scenarios += omega(element, named(entry, "full set regenerates"))
            put(entry, attrs, scenarios)
            entry["notes"] = (
                "The HUD shows 5 points a piece (getArmorDisplay); not in `armor`, since a piece worn with no reagent "
                "turns back at once and nothing is left to read. Wear is repaired for 75 LP and 0.1 reagent a point "
                "(OmegaArmour#repairArmour): not tested. Soul Harden and Soul Fray do not change its reduction.")
            save(entry)

    entry = load("armour_inhibitor")
    entry.update(use="right-click toggles isActive (not when sneaking), costs 0 LP; while active it gives its holder "
                     "Inhibit for 2 ticks, every tick, anywhere in the inventory",
                 tooltip=["Used to suppress a soul's", "unnatural abilities.", "Activated | Deactivated",
                          "Current Owner: <name>"])
    put(entry, [TOGGLE, STOPS, SHOWN], inhibitor(forge_model))
    save(entry)


if __name__ == "__main__":
    main()

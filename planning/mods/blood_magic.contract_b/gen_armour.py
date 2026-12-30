#!/usr/bin/env python3
"""Writes blood_magic's 16 omega armour contracts (writer b) from the Java.

Run: python planning/mods/blood_magic.contract_b/gen_armour.py
Java: assets/decompiled/BloodMagic-1.7.10-1.3.3-17 (WayofTime/alchemicalWizardry/...).
"""
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD = "blood_magic"
OUTLINE = {i["id"]: i for i in json.loads(
    (HERE.parent / "blood_magic.features.json").read_text(encoding="utf-8"))["items"]}

# piece: (boost, armour slot, outline word, sprite word)
PIECES = {"helmet": (2.5, "head", "Helmet"), "plate": (4.0, "chest", "Plate"),
          "leggings": (3.5, "legs", "Leggings"), "boots": (2.0, "feet", "Boots")}
# element: (index note, reagent)
ELEMENTS = {"water": ("OmegaArmourWater", "aquasalus"), "earth": ("OmegaArmourEarth", "terrae"),
            "wind": ("OmegaArmourWind", "aether"), "fire": ("OmegaArmourFire", "incendium")}
BOOSTS = [p[0] for p in PIECES.values()]

# RitualEffectOmegaTest.java:134-195, helpers RitualEffect.java:50-73: {(x, z): rune meta}
RUNES = {}
for off, m in [(1, 5), (2, 5), (3, 0), (4, 5), (5, 0)]:
    for x, z in [(1, 1), (1, -1), (-1, -1), (-1, 1)]:
        RUNES[x * off, z * off] = m
for off, m in [(1, 6), (2, 0), (4, 0), (5, 6)]:
    for p in [(off, 0), (-off, 0), (0, -off), (0, off)]:
        RUNES[p] = m
for a, b in [(1, 3), (1, 5)]:
    for p in [(a, b), (b, a), (a, -b), (-b, a), (-a, b), (b, -a), (-a, -b), (-b, -a)]:
        RUNES[p] = 5
for i in (2, 3, 4):
    for s in (i, -i):
        RUNES.update({(-5, s): 1, (5, s): 2, (s, -5): 3, (s, 5): 4})
for i in (2, 3):
    for s in (i, -i):
        RUNES.update({(4, s): 1, (-4, s): 2, (s, 4): 3, (s, -4): 4})
for m, cells in {4: "-2,1 -2,-1 -4,1 -4,-1 -2,-3 2,-3", 3: "2,1 2,-1 4,1 4,-1 -2,3 2,3",
                 2: "1,2 -1,2 1,4 -1,4 -3,2 -3,-2", 1: "1,-2 -1,-2 1,-4 -1,-4 3,2 3,-2"}.items():
    for c in cells.split():
        RUNES[tuple(int(v) for v in c.split(","))] = m

C = 5  # the master stone is at [C, 0, C]
STONE = "minecraft:stone"


def it(name):
    return f"{MOD}:{name}"


def cmd(text, expect=None):
    return {"command": text, **({"expect": expect} if expect else {})}


def attr(a, name):
    return {"attribute": f"minecraft:{a}", "target": "@s", "save": name}


def wears(slot, item, pred="", yes=True):
    return cmd(f"execute if items entity @s armor.{slot} {it(item)}{pred}",
               "Test passed" if yes else "Test failed")


def ritual(element, walls=None, h=2):
    """Bound set on, jars, runes, activate, close the 1x1 chamber, stand on the stone, wait."""
    reagent = ELEMENTS[element][1]
    jar = (it("crystal_belljar") + '{reagentTanks:[{Reagent:"%s",amount:16000,capacity:16000}]}' % reagent)
    cells = [[C + x, 0, C + z, f"{it('ritual_stone')}[meta={m}]"] for (x, z), m in sorted(RUNES.items())]
    cells += [[C + x, 0, C + z, jar] for x, z in [(3, 0), (-3, 0)]]
    cells += [[C, 0, C, it("master_ritual_stone")]]
    shaft = [(C + x, y, C + z) for y in range(1, h + 1) for x, z in [(1, 0), (-1, 0), (0, 1), (0, -1)]]
    shaft.append((C, h + 1, C))
    crystal = it("awakened_activation_crystal")
    return ([{"equip": it("bound_" + p), "slot": s[1]} for p, s in PIECES.items()]
            + [{"give": crystal, "count": 1}, {"hold": crystal}, cmd("bloodmagic bind"),
               cmd("bloodmagic network set {player} 20000000"),
               {"build": cells}, {"wait": 2}, {"tp": [C, 1, C - 2]}, {"use": crystal, "on": [C, 0, C]},
               {"build": [[*c, (walls or {}).get(c, STONE)] for c in shaft]},
               {"tp": [C, 1, C]}, {"wait": 260}])


def on_platform(y):
    return [cmd(f"execute at @s run fill ~-1 {y - 1} ~-1 ~1 {y - 1} ~1 {STONE}"),
            cmd(f"execute at @s run tp @s ~ {y} ~"), {"wait": 120}]


def totals(health_k, health_op, dmg_k, dmg_op):
    def f(k, op):
        return math.prod(1 + b * k for b in BOOSTS) if op == 2 else 1 + sum(BOOSTS) * k
    return f(health_k, health_op), f(dmg_k, dmg_op)


def check_totals(hk, hop, dk, dop, tag):
    h, d = totals(hk, hop, dk, dop)
    return [attr("max_health", "h" + tag), attr("attack_damage", "d" + tag),
            {"expect_value": f"abs($h{tag} - $h0 * {h:.5f}) < 0.1"},
            {"expect_value": f"abs($d{tag} - $d0 * {d:.5f}) < 0.05"}]


BARE = [attr("max_health", "h0"), attr("attack_damage", "d0")]


def boost_steps(element):
    """The full set's attribute totals, with what sets the factor pinned."""
    if element in ("water", "fire"):
        biome, f, op = ("minecraft:ocean", 2.0, 2) if element == "water" else ("minecraft:nether_wastes", 2.0, 1)
        return (BARE + [cmd(f"execute at @s run fillbiome ~-4 ~-4 ~-4 ~14 ~8 ~14 {biome}")]
                + ritual(element) + check_totals(.05 * f, op, .03 * f, op, "1"))
    if element == "earth":
        steps = BARE + [attr("knockback_resistance", "k0")] + ritual(element)
        for tag, y, f in [("1", 40, 1.5), ("2", 120, -0.5)]:
            steps += on_platform(y) + check_totals(.05 * f, 1, .03 * f, 2, tag)
        return steps + [attr("knockback_resistance", "k1"), {"expect_value": "abs($k1 - $k0 - 1.0) < 0.001"}]
    steps = BARE + ritual(element)
    for tag, y, g in [("1", 260, 255 / 64 * 1.5 - 1), ("2", -30, -1.0)]:
        steps += on_platform(y) + check_totals(.05 * g, 1, .02 * g, 2, tag)
    return steps


def per_piece(element, boost):
    k = {"water": "health 0.05*f, damage 0.03*f, both operation 2 (f: ocean 2, so +%.3f health, +%.3f damage)" % (boost * .1, boost * .06),
         "fire": "health 0.05*f, damage 0.03*f, both operation 1 (f: nether 2, so +%.3f health, +%.3f damage)" % (boost * .1, boost * .06),
         "earth": "knockback resistance +0.25 op 0, health 0.05*f op 1, damage 0.03*f op 2 (y<=50 f 1.5: +%.4f/+%.4f; y>=100 f -0.5: %.4f/%.4f)" % (boost * .075, boost * .045, -boost * .025, -boost * .015),
         "wind": "health 0.05*g op 1, damage 0.02*g op 2, g=min(y,255)/64*1.5-1 (y 260: +%.4f/+%.4f; g=-1: %.4f/%.4f)" % (boost * .05 * 4.9765625, boost * .02 * 4.9765625, -boost * .05, -boost * .02)}
    return k[element]


NOTES = {
    "water": "f = -0.5 hell, 2 ocean or river, else 1.5 high humidity, else 0.5 (OmegaArmourWater; attributes :75-101). Drain 0.5 in water (OmegaParadigmWater.java:22-24). Worn chest: Water Breathing and Amphibian.",
    "fire": "f = 2 hell, -0.5 ocean, else 1.5 temperature >= 1.0, else 0.5 (OmegaArmourFire). The outline's 'modifiers (not read)' are these. Drain 0.5 while burning (OmegaParadigmFire.java:19-21). Fire Protection is never rolled.",
    "earth": "f(y) = 1.5 y<=50, -0.5 y>=100, else 0.5 (OmegaArmourEarth). The outline's 'modifiers (not read)' are these. Worn chest: Heavy Heart above y 100, Regeneration below 50.",
    "wind": "g = min(y,255)/64*1.5-1 (OmegaArmourWind.java:113-119), no lower clamp in the Java, which had no y below 0; the port counts y below 0 as 0 (g = -1), a safety cap under planning/classic-bug-policy.md rule 2 (uncapped classic mechanics). The outline's 'modifiers (not read)' are these. Drain 0.5 in the air (OmegaParadigmWind.java:18-20). Worn chest: no fall damage, Regeneration above y 128.",
}


def contract(element, piece):
    cid = f"{element}_omega_{piece}"
    out = OUTLINE[cid]
    boost, slot, word = PIECES[piece]
    title = f"{element.title()} Omega {word}"
    sprite = f"textures/items/Omega{word}_{element}.png"
    bound = "bound_" + piece
    other = "feet" if slot == "head" else "head"
    a = {}
    for text in out["attributes"]:
        for key, needle in [("cap", "enchantability"), ("drain", "drains"), ("set", "full set"),
                            ("dur", "durability"), ("sprite", "sprite"), ("boost", "")]:
            if needle in text:
                a[key] = text
                break
    scenarios = []

    def sc(name, key, level, steps, area=True):
        s = {"name": f"{title}: {name}", "level": level, "covers": [a[key][4:]], "steps": steps}
        if area:
            s["area"] = [14, 14]
        scenarios.append(s)

    sc("durability 1000", "dur", 2,
       [{"give": it(cid)}, {"hold": it(cid)},
        cmd(f"execute if items entity @s weapon.mainhand {it(cid)}[minecraft:max_damage=1000]", "Test passed")], False)
    if "sprite" in a:
        sc("sprite", "sprite", 2, [{"wait": 20}, {"photo": "empty"}, {"give": it(cid)}, {"hold": it(cid)}, {"wait": 20},
                                  {"expect_photo": {"name": "held", "diff_from": "empty", "min_changed": 300}}], False)

    sc("the ritual gives it with the set's attribute totals", "boost", 3,
       boost_steps(element) + [wears(slot, cid)])

    # 17000 of 18000 ticks still omega; past 18000 the reagent is gone and it is the bound piece again
    sc("18000 reagent lasts 18000 ticks at 1 a tick", "drain", 3,
       ritual(element) + [wears(slot, cid), cmd("tick sprint 17000"), {"wait": 17000}, wears(slot, cid),
                          cmd("tick sprint 1800"), {"wait": 1800}, wears(slot, bound)])

    sc("the worn set regenerates, and taking one piece off reverts it", "set", 4,
       ritual(element) + [wears(slot, cid), cmd("gamerule natural_health_regeneration false")]
       + (on_platform(70) if element == "earth" else [])
       + [cmd("gamemode survival"), {"wait": 40}, cmd("damage @s 8 minecraft:generic"), {"wait": 5},
          {"state": "health", "save": "hp0"}, {"wait": 1000}, {"state": "health", "save": "hp1"},
          {"expect_value": "$hp1 - $hp0 >= 4"}, {"expect_value": "$hp1 - $hp0 <= 7"},
          cmd(f"item replace entity @s armor.{other} with minecraft:air"), {"wait": 5},
          wears(slot, bound)])

    # glyphs replace 17 wall/roof cells of the h=4 chamber; stability -10 -20 +15*2 +1 (stone under) = 1
    cells = [(C + x, y, C + z) for y in range(1, 5) for x, z in [(1, 0), (-1, 0), (0, 1), (0, -1)]] + [(C, 5, C)]
    glyphs = [it("glyph_of_the_adept_enchanter"), it("glyph_of_arcane_potential")] + [it("stability_glyph")] * 15
    enchanted = "[minecraft:enchantments~[{levels:{min:1}}]]"
    sc("adept and arcane glyphs enchant the converted piece", "cap", 3,
       ritual(element, dict(zip(cells, glyphs)), h=4) + [wears(slot, cid), wears(slot, cid, enchanted)])
    scenarios.append({"name": f"{title}: a plain stone chamber converts unenchanted", "level": 3, "area": [14, 14],
                      "covers": [a["cap"][4:]],
                      "steps": ritual(element) + [wears(slot, cid), wears(slot, cid, enchanted, False)]})

    # contract-check matches covers without the level prefix
    assert set(a.values()) == set(out["attributes"]) and {v[4:] for v in a.values()} == {c for s in scenarios for c in s["covers"]}, cid
    d = {"id": cid, "name": title, "java": out["java"], "reg": out["reg"], "sprite": sprite,
         "max_stack": 1, "durability": 1000, "armor_slot": slot,
         "use": f"omega armour: worn, made only by the AW032Symmetry ritual from the bound {piece}; reverts when its reagent is gone",
         "notes": " ".join([
             f"Default boost {boost}, armour display 5. This piece: {per_piece(element, boost)}.",
             NOTES[element],
             "Biome or y is stored on the piece when worldTime % 50 == 0 while worn.",
             "getAttributeModifiers takes only the stack (no slot check), and whether vanilla 1.7.10 applies it from the hand is not in the sources, so there is no held scenario: the full set (boost 12.0) is measured after the ritual, and op 2 multiplies per piece.",
             "Drain 1.0 reagent a tick. Regeneration is +1 HP per 100 ticks for 10 reagent: OmegaParadigm.java:32 ignores the 50 the subclasses pass; regen bar at most 20, a hit starts a 400-tick cooldown.",
             "Reagent 0 with any omega piece worn reverts each to its contained bound piece, or to nothing (EventHooks.java:220-229); taking one off sets reagent 0. So never equip an omega piece directly.",
             "Ritual: crystal level 2, 15000000 LP, worldTime % 200 == 0, two full jars, chamber stability > 0; reagent 18000 while stability < 700 (integer division quirk). Runes: RitualEffectOmegaTest.java:134-195.",
             "Conversion caps enchantability at 70 and level at 30: the cap is not reached by any test layout (it needs a huge chamber); the scenarios test that glyphs enchant, at most those values.",
         ]),
         "scenarios": scenarios, "attributes": out["attributes"]}
    (HERE / f"{cid}.json").write_text(json.dumps(d, indent=2) + "\n", encoding="utf-8")


assert len(RUNES) == len(set(RUNES)) and not {(3, 0), (-3, 0)} & set(RUNES)
for e in ELEMENTS:
    for p in PIECES:
        contract(e, p)
print(len(RUNES), "runes; 16 files")

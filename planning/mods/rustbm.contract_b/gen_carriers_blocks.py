"""Explosive blocks and the S-mine. block(kind) builds one contract from a KINDS entry.

KINDS keys: id (block id without "rustbm:"), num (explosive number), name, tier, fuse (ticks),
radius (blocks, the kind's own), notes (the blast, plain English), blast (None, or {"steps": [...],
"area": [w, d]}: played after the lit block is gone, with the explosive placed at BOMB),
faces (optional, overrides the computed sheet cells), exceptions (optional: any top-level
field to overwrite, plus "extra": more scenario dicts).
"""
import json
from pathlib import Path

SHEET = "rustbm/textures/blocks.png"
BOMB = [3, 0, 3]


def cmd(text, at=None, expect=None):
    if at is None:
        return {"command": text}
    step = {"ctl": ["command", text], "at": at}
    if expect:
        step["expect"] = expect
    return step


def put(at, block):
    """setblock by command, so neighbours are told."""
    return cmd("setblock {x} {y} {z} " + block, at)


def wait(t):
    return {"wait": t}


def air(at):
    return {"expect_block": [*at, "minecraft:air"]}


def emptied(at, block):
    """The block set there before the blast is gone."""
    return {"expect_blocks": [*at, *at, block, "==0"]}


def lit(bid, at, expect="Test passed", dist=6):
    sel = f'@e[type=minecraft:tnt,nbt={{block_state:{{Name:"{bid}"}}}},distance=..{dist}]'
    return cmd(f"execute if entity {sel}", at, expect)


def no_drop():
    return {"expect_entity": ["minecraft:item", "==0"], "radius": 8}


def faces_of(num, tier):
    row = 16 + 16 * (tier + {1: -1, 2: 0, 3: 1, 4: 2}[tier])
    first = row + 3 * (num - {1: 0, 2: 7, 3: 13, 4: 20}[tier])
    return {"bottom": f"{SHEET}#{first}", "top": f"{SHEET}#{first + 1}", "side": f"{SHEET}#{first + 2}"}


def block(kind):
    name_id, fuse = kind["id"], kind["fuse"]
    mine = name_id == "s_mine"
    bid = f"rustbm:{name_id}"
    short = name_id.removesuffix("_explosives")
    exc = dict(kind.get("exceptions") or {})
    extra = exc.pop("extra", [])
    scenarios = []

    short_fuse = fuse < 40

    def primed(light, *checks):
        """light, then checks on the lit entity. A short fuse is read with the game frozen."""
        if not short_fuse:
            return [*light, wait(2), *checks]
        return [cmd("tick freeze"), *light, cmd("tick step 1"), wait(2), *checks, cmd("tick unfreeze"), wait(20)]

    def sc(title, level, covers, steps, area=None, **more):
        s = {"name": f"{name_id}: {title}", "for": [name_id], "level": level, "covers": covers, "steps": steps}
        if area:
            s["area"] = area
        s.update(more)
        scenarios.append(s)

    place = [{"setblock": [1, 0, 2, "minecraft:stone"]}, {"hold": bid},
             {"use": bid, "on": [1, 0, 2], "face": "up"}, wait(5)]
    height = 0.2 if mine else 1.0
    covers = ["placement and hitbox: full 1x1x1 cube, sprites from the kind's row (bottom, top, four sides), one texture per face"]
    if mine:
        covers.append("plate hitbox 0.2 m tall (the one difference from the explosive block)")
    else:
        covers.append(f"placed from {name_id} (BZhaDan ctor, base texture 16)")
    sc(f"placed from its item, a player stands {height} above the floor on it (1)", 1, covers,
       place + [{"expect_block": [1, 1, 2, bid]},
                {"tp": [4, 2, 1]}, wait(30), {"state": "position.1", "save": "floor"},
                {"setblock": [1, 0, 1, f"{bid}[facing=south]"]}, {"tp": [1, 3, 1]}, wait(30),
                {"state": "position.1", "save": "top"},
                {"expect_value": f"abs($top - $floor - {height}) < 0.05"},
                {"expect_block": [1, 0, 1, bid]}])
    sc("placed looking south it faces south (2)", 2,
       ["item use: IBZhaDan places it with the explosive id from the stack damage; a 6-way facing from the placer's look"],
       place + [{"expect_block": [1, 1, 2, bid + r".*facing[^a-z]+south"]}])

    data = {"data": {"entity": f'@e[type=minecraft:tnt,nbt={{block_state:{{Name:"{bid}"}}}},limit=1]', "path": "fuse"}, "save": "f"}
    early = fuse // 4 if fuse < 60 else 30
    rs = put([4, 0, 3], "minecraft:redstone_block")
    if short_fuse:
        first = primed([rs], air(BOMB), lit(bid, BOMB), data, {"expect_value": f"$f <= {fuse} && $f >= 0"},
                       no_drop()) + [lit(bid, BOMB, "Test failed", 32)]
    else:
        first = primed([rs], air(BOMB), lit(bid, BOMB), data, {"expect_value": f"$f <= {fuse} && $f > {fuse - 20}"},
                       no_drop()) + [wait(fuse - early), lit(bid, BOMB, dist=12), wait(early + 25),
                                     lit(bid, BOMB, "Test failed", 32)]
    sc(f"redstone, fire and flint and steel light it, {fuse} tick fuse, no drop (3)", 3,
       ["block function: priming (redstone, adjacent fire or lava, flint and steel, remote detonator, neighbour blast) spawns the lit entity with the kind's fuse and removes the block; no drops"],
       [cmd("tick rate 20"), {"setblock": [*BOMB, bid]}, *first,
        wait(100), {"remove": [4, 0, 3]},
        {"setblock": [*BOMB, bid]}, *primed([put([2, 0, 3], "minecraft:fire")], air(BOMB), lit(bid, BOMB)),
        wait(fuse + 130),
        {"setblock": [1, 0, 1, bid]},
        *primed([{"use": "minecraft:flint_and_steel", "on": [1, 0, 1]}], air([1, 0, 1]), lit(bid, [1, 0, 1]), no_drop()),
        wait(fuse + 130)],
       [16, 16])
    wrench = "inrustrialcraft_2:wrench"
    sc("flint and steel lights it, a wrench turns its facing (4)", 4,
       ["interaction: right click with flint and steel primes; a wrench cycles the facing 0 to 5"],
       [{"setblock": [1, 0, 1, f"{bid}[facing=down]"]},
        {"use": wrench, "on": [1, 0, 1]}, wait(2), {"expect_block": [1, 0, 1, bid + r".*facing[^a-z]+north"]},
        {"use": wrench, "on": [1, 0, 1]}, wait(2), {"expect_block": [1, 0, 1, bid + r".*facing[^a-z]+east"]},
        *primed([{"use": "minecraft:flint_and_steel", "on": [1, 0, 1]}], air([1, 0, 1]), lit(bid, [1, 0, 1])),
        wait(fuse + 130)],
       [16, 16], **{"with": ["inrustrialcraft_2"]})
    sc("kind and facing survive a relog and chunk reload (5)", 5,
       ["persistence: explosive id saved as tile entity explosiveID; facing kept as metadata"],
       [{"setblock": [*BOMB, f"{bid}[facing=east]"]}, wait(5), {"relog": True}, {"reload_chunk": True}, wait(10),
        {"expect_block": [*BOMB, bid + r".*facing[^a-z]+east"]},
        *primed([put([4, 0, 3], "minecraft:redstone_block")], lit(bid, BOMB)), wait(fuse + 130)],
       [16, 16])
    sc("holds no items, redstone on top or a side lights it (6)", 6,
       ["automation and sides: no inventory or energy; redstone input primes it on any face"],
       [{"setblock": [*BOMB, bid]}, cmd("execute unless data block {x} {y} {z} Items", BOMB, "Test passed"),
        *primed([put([3, 1, 3], "minecraft:redstone_block")], air(BOMB), lit(bid, BOMB)), wait(fuse + 130),
        {"remove": [3, 1, 3]}, {"setblock": [*BOMB, bid]},
        *primed([put([3, 0, 2], "minecraft:redstone_block")], air(BOMB), lit(bid, BOMB)), wait(fuse + 130)],
       [16, 16])
    spot = [1, 1, 2]
    sc("placing it in an explosive ban drops the item (1)", 1,
       ["all mods together: placement in a region with the explosive ban (or the kind's ban flag) drops the item instead"],
       [cmd("rustbm ban {x} {y} {z} {x} {y} {z} explosive", spot)] + place +
       [air(spot), {"expect_entity": ["minecraft:item", ">=1"], "radius": 8},
        cmd("rustbm unban {x} {y} {z} {x} {y} {z} explosive", spot)])
    if kind.get("blast"):
        b = kind["blast"]
        sc("its blast does what this kind does (3)", 3,
           [f"a lit explosive of kind {short} runs the blast (explosion slice)"],
           [cmd("tick rate 20")] + b["steps"], b.get("area"))

    out = {
        "id": name_id, "name": kind["name"],
        "java": f"BZhaDan with explosive id {kind['num']}" if mine else "BZhaDan + TZhaDan",
        "shape": [0, 0, 0, 16, 3.2, 16] if mine else "full",
        "facing": "all", "faces": kind.get("faces") or faces_of(kind["num"], kind["tier"]),
        "gui": None, "energy": None, "hardness": 0, "resistance": 0,
        "notes": f"Explosive {kind['num']}, tier {kind['tier']}, fuse {fuse} ticks, radius {kind['radius']}. "
                 "Placed facing is the way the player looks (down when placed from above and close, up from below). "
                 "Fire or lava beside it lights it and sets the lit entity burning; an explosion shortens the fuse "
                 "to between a half and three quarters. Mined, it drops itself; lit, it drops nothing. " + kind["notes"],
        "scenarios": scenarios + extra,
    }
    out.update(exc)
    return out


def bomb_then(bid, fuse, before, after, area):
    """Set up, light by redstone, wait out the fuse, check."""
    return {"area": area, "steps": before + [{"setblock": [*BOMB, f"rustbm:{bid}"]},
            put([2, 0, 3], "minecraft:redstone_block"), wait(fuse + 40)] + after}


def pig(x, nbt="{PersistenceRequired:1b}"):
    return [{"summon": "minecraft:pig", "at": [x, 0, 3], "nbt": nbt},
            cmd("effect give @e[type=minecraft:pig,distance=..2] minecraft:slowness infinite 255", [x, 0, 3]),
            wait(10)]


def pig_is(sel, expect="Test passed"):
    return cmd(f"execute if entity @e[type=minecraft:pig,{sel}]", BOMB, expect)


def kill_pigs():
    return cmd("kill @e[type=minecraft:pig,distance=..40]", BOMB)


def dirt(x):
    return {"setblock": [x, 0, 3, "minecraft:dirt"]}


def is_dirt(x):
    return {"expect_block": [x, 0, 3, "minecraft:dirt"]}


def kind(num, short, fuse, radius, notes, blast, **exc):
    return {"id": f"{short}_explosives", "num": num, "name": f"{short.capitalize()} explosive", "tier": 1,
            "fuse": fuse, "radius": radius, "notes": notes, "blast": blast, "exceptions": exc}


def cut_down(short, area=(16, 12)):
    """Fragment kinds: a pig three blocks off dies, the dirt beside the charge stays."""
    return bomb_then(f"{short}_explosives", 100, pig(6, "{NoAI:1b}") + [dirt(4)],
                     [wait(40), pig_is("distance=..8", "Test failed"), is_dirt(4)], list(area))


DISABLED = {
    "name": "condensed_explosives: switched off, lighting it spawns nothing (3)", "for": ["condensed_explosives"],
    "level": 3, "covers": ["a kind disabled in the config does not spawn when primed"],
    "steps": [cmd("rustbm disable condensed_explosives"), {"setblock": [*BOMB, "rustbm:condensed_explosives"]},
              put([4, 0, 3], "minecraft:redstone_block"), wait(5), air(BOMB),
              lit("rustbm:condensed_explosives", BOMB, "Test failed"), no_drop(),
              cmd("rustbm enable condensed_explosives")],
}

MINE_BLAST = {
    "name": "s_mine: lit, it blows the dirt beside it and its fragments kill a pig (3)", "for": ["s_mine"],
    "level": 3, "covers": [], "area": [16, 16],
    "steps": [cmd("tick rate 20"), *pig(6, "{NoAI:1b}"), dirt(4), {"setblock": [*BOMB, "rustbm:s_mine"]},
              put([2, 0, 3], "minecraft:redstone_block"), wait(200), air([4, 0, 3]),
              pig_is("distance=..8", "Test failed")],
}

KINDS = {k["id"]: k for k in [
    {"id": "s_mine", "num": 25, "name": "S-mine", "tier": 2, "fuse": 40, "radius": 20, "blast": None,
     "notes": "A flat plate 0.2 block tall, drawn in the world and in the inventory as its own 3D model "
              "(rustbm/textures/S-Mine.png), not the sheet cells. Stepping on it does nothing: only the same things "
              "that light the other explosives set it off. Blast: a small explosion (power 1.5), the charge jumps "
              "up, and after 40 ticks scatters exploding fragments for 20 ticks.",
     "exceptions": {"extra": [MINE_BLAST]}},
    kind(0, "condensed", 1, 2, "An ordinary small explosion (strength 2): breaks blocks and hurts what is close.",
         bomb_then("condensed_explosives", 1, [dirt(4), dirt(9)], [emptied([4, 0, 3], "minecraft:dirt"), is_dirt(9)], [14, 8]),
         extra=[DISABLED]),
    kind(1, "shrapnel", 100, 20, "Fires 30 x 30 arrow-like fragments all round; no block damage.", cut_down("shrapnel")),
    kind(2, "incendiary", 100, 14, "Sets fire on open ground (replacing snow) and removes ice within radius 14; breaks nothing else.",
         bomb_then("incendiary_explosives", 100, [{"setblock": [5, 0, 3, "minecraft:ice"]}, dirt(4)],
                   [{"expect_block": [5, 0, 3, "minecraft:(air|fire)"]}, is_dirt(4),
                    {"expect_blocks": [0, 0, 0, 10, 0, 8, "minecraft:fire", ">=5"]},
                    cmd("fill ~-14 ~ ~-14 ~14 ~2 ~14 minecraft:air replace minecraft:fire", BOMB)], [20, 20])),
    kind(3, "chemical", 100, 14, "Every living thing within 14 blocks: toxin 30 s, nausea, hunger and weakness 20 s. No block damage.",
         bomb_then("chemical_explosives", 100, pig(8) + [dirt(4)],
                   [pig_is(f'distance=..16,nbt={{active_effects:[{{id:"minecraft:{e}"}}]}}')
                    for e in ("nausea", "hunger", "weakness")] + [is_dirt(4), kill_pigs()], [16, 12])),
    kind(4, "anvil", 100, 20, "Fires 20 x 20 anvil fragments that hurt 5 on touch and vanish where they land; no block damage.",
         cut_down("anvil")),
    kind(5, "repulsive", 120, 16, "Small explosion (strength 2), and every entity within 20 blocks is thrown outward, "
         "speed 3 x (1 - distance/20).",
         bomb_then("repulsive_explosives", 120, pig(6) + [dirt(4)],
                   [air([4, 0, 3]), pig_is("distance=..5.5", "Test failed"), kill_pigs()], [24, 12])),
    kind(6, "attractive", 120, 16, "Small explosion (strength 2), and every entity within 20 blocks is pulled inward, "
         "speed 4 x distance/20.",
         bomb_then("attractive_explosives", 120, pig(9) + [dirt(4)],
                   [air([4, 0, 3]), pig_is("distance=..4.5"), kill_pigs()], [16, 12])),
]}

if __name__ == "__main__":
    here = Path(__file__).parent
    for key, entry in KINDS.items():
        (here / f"{key}.json").write_text(json.dumps(block(entry), indent=2) + "\n", encoding="utf-8")

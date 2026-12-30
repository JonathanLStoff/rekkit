"""The lit explosive entity and a running blast."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def cmd(text, at=None, expect=None):
    if at is None:
        return {"command": text}
    return {"ctl": ["command", text], "at": at, **({"expect": expect} if expect else {})}


def put(x, y, z, block):
    return {"ctl": ["command", "setblock {x} {y} {z} " + block], "at": [x, y, z]}


def wait(t):
    return {"wait": t}


def light(kind, x, y, z):
    return [cmd("tick rate 20"), {"setblock": [x, y, z, "rustbm:%s_explosives" % kind]}, put(x, y, z - 1, "minecraft:redstone_block"), wait(2),
            {"remove": [x, y, z - 1]}]


def lit(kind, at, n="Test passed", dist=6):
    return cmd('execute if entity @e[type=minecraft:tnt,nbt={block_state:{Name:"rustbm:%s_explosives"}},distance=..%s]' % (kind, dist), at, n)


def block(x, y, z, b):
    return {"expect_block": [x, y, z, b]}


def contract(eid, name, java, size, tracking, notes, rows):
    scenarios = []
    for title, level, covers, steps, *area in rows:
        s = {"name": "%s: %s" % (eid, title), "for": [eid], "level": level, "covers": [covers], "steps": steps}
        if area:
            s["area"] = area[0]
        scenarios.append(s)
    return {"id": eid, "name": name, "java": java, "kind": "entity", "size": size, "tracking": tracking,
            "notes": notes, "scenarios": scenarios}


P = [3, 1, 3]
R = "repulsive"  # 120 tick fuse and breaks nothing
gone = lit(R, P, "Test failed", 12)

explosive = contract(
    "explosive", "Lit explosive", "EZhaDan", [0.98, 0.98], {"range": 50, "update": 5},
    "Spawns with an upward speed of 0.2 and 0.02 sideways in a random direction; gravity 0.045 a tick. Fuse is the kind's own (default 100 ticks); "
    "set off by another blast it is half that plus up to a quarter at random. Smoke and a fuse sound. Saves fuse, kind and metadata, not its facing. "
    "In a banned region it drops as its block item.",
    [("it falls from where it was lit", 1, "placement and hitbox: entity 0.98 x 0.98, falls with gravity, drifts sideways on spawn",
      light(R, 3, 5, 3) + [wait(30), lit(R, P, dist=2), wait(120)]),
     ("it burns its kind's fuse", 3, "block function: fuse counts down from the kind's fuse (base 100), then createBaoZha; fuse on a blast-set-off block is onBeiZha (50 to 74)",
      light(R, *P) + [wait(105), lit(R, P), wait(30), gone]),
     ("set off by a blast it burns about half its fuse", 3, "block function: fuse counts down from the kind's fuse (base 100), then createBaoZha; fuse on a blast-set-off block is onBeiZha (50 to 74)",
      [{"setblock": [4, 1, 3, "rustbm:%s_explosives" % R]}] + light("condensed", *P) + [wait(20), lit(R, P), wait(30), lit(R, P), wait(60), gone], [8, 8]),
     ("kind and fuse survive a chunk reload", 5, "persistence: fuse (byte), kind, metadata and orientation saved and synced",
      light(R, *P) + [wait(40), {"reload_chunk": True}, lit(R, P), wait(100), gone]),
     ("a banned region drops it as its item", 2, "all mods together: a banned region drops the lit explosive as an item",
      light(R, *P) + [wait(20), lit(R, P), cmd("rustbm ban {x} {y} {z} {x} {y} {z} explosive", P), wait(10), gone,
                      {"expect_entity": ["minecraft:item", ">=1"], "radius": 8},
                      cmd("rustbm unban {x} {y} {z} {x} {y} {z} explosive", P), cmd("kill @e[type=minecraft:item]")]),
     ("a lit block is an entity, not a block", 1, "lit explosive block entity, tracking 50 update 5",
      light(R, *P) + [lit(R, P), block(*P, "minecraft:air"), wait(140)]),
     ("it counts down and explodes", 3, "counts down its fuse and explodes",
      light("incendiary", *P) + [wait(80), lit("incendiary", P), wait(40), lit("incendiary", P, "Test failed", 12),
                                 {"expect_blocks": [-2, 1, -2, 11, 3, 11, "minecraft:fire", ">=1"]}, cmd("gamerule fire_tick false")], [14, 14])])

T = [8, 1, 3]


def dirt(n):
    return {"expect_blocks": [*T, *T, "minecraft:dirt", n]}


# thermobaric: lit 120 ticks, then about 40 ticks of running blast that removes blocks only when it ends
start = [{"setblock": [*T, "minecraft:dirt"]}] + light("thermobaric", *P) + [wait(130), dirt("==1")]
done = [wait(80), dirt("==0")]
BIG = [24, 24]

blast = contract(
    "blast", "Blast", "EZhaPin", [0.0, 0.0], {"range": 100, "update": 5},
    "An invisible-bodied worker for kinds that act over time (sonic every 4 ticks, thermobaric every tick). Runs a preparation step, one step per interval "
    "until the kind says done, then a finishing step. Saves kind, metadata, step count and ticks, but not its ray or block lists. A banned region removes it at once. "
    "Drawn as the kind's model, red matter as a black sphere with beams.",
    [("a long blast is still working after it starts and ends later", 3,
      "block function: runs the kind's doBaoZha every tick (interval -1 from the base), ends when doBaoZha returns false or endExplosion is set",
      start + done, BIG),
     ("blocks are worked out over ticks and removed at the end", 3, "runs the block-by-block blast (explosion slice)", start + done, BIG),
     ("it goes on after a chunk reload", 5, "persistence: kind, metadata, call counter and ticks saved",
      start + [{"reload_chunk": True}] + done, BIG),
     ("its block list is not lost by a reload", 5, "ray list, lifted blocks and block queue are not saved (quirk to fix)",
      start + [{"reload_chunk": True}] + done, BIG),
     ("a banned region ends it", 3, "all mods together: a banned region ends it at once",
      start + [cmd("rustbm ban {x} {y} {z} {x} {y} {z} explosive", P), wait(80), dirt("==1"),
               cmd("rustbm unban {x} {y} {z} {x} {y} {z} explosive", P)], BIG)])

for d in (explosive, blast):
    with open(os.path.join(HERE, d["id"] + ".json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(d, f, indent=2)
        f.write("\n")

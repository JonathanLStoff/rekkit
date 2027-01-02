"""Explosive blocks, ids 7 to 14. Facts from the Java; the common block scenarios come from gen_carriers_blocks."""
import json
from pathlib import Path

from gen_carriers_blocks import BOMB, block, bomb_then, cmd, dirt, emptied, is_dirt, kill_pigs, lit, pig, pig_is, put, wait

# blasts that wreck the plot: only the blast scenario (and nothing after it) may let them go off
WRECKERS = {"sonic_explosives", "rejuvenation_explosives", "thermobaric_explosives", "nuclear_explosives"}


def at(x, block_id, y=0, z=3):
    return {"setblock": [x, y, z, block_id]}


def gone(x, y=0, block_id="minecraft:dirt"):
    return emptied([x, y, 3], block_id)



def bomb(short, fuse, before, after, area, extra_wait=0):
    b = bomb_then(f"{short}_explosives", fuse, before, after, area)
    if extra_wait:
        b["steps"].insert(len(b["steps"]) - len(after), wait(extra_wait))
    return b


wall = [cmd("fill ~ ~ ~-4 ~ ~2 ~4 minecraft:dirt", [6, 0, 3])]
fragmentation = bomb("fragmentation", 100, pig(6, "{NoAI:1b}") + wall,
                     [pig_is("distance=..8", "Test failed"),
                      {"expect_blocks": [6, 0, -1, 6, 2, 7, "minecraft:dirt", "<27"]}], [20, 16], 80)

cow = [{"summon": "minecraft:cow", "at": [8, 0, 3], "nbt": "{PersistenceRequired:1b,NoAI:1b}"}]
contagious = bomb("contagious", 100, pig(6) + cow + [dirt(4)],
                  [cmd(f'execute if entity @e[type=minecraft:cow,distance=..16,nbt={{active_effects:[{{id:"minecraft:{e}"}}]}}]', BOMB, "Test passed")
                   for e in ("blindness", "hunger", "weakness")]
                  + [cmd("execute if entity @e[type=minecraft:zombified_piglin,distance=..16]", BOMB, "Test passed"),
                     pig_is("distance=..16", "Test failed"), is_dirt(4),
                     cmd("kill @e[type=!minecraft:player,distance=..24]", BOMB)], [20, 16])

sonic = bomb("sonic", 100, [dirt(6), dirt(7), at(5, "minecraft:obsidian")],
             [gone(6), gone(7), {"expect_block": [5, 0, 3, "minecraft:obsidian"]}], [24, 24], 40)

breaching = {"area": [20, 12], "steps": [
    dirt(9), dirt(-2), at(3, "rustbm:breaching_explosives[facing=east]"),
    put([2, 0, 3], "minecraft:redstone_block"), wait(60), gone(9), is_dirt(-2)]}

rejuvenation = bomb("rejuvenation", 100, [at(3, "minecraft:obsidian", 2)], [gone(3, 2, "minecraft:obsidian")], [24, 24], 40)

thermobaric = bomb("thermobaric", 120, pig(15) + [at(12, "minecraft:stone")],
                   [pig_is("distance=..20", "Test failed"), gone(12, 0, "minecraft:stone")], [48, 48], 100)

nuclear = bomb("nuclear", 200, [at(20, "minecraft:stone")], [gone(20, 0, "minecraft:stone")], [80, 80], 200)

# a second lit charge (repulsive, fuse 120) is removed by the pulse before it can go off
emp = {"area": [16, 16], "steps": [
    at(3, "rustbm:emp_explosives"), dirt(9), put([2, 0, 3], "minecraft:redstone_block"), wait(40),
    at(8, "rustbm:repulsive_explosives"), put([8, 0, 2], "minecraft:redstone_block"), wait(2),
    lit("rustbm:repulsive_explosives", BOMB, dist=12),
    wait(80), lit("rustbm:repulsive_explosives", BOMB, "Test failed", 32), wait(120), is_dirt(9)]}


def k(num, short, tier, fuse, radius, notes, blast):
    return {"id": f"{short}_explosives", "num": num, "name": "EMP explosive" if short == "emp" else f"{short.capitalize()} explosive",
            "tier": tier, "fuse": fuse, "radius": radius, "notes": notes, "blast": blast}


KINDS = [
    k(7, "fragmentation", 2, 100, 20, "Fires 15 x 15 fragments all round (flint arrows, 11 damage per unit of speed); "
      "each one explodes (strength 1.5) where it hits something in its first 40 ticks, so it does break blocks.", fragmentation),
    k(8, "contagious", 2, 100, 20, "Every living thing within 20 blocks: contagious toxin 45 s, blindness 15 s, hunger and "
      "weakness 20 s; pigs turn into zombified piglins and villagers into zombies. No block damage.", contagious),
    k(9, "sonic", 2, 100, 8, "A shell of destruction grows one block every 4 ticks out to 8 blocks (ray power 40), removing "
      "blocks except bedrock and obsidian, throwing some as flying blocks, lighting explosive blocks, flinging entities up "
      "and outward and setting off missiles.", sonic),
    k(10, "breaching", 2, 10, 6, "Digs forward in the direction the charge faces: 8 small blasts (strength 2), one block "
      "apart, hurting entities within 4 blocks; stops only at a block tougher than obsidian or a force field. Dug blocks "
      "drop as items.", breaching),
    k(11, "rejuvenation", 2, 100, 16, "Regenerates the whole 16 x 16 chunk it stands in from the world generator: built "
      "blocks vanish, natural terrain returns. No damage to entities.", rejuvenation),
    k(12, "thermobaric", 2, 120, 20, "Kills or hurts everything within 40 blocks at once (power 150000), then casts rays of "
      "power 150 out to 20 blocks, 800 a tick; after about 40 ticks every block reached is removed (bedrock stops a ray, "
      "obsidian only weakens it) and entities are hurt again.", thermobaric),
    k(13, "nuclear", 3, 200, 35, "Alarm sounds every 25 ticks of the fuse. Entities within 70 blocks hurt (power 200000), "
      "rays of power 200 out to 35 blocks, 500 a tick; after about 50 ticks every block reached is removed, then the land "
      "within 50 blocks is decayed (some grass and dirt becomes radioactive) and pigs and villagers within 55 mutate.", nuclear),
    k(14, "emp", 3, 100, 50, "Within 50 blocks: drains electric items in players' inventories and the stored energy of "
      "machines (disabling some for 400 ticks), drops flying missiles as items, removes lit explosives and weakens force "
      "fields. Breaks no blocks and hurts nothing.", emp),
]


def build(entry):
    out = block(entry)
    if entry["id"] not in WRECKERS:
        return out
    kill = cmd("kill @e[type=minecraft:tnt,distance=..24]", BOMB)
    for s in out["scenarios"]:
        if "its blast" in s["name"]:
            continue
        steps, i = s["steps"], 0
        early = min(entry["fuse"] // 4, 30) if entry["fuse"] < 60 else 30
        while i < len(steps):
            if steps[i] == wait(entry["fuse"] + 130):
                steps[i] = kill
            elif steps[i] == wait(early + 25):  # replaces the "gone after the fuse" pair; the blast scenario covers it
                steps[i:i + 2] = [kill]
            i += 1
    return out


if __name__ == "__main__":
    here = Path(__file__).parent
    for entry in KINDS:
        (here / f"{entry['id']}.json").write_text(json.dumps(build(entry), indent=2) + "\n", encoding="utf-8")

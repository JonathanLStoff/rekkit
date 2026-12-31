"""The seven tier 3 and 4 explosives (ids 15 to 21)."""
import json
from pathlib import Path

from gen_carriers_blocks import BOMB, air, block, cmd, emptied, lit, put, wait

KILL = cmd("kill @e[type=minecraft:tnt,distance=..40]", BOMB)


def platform(y, z=3, half=2):
    return [cmd(f"execute positioned {{x}} {{y}} {{z}} run fill ~{-half} ~ ~{-half} ~{half} ~ ~{half} minecraft:obsidian",
                [3, y, z])]


def is_(at, b):
    return {"expect_block": [*at, b]}


def fire_up(bid, fuse, at):
    """Place, light by redstone, check it is still lit late in the fuse and gone after it."""
    x, y, z = at
    return [{"setblock": [x, y, z, f"rustbm:{bid}"]}, put([x - 1, y, z], "minecraft:redstone_block"),
            wait(fuse - 30), lit(f"rustbm:{bid}", at, dist=12), wait(45), lit(f"rustbm:{bid}", at, "Test failed", 32)]


def exothermic():
    y = 60
    return {"area": [10, 12], "steps": [cmd("time set day"), cmd("weather clear")] + platform(y) +
            [{"setblock": [3, y, 7, "minecraft:stone"]}] + fire_up("exothermic_explosives", 100, [3, y, 3]) +
            [wait(200), air([3, y, 7]), wait(150)]}


def endothermic():
    y = 60
    return {"area": [10, 12], "steps": [cmd("time set midnight")] + platform(y, 3, 5) +
            [{"setblock": [3, y + 1, 7, "minecraft:stone"]},
             {"summon": "minecraft:pig", "at": [5, y + 1, 3], "nbt": "{PersistenceRequired:1b}"},
             cmd("effect give @e[type=minecraft:pig,distance=..3] minecraft:resistance infinite 255", [5, y + 1, 3]),
             wait(10)] + fire_up("endothermic_explosives", 100, [3, y + 1, 3]) +
            [wait(200), air([3, y + 1, 7]),
             cmd('execute if entity @e[type=minecraft:pig,distance=..16,nbt={active_effects:[{id:"minecraft:slowness",amplifier:4b}]}]',
                 [3, y + 1, 3], "Test passed"),
             wait(150), cmd("kill @e[type=minecraft:pig,distance=..80]", [3, y, 3]), cmd("time set day")]}


def anti_gravitational():
    at = [3, 0, 18]
    return {"area": [10, 22], "steps": [{"setblock": [5, 0, 18, "minecraft:dirt"]},
            {"summon": "minecraft:pig", "at": [7, 0, 12], "nbt": "{PersistenceRequired:1b}"}, wait(10)] +
            fire_up("anti_gravitational_explosives", 100, at) +
            [wait(60), air([5, 0, 18]),
             cmd("execute if entity @e[type=minecraft:pig,distance=20..150]", at, "Test passed"),
             wait(2420), cmd("kill @e[type=minecraft:pig,distance=..200]", at)]}


def ender():
    at = [3, 0, 24]
    return {"area": [10, 28], "steps": [{"summon": "minecraft:pig", "at": [3, 0, 12], "nbt": "{PersistenceRequired:1b}"},
            cmd("execute if entity @e[type=minecraft:pig,distance=..3]", [3, 0, 12], "Test passed")] +
            fire_up("ender_explosives", 100, at) +
            [wait(180), cmd("execute if entity @e[type=minecraft:pig,distance=..40]", at, "Test failed"),
             cmd("execute if entity @e[type=minecraft:enderman,distance=..64]", at, "Test passed"),
             cmd("kill @e[type=minecraft:enderman,distance=..160]", at)]}


def hypersonic():
    y = 40
    return {"area": [10, 24], "steps": platform(y) +
            [{"setblock": [3, y, 21, "minecraft:obsidian"]}, {"setblock": [5, y, 21, "minecraft:dirt"]}] +
            fire_up("hypersonic_explosives", 100, [3, y, 3]) +
            [wait(100), air([3, y, 21]), is_([5, y, 21], "minecraft:dirt")]}


def antimatter():
    y = 60
    return {"area": [10, 26], "steps": platform(y) +
            [{"setblock": [3, y, 23, "minecraft:obsidian"]}, {"setblock": [5, y, 3, "minecraft:bedrock"]},
             {"setblock": [3, 10, 3, "minecraft:dirt"]}] + fire_up("antimatter_explosives", 300, [3, y, 3]) +
            [wait(60), air([3, y, 23]), is_([5, y, 3], "minecraft:bedrock"), is_([3, 10, 3], "minecraft:dirt"),
             {"remove": [5, y, 3]}]}


def red_matter():
    """Endless by itself: nothing that can fail runs before the ban stops it, and every check comes after the unban."""
    y = 60
    region = "-30000000 -64 -30000000 30000000 319 30000000 explosive"
    return {"area": [10, 18], "steps": platform(y) +
            [{"setblock": [3, y, 13, "minecraft:obsidian"]}, {"setblock": [5, y, 3, "minecraft:bedrock"]},
             {"setblock": [3, y, 3, "rustbm:red_matter_explosives"]}, put([2, y, 3], "minecraft:redstone_block"),
             wait(215), cmd("rustbm ban " + region), wait(20),
             {"setblock": [3, y, 8, "minecraft:obsidian"]}, cmd("rustbm unban " + region), wait(60),
             emptied([3, y, 13], "minecraft:obsidian"), is_([5, y, 3], "minecraft:bedrock"), is_([3, y, 8], "minecraft:obsidian"),
             {"remove": [3, y, 8]}, {"remove": [5, y, 3]}]}


SHELL = ("Only with open sky above{when}: the blocks in a shell 2 to 5 blocks out (not bedrock or obsidian) are torn "
         "loose two times in three and thrown upward, once every 5 ticks for 36 passes. ")
KINDS = [
    (15, "exothermic", "Exothermic", 3, 100, 5, exothermic,
     "A burning explosion of strength 4. " + SHELL.format(when=", in daytime and without rain") +
     "Then a conflagration of radius 50 spreads over about 100 ticks: fire on solid ground (rarely lava), water, ice and "
     "snow removed, stone-like ground under the fire sometimes turned to netherrack. At night or under cover only the "
     "first explosion happens."),
    (16, "endothermic", "Endothermic", 3, 100, 5, endothermic,
     "A burning explosion of strength 4. " + SHELL.format(when=" at night") +
     "Then living things within 5 blocks get frostbite 60 s (level II), nausea 10 s (level III) and slowness 45 s "
     "(level V), and a freeze of radius 40 turns fire and lava to ice and lays snow over ground. By day or under cover "
     "only the first explosion happens."),
    (17, "anti_gravitational", "Anti Gravitational", 3, 100, 15, anti_gravitational,
     "No explosion. For the first ticks up to 20 blocks a tick are torn out of an expanding sphere of radius 15, some "
     "floating upward. For 2400 ticks every entity within 15 blocks sideways, up to 100 blocks high, is pushed upward."),
    (18, "ender", "Ender", 3, 100, 20, ender,
     "A burning explosion of strength 5, then for 160 ticks everything within 20 blocks is pulled in; what comes within "
     "4 blocks is sent to the End (from the End, to the Overworld), players included. Ends by spawning 20 endermen."),
    (19, "hypersonic", "Hypersonic", 3, 100, 12, hypersonic,
     "At once, every block with blast resistance above 70 (such as obsidian; not bedrock or fluids) within a cube "
     "reaching 24 blocks is removed, and so is one further block material. Then a sphere growing to radius 12, one "
     "block every 4 ticks, destroys what its rays of strength 70 reach, lights explosive blocks, and flings entities up "
     "and outward."),
    (20, "antimatter", "Antimatter", 4, 300, 40, antimatter,
     "An alarm sounds every 25 ticks of the fuse. Kills every entity within 160 blocks (not creative players), removes "
     "every block within 40 blocks at once (the outermost block only three times in ten), then kills again. Bedrock "
     "stays unless the 'Destroy Bedrock' option (default off) is on. It also removes a running red matter."),
    (21, "red_matter", "Red Matter", 4, 100, 35, red_matter,
     "A burning explosion of strength 5, then every tick the nearest 6 breakable blocks within 35 are eaten (fluids "
     "removed for free, one in five thrown as a flying block), and everything but creative players is pulled in; "
     "non-living things within 4 blocks vanish, with a strength 3 explosion there every 5 ticks. It never ends by "
     "itself: only an antimatter blast (or a region ban) removes it. There is no lifetime option."),
]


def build(num, short, title, tier, fuse, radius, blast, notes):
    c = block({"id": f"{short}_explosives", "num": num, "name": f"{title} explosive", "tier": tier, "fuse": fuse,
               "radius": radius, "notes": notes, "blast": blast()})
    c["java"] = "BZhaDan + TZhaDan"
    # these blasts would wreck the shared floor: the general scenarios remove the lit entity instead
    for s in c["scenarios"]:
        if "its blast" in s["name"]:
            continue
        steps = s["steps"]
        if "fuse, no drop" in s["name"]:
            start = steps.index(no_drop_step) + 1
            del steps[start:start + 4]
            steps.insert(start, KILL)
            s["name"] = s["name"].replace(f", {fuse} tick fuse", "")
        s["steps"] = [KILL if t.get("wait", 0) >= fuse else t for t in steps]
    return c


no_drop_step = {"expect_entity": ["minecraft:item", "==0"], "radius": 8}

if __name__ == "__main__":
    here = Path(__file__).parent
    for k in KINDS:
        c = build(*k)
        (here / f"{c['id']}.json").write_text(json.dumps(c, indent=2) + "\n", encoding="utf-8")

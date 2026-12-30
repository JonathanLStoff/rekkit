"""AW ritual effects, writer b, part a: water, lava, green grove, magnetism, crusher, shepherd."""
import gen_ritual_fx_one as g


def p(at, x=0, y=0, z=0):
    return [at[0] + x, at[1] + y, at[2] + z]


def put(at, block):
    return {"setblock": at + [block]}


def block(at, regex):
    return {"expect_block": at + [regex]}


def mob(kind, at, nbt="{NoAI:1b,PersistenceRequired:1b}"):
    return {"summon": "minecraft:" + kind, "at": at, "nbt": nbt}


def has_effect(kind, effect, yes):
    """Leaves a marker entity if the mob has the potion, then counts it."""
    return [{"command": "kill @e[type=minecraft:marker]"},
            {"command": 'execute as @e[type=minecraft:%s,limit=1,sort=nearest] at @s if data entity @s '
                        'active_effects[{id:"blood_magic:%s"}] run summon minecraft:marker' % (kind, effect)},
            {"expect_entity": ["minecraft:marker", "==1" if yes else "==0"], "radius": 16}]


def run(rid, at, extra, stand=None, reagents=None, pre=()):
    """pre, then build and activate with `extra` LP left after the activation."""
    f = g.FEATURES[rid]
    return list(pre) + g.activate(rid, at, f["activation_lp"] + extra,
                                  stand or [at[0], at[1] + 1, at[2] - 2], reagents)


def clear(at):
    """Stops the ritual, then takes away the fluid it placed."""
    return [{"remove": at}, {"remove": p(at, y=1)}]


def lp_is(name, expr):
    return [g.lp(name), {"expect_value": expr}]


RITUALS = {}

# ---- water
R = "ritual_water"
A = g.spot(R, 0, 5)
RITUALS[R] = {
    "java": "RitualEffectWater.java:34-131",
    "notes": "Water source on air at y+1 for refresh 25 (:97-105). Non-air above: only an IFluidHandler is filled "
             "(1000 mB, sanctus 5, 25 LP), and without sanctus it returns before crystallos (:82-96, quirk). aquasalus 5 per "
             "block: dirt/grass/dry farmland in +-4 x +-3 x +-4 becomes farmland moisture max (:44-57, SpellHelper.java:618-626). "
             "offensa 20: living within 10, not owner, without Drowning gets it for 100 ticks (:59-79); reductus 2 spares "
             "players. crystallos 10: water within +-2 to ice, including the water just placed (:108-129, SpellHelper.java:196-204); "
             "also drained 1 in 100 per solid-topped cell with no effect (:119, quirk). Potion id assumed blood_magic:drowning.",
    "effect": [
        g.effect(R, "places one water source above for 25 LP",
                 run(R, A, 100) + [{"wait": 40}, block(p(A, y=1), r"water\[level=0\]")]
                 + lp_is("end", "$end == 75") + clear(A), reach=5),
        g.effect(R, "aquasalus hydrates dirt within 4, not at 5",
                 run(R, A, 100, reagents={"aquasalus": 8000},
                     pre=[put(p(A, x=3), "minecraft:dirt"), put(p(A, x=5), "minecraft:dirt")])
                 + [{"wait": 5}, block(p(A, x=3), r"farmland\[moisture=7\]"), block(p(A, x=5), "minecraft:dirt")]
                 + clear(A), reach=5),
        g.effect(R, "offensa gives a mob Drowning",
                 run(R, A, 100, reagents={"offensa": 1000}, pre=[mob("pig", p(A, x=3))])
                 + [{"wait": 5}] + has_effect("pig", "drowning", True) + clear(A), reach=5),
        g.effect(R, "crystallos freezes water within 2, the placed source too",
                 run(R, A, 100, reagents={"crystallos": 1000}, pre=[put(p(A, x=2), "minecraft:water")])
                 + [{"wait": 5}, block(p(A, x=2), "minecraft:ice"), block(p(A, y=1), "minecraft:ice"),
                    {"expect_blocks": p(A) + p(A, x=2, y=1) + ["minecraft:ice", "==2"]}]
                 + clear(A), reach=5),
    ],
    "untested": {"sanctus fills a fluid tile above": "no vanilla block is a 1.7.10 IFluidHandler",
                 "reductus spares other players": "needs a second player"},
}

# ---- lava
R = "ritual_lava"
A = g.spot(R, 0, 4)
RITUALS[R] = {
    "java": "RitualEffectLava.java:32-88",
    "notes": "offensa 50 and 1000 LP available: each living within 5, not owner, without Fire Fuse gets it 100 ticks for "
             "50 offensa + 1000 LP (:39-60); reductus 5 spares players except on world time %100, which only drains reductus "
             "(:51-56). Then lava on air at y+1 for refresh 500; non-air: IFluidHandler filled with sanctus 20 (:62-87). "
             "Potion id assumed blood_magic:fire_fuse.",
    "effect": [
        g.effect(R, "places lava above for 500 LP and leaves mobs alone without offensa",
                 run(R, A, 1500, pre=[mob("pig", p(A, x=3))])
                 + [{"wait": 10}, block(p(A, y=1), r"lava\[level=0\]")] + has_effect("pig", "fire_fuse", False)
                 + lp_is("end", "$end == 1000") + clear(A), reach=4),
        g.effect(R, "offensa lights a mob's Fire Fuse for 1000 LP",
                 run(R, A, 2000, reagents={"offensa": 1000}, pre=[mob("pig", p(A, x=3))])
                 + [{"wait": 10}] + has_effect("pig", "fire_fuse", True) + lp_is("end", "$end == 500")
                 + clear(A), reach=4),
    ],
    "untested": {"sanctus fills a fluid tile above": "no vanilla block is a 1.7.10 IFluidHandler",
                 "reductus spares other players": "needs a second player"},
}

# ---- green grove
R = "ritual_green_grove"
A = g.spot(R, 0, 4)
FIELD = [put(p(A, x, 1, z), "minecraft:farmland[moisture=7]") for x in (-1, 0, 1) for z in (-1, 0, 1)] + \
        [put(p(A, x, 2, z), "minecraft:wheat") for x in (-1, 0, 1) for z in (-1, 0, 1)]
FIELD = [{"command": "gamerule random_tick_speed 0"}] + FIELD
ONE = [{"command": "gamerule random_tick_speed 0"}, put(p(A, x=3, y=1), "minecraft:farmland[moisture=7]"),
       put(p(A, x=3, y=2), "minecraft:wheat")]
YOUNG = p(A, -1, 2, -1) + p(A, 1, 2, 1) + ["minecraft:wheat[age=0]"]
RITUALS[R] = {
    "java": "RitualEffectGrowth.java:24-84,105-111",
    "notes": "Needs essence >= 9 x 20 (:31). Acts when world time % speed == 0: 30, terrae 20, orbisTerrae 15, both 10 "
             "(:105-111). aquasalus 10: hydrates y+1 in range 1, 4 with virtus (:42-52). Every IPlantable/IGrowable at y+2 in "
             "range 1 (4 with virtus) gets one updateTick, 20 LP each; reagents drained once per cycle (:54-82).",
    "effect": [
        g.effect(R, "charges 20 LP per plant and stops below 180",
                 run(R, A, 360, pre=FIELD) + [{"wait": 200}] + lp_is("end", "$end == 0"), reach=4),
        g.effect(R, "ticks the wheat above so it grows",
                 run(R, A, 30000, pre=FIELD) + [{"wait": 1200}, {"expect_blocks": YOUNG[:6] + [YOUNG[6], "<=4"]}],
                 reach=4),
        g.effect(R, "does not reach a plant 3 out without virtus",
                 run(R, A, 200, pre=ONE) + [{"wait": 100}] + lp_is("end", "$end == 200"), reach=4),
        g.effect(R, "virtus reaches a plant 3 out",
                 run(R, A, 200, reagents={"virtus": 1000}, pre=ONE) + [{"wait": 100}] + lp_is("end", "$end == 180"),
                 reach=4),
        g.effect(R, "aquasalus hydrates dirt one level up",
                 run(R, A, 200, reagents={"aquasalus": 1000}, pre=[put(p(A, x=1, y=1), "minecraft:dirt")])
                 + [{"wait": 35}, block(p(A, x=1, y=1), "farmland"),
                    {"expect_blocks": p(A, x=1, y=1) * 2 + ["minecraft:farmland", "==1"]}], reach=4),
    ],
}

# ---- magnetism
R = "ritual_magnetism"
A = g.spot(R, 1, 5)
S = [A[0], 0, A[2] - 3]
NEAR = g.spot(R, 1, 3)
NS = [NEAR[0], 0, NEAR[2] - 3]
SLOT = p(NEAR, -1, 1, -1)
RITUALS[R] = {
    "java": "RitualEffectMagnetic.java:31-48,64-152,191-197",
    "at": NEAR, "stand": NS,
    "notes": "Every 40 ticks (potentia 10) (:72). First air of the 3x3 at y+1..y+3 (:84-97) swaps with the next ore, 50 LP "
             "(:118-136). Radius 3, terrae 7, orbisTerrae 12, both 31 (:191-197). Quirk: a new cursor starts at i=0,k=0, "
             "y-1 (:101-108), so offsets with negative x in the first layer are never scanned. Cursor steps one layer down "
             "when a layer is done (:146-147). Player stands on the floor 3 north (layout stones at z-2).",
    "effect": [
        g.effect(R, "pulls the ore below into the first free cell for 50 LP",
                 run(R, NEAR, 1000, NS, pre=[put(p(NEAR, 1, -1, 1), "minecraft:iron_ore")])
                 + [{"wait": 90}, block(SLOT, "iron_ore"), block(p(NEAR, 1, -1, 1), "minecraft:air")]
                 + lp_is("end", "$end == 950"), reach=3),
        g.effect(R, "skips ore at negative x in the first layer",
                 run(R, NEAR, 1000, NS, pre=[put(p(NEAR, -1, -1, 0), "minecraft:iron_ore")])
                 + [{"wait": 90}, block(p(NEAR, -1, -1, 0), "iron_ore")] + lp_is("end", "$end == 1000"), reach=3),
        g.effect(R, "terrae reaches ore 5 out",
                 run(R, A, 1000, S, reagents={"terrae": 1000}, pre=[put(p(A, 5, -1, 0), "minecraft:iron_ore")])
                 + [{"wait": 90}, block(p(A, -1, 1, -1), "iron_ore")] + lp_is("end", "$end == 950"), reach=5),
    ],
}

# ---- crusher
R = "ritual_crusher"
A = [1, 3, 1]
S = [1, 0, -2]
LOW, HIGH, CHEST = p(A, -1, -3, -1), p(A, -1, -1, -1), p(A, y=1)


def crush(reagents, got):
    return (run(R, A, 100, S, reagents) + [put(LOW, "minecraft:stone"), put(CHEST, "minecraft:chest"), {"wait": 30},
            block(LOW, "minecraft:air"), {"expect_container": CHEST + ["minecraft:" + got, "==1"]}]
            + lp_is("end", "$end == 93"))


RITUALS[R] = {
    "java": "RitualEffectCrushing.java:32-176",
    "at": A, "stand": S,
    "notes": "Runs on world time %10 == 5 with an inventory with a free slot at y+1 (:36-53). Mines one block per cycle, "
             "lowest layer first, x then z, from the 3x3 at y-3..y-1; skips unbreakable, air, ritual/master stones, fluids "
             "(:76-86); 7 LP (:133). crystallos 10: silk touch (:87-97). orbisTerrae/potentia/virtus: +1 fortune each "
             "(:61-71). incendium 10: cobblestone or stone drops become netherrack (:104-108,160-176); drained for every "
             "cobble/stone drop even when the amount check failed (:108). isSilkTouch/getFortuneLevel (:178-220, gold/emerald "
             "block rings) are never called by performEffect. Stone raised to y=3, player on the floor 3 north.",
    "effect": [
        g.effect(R, "mines stone below into the chest as cobblestone for 7 LP", crush(None, "cobblestone"), reach=2),
        g.effect(R, "crystallos silk touches", crush({"crystallos": 1000}, "stone"), reach=2),
        g.effect(R, "incendium turns the drop into netherrack", crush({"incendium": 1000}, "netherrack"), reach=2),
        g.effect(R, "takes the lowest block first, one per payment",
                 run(R, A, 7, S) + [put(HIGH, "minecraft:stone"), put(LOW, "minecraft:stone"),
                                    put(CHEST, "minecraft:chest"), {"wait": 40}, block(LOW, "minecraft:air"),
                                    block(HIGH, "minecraft:stone")] + lp_is("end", "$end == 0"), reach=2),
        g.effect(R, "does nothing without an inventory above",
                 run(R, A, 100, S) + [put(LOW, "minecraft:stone"), {"wait": 40}, block(LOW, "minecraft:stone")]
                 + lp_is("end", "$end == 100"), reach=2),
    ],
    "untested": {"fortune from orbisTerrae, potentia, virtus": "drop counts are random"},
}

# ---- shepherd
R = "ritual_animal_growth"
A = g.spot(R, 0, 4)
ON = p(A, x=1, y=1)


def nbt(age):
    return "{NoAI:1b,PersistenceRequired:1b,Age:%d}" % age


def read(kind, path, name):
    return {"data": {"entity": "@e[type=minecraft:%s,limit=1,sort=nearest]" % kind, "path": path}, "save": name}


RITUALS[R] = {
    "java": "RitualEffectAnimalGrowth.java:25-96",
    "notes": "Every 20 ticks; box x-2..x+3, y+1..y+3, z-2..z+3 (:32-35). Baby: addGrowth(5) = +100 ticks, 2 LP each "
             "(:44-46,58); func_110195_a is EntityAgeable.addGrowth (seconds x 20), which the outline left unnamed. reductus "
             "1: adult animal with cooldown loses 40 ticks, 2 LP (:48-53). virtus 10 and 50 LP: adult, not in love, age <= 0 "
             "takes one breeding item from the inventory at y+1, else y-1, and enters love (:61-92).",
    "effect": [
        g.effect(R, "ages a baby 100 ticks every second for 2 LP",
                 run(R, A, 1000, pre=[mob("cow", ON, nbt(-20000))])
                 + [read("cow", "Age", "a"), {"wait": 100}, read("cow", "Age", "b"), {"expect_value": "$b - $a >= 400"}]
                 + lp_is("end", "$end < 1000 and $end >= 900"), reach=4),
        g.effect(R, "reductus shortens an adult's breeding cooldown",
                 run(R, A, 1000, reagents={"reductus": 1000}, pre=[mob("cow", ON, nbt(6000))])
                 + [read("cow", "Age", "a"), {"wait": 200}, read("cow", "Age", "b"), {"expect_value": "$a - $b >= 500"}]
                 + lp_is("end", "$end < 1000"), reach=4),
        g.effect(R, "virtus feeds an adult one wheat from the chest above for 50 LP",
                 run(R, A, 100, reagents={"virtus": 1000})
                 + [put(p(A, y=1), "minecraft:chest"), {"insert": p(A, y=1) + ["minecraft:wheat", 5]},
                    mob("cow", ON, nbt(0)), {"wait": 30}, {"expect_container": p(A, y=1) + ["minecraft:wheat", "==4"]},
                    read("cow", "InLove", "love"), {"expect_value": "$love > 0"}] + lp_is("end", "$end == 50"), reach=4),
    ],
}

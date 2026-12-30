"""Effect scenarios: suppression, ellipsoid, evaporation, spawn ward, veil of evil, sphere island.

Java: RitualEffect{Supression,Ellipsoid,Evaporation,SpawnWard,VeilOfEvil,SphereCreator}.java,
AlchemicalWizardryEventHooks.java:253-322, TESpectralContainer.java.
"""
from gen_ritual_fx_two import ACTIVE, IDLE, activate, at, centre, lp, sc, tanks  # noqa: F401

LIGHT = {"command": "gamerule advance_time true"}  # suppression's layer and drains follow the world time
RITUALS = {}


def block(p, b):
    return {"setblock": p + [b]}


# --- suppression ---------------------------------------------------------
SUP = "ritual_supression"


def water(c, dx):
    """A water source `dx` east of the stone, walled in so it cannot flow."""
    cells = [at(c, dx + i, 0, k) + ["minecraft:stone"] for i, k in ((-1, 0), (1, 0), (0, -1), (0, 1))]
    return {"build": cells + [at(c, dx, 0, 0) + ["minecraft:water"]]}


def sup(name, starts, dx, margin, nbt, result, extra=()):
    c = centre(SUP, margin)
    return sc(SUP, f"{SUP}: {name}", starts,
              [LIGHT] + activate(SUP, c, nbt=nbt, before_use=[water(c, dx)])
              + [{"wait": 80}, {"expect_block": at(c, dx) + [result]}] + list(extra), margin)


S3 = "replaces fluid"
S4 = "cost modifier 1"
SB = "Block below"
SPEC, WET = "blood_magic:spectral_container", "minecraft:water"
CS = centre(SUP, 10)
RITUALS[SUP] = {
    "java": "RitualEffectSupression (AW022Supression)",
    "notes": "RitualEffectSupression.java:25-118: every tick, 2 LP a run (cost modifier is 1 for any block below); radius "
             "10, aquasalus 15, aether 20, both 30; containers last 3 x radius ticks and are renewed one layer a tick "
             "from the world time, so the daylight cycle must run (original quirk: a frozen world time lets them "
             "lapse). Both reagents (radius 30) are not tested: the patch would be too big.",
    "effects": [
        sup("water inside radius 10 turns spectral, costs 2 LP a tick and returns when the stone is gone",
            [S3, S4, SB], 8, 8, "", SPEC,
            [lp("a"), {"wait": 200}, lp("b"), {"expect_value": "$a - $b >= 380"}, {"expect_value": "$a - $b <= 480"},
             {"remove": centre(SUP, 8)}, {"wait": 80}, {"expect_block": at(centre(SUP, 8), 8) + [WET]}]),
        sup("water 12 away stays with no reagent", [S4, SB], 12, 10, "", WET, [{"expect_data": CS + [ACTIVE]}]),
        sup("aquasalus widens the radius to 15 and drains", [S4, SB], 12, 10, tanks(aquasalus=1000), SPEC,
            [{"data": CS + ["reagentTanks[0].amount"], "save": "r"}, {"wait": 220},
             {"data": CS + ["reagentTanks[0].amount"], "save": "s"}, {"expect_value": "$r - $s >= 15"}]),
        sup("aether widens the radius to 20 and drains", [S4, SB], 17, 15, tanks(aether=1000), SPEC,
            [{"data": centre(SUP, 15) + ["reagentTanks[0].amount"], "save": "r"}, {"wait": 220},
             {"data": centre(SUP, 15) + ["reagentTanks[0].amount"], "save": "s"}, {"expect_value": "$r - $s >= 15"}]),
    ],
}

# --- ellipsoid -----------------------------------------------------------
ELL = "ritual_ellipsoid"
CE = centre(ELL, lift=1)
TOP, BOTTOM = at(CE, 0, 1, 0), at(CE, 0, -1, 0)
SIZES = ",".join(f'{{Slot:{i}b,id:"minecraft:{n}",count:1}}' for i, n in enumerate(("stick", "dirt", "flint")))
AREA = [at(CE, -1, -1, -1), at(CE, 1, 1, 1)]
STONES = AREA[0] + AREA[1] + ["minecraft:stone"]


def ell(stones):
    return activate(ELL, CE, blocked=[TOP, BOTTOM], before_use=[
        block(TOP, "minecraft:chest{Items:[%s]}" % SIZES), block(BOTTOM, "minecraft:chest"),
        {"insert": BOTTOM + ["minecraft:stone", stones]}])


FIRST = at(CE, -1, -1, 0)  # the first shell cell of the walk
RITUALS[ELL] = {
    "java": "RitualEffectEllipsoid (AW026Ellipsoid)",
    "notes": "RitualEffectEllipsoid.java:25-160: chest above gives the half sizes by stack sizes of slots 0-2, chest "
             "below the blocks; one block a run, 5 LP each, refresh cost 0. Sizes 1,1,1 give 12 air cells (the runes "
             "and both chests take the others). The nausea under 5 LP is not an attribute.",
    "effects": [
        sc(ELL, f"{ELL}: sizes 1,1,1 places 12 stone for 5 LP each", ["places ItemBlocks", "essence 5", "Needs an IInventory"],
           ell(20) + [{"wait": 80}, {"expect_blocks": STONES + ["==12"]}, {"expect_container": BOTTOM + ["minecraft:stone", "==8"]},
                      lp("end"), {"expect_value": "$before - $end == 25060"}]),
        sc(ELL, f"{ELL}: resumes from the stored position, not the start", ["essence 5"],
           ell(2) + [{"wait": 40}, {"expect_blocks": STONES + ["==2"]}, {"remove": FIRST},
                     {"insert": BOTTOM + ["minecraft:stone", 1]}, {"wait": 40}, {"expect_blocks": STONES + ["==2"]},
                     {"expect_block": FIRST + ["minecraft:air"]}]),
    ],
}

# --- evaporation ---------------------------------------------------------
EVA = "ritual_evaporation"
CV = centre(EVA, 9, lift=1)
GHOST = "blood_magic:spectral_container{ticksRemaining:100000}"  # a container set with no duration lapses at once
NEAR, FAR = at(CV, 2, 1, 0), at(CV, 12, 0, 0)
BOXED = at(CV, 0, 1, 7)
SHELL = [at(BOXED, *d) + ["minecraft:stone"] for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))]
GHOSTS = [{"build": SHELL + [p + [GHOST] for p in (BOXED, NEAR, FAR)]}]


def eva(name, starts, extra, steps):
    return sc(EVA, f"{EVA}: {name}", starts, activate(EVA, CV, before_use=GHOSTS + extra) + [{"wait": 40}] + steps,
              9, area=[32, 32])


AIR = "minecraft:air"
RITUALS[EVA] = {
    "java": "RitualEffectEvaporation (AW027Evaporation)",
    "notes": "RitualEffectEvaporation.java:21-186: one run floods air and containers in a cube of radius 10 (iron block "
             "below 15, gold 20, diamond 30), removes reached containers, then switches off; refresh cost 0. "
             "Containers are placed with NBT ticksRemaining (TESpectralContainer.java:46). Gold and diamond not tested.",
    "start": {"one_shot": True},
    "effects": [
        eva("removes the reached container, not the sealed one or one 12 away, once", ["removes spectral", "one shot", "Essence < 0"], [],
            [{"expect_block": NEAR + [AIR]}, {"expect_block": BOXED + ["blood_magic:spectral_container"]},
             {"expect_block": FAR + ["blood_magic:spectral_container"]}, {"expect_data": CV + [IDLE]},
             lp("end"), {"expect_value": "$before - $end == 20000"}, block(NEAR, GHOST), {"wait": 20},
             {"expect_block": NEAR + ["blood_magic:spectral_container"]}]),
        eva("an iron block below reaches 12 away", ["Essence < 0"], [block(at(CV, 0, -1, 0), "minecraft:iron_block")],
            [{"expect_block": FAR + [AIR]}, {"expect_data": CV + [IDLE]}, {"expect_value": "$before - $after >= 20000"}]),
    ],
}

# --- spawn ward and veil of evil ----------------------------------------
WARD, VEIL = "ritual_spawn_ward", "ritual_veil_of_evil"


def spawner(c, dx, mob, lit):
    """A closed stone room `dx` east of the stone (glowstone in the roof if `lit`), then a fast spawner in it."""
    cells = []
    for x in range(-3, 4):
        for z in range(-3, 4):
            if max(abs(x), abs(z)) == 3:
                cells += [[c[0] + dx + x, y, c[2] + z, "minecraft:stone"] for y in range(3)]
            roof = "minecraft:glowstone" if lit and x in (-1, 1) and z in (-1, 1) else "minecraft:stone"
            cells.append([c[0] + dx + x, 3, c[2] + z, roof])
    nbt = ("{MinSpawnDelay:20,MaxSpawnDelay:20,Delay:20,SpawnCount:4,SpawnRange:2,MaxNearbyEntities:6,"
           'RequiredPlayerRange:100,SpawnData:{entity:{id:"minecraft:%s"}}}' % mob)
    return [{"command": "difficulty normal"}, {"build": cells}, {"wait": 20},
            {"command": f"kill @e[type={mob}]"}, block([c[0] + dx, 0, c[2]], "minecraft:spawner" + nbt)]


def mobs(rid, name, starts, dx, want, mob="zombie", lit=False, on=True, then=()):
    c = centre(rid)
    ritual = activate(rid, c)
    if not on:  # the control: the same layout, never clicked
        ritual = [s for s in ritual if "use" not in s]
    return sc(rid, f"{rid}: {name}", starts,
              ritual + spawner(c, dx, mob, lit)
              + [{"wait": 200}, {"expect_entity": [f"minecraft:{mob}", want], "radius": 60}] + list(then)
              + [{"remove": c}, {"command": f"kill @e[type={mob}]"}],
              area=[c[0] + dx + 10, 2 * c[2] + 4])


RITUALS[WARD] = {
    "java": "RitualEffectSpawnWard (AW028SpawnWard)",
    "notes": "RitualEffectSpawnWard.java:17-60, AlchemicalWizardryEventHooks.java:253-286: EntityMob spawns strictly "
             "inside 32 get DEFAULT -> DENY; 15 LP a tick. Spawner spawns are used; natural spawns are chance and the "
             "vanilla caller of CheckSpawn was not read. Vertical range not tested. A ward left running by another "
             "patch within 32 could deny a control's spawns, so these remove their stone.",
    "start": {"slack": 2000, "extra": [{"remove": centre(WARD)}]},
    "effects": [
        mobs(WARD, "control: an unstarted layout lets the spawner spawn", ["map entry", "denies mob spawns"], 12, ">=1", on=False),
        mobs(WARD, "no zombie spawns 12 away, and they do again once the stone is gone",
             ["map entry", "denies mob spawns", "Essence < refresh"], 12, "==0",
             then=[{"remove": centre(WARD)}, {"wait": 200}, {"expect_entity": ["minecraft:zombie", ">=1"], "radius": 60}]),
        mobs(WARD, "zombies still spawn beyond 32", ["denies mob spawns"], 40, ">=1"),
    ],
}
V = ["map entry", "forces mob spawns"]
RITUALS[VEIL] = {
    "java": "RitualEffectVeilOfEvil (AW029VeilOfEvil)",
    "notes": "RitualEffectVeilOfEvil.java:17-60, AlchemicalWizardryEventHooks.java:288-320: every EntityMob but "
             "creepers inside 32 gets DEFAULT -> ALLOW (skips the light rule); 20 LP a tick. The vanilla spawner "
             "caller of CheckSpawn was not read. Leftover veils within 32 could force a control's spawns.",
    "start": {"slack": 2000, "extra": [{"remove": centre(VEIL)}]},
    "effects": [
        mobs(VEIL, "control: a lit spawner spawns nothing without the veil", V, 12, "==0", lit=True, on=False),
        mobs(VEIL, "a lit spawner spawns zombies", V + ["Essence < refresh"], 12, ">=1", lit=True),
        mobs(VEIL, "creepers are not forced", V, 12, "==0", mob="creeper", lit=True),
        mobs(VEIL, "nothing is forced beyond 32", ["forces mob spawns"], 40, "==0", lit=True),
    ],
}

# --- sphere island -------------------------------------------------------
SPH = "ritual_sphere_island"
CI = centre(SPH, lift=5)
CHEST = at(CI, 0, 1, 0)
LOW = [at(CI, 0, -4, 0), at(CI, 1, -4, 0), at(CI, 1, -3, 0)]  # in the radius 1 sphere 4 below
OUT = at(CI, 2, -4, 0)
HIGH = [at(p, 0, 8, 0) for p in LOW]


def sph(name, starts, nbt, steps):
    before = [{"build": [p + ["minecraft:stone"] for p in LOW + [OUT]]},
              block(CHEST, 'minecraft:chest{Items:[{Slot:0b,id:"minecraft:stick",count:1}]}')]
    return sc(SPH, f"{SPH}: {name}", starts,
              activate(SPH, CI, nbt=nbt, before_use=before, blocked=LOW + [OUT, CHEST]) + [{"wait": 60}] + steps,
              area=[8, 8, 16])


MOVED = [{"expect_block": p + ["minecraft:stone"]} for p in HIGH + [OUT]]
RITUALS[SPH] = {
    "java": "RitualEffectSphereCreator (AW036SphereIsland)",
    "notes": "RitualEffectSphereCreator.java:27-128: chest above, slot 0 count = radius, offset at least radius+3; one "
             "swap a tick from yN to yP, then inactive. Refresh cost is 0 by default, so a swap takes no LP. terrae 1 "
             "a swap leaves dirt. Not tested: slot 1 offset, fluid destination, the stored cursor on a second start.",
    "effects": [
        sph("moves the sphere's blocks 8 up for no extra LP and stops", ["swaps blocks", "syphons refresh", "Every tick"], "",
            MOVED + [{"expect_block": p + [AIR]} for p in LOW]
            + [{"expect_data": CI + [IDLE]}, lp("end"), {"expect_value": "$before - $end == 10000"}]),
        sph("terrae leaves dirt where a block left", ["syphons refresh"], tanks(terrae=100),
            MOVED + [{"expect_block": p + ["minecraft:dirt"]} for p in LOW] + [{"expect_data": CI + [IDLE]}]),
    ],
}

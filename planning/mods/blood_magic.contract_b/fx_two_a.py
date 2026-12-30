"""Effects of falling tower, ballad of alchemy, conduit, convocation, symmetry and stalling (RitualEffect*.java)."""
from fx_two_layouts import LAYOUTS
from gen_ritual_fx_two import ACTIVE, IDLE, PLAYER, activate, at, centre, lp, sc, stand, tanks

M = "blood_magic"


def setb(p, block):
    return {"setblock": p + [block if ":" in block else f"{M}:{block}"]}


def runes(rid, c):
    return {tuple(at(c, *k[:3])) for k in LAYOUTS[rid]} | {tuple(c)}


def nbt(p, data):
    return {"ctl": ["command", "data merge block {x} {y} {z} " + data], "at": p}


def jar(p, kind=None, amount=0, cap=16000):
    out = [setb(p, "crystal_belljar")]
    if kind:
        out.append(nbt(p, '{reagentTanks:[{Reagent:"%s",amount:%d,capacity:%d}]}' % (kind, amount, cap)))
    return out


# falling tower
R = "ritual_falling_tower"
C = centre(R)
METEOR = f"@e[type={M}:meteor,limit=1,distance=..400]"


def drop(item):
    return {"summon": "minecraft:item", "at": at(C, 0, 1, 0),
            "nbt": '{Item:{id:"%s",count:1},PickupDelay:32767,NoGravity:1b}' % item}


def meteor(item, mid, extra=(), tank=None, name=None):
    flags = [{"data": {"entity": METEOR, "path": p}, "save": p} for p in extra]
    return sc(R, f"{R}: {name}", ["spawns a meteor", "Each refresh"],
              [{"command": "kill @e[type=minecraft:item,distance=..60]"}]
              + activate(R, C, nbt=tank or "") + [drop(item), {"wait": 3},
              {"data": {"entity": METEOR, "path": "meteorID"}, "save": "id"}]
              + flags
              # sent back up so it never lands on the plot
              + [{"command": f"data merge entity {METEOR} {{Motion:[0d,2d,0d],maxTicksInAir:40}}"},
                 {"expect_value": f"$id == {mid}"}]
              + [{"expect_value": f"${p} == 1"} for p in extra]
              + [{"expect_entity": ["minecraft:item", "==0"], "radius": 30}, {"expect_data": C + [IDLE]}])


FALL = [
    meteor("minecraft:diamond_block", 0, name="a diamond block above the stone becomes a diamond meteor and is used up"),
    meteor("minecraft:iron_block", 2, ["hasTerrae", "hasOrbisTerrae", "hasCrystallos", "hasIncendium", "hasTennebrae"],
           tanks(terrae=1000, orbisTerrae=1000, crystallos=1000, incendium=1000, tenebrae=1000),
           "with 1000 of five reagents the iron meteor gets all five flags"),
    sc(R, f"{R}: an item that is no paradigm stays and the stone keeps running", ["stone runs", "Each refresh"],
       activate(R, C) + [drop("minecraft:dirt"), {"wait": 20}, {"expect_entity": ["minecraft:item", "==1"], "radius": 30},
                         {"expect_data": C + [ACTIVE]}]),
]

# ballad of alchemy
R = "ritual_ballad_of_alchemy"
C = centre(R)
ALTAR, TABLE, OUT, IN = at(C, 0, 1, 0), at(C, 0, 0, -1), at(C, 0, 0, 1), at(C, 1, 0, 0)
INPUTS = [("minecraft:sugar", 1), ("minecraft:redstone", 2), ("minecraft:glowstone_dust", 1), ("minecraft:gunpowder", 1)]
SETUP = ([setb(ALTAR, "blood_altar"), setb(TABLE, "alchemic_chemistry_set"), setb(OUT, "minecraft:chest"),
          setb(IN, "minecraft:chest"), {"wait": 2}, {"insert": ALTAR + [f"{M}:simple_catalyst", 1]},
          {"ctl": ["command", "item replace block {x} {y} {z} container.6 with minecraft:diamond"], "at": TABLE}]
         + [{"insert": IN + [i, n]} for i, n in INPUTS])
BALLAD = [
    sc(R, f"{R}: feeds the table from the chest and empties its output, 10 LP per item moved",
       ["fills the altar recipe", "moves table output", "Essence < 6x"],
       activate(R, C, before_use=SETUP)
       + [{"wait": 120}, {"expect_container": OUT + ["minecraft:diamond", "==1"]}]
       + [{"expect_container": TABLE + [i, f"=={n}"]} for i, n in INPUTS]
       + [{"expect_container": IN + [i, "==0"]} for i, _ in INPUTS]
       + [lp("end"), {"expect_value": "$before - $end == 20000 + 60"}]),
    sc(R, f"{R}: a table with a bound orb crafts with potentia 2 a tick and the result goes to the output chest",
       ["fills the altar recipe", "moves table output", "Essence < 6x"],
       activate(R, C, nbt=tanks(potentia=1000), before_use=SETUP[:-len(INPUTS) - 1] + SETUP[-len(INPUTS):] + [
           {"give": f"{M}:weak_blood_orb", "count": 1}, {"hold": f"{M}:weak_blood_orb"}, {"command": "bloodmagic bind"},
           {"ctl": ["command", "item replace block {x} {y} {z} container.0 from entity " + PLAYER + " weapon.mainhand"],
            "at": TABLE}])
       + [{"wait": 300}, {"expect_container": OUT + [f"{M}:simple_catalyst", "==2"]},
          {"data": C + ["reagentTanks[0].amount"], "save": "pot"}, {"expect_value": "$pot < 1000"}]),
    sc(R, f"{R}: with 59 essence, under 6 refreshes, nothing moves", ["Essence < 6x"],
       activate(R, C, amount=20059, before_use=SETUP)
       + [{"wait": 60}, {"expect_container": OUT + ["minecraft:diamond", "==0"]},
          {"expect_container": IN + ["minecraft:redstone", "==2"]}, lp("end"), {"expect_value": "$end == 59"}]),
]

# conduit
R = "ritual_conduit"
C = centre(R)
ALTAR = at(C, 0, 1, 0)
LE = {"data": ALTAR + ["LifeEssence"], "save": "le"}
FAR = at(C, 0, 25, 0)
CONDUIT = [
    sc(R, f"{R}: turns 4000 LP into 2000 life essence in the altar and drops the owner to 2 health",
       ["fills an IFluidHandler", "needs an owner", "Scans x+-5"],
       activate(R, C, amount=2004000, before_use=[setb(ALTAR, "blood_altar")])
       + [{"command": f"gamemode survival {PLAYER}"}, {"wait": 300}, LE, lp("end"), {"state": "health", "save": "hp"},
          {"expect_value": "$end <= 2"}, {"expect_value": "$le >= 1800"}, {"expect_value": "$le <= 2000"},
          {"expect_value": "$hp <= 2.5"}]),
    sc(R, f"{R}: an owner 25 blocks above gets nothing filled", ["needs an owner", "Scans x+-5"],
       activate(R, C, amount=2004000, before_use=[setb(at(FAR, 0, -1, 0), "minecraft:glass")])[:-2]
       + [lp("before"), {"use": f"{M}:awakened_activation_crystal", "on": C}, {"tp": FAR}, lp("start"),
          setb(ALTAR, "blood_altar"), {"wait": 100}, LE, lp("end"),
          {"expect_value": "$end == $start"}, {"expect_value": "$le == 0"}]),
]

# convocation
R = "ritual_convocation"
C = centre(R)
JARS = [at(C, x, 5, z) for x, z in ((4, 4), (-4, 4), (4, -4), (-4, -4), (0, 6), (0, -6), (6, 0), (-6, 0))]
ALL = [s for p in JARS for s in jar(p)]
NAMES = ("aether", "aquasalus", "terrae", "incendium", "sanctus", "tenebrae", "magicales", "potentia")
FULL = tanks(**{n: 16000 for n in NAMES})
ALTAR = at(C, 0, 1, 0)


def portal(blood):
    return activate(R, C, nbt=FULL, before_use=ALL + [setb(ALTAR, "blood_altar")]
                    + ([nbt(ALTAR, "{demonBloodDuration:1000000}")] if blood else [])) + [{"wait": 2800}]


CONV = [
    sc(R, f"{R}: eight jars let it start and it takes about 50 reagent a tick into its own store",
       ["fills 8 reagents", "Essence < refresh"],
       activate(R, C, nbt=tanks(aether=16000), before_use=ALL) + [{"wait": 100}, {"expect_data": C + [r"aether:\s*[567]\d{3}\b"]}]),
    sc(R, f"{R}: an empty reagent is skipped for the next in order", ["fills 8 reagents", "Essence < refresh"],
       activate(R, C, nbt=tanks(aether=100, aquasalus=100), before_use=ALL)
       + [{"wait": 40}, {"expect_data": C + [r"aether:\s*100\b"]}, {"expect_data": C + [r"aquasalus:\s*100\b"]}]),
    sc(R, f"{R}: seven jars do not start it", ["places the demon portal"],
       activate(R, C, before_use=ALL[:-1]) + [{"expect_value": "$after == $before"}, {"expect_data": C + [IDLE]}]),
    sc(R, f"{R}: all eight reagents full and demon blood place the portal and stop the stone",
       ["places the demon portal", "Essence < refresh"],
       portal(True) + [{"expect_block": ALTAR + [f"{M}:demon_portal"]}, {"expect_data": C + [IDLE]}]),
    sc(R, f"{R}: an altar without demon blood gets no portal", ["places the demon portal"],
       portal(False) + [{"expect_block": ALTAR + [f"{M}:blood_altar"]}, {"expect_data": C + [ACTIVE]}]),
]


# symmetry and stalling share the omega conversion
def room(c):
    """A closed 5x5x3 room on the stone (walls at 3, roof at 4): the structure that gives stability."""
    solid = runes("ritual_symmetry", c)
    cells = [at(c, x, y, z) for x in range(-3, 4) for z in range(-3, 4) for y in range(5)
             if (max(abs(x), abs(z)) == 3 and y < 4) or y == 4]
    jars = {tuple(at(c, x, 0, z)) for x, z in ((-3, 0), (3, 0), (0, -3), (0, 3))}
    return [{"build": [p + ["minecraft:stone"] for p in cells if tuple(p) not in solid | jars]}]


ARMOUR = [{"equip": f"{M}:{i}", "slot": s} for i, s in
          (("bound_helmet", "head"), ("bound_plate", "chest"), ("bound_leggings", "legs"), ("bound_boots", "feet"))]


def convert(c, closed=True, second=20000):
    j0, j1 = at(c, -3, 0, 0), at(c, 3, 0, 0)
    setup = (room(c) if closed else []) + jar(j0, "aquasalus", 16000) + jar(j1, "aquasalus", second, 20000) + ARMOUR
    walls = [x[:3] for x in setup[0]["build"]] if closed else []
    return activate("ritual_symmetry", c, before_use=setup, blocked=walls) + [{"tp": at(c, 0, 1, 0)}, {"wait": 220}]


def worn(n):
    return [{"expect_item": [f"{M}:water_omega_plate", f"=={n}"]}]


R = "ritual_symmetry"
C = centre(R)
SYM_STARTS = ["reads 4 reagent jars", "sets the player's reagent", "Every 200 world ticks"]
# the pool of 20 extra HP refills 1 point every 50 ticks, so 1100 ticks fill it
HIT = [{"wait": 1100}, {"command": f"gamemode survival {PLAYER}"},
       {"damage": 20, "type": "minecraft:magic", "save": "hit"}]
SYM = [
    sc(R, f"{R}: 36000 aquasalus and a closed room turn bound armour into water omega and drain 32000", SYM_STARTS,
       convert(C) + worn(1) + [{"expect_data": at(C, 3, 0, 0) + [r"amount:\s*4000\b"]}, {"expect_data": C + [IDLE]}]),
    sc(R, f"{R}: the reagent keeps the omega armour on and the extra HP takes a 20 magic hit whole", SYM_STARTS,
       convert(C) + HIT + [{"expect_value": "$hit == 0"}] + worn(1)),
    sc(R, f"{R}: 31999 aquasalus converts nothing and the same hit hurts", SYM_STARTS,
       convert(C, second=15999) + worn(0) + [{"expect_data": C + [ACTIVE]}] + HIT + [{"expect_value": "$hit > 1"}]),
    sc(R, f"{R}: in the open (stability 0) nothing converts", SYM_STARTS,
       convert(C, closed=False) + worn(0) + [{"expect_data": C + [ACTIVE]}]),
]

R = "ritual_stalling"
SITE = centre("ritual_symmetry", margin=1)
C = at(SITE, 22, 0, 0)
BEACON = at(C, 0, 5, 0)


def pyramid(layers):
    cells = [at(C, x, 5 - n, z) for n in range(1, layers + 1) for x in range(-n, n + 1) for z in range(-n, n + 1)]
    assert not {tuple(p) for p in cells} & runes(R, C)
    return [{"build": [p + ["minecraft:iron_block"] for p in cells]}, setb(BEACON, "minecraft:beacon")]


def stall(layers):
    return (convert(SITE) + worn(1)
            + activate(R, C) + pyramid(layers)
            + [{"wait": 100}, lp("s0"), {"wait": 100}, lp("s1")])


W = [56, 30]
STALL_STARTS = ["needs a beacon", "sets omega stalling", "Every 20 world ticks"]
STALL = [
    sc(R, f"{R}: under a 4-layer beacon an omega wearer is stalled for LP", STALL_STARTS,
       stall(4) + [{"expect_value": "$s0 - $s1 > 0"}, {"expect_value": "$s0 - $s1 <= 35000"}], area=W),
    sc(R, f"{R}: a 3-layer beacon does nothing", STALL_STARTS, stall(3) + [{"expect_value": "$s0 == $s1"}], area=W),
]

RITUALS = {
    "ritual_falling_tower": {
        "java": "RitualEffectSummonMeteor (AW019FallingTower)", "effects": FALL,
        "notes": "RitualEffectSummonMeteor.java:23-81. Refresh 0, so the low-essence potion branch cannot run. The meteor "
                 "is sent upwards before it lands; its impact is covered by the meteor entity contract. Meteor ids: "
                 "diamond 0, stone 1, iron 2, nether star 3. Spawn height 257 is not checked."},
    "ritual_ballad_of_alchemy": {
        "java": "RitualEffectAutoAlchemy (AW020BalladOfAlchemy)", "effects": BALLAD,
        "notes": "RitualEffectAutoAlchemy.java:26-308. LP is refresh x items moved. Nausea under 6x refresh is not "
                 "checked. Table acceleration 5 is not measured, only the potentia drain (lines 117-122, only while the table works)."},
    "ritual_conduit": {
        "java": "RitualEffectLifeConduit (AW025Conduit)", "effects": CONDUIT,
        "notes": "RitualEffectLifeConduit.java:20-66, TEAltar.java:277-323. Health is only lowered to 2. The 15-block "
                 "horizontal limit and last-altar-wins are not tested."},
    "ritual_convocation": {
        "java": "RitualEffectDemonPortal (AW031Convocation)", "effects": CONV,
        "start": {"setup": ALL},
        "notes": "RitualEffectDemonPortal.java:51-122. Jars are only needed to start and are not drained; the store is "
                 "the stone's custom tag. Lightning (1 in 10) is not tested. Refresh is 0."},
    "ritual_symmetry": {
        "java": "RitualEffectOmegaTest (AW032Symmetry)", "effects": SYM,
        "notes": "RitualEffectOmegaTest.java:37-126, OmegaStructureHandler.java:15-176, OmegaParadigm.java:35-65. "
                 "Extra HP: AlchemicalWizardryEventHooks.java:93-138 (absorbs), 141-243 (refill, revert at reagent 0), OmegaParadigm.java:71-73 (20). The exact duration (18000+ ticks) and the random enchantments are not checked."},
    "ritual_stalling": {
        "java": "RitualEffectOmegaStalling (AW033Stalling)", "effects": STALL,
        "notes": "RitualEffectOmegaStalling.java:22-51. Needs a player already holding omega reagent, so each scenario "
                 "first runs the symmetry ritual 22 blocks away. The stall itself is not readable; LP is the proof."},
}

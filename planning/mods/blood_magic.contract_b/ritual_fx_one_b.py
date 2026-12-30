"""AW001-AW018 effect scenarios, part b (writer b), from the Java."""
import gen_ritual_fx_one as g

STILL = 'attributes:[{id:"minecraft:movement_speed",base:0d}]'
MOB = "{PersistenceRequired:1b,%s}" % STILL
RITUALS = {}


def at_(a, x=0, y=0, z=0):
    return [a[0] + x, a[1] + y, a[2] + z]


def summon(kind, at, nbt=MOB):
    return {"summon": "minecraft:" + kind, "at": at, "nbt": nbt}


def data(sel, path, name):
    return {"data": {"entity": sel, "path": path}, "save": name}


def one(kind, extra=""):
    return f"@e[type=minecraft:{kind}{extra},limit=1,sort=nearest]"


def ev(expr):
    return {"expect_value": expr}


def cmd(c):
    return {"command": c}


def drained(at, amount=r"1[0-5]\d{3}"):
    return {"expect_data": at + [r"amount:\s*%s\b" % amount]}


def stepped(n):
    return [cmd(f"tick step {n}"), {"wait": n + 10}]


def effect_of(eid):
    return 'active_effects[{id:"blood_magic:%s"}].duration' % eid


# ---- interdiction
R = "ritual_interdiction"
a = g.spot(R, 0, 12)
stand = [a[0], a[1] + 1, a[2] - 2]
PIG = one("pig")
X = data(PIG, "Pos[0]", "x0"), data(PIG, "Pos[0]", "x1")


def act(amount=1100, reagents=None, st=None):
    return g.activate(R, a, amount, st or stand, reagents=reagents)


def fx(name, steps, **kw):
    return g.effect(R, name, steps, reach=12, **kw)


wall = {"build": [at_(a, 4, y, z) + ["minecraft:glass"] for y in (0, 1) for z in (0, 1)]
        + [at_(a, 3, y, 1) + ["minecraft:glass"] for y in (0, 1)]}
owner = act(reagents={"magicales": 16000})
i = next(n for n, s in enumerate(owner) if "use" in s)
owner.insert(i, {"wait": 5})
owner.insert(i + 1, {"state": "position.2", "save": "z0"})
RITUALS[R] = {
    "java": "RitualEffectInterdiction.java:23-114",
    "notes": "Range 5 living entities get motion = 0.1 x (pos - (x, y+1, z)), corner not centre, fall distance cleared (:33-53); "
             "owner player skipped unless 1 magicales is held, drained 1 when a player is pushed (:36-59); aether pushes items, "
             "1 aether when world time % 10 == 0 (:61-86); refresh 1 when world time % 2 == 0 and something moved (:91-92), "
             "so LP is checked by bounds.",
    "effect": [
        fx("pushes a mob away", [summon("pig", at_(a, 2)), {"wait": 5}, X[0]] + act() + [{"wait": 40}, X[1], ev("$x1 - $x0 >= 2")]),
        fx("takes LP while a mob is held in range", [wall, summon("pig", at_(a, 3))] + act() +
           [cmd("tick freeze"), g.lp_set(100), *stepped(10), g.lp("lp"), cmd("tick unfreeze"), ev("$lp >= 90 && $lp <= 95")]),
        fx("the owner is not pushed and pays nothing", act() + [{"state": "position.2", "save": "z0"}, {"wait": 20},
           {"state": "position.2", "save": "z1"}, g.lp("lp"), ev("abs($z1 - $z0) < 0.2"), ev("$lp == $after")]),
        fx("magicales pushes the owner too", owner + [{"wait": 30}, {"state": "position.2", "save": "z1"},
           ev("$z0 - $z1 >= 2"), drained(a)]),
        fx("aether pushes dropped items", [cmd("kill @e[type=minecraft:item,distance=..30]"),
           summon("item", at_(a, 2), '{Item:{id:"minecraft:stone",count:1},PickupDelay:32767}'), {"wait": 10},
           data(one("item"), "Pos[0]", "x0")] + act(reagents={"aether": 16000}) +
           [{"wait": 30}, data(one("item"), "Pos[0]", "x1"), ev("$x1 - $x0 >= 2"), drained(a)]),
    ]}

# ---- containment
R = "ritual_containment"
a = g.spot(R, 0, 11)
stand = [a[0], a[1] + 1, a[2] - 2]


def act(reagents=None):
    return g.activate(R, a, 2200, stand, reagents=reagents)


def fx(name, steps):
    return g.effect(R, name, steps, reach=11)


pull = [summon("pig", at_(a, 4)), {"wait": 5}, data(PIG, "Pos[0]", "x0"), data(PIG, "Pos[1]", "y0")]
read = [data(PIG, "Pos[0]", "x1"), data(PIG, "Pos[1]", "y1")]
RITUALS[R] = {
    "java": "RitualEffectContainment.java:24-102",
    "notes": "Non-player living entities in range 5, 10 with 5 terrae (:41-46), motion = -0.05 x (pos - (x+.5, y+3, z+.5)) (:47-52); "
             "magicales 10 gives Planar Binding 100 ticks to each lacking it (:55-60); crepitous 1 sets a creeper's swell to 2 and "
             "clears its target (:62-66); refresh 1 on even world time (:71-72). Terrae is never drained.",
    "effect": [
        fx("pulls a mob up toward the point above the stone", pull + act() + [{"wait": 60}] + read +
           [g.lp("lp"), ev("$x0 - $x1 >= 1.5"), ev("$y1 - $y0 >= 1.5"), ev("$lp < $after")]),
        fx("range 5 leaves a mob 8 away", [summon("pig", at_(a, 8)), {"wait": 5}, data(PIG, "Pos[0]", "x0")] + act() +
           [{"wait": 40}, data(PIG, "Pos[0]", "x1"), g.lp("lp"), ev("abs($x1 - $x0) < 0.5"), ev("$lp == $after")]),
        fx("terrae widens the range to 10", [summon("pig", at_(a, 8)), {"wait": 5}, data(PIG, "Pos[0]", "x0")]
           + act({"terrae": 16000}) + [{"wait": 60}, data(PIG, "Pos[0]", "x1"), ev("$x0 - $x1 >= 2")]),
        fx("magicales binds a mob", [summon("pig", at_(a, 4))] + act({"magicales": 16000}) +
           [{"wait": 10}, data(PIG, effect_of("planar_binding"), "d"), ev("$d > 0 && $d <= 100"), drained(a, "15990")]),
        fx("crepitous keeps a lit creeper from exploding", act({"crepitous": 16000}) +
           [summon("creeper", at_(a, 4), "{ignited:1b,PersistenceRequired:1b}"), {"wait": 80},
            {"expect_entity": ["minecraft:creeper", "==1"], "radius": 16}, drained(a),
            cmd("kill @e[type=minecraft:creeper,distance=..20]")]),
    ]}

# ---- high jump
R = "ritual_high_jump"
a = g.spot(R, 1, 4)


def jump(name, reagents, checks):
    steps = g.activate(R, a, 1000 + 100, [a[0], a[1] + 1, a[2] - 2], reagents=reagents) + [
        cmd("tick freeze"), summon("pig", at_(a, 0, 1)), data(PIG, "Pos[1]", "y0"), g.lp_set(100), *stepped(10),
        data(PIG, "Pos[1]", "y1"), g.lp("lp")] + checks + [cmd("tick unfreeze"), cmd("kill @e[type=minecraft:pig,distance=..80]")]
    return g.effect(R, name, steps, reach=4)


RITUALS[R] = {
    "java": "RitualEffectJumping.java:22-88",
    "notes": "Box: SpellHelper.getLivingEntitiesInRange at (x+.5, y+1.5, z+.5) range .5 (SpellHelper.java:136-146); sneakers skipped, "
             "motionY 1.5, 3.0 with 10 aether drained per entity (:40-56); terrae 10 gives Feather Fall 100 ticks to one lacking it "
             "(:58-61); refresh 5 x lifted (:65-66).",
    "effect": [
        jump("launches a mob off the stone for 5 LP a lift", None,
             [ev("$y1 - $y0 >= 6 && $y1 - $y0 < 16"), ev("$lp >= 85 && $lp <= 95")]),
        jump("aether doubles the launch", {"aether": 16000}, [ev("$y1 - $y0 >= 16"), drained(a)]),
        jump("terrae gives Feather Fall", {"terrae": 16000},
             [data(PIG, effect_of("feather_fall"), "d"), ev("$d > 0 && $d <= 100"), drained(a)]),
    ]}

# ---- speed (leap)
R = "ritual_speed"
a = g.spot(R, 0, 6)
stand = [a[0] + 3, a[1] + 1, a[2]]
top = at_(a, 0, 1)


def leap(name, reagents, checks, build=None):
    steps = g.activate(R, a, 1100, stand, reagents=reagents)
    if build:
        steps = [build if "build" in st else st for st in steps]
    steps += [cmd("tick freeze"), summon("pig", top), data(PIG, "Pos[1]", "y0"), data(PIG, "Pos[2]", "z0"), g.lp_set(100),
              *stepped(5), data(PIG, "Pos[1]", "y5"), *stepped(5), data(PIG, "Pos[2]", "z1"), g.lp("lp")] + checks + [
              cmd("tick unfreeze"), cmd("kill @e[type=minecraft:pig,distance=..80]")]
    return g.effect(R, name, steps, reach=6)


south = g.layout(R, a)
south["build"] = [[2 * a[0] - x, y, 2 * a[2] - z, b] for x, y, z, b in south["build"]]
def ages(reagent, moves, stays):
    return g.activate(R, a, 1100, stand, reagents={reagent: 16000}) + [
        cmd("tick freeze"), summon("pig", top, '{Tags:["grown"],%s}' % STILL),
        summon("pig", top, '{Tags:["baby"],Age:-24000,%s}' % STILL),
        data(one("pig", ",tag=" + moves), "Pos[2]", "b0"), data(one("pig", ",tag=" + stays), "Pos[2]", "a0"), *stepped(10),
        data(one("pig", ",tag=" + moves), "Pos[2]", "b1"), data(one("pig", ",tag=" + stays), "Pos[2]", "a1"),
        ev("$b0 - $b1 >= 5"), ev("abs($a1 - $a0) < 2"), drained(a), cmd("tick unfreeze"),
        cmd("kill @e[type=minecraft:pig,distance=..80]")]


player = g.activate(R, a, 1100, stand) + [cmd("tick freeze"), {"tp": top}, {"state": "position.2", "save": "z0"},
    cmd("tick step 10"), {"wait": 20}, {"state": "position.2", "save": "z1"}, ev("$z0 - $z1 >= 4"), cmd("tick unfreeze")]
RITUALS[R] = {
    "java": "RitualEffectLeap.java:25-170",
    "stand": [g.spot(R)[0] + 3, g.spot(R)[1] + 1, g.spot(R)[2]],
    "notes": "Box range 2 round the stone, sneakers skipped (:32-47); motionY 1.2 (0.6 terrae), speed 3 (6 aether) toward the layout's "
             "facing, direction 1 = north as the layout is given (:53-126); refresh 5 x launched (:145-146); reductus 10 gives Feather "
             "Fall 60 ticks (:138-141). Outline is wrong: Java line 56 makes sanctus skip adults (launches babies) and tenebrae skip "
             "babies (launches adults). Quirk kept: a mob with direction 3 goes north (-speed, :117-119).",
    "effect": [
        leap("throws a mob north and up for 5 LP a launch", None,
             [ev("$z0 - $z1 >= 6 && $z0 - $z1 < 18"), ev("$y5 - $y0 >= 4"), ev("$lp >= 85 && $lp <= 95")]),
        leap("aether doubles the horizontal speed", {"aether": 16000}, [ev("$z0 - $z1 >= 19"), drained(a)]),
        leap("terrae halves the rise and reductus gives Feather Fall", {"terrae": 16000, "reductus": 16000},
             [ev("$y5 - $y0 >= 1 && $y5 - $y0 <= 3.2"), data(PIG, effect_of("feather_fall"), "d"), ev("$d > 0 && $d <= 60")]),
        g.effect(R, "sanctus launches only the baby", ages("sanctus", "baby", "grown"), reach=6),
        g.effect(R, "tenebrae launches only the adult", ages("tenebrae", "grown", "baby"), reach=6),
        g.effect(R, "throws a player north", player, reach=6),
        leap("a south-facing circle still throws a mob north", None, [ev("$z0 - $z1 >= 6")], build=south),
    ]}

# ---- feathered earth
R = "ritual_feathered_earth"
a = g.spot(R, 0, 26)
stand = [a[0], a[1] + 1, a[2] - 2]
TOUGH = '{PersistenceRequired:1b,Tags:["%s"],Health:100f,attributes:[{id:"minecraft:movement_speed",base:0d},{id:"minecraft:max_health",base:100d}]}'


def hp(tag, name):
    return data(one("pig", ",tag=" + tag), "Health", name)


def act(reagents=None):
    return g.activate(R, a, 100100, stand, reagents=reagents)


def fx(name, steps, **kw):
    return g.effect(R, name, steps + [cmd("kill @e[type=!minecraft:player,distance=..80]")], reach=26, **kw)


drops = [summon("pig", at_(a, 10, 10), TOUGH % "near"), summon("pig", at_(a, 25, 10), TOUGH % "far"), {"wait": 60},
         hp("near", "n"), hp("far", "f")]
high = {"build": [at_(a, x, 45, z) + ["minecraft:stone"] for x in range(7, 10) for z in range(-1, 2)]}
tall = g.area(R, 26) + [64]


def sky(reagents, check):
    return act(reagents) + [high, {"wait": 2}, summon("pig", at_(a, 8, 56), TOUGH % "sky"), {"wait": 60}, hp("sky", "s"), ev(check)]


bolt = act()
bolt.insert(2, summon("iron_golem", at_(a, 4, 5, 4), '{NoAI:1b,Health:100f,Tags:["bolt"]}'))
bolt.insert(2, {"wait": 2})
bolt[2], bolt[3] = bolt[3], bolt[2]
RITUALS[R] = {
    "java": "RitualEffectFeatheredEarth.java:23-140",
    "notes": "Initial cooldown 1: four lightning bolts at (x+-4, y+5, z+-4) on the first tick (:30-36, :84-86); fall distance cleared "
             "for living entities in horizontal 20 (30 terrae, 45 orbisTerrae, 64 both), vertical 30 (60 aether) (:38-59, :134-140); "
             "reagents drained 1 when world time % 10 == 0 (:62-73); refresh cost 0.",
    "effect": [
        fx("lightning strikes a corner when it starts", bolt + [{"wait": 30},
           data(one("iron_golem", ",tag=bolt"), "Health", "h"), ev("$h < 100")]),
        fx("saves a fall within 20 and not at 25", act() + drops + [ev("$n == 100"), ev("$f < 100")]),
        fx("terrae widens the range to 30", act({"terrae": 16000}) + drops + [ev("$f == 100"), drained(a)]),
        fx("a fall 45 up is out of the 30 vertical range", sky(None, "$s < 100"), area=tall),
        fx("aether raises the vertical range to 60", sky({"aether": 16000}, "$s == 100") + [drained(a)], area=tall),
    ]}

# ---- condor
R = "ritual_condor"
a = g.spot(R, 0, 27)
stand = [a[0] + 1, a[1] + 1, a[2] - 2]
F = effect_of("flight")


def act(reagents=None):
    return g.activate(R, a, 1000100, stand, reagents=reagents)


def fx(name, steps):
    return g.effect(R, name, steps, reach=27)


RITUALS[R] = {
    "java": "RitualEffectFlight.java:23-79",
    "stand": [g.spot(R)[0] + 1, g.spot(R)[1] + 1, g.spot(R)[2] - 2],
    "notes": "Players in x,z +-20 of the stone's block, y 0..256 (:30-35) get Flight 20 ticks, 600 with 10 aether held (:50-52); "
             "reductus 5 limits it to the owner; reagents drained when world time % 50 == 0 (:57-65); refresh cost 0.",
    "untested": {"reductus leaves out players other than the owner": "the harness has one player, who owns the ritual"},
    "effect": [
        fx("gives short Flight high up and 18 out", act() + [{"tp": at_(a, 18, 60)}, {"wait": 5},
           data("@p", F, "d"), ev("$d > 0 && $d <= 20")]),
        fx("no Flight 25 out", act() + [{"tp": at_(a, 25, 1)}, {"wait": 40},
           cmd('execute unless entity @a[nbt={active_effects:[{id:"blood_magic:flight"}]}] run say noflight'),
           {"expect_message": "noflight"}]),
        fx("aether gives 600 ticks", act({"aether": 16000}) + [{"wait": 60}, data("@p", F, "d"),
           ev("$d > 500 && $d <= 600"), drained(a)]),
        fx("reductus still serves the owner", act({"reductus": 16000}) + [{"wait": 60}, data("@p", F, "d"),
           ev("$d > 0 && $d <= 20"), drained(a)]),
    ]}

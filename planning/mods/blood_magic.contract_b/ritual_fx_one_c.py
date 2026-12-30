"""Effect scenarios of binding, unbinding, suffering, regen, feathered knife and gaia (writer b, part c)."""
import gen_ritual_fx_one as g

P = "blood_magic:"


def off(at, dx=0, dy=0, dz=0):
    return [at[0] + dx, at[1] + dy, at[2] + dz]


def stand(at):
    return [at[0], at[1] + 1, at[2] - 2]


def start(rid, at, lp, reagents=None):
    return g.activate(rid, at, lp, stand(at), reagents)


def cmd(text, at=None):
    return {"command": f"execute positioned {{x}} {{y}} {{z}} run {text}", "at": at} if at else {"command": text}


def check(text, at, expect="Test passed"):
    return {"ctl": ["command", "execute positioned {x} {y} {z} " + text], "at": at, "expect": expect}


def drop(item, at, count=1):
    return {"summon": "minecraft:item", "at": off(at, dy=1),
            "nbt": '{Item:{id:"%s",count:%d},NoGravity:1b,PickupDelay:32767}' % (item, count)}


def item_there(item, at, yes=True, count=None):
    c = ",count:%d" % count if count else ""
    return check('if entity @e[type=item,distance=..6,nbt={Item:{id:"%s"%s}}]' % (item, c), at,
                 "Test passed" if yes else "Test failed")


def clear(at, r):
    return cmd(f"kill @e[type=!player,distance=..{r}]", at)


def tank(at, name, amount):
    return {"expect_data": at + [r"%s\D{0,30}amount:\s*%d\b|amount:\s*%d\b\D{0,40}%s" % (name, amount, amount, name)]}


RITUALS = {}

# binding
R, AT = "ritual_binding", g.spot("ritual_binding", 0, 6)


def bind(name, inp, out):
    return g.effect(R, name, start(R, AT, 6000) + [
        clear(AT, 8), drop(inp, AT), {"wait": 100}, item_there(inp, AT, False), item_there(out, AT, False),
        g.active(AT), {"wait": 130}, item_there(out, AT), g.active(AT, False), g.lp("end"),
        {"expect_value": "$end == 1000"}], reach=6)


RITUALS[R] = {
    "java": "RitualEffectBinding.java:23-113",
    "notes": "Valid item on y+1 is consumed (:41-52), var1 = recipe index+1, cooldown 200 (:111-113) counts down "
             "per tick (:48,:63), output dropped at y+1 and stone off (:93-100). Recipes AlchemicalWizardry.java:3031-3037: "
             "diamond pickaxe/axe/shovel/sword -> bound pickaxe/axe/shovel/blade, apprentice orb -> energy blaster, "
             "potato -> baked potato. Refresh 0 (:61). Lightning is at y+3 on a 1/20 roll (:64-90); a late bolt "
             "could burn the output (original behaviour).",
    "effect": [
        bind("a diamond pickaxe becomes a bound pickaxe after 200 ticks", "minecraft:diamond_pickaxe", P + "bound_pickaxe"),
        bind("a potato becomes a baked potato", "minecraft:potato", "minecraft:baked_potato"),
        g.effect(R, "an item with no recipe is left alone", start(R, AT, 6000) + [
            clear(AT, 8), drop("minecraft:stick", AT), {"wait": 250}, item_there("minecraft:stick", AT),
            g.active(AT)], reach=6),
    ],
}

# unbinding
R, AT = "ritual_unbinding", g.spot("ritual_unbinding", 0, 6)


def unbind(name, inp, out, count=None):
    return g.effect(R, name, start(R, AT, 31000) + [
        clear(AT, 8), drop(inp, AT), {"wait": 10}, item_there(inp, AT, False), item_there(out, AT, count=count),
        g.active(AT, False)], reach=6)


CRYSTAL = P + "weak_activation_crystal"
RITUALS[R] = {
    "java": "RitualEffectUnbinding.java:27-131; UnbindingRegistry.java:13-41",
    "notes": "Item on y+1: with sanctus 1000 an owned IBindable is unowned, kept, stone off (:48-58); bound "
             "helmet/plate/leggings/boots give contents plus 5/8/7/4 blood sockets (filled_socket) (:61-102); "
             "a binding output gives its input back (:69,:105-118; UnbindingRegistry.java:13-19). Refresh 0. "
             "var1 is never reset (:62-105), so a restarted stone could eat any item or crash on a non-armour: "
             "fixed in the port, not tested.",
    "effect": [
        unbind("bound boots come apart into 4 blood sockets", P + "bound_boots", P + "filled_socket", 4),
        unbind("a bound pickaxe turns back into a diamond pickaxe", P + "bound_pickaxe", "minecraft:diamond_pickaxe"),
        g.effect(R, "sanctus 1000 unowns a bound item once and keeps it", start(R, AT, 31000, {"sanctus": 2000}) + [
            clear(AT, 8), {"give": P + "bound_pickaxe"}, {"hold": P + "bound_pickaxe"}, {"command": "bloodmagic bind"},
            {"command": "tick freeze"}, drop("minecraft:stick", AT),
            cmd("data modify entity @e[type=item,distance=..3,limit=1] Item set from entity {player} SelectedItem", off(AT, dy=1)),
            {"command": "tick unfreeze"}, {"wait": 10}, g.active(AT, False), item_there(P + "bound_pickaxe", AT),
            tank(AT, "sanctus", 1000), {"hold": CRYSTAL}, {"use": CRYSTAL, "on": AT, "keep": True}, {"wait": 10},
            tank(AT, "sanctus", 1000)], reach=6),
    ],
}

# well of suffering
R = "ritual_suffering"
AT = g.spot(R, 1, 10)
GOLEM = {"summon": "minecraft:iron_golem", "at": off(AT, 2),
         "nbt": '{NoAI:1b,Health:500f,attributes:[{id:"minecraft:max_health",base:500d}]}'}
HP = {"data": {"entity": "@e[type=iron_golem,limit=1,sort=nearest]", "path": "Health"}, "save": "hp"}


def altar(at):
    return off(at, -2)


def well(name, health, gain, reagents=None, place=True):
    hits = 4
    return g.effect(R, name, start(R, AT, 60000, reagents) + [
        clear(AT, 16), {"command": "tick freeze"},
        {"setblock": altar(AT) + [P + "blood_altar" if place else "minecraft:air"]}, GOLEM, g.lp_set(1000),
        {"command": f"tick step {hits * 25}"}, {"wait": 130}, HP, g.lp("end")]
        + ([{"data": altar(AT) + ["LifeEssence"], "save": "le"}, {"expect_value": f"$le == {gain}"}] if place else [])
        + [{"expect_value": f"$hp == {health}"}, {"expect_value": "$end == %d" % (1000 - (8 if place else 0))},
           {"command": "tick unfreeze"}, clear(AT, 16)], reach=10)


RITUALS[R] = {
    "java": "RitualEffectWellOfSuffering.java:26-80",
    "notes": "Every 25 ticks (:33), altar within 5/10/5 (:37-46), living non-players within 10 of the stone block take "
             "1 damage, 2 with offensa (:50-65); altar +10 per hit, x2 tenebrae, x2 offensa (:68); LP 2 per hit (:73). "
             "100 ticks hold exactly 4 pulses.",
    "effect": [
        well("4 pulses take 4 health, 8 LP, and give the altar 40", 496, 40),
        well("offensa and tenebrae: 2 damage and 40 LP a hit", 492, 160, {"offensa": 1000, "tenebrae": 1000}),
        well("without a blood altar nothing is hurt", 500, 0, place=False),
    ],
}

# regeneration
R = "ritual_regen"
AT = g.spot(R, 1, 10)


def regen(name, amp, cost, reagents=None):
    steps = start(R, AT, 30000, reagents) + [
        clear(AT, 48), {"command": "tick freeze"},
        {"summon": "minecraft:iron_golem", "at": off(AT, 2), "nbt": '{NoAI:1b,Health:50f}'}, g.lp_set(10000),
        {"command": "tick step 50"}, {"wait": 80}, g.lp("end")]
    if amp is None:
        steps.append(check("unless entity @e[type=iron_golem,distance=..6,nbt={active_effects:[{}]}]", AT))
    else:
        steps.append(check('if entity @e[type=iron_golem,distance=..6,nbt={active_effects:[{id:"minecraft:regeneration",amplifier:%db}]}]' % amp, AT))
    return g.effect(R, name, steps + [{"expect_value": "$end == %d" % (10000 - cost)},
                                      {"command": "tick unfreeze"}, clear(AT, 16)], reach=10)


RITUALS[R] = {
    "java": "RitualEffectHealing.java:24-90",
    "notes": "Every 50 ticks (:32), range 15, x3 with praesidium (:34-36); wounded living entities get Regeneration "
             "52 ticks (:59-63), amplifier 1 and triple cost with virtus (:48-50); reductus: players only (:59); "
             "cost 20 per mob, 200 per player treated (:72-86). The LP pre-check counts full-health entities too (:40-51).",
    "effect": [
        regen("a wounded mob gets Regeneration for 20 LP", 0, 20),
        regen("virtus gives level II for 60 LP", 1, 60, {"virtus": 1000}),
        regen("reductus skips mobs and charges nothing", None, 0, {"reductus": 1000}),
    ],
}

# feathered knife
R = "ritual_feathered_knife"
AT = g.spot(R, 1, 6)
HEALTH = {"data": {"entity": "{player}", "path": "Health"}, "save": "hp"}


def knife(name, ticks, health, lp_used, gain, reagents=None):
    return g.effect(R, name, start(R, AT, 60000, reagents) + [
        {"command": "gamerule natural_health_regeneration false"}, {"command": "tick freeze"},
        {"setblock": altar(AT) + [P + "blood_altar"]}, {"command": "gamemode survival"}, g.lp_set(10000),
        {"command": f"tick step {ticks}"}, {"wait": ticks + 40}, HEALTH, g.lp("end"),
        {"data": altar(AT) + ["LifeEssence"], "save": "le"}, {"expect_value": f"$hp == {health}"},
        {"expect_value": "$end == %d" % (10000 - lp_used)}, {"expect_value": f"$le == {gain}"},
        {"command": "gamemode creative"}, {"command": "tick unfreeze"}], reach=6)


RITUALS[R] = {
    "java": "RitualEffectFeatheredKnife.java:24-96",
    "notes": "Every 20 ticks, 10 with potentia (:31-33), altar within 5/10/5 (:37-46), players in range 15 (8 with "
             "reductus) above 0.3 health ratio (0.7 with sanctus) lose 1 HP, altar +100, LP 20 (:62-91). The owner is "
             "not skipped. magicales limits to the owner (:65): untestable with one player.",
    "effect": [
        knife("5 pulses take 5 health, 100 LP, and give the altar 500", 100, 15, 100, 500),
        knife("stops at 30 percent health", 400, 6, 280, 1400),
        knife("sanctus stops at 70 percent health", 200, 14, 120, 600, {"sanctus": 1000}),
        knife("potentia doubles the rate", 100, 10, 200, 1000, {"potentia": 1000}),
    ],
}

# gaia
R = "ritual_gaia"
AT = g.spot(R, 0, 16)
PLINTHS = [(-1, -1), (0, -1), (1, -1)]


def biome(dx, name, yes=True):
    return check(f"{'if' if yes else 'unless'} biome ~ ~ ~ minecraft:{name}", off(AT, dx, 1))


def restore():
    return cmd("fillbiome ~-12 ~-2 ~-12 ~12 ~4 ~12 minecraft:plains", AT)


def gaia(name, items, result):
    steps = start(R, AT, 1000000) + [restore()]
    for (dx, dz), item in zip(PLINTHS, items):
        steps += [{"setblock": off(AT, dx, 0, dz) + [P + "arcane_plinth"]},
                  {"insert": off(AT, dx, 0, dz) + [item, 1]}]
    steps += [{"wait": 100}, biome(0, "plains"), {"wait": 130}, biome(0, result), biome(7, result),
              biome(16, result, False), g.active(AT, False)]
    steps += [{"expect_container": off(AT, dx, 0, dz) + [item, "==0"]} for (dx, dz), item in zip(PLINTHS, items)]
    return g.effect(R, name, steps + [restore()], reach=16, for_=["arcane_plinth"])


RITUALS[R] = {
    "java": "RitualEffectBiomeChanger.java:30-246",
    "notes": "Cooldown 200 (:244-246), then flood radius 10 at y+1 bounded by blood stone bricks (:53-104). "
             "Temperature/humidity 0.5 (:106-107) changed by plinth items at the 8 neighbours (:111-179): coal block "
             "temp +0.2, water bucket hum +0.2, lapis lazuli hum +0.1; first biome within 0.1 (:188-205): ocean with no "
             "items, forest at 0.7/0.8. biomeID counts non-null biomes (:203). Cost charged once at the end (:232), "
             "refresh 0. Modern biomes are 4-block cells, so edges are sampled inside and far outside.",
    "effect": [
        gaia("with no items the area becomes ocean", [], "ocean"),
        gaia("coal block, water bucket and lapis make a forest and are consumed",
             ["minecraft:coal_block", "minecraft:water_bucket", "minecraft:lapis_lazuli"], "forest"),
    ],
}

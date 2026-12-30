"""blood_magic writer b: demon mob contracts (tameable demons, grunts, elementals), from the Java."""

ORB = "blood_magic:weak_blood_orb"
CRYSTAL = "blood_magic:demon_crystal"
GOLEM_NBT = '{NoAI:%sb,Health:500f,attributes:[{id:"minecraft:max_health",base:500d}%s]}'
GOLEM = "@e[type=minecraft:iron_golem,limit=1,sort=nearest]"
FOLLOW = "I shall follow and protect you!"
STAY = "I will stay here for now, Master\\."


def sel(i):
    return "@e[type=blood_magic:%s,limit=1,sort=nearest]" % i


def cmd(text):
    return {"command": text}


def wait(t):
    return {"wait": t}


def mob(i, at, nbt="{}"):
    return {"summon": "blood_magic:" + i, "at": at, "nbt": nbt}


def golem(z, still=False):
    """still: AI on (it can be knocked up) but it cannot walk."""
    return {"summon": "minecraft:iron_golem", "at": [0, 0, z],
            "nbt": GOLEM_NBT % (0 if still else 1,
                                ',{id:"minecraft:movement_speed",base:0d}' if still else "")}


def data(selector, path, name):
    return {"data": {"entity": selector, "path": path}, "save": name}


def check(expr):
    return {"expect_value": expr}


def has(selector, path, regex):
    return {"ctl": ["command", "data get entity %s %s" % (selector, path)], "expect": regex}


def item(name, present):
    return {"ctl": ["command", 'execute if entity @e[type=minecraft:item,distance=..24,nbt={Item:{id:"%s"}}]' % name],
            "expect": "Test passed" if present else "Test failed"}


def start(i, *more):
    return [cmd("tick rate 20"), cmd("difficulty normal"), cmd("kill @e[type=blood_magic:%s,distance=..48]" % i),
            cmd("kill @e[type=minecraft:iron_golem,distance=..48]"), cmd("kill @e[type=minecraft:item,distance=..48]"), *more]


SURVIVE = [cmd("gamemode survival"), cmd("effect give @s minecraft:resistance 60 2 true")]


def provoke(i, by):
    return cmd("damage %s 1 minecraft:mob_attack by %s" % (sel(i), by))


def stats(i, hp, speed, armor=None):
    values = [("max_health", hp), ("movement_speed", speed)] + ([("armor", armor)] if armor else [])
    steps = start(i, mob(i, [0, 0, 2], "{NoAI:1b}"), wait(5))
    for attr, v in values:
        steps += [{"attribute": "minecraft:" + attr, "target": sel(i), "save": attr},
                  check("abs($%s - %s) < 0.001" % (attr, v))]
    return steps + [data(sel(i), "Health", "h"), check("$h == %s" % hp)]


def crystal(i, flag):
    return start(i, mob(i, [0, 0, 2], "{NoAI:1b,dropCrystal:%db}" % flag), wait(5),
                 cmd("damage %s 10000 minecraft:generic" % sel(i)), wait(30), item(CRYSTAL, flag))


def fireproof(i, hp):
    return start(i, mob(i, [0, 0, 2], "{NoAI:1b}"), wait(5), cmd("damage %s 5 minecraft:on_fire" % sel(i)),
                 data(sel(i), "Health", "h"), check("$h == %s" % hp))


def measure(i, z, nbt, ticks, expr, extra=(), still=False):
    """The mob, provoked by a golem z blocks away; a = golem health before, b = after."""
    return start(i, golem(z, still), mob(i, [0, 0, 0], nbt), wait(2), data(GOLEM, "Health", "a"),
                 provoke(i, GOLEM), wait(ticks), data(GOLEM, "Health", "b"), check(expr), *extra)


def drops(i, n, shards, nbt="{}"):
    return start(i, *[mob(i, [0, 0, 2], nbt) for _ in range(n)], wait(5),
                 cmd("kill @e[type=blood_magic:%s,distance=..24]" % i), wait(30),
                 *[item("blood_magic:" + s, True) for s in shards], item(CRYSTAL, False))


def spec(size, speed, hp, quirks, scen, armor=None):
    values = {"minecraft:movement_speed": speed, "minecraft:max_health": hp}
    if armor:
        values["minecraft:armor"] = armor
    return {"kind": "entities", "fields": {"size": size, "attributes_values": values, "quirks": quirks}, "scen": scen}


SPECS = {}

# ---- tameable demons ----
# id, size, speed, untamed hp, tamed hp, attack ("shot"/"melee"), untamed damage lo, hi, extra quirks
TAMEABLE = [
    ("fallen_angel", [0.7, 1.8], 0.3, 50, 50, "shot", 5, 5, ["HolyProjectile 5 every 40 ticks"]),
    ("lower_guardian", [0.7, 1.8], 0.3, 30, 50, "melee", 7, 21, ["melee 7..21 and throws the target up 0.4"]),
    ("bile_demon", [1.3, 2.0], 0.2, 200, 100, "melee", 7, 21, ["has no player target task: never attacks players first"]),
    ("winged_fire_demon", [0.7, 1.8], 0.3, 200, 100, "shot", 20, 20, ["FireProjectile 20 every 40 ticks, fire immune"]),
    ("small_earth_golem", [0.2, 1.0], 0.4, 10, 20, "shot", 3, 3, ["MudProjectile 3 with slowness every 25 ticks"]),
    ("ice_demon", [0.5, 2.0], 0.4, 30, 50, "shot", 3, 3, ["IceProjectile 3 every 30 to 50 ticks"]),
    ("boulder_fist", [0.8, 1.2], 0.3, 50, 60, "melee", 7, 7, ["melee only, leaps 0.4: the outline's ranged boulder attack does not exist"]),
    ("shade", [0.8, 2.0], 0.3, 100, 50, "melee", 7, 7, []),
]
COMMON = ["players are ignored until they hurt it (aggro only comes from the summoning ritual), against the outline",
          "weak_blood_orb always tames; the tame click sets health to the tamed maximum",
          "drops a demon crystal only with dropCrystal true"]

for i, size, speed, hp, tamed, kind, lo, hi, quirks in TAMEABLE:
    z = 7 if kind == "shot" else 2
    dmg = "$a - $b >= %d and $a - $b <= %d" % (lo, hi * (3 if kind == "shot" else 4))
    tame = [{"give": ORB}, {"hold": ORB}, {"interact_entity": "blood_magic:" + i}, wait(10)]
    big = {"area": [8, 14]}
    scen = [
        ("L3: ", "untamed health and speed", stats(i, hp, speed)),
        ("L3: ", "attack damage", measure(i, z, "{}", 75, dmg), big),
        ("L4: ", "ignores an unhurt survival player", start(i, *SURVIVE, mob(i, [0, 0, 2]), wait(100),
                                                           {"state": "health", "save": "p"}, check("$p == 20"))),
        ("L3: ", "weak blood orb tames", start(
            i, cmd("gamemode survival"), mob(i, [0, 0, 1], "{NoAI:1b}"), wait(5), *tame,
            {"expect_item": [ORB, "==0"]}, data(sel(i), "Health", "h"), check("$h == %d" % tamed),
            {"attribute": "minecraft:max_health", "target": sel(i), "save": "m"}, check("$m == %d" % tamed),
            {"interact_entity": "blood_magic:" + i}, wait(5), {"expect_message": FOLLOW},
            {"interact_entity": "blood_magic:" + i}, wait(5), {"expect_message": STAY})),
        ("L4: ", "tamed demon fights what hurts its owner", start(
            i, *SURVIVE, mob(i, [0, 0, 1]), wait(5), *tame, {"interact_entity": "blood_magic:" + i}, wait(5),
            golem(z), data(GOLEM, "Health", "a"), cmd("damage @s 1 minecraft:mob_attack by " + GOLEM),
            wait(120), data(GOLEM, "Health", "b"), check("$b < $a")), big),
        ("L3: ", "crystal with dropCrystal", crystal(i, 1)),
        ("L3: ", "no crystal without dropCrystal", crystal(i, 0)),
    ]
    if i != "bile_demon":
        scen.append(("L4: ", "fights back when the player hurts it", start(
            i, *SURVIVE, mob(i, [0, 0, 1 if kind == "melee" else z]), wait(2),
            cmd("damage %s 1 minecraft:player_attack by @s" % sel(i)), wait(75),
            {"state": "health", "save": "p"}, check("$p < 20")), big))
    if i == "winged_fire_demon":
        scen.append(("L3: ", "fire immune", fireproof(i, hp)))
    if i == "small_earth_golem":
        scen.append(("L3: ", "mud slows", measure(i, 7, "{}", 75, dmg, [has(GOLEM, "active_effects", "slowness")]), big))
    if i == "ice_demon":
        scen.append(("L3: ", "ice bolt slows", measure(i, 7, "{}", 75, dmg, [has(GOLEM, "active_effects", "slowness")]), big))
    if i == "boulder_fist":
        scen.append(("L3: ", "no ranged attack", start(
            i, golem(10), mob(i, [0, 0, 0], "{NoAI:0b,attributes:[{id:\"minecraft:movement_speed\",base:0d}]}"),
            wait(2), data(GOLEM, "Health", "a"), provoke(i, GOLEM), wait(100), data(GOLEM, "Health", "b"),
            check("$a == $b")), big))
    SPECS[i] = spec(size, speed, hp, quirks + COMMON, scen)

# ---- grunts ----
GRUNT_QUIRKS = ["never tameable, the orb is not used up", "melee under 5 blocks, a shot every 40 ticks at 5 to 15 blocks",
                "grunts of one portal never hurt each other",
                "drops life_shard or soul_shard 60% of the time, or only the crystal with dropCrystal true"]
for guardian in ("", "_guardian"):
    for element in ("", "_fire", "_wind", "_ice", "_earth"):
        i = "minor_demon_grunt" + guardian + element
        melee, shot = (25, 20) if guardian else (20, 15)
        big = {"area": [8, 18]}
        hit = "$a - $b >= %d and $a - $b <= %d" % (melee, melee * 4)
        quirks = list(GRUNT_QUIRKS)
        extra, still = [], False
        if element == "_fire":
            secs = 15 if guardian else 10
            quirks.append("melee burns %d SECONDS (the outline says ticks); fire immune" % secs)
            extra = [data(GOLEM, "Fire", "f"), check("$f > %d and $f <= %d" % (secs * 20 - 60, secs * 20))]
        elif element == "_earth":
            amp = 4 if guardian else 2
            quirks.append("melee gives slowness amplifier %d for 200 ticks; shot is a harmless-to-blocks explosion" % amp)
            extra = [data(GOLEM, "active_effects[0].amplifier", "amp"), check("$amp == %d" % amp)]
        elif element == "_wind":
            quirks.append("melee adds upward motion %s" % ("4.0" if guardian else "3.0"))
            quirks.append("its shot (WindGustProjectile) deals no damage, only pushes")
            still = True
        scen = [
            ("L3: ", "health and speed", stats(i, 200, 0.3)),
            ("L3: ", "shot pushes the target away, no damage", start(
                i, golem(12, True), mob(i, [0, 0, 0]), wait(2), data(GOLEM, "Health", "a"),
                data(GOLEM, "Pos[2]", "z0"), provoke(i, GOLEM), wait(75), data(GOLEM, "Pos[2]", "z1"),
                data(GOLEM, "Health", "b"), check("abs($z1 - $z0) > 1"), check("$a == $b")), big)
            if element == "_wind" else
            ("L3: ", "shot damage at range", measure(
                i, 12, "{}", 75, "$b < $a" if element == "_earth" else "$a - $b >= %d" % shot), big),
            ("L3: ", "not tameable", start(
                i, cmd("gamemode survival"), mob(i, [0, 0, 1], "{NoAI:1b}"), wait(5), {"give": ORB}, {"hold": ORB},
                {"interact_entity": "blood_magic:" + i}, wait(10), {"expect_item": [ORB, "==1"]},
                data(sel(i), "Health", "h"), check("$h == 200"))),
            ("L3: ", "drops shards", drops(i, 20, ["life_shard", "soul_shard"])),
            ("L3: ", "crystal only with dropCrystal", crystal(i, 1) + [
                item("blood_magic:life_shard", False), item("blood_magic:soul_shard", False)]),
        ]
        if element == "_wind":
            scen.append(("L3: ", "melee throws the target up", start(
                i, golem(2, True), mob(i, [0, 0, 0]), wait(2), data(GOLEM, "Pos[1]", "y0"), provoke(i, GOLEM),
                wait(15), data(GOLEM, "Pos[1]", "y1"), check("$y1 > $y0 + 2"))))
        else:
            scen.append(("L3: ", "melee damage", measure(i, 2, "{}", 30, hit, extra, still)))
        if element == "_fire":
            scen.append(("L3: ", "fire immune", fireproof(i, 200)))
        if i == "minor_demon_grunt":
            scen.append(("L4: ", "ignores an unhurt survival player", start(
                i, *SURVIVE, mob(i, [0, 0, 2]), wait(100), {"state": "health", "save": "p"}, check("$p == 20"))))
            scen.append(("L4: ", "attacks a player who hurts it", start(
                i, cmd("gamemode survival"), cmd("effect give @s minecraft:resistance 60 3 true"), mob(i, [0, 0, 1]),
                wait(2), cmd("damage %s 1 minecraft:player_attack by @s" % sel(i)), wait(40),
                {"state": "health", "save": "p"}, check("$p < 20"))))
        SPECS[i] = spec([0.7, 1.8], 0.3, 200, quirks, scen)

# ---- elementals ----
ELEMENTAL_QUIRKS = ["attacks any living thing within about 10 blocks, not only players, ignoring aggro",
                    "effect only within 4 blocks in sight (after 10 ticks, then every 50); the melee 7/6 is never used",
                    "flies without gravity, takes no fall damage, halves mob damage, not tameable",
                    "drops demon_blood_shard 40% of the time, never a crystal"]


def lost(n):
    return [data(GOLEM, "Health", "b"), check("$a - $b >= %d" % n)]


# id, ticks before looking, steps that prove the effect
ELEMENTALS = [
    ("air_elemental", 18, [data(GOLEM, "Pos[1]", "y1"), check("$y1 > $y0 + 1")]),
    ("water_elemental", 40, [has(GOLEM, "active_effects", "drowning")]),
    ("earth_elemental", 40, lost(10) + [has(GOLEM, "active_effects", "slowness")]),
    ("fire_elemental", 40, [data(GOLEM, "Fire", "f"), check("$f > 100")]),
    ("shade_elemental", 40, [has(GOLEM, "active_effects", "blindness"), has(GOLEM, "active_effects", "night_vision")]),
    ("holy_elemental", 40, lost(15) + [has(GOLEM, "active_effects", "poison")]),
]
for i, ticks, proof in ELEMENTALS:
    scen = [
        ("L3: ", "health, speed and armor", stats(i, 100, 0.3, 10)),
        ("L3: ", "flies", start(
            i, mob(i, [0, 8, 0]), data(sel(i), "Pos[1]", "y0"), wait(20), data(sel(i), "Pos[1]", "y1"),
            check("$y1 > $y0 - 7"), data(sel(i), "Health", "h"), check("$h == 100"))),
        ("L4: ", "effect on a nearby living thing", start(
            i, golem(2, i == "air_elemental"), wait(5), data(GOLEM, "Health", "a"), data(GOLEM, "Pos[1]", "y0"),
            mob(i, [0, 1, 0]), wait(ticks), *proof, has(GOLEM, "active_effects", "inhibit"))),
        ("L3: ", "drops demon blood shards", drops(i, 15, ["demon_blood_shard"], "{dropCrystal:1b}")),
    ]
    quirks = list(ELEMENTAL_QUIRKS)
    if i == "fire_elemental":
        quirks.append("fire immune")
        scen.append(("L3: ", "fire immune", fireproof(i, 100)))
    SPECS[i] = spec([0.5, 1.0], 0.3, 100, quirks, scen, armor=10)

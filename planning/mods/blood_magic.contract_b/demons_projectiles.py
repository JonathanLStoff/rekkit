"""Writer b's 14 projectile contracts, expectations from the original Java."""
NS = "blood_magic:"
A = {"area": [10, 8]}
AIR_AREA = {"area": [12, 12, 48]}
L3, L4 = "L3: ", "L4: "
GOLEM = '{NoAI:1b,Health:500f,attributes:[{id:"minecraft:max_health",base:500d}]}'


def cmd(text):
    return {"command": text}


def wait(n):
    return {"wait": n}


def sel(name):
    return "@e[type=" + NS + name + ",distance=..60]"


def start(*types):
    return [cmd("tick rate 20")] + [cmd("kill " + t) for t in types]


def clean(name, *extra):
    return start(sel(name), *["@e[type=%s,distance=..60]" % t for t in extra])


def shot(name, at=(0, 1, 0), motion=(0.5, 0, 0), damage=10, life=600, more=""):
    nbt = "{Motion:[%sd,%sd,%sd],projectileDamage:%d,maxTicksInAir:%d%s}" % (*motion, damage, life, more)
    return {"summon": NS + name, "at": list(at), "nbt": nbt}


def count(name, what, radius=40):
    return {"expect_entity": [NS + name, what], "radius": radius}


def data(etype, path, save):
    return {"data": {"entity": "@e[type=%s,limit=1,distance=..60]" % etype, "path": path}, "save": save}


def value(expr):
    return {"expect_value": expr}


def mob(etype, x=3, nbt=None):
    nbt = nbt or ("{NoAI:1b}" if etype != "iron_golem" else GOLEM)
    return {"summon": "minecraft:" + etype, "at": [x, 0, 0], "nbt": nbt}


def wall(block, x=4):
    return [{"setblock": [x, y, z, "minecraft:" + block]} for y in range(3) for z in (-1, 0, 1)]


def hit(name, etype="iron_golem", damage=10, more="", ticks=15):
    """Summon a mob, read its health, shoot it, read again: $h0 - $h1 is the loss."""
    return clean(name, "minecraft:" + etype) + [
        mob(etype), wait(5), data("minecraft:" + etype, "Health", "h0"),
        shot(name, damage=damage, more=more), wait(ticks), data("minecraft:" + etype, "Health", "h1")]


def lost(lo, hi=None):
    if hi is None:
        return [value("$h0 - $h1 == %d" % lo)]
    return [value("$h0 - $h1 >= %d" % lo), value("$h0 - $h1 <= %d" % hi)]


def effect(etype, *patterns):
    return [{"ctl": ["command", "data get entity @e[type=minecraft:%s,limit=1,sort=nearest] active_effects" % etype],
             "expect": p} for p in patterns]


def block_at(x, y, z, block):
    return {"expect_block": [x, y, z, block]}


def fly(name, more=""):
    """Straight flight without gravity, lifetime, and death on a block."""
    kind = name
    straight = clean(kind) + [
        shot(kind, at=(0, 3, 0), motion=(0.2, 0, 0), more=more),
        data(NS + kind, "Pos[0]", "x0"), data(NS + kind, "Pos[1]", "y0"), wait(10),
        data(NS + kind, "Pos[0]", "x1"), data(NS + kind, "Pos[1]", "y1"),
        value("$x1 - $x0 >= 1.5"), value("abs($y1 - $y0) < 0.01")]
    life = clean(kind) + [shot(kind, at=(0, 4, 0), motion=(0.05, 0, 0), life=20, more=more), wait(5),
                          count(kind, "==1"), wait(35), count(kind, "==0")]
    out = [(L3, "flies straight without gravity", straight, A), (L3, "gone after maxTicksInAir", life, A)]
    if name != "energy_bazooka_secondary":
        stop = clean(kind) + wall("obsidian") + [shot(kind, more=more), wait(30), count(kind, "==0")]
        out.append((L3, "disappears on a block hit", stop, A))
    return out


def sc(title, steps, extra=A):
    return (L4, title, steps, extra)


ROWS = {}

ROWS["energy_blast_projectile"] = [
    sc("damage, weakness III for 3 s", hit("energy_blast_projectile") + lost(10, 12)
       + effect("iron_golem", "minecraft:weakness", "amplifier: ?2b")),
]

ROWS["fire_projectile"] = [
    sc("damage and burns for 10 seconds per point of damage",
       hit("fire_projectile", damage=5, ticks=10) + lost(5, 7)
       + [data("minecraft:iron_golem", "Fire", "f"), value("$f > 900"), value("$f <= 1000")]),
    sc("fire immune takes only 1", hit("fire_projectile", "blaze", damage=5) + lost(1)),
    sc("block hit lights fire in the air around", clean("fire_projectile") + wall("obsidian") + [
        shot("fire_projectile"), wait(10),
        {"expect_blocks": [2, 0, -2, 5, 3, 2, "minecraft:fire", ">=1"]}]),
]

ROWS["ice_projectile"] = [
    sc("damage and slowness II for 5 s", hit("ice_projectile") + lost(10)
       + effect("iron_golem", "minecraft:slowness", "amplifier: ?1b")),
    sc("fire immune takes double and slowness III for 10 s", hit("ice_projectile", "blaze", damage=5) + lost(10)
       + effect("blaze", "minecraft:slowness", "amplifier: ?2b", r"duration: (1[0-9]{2}|200)\b")),
]

env = "explosion_projectile"
ROWS[env] = [
    sc("damage followed by a 2.0 explosion", hit(env, damage=1) + [value("$h0 - $h1 > 1")]),
] + [sc("block hit %s glass" % word, clean(env) + wall("glass") + [
        shot(env, more=",causesEnvDamage:%db" % flag), wait(15), block_at(4, 1, 0, block)])
     for flag, word, block in ((1, "with causesEnvDamage breaks", "minecraft:air"),
                               (0, "without causesEnvDamage keeps", "minecraft:glass"))]

ROWS["holy_projectile"] = [
    sc("damage", hit("holy_projectile", damage=4) + lost(4)),
    sc("undead take double", hit("holy_projectile", "wither_skeleton", damage=4) + lost(8)),
]

ROWS["wind_gust_projectile"] = [
    sc("lifts the target without damage", clean("wind_gust_projectile", "minecraft:iron_golem") + [
        mob("iron_golem", nbt='{Health:500f,attributes:[{id:"minecraft:max_health",base:500d},'
                              '{id:"minecraft:movement_speed",base:0d}]}'),
        wait(10), data("minecraft:iron_golem", "Pos[1]", "y0"), data("minecraft:iron_golem", "Health", "h0"),
        shot("wind_gust_projectile"), wait(10),
        data("minecraft:iron_golem", "Pos[1]", "y1"), data("minecraft:iron_golem", "Health", "h1"),
        value("$y1 - $y0 > 1.5"), value("$h0 == $h1")]),
]

bolt = "lightning_bolt_projectile"
ROWS[bolt] = [
    sc("without causeLightning only damages", hit(bolt, damage=12, more=",causeLightning:0b") + lost(12)),
] + [sc("causeLightning strikes a bolt at " + where, clean(bolt, "minecraft:iron_golem", "minecraft:lightning_bolt")
        + setup + [cmd("tick freeze"), shot(bolt, more=",causeLightning:1b"), cmd("tick step %d" % ticks), wait(10),
                   {"expect_entity": ["minecraft:lightning_bolt", ">=1"], "radius": 30}, cmd("tick unfreeze")])
     for where, setup, ticks in (("the target", [mob("iron_golem"), wait(5)], 6),
                                 ("the block hit", wall("obsidian"), 8))]

ROWS["water_projectile"] = [
    sc("damage and drowning", hit("water_projectile", damage=6) + lost(6) + effect("iron_golem", "drowning")),
    sc("fire immune takes double and drowning II", hit("water_projectile", "blaze", damage=5) + lost(10)
       + effect("blaze", "drowning", "amplifier: ?1b")),
]

ROWS["mud_projectile"] = [
    sc("damage and slowness III", hit("mud_projectile") + lost(10)
       + effect("iron_golem", "minecraft:slowness", "amplifier: ?2b")),
    sc("doesBlindness gives blindness instead", hit("mud_projectile", more=",doesBlindness:1b") + lost(10)
       + effect("iron_golem", "minecraft:blindness") + effect("iron_golem", r"^(?![\s\S]*slowness)")),
]

tele = "teleport_projectile"
ROWS[tele] = [
    sc("teleports the target", clean(tele, "minecraft:iron_golem") + [
        mob("iron_golem"), wait(5),
        data("minecraft:iron_golem", "Pos[0]", "x0"), data("minecraft:iron_golem", "Pos[2]", "z0"),
        shot(tele), wait(15),
        data("minecraft:iron_golem", "Pos[0]", "x1"), data("minecraft:iron_golem", "Pos[2]", "z1"),
        value("abs($x1 - $x0) + abs($z1 - $z0) > 0.5"), value("abs($x1 - $x0) <= 33"),
        value("abs($z1 - $z0) <= 33")]),
    sc("isEntityTeleport brings the shooter to the hit spot", clean(tele) + wall("obsidian", 6) + [
        {"tp": [0, 0, 0]}, wait(5), data("minecraft:player", "Pos[0]", "x0"),
        shot(tele, at=(0, 0, 0), more=",isEntityTeleport:1b"), wait(20),
        data("minecraft:player", "Pos[0]", "x1"), value("$x1 - $x0 >= 3.5")]),
]

main = "energy_bazooka_main"
second = "energy_bazooka_secondary"
ROWS[main] = [
    sc("block hit explodes without breaking blocks and throws 20 secondaries",
       clean(main, NS + second) + wall("glass") + [
           cmd("tick freeze"), shot(main), cmd("tick step 8"), wait(12), count(second, ">=10"),
           block_at(4, 1, 0, "minecraft:glass"), block_at(4, 0, 1, "minecraft:glass"), cmd("tick unfreeze"), wait(60)]),
    sc("entity hit explodes and throws secondaries", clean(main, NS + second, "minecraft:iron_golem") + [
        mob("iron_golem"), wait(5), data("minecraft:iron_golem", "Health", "h0"),
        cmd("tick freeze"), shot(main), cmd("tick step 7"), wait(11), count(second, ">=10"),
        cmd("tick unfreeze"), wait(30), data("minecraft:iron_golem", "Health", "h1"), value("$h0 - $h1 > 10")]),
]


# two obsidian walls, inner gap x 1..5; the shot turns at each and dies on the 4th hit (ricochet max 3)
cage = wall("obsidian", 0) + wall("obsidian", 6)
ROWS[second] = [
    sc("entity hit deals damage plus d6 and a blockless explosion", hit(second, damage=15) + lost(15, 50)),
    sc("block hit keeps blocks and bounces back", clean(second) + wall("glass", 4) + [
        shot(second, at=(1, 1, 0), motion=(0.25, 0, 0)), wait(20), count(second, "==1"),
        data(NS + second, "Motion[0]", "m"), value("$m < 0"), block_at(4, 1, 0, "minecraft:glass")]),
    (L3, "bounces three times and is gone on the fourth block hit", clean(second) + cage + [
        shot(second, at=(3, 1, 0)), wait(8), count(second, "==1"), wait(70), count(second, "==0")], A),
]

light = "blood_light_projectile"
ROWS[light] = [
    sc("block hit places blood light on the hit face", clean(light) + wall("obsidian") + [
        shot(light), wait(15), block_at(3, 1, 0, "blood_magic:blood_light")]),
    sc("entity hit deals 1 and places fire", hit(light) + lost(1, 3)
       + [{"expect_blocks": [2, 0, -1, 4, 3, 1, "minecraft:fire", ">=1"]}]),
]

met = "meteor"
REGION = [0, 34, 0, 10, 46, 10]


def fall(mid, checks, flags=""):
    return clean(met) + [
        {"setblock": [5, 40, 5, "minecraft:obsidian"]},
        shot(met, at=(5, 44, 5), motion=(0, -0.5, 0), more=",meteorID:%d%s" % (mid, flags)),
        wait(40), count(met, "==0", 80)
    ] + [{"expect_blocks": REGION + ["minecraft:" + b, n]} for b, n in checks]


METEORS = [
    ("nether star meteor fills radius 3 with stone and ores", 3,
     [("stone", ">=40"), ("diamond_ore", ">=8"), ("nether_quartz_ore", ">=20"), ("emerald_ore", ">=4")], ""),
    ("diamond meteor has radius 5", 0, [("stone", ">=100"), ("diamond_ore", ">=1")], ""),
    ("iron block meteor has radius 7", 2, [("stone", ">=100"), ("iron_ore", ">=1")], ""),
    ("tennebrae fills with obsidian", 3, [("obsidian", ">=40")], ",hasTennebrae:1b"),
    ("crystallos fills with ice", 3, [("ice", ">=40")], ",hasCrystallos:1b"),
    ("incendium fills with nether blocks", 3, [("netherrack", ">=5"), ("soul_sand", ">=5")], ",hasIncendium:1b"),
    ("terrae grows the radius by 1", 3, [("stone", ">=110")], ",hasTerrae:1b"),
    ("orbis terrae grows the radius by 2", 3, [("stone", ">=180")], ",hasOrbisTerrae:1b"),
]
ROWS[met] = [sc(t, fall(i, c, f), AIR_AREA) for t, i, c, f in METEORS]
ROWS[met].append(sc("an unknown meteorID places nothing", fall(99, []) + [block_at(5, 40, 5, "minecraft:obsidian")],
                    AIR_AREA))

QUIRKS = {
    "fire_projectile": ["Fire is set for 10*damage seconds, not ticks.", "Fire immune or fire resistant targets take 1."],
    "energy_blast_projectile": ["Also makes a 0.1 explosion, on blocks too."],
    "explosion_projectile": ["Blocks break only with causesEnvDamage."],
    "holy_projectile": ["Undead take double damage."],
    "wind_gust_projectile": ["No damage; sets the target's motion, motionY 1.5."],
    "ice_projectile": ["Fire immune targets take double and stronger slowness."],
    "water_projectile": ["Fire immune targets take double and Drowning II."],
    "teleport_projectile": ["isEntityTeleport moves the shooter, else the target goes to a random spot within 32."],
    "energy_bazooka_secondary": ["Bounces off blocks; dies when the bounce count exceeds 3 (the 4th hit).",
                                 "Hitting its shooter after 3 ticks deals 1."],
    "meteor": ["An ID past the list does nothing."],
}

SPECS = {}
for name, rows in ROWS.items():
    more = ",meteorID:99" if name == met else ""
    fields = {"size": [0.5, 0.5], "attributes_values": {}, "quirks": QUIRKS.get(name, [])}
    SPECS[name] = {"kind": "entities", "fields": fields, "scen": fly(name, more) + rows}

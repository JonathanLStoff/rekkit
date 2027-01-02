"""RustBM explosive carts from the Java. cart(k) builds one item contract from a KINDS-shaped dict.

KINDS keys: id (short kind name), name (English), fuse (the kind's own fuse in ticks; a cart uses max(fuse, 60)),
radius (the kind's blast radius in blocks), sprite (icon drawn), recipe (the explosive block above the minecart),
area ([w, d] of the blast scenario), setup (steps before priming), checks (steps after the blast),
effect (scenario name text for the blast).
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
SPRITE = "/gui/items.png#135"  # the game's own minecart icon: the cart item sets no sheet and one icon for all damage values
RAIL = [2, 1, 2]


def cmd(text):
    return {"command": text}


def at(x, y, z, block):
    return {"setblock": [x, y, z, block]}


def cart_count(n):
    return {"expect_entity": ["minecraft:minecart", n], "radius": 12}


def block_is(pos, regex):
    return {"expect_block": pos + [regex]}


def interact():
    return {"interact_entity": "minecraft:minecart"}


def pig(x, extra=""):
    return [cmd("kill @e[type=minecraft:pig]"), {"summon": "minecraft:pig", "at": [x, 1, 2], "nbt": extra or "{NoAI:1b}"}]


def place(item):
    return [cmd("tick rate 20"), cmd("kill @e[type=minecraft:minecart]"), {"setblock": [*RAIL, "minecraft:rail[shape=east_west]"]},
            {"use": item, "on": RAIL}, {"wait": 5}, cart_count("==1")]


PRIME = at(2, 1, 1, "minecraft:redstone_block")


def pig_hurt():
    return {"ctl": ["command", "execute unless entity @e[type=minecraft:pig,nbt={Health:10.0f},distance=..24]"],
            "at": [2, 1, 2], "expect": "Test passed"}


def pig_has(effect):
    return {"ctl": ["command", 'execute if entity @e[type=minecraft:pig,nbt={active_effects:[{id:"minecraft:%s"}]},distance=..24]' % effect],
            "at": [2, 1, 2], "expect": "Test passed"}


def pig_pos(name):
    return {"data": {"entity": "@e[type=minecraft:pig,limit=1]", "path": "Pos[0]"}, "save": name}


def push(x, expr):
    return dict(area=[20, 8], setup=pig(x, "{}") + [{"wait": 1}, pig_pos("a")],
                checks=[pig_pos("b"), {"expect_value": expr}])


def scenario(kid, title, level, covers, steps, area=None):
    s = {"name": "%s: %s" % (kid, title), "for": [kid], "level": level, "covers": covers, "steps": steps}
    if area:
        s["area"] = area
    return s


def cart(k):
    kind, fuse = k["id"], max(k["fuse"], 60)
    kid = kind + "_minecart"
    item = "rustbm:" + kid
    facts = ("cart fuse %d ticks (the larger of the kind's %d and 60), blast radius %s" % (fuse, k["fuse"], k["radius"]))
    wait_gone = [{"wait": fuse + 20}, cart_count("==0")]
    S = lambda title, level, covers, steps, area=None: scenario(kid, title, level, covers, steps, area)
    dispense = [cmd("kill @e[type=minecraft:minecart]"), at(2, 1, 2, "minecraft:rail"),
                at(2, 1, 1, "minecraft:dispenser[facing=south]"), {"insert": [2, 1, 1, item, 1]},
                at(1, 1, 1, "minecraft:redstone_block"), {"wait": 10}, cart_count("==1"),
                {"expect_container": [2, 1, 1, item, "==0"]},
                cmd("kill @e[type=minecraft:minecart]"), {"remove": [1, 1, 1]}]
    scenarios = [
        S("the item exists, one to a slot", 1, ["item %s, base texture 135" % kid],
          [{"give": item, "count": 2}, {"expect_item": [item, "==2"]}, {"expect_slot": [0, item, "==1"]}]),
        S("placing it on a rail makes one cart, one item each", 1,
          ["placement: placed on a rail as an EChe minecart at block centre; the item is one stack unit (max stack 1)"],
          place(item) + [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=minecraft:minecart,dx=0,dy=0,dz=0]"],
                          "at": RAIL, "expect": "Test passed"}, cmd("kill @e[type=minecraft:minecart]")]),
        S("using it on a rail uses up the item, and a dispenser places it too", 2,
          ["item use: right click on a rail places the cart; the item is used up",
           "placed on rails or dispensed as an EChe of kind " + kind],
          [cmd("gamemode survival")] + place(item) + [{"expect_item": [item, "==0"]}, cmd("gamemode creative")] + dispense),
        S("a dispenser places it on the rail ahead or one below, with no ban check", 6,
          ["automation and sides: a dispenser places it (rail check, drop one block when the front is air over a rail); no ban check"],
          dispense + [at(4, 1, 2, "minecraft:rail"), at(4, 2, 1, "minecraft:dispenser[facing=south]"), {"insert": [4, 2, 1, item, 1]},
                      at(3, 2, 1, "minecraft:redstone_block"), {"wait": 20}, cart_count("==1"),
                      {"expect_entity": ["minecraft:item", "==0"], "radius": 8}, cmd("kill @e[type=minecraft:minecart]")], [8, 6]),
        S("only a powered plain rail primes it, and it burns %d ticks" % fuse, 3,
          ["block function: the cart is a vanilla minecart that primes when on a powered TNT or rail block; primed it burns the fuse and explodes"],
          place(item) + [{"wait": fuse + 20}, cart_count("==1"), PRIME, {"wait": fuse - 20}, cart_count("==1"),
                         {"wait": 40}, cart_count("==0"),
                         {"remove": [2, 1, 1]}, at(2, 1, 2, "minecraft:powered_rail[shape=east_west]"),
                         {"give": item, "count": 1}, {"use": item, "on": RAIL}, at(2, 1, 1, "minecraft:redstone_block"),
                         {"wait": fuse + 20}, cart_count("==1"), cmd("kill @e[type=minecraft:minecart]")], k.get("area")),
        S("flint and steel primes it; breaking an unprimed one drops the item", 4,
          ["interaction: flint and steel on the cart primes it; breaking it while unprimed drops the item"],
          place(item) + [cmd("gamemode survival"), cmd("damage @e[type=minecraft:minecart,limit=1] 100 minecraft:player_attack by @s"),
                         {"wait": 2}, cart_count("==0"),
                         {"ctl": ["command", 'execute if entity @e[type=minecraft:item,nbt={Item:{id:"%s"}},distance=..6]' % item],
                          "at": RAIL, "expect": "Test passed"},
                         cmd("kill @e[type=minecraft:item]"), cmd("gamemode creative"),
                         {"give": item, "count": 1}, {"use": item, "on": RAIL}, {"hold": "minecraft:flint_and_steel"},
                         interact(), {"wait": fuse - 20}, cart_count("==1"), {"wait": 40}, cart_count("==0")], k.get("area")),
        S(k["effect"], 3, ["all mods together: the cart ignores the minecart ban (kept quirk); the blast uses the kind's radius"],
          [cmd("difficulty normal")] + k.get("setup", []) + [{"ctl": ["command", "rustbm ban {x} {y} {z} {x} {y} {z} minecart"], "at": RAIL}]
          + place(item) + [PRIME] + wait_gone + k["checks"]
          + [{"ctl": ["command", "rustbm unban {x} {y} {z} {x} {y} {z} minecart"], "at": RAIL}, cmd("kill @e[type=minecraft:pig]")],
          k.get("area")),
        S("crafted from its explosive over a minecart", 4, ["crafted as rcp-%s-minecart" % kind],
          [at(2, 1, 1, "minecraft:crafting_table"), {"give": k["recipe"], "count": 1}, {"give": "minecraft:minecart", "count": 1},
           {"interact": [2, 1, 1]}, {"wait": 5}, {"click_slot": 0}, {"click_slot": 302}, {"click_slot": 1}, {"click_slot": 305},
           {"click_slot": 300, "shift": True}, {"wait": 5}, {"expect_item": [item, "==1"]}]),
    ]
    if k.get("big"):
        # far-reaching blasts go off only in the effect scenario; elsewhere the kind is switched off
        for sc in scenarios:
            if sc["level"] in (3, 4) and sc["name"] != "%s: %s" % (kid, k["effect"]) and not sc["name"].endswith("over a minecart"):
                sc["steps"] = ([cmd("rustbm disable %s_explosives" % kind)] + sc["steps"]
                               + [cmd("rustbm enable %s_explosives" % kind)])
    scenarios.append(S("a placed cart is still of its kind after a chunk reload", 5,
                       ["persistence: kind saved as haoMa, fuse as yinXin, primed as isPrimed"],
                       place(item) + [{"reload_chunk": True}, cart_count("==1"), cmd("gamemode survival"),
                                      cmd("damage @e[type=minecraft:minecart,limit=1] 100 minecraft:player_attack by @s"), {"wait": 2},
                                      {"ctl": ["command", 'execute if entity @e[type=minecraft:item,nbt={Item:{id:"%s"}},distance=..6]' % item],
                                       "at": RAIL, "expect": "Test passed"},
                                      cmd("kill @e[type=minecraft:item]"), cmd("gamemode creative")]))
    return {"id": kid, "name": k["name"], "java": "ItChe", "sprite": k["sprite"], "max_stack": 1,
            "durability": None,
            "use": "right-click a rail (any kind of rail) to place the cart; the item is used up. " + facts,
            "scenarios": scenarios}


def K(kid, name, fuse, radius, effect, **kw):
    return dict(id=kid, name=name, fuse=fuse, radius=radius, sprite=SPRITE, recipe="rustbm:%s_explosives" % kid,
                effect=effect, **kw)


DIRT_GONE = [block_is([3, 1, 2], "air"), block_is([9, 1, 2], "dirt")]
DIRT = [at(3, 1, 2, "minecraft:dirt"), at(9, 1, 2, "minecraft:dirt")]
SHARDS = dict(area=[14, 14], setup=[at(2, 1, 4, "minecraft:dirt")] + pig(4), checks=[pig_hurt(), block_is([2, 1, 4], "dirt")])

KINDS = [
    K("condensed", "Condensed minecart", 1, 2, "the blast breaks dirt beside it and not far off", area=[14, 8], setup=DIRT, checks=DIRT_GONE),
    K("shrapnel", "Shrapnel minecart", 100, 20, "its shards hurt a mob and break no blocks", **SHARDS),
    K("incendiary", "Incendiary minecart", 100, 14, "the blast sets the floor alight", area=[14, 14],
      checks=[{"expect_blocks": [-2, 1, -2, 11, 3, 11, "minecraft:fire", ">=3"]},
              cmd("gamerule fire_tick false"), {"command": "kill @e[type=minecraft:item]"}]),
    K("chemical", "Chemical minecart", 100, 14, "the gas gives a mob nausea, hunger and weakness", area=[14, 8], setup=pig(8),
      checks=[pig_has("nausea"), pig_has("hunger"), pig_has("weakness")]),
    K("anvil", "Anvil minecart", 100, 20, "its anvil shards hurt a mob and break no blocks", **SHARDS),
    K("repulsive", "Repulsive minecart", 120, 16, "the blast throws a mob away", **push(5, "$b > $a + 2")),
    K("attractive", "Attractive minecart", 120, 16, "the blast pulls a mob toward it", **push(10, "$b < $a - 1")),
    K("fragmentation", "Fragmentation minecart", 100, 20, "its exploding shards hurt a mob and break the floor", big=True, area=[20, 20],
      setup=[{"build": [[x, 0, z, "minecraft:dirt"] for x in range(5) for z in range(5)]}] + pig(5),
      checks=[{"wait": 60}, pig_hurt(), {"expect_blocks": [0, 0, 0, 4, 0, 4, "minecraft:dirt", "<25"]}]),
    K("contagious", "Contagious minecart", 100, 20, "the virus turns a pig into a zombified piglin and poisons a cow", area=[14, 8],
      setup=pig(8) + [cmd("kill @e[type=minecraft:cow]"), {"summon": "minecraft:cow", "at": [9, 1, 3], "nbt": "{NoAI:1b}"}],
      checks=[{"expect_entity": ["minecraft:pig", "==0"], "radius": 16},
              {"expect_entity": ["minecraft:zombified_piglin", ">=1"], "radius": 16}]
      + [{"ctl": ["command", 'execute if entity @e[type=minecraft:cow,nbt={active_effects:[{id:"minecraft:%s"}]},distance=..24]' % e],
          "at": RAIL, "expect": "Test passed"} for e in ("blindness", "hunger", "weakness")]
      + [cmd("kill @e[type=minecraft:cow]"), cmd("kill @e[type=minecraft:zombified_piglin]")]),
    K("sonic", "Sonic minecart", 100, 8, "the sonic wave flings a mob into the air", big=True, area=[20, 20],
      setup=pig(6, "{}") + [{"wait": 10}, {"data": {"entity": "@e[type=minecraft:pig,limit=1]", "path": "Pos[1]"}, "save": "a"}],
      checks=[{"data": {"entity": "@e[type=minecraft:pig,limit=1]", "path": "Pos[1]"}, "save": "b"},
              {"expect_value": "$b > $a + 3"}, {"wait": 60}]),
    K("breaching", "Breaching minecart", 10, 6, "the blasts dig straight down and not sideways", area=[14, 8],
      setup=[at(2, -4, 2, "minecraft:dirt"), at(9, 0, 2, "minecraft:dirt")],
      checks=[block_is([2, -4, 2], "air"), block_is([9, 0, 2], "dirt")]),
    K("rejuvenation", "Rejuvenation minecart", 100, 16, "its chunk is generated anew, taking the rail with it", big=True,
      checks=[{"wait": 40}, block_is(RAIL, "minecraft:(air|grass_block|dirt|stone|water|sand|bedrock)")]),
    K("thermobaric", "Thermobaric minecart", 120, 20, "it kills a mob and then removes the blocks around", big=True, area=[24, 24],
      setup=[at(8, 1, 2, "minecraft:dirt")] + pig(6),
      checks=[{"wait": 80}, {"expect_entity": ["minecraft:pig", "==0"], "radius": 16}, block_is([8, 1, 2], "air")]),
]


def entity():
    eid = "explosive_minecart"
    c, r = "rustbm:condensed_minecart", "rustbm:repulsive_minecart"
    S = lambda title, level, covers, steps: scenario(eid, title, level, covers, steps)
    lit = [{"hold": "minecraft:flint_and_steel"}, interact()]
    return {
        "id": eid, "name": "Explosive minecart", "java": "EChe", "kind": "entity",
        "size": [0.98, 0.7], "tracking": {"range": 50, "update": 4},
        "notes": "A vanilla minecart body that shows the explosive block of its kind and flashes white while primed; it cannot be ridden. "
                 "Primed by flint and steel (not worn) or by standing on a plain rail that gets redstone power; powered and detector rails do not count. "
                 "Fuse max(kind fuse, 60) ticks, exploding on the tick after it runs out, with smoke meanwhile. Hitting or colliding never sets it off. "
                 "Broken unprimed it drops its cart item; broken primed it drops nothing and does not explode. No ban check; a switched-off kind makes no blast. "
                 "A defuser unprimes it and resets the fuse to the kind's own.",
        "scenarios": [
            S("a placed cart is a minecart entity one block wide", 1, ["placement and hitbox: a vanilla minecart body with the EChe kind data"],
              place(c) + [{"ctl": ["command", "execute positioned {x} {y} {z} if entity @e[type=minecraft:minecart,dx=0,dy=0,dz=0]"],
                           "at": RAIL, "expect": "Test passed"}, cmd("kill @e[type=minecraft:minecart]")]),
            S("a kind with a shorter fuse still burns 60 ticks and a longer one keeps its own", 3,
              ["block function: primed fuse counts down from max(kind fuse, 60), then explodes"],
              place(c) + lit + [{"wait": 30}, cart_count("==1"), {"wait": 50}, cart_count("==0")]
              + place(r) + lit + [{"wait": 90}, cart_count("==1"), {"wait": 50}, cart_count("==0")]),
            S("flint and steel primes it", 4, ["interaction: flint and steel primes it"],
              place(c) + [{"wait": 80}, cart_count("==1")] + lit + [{"wait": 80}, cart_count("==0")]),
            S("a hit does not set it off, lighting it does", 3, ["explodes when it hits or is lit"],
              place(c) + [cmd("damage @e[type=minecraft:minecart,limit=1] 1 minecraft:generic"), {"wait": 80}, cart_count("==1")]
              + lit + [{"wait": 80}, cart_count("==0")]),
            S("kind and primed fuse survive a chunk reload", 5, ["persistence: kind, fuse and primed state saved"],
              place(r) + lit + [{"wait": 20}, {"reload_chunk": True}, cart_count("==1"), {"wait": 140}, cart_count("==0")]),
            S("priming ignores a minecart ban", 2, ["all mods together: no ban check on priming (kept quirk)"],
              [{"ctl": ["command", "rustbm ban {x} {y} {z} {x} {y} {z} minecart"], "at": RAIL}] + place(c) + lit
              + [{"wait": 80}, cart_count("==0"), {"ctl": ["command", "rustbm unban {x} {y} {z} {x} {y} {z} minecart"], "at": RAIL}]),
        ],
    }


if __name__ == "__main__":
    for d in [cart(k) for k in KINDS] + [entity()]:
        with open(os.path.join(HERE, d["id"] + ".json"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(d, f, indent=2)
            f.write("\n")

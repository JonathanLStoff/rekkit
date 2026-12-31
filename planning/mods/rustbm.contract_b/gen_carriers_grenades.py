"""Writes the grenade items and the thrown grenade contract files (facts from the Java)."""
import json, os

HERE = os.path.dirname(os.path.abspath(__file__))
# kind: (damage value, fuse ticks before the blast = max(60, kind fuse), blast note)
KINDS = {
    "condensed": (0, 60, "kind fuse 1; breaks blocks by rays of strength 2 (not halved) and damages within 4 blocks, power 10"),
    "shrapnel": (1, 100, "kind fuse 100; 15 by 15 critical fragments from half a block higher"),
    "incendiary": (2, 100, "kind fuse 100; fire and lava melting within radius 7 (14 halved)"),
    "chemical": (3, 100, "kind fuse 100; living things within 7 (14 halved) get toxin 600 ticks, nausea, hunger, weakness 400 ticks"),
    "anvil": (4, 100, "kind fuse 100; 10 by 10 anvil fragments that deal 5 anvil damage to what they touch"),
    "repulsive": (5, 120, "kind fuse 120; breaks blocks like condensed, pushes entities within 20 away with (1-d/20)*3"),
    "attractive": (6, 120, "kind fuse 120; breaks blocks like condensed, pulls entities within 20 inward with d/20*4"),
}
BAN = "-30000000 -64 -30000000 30000000 319 30000000 grenade"
FLOOR = [2, 1, 1]


def ctl(cmd, at=FLOOR, expect="Test passed"):
    return {"ctl": ["command", cmd], "at": at, "expect": expect}


def sc(n, label, level, covers, steps, area=None):
    d = {"name": f"{n}: {label}", "for": [n], "level": level, "covers": covers, "steps": steps}
    if area:
        d["area"] = area
    return d


def thrown(expect="Test passed", r=20):
    return ctl(f"execute if entity @e[type=minecraft:item_display,tag=icbm_grenade,distance=..{r}]", expect=expect)


def throw_down(item):
    return [{"command": "tick rate 20"}, {"give": item, "count": 1}, {"hold": item},
            {"tp": [2, 1, 1]}, {"look": [0, 90]}, {"use_item": 0.1}]


def pig(at):
    return {"summon": "minecraft:pig", "at": at, "nbt": "{NoAI:1b,PersistenceRequired:1b}"}


def effect(kind):
    """(setup steps, check steps) for what the kind's blast does."""
    if kind == "condensed":
        return ([{"setblock": [3, 1, 1, "minecraft:glass"]}], [{"expect_block": [3, 1, 1, "air"]}])
    if kind in ("shrapnel", "anvil"):
        return ([pig([3, 1, 1])],
                [ctl("execute unless entity @e[type=minecraft:pig,nbt={Health:10.0f},distance=..8]")])
    if kind == "incendiary":
        return ([], [{"expect_blocks": [-2, 1, -2, 6, 3, 5, "minecraft:fire", ">=1"]}])
    if kind == "chemical":
        return ([pig([4, 1, 1])], [ctl(
            'execute if entity @e[type=minecraft:pig,distance=..8,nbt={active_effects:[{id:"minecraft:%s"}]}]' % e)
            for e in ("nausea", "hunger", "weakness")])
    stand = [2, 1, 4] if kind == "repulsive" else [2, 1, 9]
    # pushed: no longer by its spot; pulled: now near where the grenade lay
    check = (ctl("execute if entity @e[type=minecraft:armor_stand,distance=..1.5]", stand, "Test failed")
             if kind == "repulsive" else
             ctl("execute if entity @e[type=minecraft:armor_stand,distance=..6.5]"))
    return ([{"summon": "minecraft:armor_stand", "at": stand}], [check])


def grenade_item(kind):
    n = f"{kind}_grenade"
    item = f"rustbm:{n}"
    dmg, fuse, _ = KINDS[kind]
    setup, check = effect(kind)
    area = [8, 14] if kind in ("repulsive", "attractive") else [10, 8]
    use = "item use: right click throws a grenade of the kind (one item used unless creative); refused in a banned region with a chat message"
    scen = [
        sc(n, "stacks to 64", 1, ["placement: none (thrown); the item is a stack of 64 with the kind's icon",
                                   f"item {n}, base texture 64, stack 64"],
           [{"give": item, "count": 65}, {"expect_item": [item, "==65"]}, {"expect_slot": [0, item, "==64"]},
            {"expect_slot": [1, item, "==1"]}]),
        sc(n, "a throw uses one in survival", 2, [use, f"throws an EShouLiuDan of kind {kind}"],
           [{"command": "tick rate 20"}, {"command": "gamemode survival"}, {"give": item, "count": 2},
            {"hold": item}, {"look": [0, 0]}, {"use_item": 0.1}, {"expect_item": [item, "==1"]}, thrown(),
            {"command": "gamemode creative"}, {"wait": fuse + 40}], area),
        sc(n, "a ban refuses the throw", 2, [use],
           [{"command": "gamemode survival"}, {"command": f"rustbm ban {BAN}"}, {"give": item, "count": 2},
            {"hold": item}, {"use_item": 0.1}, {"expect_message": "banned in this region"},
            {"expect_item": [item, "==2"]}, thrown("Test failed"), {"command": f"rustbm unban {BAN}"},
            {"command": "gamemode creative"}]),
        sc(n, "goes off after its fuse with its own blast", 3,
           ["block function: the grenade flies, bounces and explodes after max(60, kind fuse) ticks with the kind's blast"],
           setup + throw_down(item) + [{"wait": fuse - 25}, thrown()] + [{"wait": 50}, thrown("Test failed")] + check,
           area),
        sc(n, "a dispenser fires it", 4,
           ["interaction: dispenser throws it forward with speed 0.5, inaccuracy 1.0 (no ban check)"],
           dispense(item) + [thrown(), {"wait": fuse + 40}], area),
        sc(n, "a dispenser is its one machine side", 6, ["automation and sides: a dispenser fires it; no other sides"],
           dispense(item) + [{"expect_container": [2, 1, 1, item, "==0"]}, thrown(), {"wait": fuse + 40}], area),
        sc(n, "a dropped item keeps its kind over a reload", 5,
           ["persistence: the kind is the item damage; a dropped grenade item keeps it"],
           [{"summon": "minecraft:item", "at": FLOOR, "nbt": '{Item:{id:"%s",count:1},PickupDelay:32767}' % item},
            {"wait": 5}, {"reload_chunk": True}, {"wait": 20},
            ctl('execute if entity @e[type=minecraft:item,distance=..4,nbt={Item:{id:"%s"}}]' % item)]),
        sc(n, "in a banned region it drops as an item", 2,
           ["all mods together: a grenade in a banned grenade region becomes an item (pickup delay 10) instead of flying"],
           [{"command": f"rustbm ban {BAN}"}] + dispense(item) + [
               {"wait": 5}, thrown("Test failed"),
               ctl('execute if entity @e[type=minecraft:item,distance=..12,nbt={Item:{id:"%s"}}]' % item),
               {"command": f"rustbm unban {BAN}"}], area),
        sc(n, "crafted from string over the explosive", 4, [f"crafted as rcp-{kind}-grenade"],
           [{"setblock": [1, 1, 1, "minecraft:crafting_table"]}, {"interact": [1, 1, 1]}, {"wait": 5},
            {"give": "minecraft:string", "count": 1}, {"give": f"rustbm:{kind}_explosives", "count": 1},
            {"click_slot": 0}, {"click_slot": 301}, {"click_slot": 1}, {"click_slot": 304}, {"wait": 5},
            {"click_slot": 300, "shift": True}, {"wait": 5}, {"expect_item": [item, "==1"]}]),
    ]
    return {"id": n, "name": f"{kind.capitalize()} grenade", "java": "ItShouLiuDan",
            "sprite": f"rustbm/textures/items.png#{64 + dmg}", "max_stack": 64, "durability": None,
            "use": "Right click throws one (not used up in creative); refused with a chat message where grenades are banned.",
            "scenarios": scen}


def dispense(item):
    return [{"command": "tick rate 20"}, {"setblock": [2, 1, 1, "minecraft:dispenser[facing=south]"]},
            {"insert": [2, 1, 1, item, 1]}, {"setblock": [1, 1, 1, "minecraft:redstone_block"]}, {"wait": 8}]


def grenade_entity():
    n = "grenade"
    item = "rustbm:condensed_grenade"
    glass, gone = effect("condensed")
    scen = [
        sc(n, "leaves the eye at 0.9 blocks a tick", 1,
           ["placement and hitbox: 0.25 x 0.3, thrown from the eye with speed 0.4 * 0.9, gravity 0.03 per tick"],
           [{"command": "tick rate 20"}, {"give": item, "count": 1}, {"hold": item}, {"tp": [2, 1, -1]},
            {"look": [0, -10]}, {"use_item": 0.1}, {"wait": 3},
            ctl("execute if entity @e[type=minecraft:item_display,tag=icbm_grenade,distance=2.5..20]", [2, 1, -1]),
            {"wait": 80}], [8, 20]),
        sc(n, "lies on the ground until its fuse ends", 3,
           ["block function: bounces on ground (velocity halved), explodes after max(60, kind fuse) ticks",
            "explodes its kind on landing"],
           glass + throw_down(item) + [{"wait": 35}, thrown(r=6), {"expect_block": [3, 1, 1, "glass"]},
                                       {"wait": 50}, thrown("Test failed")] + gone, [10, 8]),
        sc(n, "keeps its kind over a reload", 5, ["persistence: kind saved and synced"],
           [pig([4, 1, 1])] + throw_down("rustbm:chemical_grenade") + [
               {"wait": 30}, {"reload_chunk": True}, {"wait": 110},
               ctl('execute if entity @e[type=minecraft:pig,distance=..8,nbt={active_effects:[{id:"minecraft:nausea"}]}]')],
           [10, 8]),
        sc(n, "a banned region turns it into an item", 2, ["all mods together: a banned grenade region turns it into an item"],
           [{"command": f"rustbm ban {BAN}"}] + dispense(item) + [
               {"wait": 5}, thrown("Test failed"),
               ctl('execute if entity @e[type=minecraft:item,distance=..12,nbt={Item:{id:"%s"}}]' % item),
               {"command": f"rustbm unban {BAN}"}], [10, 8]),
    ]
    return {"id": n, "name": "Grenade", "java": "EShouLiuDan", "kind": "entity", "size": [0.25, 0.25],
            "tracking": {"range": 50, "update_interval": 5},
            "notes": "Thrown by hand 0.25 x 0.25 (0.25 x 0.3 from a dispenser or after loading) at 0.9 blocks a tick "
                     "(dispenser 0.5), gravity 0.03, drag 0.98 (0.8 in water), velocity halved each tick on the ground. "
                     "Goes off once older than max(60, kind fuse) ticks, not on impact. "
                     + " ".join(f"{k}: {v[1]} ticks, {v[2]}." for k, v in KINDS.items()),
            "scenarios": scen}


for data in [grenade_item(k) for k in KINDS] + [grenade_entity()]:
    with open(os.path.join(HERE, data["id"] + ".json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(data, f, indent=2)
        f.write("\n")

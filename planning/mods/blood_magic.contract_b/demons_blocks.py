"""SPECS of the demon blocks and the Demon Crystal (writer b), from the Java."""

M = "blood_magic:"
P = [1, 0, 2]  # where the block under test stands
GRUNT = M + "minor_demon_grunt"


def block(shape, faces, hardness, resistance, quirks, facing="none", gui=None):
    return {"shape": shape, "facing": facing, "faces": faces, "gui": gui, "energy": None,
            "hardness": hardness, "resistance": resistance, "quirks": quirks}


def ctl(cmd, expect, at=P):
    return {"ctl": ["command", "execute positioned {x} {y} {z} run " + cmd], "at": at, "expect": expect}


def dropped(item):
    return ctl('execute if entity @e[type=item,distance=..6,nbt={Item:{id:"%s"}}]' % item, "Test passed")


def clean():
    return {"command": "kill @e[type=!player,distance=..40]"}


def use(item, at):
    return {"use": item, "on": at}


def place(name):
    return [clean(), {"give": M + name}, use(M + name, [P[0], -1, P[2]]), {"wait": 5},
            {"expect_block": P + [M + name]}]


def holds(item, n):
    return {"expect_container": P + [item, n]}


def mine(item_block):
    return [{"command": "gamemode survival"}, {"give": "minecraft:iron_pickaxe"},
            {"hold": "minecraft:iron_pickaxe"}, {"break": P}, {"wait": 10}]


def pedestal_scen(name, l3):
    b = M + name
    put = [clean(), {"setblock": P + [b]}, {"give": "minecraft:diamond", "count": 3},
           use("minecraft:diamond", P), {"wait": 5}]
    return [
        (l3, "a held stack places one", put + [holds("minecraft:diamond", "==1"),
                                              {"expect_item": ["minecraft:diamond", "==2"]}]),
        (l3, "an empty hand takes it back", put + [{"interact": P}, {"wait": 5},
                                                  holds("minecraft:diamond", "==0"),
                                                  {"expect_item": ["minecraft:diamond", "==1"]}]),
        (l3, "a held item on a full one does nothing", put + [
            {"give": "minecraft:emerald", "count": 2}, use("minecraft:emerald", P), {"wait": 5},
            holds("minecraft:diamond", "==1"), holds("minecraft:emerald", "==0"),
            {"expect_item": ["minecraft:emerald", "==2"]}]),
        ("L5: ", "the held item drops when broken", put + [{"break": P}, {"wait": 10},
                                                          dropped("minecraft:diamond")]),
        ("L5: ", "drops itself when mined with a pickaxe",
         [clean(), {"setblock": P + [b]}] + mine(b) + [dropped(b)]),
    ]


PEDESTAL_QUIRKS = ["the outline says an empty hand places: the Java places ONE of a HELD stack (creative too), "
                   "an empty hand takes it back, a held item on a full one does nothing",
                   "not sneaking only; rock material, any pickaxe needed to drop the block"]


def socket(top):
    return {"top": "textures/blocks/%s.png" % top, "bottom": "textures/blocks/BloodSocket.png",
            "side": "textures/blocks/BloodSocket.png"}


L1P = "L1: "
L3P = "L3: "
grunt_at_portal = ctl("summon %s ~2 ~ ~1 {xCoord:{x},yCoord:{y},zCoord:{z},dropCrystal:0b}" % GRUNT, "Summoned")
grunts = {"expect_entity": [GRUNT, "==1"], "radius": 30}

portal_scen = [
    (L1P, "a TNT blast leaves it standing", [
        clean(), {"setblock": P + [M + "demon_portal"]},
        {"summon": "minecraft:tnt", "at": [2, 0, 2], "nbt": "{fuse:20}"}, {"wait": 60},
        {"expect_block": P + [M + "demon_portal"]}]),
    (L1P, "breaking it removes an enthralled grunt", [
        {"command": "difficulty normal"}, clean(), {"setblock": P + [M + "demon_portal"]},
        grunt_at_portal, {"wait": 20}, grunts, {"break": P}, {"wait": 30},
        {"expect_entity": [GRUNT, "==0"], "radius": 30}]),
    (L3P, "a click opens nothing and a held block is placed against it", place("demon_portal") + [
        {"interact": P}, {"wait": 10}, {"photo": "clicked"},
        {"give": "minecraft:cobblestone"}, use("minecraft:cobblestone", P), {"wait": 5},
        {"expect_blocks": [0, 0, 1, 2, 1, 3, "minecraft:cobblestone", "==1"]}]),
    (L3P, "dormant when placed by hand", [{"command": "tick rate 20"}, {"command": "difficulty normal"}]
        + place("demon_portal") + [
        {"wait": 300}, ctl("execute unless entity @e[type=!player,type=!item,distance=..30]", "Test passed")]),
]


def chest(x):
    return [x, 0, 2]


def stocked(*extra):
    return [clean(), {"setblock": P + [M + "demon_chest"]}, {"insert": P + ["minecraft:diamond", 5]},
            {"wait": 5}] + list(extra)


take = [{"interact": P}, {"wait": 10}, {"click_slot": 300, "shift": True}, {"wait": 5},
        {"expect_item": ["minecraft:diamond", "==5"]}]
items27 = ["minecraft:diamond"] * 26 + ["minecraft:emerald"]


def walk(name, act):
    portal, box = [0, 0, 2], [9, 0, 2]
    return ("L4: ", name, [
        {"command": "tick rate 20"}, {"command": "difficulty normal"}, clean(),
        {"setblock": portal + [M + "demon_portal"]}, {"setblock": box + [M + "demon_chest"]},
        ctl("data merge block ~9 ~ ~ {portalLocation:{xCoord:{x},yCoord:{y},zCoord:{z}}}",
            "Modified", portal),
        ctl("summon %s ~1 ~ ~ {xCoord:{x},yCoord:{y},zCoord:{z},dropCrystal:0b}" % GRUNT, "Summoned", portal),
        {"wait": 20}, ctl("execute unless entity @e[type=%s,distance=..3]" % GRUNT, "Test passed", box),
        {"tp": [9, 0, 0]}, act, {"wait": 160},
        ctl("execute if entity @e[type=%s,distance=..3]" % GRUNT, "Test passed", box),
    ], {"area": [13, 8]})


chest_scen = [
    ("L3: ", "27 slots hold and return items", [clean(), {"setblock": P + [M + "demon_chest"]}]
        + [{"insert": P + [i, 64]} for i in items27] + [
        {"wait": 5}, {"expect_container": P + ["minecraft:diamond", "==1664"]},
        {"expect_container": P + ["minecraft:emerald", "==64"]},
        {"interact": P}, {"wait": 10}, {"photo": "gui"}, {"click_slot": 326, "shift": True}, {"wait": 5},
        {"expect_item": ["minecraft:emerald", "==64"]}]),
    ("L3: ", "opens with a solid block above", stocked({"setblock": [1, 1, 2, "minecraft:stone"]}, *take)),
    ("L3: ", "drops its contents when broken", stocked(
        {"break": P}, {"wait": 10}, dropped("minecraft:diamond"))),
    ("L2: ", "three in a row place and stay separate", [clean(), {"give": M + "demon_chest", "count": 3}]
        + [use(M + "demon_chest", [x, -1, 2]) for x in (0, 1, 2)]
        + [{"wait": 5}, {"expect_blocks": [0, 0, 2, 2, 0, 2, M + "demon_chest", "==3"]},
           {"insert": chest(0) + ["minecraft:emerald", 1]}, {"insert": chest(1) + ["minecraft:diamond", 5]},
           {"wait": 5}, {"expect_container": chest(1) + ["minecraft:emerald", "==0"]},
           {"expect_container": chest(2) + ["minecraft:diamond", "==0"]},
           {"interact": chest(1)}, {"wait": 10}, {"photo": "single"},
           {"click_slot": 300, "shift": True}, {"wait": 5},
           {"expect_item": ["minecraft:diamond", "==5"]}, {"expect_item": ["minecraft:emerald", "==0"]}]),
    walk("opening it calls the portal's enthralled grunt", {"interact": [9, 0, 2]}),
    walk("breaking it calls the portal's enthralled grunt", {"break": [9, 0, 2]}),
]

C = M + "demon_crystal"
G = M + "lower_guardian"
crystal_scen = [
    ("L2: max", "does not stack", [{"give": C, "count": 2}, {"wait": 5},
                                   {"expect_slot": [0, C, "==1"]}, {"expect_slot": [1, C, "==1"]}]),
    ("L2: sprite", "sprite", [{"give": C}, {"hold": C}, {"wait": 20}, {"photo": "held"}]),
    ("L3: ", "a guardian's crystal spawns it again and is used up", [
        {"command": "difficulty normal"}, clean(), {"command": "gamemode survival"},
        {"summon": G, "at": [1, 0, 2], "nbt": "{dropCrystal:1b}"}, {"wait": 5},
        {"command": "kill @e[type=%s,distance=..10]" % G}, {"tp": [1, 0, 2]}, {"wait": 40},
        {"expect_item": [C, "==1"]}, {"hold": C}, {"look": [0, 90]}, {"use_item": 0.2}, {"wait": 10},
        {"expect_entity": [G, "==1"], "radius": 10}, {"expect_item": [C, "==0"]}]),
]

SPECS = {
    "arcane_pedestal": {"kind": "blocks", "fields": block(
        [3, 0, 3, 13, 9.6, 13], socket("ArcanePedestal"), 2.0, 3.0, PEDESTAL_QUIRKS),
        "scen": pedestal_scen("arcane_pedestal", "L3: ")},
    "arcane_plinth": {"kind": "blocks", "fields": block(
        [1, 0, 1, 15, 14, 15], socket("ArcanePlinth"), 2.0, 3.0, PEDESTAL_QUIRKS),
        "scen": pedestal_scen("arcane_plinth", "L3: ")},
    "demon_portal": {"kind": "blocks", "fields": block(
        "full", {"all": "textures/blocks/DemonPortal.png"}, 1000.0, 6000.0,
        ["resistance 6000 today (setResistance 10000 * 0.6)",
         "the click does nothing and passes; placed by hand it stays dormant (only start() arms it)",
         "mining it removes every enthralled hoard demon"]), "scen": portal_scen},
    "demon_chest": {"kind": "blocks", "fields": block(
        [1, 0, 1, 15, 14, 15], {"all": "minecraft:entity/chest/normal"}, 2.5, 2.5,
        ["drawn with the vanilla chest; never joins a double chest and a block above does not stop it opening",
         "canPlaceBlockAt is always true (the outline's unnamed func_149742_c)",
         "opening or breaking it sends enthralled demons without a target (within 50) to the chest"],
        facing="horizontal",
        gui={"size": [176, 168], "title": "Demon's Chest",
             "slots": [[8 + 18 * c, 18 + 18 * r] for r in range(3) for c in range(9)], "gauges": []}),
        "scen": chest_scen},
    "demon_crystal": {"kind": "items", "fields": {
        "sprite": "textures/items/DemonPlacer.png", "max_stack": 1, "durability": None,
        "use": "use on a block face spawns the demon named in the crystal",
        "quirks": ["a renamed crystal names the demon; used up outside creative",
                   "the demon is tamed if the crystal's owner is online"]}, "scen": crystal_scen},
}

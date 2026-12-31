from contract_scenarios import AREA
from contract_scenarios_tools import START, block, slot, with_data

ITEMS = ("minecraft:emerald", "minecraft:amethyst_shard")
TAGS = ("emerald", "amethyst")
OWNER_ID = with_data("personal_id_card", mffs_card="id", mffs_owner=1, mffs_name="Tester", mffs_rights=0)
BREAK = [{"ctl": ["command", "execute positioned {x} {y} {z} run tp @s ~ ~ ~6"], "at": [0, 0, 0], "expect": "(?i)teleported"}, {"wait": 5}, {"break": [0, 0, 0]}]
TNT = [{"ctl": ["command", "execute positioned {x} {y} {z} run summon minecraft:tnt ~1.5 ~0.5 ~0.5 {fuse:1}"]}]
GONE = {"expect_block": [0, 0, 0, "minecraft:air(\\[.*\\])?"]}
IC2 = ["inrustrialcraft_2"]


def drop(name, machine, slots, owned, how, mods=None, items=ITEMS, carry=()):
    tags = TAGS[: len(slots)]
    steps = START + [
        {"command": "gamemode survival @s"},
        {"command": "kill @e[type=minecraft:item]"},
        {"command": "scoreboard objectives add mffs_drop dummy"},
    ]
    steps += [{"command": f"scoreboard players set {tag} mffs_drop 0"} for tag in tags]
    steps.append(block((0, 0, 0), machine))
    if owned:
        steps.append({"command": f"give @s {OWNER_ID} 1"})
        steps.append({"ctl": ["command", 'data merge block {x} {y} {z} {"mffs_owner":"\\"1\\""}'], "at": [0, 0, 0], "expect": "(?i)modified"})
    steps += [slot((0, 0, 0), index, f"{item} 1") for index, item in zip(slots, items)]
    steps += [{"wait": 10}] + how + [{"wait": 20}]
    for item, tag in zip(items, tags):
        steps.append({"command": f"execute store result score {tag} mffs_drop run clear @s {item} 0"})
    for item, tag in zip(items, tags):
        steps.append({"command": f'execute as @e[type=minecraft:item,nbt={{Item:{{id:"{item}"}}}}] run scoreboard players add {tag} mffs_drop 1'})
    steps += [{"command": c} for c in carry]
    for tag in tags:
        steps.append({"ctl": ["command", f"scoreboard players get {tag} mffs_drop"], "save": {"name": f"{tag}n", "regex": "has (-?\\d+)"}})
        steps.append({"expect_value": f"${tag}n == 1"})
    steps.append(GONE)
    scenario = {"name": name, "level": 2, "covers": [], "steps": steps, "area": list(AREA)}
    if mods:
        scenario["with"] = mods
    return scenario


def pair(label, machine, slots, owned=False, mods=None, items=ITEMS, carry=()):
    return [
        drop(f"{label}: broken by a player drops each slot's item once", machine, slots, owned, BREAK, mods, items, carry),
        drop(f"{label}: blown up by TNT beside it drops each slot's item once", machine, slots, owned, TNT, mods, items),
    ]


DEF_CARD = with_data("security_link_card", mffs_card="link", mffs_link="1", mffs_rights="0")
DEF_DATA = 'data merge block {x} {y} {z} {"mrfs:id":"2","mrfs:stored":"1000000","mrfs:switch_mode":"2","mrfs:switch_value":"1"}'
DEF_SECURITY = 'data merge block {x} {y} {z} {"mrfs:id":"1","mffs_owner":"\\"1\\""}'
DEF_LINK = 'data merge block {x} {y} {z} {"mrfs:defence_mode":"%s","mrfs:link":"2"}'
DEF_STORED = [-2, 0, -2, "mrfs:stored"]


def defence_setup(mode, at=(3, 1, 3)):
    return [
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
        {"tp": list(at)},
        {"setblock": [0, 0, 0, "mrfs:defence_station"]},
        {"setblock": [0, -1, 0, "minecraft:redstone_block"]},
        {"setblock": [-2, 0, -2, "mrfs:capacitor"]},
        {"ctl": ["command", DEF_DATA], "at": [-2, 0, -2], "expect": "(?i)modified"},
        {"setblock": [-2, 0, 2, "mrfs:security_station"]},
        {"ctl": ["command", DEF_SECURITY], "at": [-2, 0, 2], "expect": "(?i)modified"},
        {"ctl": ["command", DEF_LINK % mode], "at": [0, 0, 0], "expect": "(?i)modified"},
        {"ctl": ["command", "item replace block {x} {y} {z} container.1 with " + DEF_CARD + " 1"], "at": [0, 0, 0], "expect": "(?i)replaced"},
    ]


def defence_scenario(name, covers, steps):
    return {"name": name, "level": 3, "covers": covers, "steps": steps}


def defence_scenarios():
    warn = defence_setup(0) + [
        {"wait": 40},
        {"expect_message": "(?i)warning"},
        {"wait": 60},
        {"expect_data": [0, 0, 0, r'mrfs:warned\D+\["[0-9]+"\]']},
    ]
    armed = defence_setup(1)
    expel = [
        {"command": "gamerule natural_health_regeneration false"},
        {"setblock": [3, 0, 3, "minecraft:stone"]},
        {"command": "attribute @s minecraft:max_health base set 100"},
        {"command": "effect give @s minecraft:instant_health 1 10"},
        {"command": "effect give @s minecraft:slow_falling 60 0"},
    ] + armed[:-1] + [
        {"wait": 10},
        {"state": "health", "save": "hp0"},
        armed[-1],
        {"wait": 40},
        {"state": "health", "save": "hp1"},
        {"expect_value": "$hp0 - $hp1 >= 20 && ($hp0 - $hp1) % 20 == 0"},
        {"command": "attribute @s minecraft:max_health base set 20"},
        {"command": "gamerule natural_health_regeneration true"},
    ]
    kill = defence_setup(3, at=(30, 1, 0)) + [
        {"data": DEF_STORED, "save": "e0"},
        {"summon": "minecraft:cow", "at": [2, 0, 0], "nbt": "{NoAI:1b}"},
        {"wait": 60},
        {"data": DEF_STORED, "save": "e1"},
        {"expect_value": "$e0 - $e1 == 10000"},
        {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:defence_mode":"2"}'], "at": [0, 0, 0], "expect": "(?i)modified"},
        {"tp": [3, 1, 3]},
        {"command": "give @s minecraft:iron_ingot 1"},
        {"data": DEF_STORED, "save": "e2"},
        {"ctl": ["command", "item replace block {x} {y} {z} container.5 with minecraft:iron_ingot 1"], "at": [0, 0, 0], "expect": "(?i)replaced"},
        {"wait": 40},
        {"data": DEF_STORED, "save": "e3"},
        {"expect_value": "$e2 - $e3 == 1000"},
    ]
    confiscate = defence_setup(2) + [
        {"ctl": ["command", "item replace block {x} {y} {z} container.5 with minecraft:iron_ingot 1"], "at": [0, 0, 0], "expect": "(?i)replaced"},
        {"command": "give @s minecraft:iron_ingot 2"},
        {"wait": 40},
        {"ctl": ["command", "execute if items block {x} {y} {z} container.15 minecraft:iron_ingot"], "at": [0, 0, 0], "expect": "(?i)Test passed"},
    ]
    confiscate += [
        {"ctl": ["command", "item replace block {x} {y} {z} container." + str(i) + " with minecraft:stone 64"], "at": [0, 0, 0], "expect": "(?i)replaced"}
        for i in range(15, 35)
    ]
    confiscate += [
        {"command": "clear @s"},
        {"command": "give @s minecraft:iron_ingot 2"},
        {"wait": 40},
        {"ctl": ["command", 'execute if entity @e[type=minecraft:item,nbt={Item:{id:"minecraft:iron_ingot"}},distance=..4]'], "at": [0, 0, 0], "expect": "(?i)Test passed"},
    ]
    return [
        defence_scenario("defence station: warns a player without Stay in Area once on entering info range", ["warns a player without Stay in Area once when they enter the info range"], warn),
        defence_scenario("defence station: mode 1 expels a stranger and deals 20 damage", ["action mode 0 informs in the action range with no damage; mode 1 expels and deals 20 damage; mode 2 confiscates listed goods; mode 3 kills any living entity; mode 4 kills hostile mobs only; mode 5 kills friendly mobs only"], expel),
        defence_scenario("defence station: a kill costs 10,000 FE and a confiscated stack 1,000 FE", ["a kill costs 10,000 FE and a confiscated stack costs 1,000 FE"], kill),
        defence_scenario("defence station: confiscated items go to its storage, overflow drops at the station", ["confiscated items go into its own storage, and any that do not fit are dropped at the station"], confiscate),
    ]


DROP_SCENARIOS = {
    "projector": pair("projector", "mrfs:projector[facing=north]", [0, 1]),
    "capacitor": pair("capacitor", "mrfs:capacitor[facing=north]", [0, 1]),
    "control_system": pair("control system", "mrfs:control_system[facing=north]", [0, 1], owned=True),
    "defence_station": pair("defence station", "mrfs:defence_station", [0, 1], owned=True) + defence_scenarios(),
    "security_station": pair("security station", "mrfs:security_station", [38, 39], items=("mrfs:blank_card", "minecraft:amethyst_shard"), carry=('execute if items entity @s container.* mrfs:blank_card run scoreboard players add emerald mffs_drop 1',)),
    "security_storage": pair("security storage", "mrfs:security_storage", [0, 1], owned=True),
    "extractor": pair("extractor", "mrfs:extractor[facing=north]", [0, 3]),
    "converter": pair("converter", "mrfs:converter", [0]),
}

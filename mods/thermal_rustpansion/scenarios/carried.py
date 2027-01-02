"""Behaviour of the carried items: the satchels (right click opens the contents saved in their custom data), the
capacitors (the sneak toggle, and the RF each active one pushes into the held item per tick), the igniter, chiller,
wrench, multimeter and florbs. Items with no hook at all are GAP lines in the report, not scenarios. Each scenario
checks a value that a missing behaviour leaves different: a menu slot, an energy number, a block id, a chat line."""

import json
import re

from gen_steps import became, put, test, wait
from scenarios.crafting import FEATURE_ENTRIES, craft, scenario

MOD = "thermal_rustpansion"
LEVEL = 2
TICKS = 60
SENDER = "hotbar.8"  # away from the held item, which `hold` selects in the first free slot
SATCHELS = ["basic", "hardened", "reinforced", "resonant", "creative"]
CAPACITORS = ["basic", "hardened", "reinforced", "resonant", "potato", "creative"]
IGNITER = f"{MOD}:igniter[custom_data={{energy:800}}]"
CHILLER = f"{MOD}:chiller[custom_data={{energy:800}}]"
WRENCH = f"{MOD}:wrench"
MULTIMETER = f"{MOD}:multimeter"
FLOOR = [0, -1, 0]  # an item used here acts as in the air
AT_POOL = [0, 60]  # from the top of the near wall, down into the pool
SURVIVAL = {"command": "gamemode survival"}  # creative pays no RF and wears nothing
CREATIVE_MODE = {"command": "gamemode creative"}
CREATIVE = f"{MOD}:capacitor_creative[custom_data={{energy:0,active:1}}]"
COAL = '[{\\"item\\":\\"minecraft:coal\\",\\"count\\":1,\\"damage\\":0}]'


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    for text in FEATURE_ENTRIES.get(item, []):
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def rates(tier):
    """(stores, accepts, sends) of a capacitor from its attribute text; accepts is 0 when it takes none."""
    text = attr(f"capacitor_{tier}", "stores ")
    accepts = re.search(r"accepts (\d+) RF", text)
    return (int(re.search(r"stores (\d+) RF", text).group(1)), int(accepts.group(1)) if accepts else 0,
            int(re.search(r"sends (\d+) RF", text).group(1)))


def capacitor(tier, energy=0, active=0):
    return f"{MOD}:capacitor_{tier}[custom_data={{energy:{energy},active:{active}}}]"


def source(item):
    return {"command": f"item replace entity @s {SENDER} with {item}"}


def read(where, regex):
    """What `data get entity @s` prints for SelectedItem or Inventory must match `regex`."""
    return {"ctl": ["command", f"data get entity @s {where}"], "expect": regex}


def shift(way):
    return {"key": "shift", "action": way}


def satchel(tier):
    item = f"satchel_{tier}"
    held = f'{MOD}:{item}[custom_data={{"{MOD}:satchel":"{COAL}"}}]'
    return test(f"{item} opens its inventory with its saved contents", LEVEL,
                attr(item, "right-click opens its inventory"),
                {"hold": held}, {"use": held, "on": FLOOR, "keep": True},
                {"expect_slot": [300, "minecraft:coal", ">=1"]})


def toggles(tier):
    held = capacitor(tier)
    return test(f"capacitor_{tier} turns on with sneak right-click", LEVEL,
                attr(f"capacitor_{tier}", "sneak right-click toggles"),
                {"hold": held}, shift("down"), {"use": held, "on": FLOOR, "keep": True}, shift("up"), wait(3),
                read("SelectedItem", r"active\W+1\D"))


def number(line, name, regex):
    return {"command": line, "save": {"name": name, "regex": regex}}


def moved(held, sender, rate, *after):
    """The held item gains `rate` RF a tick. Players tick on in a frozen world and between two steps, so the gain is
    measured against the game's own clock over a long wait; the readings are some ticks apart, hence the tenth of slack."""
    def reading(n):
        return [number("time query gametime", f"t{n}", r"(\d+)"),
                number("data get entity @s SelectedItem", f"e{n}", r"energy\W+(\d+)")]
    return [{"hold": held}, source(sender), wait(5), reading(0), wait(TICKS), reading(1),
            {"expect_value": f"$e1 - $e0 >= {rate} * ($t1 - $t0) * 0.9"},
            {"expect_value": f"$e1 - $e0 <= {rate} * ($t1 - $t0) * 1.1"}, *after]


def accepts(tier):
    _, accepted, _ = rates(tier)
    return test(f"capacitor_{tier} takes {accepted} RF a tick from a creative source", LEVEL,
                attr(f"capacitor_{tier}", "stores "), *moved(capacitor(tier), CREATIVE, min(accepted, 100000)))


def sends(tier):
    stores, _, sent = rates(tier)
    lost = [number("data get entity @s SelectedItem", "held", r"energy\W+(\d+)"),
            number("data get entity @s Inventory[{Slot:8b}]", "left", r"energy\W+(\d+)")]
    # The sender goes on giving between the two readings, so the sum may be a few ticks short, never over.
    return test(f"capacitor_{tier} sends {sent} RF a tick and loses it", LEVEL,
                attr(f"capacitor_{tier}", "stores "),
                *moved(capacitor("resonant"), capacitor(tier, stores, 1), sent, lost,
                       {"expect_value": f"$held + $left <= {stores}"}, {"expect_value": f"$held + $left >= {stores} - {sent} * 20"}))


def takes_none():
    return test("capacitor_potato takes no energy", LEVEL, attr("capacitor_potato", "stores "),
                {"hold": capacitor("potato")}, source(CREATIVE), wait(TICKS),
                read("SelectedItem", r"energy\W+0\D"))


def fills():
    """A creative source is never drained: a resonant capacitor takes its full accept rate every tick."""
    _, accepted, _ = rates("resonant")
    return test(f"capacitor_creative fills a resonant capacitor each tick", LEVEL,
                attr("capacitor_creative", "an unlimited RF source"),
                *moved(capacitor("resonant"), CREATIVE, accepted))


def ignites():
    return test("igniter sets fire to the air beside the block it aims at", LEVEL,
                attr("igniter", "range 32; lights a TNT"),
                put(0, 0, 0, "minecraft:stone"), {"hold": IGNITER}, {"use": IGNITER, "on": [0, 0, 0], "keep": True},
                wait(5), {"expect_blocks": [-1, 0, -1, 1, 2, 1, "minecraft:fire", ">=1"]})


def burns_snow():
    # The click passes over the layer and meets the north face of the stone behind it.
    return test("igniter sets fire in place of a snow layer and takes 400 RF for it", LEVEL,
                attr("igniter", "takes 400 RF"),
                {"command": "gamemode survival"},  # creative pays no RF
                put(0, 1, 0, "minecraft:stone"), put(0, 0, -1, "minecraft:stone"), put(0, 1, -1, "minecraft:snow"),
                {"hold": IGNITER}, {"use": IGNITER, "on": [0, 1, 0], "keep": True}, wait(5),
                became(0, 1, -1, "minecraft:fire"), {"ctl": ["inventory"], "expect": r"energy\W+400\b"})


def pool(x, fluid):
    """A walled source at [x, 0, 0]: a fluid cannot be clicked, so it is aimed at by the look ray (`AT_POOL`)."""
    walls = [put(x + dx, 0, dz, "minecraft:stone") for dx, dz in ((-1, 0), (1, 0), (0, -1), (0, 1))]
    return [*walls, put(x, 0, 0, fluid)]


def chills():
    return test("chiller turns a water source into ice and a lava source into obsidian", LEVEL,
                attr("chiller", "turns a water source"),
                pool(0, "minecraft:water"),
                {"hold": CHILLER}, {"tp": [0, 1, -1]}, wait(5), {"look": AT_POOL}, {"use_item": 0.2}, wait(5),
                became(0, 0, 0, "minecraft:ice"), put(0, 1, 0, "minecraft:air"), put(0, 0, 0, "minecraft:lava"), wait(5),
                {"look": AT_POOL}, {"use_item": 0.2}, wait(5), became(0, 0, 0, "minecraft:obsidian"))


def snows():
    return test("chiller places a snow layer beside a block it aims at", LEVEL,
                attr("chiller", "otherwise places a snow layer"),
                put(2, 0, 0, "minecraft:stone"), {"hold": CHILLER}, {"use": CHILLER, "on": [2, 0, 0], "keep": True},
                wait(5), {"expect_blocks": [1, 0, -1, 3, 1, 1, "minecraft:snow", ">=1"]})


def dismantles():
    return test("wrench sneak right-click dismantles a furnace", LEVEL,
                attr("wrench", "sneak right-click dismantles"),
                put(0, 0, 0, "furnace"), {"hold": WRENCH}, shift("down"),
                {"use": WRENCH, "on": [0, 0, 0], "keep": True}, shift("up"), wait(5),
                became(0, 0, 0, "minecraft:air"))


def reads():
    return test("multimeter prints a cell's block id and its RF to chat", LEVEL,
                attr("multimeter", "right-click an info block"),
                put(0, 0, 0, "cell_basic"), {"hold": MULTIMETER}, {"use": MULTIMETER, "on": [0, 0, 0], "keep": True},
                wait(5), {"expect_message": "cell_basic"}, {"expect_message": r"\d+ / \d+ RF"})


def florb(item, fluid, start):
    """A florb with its fluid in its NBT, thrown at the air: the fluid's source lands in the box round the patch."""
    held = f'{MOD}:{item}[custom_data={{"{MOD}:fluid":"{fluid}"}}]'
    return test(f"{item} lands {fluid} in the world", LEVEL, attr(item, start),
                {"hold": held}, {"use": held, "on": FLOOR, "keep": True}, wait(40),
                {"expect_blocks": [-12, -2, -12, 12, 6, 12, fluid, ">=1"]})


def secures(tier):
    item = f"satchel_{tier}"
    text = attr(item, "can be secured")
    theirs = f'{MOD}:{item}[custom_data={{"{MOD}:satchel":"{COAL}",owner:"1",owner_name:"Bob"}}]'
    mine = f'{MOD}:{item}[custom_data={{"{MOD}:satchel":"{COAL}"}}]'
    return [test(f"{item} refuses another player", LEVEL, text,
                 {"hold": theirs}, {"use": theirs, "on": FLOOR, "keep": True}, wait(5),
                 {"expect_message": "belongs to Bob"}, {"ctl": ["menu"], "expect": r"^(?!.*minecraft:coal)"}),
            test(f"{item} is secured and opens for its owner", LEVEL, text,
                 {"hold": mine}, shift("down"), {"use": mine, "on": FLOOR, "keep": True}, shift("up"), wait(5),
                 {"expect_message": "secured to you"}, read("SelectedItem", "owner_name"),
                 {"use": mine, "on": FLOOR, "keep": True}, {"expect_slot": [300, "minecraft:coal", ">=1"]})]


def grows(tier, base):
    """A content one longer than the tier's slots only loads, and shows its last slot, with the enchantment."""
    item = f"satchel_{tier}"
    contents = json.dumps([None] * base + [{"item": "minecraft:coal", "count": 1, "damage": 0}], separators=(",", ":"))
    held = f'{MOD}:{item}[custom_data={{"{MOD}:satchel":{json.dumps(contents)}}},enchantments={{"{MOD}:holding":1}}]'
    return test(f"{item} holds more with holding", LEVEL, attr(item, "inventory grows"),
                {"hold": held}, {"use": held, "on": FLOOR, "keep": True},
                {"expect_slot": [300 + base, "minecraft:coal", ">=1"]})


def glints(tier):
    item = f"satchel_{tier}"
    check = f"{MOD}:{item}[minecraft:enchantment_glint_override=true,!minecraft:max_damage]"
    return test(f"{item} glints and cannot be repaired", LEVEL, attr(item, "no repair"),
                {"hold": f"{MOD}:{item}"},
                {"ctl": ["command", f"execute if items entity @s weapon.mainhand {check}"], "expect": "Test passed"})


def bashes():
    held = f"{MOD}:battle_wrench"
    return test("battle_wrench hit wears it and turns the one hit", LEVEL, attr("battle_wrench", "hitting an entity"),
                {"summon": "minecraft:pig", "at": [0, 0, 1], "nbt": "{NoAI:1b,Rotation:[0f,0f]}"},
                {"hold": held}, SURVIVAL, {"attack": "minecraft:pig"}, wait(5),
                read("SelectedItem", r'damage\W+1\b'),
                {"ctl": ["command", "data get entity @e[type=minecraft:pig,limit=1,sort=nearest] Rotation[0]"],
                 "expect": r"90\.0f"}, CREATIVE_MODE)


def beside(kind, nbt):
    """One on top of the stone at [0, 0, 0] and one before it: the clicked face is one of the two."""
    return [put(0, 0, 0, "minecraft:stone"), {"summon": kind, "at": [0, 1, 0], "nbt": nbt},
            {"summon": kind, "at": [0, 0, -1], "nbt": nbt}]


def snuffs():
    return test("chiller puts out a burning pig beside its target", LEVEL, attr("chiller", "range 32; extinguishes"),
                beside("minecraft:pig", "{NoAI:1b,Fire:150s}"), {"hold": CHILLER},
                {"use": CHILLER, "on": [0, 0, 0], "keep": True}, wait(2),
                {"ctl": ["command", "execute if entity @e[type=minecraft:pig,distance=..4,nbt={Fire:0s}]"], "expect": "Test passed"})


def creepers():
    # The click must not land on the creeper: a quarter-size one under the ray, beside the north face it clicks.
    nbt = '{NoAI:1b,Fuse:20000s,attributes:[{id:"minecraft:scale",base:0.25d}]}'
    return test("igniter lights a creeper beside its target", LEVEL, attr("igniter", "ignites creepers"),
                {"command": "difficulty easy"},  # peaceful takes creepers away
                put(0, 1, 0, "minecraft:stone"), put(0, 0, -1, "minecraft:stone"),
                {"summon": "minecraft:creeper", "at": [0, 1, -1], "nbt": nbt}, {"hold": IGNITER},
                {"use": IGNITER, "on": [0, 1, 0], "keep": True}, wait(5),
                {"ctl": ["command", "execute if entity @e[type=minecraft:creeper,distance=..4,nbt={ignited:1b}]"],
                 "expect": "Test passed"}, {"command": "difficulty peaceful"})


def mines():
    """A wall far beyond arm's reach, with one bedrock in the 3x3: the rest goes. Every tick of the use after the
    first 20 costs 1 RF (`ItemMiner#onUsingTick`), so two seconds take some 20 to 30, and
    three times that at the suite's 60 ticks a second."""
    held = f"{MOD}:miner[custom_data={{energy:1000}}]"
    wall = [put(x, y, 30, "minecraft:bedrock" if (x, y) == (1, 2) else "minecraft:stone")
            for x in (-1, 0, 1) for y in (0, 1, 2)]

    def one(name, start):
        return test(name, LEVEL, attr("miner", start), wall, {"hold": held}, {"look": [0, 0]}, SURVIVAL,
                    {"use_item": 2}, wait(5), {"expect_blocks": [-1, 0, 30, 1, 2, 30, "minecraft:stone", "==0"]},
                    {"expect_blocks": [1, 2, 30, 1, 2, 30, "minecraft:bedrock", "==1"]},
                    read("SelectedItem", r"energy\W+(8[5-9]|9[0-8])[0-9]\b"), CREATIVE_MODE, area=[5, 5, 34])

    return [one("miner breaks a 3x3 patch for 1 RF", "hold right-click"),
            one("miner reaches far and skips bedrock", "the ray reaches")]


def debugs():
    held = f"{MOD}:debugger"
    return test("debugger prints a cell's readings to chat", LEVEL, attr("debugger", "right-click prints"),
                put(0, 0, 0, "cell_basic"), {"hold": held}, {"use": held, "on": [0, 0, 0], "keep": True}, wait(5),
                {"expect_message": "-Server-"}, {"expect_message": r"\d+ / \d+ RF"})


def debugs_nothing():
    """Sneaking: no reading. Then the same click standing prints one, so the first did reach the block."""
    held = f"{MOD}:debugger"
    click = {"use": held, "on": [0, 0, 0], "keep": True}
    return test("debugger prints nothing with sneak right-click", LEVEL, attr("debugger", "sneak right-click"),
                put(0, 0, 0, "cell_basic"), {"hold": held}, shift("down"), wait(3), click, shift("up"), wait(5),
                {"expect_message": r"(?s)^(?!.*-Server-)"}, click, wait(5), {"expect_message": "-Server-"})


def one_slot():
    """The creative satchel at holding 4: its saved coal is in its one slot, and it has no second."""
    held = f'{MOD}:satchel_creative[custom_data={{"{MOD}:satchel":"{COAL}"}}]'
    return test("satchel_creative takes holding and keeps its one slot", LEVEL, attr("satchel_creative", "takes the holding"),
                {"hold": held}, {"ctl": ["command", f"enchant @s {MOD}:holding 4"], "at": [0, 0, 0], "expect": "Applied"},
                {"use": held, "on": FLOOR, "keep": True}, {"expect_slot": [300, "minecraft:coal", ">=1"]},
                {"ctl": ["ui"], "expect": r'(?s)^(?!.*"slot-301").*"slot-300"'})


def pumps():
    """Crafted as the attribute says, then used: it fills a bucket from a water source for 200 RF."""
    held = f"{MOD}:pump[custom_data={{energy:1000}}]"
    return test("pump is crafted and fills a bucket", LEVEL, attr("pump", "crafted from"),
                craft(0, "pump"), {"tp": [3, 0, -2]}, pool(3, "minecraft:water"), {"hold": held}, source("minecraft:bucket"),
                SURVIVAL, {"look": [0, 18]}, {"use_item": 0.2}, wait(5),
                {"expect_item": ["minecraft:water_bucket", ">=1"]}, read("SelectedItem", r"energy\W+800\b"),
                CREATIVE_MODE)


def transfers():
    taker = f"{MOD}:transfuser"
    giver = f"{MOD}:transfuser[custom_data={{mode:1}}]"
    return [test("transfuser takes a creative cell's RF into a capacitor", LEVEL, attr("transfuser", "mode 0"),
                 put(0, 0, 0, "cell_creative"), {"hold": taker}, source(capacitor("resonant")),
                 {"use": taker, "on": [0, 0, 0], "keep": True}, wait(5),
                 read("Inventory", r"energy\W+32000\b")),
            test("transfuser gives a capacitor's RF to a cell", LEVEL, attr("transfuser", "mode 1"),
                 put(0, 0, 0, "cell_basic"), {"hold": giver}, source(capacitor("resonant", 100000)),
                 {"use": giver, "on": [0, 0, 0], "keep": True}, wait(5),
                 number(f'data get entity @s Inventory[{{id:"{MOD}:capacitor_resonant"}}]', "left", r"energy\W+(\d+)"),
                 {"expect_value": "$left < 100000"}, {"hold": MULTIMETER},
                 {"use": MULTIMETER, "on": [0, 0, 0], "keep": True}, wait(5),
                 {"expect_message": r"[1-9]\d* / \d+ RF"})]


SCENARIOS = {}


def add(item, *tests):
    SCENARIOS.setdefault(item, []).extend(tests)


for tier in SATCHELS:
    add(f"satchel_{tier}", satchel(tier))
for tier in CAPACITORS:
    add(f"capacitor_{tier}", toggles(tier))
for tier in ["basic", "hardened", "reinforced", "resonant"]:
    add(f"capacitor_{tier}", accepts(tier))
for tier in ["basic", "hardened", "reinforced", "resonant", "potato"]:
    add(f"capacitor_{tier}", sends(tier))
add("capacitor_potato", takes_none())
add("capacitor_creative", fills())
add("igniter", ignites(), burns_snow())
add("chiller", chills(), snows())
add("wrench", dismantles())
add("multimeter", reads(), scenario("multimeter", "crafted from", ["multimeter"]))
for tier in SATCHELS:
    add(f"satchel_{tier}", *secures(tier), glints(tier))
for tier, base in [("basic", 9), ("hardened", 18), ("reinforced", 27), ("resonant", 36)]:
    add(f"satchel_{tier}", grows(tier, base))
add("battle_wrench", bashes())
add("chiller", snuffs())
add("igniter", creepers())
add("miner", *mines())
add("debugger", debugs(), debugs_nothing())
add("satchel_creative", one_slot())
add("pump", pumps())
add("transfuser", *transfers())
add("florb", florb("florb", "minecraft:water", "stack size 16; right-click with a fluid"))
add("florb_magmatic", florb("florb_magmatic", "minecraft:lava", "right-click launches a florb carrying its fluid"))

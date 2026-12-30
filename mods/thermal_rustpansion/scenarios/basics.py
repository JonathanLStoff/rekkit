"""Plain facts of the materials and ores: the dye and dust tags a dust counts as, slag's uses, the pickaxe each ore needs, the
light of the ores, and sulfur dust that does not burn. Each scenario has the other outcome beside it where one exists: the
pickaxe one tier lower drops nothing, the coal dust beside the sulfur burns."""

from gen_steps import holds, items, put, test, wait
from scenarios.crafting import FEATURE_ENTRIES, craft

MOD = "thermal_rustpansion"
# The harvest level the attribute names -> the pickaxe of that level and the one below it.
PICKAXES = {"1": ("stone", "wooden"), "2": ("iron", "stone"), "3": ("diamond", "iron")}
SCENARIOS = {}


def add(item, start, *steps):
    """A scenario for the attribute of `item` that starts with `start`, at the attribute's own level."""
    level, text = next(t for t in FEATURE_ENTRIES[item] if t.split(": ", 1)[1].startswith(start)).split(": ", 1)
    SCENARIOS.setdefault(item, []).append(test(f"{item}: {text[:60]}", int(level[1:]), text, *steps))


def command(line, at=(0, 0, 0), expect="Test passed"):
    return {"ctl": ["command", line], "at": list(at), "expect": expect}


def tagged(item, start, tag):
    held = f"{MOD}:{item}"
    add(item, start, {"give": held, "count": 1}, {"hold": held},
        command(f"execute if items entity @s weapon.mainhand #{tag}"))


tagged("charcoal_dust", "counts as black dye", "c:dyes/black")
tagged("coal_dust", "counts as black dye", "c:dyes/black")
tagged("sulfur_dust", "counts as yellow dye", "c:dyes/yellow")
tagged("niter_dust", "counts as saltpeter", "c:dusts/saltpeter")

add("slag", "smelts into rockwool", put(0, 0, 0, "minecraft:furnace", Items=items(f"{MOD}:slag", "minecraft:coal")),
    wait(240), holds(0, 0, 0, f"{MOD}:rockwool_light_gray", "==1"))
add("slag", "an ingredient of fertilizer", craft(0, "fertilizer_8"))
add("rich_slag", "an ingredient of rich fertilizer", craft(0, "rich_fertilizer_8"))


for metal in ["tin", "silver", "lead", "nickel", "platinum", "mithril"]:
    ore = f"{metal}_ore"
    start = "mined with a pickaxe of harvest level "
    level = next(t for t in FEATURE_ENTRIES[ore] if start in t).split(start)[1][0]
    right, wrong = PICKAXES[level]
    add(ore, start, {"command": "kill @e[type=minecraft:item,distance=..8]"}, {"command": "gamemode survival"},
        put(0, 0, 0, f"{MOD}:{ore}"), {"hold": f"minecraft:{wrong}_pickaxe"}, {"break": [0, 0, 0]},
        command("execute if block {x} {y} {z} minecraft:air"),
        command(f'execute if entity @e[type=minecraft:item,distance=..8,nbt={{Item:{{id:"{MOD}:{ore}"}}}}]', expect="Test failed"),
        command(f"execute if items entity @s container.* {MOD}:{ore}", expect="Test failed"),
        put(0, 0, 0, f"{MOD}:{ore}"), {"hold": f"minecraft:{right}_pickaxe"}, {"break": [0, 0, 0]},
        {"tp": [0, 0, 0]}, wait(30),
        {"expect_item": [f"{MOD}:{ore}", "==1"]})

for ore, light in {"silver_ore": 4, "platinum_ore": 4, "mithril_ore": 8}.items():
    add(ore, "emits light", put(0, 0, 0, f"{MOD}:{ore}"), wait(5),
        {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [0, 0, 0], "expect": rf"block\W+{light}\b"})

# Both drops lie in the same fire: the coal dust is gone, the sulfur dust is not.
FIRE = [put(0, -1, 0, "minecraft:netherrack"), put(0, 0, 0, "minecraft:fire")]
NEAR = "@e[type=minecraft:item,distance=..8,nbt={Item:{id:\"%s\"}}]"
add("sulfur_dust", "its dropped item is immune to fire", FIRE,
    *[{"ctl": ["command", f'summon minecraft:item {{x}} {{y}} {{z}} {{Item:{{id:"{MOD}:{name}",count:1}},PickupDelay:32767s}}'],
       "at": [0, 0, 0]} for name in ("sulfur_dust", "coal_dust")],
    wait(100), command(f"execute if entity {NEAR % f'{MOD}:sulfur_dust'}"),
    command(f"execute if entity {NEAR % f'{MOD}:coal_dust'}", expect="Test failed"), {"command": "kill @e[type=minecraft:item,distance=..8]"})

"""The three lights: recipes and shapes, light by redstone mode, the wrench, the GUI (sneaking multimeter: a 176x100
screen, lights.rs) and what the item keeps. The illuminator's transposer recipe is checked elsewhere."""

from gen_steps import holds, items, put, saved, sees, test, wait
from scenarios.crafting import FEATURE_ENTRIES, attr, craft
from scenarios.linked import cmd

MOD = "thermal_rustpansion"
LIGHTS = ["illuminator", "lamp_lumium_radiant", "lamp_lumium"]
WRENCH = f"{MOD}:wrench"
MULTIMETER = f"{MOD}:multimeter"
CHEST = "minecraft:chest"
CRAFTER = "minecraft:crafter[orientation=down_north]"
POWER = "minecraft:redstone_block"
AIR = "minecraft:air"
SIZE = [176, 100]
# Screen points (lights.rs): the slider's last step, dim, reset, and the green and blue sliders' zero ends.
MODE_ON = [117, 32]
DIM = [39, 32]
RESET = [17, 32]
GREEN_0 = [64, 64]
BLUE_0 = [119, 64]
# (width, height, input style, count, output style)
RECIPES = [(2, 1, 0, 2, 1), (1, 1, 0, 2, 2), (1, 2, 2, 2, 3), (3, 1, 7, 3, 4),
           (1, 2, 0, 4, 5), (2, 1, 2, 2, 6), (1, 3, 0, 3, 7), (3, 1, 0, 6, 8)]


def styled(light, style):
    return f'{MOD}:{light}[minecraft:block_state={{style:"{style}"}}]' if style else f"{MOD}:{light}"


def state(light, key, value, at=(0, 0, 0)):
    return cmd(f"execute if block {{x}} {{y}} {{z}} {MOD}:{light}[{key}={value}]", at)


def emits(level):
    """The block light there, which `light` prints as a hex digit."""
    return [wait(5), {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [0, 0, 0],
                      "expect": rf"block\W+{level:x}\b"}]


def wrench():
    return [{"use": WRENCH, "on": [0, 0, 0], "face": "up"}, wait(5)]


def gui(*points):
    """Sneak-clicks the light at the origin with a multimeter, presses the points and closes."""
    clicks = [[{"click_at": at, "size": SIZE}, wait(5)] for at in points]
    return [{"key": "shift", "action": "down"}, wait(3), {"use": MULTIMETER, "on": [0, 0, 0]}, wait(5),
            {"key": "shift", "action": "up"}, wait(5), clicks, {"ctl": ["close"]}, wait(5)]


def shaped(x, light, width, height, source, count, style):
    """A crafter makes one style recipe and drops it in the chest under it."""
    extra = f',components:{{"minecraft:block_state":{{style:"{source}"}}}}' if source else ""
    slots = [f'{{Slot:{row * 3 + column}b,id:"{MOD}:{light}",count:1{extra}}}'
             for row in range(height) for column in range(width)]
    return [put(x, 0, 0, CHEST), put(x, 1, 0, CRAFTER, Items="[" + ",".join(slots) + "]"), wait(4),
            put(x + 1, 1, 0, POWER), wait(12), holds(x, 0, 0, f"{MOD}:{light}", f"=={count}"),
            sees(x, 0, 0, rf'style\W+{style}\b')]


def place(light, style, face, facing):
    """Places the light in `style` on the `face` of a stone block and checks its state."""
    step = {"north": (0, 0, -1), "up": (0, 1, 0), "down": (0, -1, 0)}[face]
    y = 3 if face == "down" else 0  # where the player sees that face from the floor
    at = [step[0], y + step[1], step[2]]
    return [put(*at, AIR), put(0, y, 0, "minecraft:stone"), {"use": styled(light, style), "on": [0, y, 0], "face": face},
            wait(5), state(light, "style", style, at), state(light, "facing", facing, at), put(*at, AIR)]


SCENARIOS = {}
for light in LIGHTS:
    block = f"{MOD}:{light}"
    found = SCENARIOS[light] = []

    def add(start, level, name, *steps):
        found.append(test(f"{light}: {name}", level, attr(light, start), *steps))

    def mode(number):
        """The lamp in this mode: on or off with a signal, the signal's strength, its inverse, never, always."""
        return [put(0, 0, 0, AIR), put(0, 0, 0, block, state=saved({"mode": number}))]

    if light != "illuminator":
        add("crafted from", 2, "four from its recipe", craft(0, light))
    add("crafted into eight", 2, "the style recipes",
        [shaped(3 * i, light, *recipe) for i, recipe in enumerate(RECIPES)])
    add("crafted into eight", 2, "each shape lies on the clicked face",
        [place(light, style, "up", "up") for style in range(1, 9)],
        place(light, 1, "north", "north"), place(light, 5, "north", "north"), place(light, 3, "down", "down"))
    add("gives light by its mode", 3, "the six modes against a signal",
        # Each mode is placed: on a slow machine one held click of the wrench steps twice.
        [put(x, -1, 0, "minecraft:stone") for x in (0, 1, 2)], put(1, 0, 0, AIR),
        mode(0), emits(0), mode(1), emits(15), mode(4), emits(0), mode(5), emits(15),  # no signal
        put(1, 0, 0, POWER), mode(0), emits(15), mode(1), emits(0), put(1, 0, 0, AIR), put(3, 0, 0, POWER),
        [put(x, 0, 0, "minecraft:redstone_wire[east=side,west=side]") for x in (2, 1)],
        mode(2), emits(14), mode(3), emits(1), mode(4), emits(0), mode(5), emits(15))
    add("a wrench steps", 3, "the full block's mode and the strip's turn",
        put(0, 0, 0, block), emits(0), wrench(), emits(15),
        put(0, 0, 0, f"{block}[style=4]"), wait(3), wrench(), state(light, "turned", "true"),
        wrench(), state(light, "turned", "false"))
    add("its GUI", 3, "mode, dim, colour and reset",
        put(0, 0, 0, block), emits(0), gui(MODE_ON), emits(15), gui(GREEN_0, BLUE_0), sees(0, 0, 0, r"16711680"),
        gui(RESET), sees(0, 0, 0, r"16777215"), gui(DIM), state(light, "level", 21), gui(DIM),
        state(light, "level", 15))
    add("a dimmed light", 3, "dim takes its light away",
        put(0, 0, 0, block), gui(MODE_ON), emits(15), gui(DIM), emits(0), gui(DIM), emits(15))
    kept = styled(light, 4)
    add("its shape, colour", 2, "a broken light keeps them and places them again",
        {"command": "kill @e[type=minecraft:item,distance=..8]"}, put(0, -1, 0, "minecraft:stone"),
        put(0, 0, 0, f"{block}[style=4]"), wait(3), gui(MODE_ON, GREEN_0, BLUE_0, DIM), {"command": "clear"},
        {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30),
        {"ctl": ["command", f'execute if items entity @s container.* {kept[:-1]},minecraft:custom_data]'],
         "at": [0, 0, 0], "expect": "Test passed"},
        {"tp": [0, 0, 2]}, wait(5), {"hold": block}, {"use": block, "on": [0, -1, 0], "face": "up"}, wait(5),
        state(light, "style", 4), state(light, "level", 21), sees(0, 0, 0, r"16711680"))
    found.append(test(f"{light}: keeps its shape and mode when its chunk reloads", 5, [],
                      put(0, -1, 0, "minecraft:stone"), put(0, 0, 0, block), wrench(), emits(15),  # off with a signal
                      {"reload_chunk": True}, emits(15), wrench(), emits(0)))  # the next mode: the signal's strength

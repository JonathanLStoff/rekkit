"""Makes ThaumRust 3's four glowing sprites.

    py -3 mods/thaumrust_3/art/textures/animated/bake.py

Each is written over the still sprite, where the models and renderers look for it.

The shapes are our own. Their light comes from a simulation whose random numbers are drawn
from a table that repeats every FRAMES ticks. Under a repeating input it settles into a
repeating state, so the last frame leads into the first exactly as any frame leads into the next.
"""
import json
import math
import random
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parents[3]
OUT = MOD / "content/assets/thaumrust_3/textures"
SIZE = 16
FRAMES = 128


def write_meta(name, frametime):
    meta = {"animation": {"frametime": frametime}}
    (OUT / f"{name}.png.mcmeta").write_text(json.dumps(meta, indent=2) + "\n", newline="\n")


# Our own veins in the infused stone, clear of its edges; 9 is brightest.
VEINS = """
................
................
...4......4.....
...5......5.....
....6....57.....
.4..695..8964...
..575.76.6..54..
.4.....587....4.
........6.......
...4....75......
..595..6..5.....
.4..6586...684..
....4.4....5964.
...4........5.5.
...........4....
................
"""
# Our own liquid in the essentia phial, inside the glass of art/textures/item/essentia_phial.pixels.
LIQUID = """
................
................
................
................
................
................
................
................
......8898......
......7887......
......8776......
......7876......
......6765......
................
................
................
"""


def facets(rows):
    """How bright each pixel may get, 0 to 1; nothing where the stone shows."""
    return [None if c == "." else int(c) / 9 for c in "".join(rows.split())]


def settle(step, state):
    """Runs whole loops until one ends in the state it began in; returns its brightness."""
    for _ in range(400):
        before = [list(part) for part in state]
        frames = [step(state, tick) for tick in range(FRAMES)]
        if all(abs(a - b) < 1e-9 for p, q in zip(before, state) for a, b in zip(p, q)):
            return frames
    raise SystemExit("the simulation did not settle into a loop")


def potion(seed):
    """Potion surface: random sparks in a hidden bottom row rise and fade."""
    rng = random.Random(seed)
    rows = SIZE + (SIZE >> 2)
    r = rng.random
    sparks = [[r() * r() * r() * 2.2 + r() * 0.1 + 0.2 for _ in range(SIZE)] for _ in range(FRAMES)]

    def step(state, tick):
        old = state[0]
        new = [0.0] * len(old)
        for x in range(SIZE):
            for y in range(rows):
                if y == rows - 1:
                    new[x + y * SIZE] = sparks[tick][x]
                    continue
                total = old[x + (y + 1) * SIZE] * 18
                for nx in range(max(x - 1, 0), min(x + 2, SIZE)):
                    total += old[nx + y * SIZE] + old[nx + (y + 1) * SIZE]
                new[x + y * SIZE] = total / (24 * 1.06)
        state[0] = new
        return [min(max(v * 1.8, 0.0), 1.0) for v in new[: SIZE * SIZE]]

    return settle(step, [[0.0] * (SIZE * rows)])


def heats_up(kicks):
    """Whether a pixel kicked at these ticks of every loop would gain heat for ever."""
    at = [tick for tick, kick in enumerate(kicks) if kick]
    gaps = [(b - a) % FRAMES or FRAMES for a, b in zip(at, at[1:] + at[:1])]
    return sum(1.5 * n - 0.03 * n * (n - 1) for n in gaps) >= 0 if gaps else False


def lava(seed):
    """Lava surface, also used for the infused ore: hot spots spread, glow and cool."""
    rng = random.Random(seed)
    cells = SIZE * SIZE
    kicks = None
    while kicks is None or any(heats_up([row[at] for row in kicks]) for at in range(cells)):
        kicks = [[rng.random() < 0.005 for _ in range(cells)] for _ in range(FRAMES)]
    sway = [int(math.sin(n * math.pi * 2 / 16) * 1.2) for n in range(SIZE)]

    def step(state, tick):
        glow, heat, rise = state
        new = [0.0] * cells
        for x in range(SIZE):
            for y in range(SIZE):
                at = x + y * SIZE
                total = 0.0
                for nx in range(x - 1, x + 2):
                    for ny in range(y - 1, y + 2):
                        total += glow[(nx + sway[y] & 15) + (ny + sway[x] & 15) * SIZE]
                x1, y1 = x + 1 & 15, (y + 1 & 15) * SIZE
                near = heat[at] + heat[x1 + y * SIZE] + heat[x1 + y1] + heat[x + y1]
                new[at] = total / 10 + near / 4 * 0.8
                heat[at] = max(heat[at] + rise[at] * 0.01, 0.0)
                # Far below zero only "still cooling" matters; the floor lets quiet pixels settle.
                rise[at] = 1.5 if kicks[tick][at] else max(rise[at] - 0.06, -100.0)
        state[0] = new
        return [min(max(v * 2.0, 0.0), 1.0) for v in new]

    return settle(step, [[0.0] * cells for _ in range(3)])


def bake(name, frames, shown, alpha):
    data = bytearray()
    for frame in frames:
        for value, on in zip(frame, shown):
            grey = int(value * 255)
            data += bytes((grey, grey, grey, alpha(value))) if on else bytes(4)
    image = Image.frombytes("RGBA", (SIZE, SIZE * len(frames)), bytes(data))
    image.save(OUT / f"{name}.png", optimize=True)
    write_meta(name, 1)


def drawn(name, frames, rows):
    """One of our own shapes, its light rising and falling with the simulation but never going out."""
    most = facets(rows)
    lit = [[(0.55 + 0.45 * v) * (m or 0) for v, m in zip(frame, most)] for frame in frames]
    bake(name, lit, [m is not None for m in most], lambda v: 255)


def main():
    drawn("item/essentia_phial_overlay", potion(177), LIQUID)
    drawn("block/infused_stone_overlay", lava(22), VEINS)
    bake("block/jar_liquid", lava(18), [True] * (SIZE * SIZE), lambda v: 255)
    bake("block/arcane_glow", lava(18), [True] * (SIZE * SIZE), lambda v: 255)


if __name__ == "__main__":
    main()

"""The worktable (TileWorktable, ContainerWorktable, GuiWorktable, RecipeMemory).
Run with `python mods/forestry/gen_worktable.py`."""

import json

from gen_lib import DATA, MOD, ROOT, art, block, blockstate, contract, cube, held, recipe, write
from gen_steps import holds, items, keeps, put, saved, sees, test, use, wait

N = "worktable"
FULL = f"{MOD}:{N}"
OUTLINE = json.loads((ROOT / "planning/mods/forestry.features.json").read_text(encoding="utf-8"))
ATTRIBUTES = [a.split(": ", 1) for a in next(e for e in OUTLINE["blocks"] if e["id"] == N)["attributes"]]
TURN = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}}

SIZE = [176, 218]
STORAGE = [[8 + k * 18, 90 + i * 18] for i in range(2) for k in range(9)]
# The middles of what the screen draws itself.
RESULT = [85, 46]
CELL = [19, 28]
MEMORY = [118, 28]
NEXT = [89, 60]
LOG, PLANKS, STICK = "minecraft:oak_log", "minecraft:oak_planks", "minecraft:stick"
CLEAR = {"command": "clear @a"}
OPEN = [{"interact": [0, 0, 0]}, wait(5)]
CLOSE = {"ctl": ["close"]}


def click(at, right=False):
    return [{"click_at": at, "size": SIZE, **({"right": True} if right else {})}, wait(5)]


def slot(n, **more):
    """A click on a slot: 0.. the player's, 300.. the block's."""
    return [{"click_slot": n, **more}, wait(5)]


def has(n, item, count):
    return {"expect_slot": [n, item, count]}


def proves(title, index, *steps):
    level, text = ATTRIBUTES[index]
    return test(title, int(level[1:]), text, *steps)


def grid(item=None):
    return [item or "", *[""] * 8]


def memo(made, last_used=1, locked=False, of=None):
    return {"grid": grid(of or made), "output": [made, 1], "locked": locked, "last_used": last_used}


def state(cell=None, product=None, memory=()):
    return saved({"grid": grid(cell), "product": product, "memory": list(memory)})


def scenarios():
    planks = state(LOG, [PLANKS, 4])
    remembered = state(memory=[{**memo(PLANKS, of=LOG), "output": [PLANKS, 4]}])
    # Full: the oldest is locked, so the second oldest goes.
    others = [f"minecraft:{n}" for n in
              ("granite", "diorite", "andesite", "stone", "dirt", "gravel", "sand", "clay", "glass")]
    full = [memo(made, i + 1, locked=i == 0) for i, made in enumerate(others)]
    kept = state(LOG, [PLANKS, 4], [memo("minecraft:granite", 7, locked=True)])
    return [
        proves("the worktable is placed by its item", 0, put(0, 0, 0, "minecraft:stone"), use(FULL, 0, 0, 0), wait(5),
               {"expect_blocks": [-1, 0, -1, 1, 1, 1, FULL, "==1"]}),
        proves("the worktable crafts from its own storage", 1, CLEAR, put(0, 0, 0, N, Items=items((LOG, 2)), state=planks),
               OPEN, click(RESULT), slot(1), has(1, PLANKS, "==4"), CLOSE, holds(0, 0, 0, LOG, "==1")),
        proves("the worktable leaves the player's inventory alone", 1, CLEAR, {"give": LOG}, wait(5), put(0, 0, 0, N),
               OPEN, slot(0), click(CELL), slot(0), click(RESULT), slot(1), has(1, PLANKS, "==0"), has(0, LOG, "==1"),
               CLOSE, sees(0, 0, 0, r"oak_log")),
        proves("the worktable replaces its oldest unlocked recipe", 2, CLEAR,
               put(0, 0, 0, N, Items=items((LOG, 1)), state=state(LOG, [PLANKS, 4], full)), OPEN, click(RESULT), slot(1),
               CLOSE, sees(0, 0, 0, r"granite\W+1\W+locked\W+true"), sees(0, 0, 0, r"granite[^}]*\}[^}]*andesite"),
               sees(0, 0, 0, r"glass[^}]*\}[^}]*oak_planks")),
        proves("the worktable recalls a recipe on the left button and locks it on the right", 2, CLEAR,
               put(0, 0, 0, N, Items=items((LOG, 1)), state=remembered), OPEN, click(MEMORY),
               sees(0, 0, 0, r"oak_log[^}]*product\W+minecraft:oak_planks\W+4"), click(MEMORY, right=True),
               sees(0, 0, 0, r"locked\W+true"), click(RESULT), slot(1), has(1, PLANKS, "==4"), CLOSE),
        # shortcut: only the one-output half, until the engine can list every result of a grid
        proves("the worktable offers no other output for a grid with one", 3, CLEAR,
               put(0, 0, 0, N, Items=items((LOG, 1)), state=planks), OPEN, click(NEXT), click(RESULT), slot(1),
               has(1, PLANKS, "==4"), CLOSE),
        keeps("its storage, grid and recipe memory", put(0, 0, 0, N, Items=items((STICK, 3)), state=kept),
              seen=[r"oak_log", r"granite[^}]*locked\W+true", r"minecraft:stick"])
        | {"covers": [ATTRIBUTES[4][1]]},
        proves("hoppers neither fill nor empty the worktable", 5, put(0, 1, 0, N, Items=items((LOG, 1))),
               put(0, 0, 0, "minecraft:hopper"), put(0, 2, 0, "minecraft:hopper", Items=items(STICK)), wait(40),
               holds(0, 1, 0, LOG, "==1"), holds(0, 1, 0, STICK, "==0"), holds(0, 2, 0, STICK, "==1"),
               holds(0, 0, 0, LOG, "==0")),
    ]


def main():
    names = ("bottom", "top", "back", "front", "side")
    faces = {face: art(f"{N}.{i}", f"{N}.{i}") for i, face in enumerate(names)}
    art("worktable2", "worktable2", kind="gui")
    art("slots/locked", "locked", kind="item")
    block(N, "Worktable", 1.5, tool="pickaxe", sounds="minecraft:iron_block", template="minecraft:stone",
          states={"facing": {"type": "enum", "values": list(TURN)}}, default={"facing": "north"})
    # BlockForestry sets no harvest level: a pickaxe only mines it faster.
    path = DATA / f"horizon/block/{N}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["requires_tool"] = False
    write(path, data)
    held(N, f"block/{N}")
    cube(N, {"down": f"{N}.0", "up": f"{N}.1", "south": f"{N}.2", "north": f"{N}.3", "side": f"{N}.4"})
    blockstate(N, {f"facing={side}": (N, turn) for side, turn in TURN.items()})
    write(DATA / f"horizon/menu/{N}.json", {"slots": len(STORAGE), "data_slots": 24})
    recipe(N, ["B", "W", "C"], {"B": "minecraft:book", "W": "minecraft:crafting_table", "C": "#c:chests/wooden"})
    contract(N, scenarios(), shape="full", facing="horizontal", faces=faces,
             gui={"size": SIZE, "title": "Worktable", "slots": STORAGE, "gauges": []}, energy=None)


if __name__ == "__main__":
    main()

"""Equivalent Rust 2's 17 blocks: data, contracts, blockstates and models. Names, hardness, light, faces and
sprites come from planning/mods/equivalent_rust_2.parts/map_blocks.features.json; slots, shapes, states and
drops from devices.md, devices_2.md and devices_3.md. Run: python mods/equivalent_rust_2/gen_blocks.py"""

import json

from gen_lib import ASSETS, DATA, DISPLAY, MOD, ROOT, SIDES, TURN, block, blockstate, contract, cube, held, merge
from gen_lib import scenario, unfolded, write

MAP = json.loads((ROOT / "planning/mods/equivalent_rust_2.parts/map_blocks.features.json").read_text(encoding="utf-8"))
TURNS = "minecraft:white_glazed_terracotta"  # the template that turns its north side to the player
CUBE = (0, 0, 0, 16, 16, 16)
FACING = {"horizontal": ["north", "south", "west", "east"], "none": [], "all": ["down", "north", "south", "west", "east"]}
TORCH = {"down": (6.4, 0, 6.4, 9.6, 9.6, 9.6), "west": (0, 3.2, 5.6, 4.8, 12.8, 10.4),
         "east": (11.2, 3.2, 5.6, 16, 12.8, 10.4), "north": (5.6, 3.2, 0, 10.4, 12.8, 4.8),
         "south": (5.6, 3.2, 11.2, 10.4, 12.8, 16)}  # BlockEETorch#a(box) by the side it is attached to
PEDESTAL = [(3.2, 0, 3.2, 12.8, 2.4, 12.8), (6.4, 2.4, 6.4, 9.6, 10.4, 9.6), (4.8, 10.4, 4.8, 11.2, 11.2, 11.2)]
CHEST = [(1, 0, 1, 15, 10, 15), (1, 10, 1, 15, 15, 15)]  # the body and the lid of a vanilla single chest


def tile(n):
    return f"block_{n:03d}"


def slots(*groups):
    return [list(s) for g in groups for s in g]


def gui(size, *groups):
    """A GUI's slots in index order; size None where the notes do not give it."""
    return {**({"size": list(size)} if size else {}), "slots": slots(*groups)}


# Slot positions from the containers (devices.md, devices_2.md): index order, as the container numbers them.
COLLECTOR = gui(None, [(124, 58)], [(20 + m * 18, 8 + n * 18) for n in range(4) for m in range(2)], [(124, 13), (153, 36)])
COLLECTOR2 = gui((200, 165), [(140, 58)], [(18 + m * 18, 8 + n * 18) for m in range(3) for n in range(4)], [(140, 13), (169, 36)])
COLLECTOR3 = gui((218, 165), [(158, 58)], [(18 + m * 18, 8 + n * 18) for m in range(4) for n in range(4)], [(158, 13), (187, 36)])
RELAY = gui((175, 176), [(67, 43)], [(27 + m * 18, 17 + n * 18) for m in range(2) for n in range(3)], [(127, 43)])
RELAY2 = gui((193, 182), [(84, 44)], [(26 + m * 18, 18 + n * 18) for m in range(3) for n in range(4)], [(144, 44)])
RELAY3 = gui((212, 194), [(104, 58)], [(28 + m * 18, 18 + n * 18) for m in range(4) for n in range(5)], [(164, 58)])
DM_FURNACE = gui((178, 165), [(49, 53), (49, 17)], [(13 + m * 18, 8 + n * 18) for m in range(2) for n in range(4)],
                 [(109, 35)], [(131 + o * 18, 8 + p * 18) for o in range(2) for p in range(4)])
RM_FURNACE = gui((209, 165), [(65, 53), (65, 17)], [(11 + m * 18, 8 + n * 18) for m in range(3) for n in range(4)],
                 [(125, 35)], [(147 + o * 18, 8 + p * 18) for o in range(3) for p in range(4)])
CONDENSER = gui((255, 233), [(12, 6)], [(12 + b * 18, 26 + a * 18) for a in range(7) for b in range(13)])
ALCH_CHEST = gui((255, 230), [(12 + i * 18, 5 + j * 18) for j in range(8) for i in range(13)])  # 104 shown of 113

# id -> what its contract and blockstate need beyond the map. light: an int, or (on, off) for a boolean state.
SPECS = {
    "energy_collector_mk1": {"facing": "horizontal", "gui": COLLECTOR},
    "energy_collector_mk2": {"facing": "horizontal", "gui": COLLECTOR2},
    "energy_collector_mk3": {"facing": "horizontal", "gui": COLLECTOR3},
    "dark_matter_furnace": {"facing": "horizontal", "flag": "lit", "light": (15, 0), "gui": DM_FURNACE},
    "red_matter_furnace": {"facing": "horizontal", "flag": "lit", "light": (15, 0), "gui": RM_FURNACE},
    "antimatter_relay_mk1": {"facing": "horizontal", "gui": RELAY},
    "antimatter_relay_mk2": {"facing": "horizontal", "gui": RELAY2},
    "antimatter_relay_mk3": {"facing": "horizontal", "gui": RELAY3},
    "dark_matter_block": {"facing": "none"},
    "red_matter_block": {"facing": "none"},
    "nova_catalyst": {"facing": "none"},
    "nova_cataclysm": {"facing": "none"},
    "alchemical_chest": {"facing": "horizontal", "kind": "chest", "flag": "interdicting", "light": (15, 0),
                         "gui": ALCH_CHEST},
    "energy_condenser": {"facing": "horizontal", "kind": "chest", "gui": CONDENSER},
    "transmutation_tablet": {"facing": "none", "kind": "tablet"},
    "interdiction_torch": {"facing": "all", "kind": "torch", "light": 15, "tool": False},
    "dark_matter_pedestal": {"facing": "horizontal", "kind": "pedestal", "flag": "burning", "light": (15, 0)},
}


def chest_box(frm, to, u, v, w, h, d, skip_top=False):
    """A box of the 64x64 chest sheet (y down): the UV of each side, scaled to 16. `skip_top` leaves out the
    top row of the sides, which the lid covers."""
    uv = {"east": [u, v + d, u + d, v + d + h], "north": [u + d, v + d, u + d + w, v + d + h],
          "west": [u + d + w, v + d, u + 2 * d + w, v + d + h],
          "south": [u + 2 * d + w, v + d, u + 2 * d + 2 * w, v + d + h],
          "up": [u + d + w, v + d, u + d, v], "down": [u + d + 2 * w, v, u + d + w, v + d]}
    if skip_top:
        for side in ("east", "north", "west", "south"):
            uv[side][1] += 1
    return {"from": list(frm), "to": list(to),
            "faces": {s: {"texture": "#chest", "uv": [c * 0.25 for c in uv[s]]} for s in uv}}


def chest_model(name, texture):
    """A vanilla single chest on the 64x64 entity sheet (alchchest.png and condenser.png are both 64x64): body,
    lid and the lock on the north face, the front the block turns to the player."""
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"chest": f"{MOD}:entity/{texture}", "particle": f"{MOD}:entity/{texture}"}, "display": DISPLAY,
        "elements": [chest_box((1, 0, 1), (15, 9, 15), 0, 19, 14, 10, 14, skip_top=True),
                     chest_box((1, 9, 1), (15, 14, 15), 0, 0, 14, 5, 14),
                     chest_box((7, 7, 0), (9, 11, 1), 0, 0, 2, 4, 1)]})


def pedestal_uv(box):
    """The part of the sprite each face of a box stands on, as gen_lib.cube has it (box in 16ths)."""
    x1, y1, z1, x2, y2, z2 = box
    return {"down": [x1, 16 - z2, x2, 16 - z1], "up": [x1, z1, x2, z2], "north": [16 - x2, 16 - y2, 16 - x1, 16 - y1],
            "south": [x1, 16 - y2, x2, 16 - y1], "west": [z1, 16 - y2, z2, 16 - y1], "east": [16 - z2, 16 - y2, 16 - z1, 16 - y1]}


def pedestal_model(name, n):
    elements = [{"from": list(box[:3]), "to": list(box[3:]),
                 "faces": {s: {"texture": "#all", "uv": uv} for s, uv in pedestal_uv(box).items()}} for box in PEDESTAL]
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"all": f"{MOD}:block/{tile(n)}", "particle": f"{MOD}:block/{tile(n)}"}, "display": DISPLAY,
        "elements": elements})


def variants(name, facing, flag, models):
    """Every combination of the facing and the light flag, with the turn of the facing."""
    out = {}
    for f in FACING[facing] or [None]:
        for on in ([False, True] if flag else [None]):
            parts = ([f"facing={f}"] if f else []) + ([f"{flag}={str(on).lower()}"] if flag else [])
            turn = TURN[f] if facing == "horizontal" else {}
            out[",".join(parts)] = (models(f), turn)
    return out


def build(entry, spec):
    name, title = entry["id"], entry["name"]
    hardness = entry["hardness"] or 0.0  # the interdiction torch's is NOT READ: 0 as a vanilla torch
    kind, facing, flag = spec.get("kind", "cube"), spec["facing"], spec.get("flag")
    numbers = {s: int(v.rsplit("#", 1)[1]) for s, v in entry["faces"].items()}
    light = spec.get("light", entry.get("light"))
    dynamic = isinstance(light, tuple)
    states, default = {}, {}
    if FACING[facing]:
        states["facing"] = {"type": "enum", "values": sorted(FACING[facing])}
        default["facing"] = "down" if facing == "all" else "north"
    if flag:
        states[flag], default[flag] = {"type": "boolean"}, False
    props = {"light": light[1], "dynamic_light": True} if dynamic else {"light": light}
    if spec.get("tool", True) and hardness > 0:
        tool = "pickaxe"
    else:
        tool = None
    block(name, title, hardness, tool=tool, drops=spec.get("drops"), sounds="minecraft:stone",
          template=TURNS if facing == "horizontal" else "minecraft:stone", states=states or None,
          default=default or None, **props)
    if dynamic:
        merge(DATA / f"horizon/block/{name}.json", lambda d: d.update(
            state_light={"property": flag, "values": {"true": light[0], "false": light[1]}}))
    shape = "full"
    if kind == "torch":
        merge(DATA / f"horizon/block/{name}.json", lambda d: d.update(
            collision_shapes={"default": []},
            shapes={"properties": ["facing"], "values": {f: [[c / 16 for c in box]] for f, box in TORCH.items()}}))
        for f, box in TORCH.items():
            cube(f"{name}/{f}", {"all": tile(numbers["down"])}, box=box, cutout=True)
        shape = list(TORCH["down"])  # the default state, as /setblock places it
    elif kind == "chest":
        chest_model(name, "alchchest" if name == "alchemical_chest" else "condenser")
        shape = "full"  # BlockEEChest sets no bounds: the full cube
    elif kind == "pedestal":
        pedestal_model(name, numbers["up"])
        merge(DATA / f"horizon/block/{name}.json", lambda d: d.update(
            shapes={"default": [[c / 16 for c in box] for box in PEDESTAL]}))
        shape = [f(c) for f, c in zip((min,) * 3 + (max,) * 3, zip(*PEDESTAL))]  # the contract takes one box: the outline round all three
    elif kind == "tablet":
        cube(name, {s: tile(n) for s, n in numbers.items()}, box=(0, 0, 0, 16, 3.2, 16))
        # BlockEEDevice's constructor: setBlockBounds(0, 0, 0, 1, 0.2, 1)
        merge(DATA / f"horizon/block/{name}.json", lambda d: d.update(shapes={"default": [[0, 0, 0, 1, 0.2, 1]]}))
        shape = [0, 0, 0, 16, 3.2, 16]
    else:
        cube(name, {s: tile(n) for s, n in numbers.items()})
    flag_name = flag or ""
    blockstate(name, variants(name, facing, flag_name, (lambda f: f"{name}/{f}") if kind == "torch"
                              else (lambda f: name)))
    held(name, f"block/{name}/down" if kind == "torch" else f"block/{name}")
    level_one = scenario(f"{title} is placed with its shape", 1, "keeps its shape",
                         [{"setblock": [0, 0, 0, f"{MOD}:{name}"]}, {"wait": 5},
                          {"expect_block": [0, 0, 0, f"{MOD}:{name}"]}])
    contract(name, [level_one], shape=shape, facing=facing, faces=entry["faces"],
             gui=spec.get("gui") or None, light=light)


def main():
    by_id = {entry["id"]: entry for entry in MAP["blocks"]}
    for name, spec in SPECS.items():
        build(by_id[name], spec)
    print(f"{len(SPECS)} blocks")


if __name__ == "__main__":
    main()

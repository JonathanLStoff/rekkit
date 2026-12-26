"""Every cable (BlockCable, TileEntityCable, RenderBlockCable): sprite = type * 16 + colour, as thick as
getCableThickness. Black is the colour of a cable nobody painted: it joins every other."""

from itertools import product

from gen_lib import ASSETS, DATA, DISPLAY, MOD, SIDES, block, contract, held, merge, write

SHEET = "ic2/sprites/block_cable.png"
# In the order of dye damage, which is the order of the sprites.
DYES = ("black", "red", "green", "brown", "blue", "purple", "cyan", "light_gray", "gray", "pink", "lime", "yellow",
        "light_blue", "magenta", "orange", "white")
# Name: title, type, thickness, whether a painter colours it.
CABLES = {
    "insulated_copper_cable": ("Copper Cable", 0, 6, True),
    "uninsulated_copper_cable": ("Uninsulated Copper Cable", 1, 4, False),
    "gold_cable": ("Gold Cable", 2, 3, False),
    "insulated_gold_cable": ("Insulated Gold Cable", 3, 5, True),
    "double_insulated_gold_cable": ("2xIns. Gold Cable", 4, 6, True),
    "hv_cable": ("HV Cable", 5, 6, False),
    "insulated_hv_cable": ("Insulated HV Cable", 6, 8, True),
    "double_insulated_hv_cable": ("2xIns. HV Cable", 7, 10, True),
    "quadruple_insulated_hv_cable": ("4xIns. HV Cable", 8, 12, True),
    "glass_fibre_cable": ("Glass Fibre Cable", 9, 4, True),
    "ultra_low_current_cable": ("Ultra-Low-Current Cable", 10, 5, False),
    "eu_detector_cable": ("EU-Detector Cable", 11, 8, False),
    "eu_splitter_cable": ("EU-Splitter Cable", 12, 8, False),
}
SWITCHES = ("eu_detector_cable", "eu_splitter_cable")
ON_OFF = {"type": "boolean"}


def boxes(thickness):
    """The middle, and the arm to each side, in pixels."""
    low, high = (16 - thickness) / 2, (16 + thickness) / 2
    out = {"middle": [low, low, low, high, high, high]}
    for i, side in enumerate(SIDES):
        axis, box = (1, 1, 2, 2, 0, 0)[i], [low, low, low, high, high, high]
        box[axis], box[axis + 3] = (0, low) if i % 2 == 0 else (high, 16)
        out[side] = box
    return out


def element(box, skip=()):
    """Each side shows the part of the sprite where it stands."""
    x1, y1, z1, x2, y2, z2 = box
    uv = {"down": [x1, 16 - z2, x2, 16 - z1], "up": [x1, z1, x2, z2],
          "north": [16 - x2, 16 - y2, 16 - x1, 16 - y1], "south": [x1, 16 - y2, x2, 16 - y1],
          "west": [z1, 16 - y2, z2, 16 - y1], "east": [16 - z2, 16 - y2, 16 - z1, 16 - y1]}
    at = {"down": y1 == 0, "up": y2 == 16, "north": z1 == 0, "south": z2 == 16, "west": x1 == 0, "east": x2 == 16}
    return {"from": box[:3], "to": box[3:], "faces": {
        s: {"texture": "#cable", "uv": uv[s], **({"cullface": s} if at[s] else {})} for s in SIDES if s not in skip}}


def templates(thickness):
    opposite = dict(zip(SIDES, ("up", "down", "south", "north", "east", "west")))
    for part, box in boxes(thickness).items():
        write(ASSETS / f"models/block/cable/{thickness}_{part}.json", {
            "render_type": "minecraft:cutout", "textures": {"particle": "#cable"},
            "elements": [element(box, () if part == "middle" else (opposite[part],))]})


def cable(name, title, kind, thickness, painted):
    looks = {"": kind * 16}
    states, default = {side: ON_OFF for side in SIDES}, {side: False for side in SIDES}
    if painted:
        states["color"], default["color"] = {"type": "enum", "values": list(DYES)}, "black"
        looks = {("color", dye): kind * 16 + n for n, dye in enumerate(DYES)}
    elif name in SWITCHES:
        states["active"], default["active"] = ON_OFF, False
        looks = {("active", str(bool(on)).lower()): kind * 16 + on for on in (0, 1)}
    parts = []
    for look, sprite in looks.items():
        when = dict([look]) if look else {}
        for part in ("middle", *SIDES):
            model = f"block/cable/{name}/{sprite}_{part}"
            write(ASSETS / f"models/{model}.json", {"parent": f"{MOD}:block/cable/{thickness}_{part}",
                                                    "textures": {"cable": f"{MOD}:block/block_cable_{sprite:03d}"}})
            asks = {**when, **({} if part == "middle" else {part: "true"})}
            parts.append({**({"when": asks} if asks else {}), "apply": {"model": f"{MOD}:{model}"}})
    write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
    # ItemCable's own sprites: item_0.png 112 and on.
    write(ASSETS / f"models/item/{name}.json", {
        "parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/item_{112 + kind:03d}"}})
    held(name, f"item/{name}")
    block(name, title, 0.2, template="minecraft:glass", sounds="minecraft:white_wool", states=states, default=default)
    size = boxes(thickness)
    part = lambda key: [v / 16 for v in size[key]]
    shapes = {"properties": list(SIDES), "values": {
        ",".join(str(on).lower() for on in joined): [part("middle"), *(part(s) for s, on in zip(SIDES, joined) if on)]
        for joined in product((False, True), repeat=6)}}
    merge(DATA / f"horizon/block/{name}.json", lambda data: data.update(shapes=shapes))
    contract(name, [], shape=size["middle"], facing="none", faces={"all": f"{SHEET}#{kind * 16}"}, gui=None,
             energy={"role": "conductor"})


def main():
    for thickness in sorted({row[2] for row in CABLES.values()}):
        templates(thickness)
    for name, row in CABLES.items():
        cable(name, *row)


if __name__ == "__main__":
    main()

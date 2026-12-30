"""The switched-on look of the toggle sigils: the glyph of each sigil's own texture, lit; plus its item model files.

Run from the repository root: python mods/blood_magic/art/gen_sigils_active.py
"""
import json
from pathlib import Path

from PIL import Image

ASSETS = Path(__file__).resolve().parents[1] / "content/assets/blood_magic"
# Each sigil's glyph colour while on.
LIT = {
    "sigil_of_elemental_affinity": (222, 226, 40),
    "sigil_of_ender_severance": (44, 40, 226),
    "sigil_of_supression": (196, 40, 255),
    "sigil_of_the_phantom_bridge": (10, 130, 190),
    "sigil_of_magnetism": (255, 240, 20),
    "sigil_of_the_whirlwind": (20, 190, 196),
    "harvest_goddess_sigil": (240, 140, 30),
    "sigil_of_compression": (255, 40, 20),
    "sigil_of_haste": (226, 206, 110),
    "sigil_of_the_fast_miner": (255, 156, 30),
    "sigil_of_the_green_grove": (120, 200, 10),
}


def distance(a, b):
    return sum((x - y) ** 2 for x, y in zip(a, b))


def mean(pixels):
    return tuple(sum(p[i] for p in pixels) / len(pixels) for i in range(3))


def glyph(image):
    """The glyph's pixels: the smaller of the two colour groups of the slate's inside."""
    inside = {
        (x, y): image.getpixel((x, y))[:3]
        for x in range(4, 13)
        for y in range(2, 13)
        if image.getpixel((x, y))[3]
    }
    ends = max(
        ((a, b) for a in inside.values() for b in inside.values()),
        key=lambda pair: distance(*pair),
    )
    for _ in range(12):
        groups = [{}, {}]
        for at, colour in inside.items():
            groups[distance(colour, ends[0]) > distance(colour, ends[1])][at] = colour
        ends = tuple(mean(list(group.values())) for group in groups)
    return min(groups, key=len)


def write(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8", newline="\n")


for name, lit in LIT.items():
    image = Image.open(ASSETS / f"textures/item/{name}.png").convert("RGBA")
    pixels = glyph(image)
    top = max(sum(colour) for colour in pixels.values())
    for at, colour in pixels.items():
        shade = 0.75 + 0.25 * sum(colour) / top
        image.putpixel(at, (*(round(c * shade) for c in lit), image.getpixel(at)[3]))
    image.save(ASSETS / f"textures/item/{name}_active.png")
    model = f"blood_magic:item/{name}"
    write(
        ASSETS / f"models/item/{name}_active.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": f"{model}_active"}},
    )
    write(
        ASSETS / f"items/{name}.json",
        {
            "model": {
                "type": "minecraft:condition",
                "property": "minecraft:custom_model_data",
                "index": 0,
                # The resting look first: the contract check reads the first model as the icon.
                "on_false": {"type": "minecraft:model", "model": model},
                "on_true": {"type": "minecraft:model", "model": f"{model}_active"},
            }
        },
    )

"""Writes the ComputerCraft content files (no Rust) under mods/computercraft/content/.

Run: python mods/computercraft/gen_content.py
Textures are sliced from the extracted terrain.png (16 x 16 tiles, index = row * 16 + column).
"""
import json
import shutil
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
CONTENT = HERE / "content"
SRC = HERE.parents[1] / "assets" / "extracted" / "computercraft" / "dan200" / "computer" / "client"
NS = "computercraft"

# Block textures: name -> terrain index (blocks.md, "Block textures").
BLOCK_TEX = {
    "computer_front_off": 16, "computer_front_on": 17, "computer_front_blink": 20,
    "computer_side": 19, "computer_top": 18,
    "advanced_computer_front_off": 21, "advanced_computer_front_on": 22,
    "advanced_computer_front_blink": 25, "advanced_computer_side": 24, "advanced_computer_top": 23,
    "disk_drive_front_empty": 32, "disk_drive_front_item": 36, "disk_drive_front_media": 34,
    "disk_drive_side": 33, "disk_drive_top": 35,
    "wireless_modem_off": 48, "wireless_modem_off_side": 49,
    "wireless_modem_on": 50, "wireless_modem_on_side": 51,
    "printer_front_0": 144, "printer_front_1": 145, "printer_front_2": 146, "printer_front_3": 147,
    "printer_side": 148, "printer_top": 149,
}
# Item textures (terrain index): floppy 64 (layer 0), 65 (tinted layer 1), printouts 160..162.
ITEM_TEX = {
    "floppy_disk": 64, "floppy_disk_tint": 65,
    "printed_page": 160, "printed_pages": 161, "printed_book": 162,
}
GUI_COPIES = {
    "diskdrive.png": "diskdrive.png",
    "corners.png": "corners.png",
    "corners2.png": "corners_advanced.png",
    "printer.png": "printer.png",
    "printout.png": "printout.png",
}
Y_ROT = {"north": 0, "east": 90, "south": 180, "west": 270}
OPPOSITE = {"down": "up", "up": "down", "north": "south", "south": "north", "east": "west", "west": "east"}
HORIZONTAL = ["north", "east", "south", "west"]
SIX = ["down", "east", "north", "south", "up", "west"]
# Modem plate box in 16ths: (from, to) per attached side (blocks.md, BlockPeripheral#setBlockBoundsBasedOnState).
MODEM_BOX = {
    "down": ([2, 0, 2], [14, 3, 14]), "up": ([2, 13, 2], [14, 16, 14]),
    "north": ([2, 2, 0], [14, 14, 3]), "south": ([2, 2, 13], [14, 14, 16]),
    "west": ([0, 2, 2], [3, 14, 14]), "east": ([13, 2, 2], [16, 14, 14]),
}
MODEM_SHAPE = {
    "down": [0.125, 0, 0.125, 0.875, 0.1875, 0.875], "up": [0.125, 0.8125, 0.125, 0.875, 1, 0.875],
    "north": [0.125, 0.125, 0, 0.875, 0.875, 0.1875], "south": [0.125, 0.125, 0.8125, 0.875, 0.875, 1],
    "west": [0, 0.125, 0.125, 0.1875, 0.875, 0.875], "east": [0.8125, 0.125, 0.125, 1, 0.875, 0.875],
}

TEX_BY_INDEX = {v: k for k, v in BLOCK_TEX.items()}


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(obj, str):
        path.write_text(obj, encoding="utf-8")
    else:
        path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def tex(name):
    return f"{NS}:block/{name}"


def cube_model(faces, box=None):
    """faces: world side -> block texture name. box: (from, to) in 16ths, default full cube."""
    frm, to = box or ([0, 0, 0], [16, 16, 16])
    return {
        "textures": {side: tex(name) for side, name in faces.items()} | {"particle": tex(faces["up"])},
        "elements": [{
            "from": frm,
            "to": to,
            "faces": {side: {"texture": f"#{side}"} for side in faces},
        }],
    }


def horizontal_faces(front, back, side, top):
    return {"north": front, "south": back, "east": side, "west": side, "up": top, "down": top}


def blockstate(variants):
    out = {}
    for key, (model, y) in variants.items():
        entry = {"model": f"{NS}:block/{model}"}
        if y:
            entry["y"] = y
        out[key] = entry
    return {"variants": out}


def block_item(name, model):
    return {"model": {"type": "minecraft:model", "model": f"{NS}:block/{model}"}}


def block_data(template_props, state_props, default_state, shapes=None):
    data = {
        "template": "minecraft:glass",
        "properties": template_props,
        "item": True,
        "state_properties": state_props,
        "default_state": default_state,
    }
    if shapes:
        data["shapes"] = shapes
    return data


STONE = {"hardness": 1.0, "explosion_resistance": 1.0, "sounds": "minecraft:stone", "requires_tool": False}
FACING = {"type": "enum", "values": HORIZONTAL}
BOOL = {"type": "boolean"}


# Upgrades by name (src/turtle.rs), and the item the tools show.
TOOLS = {n: f"minecraft:item/diamond_{n}" for n in ("sword", "shovel", "pickaxe", "axe", "hoe")}
PLATES = {"modem": 48, "workbench": 128}


def skin_box(at, size, u, v):
    """An element with the faces of a ModelRenderer box on a 64x32 skin (rekkit_hooks::model_box)."""
    (x, y, z), (w, h, d) = at, size

    def uv(*corners):
        return {"uv": [c / (4 if i % 2 == 0 else 2) for i, c in enumerate(corners)], "texture": "#skin"}
    low = v + d + h
    return {"from": at, "to": [x + w, y + h, z + d], "faces": {
        "down": uv(u + d, v, u + d + w, v + d),
        "up": uv(u + d + w, v + d, u + d + w * 2, v),
        "north": uv(u + d + w, low, u + d, v + d),
        "south": uv(u + d * 2 + w * 2, low, u + d * 2 + w, v + d),
        "west": uv(u + d, low, u, v + d),
        "east": uv(u + d * 2 + w, low, u + d + w, v + d),
    }}


def tool_elements(x):
    """A tool's picture a pixel thick, its top to the front, as turtle.rs draws it."""
    def face(uv, rotation=0):
        return {"uv": uv, "texture": "#tool"} | ({"rotation": rotation} if rotation else {})
    elements = [{"from": [x, 0, 0], "to": [x + 1, 16, 16], "faces": {
        "east": face([0, 0, 16, 16], 270), "west": face([0, 16, 16, 0], 270)}}]
    for i in range(16):
        elements.append({"from": [x, i, 0], "to": [x + 1, i + 1, 16], "faces": {
            "up": face([i, 16, i + 1, 0]), "down": face([i, 0, i + 1, 16])}})
        elements.append({"from": [x, 0, i], "to": [x + 1, 16, i + 1], "faces": {
            "south": face([0, 15 - i, 16, 16 - i], 270), "north": face([0, 15 - i, 16, 16 - i], 270)}})
    return elements


def turtle(tile, models, bstates, data, items_assets):
    """The placed turtle is drawn by code; its item is put together from models."""
    textures = CONTENT / "assets" / NS / "textures"
    client = SRC.parents[1] / "turtle" / "client"
    copy_once(client / "turtle.png", textures / "block" / "turtle.png")
    copy_once(client / "turtlegui.png", textures / "gui" / "turtle.png")
    for name, index in PLATES.items():
        write_img(textures / "block" / f"turtle_{name}.png", tile(index))
    write(models / "turtle.json", {"textures": {"particle": tex("turtle")}, "elements": []})
    write(bstates / "turtle.json", blockstate({f"facing={f}": ("turtle", Y_ROT[f]) for f in HORIZONTAL}))
    inset = 0.125
    write(data / "turtle.json", block_data(
        STONE | {"explosion_resistance": 2000.0}, {"facing": FACING}, {"facing": "south"},
        {"properties": ["facing"], "values": {f: [[inset] * 3 + [1 - inset] * 3] for f in HORIZONTAL}}))

    parts = items_assets.parent / "models" / "item"
    write(parts / "turtle.json", {
        "parent": "minecraft:block/block",
        "textures": {"skin": tex("turtle"), "particle": tex("turtle")},
        "elements": [skin_box([2, 2, 3], [12, 12, 11], 0, 0), skin_box([3, 6, 1], [10, 7, 2], 35, 0)],
    })

    def select(side, x):
        cases = []
        for name, picture in TOOLS.items():
            write(parts / f"turtle_{side}_{name}.json", {
                "parent": "minecraft:block/block", "textures": {"tool": picture, "particle": picture},
                "elements": tool_elements(x)})
            cases.append(name)
        for name in PLATES:
            turned = side == "right"
            near, far = (0, 2) if turned else (14, 16)
            out, back = (270, 90) if turned else (90, 270)

            def edge(rotation):
                return {"uv": [2, 13, 14, 16], "texture": "#plate", "rotation": rotation}
            write(parts / f"turtle_{side}_{name}.json", {
                "parent": "minecraft:block/block",
                "textures": {"plate": tex(f"turtle_{name}"), "particle": tex(f"turtle_{name}")},
                "elements": [{"from": [near, 4, 4.5], "to": [far, 12, 12.5], "faces": {
                    "west" if turned else "east": {"uv": [2, 2, 14, 14], "texture": "#plate", "rotation": 180},
                    "up": edge(out), "down": edge(out), "south": edge(out), "north": edge(back)}}]})
            cases.append(name)
        return {
            "type": "minecraft:select", "property": "minecraft:custom_model_data",
            "index": 0 if side == "left" else 1,
            "cases": [{"when": n, "model": {"type": "minecraft:model", "model": f"{NS}:item/turtle_{side}_{n}"}}
                      for n in cases],
            "fallback": {"type": "minecraft:empty"},
        }

    write(items_assets / "turtle.json", {"model": {"type": "minecraft:composite", "models": [
        {"type": "minecraft:model", "model": f"{NS}:item/turtle"}, select("left", 14), select("right", 1)]}})


def main():
    # Textures: slice terrain.png, copy GUI art.
    terrain = Image.open(SRC / "terrain.png").convert("RGBA")

    def tile(index):
        col, row = index % 16, index // 16
        return terrain.crop((col * 16, row * 16, col * 16 + 16, row * 16 + 16))

    for name, index in BLOCK_TEX.items():
        write_img(CONTENT / "assets" / NS / "textures" / "block" / f"{name}.png", tile(index))
    # The blinking screens are animations of their own; the sheet only marks their places.
    for name, src in (("computer", "blink.png"), ("advanced_computer", "blink2.png")):
        path = CONTENT / "assets" / NS / "textures" / "block" / f"{name}_front_blink.png"
        copy_once(SRC / src, path)
        write(path.with_name(path.name + ".mcmeta"), {"animation": {"frametime": 6}})
    for name, index in ITEM_TEX.items():
        write_img(CONTENT / "assets" / NS / "textures" / "item" / f"{name}.png", tile(index))
    for src, dst in GUI_COPIES.items():
        gui = CONTENT / "assets" / NS / "textures" / "gui"
        gui.mkdir(parents=True, exist_ok=True)
        copy_once(SRC / src, gui / dst)

    for size in (9, 18):
        write(CONTENT / "data" / NS / "horizon" / "menu" / f"generic_9x{size // 9}.json", {"slots": size, "data_slots": 64})

    # Manifest.
    write(CONTENT / "horizon-mod.toml", (
        '# Horizon Content Mod Manifest (API 0.2)\n\n'
        'id = "computercraft"\n'
        'name = "ComputerCraft"\n'
        'version = "0.1.0"\n'
        'description = "ComputerCraft computers, disk drives, modems, monitors and printers."\n'
        'authors = ["Rekkit Contributors"]\n'
        'api = "0.2"\n'
        'side = "both"\n'
        'capabilities = ["registries"]\n'))

    models = CONTENT / "assets" / NS / "models" / "block"
    bstates = CONTENT / "assets" / NS / "blockstates"
    data = CONTENT / "data" / NS / "horizon" / "block"
    items_assets = CONTENT / "assets" / NS / "items"

    # Computers (standard and advanced): front by screen state.
    for prefix, screens in (("computer", "computer"), ("advanced_computer", "advanced_computer")):
        for screen, front in (("off", "front_off"), ("on", "front_on"), ("blinking", "front_blink")):
            write(models / f"{prefix}_{screen}.json", cube_model(horizontal_faces(
                f"{prefix}_{front}", f"{prefix}_side", f"{prefix}_side", f"{prefix}_top")))
        variants = {}
        for facing in HORIZONTAL:
            for screen in ("off", "on", "blinking"):
                variants[f"facing={facing},screen={screen}"] = (f"{prefix}_{screen}", Y_ROT[facing])
        write(bstates / f"{prefix}.json", blockstate(variants))
        write(items_assets / f"{prefix}.json", block_item(prefix, f"{prefix}_off"))
        write(data / f"{prefix}.json", block_data(
            STONE,
            {"facing": FACING, "screen": {"type": "enum", "values": ["off", "on", "blinking"]}},
            {"facing": "south", "screen": "off"}))

    # Disk drive: front by disk state.
    for disk, front in (("empty", "disk_drive_front_empty"), ("item", "disk_drive_front_item"),
                        ("media", "disk_drive_front_media")):
        write(models / f"disk_drive_{disk}.json", cube_model(horizontal_faces(
            front, "disk_drive_side", "disk_drive_side", "disk_drive_top")))
    variants = {}
    for facing in HORIZONTAL:
        for disk in ("empty", "item", "media"):
            variants[f"facing={facing},disk={disk}"] = (f"disk_drive_{disk}", Y_ROT[facing])
    write(bstates / "disk_drive.json", blockstate(variants))
    write(items_assets / "disk_drive.json", block_item("disk_drive", "disk_drive_empty"))
    write(data / "disk_drive.json", block_data(
        STONE, {"facing": FACING, "disk": {"type": "enum", "values": ["empty", "item", "media"]}},
        {"facing": "south", "disk": "empty"}))

    # Printer: front = 144 + paper (paper 0..3).
    for paper in range(4):
        write(models / f"printer_{paper}.json", cube_model(horizontal_faces(
            f"printer_front_{paper}", "printer_side", "printer_side", "printer_top")))
    variants = {}
    for facing in HORIZONTAL:
        for paper in range(4):
            variants[f"facing={facing},paper={paper}"] = (f"printer_{paper}", Y_ROT[facing])
    write(bstates / "printer.json", blockstate(variants))
    write(items_assets / "printer.json", block_item("printer", "printer_0"))
    write(data / "printer.json", block_data(
        STONE, {"facing": FACING, "paper": {"type": "enum", "values": ["0", "1", "2", "3"]}},
        {"facing": "south", "paper": "0"}))

    # Monitors: 16 pieces of the case, by where a block is in its screen (`monitors::piece`).
    MIRROR = {1: 3, 3: 1, 7: 9, 9: 7, 10: 12, 12: 10, 13: 15, 15: 13}
    textures = CONTENT / "assets" / NS / "textures" / "block"
    write_img(textures / "white.png", Image.new("RGBA", (16, 16), "white"))
    pieces = [str(n) for n in range(16)]
    for prefix, offset in (("monitor", 0), ("advanced_monitor", 96)):
        for n in range(4):
            write_img(textures / f"{prefix}_top_{n}.png", tile(offset + 80 + n))
            write_img(textures / f"{prefix}_side_{n}.png", tile(offset + 84 + n))
        variants = {}
        for n in range(16):
            write_img(textures / f"{prefix}_front_{n}.png", tile(offset + 96 + n))
            write_img(textures / f"{prefix}_back_{n}.png", tile(offset + 112 + n))
            across = 0 if n in (0, 4, 5, 6) else (n - 1) % 3 + 1
            up = 0 if n < 4 else {4: 3, 5: 2, 6: 1}.get(n, (n - 7) // 3 + 1)
            write(models / f"{prefix}_{n}.json", cube_model(horizontal_faces(
                f"{prefix}_front_{n}", f"{prefix}_back_{MIRROR.get(n, n)}", f"{prefix}_side_{up}", f"{prefix}_top_{across}")))
            for f in HORIZONTAL:
                variants[f"facing={f},piece={n}"] = (f"{prefix}_{n}", Y_ROT[f])
        write_img(textures / f"{prefix}_item.png", tile(offset + 95))
        write(models / f"{prefix}_item.json", cube_model(horizontal_faces(
            f"{prefix}_item", f"{prefix}_back_0", f"{prefix}_side_0", f"{prefix}_top_0")))
        write(bstates / f"{prefix}.json", blockstate(variants))
        write(items_assets / f"{prefix}.json", block_item(prefix, f"{prefix}_item"))
        write(data / f"{prefix}.json", block_data(
            STONE, {"facing": FACING, "piece": {"type": "enum", "values": pieces}}, {"facing": "south", "piece": "0"}))

    # Wireless modem: thin plate on the attached side; per-face texture from blocks.md (world form).
    variants = {}
    shapes = {"properties": ["facing"], "values": {}}
    for facing in SIX:
        shapes["values"][facing] = [MODEM_SHAPE[facing]]
        for active in (False, True):
            offset = 2 if active else 0
            faces = {}
            for side in SIX:
                if facing in ("down", "up") or side == OPPOSITE[facing]:
                    index = 48 + offset
                elif side in ("north", "east"):
                    index = 49 + offset
                else:
                    index = 48 + offset
                faces[side] = TEX_BY_INDEX[index]
            name = f"wireless_modem_{facing}_{'on' if active else 'off'}"
            frm, to = MODEM_BOX[facing]
            write(models / f"{name}.json", cube_model(faces, (frm, to)))
            variants[f"facing={facing},active={'true' if active else 'false'}"] = (name, 0)
    write(bstates / "wireless_modem.json", blockstate(variants))
    write(items_assets / "wireless_modem.json", block_item("wireless_modem", "wireless_modem_north_off"))
    write(data / "wireless_modem.json", block_data(
        STONE, {"facing": {"type": "enum", "values": SIX}, "active": BOOL},
        {"facing": "north", "active": "false"}, shapes))

    turtle(tile, models, bstates, data, items_assets)

    # Block loot tables and recipes.
    loot = CONTENT / "data" / NS / "loot_table" / "blocks"
    for name in ("computer", "advanced_computer", "disk_drive", "wireless_modem",
                 "monitor", "advanced_monitor", "printer", "turtle"):
        write(loot / f"{name}.json", {
            "type": "minecraft:block",
            "pools": [{
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                "rolls": 1,
            }],
            "random_sequence": f"{NS}:blocks/{name}",
        })

    recipes = CONTENT / "data" / NS / "recipe"
    shaped = {
        "computer": (["XXX", "XYX", "XZX"], {"X": "minecraft:stone", "Y": "minecraft:redstone",
                                              "Z": "minecraft:glass_pane"}, 1),
        "advanced_computer": (["XXX", "XYX", "XZX"], {"X": "minecraft:gold_ingot",
                                                      "Y": "minecraft:redstone",
                                                      "Z": "minecraft:glass_pane"}, 1),
        "disk_drive": (["XXX", "XYX", "XYX"], {"X": "minecraft:stone", "Y": "minecraft:redstone"}, 1),
        "wireless_modem": (["XXX", "XYX", "XXX"], {"X": "minecraft:stone",
                                                   "Y": "minecraft:redstone_torch"}, 1),
        "monitor": (["XXX", "XYX", "XXX"], {"X": "minecraft:stone", "Y": "minecraft:glass_pane"}, 1),
        "printer": (["XXX", "XYX", "XZX"], {"X": "minecraft:stone", "Y": "minecraft:redstone",
                                            "Z": "minecraft:black_dye"}, 1),
        "advanced_monitor": (["XXX", "XYX", "XXX"], {"X": "minecraft:gold_ingot",
                                                     "Y": "minecraft:glass_pane"}, 4),
    }
    for name, (pattern, key, count) in shaped.items():
        write(recipes / f"{name}.json", {
            "type": "minecraft:crafting_shaped",
            "pattern": pattern,
            "key": key,
            "result": {"id": f"{NS}:{name}", "count": count},
        })
    # Dyeing and binding keep what is on the ingredients: hooks/src/glue/recipes.rs.
    write(recipes / "floppy_disk.json", {"type": f"{NS}:disk"})
    write(recipes / "printouts.json", {"type": f"{NS}:printout"})
    write(recipes / "turtle.json", {"type": f"{NS}:turtle"})
    write(recipes / "turtle_upgrade.json", {"type": f"{NS}:turtle_upgrade"})
    for block, owner in (("computer", "dan200"), ("monitor", "Cloudhunter")):
        write(recipes / f"{owner.lower()}_head.json", {
            "type": "minecraft:crafting_shapeless",
            "ingredients": [f"{NS}:{block}", "minecraft:wither_skeleton_skull"],
            "result": {"id": "minecraft:player_head", "count": 1, "components": {"minecraft:profile": owner}},
        })

    # Item models and item definitions for the non-block items.
    item_models = CONTENT / "assets" / NS / "models" / "item"
    for name in ("floppy_disk", "printed_page", "printed_pages", "printed_book"):
        layers = {"layer0": f"{NS}:item/{name}"}
        if name == "floppy_disk":
            layers["layer1"] = f"{NS}:item/floppy_disk_tint"
        write(item_models / f"{name}.json", {
            "parent": "minecraft:item/generated",
            "textures": layers,
        })
        write(items_assets / f"{name}.json", {
            "model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"} | (
                # The label takes the disk's colour; 5530009 is the plain one.
                {"tints": [{"type": "minecraft:constant", "value": -1},
                           {"type": "minecraft:dye", "default": 5530009 - (1 << 24)}]} if name == "floppy_disk" else {}),
        })
        write(CONTENT / "data" / NS / "horizon" / "item" / f"{name}.json", {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "common"})

    # Creative tab, in blocks.md order.
    order = ["computer", "advanced_computer", "disk_drive", "printer", "monitor", "advanced_monitor",
             "wireless_modem", "floppy_disk", "printed_page", "printed_pages", "printed_book", "turtle"]
    write(CONTENT / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json", {
        "title": f"itemGroup.{NS}.{NS}",
        "icon": f"{NS}:computer",
        "items": [f"{NS}:{n}" for n in order],
    })

    # English names.
    lang = {f"itemGroup.{NS}.{NS}": "ComputerCraft"}
    for name, english in (("computer", "Computer"), ("advanced_computer", "Advanced Computer"),
                          ("disk_drive", "Disk Drive"), ("wireless_modem", "Wireless Modem"),
                          ("monitor", "Monitor"), ("advanced_monitor", "Advanced Monitor"),
                          ("printer", "Printer"), ("turtle", "Turtle")):
        lang[f"block.{NS}.{name}"] = english
    for name, english in (("floppy_disk", "Floppy Disk"), ("printed_page", "Printed Page"),
                          ("printed_pages", "Printed Pages"), ("printed_book", "Printed Book")):
        lang[f"item.{NS}.{name}"] = english
    write(CONTENT / "assets" / NS / "lang" / "en_us.json", dict(sorted(lang.items())))


def copy_once(src, path):
    if not path.exists():  # as write_img
        shutil.copyfile(src, path)


def write_img(path, image):
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists():  # our own art (gen_art.py): never overwrite it with the original
        image.save(path)


if __name__ == "__main__":
    main()

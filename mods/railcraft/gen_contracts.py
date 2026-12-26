"""Writes the outline planning/mods/railcraft.features.json and one contract file per block and item of Railcraft, from the
notes in planning/mods/railcraft.parts/*.md (which came from the original's Java). `python mods/railcraft/gen_contracts.py`

A field the notes do not give is left out, so contract_check reports it as missing; nothing is copied from the port.
Contract files keep the `scenarios` and `attributes` keys that gen_scenarios.py writes into them."""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from names import BLOCKS, ITEMS, KEY  # noqa: E402

ROOT = HERE.parents[1]
MOD = "railcraft"
OUTLINE = ROOT / "planning" / "mods" / f"{MOD}.features.json"
FOLDER = ROOT / "planning" / "mods" / f"{MOD}.contract"
TRACKS = "railcraft/client/textures/tracks.png"
MACHINES = "railcraft/client/textures/machines.png"
FLAT = [0, 0, 0, 16, 2, 16]  # tracks.md 1.1: 1 x 0.125 x 1
KEEP = ("scenarios",)  # written by gen_scenarios.py; attributes come from the notes (the outline), never from here

# Track tag -> (base sprite on tracks.png, attributes, shape). Table: tracks.md section 2.
L3 = "L3: "
TRACK_TABLE = {
    "boarding": (0, ["holds a cart, then launches it when powered"]),
    "holding": (4, ["holds a cart until redstone releases it, then launches it forward"]),
    "oneway": (16, ["blocks a cart in one direction when powered"]),
    "control": (100, ["pushes a cart with a constant force when powered"]),
    "launcher": (36, ["launches a cart to 0.6 speed when powered"]),
    "priming": (68, ["primes explosive carts when powered"]),
    "junction": (39, ["routes a cart by the direction it comes from"]),
    "switch": (48, ["routes a cart to the side the lever or motor sets"]),
    "disembarking": (116, ["kicks riders off a cart"]),
    "suspended": (253, ["hangs over a hole from the track beside it"]),
    "gated.oneway": (132, ["lets a cart through one way when the gate is open"]),
    "gated": (254, ["blocks a cart while closed, and opens when powered"]),
    "slow": (22, ["caps a cart at 0.12 speed"]),
    "slow.boost": (52, ["boosts or stops a cart with redstone"]),
    "slow.junction": (38, ["routes a cart, capped at 0.12 speed"]),
    "slow.switch": (64, ["routes a cart by a lever or motor, capped at 0.12 speed"]),
    "speed": (23, ["lets a cart run up to the high-speed cap of 0.39"]),
    "speed.boost": (20, ["boosts a cart to 0.06 with redstone"]),
    "speed.transition": (32, ["boosts a cart to 0.04 with redstone, or caps it at 0.3"]),
    "speed.switch": (80, ["routes a cart by a lever or motor at high speed"]),
    "boarding.train": (96, ["holds a train, then launches it when powered after 10 ticks"]),
    "holding.train": (148, ["holds a train until redstone releases it, after 10 ticks"]),
    "coupler": (112, ["links carts together"]),
    "decoupler": (114, ["breaks the link between carts"]),
    "reinforced": (24, ["caps a cart at 0.499 speed"]),
    "reinforced.boost": (164, ["boosts a cart to 0.065 with redstone"]),
    "reinforced.junction": (40, ["routes a cart, capped at 0.499 speed"]),
    "reinforced.switch": (128, ["routes a cart by a lever or motor, capped at 0.499 speed"]),
    "buffer.stop": (180, []),
    "disposal": (252, ["dismounts riders from a cart"]),
    "detector.direction": (144, ["gives redstone for 3 ticks while a cart passes"]),
    "embarking": (196, ["pulls riders onto a cart when powered"]),
    "wye": (160, ["routes a cart by a lever or motor"]),
    "slow.wye": (162, ["routes a cart, capped at 0.12 speed"]),
    "reinforced.wye": (176, ["routes a cart, capped at 0.499 speed"]),
    "speed.wye": (178, ["routes a cart at high speed"]),
    "lockdown": (228, ["holds one cart while unpowered, and releases it when powered"]),
    "lockdown.train": (244, ["holds a train while unpowered, and releases it when powered"]),
    "whistle": (54, ["makes a locomotive whistle when powered"]),
    "locomotive": (192, ["sets a locomotive's mode when powered"]),
    "limiter": (224, ["sets a locomotive's speed when powered"]),
}
# Offset from the base sprite of the state a track has as placed (unpowered, not reversed), from the texture lines of
# tracks.md. Tracks not listed have no stated placed state, so their faces are left out.
TRACK_PLACED = {"boarding": 1, "boarding.train": 1, "launcher": 1, "priming": 1, "reinforced.boost": 1, "slow.boost": 1,
                "speed.transition": 1, "lockdown": 1, "lockdown.train": 1, "coupler": 1, "decoupler": 1, "whistle": 1,
                "oneway": 1, "buffer.stop": 0, "control": 0, "junction": 0, "reinforced": 0, "reinforced.junction": 0,
                "slow": 0, "slow.junction": 0, "speed": 0, "gated": 0, "gated.oneway": 0, "speed.boost": 1, "embarking": 1,
                 "disembarking": 1, "disposal": 0, "holding": 1, "holding.train": 1, "detector.direction": 0, "suspended": 0,
                "switch": 0, "slow.switch": 0, "reinforced.switch": 0, "speed.switch": 0,
                "wye": 0, "slow.wye": 0, "reinforced.wye": 0, "speed.wye": 0, "locomotive": 16, "limiter": -13}
# Where a note's behaviour is a scenario's covers line in other words, the covers wording (gen_scenarios.py).
TRACK_WORDING = {
    "boarding": ["holds a cart until it gets redstone"], "boarding.train": ["holds a cart until it gets redstone"],
    "holding": ["holds a cart until it gets redstone"], "holding.train": ["holds a cart until it gets redstone"],
    "control": ["pushes a cart forward", "pushes it back with redstone", "pushes the other way when it is turned"],
    "detector.direction": ["gives a signal when a cart passes forward", "gives none when a cart passes back"],
    "disembarking": ["puts the rider out with redstone"], "disposal": ["drops the rider through"],
    "suspended": ["hangs over a hole from the track beside it"],
    "embarking": ["takes a creature in with redstone"], "gated": ["lets a cart through with redstone", "stops a cart while it is shut"],
    "gated.oneway": ["stops a cart while it is shut"], "junction": ["leads straight on"],
    "launcher": ["throws a cart with redstone"], "lockdown": ["holds a cart", "lets a cart through with redstone"],
    "lockdown.train": ["holds a cart", "lets a cart through with redstone"],
    "oneway": ["lets a cart through forward", "sends a cart back with redstone"],
    "priming": ["lights a TNT cart with redstone"],
    "reinforced.boost": ["speeds a cart up with redstone", "stops a cart without redstone"],
    "slow.boost": ["speeds a cart up with redstone", "stops a cart without redstone"],
    "speed.boost": ["speeds a cart up with redstone"], "speed.transition": ["speeds a cart up with redstone"],
}
TRACK_NO_SHAPE = {"suspended", "buffer.stop"}  # support below, and a custom box: no outline yet
TRACK_OPENS_GUI = {"launcher", "priming", "embarking"}  # crowbar column: opens a GUI

# Lang key -> (group, meta, enum, facts). Facts are the notes' texture arrays (machines.md) and what they give.
MACHINE_FACTS = {
    "machine.alpha.turbine": (1, {"all": 2}, None),  # invalid structure: sprite 2 (valid: 18, machines.md:469)
    "machine.alpha.coke.oven": (7, {"bottom": 170, "top": 170, "front": 170, "back": 170, "left": 170, "right": 170}, None),
    "machine.alpha.blast.furnace": (12, {"bottom": 215, "top": 215, "front": 215, "back": 215, "left": 215, "right": 215}, None),
    "machine.alpha.rock.crusher": (15, {"bottom": 3, "top": 5, "side": 4}, None),
    "machine.alpha.feed.station": (11, {"bottom": 234, "top": 236, "side": 235}, None),
    "machine.beta.tank.iron.valve": (2, {"bottom": 35, "top": 35, "side": 51}, None),
    "machine.beta.boiler.firebox.solid": (5, {"bottom": 99, "top": 99, "side": 100}, None),
    "machine.beta.engine.steam.hobby": (7, None, "horizontal"),  # notes disagree on faces (machines.md:435 vs 451)
    "machine.beta.engine.steam.low": (8, None, "horizontal"),
    "machine.beta.engine.steam.high": (9, None, "horizontal"),
    "machine.gamma.loader.item": (0, {"bottom": 12, "top": 10, "side": 11}, None),
    "machine.gamma.unloader.liquid": (5, {"bottom": 26, "top": 28, "side": 24}, "none"),  # loaders.md rule 3: sides > 1 are 24
    "machine.gamma.loader.liquid": (4, None, "none"),
}
# Facing the notes state: the loaders and dispensers turn to the player (loaders.md "Facing").
MACHINE_FACING = {"machine.gamma.loader.item.advanced", "machine.gamma.unloader.item.advanced",
                  "machine.gamma.loader.energy", "machine.gamma.unloader.energy",
                  "machine.gamma.dispenser.cart", "machine.gamma.dispenser.train"}
MACHINE_FACING_NONE = {"machine.gamma.loader.liquid", "machine.gamma.unloader.liquid"}
CUBES = {"cube.concrete.block": 1, "cube.steel.block": 2, "cube.brick.infernal": 3,
         "cube.crushed.obsidian": 4, "cube.brick.sandy": 5}
# Item lang key -> (java, icon index, durability or None when the notes say none, max_stack or None when unknown,
# attributes). Table: registry.md section 2.
ITEM_FACTS = {
    "tool.steel.sword": ("ItemSteelSword", None, 500, None, []),
    "tool.steel.shovel": ("ItemSteelShovel", None, 500, None, []),
    "tool.steel.pickaxe": ("ItemSteelPickaxe", None, 500, None, []),
    "tool.steel.axe": ("ItemSteelAxe", 48, 500, None, []),
    "tool.steel.hoe": ("ItemSteelHoe", None, 500, None, []),
    "tool.crowbar": ("ItemCrowbar", 8, None, None, ["L2: wrenches a block and links a cart when sneaking, 1 durability each",
                                                  "L2: boosts a cart for 3 durability"]),
    "tool.whistle.tuner": ("ItemWhistleTuner", 25, 250, None, []),
    "tool.magnifying.glass": ("ItemMagnifyingGlass", 23, "none", 1, ["L2: names a Railcraft tile or cart on right-click"]),
    "armor.goggles": ("ItemGoggles", 10, None, None, ["L2: cycles the goggles' aura on right-click"]),
    "armor.overalls": ("ItemOveralls", 11, None, None, []),  # durability derived only (UNSURE): left out
    "part.turbine.rotor": ("RailcraftPartItems", 24, 30000, 1, []),
    "part.rail.standard": ("ItemRail meta 0", 105, "none", None, []),
    "part.rail.advanced": ("ItemRail meta 1", 121, "none", None, []),
    "part.rail.wood": ("ItemRail meta 2", 151, "none", None, []),
    "part.rail.speed": ("ItemRail meta 3", 137, "none", None, []),
    "part.rail.reinforced": ("ItemRail meta 4", 102, "none", None, []),
    "part.plate.iron": ("ItemPlate meta 0", 35, "none", None, []),
    "part.plate.steel": ("ItemPlate meta 1", 51, "none", None, []),
    "part.plate.tin": ("ItemPlate meta 2", 67, "none", None, []),
    "part.tie.wood": ("ItemTie meta 0", 22, "none", None, []),
    "part.tie.stone": ("ItemTie meta 1", 54, "none", None, []),
    "part.railbed.wood": ("ItemRailbed meta 0", 6, "none", None, []),
    "part.railbed.stone": ("ItemRailbed meta 1", 38, "none", None, []),
    "part.ingot.steel": ("ItemRailcraft steel ingot", 181, "none", None, []),
    "nugget.steel": ("ItemNugget STEEL", 148, "none", None, []),
    "part.gear.gold.plate": ("ItemGear GOLD_PLATE", 9, "none", None, []),
    "part.gear.iron": ("ItemGear IRON", 165, "none", None, []),
    "part.gear.steel": ("ItemGear STEEL", 149, "none", None, []),
    "part.rebar": ("rebar", 153, "none", None, []),
    "part.turbine.blade": ("turbine blade", 39, "none", None, []),
    "part.turbine.disk": ("turbine disk", 40, "none", None, []),
    "part.signal.lamp": ("signal lamp", 134, "none", None, []),
    "part.circuit.controller": ("ItemCircuit CONTROLLER", 150, "none", None, []),
    "part.circuit.receiver": ("ItemCircuit RECEIVER", 166, "none", None, []),
    "part.circuit.signal": ("ItemCircuit SIGNAL", 133, "none", None, []),
}


def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def contract_for(name, base, outline):
    """The contract fields this entry's notes give. Keys the notes do not give are absent."""
    keep = {}
    if FOLDER.joinpath(f"{name}.json").is_file():
        old = json.loads(FOLDER.joinpath(f"{name}.json").read_text(encoding="utf-8"))
        keep = {k: old[k] for k in KEEP if k in old}
    return {**base, **outline, **keep}


def block_entries():
    outline, contracts = [], {}
    for name_id, name in BLOCKS.items():
        base = {"id": name_id, "name": name}
        contracts[name_id] = base
    for lang, track_tag in ((f"track.{t}", t) for t in TRACK_TABLE):
        name_id = KEY[lang]
        sprite, attrs = TRACK_TABLE[track_tag]
        c = {"java": f"EnumTrack {track_tag} (base sprite {sprite})", "facing": "none"}
        if track_tag in TRACK_PLACED:  # the sprite of the placed (unpowered) state, when the notes state it
            placed = f"{TRACKS}#{sprite + TRACK_PLACED[track_tag]}"
            c["faces"] = {"top": placed, "bottom": placed}
        if track_tag not in TRACK_NO_SHAPE:
            c["shape"] = FLAT
        if track_tag not in TRACK_OPENS_GUI:
            c["gui"] = None
        contracts[name_id].update(c)
        attrs = TRACK_WORDING.get(track_tag, attrs)
        outline.append({"id": name_id, "name": BLOCKS[name_id], "java": c["java"],
                        "attributes": [f"L3: {a}" for a in attrs]})
    for lang, sides in CUBES.items():
        name_id = KEY.get(lang, lang.split(".", 1)[1].replace(".", "_"))
        if name_id in contracts:
            contracts[name_id].update({"java": f"EnumCube meta {sides}", "shape": "full",
                                       "facing": "none", "gui": None})
            outline.append({"id": name_id, "name": BLOCKS[name_id], "java": contracts[name_id]["java"], "attributes": []})
    for lang in ("ore.sulfur", "ore.saltpeter"):
        name_id = KEY[lang]
        contracts[name_id].update({"java": f"BlockOre meta {1 if 'sulfur' in lang else 17}", "shape": "full",
                                   "facing": "none", "gui": None})
        outline.append({"id": name_id, "name": BLOCKS[name_id], "java": contracts[name_id]["java"], "attributes": []})
    for lang in ("post.wood", "post.stone", "post.metal"):
        name_id = KEY[lang]
        contracts[name_id].update({"java": f"BlockPost {lang}", "facing": "none", "gui": None})
        outline.append({"id": name_id, "name": BLOCKS[name_id], "java": contracts[name_id]["java"], "attributes": []})
    for lang, name_id in KEY.items():
        if lang.startswith("machine.") and name_id in contracts:
            facts = MACHINE_FACTS.get(lang)
            group = lang.split(".")[1]
            c = {"java": f"BlockMachine {group} ({lang})"}
            if facts:
                meta, faces, facing = facts[0], facts[1], facts[2]
                if faces:
                    c["faces"] = {k: f"{MACHINES}#{v}" for k, v in faces.items()}
                c["java"] = f"BlockMachine {group} meta {meta}"
                if facing:
                    c["facing"] = facing
            if lang in MACHINE_FACING:
                c["facing"] = "horizontal"
            if lang in MACHINE_FACING_NONE:
                c["facing"] = "none"
            contracts[name_id].update(c)
            outline.append({"id": name_id, "name": BLOCKS[name_id], "java": c["java"], "attributes": []})
    return outline, contracts


ITEMS_SHEET = "railcraft/client/textures/railcraft.png"  # notes: crowbar, bore heads, parts use it


def stack_for(item_id):
    """1 for tools, armour, bore heads and carts (notes: carts.md, registry 2.2), 64 for everything else."""
    if item_id.startswith("creosote_"):
        return 1 if item_id == "creosote_bucket" else 64  # ItemLiquidContainer (LiquidItems.java)
    single = item_id in ("goggles", "overalls") or item_id.endswith(("_cart", "_locomotive", "_sword", "_shovel", "_pickaxe", "_axe", "_hoe", "_tuner",
                               "_surveyor", "_helmet", "_chestplate", "_leggings", "_boots", "_goggles", "_overalls",
                               "_bore_head")) or item_id in ("crowbar", "magnifying_glass", "tunnel_bore")
    return 1 if single else 64


def item_entries():
    outline, contracts = [], {}
    for item_id, name in ITEMS.items():
        contracts[item_id] = {"id": item_id, "name": name, "java": "", "max_stack": stack_for(item_id)}
        if contracts[item_id]["max_stack"] is None:
            del contracts[item_id]["max_stack"]
    for lang, (java, icon, durability, stack, attrs) in ITEM_FACTS.items():
        item_id = KEY[lang]
        extra = {"java": f"{java}" + (f" (icon {icon})" if icon is not None else "")}
        if icon is not None:
            extra["sprite"] = f"{ITEMS_SHEET}#{icon}"
        if durability is not None:
            extra["durability"] = None if durability == "none" else durability
        if stack is not None:
            extra["max_stack"] = stack
        contracts[item_id].update(extra)
        outline.append({"id": item_id, "name": ITEMS[item_id], "java": extra["java"], "attributes": attrs})
    return outline, contracts


# Fields the duplicate check asks for: a Railcraft thing with a vanilla or another mod's name, and why it differs.
EXTRA = {
    "sulfur": {"not_vanilla": "Railcraft's Sulfur is a dust for gunpowder; Minecraft's sulfur is a building block"},
    "blast_furnace": {"not_vanilla": "Railcraft's Blast Furnace Brick is a multiblock brick, not vanilla's furnace"},
    "iron_gear": {"shared_with": "buildrust"},
}



# Faces and bounds from the original's Java (the class named in each java field). All of these draw railcraft.png.
ALL_SHEET = "railcraft/client/textures/railcraft.png"
CONTAINERS = "railcraft/client/textures/containers.png"
CUBE_TEXTURE = {"concrete_block": 103, "steel_block": 180, "infernal_brick": 215, "crushed_obsidian": 227,
                "sandy_brick": 214}  # cube/*.java TEXTURE arrays (BlockCube has no setBlockBounds: full cube)
ORE_TEXTURE = {"sulfur_ore": 1, "saltpeter_ore": 17}  # EnumOre; BlockOre has no bounds override: full cube
POST_TEXTURE = {"wooden_post": 87, "stone_post": 103, "metal_post": 169}  # EnumPost
COLOUR_ORDER = ["black", "red", "green", "brown", "blue", "purple", "cyan", "light_gray", "gray", "pink", "lime",
                "yellow", "light_blue", "magenta", "orange", "white"]  # EnumColor constants, in order
WALL_TEXTURE = {"brick_wall": 7, "concrete_wall": 103, "ice_wall": 67, "infernal_wall": 215, "nether_brick_wall": 224,
                "obsidian_wall": 37, "sandstone_chiseled_wall": 229, "sandstone_smooth_wall": 230,
                "sandstone_wall": 192, "sandy_wall": 214, "snow_wall": 66, "stone_brick_chiseled_wall": 213,
                "stone_brick_cracked_wall": 101, "stone_brick_mossy_wall": 100, "stone_brick_wall": 54}  # EnumWall
# BlockPost#e: x and z 0.15 to 0.85, y 0 to 1 when there is a solid block under it (1.5 with nothing under it).
POST_SHAPE = [2.4, 0, 2.4, 13.6, 16, 13.6]
# The sprite in the item table of carts.md (its "icon" is the enum's own number, not a sprite).
CART_ICON = {"anchor_cart": 197, "personal_anchor_cart": 203, "batbox_cart": 198, "mfe_cart": 199,
             "mfsu_cart": 200, "gift_cart": 202, "pumpkin_cart": 201, "tank_cart": 192, "track_relayer_cart": 195,
             "undercutter_cart": 194, "work_cart": 196}  # carts.md item table (the first number of each row)


DETECTOR_ORDINAL = {"item": 0, "any": 1, "empty": 2, "mob": 3, "powered": 4, "player": 5, "explosive": 6,
                    "animal": 7, "tank": 8, "advanced": 9, "energy": 10, "age": 11, "train": 12, "sheep": 13,
                    "villager": 14, "locomotive": 15}  # BlockDetector.Detector ordinal (meta)


def detector_fields(contracts):
    """BlockDetector: texture[meta] = {side, unpowered front, powered front} = 13 + 16*meta + j (the locomotive row is
    234 + j). The front is the player-facing side (direction), so a placed detector shows its unpowered front."""
    for kind, meta in DETECTOR_ORDINAL.items():
        name = f"detector_{kind}"
        if name not in contracts:
            continue
        row = [234, 235, 236] if meta == 15 else [13 + 16 * meta + j for j in range(3)]
        contracts[name].update({"shape": "full", "facing": "horizontal",
                                "faces": {"front": f"{ALL_SHEET}#{row[1]}", "side": f"{ALL_SHEET}#{row[0]}"},
                                "java": f"BlockDetector: texture[{meta}] = {row}; no setBlockBounds"})


# Icon indexes from the Java (railcraft.png unless noted): c(n) in each item's constructor.
ITEM_ICON = {"charcoal_dust": 167, "obsidian_dust": 182, "saltpeter": 18, "sulfur": 2,  # ItemDust.b(damage)
             "steam_locomotive": 0, "tunnel_bore": 7,  # EnumCart LOCO_STEAM icon 0; ItemTunnelBore c(7)
             "steel_sword": 0, "steel_axe": 48, "steel_pickaxe": 32, "steel_shovel": 16, "steel_hoe": 64,
             "signal_surveyor": 86, "signal_tuner": 118, "coal_coke": 70, "diamond_bore_head": 168,
             "iron_bore_head": 152, "steel_bore_head": 184,  # ItemSteel*.java, ItemSignal*.java, RailcraftToolItems, ItemBoreHead*.java
             # Steel armour: read off the sheet, whose column 0 goes on from the tools (the Java's own index was not found).
             "steel_helmet": 80, "steel_chestplate": 96, "steel_leggings": 112, "steel_boots": 128}


def item_icon_fields(contracts):
    for name, icon in ITEM_ICON.items():
        if name in contracts:
            contracts[name]["sprite"] = f"{ALL_SHEET}#{icon}"


def machine_fields(contracts):
    """BlockMachine has no setBlockBounds: every machine is a full cube. Facing: the steam oven turns to the player
    (machines.md, steam oven); the others state no facing in the notes, so none."""
    for lang, name in KEY.items():
        if not lang.startswith("machine.") or name not in contracts:
            continue
        contracts[name].setdefault("shape", "full")
        contracts[name].setdefault("facing", "horizontal" if name == "steam_oven" else "none")


def aesthetic_fields(contracts):
    for name, index in CUBE_TEXTURE.items():
        contracts[name].update({"shape": "full", "faces": {"all": f"{ALL_SHEET}#{index}"},
                                "java": f"BlockCube: CubeClass TEXTURE {index}, no setBlockBounds"})
    for name, index in ORE_TEXTURE.items():
        contracts[name].update({"shape": "full", "faces": {"all": f"{ALL_SHEET}#{index}"},
                                "java": f"BlockOre: EnumOre texture {index}, no setBlockBounds"})
    for name, index in POST_TEXTURE.items():
        contracts[name].update({"shape": POST_SHAPE, "faces": {"all": f"{ALL_SHEET}#{index}"},
                                "java": f"BlockPost#e: EnumPost texture {index}"})
    for colour in COLOUR_ORDER:
        contracts[f"{colour}_metal_post"].update({"shape": POST_SHAPE, "facing": "none",  # BlockPost: no placement turn
                                                  "faces": {"all": f"{ALL_SHEET}#{240 + COLOUR_ORDER.index(colour)}"},
                                                  "java": f"BlockPostMetal: 240 + EnumColor ordinal {COLOUR_ORDER.index(colour)}"})
    for name, index in WALL_TEXTURE.items():
        if name not in contracts:  # removed from names.py as a duplicate of a vanilla wall
            continue
        contracts[name].update({"faces": {"all": f"{ALL_SHEET}#{index}"}, "facing": "none",
                                "shape": [4, 0, 4, 12, 16, 12],  # vanilla wall post, 16 high (lead's brief)
                                "java": f"BlockRailcraftWall: EnumWall texture {index}"})
    for name, icon in CART_ICON.items():
        contracts[name]["sprite"] = f"{ALL_SHEET}#{icon}"
    contracts["creosote_bucket"].update({"sprite": f"{CONTAINERS}#1", "max_stack": 1,
                                         "java": "ItemLiquidContainer icon 1, d(1)"})
    contracts["creosote_bottle"].update({"sprite": f"{CONTAINERS}#2", "max_stack": 64,
                                         "java": "ItemLiquidContainer icon 2, no d() (default 64)"})
# Screens (planning/mods/railcraft.parts/loaders.md section 12 and the alpha/beta screens): size, and the block's own
# slots in slot order (no player inventory). Blocks not listed here have no screen the notes give.
FILTERS_9 = [(x, y) for y in (26, 44, 62) for x in (8, 26, 44)]
BUFFER_9 = [(x, y) for y in (26, 44, 62) for x in (116, 134, 152)]
GRID_ROW = lambda x0, y0: [(x0 + c * 18, y0 + r * 18) for r in range(3) for c in range(3)]  # noqa: E731
ITEM_LOADER = FILTERS_9 + [(71, 26), (89, 26)] + BUFFER_9
ENERGY = [(8, 17), (8, 53), (152, 8), (152, 26), (152, 44), (152, 62)]
ROLLING = [(93, 27), (124, 35)] + GRID_ROW(30, 17)
TANK = [(116, 21), (116, 56)]
SCREENS = {
    "loader_item": ([176, 166], ITEM_LOADER), "unloader_item": ([176, 166], ITEM_LOADER),
    "loader_liquid": ([176, 166], [(45, 21), (63, 21), (134, 21), (134, 56)]),
    "unloader_liquid": ([176, 166], [(53, 39), (89, 29), (89, 47), (134, 21), (134, 56)]),
    "loader_energy": ([176, 166], ENERGY), "unloader_energy": ([176, 166], ENERGY),
    "dispenser_cart": ([176, 140], [(62, 24), (80, 24), (98, 24)]),
    "dispenser_train": ([176, 198], [(8 + i * 18, 31) for i in range(9)] +
                        [(8 + c * 18, 67 + r * 18) for r in range(2) for c in range(9)]),
    "feed_station": ([176, 140], [(60, 24)]),
    "world_anchor": ([176, 140], [(60, 24)]), "personal_anchor": ([176, 140], [(60, 24)]),
    "coke_oven": ([176, 166], [(16, 43), (62, 43), (149, 57), (149, 22)]),
    "blast_furnace": ([176, 166], [(56, 17), (56, 53), (116, 35)]),
    "rolling_machine": ([176, 166], ROLLING),
    "steam_oven": ([176, 166], GRID_ROW(8, 17) + GRID_ROW(116, 17)),
    "rock_crusher": ([176, 166], GRID_ROW(8, 21) + GRID_ROW(98, 21)),
    "turbine": ([176, 140], [(60, 24)]),
    "tank_water": ([176, 166], TANK), "tank_iron_wall": ([176, 166], TANK),
    "tank_iron_gauge": ([176, 166], TANK), "tank_iron_valve": ([176, 166], TANK),
    "boiler_firebox_solid": ([176, 166], [(143, 21), (143, 56), (62, 39), (89, 20), (89, 38), (89, 56)]),
    "boiler_firebox_liquid": ([176, 166], [(143, 21), (143, 56)]),
    "engine_steam_low": ([176, 166], []), "engine_steam_high": ([176, 166], []),
    # EnumGui DETECTOR_* and client/gui/GuiDetector*: the filter slots (ContainerDetector*)
    "detector_item": ([176, 166], [(8 + i * 18, 61) for i in range(9)]),
    "detector_advanced": ([176, 140], [(8 + i * 18, 24) for i in range(9)]),  # ContainerDetectorAdvanced
    # Client-only GUIs (EnumGui hasContainer false, no container class): size from the GUI class, no slots.
    "detector_animal": ([256, 88], []), "detector_train": ([176, 88], []), "detector_villager": ([176, 105], []),
    "launcher_track": ([176, 88], []), "priming_track": ([176, 88], []), "embarking_track": ([176, 88], []),
    # GuiAspectAction and GuiBoxController/Capacitor: GuiBasic(label), no container
    "signal_box_controller": ([176, 88], []), "signal_box_capacitor": ([176, 88], []),
    "signal_box_receiver": ([176, 88], []), "signal_box_block_relay": ([176, 88], []), "switch_motor": ([176, 88], []),
    "engine_steam_hobby": ([176, 166], [(62, 39), (143, 21), (143, 56)]),  # ContainerEngineSteamHobby: fuel, water, output
    "loader_item_advanced": ([176, 166], ITEM_LOADER), "unloader_item_advanced": ([176, 166], ITEM_LOADER),  # ContainerItemLoader
    "detector_tank": ([176, 140], [(26, 24)]), "detector_sheep": ([176, 140], [(60, 24)]),
    "detector_locomotive": ([176, 170], [(35, 26), (35, 52)]),
}
# Blocks with no EnumGui entry (no container, no screen in the Java): gui null.
NO_SCREEN = {"detector_age", "detector_any", "detector_empty", "detector_mob", "detector_player", "detector_powered",
             "detector_explosive", "detector_energy", "block_signal", "block_signal_dual", "signal_distant",
             "signal_distant_dual", "switch_lever", "boiler_tank_pressure_low", "boiler_tank_pressure_high", "elevator_track"}


def screen_fields(contracts):
    for name in list(contracts):  # posts, walls and the sentinel open no screen (BlockPost, BlockRailcraftWall, TileSentinel)
        if name.endswith(("_post", "_wall")) or name in ("anchor_sentinel", *NO_SCREEN):
            contracts[name]["gui"] = None
    for name, (size, slots) in SCREENS.items():
        if name in contracts:
            contracts[name]["gui"] = {"size": size, "title": contracts[name]["name"], "slots": [list(x) for x in slots]}


# Faces from the texture notes (planning/mods/railcraft.parts/machines.md, loaders.md): sheet index per face, the
# texture(side) rule with the structure invalid or absent. "front" is the facing side (rule 1 of loaders.md).
NOTE_FACES = {
    "tank_water": {"bottom": 214, "top": 214, "side": 213},
    "rolling_machine": {"bottom": 186, "top": 188, "side": 187},
    "tank_iron_gauge": {"all": 36},
    "tank_iron_wall": {"bottom": 19, "top": 19, "side": 20},
    "boiler_firebox_liquid": {"bottom": 115, "top": 115, "side": 116},
    "boiler_tank_pressure_high": {"bottom": 113, "top": 113, "side": 114},
    "boiler_tank_pressure_low": {"bottom": 97, "top": 97, "side": 98},
    "unloader_item": {"bottom": 154, "top": 156, "side": 155},
    "loader_liquid": {"bottom": 28, "top": 26, "side": 24},
    "world_anchor": {"bottom": 169, "top": 169, "side": 201},
    "personal_anchor": {"bottom": 167, "top": 167, "side": 199},
    "anchor_sentinel": {"bottom": 200, "top": 200, "side": 184},
    "loader_item_advanced": {"bottom": 122, "top": 122, "front": 124, "side": 123},
    "unloader_item_advanced": {"bottom": 138, "top": 138, "front": 140, "side": 139},
    "loader_energy": {"bottom": 202, "top": 202, "front": 204, "side": 203},
    "unloader_energy": {"bottom": 218, "top": 218, "front": 220, "side": 219},
    "dispenser_cart": {"bottom": 106, "top": 106, "front": 108, "side": 107},
    "dispenser_train": {"bottom": 231, "top": 231, "front": 233, "side": 232},
}


def note_faces(contracts):
    for name, sides in NOTE_FACES.items():
        contracts[name]["faces"] = {k: f"{MACHINES}#{v}" for k, v in sides.items()}



# Shape (16ths, from the setBlockBounds / getCollisionBoundingBoxFromPool of the tile or block class), facing (the
# facing a tile sets: horizontal for a wrench or the side it was placed on, none for none) and faces (EnumSignal's
# primary sprite on railcraft.png; the sheet of each track's texture file). Where the Java's state varies, the
# default state is used and the rest is left to the scenarios.
RAIL_SHEET = "railcraft/client/textures/railcraft.png"
SIGNAL_SHAPE = {"signal": [2.4, 5.6, 2.4, 13.6, 16, 13.6], "dual": [2.4, 0, 2.4, 13.6, 16, 13.6],
                "box": [1.6, 0, 1.6, 14.4, 15.2, 14.4], "switch": [3.2, 0, 3.2, 12.8, 12.8, 12.8]}
GEOMETRY = {
    "block_signal": (SIGNAL_SHAPE["signal"], "horizontal", 55),  # TileSignalBase; EnumSignal BLOCK_SIGNAL 55
    "signal_distant": (SIGNAL_SHAPE["signal"], "horizontal", 55),  # DISTANT_SIGNAL 55
    "block_signal_dual": (SIGNAL_SHAPE["dual"], "horizontal", 56),  # TileSignalDualHeadBlockSignal 0..1 high; DUAL 56
    "signal_distant_dual": (SIGNAL_SHAPE["dual"], "horizontal", 56),  # TileSignalDualHeadDistantSignal; DUAL_DISTANT 56
    "signal_box_controller": (SIGNAL_SHAPE["box"], "none", None), "signal_box_capacitor": (SIGNAL_SHAPE["box"], "none", None),
    "signal_box_receiver": (SIGNAL_SHAPE["box"], "none", None), "signal_box_block_relay": (SIGNAL_SHAPE["box"], "none", None),
    "switch_lever": (SIGNAL_SHAPE["switch"], "horizontal", 42),  # TileSwitchBase; facing set by findTrack
    "switch_motor": (SIGNAL_SHAPE["switch"], "horizontal", 42),
    "buffer_stop_track": ([1, 0, 1, 15, 16, 15], "none", None),  # TrackBufferStop collision box
    "suspended_track": ([0, 0, 0, 16, 2, 16], "none", None),  # no override: BlockTrack flat 0.125
    "elevator_track": ([0, 0, 14, 16, 16, 16], "horizontal", None),  # BlockTrackElevator meta 2 (north wall)
}


# Signal boxes (RenderSignalBox.renderBlock): bottom and top take the secondary texture of their EnumSignal (BOX_BLOCK_RELAY
# 117, BOX_CAPACITOR 101, BOX_CONTROLLER 119, BOX_RECEIVER 120); the sides take the primary 88 plus the aspect offset.
BOX_TOP = {"signal_box_block_relay": 117, "signal_box_capacitor": 101, "signal_box_controller": 119, "signal_box_receiver": 120}


def outline_fields(contracts):
    for name, (shape, facing, sprite) in GEOMETRY.items():
        contracts[name]["shape"] = shape
        contracts[name]["facing"] = facing
        if sprite is not None:
            contracts[name]["faces"] = {"all": f"{RAIL_SHEET}#{sprite}"}
    for name, top in BOX_TOP.items():
        contracts[name]["faces"] = {"top": f"{RAIL_SHEET}#{top}", "bottom": f"{RAIL_SHEET}#{top}", "side": f"{RAIL_SHEET}#92"}
    contracts["elevator_track"]["faces"] = {"all": "railcraft/client/textures/tracks.png#85"}  # 84 + 1 unpowered, placed
    # Engines draw their body with RenderPneumaticEngine from one file per engine (buildrust engines use files too).
    for name, file in (("engine_steam_low", "steam_low"), ("engine_steam_high", "steam_high"), ("engine_steam_hobby", "steam_hobby")):
        contracts[name]["faces"] = {"all": f"railcraft/client/textures/engines/{file}.png"}
    # steam oven: the invalid-structure faces (machines.md); the valid-structure front differs per position
    contracts["steam_oven"]["faces"] = {"bottom": f"{MACHINES}#226", "top": f"{MACHINES}#226", "side": f"{MACHINES}#243"}


# Display blocks: the block a Railcraft cart shows inside it (gen_carts.py). No item, no GUI, never placed.
# Faces are the sprites the Java renderers bind (carts.md section 8); the port's models use the same cells.
CART_TEX = "railcraft/client/textures/carts"
CELL = "railcraft/client/textures/railcraft.png"
SIDES = ("north", "south", "west", "east")
def _faces(all_=None, up=None, down=None, side=None):
    if all_:
        return {"all": all_}
    return {"up": up, "down": down, **{d: side for d in SIDES}}
DISPLAY = {
    "cart_anchor": ("Anchor Cart Display", "anchor cart block (EntityCartAnchor#getBlockTextureOnSide), machines.png 185 (ticket) / 169 (idle), sides 201",
                    _faces(up=f"{MACHINES}#169", down=f"{MACHINES}#169", side=f"{MACHINES}#201")),
    "cart_anchor_personal": ("Personal Anchor Cart Display", "personal anchor cart block, machines.png 183 (ticket) / 167 (idle), sides 199 (gen_carts.py ANCHORS)",
                             _faces(up=f"{MACHINES}#167", down=f"{MACHINES}#167", side=f"{MACHINES}#199")),
    "cart_bore": ("Tunnel Bore Cart Display (no head)", "RenderTunnelBore with setRenderBoreHead(false), tunnel_bore_iron.png",
                  _faces(all_=f"{CART_TEX}/tunnel_bore_iron.png")),
    "cart_bore_iron": ("Iron Tunnel Bore Display", "RenderTunnelBore with head, carts/tunnel_bore_iron.png",
                       _faces(all_=f"{CART_TEX}/tunnel_bore_iron.png")),
    "cart_bore_steel": ("Steel Tunnel Bore Display", "RenderTunnelBore with head, carts/tunnel_bore_steel.png",
                        _faces(all_=f"{CART_TEX}/tunnel_bore_steel.png")),
    "cart_bore_diamond": ("Diamond Tunnel Bore Display", "RenderTunnelBore with head, carts/tunnel_bore_diamond.png",
                          _faces(all_=f"{CART_TEX}/tunnel_bore_diamond.png")),
    "cart_energy": ("Energy Cart Display", "EntityCartEnergy getBlock (IC2 block); fallback when IC2 is not loaded: railcraft.png 31",
                    _faces(all_=f"{CELL}#31")),
    "cart_gift": ("Gift Cart Display", "SubRenderCartGift, railcraft.png 186",
                  _faces(all_=f"{CELL}#186")),
    "cart_locomotive": ("Steam Locomotive Display", "steam locomotive model, carts/loco_steam_1..3.png (section 3)",
                        _faces(all_=f"{CART_TEX}/loco_steam_1.png")),
    "cart_tank": ("Tank Cart Display", "SubRenderCartTank, TANK_TEXTURE: railcraft.png 230 (top, bottom), 229 (sides)",
                  _faces(up=f"{CELL}#230", down=f"{CELL}#230", side=f"{CELL}#229")),
    "cart_track_relayer": ("Track Relayer Cart Display", "SubRenderCartMaintance, railcraft.png 224 (down, up), 225 (north, south), 226 (west, east)",
                           {"down": f"{CELL}#224", "up": f"{CELL}#224", "north": f"{CELL}#225", "south": f"{CELL}#225",
                            "west": f"{CELL}#226", "east": f"{CELL}#226"}),
    "cart_undercutter": ("Undercutter Cart Display", "SubRenderCartMaintance, railcraft.png 208 on every face",
                         _faces(all_=f"{CELL}#208")),
}
# The drawn box of each model (gen_carts.py): a cube, or the bore and locomotive hulls, which extend past the cube
# as the Java draws them in the cart; the relayer and undercutter light and base sit above the cube.
DISPLAY_SHAPE = {"cart_bore": [-15.04, -5.44, -3.52, 32, 16.16, 19.52],
                 "cart_bore_iron": [-16, -5.44, -3.52, 32, 21.44, 19.52],
                 "cart_bore_steel": [-16, -5.44, -3.52, 32, 21.44, 19.52],
                 "cart_bore_diamond": [-16, -5.44, -3.52, 32, 21.44, 19.52],
                 "cart_locomotive": [-5, -2.5, -1, 21, 18.5, 17],
                 "cart_track_relayer": [0, 0, 0, 16, 18, 16], "cart_undercutter": [0, 0, 0, 16, 18, 16]}
DISPLAY_CONTRACTS = {n: {"id": n, "name": name, "java": java, "shape": DISPLAY_SHAPE.get(n, "full"), "facing": "none",
                         "gui": None, "faces": faces} for n, (name, java, faces) in DISPLAY.items()}


def main():
    FOLDER.mkdir(parents=True, exist_ok=True)
    block_outline, block_contracts = block_entries()
    item_outline, item_contracts = item_entries()
    contracts = {**block_contracts, **item_contracts, **DISPLAY_CONTRACTS}
    aesthetic_fields(contracts)
    note_faces(contracts)
    outline_fields(contracts)
    detector_fields(contracts)
    screen_fields(contracts)
    item_icon_fields(contracts)
    machine_fields(contracts)
    entries = {e["id"]: e for e in block_outline + item_outline}
    for name_id, base in contracts.items():
        base.update(EXTRA.get(name_id, {}))
        entries.setdefault(name_id, {"id": name_id, "name": base["name"], "java": base.get("java", ""), "attributes": []})
    outline = {"mod": MOD,
               "blocks": [entries[i] for i in BLOCKS] + [
                   {"id": n, "name": c["name"], "java": c["java"], "attributes": []} for n, c in DISPLAY_CONTRACTS.items()],
               "items": [entries[i] for i in ITEMS]}
    write(OUTLINE, outline)
    for name, base in contracts.items():
        write(FOLDER / f"{name}.json", contract_for(name, base, {}))
    print(len(outline["blocks"]), "block entries,", len(outline["items"]), "item entries;",
          len(contracts), "contract files")


if __name__ == "__main__":
    main()

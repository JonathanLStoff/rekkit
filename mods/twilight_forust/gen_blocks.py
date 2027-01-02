import json

from gen_lib import (ASSETS, CONTENT, DATA, GLASS, GRASS, LANG, MOD, SHEARS, SILK, STONE, TEXTURE_DIR, TEXTURES, WOOD,
                     block as lib_block, blockstate, boxes, both, chance, check_states, column, cross, cube, declare, DECLARED, drop, held,
                     loot, model, naga_loot, neg, pool, self_loot, tag, tx, write, write_tags)

def block(name, template, *, hardness, resistance=0, blast=None, **kw):
    if blast is None:
        blast = resistance if resistance == hardness else round(resistance * 0.6, 4)
    return lib_block(name, template, hardness=hardness, resistance=blast, **kw)


TWILIGHT_WOODS = ("twilight_oak", "canopy", "mangrove", "darkwood")
MAGIC_WOODS = ("timewood", "transwood", "minewood", "sortingwood")
LEAF_WOODS = ("twilight_oak", "canopy", "mangrove", "rainbow_oak", "darkwood") + MAGIC_WOODS
SAPLINGS = ("twilight_oak", "canopy", "mangrove", "darkwood", "robust_twilight_oak", "timewood", "transwood",
            "minewood", "sortingwood", "rainbow_oak")
FACINGS = ("down", "up", "north", "south", "west", "east")
CRITTER_BOXES = {
    "firefly": {"west": (0, 3, 6, 5, 13, 10), "east": (11, 3, 6, 16, 13, 10), "north": (6, 3, 0, 10, 13, 5),
                "south": (6, 3, 11, 10, 13, 16), "down": (6, 0, 3, 10, 5, 13), "up": (6, 11, 3, 10, 16, 13)},
    "moonworm": {"west": (0, 4, 4, 4, 12, 12), "east": (12, 4, 4, 16, 12, 12), "north": (4, 4, 0, 12, 12, 4),
                 "south": (4, 4, 12, 12, 12, 16), "down": (4, 0, 4, 12, 4, 12), "up": (4, 12, 4, 12, 16, 12)},
}
CRITTER_BOXES["cicada"] = CRITTER_BOXES["firefly"]
CRITTER_LIGHT = {"firefly": 15, "cicada": 0, "moonworm": 14}
TURN_Y = {"north": 0, "east": 90, "south": 180, "west": 270}
BOOL = ("false", "true")
NONE = {"default": []}


def px(*parts):
    return [[v / 16 for v in part] for part in parts]


def log_axis(name, model_name):
    blockstate(name, {"axis=y": (model_name, {}), "axis=x": (model_name, {"x": 90, "y": 90}),
                      "axis=z": (model_name, {"x": 90})})


def logs():
    for wood in TWILIGHT_WOODS + MAGIC_WOODS:
        name = f"{wood}_log"
        magic = wood in MAGIC_WOODS
        block(name, "oak_log", hardness=2.0, resistance=2.0, sound=WOOD, tool="axe", light=0)
        column(name, f"{wood}_log_top", f"{wood}_log")
        log_axis(name, name)
        DECLARED[name] = {"axis"}
        held(name, f"block/{name}")
        self_loot(name)
        tag("minecraft/tags/block/logs", name)
        tag("c/tags/block/logs", name)


PLAINS_GRASS = 0x91BD59


def halved_mix(fixed):
    return ((PLAINS_GRASS & 0xFEFEFE) + fixed) // 2


def blend_mean(a, b):
    return sum((x + y) // 2 << s for x, y, s in zip(a, b, (16, 8, 0)))


LEAF_COLOUR = {
    "twilight_oak": PLAINS_GRASS,
    "canopy": halved_mix(4627046),
    "mangrove": halved_mix(12641940),
    "rainbow_oak": 0x7F7F7F,
    "timewood": blend_mean((106, 156, 23), (251, 108, 27)),
    "transwood": blend_mean((108, 204, 234), (96, 107, 121)),
    "minewood": blend_mean((252, 241, 68), (237, 172, 9)),
    "sortingwood": 3558403,
}
LEAF_TINTED = tuple(f"{wood}_leaves" for wood in LEAF_COLOUR)


def leaf_model(name, texture):
    faces = {s: {"texture": "#all", "cullface": s, **({"tintindex": 0} if name in LEAF_TINTED else {})}
             for s in FACINGS}
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"all": texture, "particle": texture},
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}],
        "render_type": "minecraft:cutout",
    })


def leaves():
    for wood in LEAF_WOODS:
        name = f"{wood}_leaves"
        block(name, "oak_leaves", hardness=0.2, resistance=0.2, sound=GRASS, tool="hoe", opacity=2)
        leaf_model(name, tx(name) if wood in MAGIC_WOODS else "minecraft:block/oak_leaves")
        simple(name)
        held(name, f"block/{name}")
        if name in LEAF_TINTED:
            write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:block/{name}",
                                                           "tints": [{"type": f"{MOD}:leaf_colour",
                                                                      "default": LEAF_COLOUR[wood]}]}})
        sapling = f"{wood}_sapling"
        if wood == "rainbow_oak":
            sapling = "rainbow_oak_sapling"
        rate = 1 / 20 if wood == "mangrove" else 1 / 40
        loot(name, pool(drop(name), condition=SILK), pool(drop(sapling), condition=both(neg(SILK), chance(rate))))
        tag("minecraft/tags/block/leaves", name)
        tag("c/tags/block/leaves", name)
        tag("minecraft/tags/block/mineable/hoe", name)


def hearts():
    for name in ("timewood_clock", "heart_of_transformation", "minewood_core", "sortingwood_engine"):
        block(name, "oak_log", hardness=2.0, resistance=2.0, sound=WOOD, tool="axe")
        cube(name, name, top=None)
        cube(f"{name}_on", f"{name}_on")
        blockstate(name, {"active=false": (name, {}), "active=true": (f"{name}_on", {})})
        declare(name, {"active": BOOL}, {"active": "false"})
        held(name, f"block/{name}")
        self_loot(name)
        state_light(name, "active", {"true": 15, "false": 0})


def saplings():
    for wood in SAPLINGS:
        name = f"{wood}_sapling"
        block(name, "oak_sapling", hardness=0, resistance=0, sound=GRASS, opacity=0)
        cross(name, name)
        simple(name)
        held(name, f"block/{name}")
        self_loot(name)
        tag("minecraft/tags/block/saplings", name)
        tag("c/tags/block/saplings", name)


def plants():
    for name, light in (("fiddlehead", 0), ("mushgloom", 3), ("torchberry_plant", 8), ("root_strands", 0)):
        block(name, "short_grass", hardness=0, resistance=0, sound=GRASS, light=light, opacity=0)
        cross(name, name, tinted=name == "fiddlehead")
        outline = px([2, 0, 2, 14, 13, 14])
        declare(name, {}, {}, outline={"default": outline}, collision=NONE)
        simple(name)
        held(name, f"block/{name}")
        if name == "torchberry_plant":
            loot(name, pool(drop(name), condition=SHEARS), pool(drop("torchberries"), condition=neg(SHEARS)))
        elif name == "root_strands":
            loot(name, pool(drop(name), condition=SHEARS))
        else:
            self_loot(name)


def simple(name):
    blockstate(name, {"": (name, {})})


def roots():
    for name in ("roots", "liveroot_block"):
        block(name, "oak_log", hardness=2.0, resistance=2.0, sound=GRASS, tool="axe")
        cube(name, name)
        simple(name)
        held(name, f"block/{name}")


def hedge():
    block("hedge", "oak_leaves", hardness=2.0, resistance=10.0, sound=GRASS, tool="hoe", opacity=6)
    boxes("hedge", "hedge", (0, 0, 0, 16, 15, 16), render="minecraft:cutout")
    simple("hedge")
    declare("hedge", {}, {}, outline={"default": px((0, 0, 0, 16, 15, 16))}, collision={"default": px((0, 0, 0, 16, 15, 16))})
    held("hedge", "block/hedge")
    loot("hedge")
    tag("minecraft/tags/block/mineable/hoe", "hedge")


def mazestone():
    spec = {
        "mazestone": ("mazestone", None),
        "mazestone_brick": ("mazestone_brick", None),
        "chiseled_mazestone": ("chiseled_mazestone", "chiseled_mazestone_top"),
        "decorative_mazestone_brick": ("decorative_mazestone_brick", None),
        "cracked_mazestone_brick": ("cracked_mazestone_brick", None),
        "mossy_mazestone_brick": ("mossy_mazestone_brick", None),
        "mazestone_mosaic": ("mazestone_brick", "mazestone_mosaic"),
        "mazestone_border": ("mazestone_brick", "mazestone_border"),
    }
    for name, (side, top) in spec.items():
        block(name, "stone", hardness=100, resistance=5, sound=STONE, tool="pickaxe")
        cube(name, side, top=top)
        simple(name)
        held(name, f"block/{name}")
        self_loot(name)
        tag("minecraft/tags/block/mineable/pickaxe", name)


def towerwood():
    block("towerwood_planks", "oak_planks", hardness=40, resistance=10, sound=WOOD, tool="pickaxe")
    tag("minecraft/tags/block/planks", "towerwood_planks")
    for name in ("towerwood_planks", "encased_towerwood", "cracked_towerwood", "mossy_towerwood", "infested_towerwood"):
        if name != "towerwood_planks":
            block(name, "stone", hardness=40, resistance=10, sound=STONE, tool="pickaxe")
        cube(name, name)
        simple(name)
        held(name, f"block/{name}")
        tag("minecraft/tags/block/mineable/pickaxe", name)
        if name == "infested_towerwood":
            loot(name)
        else:
            self_loot(name)


def tower_devices():
    block("reappearing_block", "stone", hardness=10, resistance=35, sound=STONE)
    cube("reappearing_block", "reappearing_block")
    cube("reappearing_block_on", "reappearing_block_on")
    model("reappearing_block_vanished", "block")
    blockstate("reappearing_block", {
        "active=false,vanished=false": ("reappearing_block", {}),
        "active=true,vanished=false": ("reappearing_block_on", {}),
        "active=false,vanished=true": ("reappearing_block_vanished", {}),
        "active=true,vanished=true": ("reappearing_block_vanished", {}),
    })
    gone = {"property": "vanished", "default": px([0, 0, 0, 16, 16, 16]), "values": {"true": []}}
    declare("reappearing_block", {"active": BOOL, "vanished": BOOL}, {"active": "false", "vanished": "false"},
            outline=gone, collision=gone)
    held("reappearing_block", "block/reappearing_block")
    self_loot("reappearing_block")

    block("vanishing_block", "stone", hardness=-1, blast=6000, sound=STONE)
    cube("vanishing_block", "vanishing_block")
    model("vanishing_block_vanished", "block")
    blockstate("vanishing_block", {"active=false": ("vanishing_block", {}), "active=true": ("vanishing_block_vanished", {})})
    gone = {"property": "active", "default": px([0, 0, 0, 16, 16, 16]), "values": {"true": []}}
    declare("vanishing_block", {"active": BOOL}, {"active": "false"}, outline=gone, collision=gone)
    held("vanishing_block", "block/vanishing_block")
    self_loot("vanishing_block")

    block("locked_vanishing_block", "stone", hardness=-1, blast=6000000, sound=STONE)
    cube("locked_vanishing_block", "locked_vanishing_block")
    cube("locked_vanishing_block_unlocked", "locked_vanishing_block_unlocked")
    blockstate("locked_vanishing_block", {"locked=true": ("locked_vanishing_block", {}),
                                          "locked=false": ("locked_vanishing_block_unlocked", {})})
    declare("locked_vanishing_block", {"locked": BOOL}, {"locked": "true"})
    held("locked_vanishing_block", "block/locked_vanishing_block")
    self_loot("locked_vanishing_block")

    block("tower_builder", "stone", hardness=10, resistance=35, sound=STONE, tool="pickaxe")
    cube("tower_builder", "tower_builder")
    cube("tower_builder_on", "tower_builder_on")
    blockstate("tower_builder", {"state=idle": ("tower_builder", {}), "state=active": ("tower_builder_on", {}),
                                 "state=timeout": ("tower_builder", {})})
    declare("tower_builder", {"state": ("idle", "active", "timeout")}, {"state": "idle"})
    held("tower_builder", "block/tower_builder")
    self_loot("tower_builder")
    tag("minecraft/tags/block/mineable/pickaxe", "tower_builder")

    block("built_tower_block", "glass", hardness=50, resistance=2000, sound=GLASS, tool="pickaxe")
    cube("built_tower_block", "built_tower_block", render="minecraft:translucent")
    boxes("built_tower_block_small", "built_tower_block", (6, 6, 6, 10, 10, 10), render="minecraft:translucent")
    blockstate("built_tower_block", {"active=false": ("built_tower_block_small", {}), "active=true": ("built_tower_block", {})})
    built = {"property": "active", "default": px((6, 6, 6, 10, 10, 10)), "values": {"true": px((0, 0, 0, 16, 16, 16))}}
    declare("built_tower_block", {"active": BOOL}, {"active": "false"}, outline=built, collision=built)
    held("built_tower_block", "block/built_tower_block")
    loot("built_tower_block")

    block("anti_builder", "stone", hardness=10, resistance=35, sound=STONE, tool="pickaxe", light=10)
    cube("anti_builder", "anti_builder")
    simple("anti_builder")
    held("anti_builder", "block/anti_builder")
    loot("anti_builder")
    tag("minecraft/tags/block/mineable/pickaxe", "anti_builder")

    block("anti_built_block", "glass", hardness=50, resistance=2000, sound=GLASS, tool="pickaxe")
    cube("anti_built_block", "anti_built_block", render="minecraft:translucent")
    simple("anti_built_block")
    held("anti_built_block", "block/anti_built_block")
    loot("anti_built_block")


NAGA_SIDES = ("down", "up", "north", "south", "west", "east")
NAGA_SPRITE = {64: "nagastone_head_side", 65: "nagastone_head_side", 66: "nagastone_body_end",
               67: "nagastone_head_front", 68: "nagastone_head_top", 69: "nagastone_top",
               70: "nagastone_body_end", 71: "nagastone_top", 72: "nagastone_corner_inner",
               73: "nagastone_corner_outer", 74: "nagastone_corner_inner", 75: "nagastone_corner_outer",
               76: "nagastone_body_end", 77: "nagastone_body_side", 78: "nagastone_body_end",
               79: "nagastone_corner_outer"}
NAGA_FACES = {
    0: (70, 68, 67, 66, 64, 65), 1: (70, 68, 66, 67, 65, 64), 2: (70, 68, 65, 64, 67, 66), 3: (70, 68, 64, 65, 66, 67),
    4: (66, 68, 66, 78, 72, 73), 5: (66, 68, 76, 66, 73, 72), 6: (66, 68, 73, 72, 66, 76), 7: (66, 68, 72, 73, 78, 66),
    8: (70, 66, 66, 76, 74, 75), 9: (70, 66, 78, 66, 75, 74), 10: (70, 66, 75, 74, 66, 76), 11: (70, 66, 74, 75, 76, 66),
    12: (71, 69, 77, 77, 66, 66), 13: (71, 69, 66, 66, 77, 77), 14: (66, 66, 77, 77, 77, 77), 15: (66, 79, 77, 77, 77, 77),
}
NAGA_STATES = [str(i) for i in range(16)]


def nagastone_joins():
    for i, faces in NAGA_FACES.items():
        write(ASSETS / f"models/block/nagastone_s{i}.json", {
            "parent": "minecraft:block/cube",
            "textures": {side: f"{MOD}:block/{NAGA_SPRITE[t]}" for side, t in zip(NAGA_SIDES, faces)}})
    blockstate("nagastone", {f"shape={i}": (f"nagastone_s{i}", {}) for i in range(16)})
    declare("nagastone", {"shape": tuple(NAGA_STATES)}, {"shape": "0"})


def fire_and_nagastone():
    block("fire_jet", "stone", hardness=1.5, resistance=10, sound=STONE, tool="pickaxe")
    for state, side in (("idle", "fire_jet_side"), ("popping", "fire_jet_side_popping"), ("flame", "fire_jet_side_flame")):
        cube(f"fire_jet_{state}", side, top="fire_jet_top")
    blockstate("fire_jet", {f"state={s}": (f"fire_jet_{s}", {}) for s in ("idle", "popping", "flame")})
    declare("fire_jet", {"state": ("idle", "popping", "flame")}, {"state": "idle"})
    held("fire_jet", "block/fire_jet_idle")
    self_loot("fire_jet")
    tag("minecraft/tags/block/mineable/pickaxe", "fire_jet")

    block("smoking_block", "stone", hardness=1.5, resistance=10, sound=STONE, tool="pickaxe")
    cube("smoking_block", "smoking_block")
    simple("smoking_block")
    held("smoking_block", "block/smoking_block")
    self_loot("smoking_block")
    tag("minecraft/tags/block/mineable/pickaxe", "smoking_block")

    block("nagastone", "stone", hardness=1.5, resistance=10, sound=STONE, tool="pickaxe")
    nagastone_joins()
    held("nagastone", "block/nagastone_s0")
    naga_loot("nagastone")
    tag("minecraft/tags/block/mineable/pickaxe", "nagastone")

    block("nagastone_head", "stone", hardness=1.5, resistance=10, sound=STONE, tool="pickaxe")
    write(ASSETS / "models/block/nagastone_head.json", {
        "parent": "minecraft:block/orientable",
        "textures": {"top": f"{MOD}:block/nagastone_head_top", "front": f"{MOD}:block/nagastone_head_front",
                     "side": f"{MOD}:block/nagastone_head_side"}})
    blockstate("nagastone_head", {f"facing={f}": ("nagastone_head", {"y": t} if t else {})
                                  for f, t in TURN_Y.items()})
    declare("nagastone_head", {"facing": tuple(TURN_Y)}, {"facing": "north"})
    held("nagastone_head", "block/nagastone_head")
    self_loot("nagastone_head")
    tag("minecraft/tags/block/mineable/pickaxe", "nagastone_head")


def spawners_and_trophy():
    for name in ("naga_spawner", "lich_spawner", "hydra_spawner"):
        block(name, "stone", hardness=20, resistance=10, sound=STONE)
        cube(name, name, render="minecraft:cutout")
        simple(name)
        held(name, f"block/{name}")
        tag("minecraft/tags/block/mineable/pickaxe", name)
        loot(name)
    block("hydra_trophy", "stone", hardness=0, resistance=0, sound=STONE, opacity=0)
    boxes("hydra_trophy_floor", "hydra_trophy", (4, 0, 4, 12, 8, 12), render="minecraft:cutout")
    boxes("hydra_trophy_wall_ns", "hydra_trophy", (4, 4, 0, 12, 12, 16), render="minecraft:cutout")
    boxes("hydra_trophy_wall_ew", "hydra_trophy", (0, 4, 4, 16, 12, 12), render="minecraft:cutout")
    states = {f"face=floor,facing={f}": ("hydra_trophy_floor", {"y": t} if t else {}) for f, t in TURN_Y.items()}
    states["face=wall,facing=north"] = ("hydra_trophy_wall_ns", {})
    states["face=wall,facing=south"] = ("hydra_trophy_wall_ns", {"y": 180})
    states["face=wall,facing=east"] = ("hydra_trophy_wall_ew", {})
    states["face=wall,facing=west"] = ("hydra_trophy_wall_ew", {"y": 180})
    blockstate("hydra_trophy", states)
    trophy = {"property": "face", "default": px((4, 0, 4, 12, 8, 12)),
              "values": {"floor": px((4, 0, 4, 12, 8, 12)), "wall": px((4, 4, 0, 12, 12, 16))}}
    declare("hydra_trophy", {"face": ("floor", "wall"), "facing": tuple(TURN_Y)},
            {"face": "floor", "facing": "north"}, outline=trophy, collision=trophy)
    held("hydra_trophy", "block/hydra_trophy_floor")
    self_loot("hydra_trophy")


def table_jar_critters():
    block("uncrafting_table", "crafting_table", hardness=2.5, resistance=2.5, sound=WOOD, tool="axe")
    cube("uncrafting_table", "uncrafting_table_side", top="uncrafting_table_top")
    simple("uncrafting_table")
    held("uncrafting_table", "block/uncrafting_table")
    self_loot("uncrafting_table")

    block("firefly_jar", "glass", hardness=0.3, resistance=0.3, sound=GLASS, light=8, opacity=0)
    write(ASSETS / "models/block/firefly_jar.json", {
        "textures": {"top": f"{MOD}:block/firefly_jar_top", "side": f"{MOD}:block/firefly_jar_side",
                     "particle": f"{MOD}:block/firefly_jar_side"},
        "render_type": "minecraft:cutout", "display": {},
        "elements": [{"from": [3, 0, 3], "to": [13, 16, 13], "faces": {
            "down": {"texture": "#top"}, "up": {"texture": "#top"}, "north": {"texture": "#side"},
            "south": {"texture": "#side"}, "west": {"texture": "#side"}, "east": {"texture": "#side"}}}]})
    simple("firefly_jar")
    declare("firefly_jar", {}, {}, outline={"default": px((3, 0, 3, 13, 16, 13))}, collision={"default": px((3, 0, 3, 13, 16, 13))})
    held("firefly_jar", "block/firefly_jar")
    self_loot("firefly_jar")

    for name, texture in (("firefly", "firefly_body"), ("cicada", "cicada_body"), ("moonworm", "moonworm_body")):
        block(name, "dandelion", hardness=0, resistance=0, sound=GRASS, light=CRITTER_LIGHT[name], opacity=0)
        states = {}
        for facing in FACINGS:
            part = CRITTER_BOXES[name][facing]
            boxes(f"{name}_{facing}", texture, part, render="minecraft:cutout")
            states[f"facing={facing}"] = (f"{name}_{facing}", {})
        blockstate(name, states)
        critter = {"property": "facing", "default": px(CRITTER_BOXES[name]["up"]),
                   "values": {f: px(CRITTER_BOXES[name][f]) for f in FACINGS}}
        critter["default"] = px((6.4, 0, 6.4, 9.6, 9.6, 9.6))
        declare(name, {"facing": FACINGS}, {"facing": "up"}, outline=critter, collision=NONE)
        held(name, f"block/{name}_up")
        if name in ("moonworm", "firefly"):
            loot(name)
        else:
            self_loot(name)


def portal():
    block("twilight_portal", "glass", hardness=-1, resistance=6000000, sound=GLASS, light=11, item=False)
    boxes("twilight_portal", "twilight_portal", (0, 0, 0, 16, 12, 16), render="minecraft:translucent")
    simple("twilight_portal")
    declare("twilight_portal", {}, {}, outline={"default": px((0, 0, 0, 16, 12, 16))}, collision=NONE)


def state_light(name, prop, values):
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"] |= {"light": 0, "dynamic_light": True}
    data["state_light"] = {"property": prop, "values": values}
    write(path, data)


def random_ticks(name):
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["random_ticks"] = True
    write(path, data)


def main():
    portal()
    logs()
    leaves()
    hearts()
    saplings()
    plants()
    hedge()
    roots()
    mazestone()
    towerwood()
    tower_devices()
    fire_and_nagastone()
    spawners_and_trophy()
    table_jar_critters()
    state_light("reappearing_block", "active", {"true": 4, "false": 0})
    state_light("vanishing_block", "active", {"true": 4, "false": 0})
    state_light("tower_builder", "state", {"active": 4, "idle": 0, "timeout": 0})
    state_light("fire_jet", "state", {"idle": 0, "popping": 0, "flame": 15})
    random_ticks("fire_jet")
    check_states()
    tag("minecraft/tags/block/mineable/pickaxe", "tower_translucent_replaced")
    write_tags()
    names = sorted(k for k in LANG if k.startswith(f"block.{MOD}."))
    write(CONTENT.parent / "lang" / "blocks.part.json", {k: LANG[k] for k in names})
    missing = sorted(t for t in TEXTURES if not (TEXTURE_DIR / f"{t}.png").exists())
    print(f"blocks: {len(names)}")
    print(f"missing textures ({len(missing)}): {', '.join(missing)}")


if __name__ == "__main__":
    main()

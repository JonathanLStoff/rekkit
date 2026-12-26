"""Writes the Railcraft track content (no Rust) under mods/railcraft/content/.

Run: python mods/railcraft/gen_tracks.py
Facts: planning/mods/railcraft.parts/tracks.md (Parts 1, 2, 3, 4) and the Track*.java getTextureIndex methods.
Sprites are sliced from assets/extracted/railcraft/railcraft/client/textures/tracks.png (16 x 16 cells, index = row * 16 + column).
Arrows: the sprite's marker (the cap at the top of the image) points north. reversed = false uses the base sprite,
so its marker is north; reversed = true uses the sprite whose marker is south (base + 2 powered, base + 3 unpowered).
Rail models are the vanilla rail templates, so y = 90 turns north into east, and a sprite's marker turns with it.
Model coordinates are 16ths. Gate, stop and elevator geometry is authored in the north frame and rotated the same way.
"""
import itertools
import json
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from names import BLOCKS  # noqa: E402

CONTENT = HERE / "content"
SHEET = HERE.parents[1] / "assets" / "extracted" / "railcraft" / "railcraft" / "client" / "textures" / "tracks.png"
NS = "railcraft"
BOOLV = ["false", "true"]
LOCO_MODE = {"running": 0, "idle": 1, "shutdown": 2}
LIMIT_MODE = {"max": 0, "slow": 1, "slower": 2, "slowest": 3}
ELEVATOR_CELLS = {"powered": 84, "unpowered": 85}  # BlockTrackElevator#a: cl (84) powered, cl + 1 unpowered
BASE = {"hardness": 1.05, "sounds": "minecraft:iron_block", "requires_tool": False}
SHAPES = ["north_south", "east_west", "ascending_north", "ascending_south", "ascending_east", "ascending_west",
          "south_east", "south_west", "north_west", "north_east"]
CURVES = {"south_east", "south_west", "north_west", "north_east"}
NS_CLASS = ["north_south", "ascending_north", "ascending_south", "south_east", "south_west", "north_west", "north_east"]
EW_CLASS = ["east_west", "ascending_east", "ascending_west"]
SHAPE_PART = {  # shape -> (model kind, rotation); the vanilla rail blockstate
    "north_south": ("flat", {}), "east_west": ("flat", {"y": 90}),
    "ascending_north": ("ne", {}), "ascending_south": ("sw", {}),
    "ascending_east": ("ne", {"y": 90}), "ascending_west": ("sw", {"y": 90}),
    "south_east": ("curved", {}), "south_west": ("curved", {"y": 90}),
    "north_west": ("curved", {"y": 180}), "north_east": ("curved", {"y": 270}),
}
PARENT = {"flat": "minecraft:block/rail_flat", "ne": "minecraft:block/template_rail_raised_ne",
          "sw": "minecraft:block/template_rail_raised_sw", "curved": "minecraft:block/rail_curved"}
# The game's own rail_flat.json written out; its rail_curved.json has the same geometry.
FLAT_MODEL = {"ambientocclusion": False, "elements": [{"from": [0, 1, 0], "to": [16, 1, 16], "faces": {
    "down": {"uv": [0, 16, 16, 0], "texture": "#rail"}, "up": {"uv": [0, 0, 16, 16], "texture": "#rail"}}}]}
# The outline (`setBlockBounds`): 2/16 high, half a block on a slope.
OUTLINE = {"property": "shape", "default": [[0, 0, 0, 1, 0.125, 1]],
           "values": {f"ascending_{side}": [[0, 0, 0, 1, 0.5, 1]] for side in ("north", "east", "south", "west")}}
FACE_ROT = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}}
FACES = ["down", "up", "north", "south", "west", "east"]
REINF_EXPLOSION = {"reinforced", "reinforced_boost", "launcher", "priming"}  # classes extending TrackReinforced
OWN_FILE = {}  # relative path under content -> JSON object or ("png", (name, cell))
SPRITES = {}  # track id -> sprite cells used


# Texture offsets from the Java getTextureIndex methods (relative to the track's base cell).
def on(st, key):
    return st.get(key) == "true"


def off_none(st):
    return 0


def off_two(st):  # TrackOneWay, TrackSpeedTransition
    if on(st, "powered"):
        return 2 if on(st, "reversed") else 0
    return 3 if on(st, "reversed") else 1


def off_lock_rev(st):  # TrackBoarding (TrackLockingBase, plus reversed)
    if not on(st, "powered") and not on(st, "delay"):
        return 3 if on(st, "reversed") else 1
    return 2 if on(st, "reversed") else 0


def off_lock(st):  # TrackLockingBase: holding, lockdown
    return 1 if not on(st, "powered") and not on(st, "delay") else 0


def off_ctl(st):  # TrackControl: powered XOR reversed
    return 1 if on(st, "powered") != on(st, "reversed") else 0


def off_inv(st):  # powered = base, unpowered = base + 1 (launcher, priming, boosters, disembark, embarking, couplers, whistle)
    return 0 if on(st, "powered") else 1


def off_flag(st):  # TrackBufferStop, TrackGatedOneWay
    return 1 if on(st, "reversed") else 0


def off_sw(st):  # TrackSwitch: +2 reversed, +1 switched
    return (2 if on(st, "reversed") else 0) + (1 if on(st, "switched") else 0)


def off_wye(st):  # TrackWye
    return 1 if on(st, "switched") else 0


def off_detector(st):  # TrackDetectorDirection: powered means the track is powering
    if on(st, "powered"):
        return 3 if on(st, "reversed") else 1
    return 2 if on(st, "reversed") else 0


def off_loco(st):  # TrackLocomotive: powered base + mode, unpowered base + 16 + mode
    mode = LOCO_MODE[st["mode"]]
    return mode if on(st, "powered") else 16 + mode


def off_limiter(st):  # TrackLimiter: powered base + mode, unpowered base - 16 + 3
    return LIMIT_MODE[st["mode"]] if on(st, "powered") else -13


BOOLS = lambda *names: [(n, BOOLV) for n in names]  # noqa: E731
SWITCH = BOOLS("reversed", "switched", "mirrored")
WYE = BOOLS("switched", "mirrored")
# name, base cell, properties, offset, flags (flex = flexible curves, reinf = explosion 80, gate, buffer)
TRACKS = [
    ("boarding", 0, BOOLS("powered", "reversed", "delay"), off_lock_rev, ""),
    ("boarding_train", 96, BOOLS("powered", "reversed", "delay"), off_lock_rev, ""),
    ("holding", 4, BOOLS("powered", "delay"), off_lock, ""),
    ("holding_train", 148, BOOLS("powered", "delay"), off_lock, ""),
    ("oneway", 16, BOOLS("powered", "reversed"), off_two, ""),
    ("control", 100, BOOLS("powered", "reversed"), off_ctl, ""),
    ("launcher", 36, BOOLS("powered"), off_inv, "reinf"),
    ("priming", 68, BOOLS("powered"), off_inv, "reinf"),
    ("junction", 39, [], off_none, ""),
    ("switch", 48, SWITCH, off_sw, ""),
    ("disembarking", 116, BOOLS("powered"), off_inv, ""),
    ("suspended", 253, [], off_none, ""),
    ("gated_oneway", 132, BOOLS("powered", "open", "reversed"), off_flag, "gate"),
    ("gated", 254, BOOLS("powered", "open"), off_none, "gate"),
    ("slow", 22, [], off_none, "flex"),
    ("slow_boost", 52, BOOLS("powered"), off_inv, ""),
    ("slow_junction", 38, [], off_none, ""),
    ("slow_switch", 64, SWITCH, off_sw, ""),
    ("speed", 23, [], off_none, "flex"),
    ("speed_boost", 20, BOOLS("powered"), off_inv, ""),
    ("speed_transition", 32, BOOLS("powered", "reversed"), off_two, ""),
    ("speed_switch", 80, SWITCH, off_sw, ""),
    ("coupler", 112, BOOLS("powered"), off_inv, ""),
    ("decoupler", 114, BOOLS("powered"), off_inv, ""),
    ("reinforced", 24, [], off_none, "flex reinf"),
    ("reinforced_boost", 164, BOOLS("powered"), off_inv, "reinf"),
    ("reinforced_junction", 40, [], off_none, ""),
    ("reinforced_switch", 128, SWITCH, off_sw, ""),
    ("buffer_stop", 180, BOOLS("reversed"), off_flag, "buffer"),
    ("disposal", 252, [], off_none, ""),
    ("detector_direction", 144, BOOLS("powered", "reversed"), off_detector, ""),
    ("embarking", 196, BOOLS("powered"), off_inv, ""),
    ("wye", 160, WYE, off_wye, ""),
    ("slow_wye", 162, WYE, off_wye, ""),
    ("reinforced_wye", 176, WYE, off_wye, ""),
    ("speed_wye", 178, WYE, off_wye, ""),
    ("whistle", 54, BOOLS("powered"), off_inv, ""),
    ("locomotive", 192, BOOLS("powered") + [("mode", list(LOCO_MODE))], off_loco, ""),
    ("limiter", 224, BOOLS("powered") + [("mode", list(LIMIT_MODE))], off_limiter, ""),
    ("lockdown", 228, BOOLS("powered", "delay"), off_lock, ""),
    ("lockdown_train", 244, BOOLS("powered", "delay"), off_lock, ""),
]


def box_model(boxes, tex):
    elements = []
    for x0, y0, z0, x1, y1, z1 in boxes:
        elements.append({"from": [x0, y0, z0], "to": [x1, y1, z1],
                         "faces": {f: {"texture": "#t"} for f in FACES}})
    return {"textures": {"particle": tex, "t": tex}, "elements": elements}


def buffer_stop_model(bid, flip):
    """The five pieces of `renderBufferTrack`, in 16ths, for the north end; flip moves them to the south end."""
    pieces = [([2, 6, 4, 14, 10, 6], 69), ([3, 7, 3, 5, 9, 4], 83), ([11, 7, 3, 13, 9, 4], 83),
              ([4, 0, 5, 12, 9, 9], 84), ([5, 0, 9, 11, 7, 13], 85)]
    textures, elements = {}, []
    for (x0, y0, z0, x1, y1, z1), cell in pieces:
        if flip:
            z0, z1 = 16 - z1, 16 - z0
        SPRITES[bid].add(cell)
        textures[f"c{cell}"] = model_ref(f"{bid}_{cell}")
        elements.append({"from": [x0, y0, z0], "to": [x1, y1, z1], "faces": {f: {"texture": f"#c{cell}"} for f in FACES}})
    name = f"{bid}_stop_{'south' if flip else 'north'}"
    OWN_FILE[f"assets/{NS}/models/block/{name}.json"] = {"textures": {"particle": textures["c69"], **textures},
                                                         "elements": elements}
    return name


def write_block(bid, reinf, props, states, state_map, multipart_or_variants):
    data = {"template": "minecraft:rail" if bid != "elevator_track" else "minecraft:ladder",
            "properties": BASE | {"explosion_resistance": 80.0 if reinf else 3.5},
            "item": True,
            "state_properties": {n: {"type": "boolean"} if v == BOOLV else {"type": "enum", "values": v}
                                 for n, v in props},
            "default_state": {n: v[0] for n, v in props}}
    if bid != "elevator_track":
        data["shapes"] = OUTLINE
        if bid in ("suspended_track", "disposal_track"):  # flipped by the hooks to keep it hanging; not shown
            data["state_properties"]["held"] = {"type": "boolean"}
            data["default_state"]["held"] = "false"
        # Without its own setting the outline collides, and carts stop at the edge.
        data["collision_shapes"] = {"default": []}
        if bid == "buffer_stop_track":  # `TrackBufferStop` collision: 1..15 wide, 16 high
            box = [[1 / 16, 0, 1 / 16, 15 / 16, 1, 15 / 16]]
            data["shapes"], data["collision_shapes"] = {"default": box}, {"default": box}
    OWN_FILE[f"data/{NS}/horizon/block/{bid}.json"] = data
    OWN_FILE[f"assets/{NS}/blockstates/{bid}.json"] = multipart_or_variants


def model_ref(name):
    return f"{NS}:block/{name}"


def route_shape(kind, st):
    """The shape a switch or wye shows for its state (`switch.rs` `route`). Thrown switches and every wye are corners."""
    if st["shape"] not in ("north_south", "east_west"):
        return st["shape"]
    ns, sw, mir = st["shape"] == "north_south", on(st, "switched"), on(st, "mirrored")
    if kind == "wye":  # always a corner: no reverse, thrown or not
        wye_ends = {"ns": {(False, False): ("E", "N"), (False, True): ("E", "S"), (True, False): ("W", "S"), (True, True): ("W", "N")},
                    "ew": {(False, False): ("E", "S"), (False, True): ("W", "S"), (True, False): ("W", "N"), (True, True): ("E", "N")}}
        ends = wye_ends["ns" if ns else "ew"][(mir, sw)]
    elif not sw:
        return st["shape"]
    elif ns:
        rev_ends = {(False, False): ("E", "S"), (False, True): ("E", "N"), (True, False): ("W", "N"), (True, True): ("W", "S")}
        ends = rev_ends[(mir, on(st, "reversed"))]
    else:
        rev_ends = {(False, False): ("W", "S"), (False, True): ("E", "S"), (True, False): ("E", "N"), (True, True): ("W", "N")}
        ends = rev_ends[(mir, on(st, "reversed"))]
    return {frozenset("NS"): "north_south", frozenset("EW"): "east_west", frozenset("SE"): "south_east",
            frozenset("SW"): "south_west", frozenset("NW"): "north_west", frozenset("NE"): "north_east"}[frozenset(ends)]


def build_track(name, base, props, off, flags):
    bid = f"{name}_track"
    sw_kind = "wye" if "wye" in name else "switch" if "switch" in name else None
    flex, reinf = "flex" in flags, "reinf" in flags
    SPRITES[bid] = set()
    names = ["shape"] + [n for n, _ in props]
    combos = [dict(zip(names, c)) for c in itertools.product(SHAPES, *[v for _, v in props])]
    default = {"shape": "north_south"} | {n: v[0] for n, v in props}

    def sprite(st, curved):
        return base + off(st) - (16 if curved and flex else 0)

    def rail(st):
        shape = route_shape(sw_kind, st) if sw_kind else st["shape"]
        curved = shape in CURVES
        cell = sprite(st, curved)
        # A switch or wye draws its corner (its route), though its sprite is not flexible.
        kind, rot = SHAPE_PART[shape] if (flex or sw_kind or not curved) else ("flat", {})
        SPRITES[bid].add(cell)
        mname = f"{bid}_{cell}" + ("" if kind == "flat" else f"_{kind}")
        OWN_FILE[f"assets/{NS}/models/block/{mname}.json"] = (
            FLAT_MODEL | {"textures": {"rail": model_ref(f"{bid}_{cell}"), "particle": "#rail"}} if kind in ("flat", "curved")
            else {"parent": PARENT[kind], "textures": {"rail": model_ref(f"{bid}_{cell}")}})
        return model_ref(mname), rot

    if not ({"gate", "buffer"} & set(flags.split())):
        variants = {}
        for st in combos:
            m, rot = rail(st)
            variants[",".join(f"{k}={v}" for k, v in st.items())] = {"model": m} | rot
        bs = {"variants": variants}
    else:
        parts = []
        for st in combos:
            m, rot = rail(st)
            parts.append({"when": dict(st), "apply": {"model": m} | rot})
        if "gate" in flags.split():
            OWN_FILE[f"assets/{NS}/models/block/{bid}_gate_posts.json"] = box_model(
                [(0, 0, 6, 2, 24, 10), (14, 0, 6, 16, 24, 10)], "minecraft:block/oak_planks")
            OWN_FILE[f"assets/{NS}/models/block/{bid}_gate_wall.json"] = box_model(
                [(0, 0, 6, 16, 24, 10)], "minecraft:block/iron_block")
            posts, wall = model_ref(f"{bid}_gate_posts"), model_ref(f"{bid}_gate_wall")
            parts += [{"when": {"shape": "|".join(NS_CLASS)}, "apply": {"model": posts}},
                      {"when": {"shape": "|".join(EW_CLASS)}, "apply": {"model": posts, "y": 90}},
                      {"when": {"shape": "|".join(NS_CLASS), "open": "false"}, "apply": {"model": wall}},
                      {"when": {"shape": "|".join(EW_CLASS), "open": "false"}, "apply": {"model": wall, "y": 90}}]
        if "buffer" in flags.split():  # `RenderTrack.renderBufferTrack`: unreversed stops at the south end (reverseZ)
            for end, flip, rev in (("north", False, "true"), ("south", True, "false")):
                m = model_ref(buffer_stop_model(bid, flip))
                parts += [{"when": {"shape": "|".join(NS_CLASS), "reversed": rev}, "apply": {"model": m}},
                          {"when": {"shape": "|".join(EW_CLASS), "reversed": rev}, "apply": {"model": m, "y": 90}}]
        bs = {"multipart": parts}

    d_cell = sprite(default, False)
    OWN_FILE[f"assets/{NS}/models/item/{bid}.json"] = {
        "parent": "minecraft:item/generated", "textures": {"layer0": model_ref(f"{bid}_{d_cell}")}}
    OWN_FILE[f"assets/{NS}/items/{bid}.json"] = {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}}
    OWN_FILE[f"data/{NS}/loot_table/blocks/{bid}.json"] = self_loot(bid)
    write_block(bid, reinf or name in REINF_EXPLOSION, props, combos, None, bs)
    return bid


def self_loot(bid):
    return {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [
        {"type": "minecraft:item", "name": f"{NS}:{bid}"}]}]}


def build_elevator():
    bid = "elevator_track"
    SPRITES[bid] = set(ELEVATOR_CELLS.values())
    props = [("facing", ["north", "east", "south", "west"]), ("powered", BOOLV)]
    variants = {}
    for facing, powered in itertools.product(*[v for _, v in props]):
        cell = ELEVATOR_CELLS["powered" if powered == "true" else "unpowered"]
        st = {"facing": facing, "powered": powered}
        variants[f"facing={facing},powered={powered}"] = {"model": model_ref(f"{bid}_{cell}")} | FACE_ROT[facing]
    for cell in ELEVATOR_CELLS.values():  # facing north it hangs on the south wall, as the ladder does
        OWN_FILE[f"assets/{NS}/models/block/{bid}_{cell}.json"] = box_model(
            [(0, 0, 14, 16, 16, 16)], model_ref(f"{bid}_{cell}"))
    OWN_FILE[f"assets/{NS}/models/item/{bid}.json"] = {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": model_ref(f"{bid}_{ELEVATOR_CELLS['unpowered']}")}}
    OWN_FILE[f"assets/{NS}/items/{bid}.json"] = {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}}
    OWN_FILE[f"data/{NS}/loot_table/blocks/{bid}.json"] = self_loot(bid)
    write_block(bid, False, props[1:], None, None, {"variants": variants})  # facing is the ladder's own
    return bid


def merge_tag(path, values):
    old = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {"replace": False, "values": []}
    merged = sorted(set(old.get("values", [])) | set(values))
    return {"replace": old.get("replace", False), "values": merged}


def clean(track_ids):  # stale files of these ids (the hand-made control_track among them)
    for bid in track_ids:
        for pattern in (f"assets/{NS}/models/block/{bid}*.json", f"assets/{NS}/models/item/{bid}.json",
                        f"assets/{NS}/textures/block/{bid}_*.png"):
            for path in CONTENT.glob(pattern):
                path.unlink()


def write_outputs(track_ids):
    sheet = Image.open(SHEET).convert("RGBA")
    for rel, obj in OWN_FILE.items():
        path = CONTENT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")
    for bid, cells in SPRITES.items():
        out = CONTENT / "assets" / NS / "textures" / "block"
        out.mkdir(parents=True, exist_ok=True)
        for cell in cells:
            x, y = (cell % 16) * 16, (cell // 16) * 16
            sheet.crop((x, y, x + 16, y + 16)).save(out / f"{bid}_{cell}.png")
    tags = CONTENT / "data" / "minecraft" / "tags" / "block"
    rails = [f"{NS}:{bid}" for bid in track_ids if bid != "elevator_track"]
    (tags / "rails.json").parent.mkdir(parents=True, exist_ok=True)
    (tags / "rails.json").write_text(json.dumps(merge_tag(tags / "rails.json", rails), indent=2) + "\n",
                                     encoding="utf-8")
    pick = tags / "mineable" / "pickaxe.json"
    pick.parent.mkdir(parents=True, exist_ok=True)
    pick.write_text(json.dumps(merge_tag(pick, [f"{NS}:{bid}" for bid in track_ids]), indent=2) + "\n",
                    encoding="utf-8")


def check(track_ids):
    problems = []
    asset = CONTENT / "assets" / NS
    for bid in track_ids:
        if not (CONTENT / "data" / NS / "horizon" / "block" / f"{bid}.json").exists():
            problems.append(f"{bid}: no block file")
        bs_path = asset / "blockstates" / f"{bid}.json"
        if not bs_path.exists():
            problems.append(f"{bid}: no blockstate")
            continue
        bs = json.loads(bs_path.read_text(encoding="utf-8"))
        refs = []
        if "variants" in bs:
            refs = [v["model"] for v in bs["variants"].values()]
            props = json.loads((CONTENT / "data" / NS / "horizon" / "block" / f"{bid}.json").read_text(encoding="utf-8"))
            expected = 10 if bid != "elevator_track" else 4  # the shapes of a rail, the facings of a ladder
            for prop, vals in props["state_properties"].items():
                if prop == "held":
                    continue
                expected *= 2 if vals.get("type") == "boolean" else len(vals["values"])
            if len(bs["variants"]) != expected:
                problems.append(f"{bid}: {len(bs['variants'])} variants, expected {expected}")
        else:
            refs = [p["apply"]["model"] for p in bs["multipart"]]
        for ref in refs:
            name = ref.split(":block/")[-1]
            if not (asset / "models" / "block" / f"{name}.json").exists():
                problems.append(f"{bid}: missing model {name}")
        for model in (asset / "models" / "block").glob(f"{bid}*.json"):
            for tex in json.loads(model.read_text(encoding="utf-8")).get("textures", {}).values():
                if tex.startswith(f"{NS}:block/") and not (asset / "textures" / "block" / f"{tex.split('/')[-1]}.png").exists():
                    problems.append(f"{bid}: missing texture {tex}")
        if not (asset / "items" / f"{bid}.json").exists():
            problems.append(f"{bid}: no item file")
    return problems


def main():
    track_ids = [k for k in BLOCKS if k.endswith("_track")]
    for name, base, props, off, flags in TRACKS:
        build_track(name, base, props, off, flags)
    build_elevator()
    generated = sorted(SPRITES)
    if generated != sorted(track_ids):
        print("id mismatch vs names.py:", sorted(set(track_ids) ^ set(generated)))
    clean(generated)
    write_outputs(generated)
    problems = check(generated)
    for p in problems[:20]:
        print(p)
    print(f"problems: {len(problems)}")


if __name__ == "__main__":
    main()

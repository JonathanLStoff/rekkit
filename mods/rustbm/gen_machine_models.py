#!/usr/bin/env python3
"""Writes the static block models of RustBM machines from the Java model boxes.

Each TABLE entry: block name -> (entity sheet png, [ModelRenderer boxes]).
A box is (u, v, w, h, d, ox, oy, oz): texture offset, size, and origin
(rotation point + addBox offset), all in Java model pixels (1/16 block).
An optional 9th item turns the box about one axis: (axis, java_degrees, (px, py, pz)).

UVs are divided by the Java model's own texture size (MODEL_SIZE), not the png's:
they differ for the missile coordinator (model 64x32, png 256x128) and for the
launcher support frame (model 128, png of another size).

The renderers (RFaSheDi, RFaSheShiMuo, RFaSheJia) translate by (0.5, 1.5, 0.5) and rotate
180 degrees about Z, so block x = 8 - x_java, block y = 24 - y_java (floor at 24),
block z = 8 + z_java. The unrotated (north) orientation is the model; the
blockstate y-rotation gives the other facings.

DRAWN is data for the block-entity worker, not written to models: parts that turn in game
or lie outside -16..32 (block y above 32). Each row: (u, v, w, h, d, ox, oy, oz, turns),
turns = list of (axis, java_degrees, pivot) applied in Java order (z, y, x), or
("yaw"|"pitch", None, pivot) for angles set per frame by the renderer.
"""
import json
import shutil
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent / "content/assets/rustbm"
ENTITY = ROOT / "textures/entity"
BLOCK_TEX = ROOT / "textures/block"
MODELS = ROOT / "models/block"

# MFaSheDi0/1/2 (RFaSheDi, base only; rails in DRAWN).
# MFaSheShiMuo0/1/2 (RFaSheShiMuo).
TABLE = {
    "launcher_platform_t1": ("launcher0.png", [
        (0, 111, 16, 1, 16, -8, 23, -8),
        (0, 111, 16, 1, 16, -8, 19, -8),
        (0, 20, 2, 12, 2, 6, 11, -1),
        (0, 20, 2, 12, 2, -7, 11, -1),
    ]),
    "launcher_platform_t2": ("launcher1.png", [
        (0, 111, 16, 1, 16, -8, 23, -8),
        (0, 111, 16, 1, 16, -8, 19, -8),
        (63, 0, 2, 4, 2, -8, 20, -1),
        (63, 0, 2, 4, 2, 6, 20, -1),
    ]),
    "launcher_platform_t3": ("launcher2.png", [
        (0, 80, 11, 6, 6, -5, 18, -6),
        (0, 80, 11, 6, 6, -5, 18, 1),
    ]),
    # MFaSheJia (RFaSheJia): the renderer binds Launcher0.png for every tier.
    # The post (Shape19, block y 6..56) is in DRAWN.
    "launcher_support_frame_t1": ("launcher0.png", [
        (57, 65, 16, 6, 8, -8, 18, -4),
    ]),
    "launcher_support_frame_t2": ("launcher0.png", [
        (57, 65, 16, 6, 8, -8, 18, -4),
    ]),
    "launcher_support_frame_t3": ("launcher0.png", [
        (57, 65, 16, 6, 8, -8, 18, -4),
    ]),
    # MDianCiQi (emp tower): Turret_Support, the spinning top, is left out.
    # Beam D1 (its box lines 66-70 are not read yet) is left out too.
    "emp_tower": ("emp_tower.png", [
        (0, 0, 16, 6, 16, -8, 18, -8),
        (0, 24, 10, 8, 10, -5, 10, -5),
        (66, 0, 4, 11, 4, -2, -5, -2),
        (66, 16, 1, 18, 2, 8, -8, -1),
        (73, 16, 2, 18, 1, -1, -8, -9),
        (66, 16, 1, 18, 2, -9, -8, -1),
        (85, 0, 2, 1, 16, -1, 3, -8),
        (85, 19, 16, 1, 2, -8, 3, -1),
        (85, 19, 16, 1, 2, -8, -3, -1),
        (85, 0, 2, 1, 16, -1, -3, -8),
    ]),
    # MFaSheShiMuo0/1/2 (RFaSheShiMuo): the lever boxes are fixed-pose rotations.
    # Same boxes as launcher_support_frame_tN above: one of the two names is probably wrong, see report.
    "launcher_control_panel_t1": ("launcher0.png", [
        (0, 35, 2, 8, 1, -1, 16, 0),
        (15, 30, 10, 1, 5, -5, 17, -2, ("x", 30.0, (-5, 17, -2))),
    ]),
    "launcher_control_panel_t2": ("launcher1.png", [
        (0, 35, 2, 8, 1, -1, 16, 0),
        (15, 30, 10, 1, 5, -5, 17, -2, ("x", 30.0, (-5, 17, -2))),
    ]),
    "launcher_control_panel_t3": ("launcher2.png", [
        (0, 30, 8, 9, 3, -4, 15, -2),
        (0, 19, 10, 1, 8, -5, 16, -6, ("x", 18.0, (-5, 16, -6))),
        (0, 0, 10, 8, 1, -5, 6, 5, ("x", -25.0, (-5, 6, 5))),
        (25, 0, 2, 10, 1, -1, 10, 4, ("x", -25.0, (-1, 10, 4))),
    ]),
    # ModelGunTurret: the base plate, base and side walls; neck, cannon and barrel turn in game.
    "gun_turret": ("gun_turret_neutral.png", [
        (0, 113, 15, 2, 13, -7.5, 23, -6.5),
        (0, 97, 15, 2, 13, -7.5, 17, -6.5),
        (0, 59, 2, 2, 11, 5.5, 6, -5.5),
        (0, 73, 2, 9, 13, 5.5, 8, -6.5),
        (26, 59, 2, 2, 11, -5.5, 6, -5.5),
        (31, 73, 2, 9, 13, -5.5, 8, -6.5),
    ]),
    # MLeiShePao (cruise launcher): fixed base only; neck, body and turret are not static.
    "cruise_launcher": ("cruise_launcher.png", [
        (0, 0, 14, 14, 14, -7, 10, -7),
        (0, 60, 2, 6, 2, 6, 18, 6),
        (0, 60, 2, 6, 2, 6, 18, -8),
        (0, 60, 2, 6, 2, -8, 18, -8),
        (0, 60, 2, 6, 2, -8, 18, 6),
    ]),
    # MLeiDa (radar): the dish and the pivot point are not in the base.
    # ItFaSheQi's model (MShouFaSheQi, 128 texture): boxes are addBox offset + rotation point; the turned
    # ones (setRotation z or x) carry their pivot. The item renderer's pose is the held one (HELD_DISPLAY).
    "rocket_launcher": ("rocket_launcher.png", [
        (0, 0, 4, 4, 34, -2, 17, -16),
        (0, 7, 1, 3, 2, 0, 21, -10, ("x", 16.0, (0, 21, -10))),
        (7, 6, 1, 4, 2, 0, 21, 2),
        (14, 3, 2, 4, 0, -1, 11, -14),
        (0, 0, 2, 1, 4, -1, 16, -15),
        (14, 0, 4, 2, 0, -2, 15, -14),
        (0, 40, 3, 1, 12, -3, 19, 9, ("z", 45.0, (-3, 20, 9))),
        (0, 53, 3, 1, 8, -4, 16, 11, ("z", -45.0, (-1, 16, 11))),
        (31, 40, 2, 1, 12, -1, 21, 9),
        (23, 53, 2, 1, 8, -1, 16, 11),
        (0, 53, 3, 1, 8, 1, 16, 11, ("z", 45.0, (1, 16, 11))),
        (0, 40, 3, 1, 12, 1, 21, 9, ("z", -45.0, (1, 22, 9))),
        (47, 0, 2, 2, 6, 2, 15, -10),
        (47, 10, 2, 3, 1, 2, 15, -9, ("z", 45.0, (2, 15, -9))),
        (47, 10, 2, 3, 1, 2, 15, -6, ("z", 45.0, (2, 15, -6))),
        (0, 14, 3, 1, 4, 1, 16, -17, ("z", 45.0, (1, 16, -17))),
        (0, 14, 3, 1, 4, 1, 21, -17, ("z", -45.0, (1, 22, -17))),
        (0, 21, 1, 2, 4, 2, 18, -17),
        (0, 14, 3, 1, 4, -3, 18, -17, ("z", -45.0, (-3, 18, -17))),
        (0, 21, 1, 2, 4, -3, 18, -17),
        (0, 14, 3, 1, 4, -3, 19, -17, ("z", 45.0, (-3, 20, -17))),
    ]),
    "radar_station": ("radar.png", [
        (0, 29, 14, 10, 14, -7, 14, -7),
        (0, 0, 16, 4, 16, -8, 20, -8),
        (0, 63, 12, 1, 12, -6, 13, -6),
        (0, 78, 8, 2, 8, -4, 11, -4),
        (87, 63, 10, 1, 10, -7, 13, -1, ("y", 45.0, (-5, 13, 0))),
    ]),
    # MYinDaoQi (coordinator): render() draws every part at its fixed pose; the rotation argument is unused.
    # Parts turned about one axis are here; two- or three-axis turns are in DRAWN.
    "missile_coordinator": ("missile_coordinator_off.png", [
        (0, 9, 2, 1, 17, -1, 23, -10, ("y", 45.0, (0, 23, 0))),
        (0, 9, 2, 1, 17, -1, 23, -10, ("y", -45.0, (0, 23, 0))),
        (12, 30, 1, 1, 1, 0.75, 18.9, 1.8, ("x", 8.0, (0, 20, 1))),
        (56, 15, 2, 6, 2, -1, 18, -1, ("x", -45.0, (0, 23, 0))),
        (0, 27, 6, 5, 0, -7, 12, 4, ("y", -16.0, (0, 15, 4))),
        (0, 27, 6, 5, 0, 1, 12, 4, ("y", 16.0, (0, 15, 4))),
        (50, 23, 4, 6, 3, -5, 24, 4, ("z", 180.0, (-4, 24, 5))),
        (46, 27, 1, 4, 1, -6.5, 18, 5, ("z", 180.0, (-6, 18, 5.5))),
        (50, 23, 4, 6, 3, 5, 24, 4, ("z", 180.0, (6, 24, 5))),
        (46, 27, 1, 4, 1, 5.25, 18, 5, ("z", 180.0, (5.75, 18, 5.5))),
        (21, 23, 8, 1, 2, -4, 19, 0, ("x", 180.0, (0, 20, 0))),
        (12, 30, 1, 1, 1, -0.5, 18.9, 1.8, ("x", 8.0, (0, 20, 1))),
        (12, 30, 1, 1, 1, -1.8, 18.9, 1.8, ("x", 8.0, (0, 20, 1))),
        (12, 30, 1, 1, 1, -0.5, 18.9, 0.5, ("x", 8.0, (0, 20, 1))),
        (12, 30, 1, 1, 1, 0.75, 18.9, 0.5, ("x", 8.0, (0, 20, 1))),
        (12, 30, 1, 1, 1, -1.8, 18.9, 0.5, ("x", 8.0, (0, 20, 1))),
        (0, 21, 3, 2, 3, 4.9, 22.9, -7.9),
        (0, 21, 3, 2, 3, -7.9, 22.9, -7.9),
        (16, 28, 6, 1, 3, -3, 19, 0, ("x", 8.0, (0, 20, 1))),
    ]),
    # ModelRailgun: the fixed base and neck; the turning parts are in DRAWN.
    "railgun": ("railgun.png", [
        (0, 0, 10, 4, 10, -5, 20, -5),
        (0, 19, 6, 2, 6, -3, 18, -3),
    ]),
}

# Java model texture size (textureWidth, textureHeight) per TABLE name.
MODEL_SIZE = {
    "launcher_platform_t1": (128, 128),
    "launcher_platform_t2": (128, 128),
    "launcher_platform_t3": (256, 256),
    "launcher_support_frame_t1": (128, 128),
    "launcher_support_frame_t2": (128, 128),
    "launcher_support_frame_t3": (128, 128),
    "emp_tower": (128, 128),
    "launcher_control_panel_t1": (128, 128),
    "launcher_control_panel_t2": (128, 128),
    "launcher_control_panel_t3": (256, 256),
    "gun_turret": (128, 128),
    "cruise_launcher": (128, 128),
    "radar_station": (128, 128),
    "missile_coordinator": (64, 32),
    "railgun": (128, 128),
    "rocket_launcher": (128, 128),
}

# name -> (sheet, (model width, height), boxes with turns). Not written by main().
DRAWN = {
    # MFaSheJia post, block y 6..56 (above 32).
    "launcher_support_frame_drawn": ("launcher0.png", (128, 128), [
        (0, 52, 8, 50, 8, -4, -32, -4),
    ]),
    # MFaSheDiRail0, unmoving but outside -16..32 (block y to 48): drawn, not in the static model.
    "launcher_platform_rails_t1": ("launcher0.png", (128, 128), [
        (35, 52, 1, 41, 4, 8, -24, -2),
        (46, 52, 3, 19, 2, 9, -2, -1),
        (0, 10, 2, 4, 2, 7, -28, -1),
        (35, 52, 1, 41, 4, -8, -24, -2),
        (46, 52, 3, 19, 2, -11, -2, -1),
        (0, 10, 2, 4, 2, -8, -28, -1),
        (0, 0, 48, 1, 8, -24, 23, -4),
        (57, 52, 9, 6, 6, -16, 17, -3),
        (57, 52, 9, 6, 6, 8, 17, -3),
    ]),
    # MFaSheDiRail1 (tier 1 draws it twice, the second turned 180 about Z and Y).
    "launcher_platform_rails_t2": ("launcher1.png", (128, 128), [
        (35, 52, 1, 41, 4, -16, -23, -2, [("y", -45.0, (0, 0, 0))]),
        (46, 52, 3, 19, 2, -18, -1, -3, [("y", -45.0, (0, 0, 0))]),
        (0, 20, 2, 12, 2, -16, 12, -1, [("y", -45.0, (0, 0, 0))]),
        (0, 10, 2, 4, 1, -16, -27, -2, [("y", -45.0, (0, 0, 0))]),
        (0, 0, 16, 1, 8, -24, 23, 0),
        (57, 52, 11, 6, 6, -20, 18, -8, [("y", -45.0, (0, 0, 0))]),
        (0, 10, 2, 4, 1, -18, -27, 0, [("y", -45.0, (0, 0, 0))]),
        (8, 10, 9, 1, 1, -17, 5, -1),
        (8, 10, 9, 1, 1, -17, -10, -1),
        (15, 20, 6, 1, 1, -21, 5, 6, [("y", 65.0, (0, 0, 0))]),
        (15, 20, 6, 1, 1, -20, 5, 6, [("y", -60.0, (0, 0, 0))]),
        (15, 19, 6, 1, 1, -20, -10, 6, [("y", -60.0, (0, 0, 0))]),
        (15, 19, 6, 1, 1, -21, -10, 6, [("y", 60.0, (0, 0, 0))]),
    ]),
    # MFaSheDiRail2 (tier 2 draws it twice, the second turned 180 about Z and Y).
    "launcher_platform_rails_t3": ("launcher2.png", (256, 256), [
        (170, 0, 10, 37, 10, -22, -19, -5),
        (170, 50, 1, 40, 2, -19, -22, -6),
        (100, 0, 16, 6, 14, -25, 18, -7),
        (170, 50, 1, 40, 2, -16, -22, -6),
    ]),
    # MYinDaoQi parts turned about two or three axes (the Java turns z, then y, then x).
    "missile_coordinator_drawn": ("missile_coordinator_off.png", (64, 32), [
        (12, 30, 1, 1, 1, -3.0, 18.9, 0.2, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, 4.65, 18.9, 0.2, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (16, 28, 6, 1, 3, 0.85, 19, -1.6, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (16, 28, 6, 1, 3, -6.8, 19, -1.6, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, 3.35, 18.9, 0.2, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (12, 30, 1, 1, 1, -4.3, 18.9, 0.2, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, 2.05, 18.9, 0.2, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (12, 30, 1, 1, 1, -5.6, 18.9, 0.2, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, -4.3, 18.9, -1.1, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, -3.0, 18.9, -1.1, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, -5.6, 18.9, -1.1, [("y", -45.0, (-3.8, 20, -0.6)), ("x", 8.0, (-3.8, 20, -0.6))]),
        (12, 30, 1, 1, 1, 2.05, 18.9, -1.1, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (12, 30, 1, 1, 1, 3.35, 18.9, -1.1, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (12, 30, 1, 1, 1, 4.65, 18.9, -1.1, [("y", 45.0, (3.85, 20, -0.6)), ("x", 8.0, (3.85, 20, -0.6))]),
        (12, 20, 1, 5, 1, -4, 22, 4.5, [("z", 180.0, (-3.5, 22, 5)), ("y", -45.0, (-3.5, 22, 5)), ("x", -90.0, (-3.5, 22, 5))]),
        (12, 20, 1, 5, 1, 3, 22, 4.5, [("z", 180.0, (3.5, 22, 5)), ("y", 45.0, (3.5, 22, 5)), ("x", -90.0, (3.5, 22, 5))]),
    ]),
    # ModelRailgun turning parts: yaw (SUPPORT_*, PLATFORM, and the rest) and pitch (turret, battery, cannon, nozzle).
    "railgun_drawn": ("railgun.png", (128, 128), [
        (41, 10, 1, 7, 4, 3, 10, -2, [("yaw", None, (0, 10, 0))]),
        (41, 10, 1, 7, 4, -4, 10, -2, [("yaw", None, (0, 10, 0))]),
        (41, 0, 8, 1, 8, -4, 17, -4, [("yaw", None, (0, 17, 0))]),
        (75, 0, 6, 6, 12, -3, 7, -5, [("yaw", None, (0, 10, 0)), ("pitch", None, (0, 10, 0))]),
        (53, 10, 4, 4, 6, -4, 6, 2, [("yaw", None, (0, 10, 0)), ("pitch", None, (0, 10, 0))]),
        (41, 22, 2, 2, 10, -1, 8, -15, [("yaw", None, (0, 10, 0)), ("pitch", None, (0, 10, 0))]),
        (66, 22, 2, 3, 4, -1, 8, -19, [("yaw", None, (0, 10, 0)), ("pitch", None, (0, 10, 0))]),
    ]),
}


def png_size(path):
    with open(path, "rb") as f:
        head = f.read(24)
    return struct.unpack(">II", head[16:24])


def element(box, sw, sh):
    # Optional 9th item: (axis, java_degrees, (px, py, pz)) for a box turned about one axis.
    u, v, w, h, d, ox, oy, oz = box[:8]
    frm = [8 - (ox + w), 24 - (oy + h), 8 + oz]
    to = [8 - ox, 24 - oy, 8 + (oz + d)]

    def uv(a, b, c, e):
        return [round(a * 16 / sw, 4), round(b * 16 / sh, 4),
                round(c * 16 / sw, 4), round(e * 16 / sh, 4)]

    # Java face -> block face: x and y flip, so Java -x is block east, Java -y is up.
    faces = {
        "east": uv(u, v + d, u + d, v + d + h),
        "west": uv(u + d + w, v + d, u + 2 * d + w, v + d + h),
        "up": uv(u + d + w, v + d, u + d, v),
        "down": uv(u + d + 2 * w, v, u + d + w, v + d),
        "north": uv(u + d, v + d, u + d + w, v + d + h),
        "south": uv(u + 2 * d + w, v + d, u + 2 * d + 2 * w, v + d + h),
    }
    el = {"from": frm, "to": to,
          "faces": {k: {"uv": val, "texture": "#all"} for k, val in faces.items()}}
    if len(box) > 8:
        axis, deg, (px, py, pz) = box[8]
        # Java x and y are mirrored in block space, so their angles flip; z keeps its sign.
        sign = 1 if axis == "z" else -1
        el["rotation"] = {"origin": [8 - px, 24 - py, 8 + pz], "axis": axis,
                          "angle": sign * deg}
    return el


HELD_DISPLAY = {
    "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
}


def filler_model():
    # The filler draws nothing (render -1): no elements; the particle is the iron block it stands in for.
    return {"textures": {"particle": "minecraft:block/iron_block"}, "elements": []}


def platform_model():
    """The turret platform: a full cube, its three sprites sliced by asset-map.json (BlockTurretPlatform)."""
    return {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {face: f"rustbm:block/turret_platform_{face}" for face in ("bottom", "top", "side")},
    }


def glass_plate_and_button():
    """The glass plate and button in the game's own plate and button shapes, with our glass on them."""
    states, items = MODELS.parents[1] / "blockstates", MODELS.parents[1] / "items"

    def model(name, lo, hi, block):
        faces = {face: {"texture": "#all"} for face in ("north", "east", "south", "west", "up", "down")}
        body = {"textures": {"all": f"rustbm:block/{block}_all", "particle": f"rustbm:block/{block}_all"}, "display": HELD_DISPLAY,
                "elements": [{"from": lo, "to": hi, "faces": faces}]}
        (MODELS / f"{name}.json").write_text(json.dumps(body, indent=2) + "\n", encoding="utf-8")

    def write(path, body):
        path.write_text(json.dumps(body, indent=2) + "\n", encoding="utf-8")

    plate, button = "glass_pressure_plate", "glass_button"
    model(plate, [1, 0, 1], [15, 1, 15], plate)
    model(f"{plate}_down", [1, 0, 1], [15, 0.5, 15], plate)
    write(states / f"{plate}.json", {"variants": {"powered=false": {"model": f"rustbm:block/{plate}"},
                                                  "powered=true": {"model": f"rustbm:block/{plate}_down"}}})
    model(button, [5, 0, 6], [11, 2, 10], button)
    model(f"{button}_pressed", [5, 0, 6], [11, 1, 10], button)
    model(f"{button}_inventory", [5, 6, 6], [11, 10, 10], button)
    turns = {"north": 0, "east": 90, "south": 180, "west": 270}
    variants = {}
    for facing, y in turns.items():
        for powered in (False, True):
            base = {"model": f"rustbm:block/{button}" + ("_pressed" if powered else "")}
            for face, turn in (("floor", {"y": y}), ("wall", {"x": 90, "y": y, "uvlock": True}), ("ceiling", {"x": 180, "y": (y + 180) % 360})):
                key = f"face={face},facing={facing},powered={str(powered).lower()}"
                variants[key] = base | {k: v for k, v in turn.items() if v}
    write(states / f"{button}.json", {"variants": variants})
    write(items / f"{button}.json", {"model": {"type": "minecraft:model", "model": f"rustbm:block/{button}_inventory"}})


def main():
    glass_plate_and_button()
    (MODELS / "turret_platform.json").write_text(json.dumps(platform_model(), indent=2) + "\n", encoding="utf-8")
    (MODELS / "multiblock_filler.json").write_text(json.dumps(filler_model(), indent=2) + "\n", encoding="utf-8")
    # The radioactive block: its new art on every side (asset-map has no original sprite for it).
    radio = {"parent": "minecraft:block/cube_all", "textures": {"all": "rustbm:block/radioactive_block_all"}}
    (MODELS / "radioactive_block.json").write_text(json.dumps(radio, indent=2) + "\n", encoding="utf-8")
    for name, (sheet, boxes) in TABLE.items():
        src = ENTITY / sheet
        # The Java model's own texture size: the UVs are divided by it, not by the png's size.
        sw, sh = MODEL_SIZE[name]
        shutil.copyfile(src, BLOCK_TEX / f"{name}.png")
        # No parent (a finished mod's element model): the held-item display is the
        # one the other ports write for their machine models.
        model = {
            "textures": {"all": f"rustbm:block/{name}", "particle": f"rustbm:block/{name}"},
            "display": HELD_DISPLAY,
            "elements": [element(b, sw, sh) for b in boxes],
        }
        (MODELS / f"{name}.json").write_text(json.dumps(model, indent=2) + "\n", encoding="utf-8")
        print(f"{name}: {len(boxes)} elements, model {sw}x{sh}, png {png_size(src)}")
        if name == "rocket_launcher":  # the held item is this model (glass_button's item form)
            item = {"model": {"type": "minecraft:model", "model": f"rustbm:block/{name}"}}
            (MODELS.parents[1] / "items" / f"{name}.json").write_text(json.dumps(item, indent=2) + "\n", encoding="utf-8")
            (MODELS.parent / "item" / f"{name}.json").write_text(json.dumps(model, indent=2) + "\n", encoding="utf-8")  # the item's own elements


if __name__ == "__main__":
    main()

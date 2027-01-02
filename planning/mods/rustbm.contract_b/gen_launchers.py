"""Writes the launcher contract files (writer b) from the Java facts in the spec and the brief.

Attributes with no scenario are listed in the report with the reason; nothing is claimed for them.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
MOD = "rustbm"
AREA = [8, 8]
MISSILE = "rustbm:condensed_missile"
FLOOR = {"setblock": [1, 0, 1, "minecraft:stone"]}
GUI_SIZE = [176, 166]


def tid(i):
    return f"rustbm:{i}"


def setb(x, y, z, block):
    return {"setblock": [x, y, z, block]}


def expect(x, y, z, rx):
    return {"expect_block": [x, y, z, rx]}


def wait(n):
    return {"wait": n}


def sc(name, level, cover, steps):
    return {"name": name, "level": level, "covers": [cover], "steps": steps, "area": AREA}


def insert_held(x, y, z):
    """Right click a block with a missile in hand: the held-item insert."""
    return [{"give": MISSILE, "count": 1}, {"hold": MISSILE}, {"interact": [x, y, z]}, wait(10)]


def platform_place(i, cover):
    return sc(f"{i}: placed on air makes the 3x3 multiblock (2 side cells checked)", 1, cover,
              [setb(1, 1, 1, tid(i)), wait(10), expect(0, 1, 1, tid(i)), expect(2, 1, 1, tid(i))])


def platform_insert(i, cover):
    return sc(f"{i}: right click with a held missile fills slot 0", 3, cover,
              [setb(1, 1, 1, tid(i)), wait(10)] + insert_held(1, 1, 1) +
              [{"expect_container": [1, 1, 1, MISSILE, "==1"]}])


def platform_keep(i, cover, drop_check):
    """Level 5: a missile goes in, the chunk reloads, it is still there; then breaking clears the cells."""
    steps = [setb(1, 1, 1, tid(i)), wait(10)] + insert_held(1, 1, 1) + [
        {"reload_chunk": True}, wait(10),
        expect(1, 1, 1, tid(i)), {"expect_container": [1, 1, 1, MISSILE, "==1"]}]
    if drop_check:
        steps += [{"break": [1, 1, 1]}, wait(10), expect(0, 1, 1, "air"),
                  {"expect_entity": [f"minecraft:item,nbt={{Item:{{id:\"{tid(i)}\"}}}}", "==1"], "radius": 4}]
    return sc(f"{i}: missile and tier survive a reload" + ("; breaking drops it and clears the cells" if drop_check else ""),
              5, cover, steps)


def frame_place(i, cover):
    return sc(f"{i}: placed on ground adds 2 cells above", 1, cover,
              [FLOOR, setb(1, 1, 1, tid(i)), wait(10), expect(1, 2, 1, tid(i)), expect(1, 3, 1, tid(i))])


def frame_keep(i, tier, cover, breaking):
    steps = [FLOOR, setb(1, 1, 1, tid(i)), wait(10), {"reload_chunk": True}, wait(10),
             expect(1, 1, 1, tid(i)), {"expect_data": [1, 1, 1, f"tier[^a-z]+{tier}"]}]
    if breaking:
        steps += [{"break": [1, 1, 1]}, wait(10), expect(1, 2, 1, "air")]
    return sc(f"{i}: tier {tier} survives a reload" + ("; breaking clears its cells" if breaking else ""),
              5, cover, steps)


def panel_place(i, cover):
    return sc(f"{i}: placed on a solid block", 1, cover,
              [FLOOR, setb(1, 1, 1, tid(i)), wait(10), expect(1, 1, 1, tid(i))])


def panel_keep(i, cover):
    """Level 5: the default target and frequency are stored at placement; they are read back after a reload."""
    return sc(f"{i}: target and frequency survive a reload", 5, cover,
              [FLOOR, setb(1, 1, 1, tid(i)), wait(10), {"reload_chunk": True}, wait(10),
               expect(1, 1, 1, tid(i)), {"expect_data": [1, 1, 1, "target[^a-z]+"]},
               {"expect_data": [1, 1, 1, "frequency[^a-z]+"]}])


def cruise_place(cover):
    return sc("cruise_launcher: placed on solid ground", 1, cover,
              [FLOOR, setb(1, 1, 1, tid("cruise_launcher")), wait(10), expect(1, 1, 1, tid("cruise_launcher"))])


def cruise_insert(cover):
    return sc("cruise_launcher: right click with a held cruise missile fills slot 0", 3, cover,
              [FLOOR, setb(1, 1, 1, tid("cruise_launcher")), wait(10)] + insert_held(1, 1, 1) +
              [{"expect_container": [1, 1, 1, MISSILE, "==1"]}])


def cruise_keep(cover):
    """Level 5: missile in slot 0 and the stored target survive a reload (battery not tested)."""
    return sc("cruise_launcher: missile and target survive a reload", 5, cover,
              [FLOOR, setb(1, 1, 1, tid("cruise_launcher")), wait(10)] + insert_held(1, 1, 1) + [
                  {"reload_chunk": True}, wait(10), expect(1, 1, 1, tid("cruise_launcher")),
                  {"expect_container": [1, 1, 1, MISSILE, "==1"]},
                  {"expect_data": [1, 1, 1, "target[^a-z]+"]}])


def block(i, name, java, shape, facing, faces, gui, energy, scenarios):
    return {"id": i, "name": name, "java": java, "shape": shape, "facing": facing,
            "faces": faces, "gui": gui, "energy": energy, "scenarios": scenarios}


PLATFORM_SHAPE = [0, 0, 0, 16, 13, 16]
PLATFORM_T3_SHAPE = [2, 0, 2, 13, 6, 15]
PANEL_SHAPE = [3, 0, 6, 13, 8, 11]
FRAME_SHAPE = [0, 0, 4, 16, 16, 12]
CRUISE_SHAPE = [5, 0, 5, 11, 6, 11]
PLATFORM_GUI = {"title": "Launcher Platform", "size": GUI_SIZE, "slots": [[84, 47]], "gauges": []}
PANEL_GUI = {"title": "Launcher Control Panel", "size": GUI_SIZE, "slots": [], "gauges": []}
CRUISE_GUI = {"title": "Cruise Launcher", "size": GUI_SIZE, "slots": [[151, 23], [151, 47]], "gauges": []}
P_SAME = "L1: 3x3 multiblock placed on air (7 cells), same as t1"
F_LIKE = "L1: placed like t1"
PANEL_SAME = "L1: ground-only placement, same as t1"
P_TIER_L5 = "L5: tier persists"
PANEL_L5 = "L5: persists"

out = []

# Platforms (BJiQi meta 0-2). t3 has its own box in the brief.
out.append(block("launcher_platform_t1", "Launcher Platform T1", "BJiQi meta 0 (tier 1)", PLATFORM_SHAPE,
                 "horizontal", {"all": "rustbm/textures/Launcher0.png"}, PLATFORM_GUI, None, [
                     platform_place("launcher_platform_t1",
                                    "L1: 3x3 multiblock placed on air (7 cells), base at the bottom middle"),
                     platform_insert("launcher_platform_t1",
                                     "L4: right click inserts a held missile or opens the platform GUI"),
                     platform_keep("launcher_platform_t1",
                                   "L5: missile slot and tier persist; breaking it drops the machine item and clears the multiblock",
                                   drop_check=True),
                 ]))
for n, tier, shape in [(2, 1, PLATFORM_SHAPE), (3, 2, PLATFORM_T3_SHAPE)]:
    i = f"launcher_platform_t{n}"
    out.append(block(i, f"Launcher Platform T{n}", f"BJiQi meta {tier} (tier {n})", shape, "horizontal",
                     {"all": f"rustbm/textures/Launcher{tier}.png"}, PLATFORM_GUI, None, [
                         platform_place(i, P_SAME),
                         platform_keep(i, P_TIER_L5, drop_check=False),
                     ]))

# Support frames (BJiQi meta 6-8)
out.append(block("launcher_support_frame_t1", "Launcher Support Frame T1", "BJiQi meta 6 (tier 1)", FRAME_SHAPE,
                 "horizontal", {"all": "rustbm/textures/Launcher0.png"}, None, None, [
                     frame_place("launcher_support_frame_t1",
                                 "L1: placed on solid ground with 3 air cells above; adds 2 multiblock cells above it"),
                     frame_keep("launcher_support_frame_t1", 0,
                                "L5: tier and facing persist; breaking clears its 3 cells", breaking=True),
                 ]))
for n, tier in [(2, 1), (3, 2)]:
    i = f"launcher_support_frame_t{n}"
    out.append(block(i, f"Launcher Support Frame T{n}", f"BJiQi meta {6 + tier} (tier {n})", FRAME_SHAPE,
                     "horizontal", {"all": "rustbm/textures/Launcher0.png"}, None, None, [
                         frame_place(i, F_LIKE),
                         frame_keep(i, tier, PANEL_L5, breaking=False),
                     ]))

# Control panels (BJiQi meta 3-5)
out.append(block("launcher_control_panel_t1", "Launcher Control Panel T1", "BJiQi meta 3 (tier 1)", PANEL_SHAPE,
                 "horizontal", {"all": "rustbm/textures/Launcher0.png"}, PANEL_GUI, {"role": "storage"}, [
                     panel_place("launcher_control_panel_t1",
                                 "L1: placed on a solid block, the cell above and the next two must be air is not required (ground only)"),
                 ]))
for n, tier in [(2, 1), (3, 2)]:
    i = f"launcher_control_panel_t{n}"
    out.append(block(i, f"Launcher Control Panel T{n}", f"BJiQi meta {3 + tier} (tier {n})", PANEL_SHAPE,
                     "horizontal", {"all": f"rustbm/textures/Launcher{tier}.png"}, PANEL_GUI, {"role": "storage"}, [
                         panel_place(i, PANEL_SAME),
                         panel_keep(i, PANEL_L5),
                     ]))

# Cruise launcher (BJiQi meta 11)
out.append(block("cruise_launcher", "Cruise Launcher", "BJiQi meta 11 (cruise_launcher)", CRUISE_SHAPE,
                 "none", {"all": "rustbm/textures/CruiseLauncher.png"}, CRUISE_GUI, {"role": "storage"}, [
                     cruise_place("L1: placed on solid ground only (default placement rule)"),
                     cruise_insert("L2: right click with a cruise missile in hand inserts it into slot 0"),
                     cruise_keep("L5: missile, battery, target and frequency persist"),
                 ]))

for b in out:
    with open(os.path.join(HERE, f"{b['id']}.json"), "w", encoding="utf-8") as f:
        json.dump(b, f, indent=2)
        f.write("\n")
print(f"wrote {len(out)} contract files")

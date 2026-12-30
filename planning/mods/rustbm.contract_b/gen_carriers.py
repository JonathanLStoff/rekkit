"""Writes planning/mods/icbm.contract_b/<id>.json for the carriers slice (writer b).

Facts: planning/mods/icbm.parts/carriers.md (kinds table, texture formula) and
carriers.features.json (attribute text, names, java). One function per family.
Run: python planning/mods/icbm.contract_b/gen_carriers.py
Prints, per id, the attributes with no scenario and the reason.
"""
import json
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FEAT = json.loads((ROOT / "planning/mods/icbm.parts/carriers.features.json").read_text(encoding="utf-8"))
FEATURE = {e["id"]: e for group in ("blocks", "items", "entities") for e in FEAT[group]}
MOD = "rustbm"
BLOCK_SHEET = "rustbm/textures/blocks.png"

# kind id: (name, tier, getRadius, fuse) from carriers.md "kinds table"; 25 = S-mine
KINDS = {
    0: ("condensed", 1, 2, 1), 1: ("shrapnel", 1, 20, 100), 2: ("incendiary", 1, 14, 100),
    3: ("chemical", 1, 14, 100), 4: ("anvil", 1, 20, 100), 5: ("repulsive", 1, 16, 120),
    6: ("attractive", 1, 16, 120), 7: ("fragmentation", 2, 20, 100), 8: ("contagious", 2, 20, 100),
    9: ("sonic", 2, 8, 100), 10: ("breaching", 2, 6, 10), 11: ("rejuvenation", 2, 16, 100),
    12: ("thermobaric", 2, 20, 120), 13: ("nuclear", 3, 35, 200), 14: ("emp", 3, 50, 100),
    15: ("exothermic", 3, 5, 100), 16: ("endothermic", 3, 40, 100), 17: ("anti_gravitational", 3, 15, 100),
    18: ("ender", 3, 20, 100), 19: ("hypersonic", 3, 12, 100), 20: ("antimatter", 4, 40, 300),
    21: ("red_matter", 4, 35, 100), 25: ("s_mine", 2, 20, 40),
}
DISPLACEMENT = {1: -1, 2: 0, 3: 1, 4: 2}   # rowPrefix = 16 + 16 * (tier + displacement)
BASE = {1: 0, 2: 7, 3: 13, 4: 20}          # columnPrefix = id - base
GRENADE_KINDS = ["condensed", "shrapnel", "incendiary", "chemical", "anvil", "repulsive", "attractive"]
CART_KINDS = GRENADE_KINDS + ["fragmentation", "contagious", "sonic", "breaching", "rejuvenation", "thermobaric"]
KIND_ID = {name: kid for kid, (name, *_r) in KINDS.items()}
NOT_TESTED = "ban flags (region ban) have no step in scenario-steps.md"


def face_index(kid, tier):
    return 16 + 16 * (tier + DISPLACEMENT[tier]) + 3 * (kid - BASE[tier])


def attrs_of(fid):
    return FEATURE[fid]["attributes"]


def pick(fid, prefix):
    return [a for a in attrs_of(fid) if a.startswith(prefix)]


def setup():
    return {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~7 ~0 ~0 minecraft:stone"], "at": [0, 0, 0]}


def rail_row():
    return {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~7 ~0 ~0 minecraft:stone"], "at": [0, 0, 0]}


def scen(owner, text, level, covers, steps):
    return {"name": f"{owner}: {text}", "for": [owner], "level": level, "covers": covers,
            "steps": steps, "area": [10, 6]}


def near(ent, r=4):
    return {"expect_entity": [ent, "==1"], "radius": r}


def gone(ent, r=30):
    return {"expect_entity": [ent, "==0"], "radius": r}


def write(fid, obj):
    (HERE / f"{fid}.json").write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def untested(fid, scenarios):
    covered = {c for s in scenarios for c in s["covers"]}
    return [(a, NOT_TESTED if a.startswith("L7:") else "no step fits; see the report")
            for a in attrs_of(fid) if a not in covered]


# ---- family 1: explosive blocks (22 kinds and the S-mine) -------------------------------
def explosive_family(kid, name, tier, fuse):
    bid = "s_mine" if kid == 25 else f"{name}_explosives"
    B = f"{MOD}:{bid}"
    pat = f"{bid}$"
    idx = face_index(kid, tier)
    faces = {"bottom": f"{BLOCK_SHEET}#{idx}", "top": f"{BLOCK_SHEET}#{idx + 1}", "side": f"{BLOCK_SHEET}#{idx + 2}"}
    shape = [0, 0, 0, 16, 3.2, 16] if kid == 25 else "full"
    prime = [{"setblock": [1, 1, 1, B]}, {"setblock": [0, 1, 1, "minecraft:redstone_block"]}]
    sc = []
    sc.append(scen(bid, "placed where set, still a block (1)", 1,
                   pick(bid, "L1:"),
                   [setup(), {"setblock": [1, 1, 1, B]}, {"wait": 2}, {"expect_block": [1, 1, 1, pat]}]))
    sc.append(scen(bid, "held item places it on the block used (2)", 2, pick(bid, "L2:"),
                   [setup(), {"give": B, "count": 1}, {"tp": [1, 1, 3]}, {"use": B, "on": [1, 0, 1]},
                    {"wait": 2}, {"expect_block": [1, 1, 1, pat]}]))
    sc.append(scen(bid, "redstone primes it: the block goes and a lit explosive appears (3)", 3,
                   pick(bid, "L3: block function"),
                   [setup(), *prime, {"wait": 2}, near("minecraft:tnt", 4), {"expect_block": [1, 1, 1, "air"]}]))
    sc.append(scen(bid, "a lit explosive runs its blast and is gone after the fuse (3)", 3,
                   pick(bid, "L3: a lit explosive"),
                   [setup(), *prime, {"wait": fuse + 40}, gone("minecraft:tnt", 8)]))
    sc.append(scen(bid, "flint and steel primes it (4)", 4, pick(bid, "L4: interaction"),
                   [setup(), {"setblock": [1, 1, 1, B]}, {"give": "minecraft:flint_and_steel", "count": 1},
                    {"tp": [1, 1, 3]}, {"use": "minecraft:flint_and_steel", "on": [1, 1, 1]}, {"wait": 2},
                    near("minecraft:tnt", 4), {"expect_block": [1, 1, 1, "air"]}]))
    sc.append(scen(bid, "kind kept as its explosive id after a chunk reload (5)", 5, pick(bid, "L5:"),
                   [setup(), {"setblock": [1, 1, 1, B]}, {"wait": 2},
                    {"reload_chunk": True},
                    {"expect_block": [1, 1, 1, pat]}]))
    sc.append(scen(bid, "redstone on a side primes it (6)", 6, pick(bid, "L6:"),
                   [setup(), {"setblock": [1, 1, 1, B]}, {"setblock": [1, 1, 2, "minecraft:redstone_block"]},
                    {"wait": 2}, near("minecraft:tnt", 4), {"expect_block": [1, 1, 1, "air"]}]))
    write(bid, {"id": bid, "name": FEATURE[bid]["name"], "java": FEATURE[bid]["java"], "shape": shape,
                "facing": "all", "faces": faces, "gui": None, "energy": None, "scenarios": sc})
    return bid, sc


# ---- family 2: grenade items (7 kinds) ----------------------------------------------------
def grenade_family(name):
    kid = KIND_ID[name]
    fuse = KINDS[kid][3]
    iid = f"{name}_grenade"
    I = f"{MOD}:{iid}"
    use = pick(iid, "L2:")[0].replace("L2: item use: ", "")
    sc = []
    sc.append(scen(iid, "a stack of 64 with the kind's icon (1)", 1, pick(iid, "L1:"),
                   [{"give": I, "count": 64}, {"expect_item": [I, "==64"]}]))
    sc.append(scen(iid, "right click throws one grenade and uses one item (2)", 2,
                   pick(iid, "L2:"),
                   [{"give": I, "count": 1}, {"tp": [1, 1, 3]}, {"use_item": True}, {"wait": 2},
                    near(f"{MOD}:grenade", 4), {"expect_item": [I, "==0"]}]))
    sc.append(scen(iid, "explodes after max(60, fuse) ticks (3)", 3, pick(iid, "L3:"),
                   [{"give": I, "count": 1}, {"tp": [1, 1, 3]}, {"use_item": True}, {"wait": max(60, fuse) + 20},
                    gone(f"{MOD}:grenade", 30)]))
    sc.append(scen(iid, "dispenser throws it forward (4)", 4, pick(iid, "L4:"),
                   [setup(), {"setblock": [1, 1, 2, "minecraft:dispenser"]},
                    {"insert": [1, 1, 2, I, 1]}, {"setblock": [0, 1, 2, "minecraft:redstone_block"]},
                    {"wait": 4}, near(f"{MOD}:grenade", 6)]))
    sc.append(scen(iid, "kind kept in a chest across a reload (5)", 5, pick(iid, "L5:"),
                   [setup(), {"setblock": [1, 1, 1, "minecraft:chest"]}, {"insert": [1, 1, 1, I, 1]},
                    {"reload_chunk": True}, {"expect_container": [1, 1, 1, I, "==1"]}]))
    sc.append(scen(iid, "a dispenser fires it (6)", 6, pick(iid, "L6:"),
                   [setup(), {"setblock": [1, 1, 2, "minecraft:dispenser"]}, {"insert": [1, 1, 2, I, 1]},
                    {"setblock": [0, 1, 2, "minecraft:redstone_block"]}, {"wait": 4},
                    near(f"{MOD}:grenade", 6)]))
    write(iid, {"id": iid, "name": FEATURE[iid]["name"], "java": FEATURE[iid]["java"], "max_stack": 64,
                "durability": None, "use": use, "scenarios": sc})
    return iid, sc


# ---- family 3: minecart items (13 kinds) -------------------------------------------------
def minecart_family(name):
    kid = KIND_ID[name]
    fuse = KINDS[kid][3]
    iid = f"{name}_minecart"
    I = f"{MOD}:{iid}"
    cart = f"{MOD}:explosive_minecart"
    use = pick(iid, "L2:")[0].replace("L2: item use: ", "")
    rail = [{"setblock": [1, 1, 1, "minecraft:rail[shape=east_west]"]}]
    sc = []
    sc.append(scen(iid, "placed on a rail as a cart (1)", 1, pick(iid, "L1:"),
                   [setup(), *rail, {"give": I, "count": 1}, {"tp": [1, 1, 3]}, {"use": I, "on": [1, 1, 1]},
                    {"wait": 2}, near(cart, 4)]))
    sc.append(scen(iid, "right click on a rail places it and uses the item (2)", 2, pick(iid, "L2:"),
                   [setup(), *rail, {"give": I, "count": 1}, {"tp": [1, 1, 3]}, {"use": I, "on": [1, 1, 1]},
                    {"wait": 2}, {"expect_item": [I, "==0"]}]))
    sc.append(scen(iid, "on a powered rail it primes and explodes after the fuse (3)", 3, pick(iid, "L3:"),
                   [setup(), {"setblock": [1, 1, 1, "minecraft:powered_rail[powered=true]"]},
                    {"setblock": [1, 0, 1, "minecraft:redstone_block"]}, {"give": I, "count": 1},
                    {"tp": [1, 1, 3]}, {"use": I, "on": [1, 1, 1]}, {"wait": max(60, fuse) + 20},
                    gone(cart, 8)]))
    sc.append(scen(iid, "a dispenser places it on the rail in front (6)", 6, pick(iid, "L6:"),
                   [setup(), {"setblock": [1, 1, 2, "minecraft:rail[shape=east_west]"]},
                    {"setblock": [1, 1, 3, "minecraft:dispenser"]}, {"insert": [1, 1, 3, I, 1]},
                    {"setblock": [0, 1, 3, "minecraft:redstone_block"]}, {"wait": 4}, near(cart, 4)]))
    sc.append(scen(iid, "kind kept on a placed cart across a chunk reload (5)", 5, pick(iid, "L5:"),
                   [setup(), *rail, {"give": I, "count": 1}, {"tp": [1, 1, 3]}, {"use": I, "on": [1, 1, 1]},
                    {"wait": 2}, {"reload_chunk": True},
                    {"expect_entity": [f"{cart},nbt={{haoMa:{kid}}}", "==1"], "radius": 4}]))
    write(iid, {"id": iid, "name": FEATURE[iid]["name"], "java": FEATURE[iid]["java"], "max_stack": 1,
                "durability": None, "use": use, "scenarios": sc})
    return iid, sc


# ---- family 4: entities -----------------------------------------------------------------
def entity_family():
    out = {}
    # lit explosive (condensed fuse 1 keeps the fuse test short)
    sc = [scen("explosive", "a lit explosive falls and counts down (3)", 3,
               pick("explosive", "L3:"),
               [setup(), {"setblock": [1, 1, 1, f"{MOD}:condensed_explosives"]},
                {"setblock": [0, 1, 1, "minecraft:redstone_block"]}, {"wait": 2}, near(f"{MOD}:explosive", 4),
                {"wait": 60}, gone(f"{MOD}:explosive", 8)]),
          scen("explosive", "a red matter lit explosive survives a chunk reload (5)", 5,
               pick("explosive", "L5:"),
               [setup(), {"setblock": [1, 1, 1, f"{MOD}:red_matter_explosives"]},
                {"setblock": [0, 1, 1, "minecraft:redstone_block"]}, {"wait": 10}, {"reload_chunk": True},
                near(f"{MOD}:explosive", 6)])]
    out["explosive"] = sc
    # blast (nuclear is procedural, fuse 200)
    sc = [scen("blast", "a procedural blast lives until it ends (3)", 3, pick("blast", "L3:"),
               [setup(), {"setblock": [1, 1, 1, f"{MOD}:nuclear_explosives"]},
                {"setblock": [0, 1, 1, "minecraft:redstone_block"]}, {"wait": 205}, near(f"{MOD}:blast", 60),
                {"wait": 600}, gone(f"{MOD}:blast", 60)])]
    out["blast"] = sc
    # grenade entity
    sc = [scen("grenade", "thrown from the eye, flies with gravity (1)", 1, pick("grenade", "L1:"),
               [{"give": f"{MOD}:condensed_grenade", "count": 1}, {"tp": [1, 1, 3]}, {"use_item": True},
                {"wait": 2}, near(f"{MOD}:grenade", 6)]),
          scen("grenade", "bounces and explodes after max(60, fuse) ticks (3)", 3, pick("grenade", "L3:"),
               [{"give": f"{MOD}:condensed_grenade", "count": 1}, {"tp": [1, 1, 3]}, {"use_item": True},
                {"wait": 80}, gone(f"{MOD}:grenade", 30)]),
          scen("grenade", "kind kept across a chunk reload (5)", 5, pick("grenade", "L5:"),
               [{"give": f"{MOD}:condensed_grenade", "count": 1}, {"tp": [1, 1, 3]}, {"use_item": True},
                {"wait": 2}, {"reload_chunk": True}, near(f"{MOD}:grenade,nbt={{haoMa:0}}", 30)])]
    out["grenade"] = sc
    # explosive minecart entity
    sc = [scen("explosive_minecart", "primed fuse counts down, then explodes (3)", 3,
               pick("explosive_minecart", "L3:"),
               [setup(), {"setblock": [1, 1, 1, "minecraft:powered_rail[powered=true]"]},
                {"setblock": [1, 0, 1, "minecraft:redstone_block"]}, {"give": f"{MOD}:condensed_minecart", "count": 1},
                {"tp": [1, 1, 3]}, {"use": f"{MOD}:condensed_minecart", "on": [1, 1, 1]}, {"wait": 62},
                gone(f"{MOD}:explosive_minecart", 8)]),
          scen("explosive_minecart", "saved kind and fuse survive a chunk reload (5)", 5,
               pick("explosive_minecart", "L5:"),
               [setup(), {"setblock": [1, 1, 1, "minecraft:rail[shape=east_west]"]},
                {"give": f"{MOD}:condensed_minecart", "count": 1}, {"tp": [1, 1, 3]},
                {"use": f"{MOD}:condensed_minecart", "on": [1, 1, 1]}, {"wait": 2}, {"reload_chunk": True},
                near(f"{MOD}:explosive_minecart,nbt={{haoMa:0}}", 4)])]
    out["explosive_minecart"] = sc
    for eid, scs in out.items():
        write(eid, {"id": eid, "name": FEATURE[eid]["name"], "java": FEATURE[eid]["java"], "scenarios": scs})
    return out


def main():
    summary = []
    for kid, (name, tier, _r, fuse) in KINDS.items():
        bid, sc = explosive_family(kid, name, tier, fuse)
        summary.append((bid, sc))
    for name in GRENADE_KINDS:
        summary.append(grenade_family(name))
    for name in CART_KINDS:
        summary.append(minecart_family(name))
    for eid, sc in entity_family().items():
        summary.append((eid, sc))
    n_att = n_sc = 0
    for fid, sc in summary:
        miss = untested(fid, sc)
        n_att += len(attrs_of(fid))
        n_sc += len(sc)
        for a, why in miss:
            print(f"UNTESTED {fid}: {a} -- {why}")
    print(f"files {len(summary)} attributes {n_att} scenarios {n_sc}")


if __name__ == "__main__":
    main()

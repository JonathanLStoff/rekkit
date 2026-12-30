"""Placing a log makes the leaves round it look again for one that holds them."""

from gen_steps import put, saved, sees, test, use, wait

WOODS = ("acacia balsa baobab cherry chestnut citrus cocobolo ebony giganteum greenheart ipe kapok larch lime mahoe "
         "mahogany maple padauk palm papaya pine plum poplar sequoia teak walnut wenge willow zebrawood").split()
LOGS = [f"{wood}_log{kind}" for kind in ("", "_fireproof") for wood in WOODS]
LEAF = put(0, 0, 2, "leaves", state=saved({"tree": {"genome": ["treeLarch"]}}))


def placing(name, step):
    return [put(0, 0, 0, "minecraft:air"), put(0, 0, 2, "minecraft:air"), LEAF, step, wait(5), sees(0, 0, 2, r"loose\W+true")]


decay = test("log: placing one makes leaves look again", 3, "placing it starts leaf decay checks within radius 4",
             placing("larch_log", use("forestry:larch_log", 0, -1, 0)), [placing(n, put(0, 0, 0, n)) for n in LOGS])
SCENARIOS = {"larch_log": [{**decay, "for": LOGS}]}

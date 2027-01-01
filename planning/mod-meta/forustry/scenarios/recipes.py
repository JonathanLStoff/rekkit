"""Grid recipes, each crafted by a crafter with the exact count of the normal game mode."""

F = "forustry:"
M = "minecraft:"


def crafters(*recipes):
    """One crafter a recipe, three blocks apart, each over the chest it fills: (grid of nine, result, count)."""
    steps = []
    for n, (grid, result, _) in enumerate(recipes):
        cells = ",".join(f'{{Slot:{i}b,id:"{item}",count:1}}' for i, item in enumerate(grid) if item)
        steps += [{"setblock": [n * 3, 0, 0, M + "chest"]},
                  {"ctl": ["command", f"setblock {{x}} {{y}} {{z}} minecraft:crafter[orientation=down_north]{{Items:[{cells}]}}"],
                   "at": [n * 3, 1, 0]}]
    steps.append({"wait": 4})
    steps += [{"setblock": [n * 3 + 1, 1, 0, M + "redstone_block"]} for n in range(len(recipes))]
    steps.append({"wait": 12})
    return steps + [{"expect_container": [n * 3, 0, 0, result, f"=={count}"]} for n, (_, result, count) in enumerate(recipes)]


def grid(rows, **key):
    return [key.get(c) for row in rows for c in row]


def scenario(name, *recipes):
    return {"name": name, "level": 2, "covers": [], "area": [len(recipes) * 3 + 3, 6], "steps": crafters(*recipes)}


TIN, WAX, HARD = F + "ingot_tin", F + "beeswax", F + "refractory_wax"
DROP, DEW, JELLY, EMPTY = F + "honey_drop", F + "honeydew", F + "royal_jelly", F + "wax_capsule_empty"
PAPER, STAMP = M + "paper", ["XXX", "PPP", "ZZZ"]
SCENARIOS = {
    "can_empty": [scenario(
        "empty containers are crafted (2)",
        (grid([" # ", "# #", "   "], **{"#": TIN}), F + "can_empty", 10),
        (grid(["###", "   ", "   "], **{"#": WAX}), EMPTY, 3),
        (grid(["###", "   ", "   "], **{"#": HARD}), F + "refractory_empty", 3))],
    "honeyed_slice": [scenario(
        "bee products are crafted into food and goods (2)",
        (grid(["###", "#X#", "###"], **{"#": DROP}, X=M + "bread"), F + "honeyed_slice", 4),
        (grid(["# #", " X ", "# #"], **{"#": DROP}, X=EMPTY), F + "honey_pot", 1),
        (grid(["#Y#", "XXX", "###"], **{"#": DEW}, X=JELLY, Y=EMPTY), F + "ambrosia", 1),
        (grid(["#X#", "#Y#", "#X#"], **{"#": DROP}, X=DEW, Y=M + "melon_slice"), M + "glistering_melon_slice", 1),
        (grid(["#X#", "#X#", "#X#"], **{"#": F + "propolis"}, X=F + "pollen_cluster"), M + "slime_ball", 1),
        (grid([" # ", " # ", " Y "], **{"#": WAX}, Y=M + "stick"), M + "torch", 3),
        (grid(["# #", " # ", "# #"], **{"#": F + "pulsating_propolis"}), F + "pulsating_mesh", 1))],
    "infuser": [scenario(
        "an infuser is crafted (2)",
        (grid([" X ", " # ", " X "], **{"#": M + "iron_ingot"}, X=F + "ingot_bronze"), F + "infuser", 1))],
    "analyzer": [scenario(
        "an analyzer is crafted from either alyzer (2)",
        *[(grid(["XTX", " Y ", "X X"], X=F + "ingot_bronze", T=F + alyzer, Y=F + "sturdy_casing"), F + "analyzer", 1)
          for alyzer in ("beealyzer", "treealyzer")])],
    "fertilizer_compound": [scenario(
        "compost, fertilizer and humus are crafted (2)",
        (grid([" X ", "X#X", " X "], **{"#": M + "dirt"}, X=M + "wheat"), F + "fertilizer_bio", 2),
        (grid([" X ", "X#X", " X "], **{"#": M + "dirt"}, X=F + "ash"), F + "fertilizer_bio", 1),
        (grid([" # ", " X ", " # "], **{"#": M + "sand"}, X=F + "apatite"), F + "fertilizer_compound", 6),
        (grid(["###", "#X#", "###"], **{"#": F + "ash"}, X=F + "apatite"), F + "fertilizer_compound", 10),
        (grid(["###", "#X#", "###"], **{"#": M + "dirt"}, X=F + "fertilizer_bio"), F + "soil_humus", 8),
        (grid(["###", "#X#", "###"], **{"#": M + "dirt"}, X=F + "fertilizer_compound"), F + "soil_humus", 8))],
    "stamps_20n": [scenario(
        "common stamps are crafted, collector stamps are not (2)",
        *[(grid(STAMP, X=metal, P=PAPER, Z=DROP), F + f"stamps_{value}n", 9)
          for value, metal in ((1, F + "apatite"), (2, M + "copper_ingot"), (5, TIN), (10, M + "gold_ingot"))],
        *[(grid(STAMP, X=gem, P=PAPER, Z=DROP), F + f"stamps_{value}n", 0)
          for value, gem in ((20, M + "diamond"), (50, M + "emerald"), (100, M + "nether_star"))])],
}

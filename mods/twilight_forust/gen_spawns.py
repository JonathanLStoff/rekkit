"""Twilight Forust biome spawn lists, data only. Imported by gen_world.py.
Each entry: (creature id, weight, min group, max group). Source: partE section 2 and partG2 section 6 (partN job 4).
Every biome gets the base animal list unless it names its own; unnamed vanilla classes are left out."""

ANIMALS = [
    ("bighorn", 12, 4, 4),
    ("boar", 10, 4, 4),
    ("deer", 15, 4, 5),
    ("tiny_bird", 15, 4, 8),
    ("squirrel", 10, 2, 4),
    ("bunny", 10, 4, 5),
    ("raven", 10, 1, 2),
]

ANIMAL_EXTRA = {
    "glacier": [("penguin", 10, 4, 4)],
}

NO_ANIMALS = {"twilight_stream"}

MONSTERS = {
    "dark_forest": [
        ("mist_wolf", 10, 1, 4),
        ("skeleton_druid", 10, 1, 4),
        ("king_spider", 10, 1, 4),
        ("kobold", 10, 4, 8),
    ],
    "twilight_swamp": [
        ("mosquito_swarm", 10, 1, 1),
    ],
}


def biome_spawns(bid):
    animals = [] if bid in NO_ANIMALS else ANIMALS + ANIMAL_EXTRA.get(bid, [])
    rows = {"animal": animals, "monster": MONSTERS.get(bid, [])}
    return {category: entries for category, entries in rows.items() if entries}

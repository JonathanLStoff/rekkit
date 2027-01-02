MUSHGLOOM = "twilight_forust:mushgloom"

SCENARIOS = {
    "mushgloom": [
        {
            "name": "mushgloom on grass breaks when the grass under it becomes stone, and lives in a closed dark box",
            "level": 2,
            "covers": ["breaks when its soil is removed", "its own light of 3 keeps it alive in the dark"],
            "area": [12, 12],
            "steps": [
                {"setblock": [4, 0, 0, "minecraft:grass_block"]},
                {"setblock": [4, 1, 0, MUSHGLOOM]},
                {"setblock": [3, 1, 0, "minecraft:stone"]},
                {"setblock": [5, 1, 0, "minecraft:stone"]},
                {"setblock": [4, 1, 1, "minecraft:stone"]},
                {"setblock": [4, 1, -1, "minecraft:stone"]},
                {"setblock": [4, 2, 0, "minecraft:stone"]},
                {"wait": 20},
                {"expect_blocks": [4, 1, 0, 4, 1, 0, MUSHGLOOM, "==1"]},
                {"wait": 80},
                {"expect_blocks": [4, 1, 0, 4, 1, 0, MUSHGLOOM, "==1"]},
                {"setblock": [4, 0, 0, "minecraft:stone"]},
                {"wait": 20},
                {"expect_blocks": [4, 1, 0, 4, 1, 0, MUSHGLOOM, "==0"]},
            ],
        },
    ],
}

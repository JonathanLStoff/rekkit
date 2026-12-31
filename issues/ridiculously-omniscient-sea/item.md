---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract: scenario for dust that powers the arcane bore and its base

{"name": "redstone dust running past turns to the arcane bore and to its base, and powers it", "level": 4, "covers": ["digs in front of it only while it or its base is powered"], "area": [7, 7, 9], "java": "BlockWoodenDevice#canConnectRedstone:365-372 (metas 4 and 5), TileArcaneBore#gettingPower:490-492. The dust lies on glass, which carries no power to the base", "steps": [{"ctl": ["command", "thaumrust_3 node clear {x} {y} {z}"], "at": [3, 2, 3]}, {"ctl": ["command", "thaumrust_3 node add {x} {y} {z} 60 60"], "at": [3, 2, 3]}, {"setblock": [2, 0, 4, "minecraft:glass"]}, {"setblock": [3, 0, 4, "minecraft:glass"]}, {"setblock": [4, 0, 4, "minecraft:glass"]}, {"setblock": [2, 1, 4, "minecraft:glass"]}, {"setblock": [3, 1, 4, "minecraft:glass"]}, {"setblock": [4, 1, 4, "minecraft:glass"]}, {"setblock": [3, 1, 3, "thaumrust_3:arcane_bore_base"]}, {"setblock": [3, 1, 2, "minecraft:chest"]}, {"setblock": [3, 2, 3, "thaumrust_3:arcane_bore"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.0 with thaumrust_3:wand_of_excavation"], "at": [3, 2, 3]}, {"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:diamond_pickaxe"], "at": [3, 2, 3]}, {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~4 ~1 ~4 minecraft:stone"], "at": [1, 5, 1]}, {"setblock": [2, 2, 4, "minecraft:redstone_wire"]}, {"setblock": [3, 2, 4, "minecraft:redstone_wire"]}, {"setblock": [4, 2, 4, "minecraft:redstone_wire"]}, {"wait": 5}, {"ctl": ["command", "execute positioned {x} {y} {z} if block ~ ~ ~ minecraft:redstone_wire[north=side,east=side,west=side]"], "at": [3, 2, 4], "expect": "Test passed"}, {"wait": 80}, {"expect_blocks": [1, 5, 1, 5, 6, 5, "minecraft:stone", "==50"]}, {"setblock": [1, 2, 4, "minecraft:redstone_block"]}, {"wait": 80}, {"blocks": [1, 5, 1, 5, 6, 5, "minecraft:stone"], "save": "bore_on"}, {"expect_value": "$bore_on < 50"}, {"setblock": [1, 2, 4, "minecraft:air"]}, {"setblock": [2, 2, 4, "minecraft:air"]}, {"setblock": [3, 2, 4, "minecraft:air"]}, {"setblock": [4, 2, 4, "minecraft:air"]}, {"wait": 5}, {"setblock": [2, 1, 4, "minecraft:redstone_wire"]}, {"setblock": [3, 1, 4, "minecraft:redstone_wire"]}, {"setblock": [4, 1, 4, "minecraft:redstone_wire"]}, {"wait": 5}, {"ctl": ["command", "execute positioned {x} {y} {z} if block ~ ~ ~ minecraft:redstone_wire[north=side,east=side,west=side]"], "at": [3, 1, 4], "expect": "Test passed"}, {"blocks": [1, 5, 1, 5, 6, 5, "minecraft:stone"], "save": "stopped"}, {"wait": 80}, {"blocks": [1, 5, 1, 5, 6, 5, "minecraft:stone"], "save": "still"}, {"expect_value": "$still == $stopped"}, {"setblock": [1, 1, 4, "minecraft:redstone_block"]}, {"wait": 80}, {"blocks": [1, 5, 1, 5, 6, 5, "minecraft:stone"], "save": "base_on"}, {"expect_value": "$base_on < $still"}, {"setblock": [1, 1, 4, "minecraft:air"]}, {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~4 ~1 ~4 minecraft:air"], "at": [1, 5, 1]}, {"ctl": ["command", "thaumrust_3 node clear {x} {y} {z}"], "at": [3, 2, 3]}]}

## Resolution

### 2026-12-28T22:55:58Z · @conductor

Taken into the contract, or noted.

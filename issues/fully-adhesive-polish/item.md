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

# thaumrust_3 contract: scenario for what a tallow candle refuses to stand on

{"name": "tallow_candle is refused by glass, ice, glowstone and a trapdoor, not by stone or upside-down stairs", "level": 4, "covers": ["cannot stand where the block below has no solid top"], "java": "BlockCandle#b(yc,int,int,int):26-28 (World#v, a solid top surface)", "steps": [{"setblock": [0, 0, 0, "minecraft:glass"]}, {"use": "thaumrust_3:tallow_candle", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_blocks": [0, 1, 0, 0, 1, 0, "thaumrust_3:tallow_candle", "==0"]}, {"remove": [0, 1, 0]}, {"setblock": [0, 0, 0, "minecraft:ice"]}, {"use": "thaumrust_3:tallow_candle", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_blocks": [0, 1, 0, 0, 1, 0, "thaumrust_3:tallow_candle", "==0"]}, {"remove": [0, 1, 0]}, {"setblock": [0, 0, 0, "minecraft:glowstone"]}, {"use": "thaumrust_3:tallow_candle", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_blocks": [0, 1, 0, 0, 1, 0, "thaumrust_3:tallow_candle", "==0"]}, {"remove": [0, 1, 0]}, {"setblock": [0, 0, 0, "minecraft:stone"]}, {"use": "thaumrust_3:tallow_candle", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_blocks": [0, 1, 0, 0, 1, 0, "thaumrust_3:tallow_candle", "==1"]}, {"remove": [0, 1, 0]}, {"setblock": [0, 0, 0, "minecraft:stone_stairs[half=top]"]}, {"use": "thaumrust_3:tallow_candle", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_blocks": [0, 1, 0, 0, 1, 0, "thaumrust_3:tallow_candle", "==1"]}, {"remove": [0, 1, 0]}, {"setblock": [0, 0, 0, "minecraft:oak_trapdoor[half=top]"]}, {"use": "thaumrust_3:tallow_candle", "on": [0, 0, 0], "face": "up"}, {"wait": 5}, {"expect_blocks": [0, 1, 0, 0, 1, 0, "thaumrust_3:tallow_candle", "==0"]}, {"remove": [0, 1, 0]}]}

## Resolution

### 2026-12-28T22:55:58Z · @conductor

Taken into the contract, or noted.

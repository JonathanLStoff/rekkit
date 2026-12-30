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

# thaumrust_3: contract scenario, a piston breaks a tallow candle

{"name": "tallow_candle is broken by a piston, not pushed", "level": 4, "covers": ["breaks when a piston pushes it"], "java": "BlockCandle constructor:13 (material agi.q, circuits)", "steps": [{"command": "gamemode survival"}, {"build": {"layers": [["SSSSS", "SSSSS", "SSSSS"], ["SSSSS", "S   S", "SSSSS"]], "key": {"S": "minecraft:stone"}, "at": [-1, 0, -1]}}, {"setblock": [0, 1, 0, "minecraft:piston[facing=east]"]}, {"setblock": [1, 1, 0, "thaumrust_3:tallow_candle"]}, {"wait": 5}, {"expect_block": [1, 1, 0, "thaumrust_3:tallow_candle"]}, {"expect_item": ["thaumrust_3:tallow_candle", "==0"]}, {"setblock": [-1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20}, {"expect_block": [1, 1, 0, "minecraft:piston_head"]}, {"expect_block": [2, 1, 0, "minecraft:air"]}, {"setblock": [-1, 1, 0, "minecraft:stone"]}, {"wait": 20}, {"tp": [2, 1, 0]}, {"wait": 40}, {"expect_item": ["thaumrust_3:tallow_candle", "==1"]}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-28T22:36:46Z · @conductor

Taken into the contract, or in tc3-piston-flags.
